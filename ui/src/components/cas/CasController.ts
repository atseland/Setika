// Tilstanden og handlingene i CAS-flaten: utkast, aktiv rad, feil, menyer og utregning. Komponentene
// (CasLog, CasRow, CasComposer, CasComposerHelpers) leser og kaller bare gjennom `CasCtx`. Alt regnes ut i
// Rust; her styres bare hva som vises og sendes.
import {
  createEffect,
  createMemo,
  createRoot,
  createSignal,
  flush,
  onCleanup,
  untrack,
  type Accessor,
  type Setter,
} from "solid-js";
import {
  api,
  type CasMode,
  type CasRow,
  type Interpretation,
  type SurfaceKind,
} from "../../backend/api";
import { docSettings, showWindow } from "../../state/prefs";
import { viewCommand } from "../../state/viewstate";
import { itemAt } from "../../shared/arrays";
import { documentEpoch, onNewDocument, onSurfaceChange } from "../../state/documentScope";
import { afterSpaceMove, tabChoice } from "../../state/layout";
import { EngineFailure, onSurface, canCancel, inWeb, track } from "../../backend/transport";
import type { Typed, TypedAt } from "../math/MathField";
import { ariaField, isMathField, withPlaceholders, type CasMathField } from "../../cas/field";
import { errorText, t, type Key } from "../../i18n";
import { insert, insertValue, typingField } from "../../cas/keyboard";
import type { Picked } from "../../cas/answerPick";
import { beforeRows, casRows, change, documentState, fail, refresh, taskList } from "../../state";
import { inform } from "../../state/toast";
import { animating, dragging } from "../../state/calm";
import { informStep } from "../../state/flow";
import { announce, speak, speakRow, unannounce } from "../../shared/a11y";
import { answerLines, rowHints, sentences, type SpokenLine } from "../../cas/rowSpeech";
import { booleanValue } from "../../cas/lists";
import { type MenuItem } from "../common/ContextMenu";
import { type SourcedFailure } from "../math/InputError";
import { serial } from "../../backend/queue";
import { createSlidersKey } from "../../toolbox/sliders";
import { casRowKeys, casRowMenuItems } from "./CasRowExtras";
import { rowObject } from "./CasRowObject";
import { SIGNS } from "./ResultLines";

/** Hjelpeknappene over inntastingen (D344 K3); resten ligger under «Flere». */
export const PRIMARY: CasMode[] = ["solve", "factor", "integral"];
/** «Flere» ved inntastingen (D344 C2); Substituer kommer i tillegg. Eksakt, Numerisk og Behold
 * har veksleknappen på raden (D337, K4). */
const MORE: CasMode[] = ["simplify", "expand", "derivative"];
/** Knappene som utfører en kommando; Enter på en slik rad beholder den. */
const COMMANDS: CasMode[] = ["solve", "simplify", "factor", "expand", "derivative", "integral"];

/** En operasjon på en rad i køen. */
interface Operation {
  row: number;
  /** Raden er slettet mens operasjonen ventet, eller raden over ble ikke noe av (`stop`). */
  gone: boolean;
  /** Raden skrives nederst i loggen og finnes ikke før motoren har svart. */
  composed: boolean;
  /** Enter venter på svaret; det eleven skriver nå, hører til neste rad (`goOn`). */
  sent: boolean;
  /** Det eleven hadde skrevet på raden ved Enter. */
  latex?: string;
  /** Teksten til en rad som ikke kom fra feltet (`append`). */
  source?: string;
}

/** Så lenge må eleven ha latt være å skrive før en rad som feilet, tar feltet tilbake. */
const PAUSE = 700;

export type RowFailure = SourcedFailure & { row: number };
/** Hvor en meny åpnes, og for hvilken rad. */
export type MenuAt = {
  x: number;
  y: number;
  row: number;
  /** Knappen som åpnet menyen; fokus går dit når menyen lukkes (som for en menyknapp). */
  opener?: HTMLElement;
};

// Uferdige inntastinger overlever bytte av delapp og av oppgave, og står per oppgave og flate: 2D og
// 3D har hver sin logg, og hver oppgave sin, så utkastet til rad 3 i 2D skal ikke dukke opp som rad 3
// i 3D eller i en annen oppgave. Oppgave-id-ene brukes aldri på nytt (`tasks.rs`), så et utkast fra
// et dokument som er byttet ut, kan ikke havne i det nye.
type Drafts = Partial<Record<number, string>>;
const [allDrafts, setAllDrafts] = createSignal<Partial<Record<string, Drafts>>>({});
const draftKey = (task: number, on: SurfaceKind) => `${task}:${on}`;
const draftsOf = (task: number, on: SurfaceKind): Drafts => allDrafts()[draftKey(task, on)] ?? {};
function updateDrafts(
  task: number,
  on: SurfaceKind,
  update: Drafts | ((all: Drafts) => Drafts),
): Drafts {
  const key = draftKey(task, on);
  let next: Drafts = {};
  // Endringen bygger på forrige setters verdi, også når to kommer i samme løp (i Solid 2 gir
  // `allDrafts()` den gamle til oppdateringene er kjørt; funksjonen får den nye).
  setAllDrafts((all) => {
    next = typeof update === "function" ? update(all[key] ?? {}) : update;
    return { ...all, [key]: next };
  });
  return next;
}
// Utkastene til oppgaver som ikke finnes lenger (slettet, eller i et dokument som er byttet ut), glemmes.
createRoot(() =>
  createEffect(
    () => taskList(),
    (list) => {
      const live = new Set(list.tasks.map((task) => String(task.id)));
      // Et utkast fra før motoren svarte (oppgave 0), hører til den første oppgaven (`adoptEarly`).
      if (list.active === 0) live.add("0");
      else adoptEarly(list.active, untrack(documentState).surface, untrack(casRows).length);
      setAllDrafts((all) => {
        const gone = Object.keys(all).filter((key) => !live.has(key.split(":")[0]));
        if (gone.length === 0) return all;
        return Object.fromEntries(Object.entries(all).filter(([key]) => !gone.includes(key)));
      });
    },
  ),
);

/**
 * Før motoren har svart ved oppstart, er oppgavelisten tom og den valgte id 0, som aldri er en
 * oppgave (`next_task_id` starter på 1). Det eleven skrev da, hører til den første valgte oppgaven
 * og skal stå igjen i feltet (#101). Uten motor fantes ingen rader, så utkastet er feltet nederst,
 * og det flyttes ned under de `below` radene dokumentet kom med, på flaten dokumentet viser:
 * panelet ble laget med planet som flate før motoren sa at økten står i rommet.
 */
function adoptEarly(task: number, surface: SurfaceKind, below: number) {
  setAllDrafts((all) => {
    const early = Object.entries(all).filter(([key]) => key.startsWith("0:"));
    if (early.length === 0) return all;
    const next = { ...all };
    const moved: Drafts = {};
    for (const [key, drafts] of early) {
      delete next[key];
      for (const [row, text] of Object.entries(drafts ?? {})) moved[Number(row) + below] = text;
    }
    const target = draftKey(task, surface);
    next[target] = { ...moved, ...next[target] };
    return next;
  });
}

/** Der radene ble satt inn eller tatt bort: `at` rader står foran, og `delta` rader kom til (eller gikk). */
type RowShift = { at: number; delta: number };

