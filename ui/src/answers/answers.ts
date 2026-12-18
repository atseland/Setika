// Besvarelsen (docs/besvarelse.md, D341): elevens svar per oppgave og deloppgave, ●/○ per rad og
// utsnittet til figurene. Motoren eier alt (crates/setika-api/src/assignments/answers.rs); her ligger bare
// utkastene som ikke er sendt ennå. Besvarelsen viser alle oppgavene, så alt adresseres med
// oppgavens id (`source`) og bokstav, uten å bytte oppgave.
//
// Å miste elevens svartekst er den verste feilen i denne funksjonen. Et utkast sendes litt etter at
// eleven skrev, og alltid før oppgavebytte, sletting, lagring, åpning og lukking
// (`onPendingEdits`). Avviser motoren det, står utkastet igjen i feltet, og byttet stopper.
import { createSignal } from "solid-js";
import { createDraft, type Draft } from "./draft";
import {
  leavingDocument,
  onNewDocument,
  onPendingEdits,
  onUnsentEdits,
} from "../state/documentScope";
import type { Bounds, SurfaceKind, TaskList } from "../generated/dto";
import { checkBeforeClosing } from "../python/store";
import { change, followingEngine, onEngineRestart, refresh, setTaskList, taskList } from "../state";
import { call, EngineFailure } from "../backend/transport";
import { selectTaskNow } from "../document/tasks";

/** Figuren i besvarelsen og PDF-en, i CSS-piksler (`FIGURE_W` i delivery.rs, D341). */
export const FIGURE_W = 340;
export const FIGURE_H = 255;

/**
 * Lesingen ble sendt fra oppgaven som var valgt før et bytte, og motoren avviste den
 * (`rpc::check_task`). Panelet bygges på nytt for den nye oppgaven og henter igjen, så det er ingen
 * feil å melde.
 */
export const outdated = (reason: unknown) =>
  reason instanceof EngineFailure && reason.error.code === "task.notActive";

/** `source` er oppgaven kallet gjelder, også når en annen er valgt. */
export const answerApi = {
  attach: (source: number, kind: "sheet" | "python", enabled: boolean) =>
    change(call("answer_attachments", { source, [kind]: enabled })),
  /** `bounds` mens eleven justerer; `fitted` viser det tilpassede selv om et valgt er lagret. */
  figure: (
    source: number,
    letter: string | null,
    widthPx: number,
    heightPx: number,
    bounds: Bounds | null = null,
    fitted = false,
  ) => call("answer_figure", { source, letter, widthPx, heightPx, bounds, fitted }),
  setFigure: (source: number, letter: string | null, bounds: Bounds | null) =>
    call("answer_set_figure", { source, letter, bounds }),
  deleteImage: (source: number, letter: string | null, id: string) =>
    change(call("answer_delete_image", { source, letter, id })),
  addImage: (source: number, letter: string | null, base64: string, alt: string) =>
    change(call("answer_add_image", { source, letter, base64, alt })),
};

/** Utkastet til ett svarfelt; tidtaker, sending og avvisning ligger i `draft.ts`. */
interface Field {
  task: number;
  /** Oppgavens plass i fanerekken da feltet ble laget, for `moveDrafts`. */
  place: number;
  letter: string;
  draft: Draft<string>;
}

const key = (task: number, letter: string) => `${task}:${letter}`;

/** Feltene som har eller nylig har hatt et utkast som ikke er bekreftet, per oppgave og bokstav. */
const fields = new Map<string, Field>();
/** Økes når et utkast endres, så feltene viser det nye. */
const [version, setVersion] = createSignal(0);
const touched = () => setVersion((n) => n + 1);

/** Feltet for `letter` i oppgaven `task`; opprettes ved første skriving. */
function fieldFor(task: number, letter: string): Field {
  const id = key(task, letter);
  const existing = fields.get(id);
  if (existing) return existing;
  const field: Field = {
    task,
    place: taskList().tasks.findIndex((t) => t.id === task),
    letter,
    draft: createDraft<string>({
      // Oppgaven står i kallet; finnes den ikke lenger, avviser motoren det, og utkastet står.
      send: async (text) => {
        const list = await call("answer_set", { source: task, letter: letter || null, text });
        setTaskList(list);
      },
      confirmed: (text) => {
        confirmed.set(id, text);
        confirmations++;
      },
      changed: touched,
      settled: () => {
        if (field.draft.value === undefined && fields.get(id) === field) fields.delete(id);
        // Dokumentet er blitt ulagret; vis det i topplinjen.
        void refresh();
      },
    }),
  };
  fields.set(id, field);
  return field;
}

/** Utkastet til `letter` i oppgaven `task`, hvis det finnes et som ikke er bekreftet. */
export function draftOf(task: number, letter: string): string | undefined {
  version();
  return fields.get(key(task, letter))?.draft.value;
}

/** Feilen motoren ga på utkastet til `letter` i `task`, hvis det ble avvist. */
export function failureOf(task: number, letter: string): unknown {
  version();
  return fields.get(key(task, letter))?.draft.failure;
}

const hasDrafts = () => [...fields.values()].some((f) => f.draft.value !== undefined);

/** Svarene som er bekreftet av motoren etter at besvarelsen sist ble hentet. Feltet viser dem til
 * neste henting, så det ikke hopper tilbake til den gamle teksten et øyeblikk. */
const confirmed = new Map<string, string>();
/** Økes for hvert bekreftet svar; en henting som startet før, er eldre enn svaret. */
let confirmations = 0;
export const confirmationCount = () => confirmations;

/** Svaret slik motoren har det nå: det bekreftede, ellers `fallback` fra siste henting. */
export function confirmedOr(task: number, letter: string, fallback: string): string {
  version();
  return confirmed.get(key(task, letter)) ?? fallback;
}

/** En ny henting av besvarelsen er vist; de bekreftede svarene står der nå. */
export const viewArrived = () => confirmed.clear();

/** Hvor mange ganger hvert felt er skrevet i; et tilbud om å angre en sletting gjelder til neste. */
const writes = new Map<string, number>();
const writesTo = (id: string) => writes.get(id) ?? 0;

/**
 * Eleven har skrevet `text` i svarfeltet til `letter` i oppgaven `task`. Sendes litt senere. Under
 * et bytte stenges feltet (`leavingDocument`); kommer noe likevel, tas det ikke imot, for det ville
 * gått tapt.
 */
export function writeAnswer(task: number, letter: string, text: string): boolean {
  if (leavingDocument()) return false;
  checkBeforeClosing();
  const id = key(task, letter);
  writes.set(id, writesTo(id) + 1);
  fieldFor(task, letter).draft.write(text);
  return true;
}

/** Send utkastet `id` nå. Feiler med motorens melding når det avvises; da står det igjen. */
const send = (id: string): Promise<void> => fields.get(id)?.draft.flush() ?? Promise.resolve();

/** Send alle utkastene nå og vent til motoren har dem. Feiler hvis et avvises. */
export async function flushAnswers(): Promise<void> {
  const results = await Promise.allSettled([...fields.keys()].map(send));
  const refused = results.find((r): r is PromiseRejectedResult => r.status === "rejected");
  if (refused) throw refused.reason;
}

/**
 * Slett svaret til `letter` (et svar uten merke). Gir, når det er slettet, en sjekk på om angring
 * fortsatt gjelder: bare til noe nytt er skrevet for bokstaven, ellers ville angringen skrevet over
 * det nye.
 */
export async function deleteAnswer(
  task: number,
  letter: string,
  text: string,
): Promise<(() => boolean) | undefined> {
  if (!writeAnswer(task, letter, "")) return undefined;
  const id = key(task, letter);
  try {
    await send(id);
  } catch {
    // Utkastet (tom tekst) står; skriv tilbake det eleven hadde, så ingenting går tapt.
    writeAnswer(task, letter, text);
    return undefined;
  }
  const after = writesTo(id);
  return () => {
    version();
    return writesTo(id) === after;
  };
}

/**
 * Ta rad `row` i oppgaven `task` med i besvarelsen (●) eller ut av den (○). Ett angresteg på radens
 * flate, så oppgaven velges først: angre skal treffe den oppgaven eleven ser at endret seg. Gir
 * `false` når oppgaven ikke kunne velges.
 */
export async function include(
  task: number,
  surface: SurfaceKind,
  row: number,
  input: string,
  included: boolean,
) {
  if (task !== taskList().active && !(await selectTaskNow(task))) return false;
  await change(call("cas_include", { row, input, included, surface }));
  return true;
}

// Lagring, åpning, oppgavebytte og lukking venter på svarene; et nytt dokument starter uten utkast.
// Utkastene sendes før dokumentet byttes (`flushEdits`), og et bytte stopper hvis de avvises.
onPendingEdits(flushAnswers);
// Utkastene står til motoren har bekreftet dem, også de den avviste.
onUnsentEdits(hasDrafts);
onNewDocument(() => {
  // Her er utkastene alt sendt: et bytte stopper når de avvises, og feltene tar ikke imot tekst
  // mens det pågår (`whileLeaving`). Det som står igjen, er bekreftet. Unntaket er hentingen etter
  // en ny motor i webappen: dokumentet er det samme, og utkastene er flyttet (`moveDrafts`).
  if (!followingEngine()) {
    for (const field of fields.values()) field.draft.discard();
    fields.clear();
  }
  confirmed.clear();
  writes.clear();
  touched();
});

/**
 * Webappen: motoren stoppet, og den nye har gitt oppgavene nye id-er (`followNewEngine` i
 * `state/recovery.ts`). Utkastene ville ellers blitt slettet i stillhet, eller sendt med en id motoren ikke
 * kjenner, så Lagre, Ny og Åpne feilet. Kopien har oppgavene i samme rekkefølge, så hvert utkast går
 * til oppgaven på samme plass og sendes på nytt. Finnes ikke plassen (kopien var eldre enn en ny
 * oppgave), går det til oppgaven den nye motoren har valgt, synlig i feltet der.
 */
function moveDrafts(after: TaskList) {
  if (!hasDrafts()) return;
  const moved = [...fields.values()];
  fields.clear();
  for (const old of moved) {
    const text = old.draft.value;
    old.draft.discard();
    if (text === undefined) continue;
    const task = after.tasks[old.place]?.id ?? after.active;
    const there = fields.get(key(task, old.letter));
    const earlier = there?.draft.value;
    there?.draft.discard();
    fields.delete(key(task, old.letter));
    // To utkast til samme felt: ingen tekst forsvinner.
    fieldFor(task, old.letter).draft.write(earlier === undefined ? text : `${earlier}\n${text}`);
  }
  confirmed.clear();
  touched();
}
onEngineRestart(moveDrafts);