/** Er det samme rad før og etter? Tallene etter `$` og `#` flyttes når rader settes inn over. */
function sameRow(a: CasRow, b: CasRow): boolean {
  if (a.object !== undefined && b.object !== undefined) return a.object === b.object;
  const plain = (row: CasRow) => row.input.replace(/([$#])\d+/g, "$1");
  return plain(a) === plain(b);
}

/**
 * Jobbnummeret til siste utregning som kan avbrytes. I webappen går avbruddet gjennom en
 * `Int32Array` (`web/engine.ts`), så numrene er små positive heltall der; ellers starter de på tiden.
 */
let nextRequest = inWeb ? 0 : Date.now();
export const [slowRequests, setSlowRequests] = createSignal<number[]>([]);
/** Hurtigtasten for bokstavlista «Start deloppgave», som `aria-keyshortcuts`. */
export const NEW_SUBTASK_SHORTCUT = "Alt+D";

/** Alt+D, matchet på tasten (`KeyD`): ⌥D gir `∂` som `event.key` på Mac (P6). */
export const isNewSubtaskKey = (event: KeyboardEvent) =>
  event.altKey && !event.ctrlKey && !event.metaKey && !event.shiftKey && event.code === "KeyD";

/** Utregninger fra panelet som pågår; de styrer utkastene selv (`evaluate`, `append`). */
let evaluating = 0;
/** «Flytt til 3D» venter på motoren; et klikk til nå ville flyttet raden som rykket opp. */
let moving = false;

/**
 * Finn ut hvor rader er satt inn eller tatt bort mellom to utlistinger (gliderne som settes inn
 * over raden som spurte, verktøy som lager rader nederst, og angre av dem), også i en tom logg.
 * `undefined` når antallet er det samme, eller når radene ikke lar seg legge oppå hverandre.
 */
export function rowShift(before: CasRow[], after: CasRow[]): RowShift | undefined {
  const delta = after.length - before.length;
  if (delta === 0) return undefined;
  const [short, long] = delta > 0 ? [before, after] : [after, before];
  const size = Math.abs(delta);
  // Fra nederst: en ny rad nederst er den vanlige.
  for (let at = short.length; at >= 0; at--) {
    if (short.every((row, i) => sameRow(row, long[i < at ? i : i + size]))) return { at, delta };
  }
  return undefined;
}

/**
 * Som `rowShift`, men også når rader på flere steder kom til eller gikk bort (en rad og det som bygget
 * på den). Flyttingene gjelder etter hverandre.
 */
export function rowShifts(before: CasRow[], after: CasRow[]): RowShift[] {
  const one = rowShift(before, after);
  if (one) return [one];
  const grew = after.length > before.length;
  const [short, long] = grew ? [before, after] : [after, before];
  const extra = unmatched(short, long);
  if (!extra) return [];
  return grew
    ? extra.map((row) => ({ at: row - 1, delta: 1 }))
    : extra.reverse().map((row) => ({ at: row - 1, delta: -1 }));
}

/** Radene i `long` (fra 1) som ikke er i `short`; `undefined` når `short` ikke er det som er igjen. */
function unmatched(short: CasRow[], long: CasRow[]): number[] | undefined {
  const extra: number[] = [];
  let next = 0;
  long.forEach((row, i) => {
    if (next < short.length && sameRow(short[next], row)) next++;
    else extra.push(i + 1);
  });
  return next === short.length ? extra : undefined;
}

/** Radene som gikk da eleven slettet rad `row`: den, og de som bygget på den. */
function deletionShifts(before: CasRow[], after: CasRow[], row: number): RowShift[] {
  // Raden er kjent, så av to like rader er det den rette som går.
  const rest = before.filter((_, i) => i !== row - 1);
  const others = unmatched(after, rest) ?? [];
  const rows = [row, ...others.map((r) => (r < row ? r : r + 1))].sort((a, b) => b - a);
  return rows.map((r) => ({ at: r - 1, delta: -1 }));
}

/** Hvor rad `row` står etter flyttingen; `undefined` når raden gikk bort. */
export function movedRow(row: number, { at, delta }: RowShift): number | undefined {
  if (row <= at) return row;
  if (delta > 0) return row + delta;
  return row <= at - delta ? undefined : row + delta;
}

const moveKeys = (all: Drafts, shift: RowShift): Drafts => {
  const next: Drafts = {};
  for (const [key, text] of Object.entries(all)) {
    const to = movedRow(Number(key), shift);
    if (to !== undefined) next[to] = text;
  }
  return next;
};

const shiftListeners = new Set<(shift: RowShift) => void>();
/** Radene sist, og oppgaven de hørte til; `undefined` før første utlisting og etter et bytte. */
let listed: { rows: CasRow[]; task: number } | undefined;
/** Raden eleven har slettet, til radene uten den vises. */
let deleted: number | undefined;
/** Det som leses som svaret til en rad, så et nytt øyeblikksbilde kan sammenlignes med det (#146). */
const spokenAnswer = (row: CasRow) => JSON.stringify(answerLines(row, booleanValue(row)?.text));
/** Valgene som endrer svarene i radene. */
const answerSettings = () => {
  const { rounding, answerForm, angleUnit } = docSettings();
  return JSON.stringify([rounding, answerForm, angleUnit]);
};

/** Dokumentet (`documentEpoch`) inntastingen sist fikk fokus for, se `claimFocus`. */
let claimedFor: number | undefined;
// Radene i et annet dokument, på en annen flate eller i en annen oppgave er ikke «før» og «etter»
// for hverandre, så forskjellen regnes ikke ut over byttet.
const forgetListed = () => (listed = deleted = undefined);
onNewDocument(forgetListed);
onSurfaceChange(forgetListed);
/** Er radene dokumentet kom med, kjent? Før det kan en inntasting treffe en av dem. */
let started = false;
// Utkastene følger raden de hører til, i oppgaven og på flaten radene er listet for.
beforeRows((rows, { task, surface }) => {
  const before = listed?.task === task ? listed.rows : undefined;
  const first = !started;
  started = true;
  listed = { rows, task };
  const move = (shift: RowShift) => {
    updateDrafts(task, surface, (all) => moveKeys(all, shift));
    shiftListeners.forEach((listener) => listener(shift));
  };
  if (first) {
    adoptEarly(task, surface, rows.length);
    if (rows.length > 0) shiftListeners.forEach((tell) => tell({ at: 0, delta: rows.length }));
    return;
  }
  if (!before || before === rows) return;
  const gone = deleted;
  deleted = undefined;
  if (gone !== undefined) deletionShifts(before, rows, gone).forEach(move);
  else if (evaluating === 0) rowShifts(before, rows).forEach(move);
});

/** Det CAS-komponentene deler. Lages én gang per `CasPanel`. */
export interface CasCtx {
  /** Lista med radene; `CasLog` setter den. */
  setList: (el: HTMLOListElement) => void;
  drafts: Accessor<Drafts>;
  setDrafts: Setter<Drafts>;
  active: Accessor<number | undefined>;
  setActive: Setter<number | undefined>;
  error: Accessor<RowFailure | undefined>;
  setError: Setter<RowFailure | undefined>;
  substituting: Accessor<number | undefined>;
  setSubstituting: Setter<number | undefined>;
  /** «Flere» ved inntastingen, når den er åpen (`row` er inntastingen). */
  more: Accessor<MenuAt | undefined>;
  setMore: Setter<MenuAt | undefined>;
  /** Radmenyen (høyreklikk, Shift+F10, langt trykk; D344 K2), når den er åpen. */
  rowMenu: Accessor<MenuAt | undefined>;
  setRowMenu: Setter<MenuAt | undefined>;
  /** Åpne radmenyen for rad `row` i punktet (`x`, `y`), om raden har noe i den. */
  openRowMenu: (row: number, x: number, y: number) => void;
  /** Menyen for hvordan raden leses (Definisjon/Likning). */
  reading: Accessor<MenuAt | undefined>;
  setReading: Setter<MenuAt | undefined>;

  count: () => number;
  current: () => number;
  composer: () => number;
  composerFailure: () => RowFailure | undefined;
  text: (row: number) => string;
  changed: (row: number) => boolean;
  enterMode: (row: number) => CasMode;
  modeLabel: (mode: CasMode) => string;

  /** `now`: tastemottakeren i mattefeltet får fokus med en gang, uten MathLives pause (bokstavlista). */
  focusRow: (row: number, now?: boolean) => void;
  /** Piltastene: gå fra rad `from` til `to`, og les opp raden en kommer til. */
  step: (from: number, to: number) => void;
  setDraft: (row: number, value: string | undefined) => void;
  /** Mattefeltet i raden har LaTeX motoren ikke kan lese (`error`), eller kan det igjen. */
  setUnreadable: (row: number, error: unknown, latex?: string) => void;
  /** Det eleven sist skrev i mattefeltet på rad `row`, se `TypedAt`. */
  typedAt: (row: () => number) => TypedAt;
  /** Eleven skal til å skrive på rad `row`. Gir feltet tegnet hører til når det er et annet (`goOn`). */
  beforeTyping: (row: number) => CasMathField | undefined;
  run: (row: number, mode: CasMode, advance: boolean) => void;
  next: (from: number, mode: CasMode) => void;
  /** Regn ut `source` i en ny rad nederst; et uferdig utkast i komponisten blir stående. */
  append: (source: string, mode: CasMode) => void;
  /** Legg merket `letter)` til nederst (bokstavlista, D347); `refocus` gir raden fokus igjen. */
  newSubtask: (letter: string, refocus?: boolean) => void;
  /** Bokstavlista «Start deloppgave» er åpen; `fromChip`: knappen hadde fokus da den ble åpnet. */
  subtaskList: () => { fromChip: boolean } | undefined;
  /** Åpne bokstavlista (knappen og Alt+D), eller lukk den. */
  setSubtaskList: (open: { fromChip: boolean } | undefined) => void;
  /** Sett `text` i inntastingen nederst og markøren etter den; står det alt et utkast der, settes den inn ved markøren. */
  fillComposer: (text: string) => void;
  keys: (event: KeyboardEvent, row: number) => void;
  reference: (row: number, copy: boolean) => void;
  /** Klikk på svar (D342): verdien som ren tekst ved markøren. */
  insertAnswer: (value: Picked) => void;
  remove: (row: number) => Promise<void>;
  show: (row: number, shown: boolean, createSliders?: boolean) => Promise<void>;
  /** Knappen til høyre i raden: neste svarform (= → ≈ → ✓, D337). */
  cycle: (row: number) => Promise<void>;
  interpret: (row: number, choice: Interpretation | undefined) => Promise<void>;
  /** Sjekk i stedet om det raden sier stemmer: `a = 3` blir `a == 3`. */
  check: (row: number, input: string) => Promise<void>;
  /** Raden hører til 3D (`RowOffer`): flytt den dit og bytt til 3D. */
  moveToSpace: (row: number) => Promise<void>;
  /** Raden hører til en annen flate; regn ut `text` i stedet (`RowOffer`). */
  rewrite: (row: number, text: string, mode?: CasMode) => void;
  substitute: (variable: string, value: string) => void;
  moreItems: (row: number) => MenuItem[];
  rowMenuItems: (row: number) => MenuItem[];
  readingItems: (row: number) => MenuItem[];
}

export function createCasController(): CasCtx {
  let list: HTMLOListElement | undefined;
  // `ownedWrite`: fokus som settes tilbake når en dialog lukkes (i dens opprydding), velger raden.
  const [active, setActive] = createSignal<number | undefined>(undefined, { ownedWrite: true });
  const [error, setError] = createSignal<RowFailure>();
  const [subtaskList, setSubtaskList] = createSignal<{ fromChip: boolean } | undefined>(undefined, {
    ownedWrite: true,
  });
  /**
   * Rader der feltets LaTeX ikke kunne leses som tekst, med feilen og LaTeX-en; vises først når
   * raden sendes.
   */
  const unreadable = new Map<number, { reason: unknown; latex?: string }>();
  /**
   * Det eleven sist skrev i mattefeltet på hver rad, også den nederste. Det hører til raden, ikke feltet: raden
   * kan slutte å være et felt og bli det igjen før teksten er klar.
   */
  const typed = new Map<number, { typed: Typed; epoch: number }>();
  const typedAt = (row: () => number): TypedAt => ({
    last: () => typed.get(untrack(row))?.typed,
    keep: (next: Typed | undefined) => {
      if (next) typed.set(untrack(row), { typed: next, epoch: documentEpoch() });
      else typed.delete(untrack(row));
    },
    rowOf: (own: Typed) => {
      for (const [at, held] of typed)
        if (held.typed === own) return held.epoch === documentEpoch() ? at : undefined;
      return undefined;
    },
  });
  const [substituting, setSubstituting] = createSignal<number>();
  const [more, setMore] = createSignal<MenuAt>();
  const [rowMenu, setRowMenu] = createSignal<MenuAt>();
  const [reading, setReading] = createSignal<MenuAt>();
  /** Utregningene kjøres i rekkefølge, så en Enter som kommer tett ikke går tapt. */
  const evaluations = serial();
  /** Operasjoner i køen; radnummeret følger raden når rader settes inn over eller tas bort. */
  const waiting = new Set<Operation>();
  /**
   * Radnummeret til feltet nederst når eleven har gått videre fra rader motoren ikke har svart på;
   * de radene finnes ikke i loggen ennå.
   */
  const [bottom, setBottom] = createSignal<number>();
  /** Raden som feilet etter at eleven gikk videre; den får feltet tilbake (`stop`). */
  let stuck: Operation | undefined;
  /** Når eleven sist skrev i et felt. */
  let lastTyped = 0;
  const moveRow = (shift: RowShift) => (row: number) => movedRow(row, shift);
  /** Raden som sist ble lest opp, med svaret den ble lest med (#146). */
  let lastRead: { row: number; answer?: string } | undefined;
  /** Lesingen med nøkkelen «cas-row» som venter i køen, og raden som var lest før den. */
  /** Radene Enter regner ut nå; de leser svaret sitt selv (`evaluate`). */
  const selfRead = new Set<number>();
  /** Lesingen av radene Enter regner ut; andre rader med nytt svar leses etter dem. */
  let readingSelf: Promise<unknown> = Promise.resolve();
  /** Nye svar som leses med radnummer (`cas-answers`). Raden er `undefined` når den er slettet. */
  interface Answers {
    rows: { row: number | undefined; text: string }[];
    many?: string;
  }
  /** Svarene på Enter som er kunngjort, med nøkkelen de venter i køen med. */
  const ownAnswers = new Map<string, { row: number; said: string }>();
  let nextAnswer = 0;
  /** Svarene det lages tale for, og de som sist ble kunngjort. */
  const speaking = new Set<Answers>();
  let unread: Answers | undefined;
  let pendingRead: { read: typeof lastRead; before: typeof lastRead } | undefined;
  const listener = (shift: RowShift) => {
    const moved = moveRow(shift);
    const readAt = (read: typeof lastRead) => {
      const row = read && moved(read.row);
      return read && row !== undefined ? { ...read, row } : undefined;
    };
    const waits = pendingRead?.read === lastRead;
    lastRead = readAt(lastRead);
    // Lesingen som venter, og den før, følger også med; ellers står en rad eleven aldri hørte igjen
    // som den sist leste (#169).
    if (pendingRead)
      pendingRead = waits ? { read: lastRead, before: readAt(pendingRead.before) } : undefined;
    for (const op of waiting) {
      const row = moved(op.row);
      op.gone ||= row === undefined;
      op.row = row ?? shift.at + 1;
    }
    const follows = <T>(rows: Map<number, T>) => {
      const all = [...rows];
      rows.clear();
      for (const [row, value] of all) {
        const to = moved(row);
        if (to !== undefined) rows.set(to, value);
      }
    };
    // Svarene som venter på å bli lest, sier radnummeret raden har når de leses (#214).
    for (const [key, { row, said }] of [...ownAnswers]) {
      const to = moved(row);
      if (to === row) continue;
      ownAnswers.delete(key);
      if (unannounce(key) && to !== undefined) announceOwn(key, to, said);
    }
    for (const { rows } of new Set([...speaking, ...(unread ? [unread] : [])]))
      for (const said of rows) said.row &&= moved(said.row);
    if (unread && unannounce("cas-answers")) announceAnswers(unread);
    follows(unreadable);
    follows(typed);
    setBottom((row) => (row === undefined ? row : (moved(row) ?? shift.at + 1)));
    setActive((row) => (row === undefined ? row : (moved(row) ?? shift.at + 1)));
    setError((failure) => {
      const row = failure && moved(failure.row);
      return failure && row !== undefined ? { ...failure, row } : undefined;
    });
    const follow = <T extends { row: number }>(at: T | undefined) => {
      const row = at && moved(at.row);
      return at && row !== undefined ? { ...at, row } : undefined;
    };
    setMore(follow);
    setRowMenu(follow);
    setReading(follow);
    setSubstituting((row) => (row === undefined ? row : moved(row)));
  };
  shiftListeners.add(listener);
  onCleanup(() => shiftListeners.delete(listener));

  /**
   * Legg en operasjon på raden i køen; den får radnummeret slik raden står når den kjøres. Er raden
   * slettet før det, gjøres ingenting: nummeret er da en annen rads.
   */
  function queue<T>(
    row: number,
    task: (op: Operation) => Promise<T> | T,
    about: Partial<Operation> = {},
  ): Promise<T | undefined> {
    const op: Operation = { row, gone: false, composed: false, sent: false, ...about };
    waiting.add(op);
    return evaluations(async () => {
      // Radene kommer ved oppstart. Feilet den hentingen, prøves den igjen her, og ved neste Enter.
      if (!started && !op.gone) await refresh();
      flush();
      if (op.gone) return undefined;
      if (started) return task(op);
      // `refresh` har sagt fra om feilen; det skrevne står, for radnummeret er ikke kjent.
      op.sent = false;
      if (op.composed) void stop(op);
      return undefined;
    }).finally(() => {
      waiting.delete(op);
      // Alle radene over feltet nederst finnes nå.
      if (!stuck && ![...waiting].some((other) => other.composed)) setBottom(undefined);
    });
  }

  /** Raden `row` med Enter på vei, om det som står der, er det som ble sendt. */
  const sentOn = (row: number) =>
    [...waiting].find(
      (op) => op.sent && op.row === row && op.latex === typed.get(row)?.typed.latex,
    );

  /** Står det noe som ikke er sendt, på rad `from` eller under den i feltet nederst? */
  const heldFrom = (from: number) =>
    Object.entries(drafts()).some(([row, text]) => Number(row) >= from && text?.trim()) ||
    [...typed].some(([row, held]) => row >= from && held.typed.latex.trim() !== "");

  /**
   * Eleven skriver videre etter Enter, før svaret er kommet: gå til neste rad nå, som svaret ellers
   * ville gjort. Til da står det sendte i feltet. Gir raden eleven står på etterpå.
   */
  function goOn(row: number): number {
    const op = sentOn(row);
    if (!op) return row;
    op.sent = false;
    if (row !== composer()) {
      focusRow(row + 1, true);
      return current();
    }
    toRow(row + 1);
    return row + 1;
  }

  /** La feltet nederst være rad `row`, tomt, før det neste tegnet kommer. */
  function toRow(row: number) {
    // Et utkast som venter der, skal ikke stå foran det eleven skriver nå.
    if (heldFrom(row)) moveAll({ at: row - 1, delta: 1 });
    setBottom(row);
    setActive(undefined);
    flush();
  }

  function beforeTyping(row: number): CasMathField | undefined {
    lastTyped = Date.now();
    const at = goOn(row);
    // Raden som ble valgt i feltet nederst (`append`), er ikke den eleven skriver på.
    if (at === composer()) setActive(undefined);
    if (at === row) return undefined;
    const field = list?.parentElement?.querySelector(`[data-cas-row="${at}"]`);
    return isMathField(field) ? field : undefined;
  }

  /** Raden `op` ble ikke til noe (tom, eller en kommando for visningen): radene under rykker opp. */
  const dropSlot = (op: Operation) => moveAll({ at: op.row - 1, delta: -1 });

  /**
   * Raden nederst feilet. Har eleven gått videre, får raden feltet tilbake med feilen når eleven har
   * en pause i skrivingen, så ingen tegn havner i den. Det som ble skrevet etterpå, regnes ikke ut,
   * men står som utkast på radene under og kommer fram når raden er rettet.
   */
  async function stop(op: Operation) {
    for (const later of waiting) {
      if (later === op || !later.composed || later.row <= op.row) continue;
      if (later.source !== undefined && !later.gone) setDraft(later.row, later.source);
      later.gone = true;
      later.sent = false;
    }
    if (untrack(bottom) === undefined) return;
    stuck = op;
    const done = track();
    while (stuck === op && onScreen() && current() === composer()) {
      const left = lastTyped + PAUSE - Date.now();
      if (left <= 0) break;
      await new Promise((resolve) => setTimeout(resolve, left));
    }
    if (stuck === op) backToStuck();
    done();
  }

  function backToStuck() {
    stuck = undefined;
    setBottom(undefined);
    flush();
  }

  /** Flytt alt som hører til radnumrene på denne flaten: utkastene, det skrevne, køen og menyene. */
  function moveAll(shift: RowShift) {
    setDrafts((all) => moveKeys(all, shift));
    listener(shift);
  }

  // Panelet hører til flaten det ble laget på, og et svar som kommer etter et flatebytte, gjelder
  // fortsatt den. Alle kall til motoren sendes derfor med denne flaten (`onHome`), og utkastene
  // panelet rører, er alltid denne flatens. Bare det som styrer visningen (fokus, feilkort,
  // opplesing), krever at flaten fortsatt vises (`onScreen`), for loggen og radene (`casRows`) er da
  // den andre flatens.
  const home = untrack(() => documentState().surface);
  // Arbeidsflaten bygges på nytt for hver oppgave, så panelet hører også til én oppgave. Ved
  // oppstart kan panelet komme før oppgavelisten (id 0); da er det den første som blir valgt.
  const madeIn = untrack(() => taskList().active);
  const homeTask = () => madeIn || untrack(() => taskList().active);
  const onScreen = () => documentState().surface === home;
  const onHome = <T>(work: () => T) => onSurface(home, work);
  const drafts = () => draftsOf(homeTask(), home);
  const setDrafts = ((update: Drafts | ((all: Drafts) => Drafts)) =>
    updateDrafts(homeTask(), home, update)) as Setter<Drafts>;
  const savedInput = (row: number) => (onScreen() ? casRows()[row - 1]?.input : undefined);

  // Et memo, så det som leser antallet (alle radene, via `current` og `editing`), ikke regnes om når
  // bare innholdet i en rad er endret, som i hvert steg av en draing (E10).
  const count = createMemo(() => casRows().length);
  /** Radnummeret til feltet nederst. */
  const composer = createMemo(() => Math.max(count() + 1, bottom() ?? 0));
  const current = () => Math.min(active() ?? composer(), composer());
  // Lesingen av en rad eleven har forlatt, skal ikke komme etterpå (B29).
  createEffect(current, () => {
    // Lesingen som ble fjernet, hørte eleven aldri; da er det raden før som sist ble lest.
    if (unannounce("cas-row") && pendingRead && pendingRead.read === lastRead) {
      lastRead = pendingRead.before;
    }
    pendingRead = undefined;
  });
  const text = (row: number) => drafts()[row] ?? savedInput(row) ?? "";
  const changed = (row: number) => {
    const draft = drafts()[row];
    return draft !== undefined && draft !== (savedInput(row) ?? "");
  };

  function focusRow(row: number, now = false) {
    // Rader motoren ikke har svart på, har ikke noe felt ennå.
    const at = row > count() ? composer() : Math.max(1, row);
    setActive(at);
    // Raden som hadde fokus, slutter å være et mattefelt nå, ikke etter at det nye feltet har fått
    // fokus: MathLive gir fokuset etter en kort pause, og gir opp om det aktive elementet er byttet.
    flush();
    const field = list?.parentElement?.querySelector<HTMLElement>(`[data-cas-row="${at}"]`);
    field?.focus();
    // Tastene som kommer i pausen, går ellers tapt (Enter rett etter valget i bokstavlista).
    if (now && field) ariaField(field)?.focus();
  }

  function setDraft(row: number, value: string | undefined) {
    setDrafts((all) => {
      const next = { ...all };
      if (value === undefined) delete next[row];
      else next[row] = value;
      return next;
    });
    if (error()?.row === row) setError(undefined);
  }

  const enterMode = (row: number): CasMode => {
    const own = itemAt(casRows(), row - 1)?.mode;
    return own && COMMANDS.includes(own) ? own : "exact";
  };

  function setUnreadable(row: number, reason: unknown, latex?: string) {
    if (reason === undefined) unreadable.delete(row);
    else unreadable.set(row, { reason, latex });
    // Som `setDraft` for lesbar tekst: feilkortet forsvinner når eleven redigerer et felt som
    // fortsatt ikke kan leses, så kildelinja aldri viser noe annet enn feltet (#102).
    const shown = error();
    if (reason !== undefined && shown?.row === row && shown.latex !== latex) setError(undefined);
  }

  /**
   * `typed`: teksten når den nettopp er satt som utkast (Solid 2 viser utkastet først etter
   * oppdateringen). Uten den sendes utkastet, når mattefeltet har gjort sin LaTeX om til tekst.
   */
  function run(row: number, mode: CasMode, advance: boolean, given?: string) {
    lastTyped = Date.now();
    if (stuck && row === composer()) {
      // Raden over feilet og må ordnes først. Skriver eleven raskt videre, står denne som utkast.
      if (!advance) return backToStuck();
      if (heldFrom(row)) toRow(row + 1);
      return;
    }
    if (advance && sentOn(row)) {
      // Enter en gang til før svaret: eleven er på neste rad, og nederst er den tom.
      if (row === composer()) return;
      const to = goOn(row);
      return run(to, mode === enterMode(row) ? enterMode(to) : mode, true);
    }
    // Er utkastet nettopp satt, vises det først etter oppdateringen.
    if (given === undefined) flush();
    const composed = row === composer();
    const own = given === undefined ? typed.get(row)?.typed : undefined;
    const born = documentEpoch();
    const about = { composed, sent: advance, latex: typed.get(row)?.typed.latex };
    if (own?.pending && own.latex.trim() !== "") {
      // Raden får plassen i køen nå, så det som skrives etterpå, kommer etter den.
      void queue(
        row,
        async (op) => {
          await own.pending;
          if (born !== documentEpoch() || op.gone) return;
          const broken =
            own.failed === undefined ? undefined : { reason: own.failed, latex: own.latex };
          if (broken) {
            op.sent = false;
            showUnreadable(op.row, broken);
            return stop(op);
          }
          flush();
          const source = prepare(op.row, own.text ?? "", advance, composed, op);
          if (source !== undefined) await send(op, source);
        },
        about,
      ).catch(fail);
      return;
    }
    const broken = given === undefined ? unreadable.get(row) : undefined;
    if (broken !== undefined) return showUnreadable(row, broken);
    const source = prepare(row, given ?? text(row), advance, composed);
    if (source === undefined) return;
    // En utregning som venter i køen, skal ikke havne i et nytt dokument. Et flatebytte stopper den
    // ikke: kallet går til flaten raden står på, og brukerens inntasting går ikke tapt.
    void queue(row, (op) => (born === documentEpoch() ? send(op, source) : undefined), about).catch(
      fail,
    );

    async function send(op: Operation, source: string) {
      const status = await evaluate(op, source, mode, advance, composed);
      if (composed && status !== "ok" && !op.gone && born === documentEpoch()) void stop(op);
    }
  }

  function showUnreadable(row: number, broken: { reason: unknown; latex?: string }) {
    if (!(broken.reason instanceof EngineFailure)) return fail(broken.reason);
    // Utkastet er den forrige lesbare teksten, ikke det eleven skrev: kilden er feltets LaTeX,
    // vist som formel (#102).
    const { error } = broken.reason;
    setError({
      status: "error",
      ...error,
      start: 0,
      end: 0,
      source: "",
      latex: broken.latex,
      row,
    });
  }

  /**
   * Teksten som skal regnes ut på raden, eller `undefined` når det ikke blir noen rad av den (tom, eller en
   * kommando for visningen). `op`: raden har ventet i køen, og eleven kan ha gått videre fra den.
   */
  function prepare(
    row: number,
    text: string,
    advance: boolean,
    composed: boolean,
    op?: Operation,
  ): string | undefined {
    const passed = op !== undefined && composed && row < composer();
    const none = () => {
      if (op) op.sent = false;
      if (passed) dropSlot(op);
      else focusRow(row);
      return undefined;
    };
    if (text.trim() === "") {
      // En knapp på den tomme raden virker på svaret over.
      if (!advance && composed && row > 1) return `$${row - 1}`;
      // Er raden som feilet, tømt, kommer det som ble skrevet etter den, fram i feltet.
      if (!passed && composed && heldFrom(row + 1)) moveAll({ at: row - 1, delta: -1 });
      return none();
    }
    if (composed && home === "plane" && viewCommand(text, showWindow)) {
      setDraft(row, undefined);
      setError(undefined);
      return none();
    }
    return text;
  }

  /** Neste steg på en rad: svaret føres videre i en ny rad (`$n`). */
  function next(from: number, mode: CasMode) {
    append(mode === "solve" ? `$${from} = 0` : `$${from}`, mode);
  }

  /**
   * Regn ut `source` i en ny rad nederst, som blir den aktive. Et uferdig utkast i komponisten
   * flyttes ett hakk ned, så det ikke havner på den nye raden.
   */
  /**
   * Bokstavlista (Alt+D og «Start deloppgave», D347): motoren legger merket `letter)` til nederst
   * (P3) og sier hvilken rad det ble; grensesnittet sender ikke noe radnummer (review F1). Kallet
   * venter på sin tur i køen. Det som hørte til feltet nederst (utkastet, feilen på det og det som
   * venter i køen, som Enter rett etter valget), flyttes ned under merket. `refocus`: raden som var
   * aktiv, får fokus når merket står der (lista tok det); før det kan MathLive gi opp fokuset fordi
   * loggen tegnes på nytt.
   */
  function newSubtask(letter: string, refocus = false) {
    const born = documentEpoch();
    void evaluations(async () => {
      if (born !== documentEpoch()) return;
      const row = current();
      const inComposer = onScreen() && row === composer();
      evaluating++;
      const result = await change(onHome(() => api.casAddSubtask(letter))).finally(
        () => evaluating--,
      );
      if (!result || born !== documentEpoch()) return;
      if (result.status === "error") {
        if (onScreen()) inform(() => errorText(result), "error");
        if (refocus && onScreen()) focusRow(row);
        return;
      }
      // Lytteren på radene venter mens en utregning pågår, så flyttingen gjøres her (review F4).
      // Utkastene og køen hører til panelets flate, også når en annen flate vises nå.
      const shift: RowShift = { at: result.row.row - 1, delta: 1 };
      moveAll(shift);
      if (onScreen() && (inComposer || refocus)) focusRow(inComposer ? composer() : row);
    }).catch(fail);
  }

  function append(source: string, mode: CasMode) {
    const row = goOn(composer());
    // Det som står i feltet nederst, og det som skrives der mens svaret ventes på, hører til raden under.
    if (heldFrom(row)) moveAll({ at: row - 1, delta: 1 });
    setBottom(row + 1);
    setActive(row);
    const born = documentEpoch();
    void queue(
      row,
      async (op) => {
        if (born !== documentEpoch()) return;
        const status = await evaluate(op, source, mode, false, true);
        if (born !== documentEpoch() || op.gone || status === "ok") return;
        if (!heldFrom(op.row + 1)) return stop(op);
        // Feilet raden, får utkastet plassen tilbake (på flaten det hører til), og feilen sies i en beskjed.
        const failed = error();
        dropSlot(op);
        if (failed && onScreen()) inform(() => errorText(failed), "error");
      },
      { composed: true, source },
    ).catch(fail);
  }

  /**
   * Regn ut raden. Svaret brukes på flaten kallet gjaldt, også når en annen flate vises nå; da rører
   * det bare utkastene. Gir statusen, eller `undefined` når kallet feilet eller dokumentet er byttet.
   * `composed`: raden var feltet nederst da den ble sendt inn (når en annen flate vises nå, er
   * `count()` ikke denne flatens).
   */
  async function evaluate(
    op: Operation,
    source: string,
    mode: CasMode,
    advance: boolean,
    composed: boolean,
  ) {
    const born = documentEpoch();
    const asked = op.row;
    /** Raden slik den står nå, eller `undefined` når den er slettet. */
    const at = () => (op.gone ? undefined : op.row);
    const before = onScreen() ? count() : undefined;
    const fromComposer = before === undefined ? composed : asked === before + 1;
    evaluating++;
    // Raden Enter regner ut, leses av seg selv under; de andre radene som får nytt svar, leses av
    // `answersChanged`.
    selfRead.add(asked);
    let finished = () => {};
    // De andre radene som får nytt svar, leses etter denne (`answersChanged`).
    readingSelf = Promise.all([readingSelf, new Promise<void>((done) => (finished = done))]);
    try {
      const request = canCancel ? ++nextRequest : 0;
      const timer = request
        ? window.setTimeout(() => setSlowRequests((all) => [...all, request]), 1000)
        : undefined;
      const result = await change(onHome(() => api.casEval(asked, source, mode, request))).finally(
        () => {
          evaluating--;
          clearTimeout(timer);
          setSlowRequests((all) => all.filter((n) => n !== request));
        },
      );
      // Svaret er her: fokuset flyttes under, og det som skrives siden, hører til raden det skrives på.
      op.sent = false;
      if (!result || born !== documentEpoch() || op.gone) return undefined;
      const row = op.row;
      const here = onScreen();
      // Et eget verktøy kan erstatte én rad med flere. Utkast og kø følger radene under.
      if (
        result.status === "ok" &&
        here &&
        before !== undefined &&
        !fromComposer &&
        count() > before
      ) {
        moveAll({ at: row, delta: count() - before });
      } else if (
        result.status === "ok" &&
        here &&
        before !== undefined &&
        row < (bottom() ?? 0) &&
        count() - before > 1
      ) {
        // Ga raden nederst flere rader, står det eleven har skrevet siden, under dem.
        moveAll({ at: row, delta: count() - before - 1 });
      }
      // Har brukeren gått videre i mellomtiden, blir markøren stående.
      const stayed = here && current() === row;
      // Raden slik den står nå: utkastet, ellers den lagrede (som svaret er, når flaten ikke vises).
      const now = () =>
        drafts()[row] ??
        (result.status === "ok" ? (savedInput(row) ?? result.row.input) : undefined);
      if (result.status === "error") {
        if (now() === source || now() === undefined) setDraft(row, source);
        if (here) setError({ ...result, source, row });
      } else if (now() === source || now() === result.row.input) {
        // Er raden skrevet videre på, beholdes det nye utkastet.
        setDraft(row, undefined);
        if (fromComposer) {
          // Er det skrevet mer som ikke er gjort om til tekst ennå, hører det til feltet nederst.
          const last = typed.get(row);
          typed.delete(row);
          if (last && last.typed.text === undefined) typed.set(row + 1, last);
        }
      } else if (fromComposer) {
        // Det som ble skrevet i feltet nederst mens svaret ventet, hører til den neste raden: feltet
        // nederst er nå rad `row + 1`.
        const more = drafts()[row];
        setDrafts((all) => {
          const rest = { ...all, [row + 1]: more };
          delete rest[row];
          return rest;
        });
        // Lesefeilen følger utkastet, ellers regner Enter på den nye raden med forrige lesbare tekst (#68).
        const broken = unreadable.get(row);
        unreadable.delete(row);
        if (broken !== undefined) unreadable.set(row + 1, broken);
        const last = typed.get(row);
        typed.delete(row);
        if (last) typed.set(row + 1, last);
      }
      if (stayed) focusRow(advance && result.status === "ok" ? row + 1 : row);
      // Svaret leses opp; feil har sin egen varsling.
      if (here && result.status === "ok") {
        if (fromComposer) {
          queueMicrotask(() => list?.children[row - 1]?.scrollIntoView({ block: "nearest" }));
        }
        const { output, error } = result.row;
        // Svaret og hver ekstra ≈-linje (`sin(1)` med 0.841) leses med «omtrent» når raden viser dem avrundet.
        const lines = answerLines(result.row, booleanValue(result.row)?.text);
        const said = await Promise.all(
          lines.map((line) => speak(line.text, line.sign === "approx")),
        );
        // Merknadene under svaret leses med (Q38); uten navnene fra figuren høres bare tallet.
        // Raden kan ha flyttet seg eller blitt slettet mens talen ble laget (#214).
        const place = at();
        if (place === undefined) return result.status;
        announceRow(place, [
          said.join(", "),
          !output && error ? errorText(error) : undefined,
          ...rowHints(result.row, t, errorText, rowObject(result.row)),
        ]);
      }
      return result.status;
    } finally {
      // Etter at radene fra dette svaret er sammenlignet (effekten kjører før neste makrooppgave).
      setTimeout(() => selfRead.delete(asked));
      finished();
    }
  }

  /** «Rad N: …», eller ingenting når raden ikke har noe å si. */
  function announceRow(row: number, parts: (string | undefined)[], key?: string) {
    const said = sentences(parts);
    const saved = itemAt(untrack(casRows), row - 1);
    const before = lastRead;
    // Også når kunngjøringen er tom (V5: svaret gjentar inntastingen, som feltet leste), er raden
    // den sist leste, og et bytte leser den igjen (#146).
    lastRead = { row, answer: saved && spokenAnswer(saved) };
    if (!said) return;
    if (key === undefined) return announceOwn(`cas-enter-${++nextAnswer}`, row, said);
    announce(`${t("a11y.row", { row })}: ${said}`, key);
    if (key === "cas-row") pendingRead = { read: lastRead, before };
  }

  /** Les svaret på Enter; hvert har sin nøkkel, så flere som kommer tett, leses alle. */
  function announceOwn(key: string, row: number, said: string) {
    ownAnswers.set(key, { row, said });
    announce(`${t("a11y.row", { row })}: ${said}`, key);
  }

  // Byttes avrundingen, svarformen eller vinkelenheten, får radene nye svar. Raden som sist ble
  // lest opp, leses da igjen med det nye svaret, og bare den (#146). Det er byttet som utløser
  // lesingen, ikke et senere øyeblikksbilde (en glider, en redigering). `refresh` venter ut
  // hentingen byttet startet.
  createEffect(answerSettings, (settings, before) => {
    const read = lastRead;
    // Angre og Gjør om henter valgene på nytt; er de like, er det ikke et bytte, og V6 leser radene.
    if (before === undefined || settings === before) return;
    const at = untrack(current);
    void refresh().then(() => {
      // Endret byttet ingen rad, kom ingen nye rader til V6-sammenligningen; da følger den byttet her.
      answeredWith(untrack(answerSettings));
      if (!read) return;
      const saved = itemAt(untrack(casRows), read.row - 1);
      if (lastRead !== read || !untrack(onScreen) || !saved) return;
      if (spokenAnswer(saved) === read.answer) return;
      // Har eleven gått videre siden byttet, også til feltet nederst, leses ikke raden.
      void readRow(read.row, () => lastRead === read && current() === at);
    });
  });

  /**
   * Piltastene: gå fra rad `from` til `to`, og les opp raden en kommer til (B29). Feltet som får
   * fokus, leser inntastingen selv (B15), så kunngjøringen sier bare svaret (V5).
   */
  function step(from: number, to: number) {
    // Opp fra feltet nederst går forbi radene motoren ikke har svart på.
    focusRow(to < from && to > count() && count() > 0 ? count() : to);
    if (current() !== from) void readRow(current(), undefined, false);
  }

  /**
   * Inntastingen og svaret. Er raden skrevet om, leses utkastet, med feilen det har. `still` sier
   * om lesingen fortsatt gjelder når teksten er laget; vanligvis står eleven da på raden. Uten
   * `withInput` leses bare svaret, med tegnet foran («er lik …»).
   */
  async function readRow(row: number, still?: () => boolean, withInput = true) {
    const born = documentEpoch();
    const saved = changed(row) ? undefined : casRows()[row - 1];
    const source = saved?.input ?? text(row);
    // Det tomme feltet nederst har ingenting å lese.
    if (source.trim() === "") return;
    // Et deloppgavemerke står alt i feltets navn.
    const lines = saved ? answerLines(saved, booleanValue(saved)?.text) : [];
    const typed = saved?.subtask
      ? undefined
      : withInput
        ? await speakRow(row, source, lines)
        : await answerOnly(row, source, lines);
    // Er eleven gått videre mens teksten ble laget, leses ikke den forrige raden.
    if (born !== documentEpoch() || !onScreen() || !(still ? still() : current() === row)) return;
    const failed = saved ? saved.error : error()?.row === row ? error() : undefined;
    announceRow(
      row,
      [
        typed,
        failed ? errorText(failed) : undefined,
        ...(saved ? rowHints(saved, t, errorText, rowObject(saved)) : []),
      ],
      "cas-row",
    );
  }

  /**
   * Svaret uten inntastingen (V5). Gjentar svaret bare inntastingen (en definisjon), har feltet alt
   * lest det, og da sies ingenting (som i `a11y_row`).
   */
  async function answerOnly(row: number, source: string, lines: SpokenLine[]) {
    if (lines.length === 0) return undefined;
    const [full, alone] = await Promise.all([
      speakRow(row, source, lines),
      speakRow(row, source, []),
    ]);
    return full === alone ? undefined : spokenLines(lines);
  }

  /** Svarlinjene lest med tegnet foran («er lik …»); en avrundet linje sier «omtrent» selv. */
  async function spokenLines(lines: SpokenLine[]) {
    const said = await Promise.all(
      lines.map(async (line) => {
        const value = await speak(line.text, line.sign === "approx");
        return line.sign === "approx" ? value : `${t(SIGNS[line.sign].lead)} ${value}`;
      }),
    );
    return said.join(", ");
  }

  // En rad som får nytt svar uten Enter i feltet (en annen rad endres, svarform, «Sjekk i stedet»,
  // angre og gjør om), leses med radnummeret, siden `<output>` ikke er en live-region (B15, V6, R1).
  // Fikk raden ny inntasting, leses den med (K1). Raden Enter regner ut, leser seg selv, og en rad
  // med et utkast viser ikke svaret og leses ikke (K2). Er flere enn tre rader endret, telles de
  // som bare fikk nytt svar. Raske endringer (en glider som dras) slås sammen av `announce` med
  // samme nøkkel, så bare det siste svaret leses når det står stille. Mens noe dras, venter
  // sammenligningen til det slippes; da leses radene mot slik de var før draget. Under en animasjon
  // leses ingenting. Byttes avrundingen eller svarformen for dokumentet, leser #146-effekten over raden.
  const sliding = () =>
    document.activeElement?.matches('[role="slider"], input[type="range"]') ?? false;
  function announceAnswers(answers: Answers) {
    unread = answers;
    const rows = answers.rows.flatMap(({ row, text }) =>
      row && text ? [`${t("a11y.row", { row })}: ${text}`] : [],
    );
    const said = [...rows, answers.many].filter(Boolean).join(" ");
    if (said) announce(said, "cas-answers", true);
  }
  let answered: { rows: CasRow[]; epoch: number; task: unknown; settings: string } | undefined;
  let answering = 0;
  function answeredWith(settings: string) {
    if (answered) answered = { ...answered, settings };
  }
  createEffect(
    () => ({ rows: casRows(), held: dragging() }),
    ({ rows, held }) => {
      if (held && answered) return;
      const before = answered;
      const now = {
        rows,
        epoch: untrack(documentEpoch),
        task: untrack(homeTask),
        settings: untrack(answerSettings),
      };
      answered = untrack(onScreen) ? now : undefined;
      // En animasjon endrer svarene hele tiden; glideren sier verdien selv (som main).
      if (!before || !answered || untrack(animating)) return;
      // Et annet dokument, en annen oppgave eller et bytte av svarvalg (#146) er ikke «nye svar».
      if (before.epoch !== now.epoch || before.task !== now.task) return;
      if (before.settings !== now.settings) return;
      const shifts = rowShifts(before.rows, rows);
      if (before.rows.length !== rows.length && shifts.length === 0) return;
      const news: { row: number; saved: CasRow; input: boolean }[] = [];
      before.rows.forEach((old, i) => {
        const row = shifts.reduce<number | undefined>(
          (at, shift) => (at === undefined ? at : movedRow(at, shift)),
          i + 1,
        );
        const saved = row === undefined ? undefined : rows[row - 1];
        if (!saved || row === undefined || selfRead.has(row) || saved.subtask) return;
        if (untrack(() => changed(row))) return;
        const input = saved.input !== old.input;
        if (!input && spokenAnswer(saved) === spokenAnswer(old)) return;
        // Glideren eleven drar, sier verdien selv; raden den står i, leses ikke en gang til.
        if (input && rowObject(saved)?.slider && sliding()) return;
        news.push({ row, saved, input });
      });
      if (news.length === 0) return;
      const turn = ++answering;
      const after = readingSelf;
      // Rader med ny inntasting leses ved navn, de andre telles når de er flere enn tre.
      const written = news.filter((n) => n.input);
      const spelled =
        news.length <= 3
          ? news
          : written.length <= 3 && news.length - written.length > 3
            ? written
            : [];
      const rest = news.length - spelled.length;
      const many = rest > 0 ? t("a11y.rowsChanged", { count: rest }) : undefined;
      // Radnummeret settes inn når svarene kunngjøres: radene kan flytte seg mens talen lages.
      const answers: Answers = { rows: spelled.map(({ row }) => ({ row, text: "" })), many };
      speaking.add(answers);
      void Promise.all(
        spelled.map(async ({ row, saved, input }, i) => {
          const lines = answerLines(saved, booleanValue(saved)?.text);
          const said = input ? await speakRow(row, saved.input, lines) : await spokenLines(lines);
          const failed = saved.error ? errorText(saved.error) : undefined;
          answers.rows[i].text = sentences([said, failed]);
        }),
      )
        .then(async () => {
          await after;
          if (turn === answering && untrack(onScreen)) announceAnswers(answers);
        })
        .finally(() => speaking.delete(answers));
    },
  );

  /**
   * Raden som spør med «Lag glidere» og som Skift+Enter i felt `row` svarer på: raden selv når
   * den er lagret og uendret, eller raden over når feltet nederst er tomt (som knappene der).
   */
  function askingSliders(row: number): number | undefined {
    const asks = (n: number) => (casRows()[n - 1]?.undefinedNames ?? []).length > 0;
    if (row <= count() && !changed(row) && asks(row)) return row;
    if (row === composer() && text(row).trim() === "" && asks(row - 1)) return row - 1;
    return undefined;
  }

  function keys(event: KeyboardEvent, row: number) {
    if (event.isComposing) return;
    // Alt+D: bokstavlista for ny deloppgave. Tasten, ikke tegnet: ⌥D gir ∂ på Mac (P6).
    if (isNewSubtaskKey(event)) {
      event.preventDefault();
      setSubtaskList({ fromChip: false });
      return;
    }
    if (
      createSlidersKey(
        event,
        error()?.row === row ? error() : undefined,
        () => void show(row, true, true),
      )
    ) {
      return;
    }
    const asking = askingSliders(row);
    const plain = !event.ctrlKey && !event.metaKey && !event.altKey;
    if (event.key === "Enter" && event.shiftKey && plain && asking !== undefined) {
      event.preventDefault();
      void show(asking, true, true);
      return;
    }
    if (event.key === "Enter") {
      const mode = event.ctrlKey || event.metaKey ? "numeric" : event.altKey ? "keep" : undefined;
      run(row, mode ?? enterMode(row), true);
    } else if (event.key === "ArrowUp") step(row, row - 1);
    else if (event.key === "ArrowDown") step(row, row + 1);
    else if (event.key === "Escape" && casRows()[row - 1] && changed(row)) discard(row);
    else if (!casRowKeys(ctx, event, row)) return;
    event.preventDefault();
  }

  // Escape tar tilbake den lagrede raden; det forkastede kan hentes igjen. Den nye
  // raden nederst har ingenting å gå tilbake til, og beholder teksten.
  function discard(row: number) {
    const draft = drafts()[row];
    const saved = casRows()[row - 1]?.input;
    setDraft(row, undefined);
    inform(() => t("flow.casDiscarded", { row }), "info", {
      action: {
        label: () => t("flow.undo"),
        run: () => {
          setDrafts((all) => ({ ...all, [row]: draft }));
          if (list?.isConnected) focusRow(row);
        },
      },
      valid: () => drafts()[row] === undefined && casRows()[row - 1]?.input === saved,
    });
  }

  function reference(row: number, copy: boolean) {
    const text = `${copy ? "#" : "$"}${row}`;
    focusRow(current() > row ? current() : composer());
    insert(text);
  }

  /**
   * Klikk på svar (D342): verdien settes inn som ren tekst ved markøren i feltet eleven skrev i,
   * uten kobling til raden. Har ingen rad i denne loggen vært i bruk, går den i feltet nederst.
   */
  function insertAnswer(value: Picked) {
    const field = typingField();
    const own = field?.dataset.casRow !== undefined && list?.parentElement?.contains(field);
    if (own) return insertValue(value.text, field);
    // Fokus kommer fram først ved `focusin`; feltet nederst gis direkte som mål (ikke det som
    // sist hadde tastene, f.eks. en formel i tekstsvaret).
    const row = composer();
    focusRow(row);
    const last = list?.parentElement?.querySelector(`[data-cas-row="${row}"]`);
    if (isMathField(last) || last instanceof HTMLInputElement) insertValue(value.text, last);
  }

  let deleting = false;
  async function remove(row: number) {
    if (deleting) return;
    deleting = true;
    const sent = onHome(() => api.casDelete(row)).then((report) => {
      // Radene uten den vises med neste øyeblikksbilde, og flytter det som hører til de andre.
      if (report && onScreen()) deleted = row;
      else if (report) moveAll({ at: row - 1, delta: -1 });
      return report;
    });
    const report = await change(sent).finally(() => {
      deleting = false;
    });
    // Forsvant det mer enn raden eier, sies det hva, med angre.
    // Er en annen flate kommet fram i mellomtiden, er angre-meldingen og fokuset ikke hennes.
    if (!onScreen()) return;
    const others = report?.dependents ?? [];
    if (report && others.length > 0) {
      const key = others.length === 1 ? "flow.deletedOne" : "flow.deletedMany";
      const values = { name: report.name, count: others.length, others: others.join(", ") };
      informStep(() => t(key, values), report.revision);
    }
    focusRow(row);
  }

  /**
   * Vis eller skjul raden. Går gjennom køen: «Lag glidere» setter inn rader over raden, og det som
   * venter på en rad, skal regnes ut før det og følge raden etter det (U1).
   */
  async function show(row: number, shown: boolean, createSliders = false) {
    await queue(row, async (op) => {
      const result = await change(onHome(() => api.casShow(op.row, shown, createSliders)));
      if (op.gone) return;
      const now = op.row;
      if (result?.status === "error") setError({ ...result, source: text(now), row: now });
      else setError(undefined);
    }).catch(fail);
  }

  async function cycle(row: number) {
    const result = await change(onHome(() => api.casCycle(row)));
    if (result?.status === "error") setError({ ...result, source: text(row), row });
    else setError(undefined);
  }

  /** Velg hvordan raden leses; inntastingen står som den er. */
  async function interpret(row: number, choice: Interpretation | undefined) {
    if (deleting) return;
    const result = await change(onHome(() => api.casInterpret(row, choice)));
    if (result?.status === "error") setError({ ...result, source: text(row), row });
    else setError(undefined);
  }

  /**
   * «Flytt til 3D»: motoren flytter raden til rommet og velger det. Raden står ikke lenger i 2D, så
   * utkastene under den flyttes opp, og fanen byttes til 3D.
   */
  async function moveToSpace(row: number) {
    // Ett klikk om gangen: etter første flytting har neste rad rykket opp til samme nummer.
    if (moving) return;
    moving = true;
    const choice = tabChoice();
    try {
      // Raden legges sist i 3D. Et utkast nederst der (rad etter de lagrede) flyttes ned én, så Enter
      // ikke erstatter den flyttede raden.
      const before = (await onSurface("space", () => api.casRows())).length;
      await onHome(() => api.casMoveToSpace(row));
      updateDrafts(homeTask(), "space", (all) => {
        const next: Drafts = {};
        for (const [key, text] of Object.entries(all)) {
          const at = Number(key);
          next[at > before ? at + 1 : at] = text;
        }
        return next;
      });
    } catch (reason) {
      return fail(reason);
    } finally {
      moving = false;
    }
    setError(undefined);
    setDrafts((all) => {
      const next: Drafts = {};
      for (const [key, text] of Object.entries(all)) {
        const at = Number(key);
        if (at !== row) next[at > row ? at - 1 : at] = text;
      }
      return next;
    });
    afterSpaceMove(choice);
  }

  /** «Mente du: …»: raden regnes ut på nytt med teksten motoren foreslo. */
  function rewrite(row: number, source: string, mode: CasMode = "exact") {
    if (deleting) return;
    setDraft(row, source);
    run(row, mode, false, source);
  }

  /**
   * Gjør den nektede `a = 3` om til `a == 3` (Q13); motoren skriver om teksten som ett angresteg.
   * `input` er teksten eleven så på knappen: er raden en annen nå, gjør motoren ingenting.
   */
  async function check(row: number, input: string) {
    if (deleting) return;
    const born = documentEpoch();
    const task = homeTask();
    const pending = drafts()[row];
    const result = await change(onHome(() => api.casCheck(row, input)));
    if (born !== documentEpoch() || homeTask() !== task || drafts()[row] !== pending) return;
    if (result?.status === "error") setError({ ...result, source: text(row), row });
    else {
      setError(undefined);
      setDraft(row, undefined);
    }
  }

  const readingItems = (row: number): MenuItem[] => {
    const now = casRows()[row - 1]?.interpretation?.reading;
    return (["definition", "equation"] as const).map((choice) => ({
      label: t(choice === "definition" ? "cas.tag.definition" : "cas.tag.equation"),
      checked: now === choice,
      run: () => void interpret(row, choice),
    }));
  };

  function substitute(variable: string, value: string) {
    const row = substituting();
    if (row === undefined) return;
    setSubstituting(undefined);
    const born = documentEpoch();
    onHome(() => api.casSubstitution(row, text(row), variable, value)).then((found) => {
      if (born !== documentEpoch()) return;
      if (!found) return focusRow(row);
      setDraft(found.row, found.source);
      run(found.row, "exact", false, found.source);
    }, fail);
  }

  function fillComposer(value: string) {
    const row = goOn(composer());
    if (text(row).trim() === "") {
      setDraft(row, value);
      focusRow(row);
      return;
    }
    // Et halvferdig utkast går ikke tapt: malen settes inn ved markøren (U6).
    focusRow(row);
    const field = list?.parentElement?.querySelector(`[data-cas-row="${row}"]`);
    if (isMathField(field)) field.insert(withPlaceholders(value, []), { format: "latex" });
  }

  /**
   * E103: inntastingen får fokus når appen starter og når et dokument er laget eller åpnet, så det
   * eleven skriver først, havner i CAS og ikke velger et verktøy (sifrene er hurtigtaster når fokus
   * står i grafikken). Ellers, når panelet bygges på nytt (ny oppgave eller flate), bare om ingenting
   * annet har fokus. En åpen dialog eller meny beholder fokuset. Feltet lages etter at MathLive er
   * lastet, så det ventes på det i noen bilder. Velger eleven noe annet mens det ventes (klikker
   * eller går videre med Tab), gis ventingen opp: da er fokuset elevens valg.
   */
  function claimFocus(always: boolean) {
    stopClaim?.();
    let frames = 0;
    let frame = 0;
    const chosen = (event: Event) => {
      if (event.type === "pointerdown" || (event as KeyboardEvent).key === "Tab") stop();
    };
    const stop = () => {
      cancelAnimationFrame(frame);
      document.removeEventListener("pointerdown", chosen, true);
      document.removeEventListener("keydown", chosen, true);
      stopClaim = undefined;
    };
    const attempt = () => {
      const now = document.activeElement;
      const free = !now || now === document.body;
      if (!onScreen() || (!always && !free)) return stop();
      if (now?.closest('dialog[open], [role="dialog"], [role="menu"]')) return stop();
      const field = list?.parentElement?.querySelector(`[data-cas-row="${composer()}"]`);
      if (field) {
        stop();
        return focusRow(composer());
      }
      if (++frames < 300) frame = requestAnimationFrame(attempt);
      else stop();
    };
    document.addEventListener("pointerdown", chosen, true);
    document.addEventListener("keydown", chosen, true);
    stopClaim = stop;
    frame = requestAnimationFrame(attempt);
  }
  /** Avbryter ventingen i `claimFocus`. */
  let stopClaim: (() => void) | undefined;
  onCleanup(() => stopClaim?.());
  createEffect(documentEpoch, (epoch, before) => {
    // Radene som ventet, hørte til dokumentet som er byttet ut.
    if (before !== undefined) {
      stuck = undefined;
      setBottom(undefined);
    }
    const fresh = epoch !== claimedFor;
    claimedFor = epoch;
    claimFocus(fresh);
  });
  const composerFailure = () => (error()?.row === composer() ? error() : undefined);
  const modeLabel = (mode: CasMode) => t(`cas.mode.${mode}` as Key);

  const ctx: CasCtx = {
    setList: (el) => (list = el),
    drafts,
    setDrafts,
    active,
    setActive,
    error,
    setError,
    substituting,
    setSubstituting,
    more,
    setMore,
    rowMenu,
    setRowMenu,
    openRowMenu: (row, x, y) => {
      if (casRowMenuItems(ctx, row).length) setRowMenu({ x, y, row });
    },
    reading,
    setReading,
    count,
    current,
    composer,
    composerFailure,
    text,
    changed,
    enterMode,
    modeLabel,
    focusRow,
    step,
    setDraft,
    setUnreadable,
    typedAt,
    beforeTyping,
    run,
    next,
    append,
    newSubtask,
    subtaskList,
    setSubtaskList,
    fillComposer,
    keys,
    reference,
    insertAnswer,
    remove,
    show,
    cycle,
    interpret,
    check,
    moveToSpace,
    rewrite,
    substitute,
    moreItems: (row) => [
      ...MORE.map((mode) => ({ label: modeLabel(mode), run: () => run(row, mode, false) })),
      { label: t("cas.mode.substitute"), run: () => setSubstituting(row) },
    ],
    rowMenuItems: (row) => casRowMenuItems(ctx, row),
    readingItems,
  };
  return ctx;
}
