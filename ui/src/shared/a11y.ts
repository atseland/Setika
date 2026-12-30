// Universell utforming i grensesnittet: kunngjøringer til skjermleser, opplest matematikk,
// mønstre som skiller objekter uten farge, og brukerens ønske om mindre bevegelse.
// Alle beskrivelser lages i Rust (crates/setika-api/src/a11y.rs).
import { createEffect, createMemo, createRoot, createSignal, type Accessor } from "solid-js";
import type { DrawItem, DrawList, ViewId, Viewport } from "../backend/api";
import { inMotion } from "../state/calm";
import { OBJECT_PALETTE } from "../generated/contract";
import type { ObjectDto, ObjectKind } from "../generated/dto";
import { onNewDocument } from "../state/documentScope";
import { objects } from "../state";
import { language, t } from "../i18n";
import { patterns, setPatterns } from "../state/choices";
import { call, logError, track } from "../backend/transport";
import type { A11yObject, A11yView, ResultSign } from "../generated/dto";
export type { A11yObject, A11yView };

export type A11yViewId = ViewId | "graphics3d";

export const a11yApi = {
  // Visningen hører til en flate; utsatte hentinger (timere) skal ikke følge den som vises nå.
  view: (view: A11yViewId, viewport: Viewport) =>
    call("a11y_view", {
      view,
      viewport,
      language: language(),
      surface: view === "graphics3d" ? "space" : "plane",
    }),
  describe: (ids: number[]) => call("a11y_describe", { ids, language: language() }),
  /** En CAS-rad lest opp: inntastingen og svaret (`texts`, med tegnet raden viser foran hver). */
  row: (row: number, input: string, texts: string[], signs: ResultSign[]) =>
    call("a11y_row", { row, input, texts, signs, language: language() }),
  /** `approximate[i]`: raden viser `texts[i]` som avrundet svar (≈); Rust sier «omtrent». */
  speech: (texts: string[], approximate: boolean[] = []) =>
    call("a11y_speech", { texts, language: language(), approximate }),
  /** Valg fra tastaturet; `app` velger flate (plan eller rom). Valget gir samme rad som et klikk. */
  toolPick: (app: string, tool: string, id: number, viewport: Viewport) =>
    call("a11y_tool_pick", {
      tool,
      id,
      viewport,
      surface: app === "threeD" ? "space" : "plane",
    }),
};

// Kunngjøringer.

/** Venter så lenge, så raske endringer leses som én melding. */
const ANNOUNCE_MS = 400;

const [announcement, setAnnouncement] = createSignal("");
export { announcement };

let queued: { message: string; key?: string; last?: boolean }[] = [];
let timer: ReturnType<typeof setTimeout> | undefined;
/** Teksten som står i flaten uten mellomrom til slutt, og tom når den står med. */
let lastRead = "";

/** Meldingene etter hverandre, med punktum mellom, så skjermleseren skiller dem (#222). */
export const separate = (messages: string[]) =>
  messages
    .map((text, i) => (i < messages.length - 1 && !/[.!?…:]$/.test(text) ? `${text}.` : text))
    .join(" ");

/**
 * Les opp `message` høflig. Meldinger med samme `key` erstatter hverandre. En melding med `last`
 * leses etter de andre som kommer i samme pause, også de som kommer etter den (følgene av en
 * endring etter selve endringen).
 */
export function announce(message: string, key?: string, last = false) {
  if (!message || queued.at(-1)?.message === message) return;
  const kept = key ? queued.filter((q) => q.key !== key) : queued;
  // Bare de siste meldingene er interessante.
  queued = [...kept, { message, key, last }].slice(-3);
  clearTimeout(timer);
  timer = setTimeout(() => {
    const ordered = [...queued.filter((q) => !q.last), ...queued.filter((q) => q.last)];
    const text = separate(ordered.map((q) => q.message));
    queued = [];
    // Samme tekst to ganger leses ikke opp uten at innholdet endres. Å tømme det er ikke nok: Edge
    // slår sammen endringene, og NVDA tier (#204). Et usynlig mellomrom til slutt skiller dem.
    const again = text === lastRead;
    lastRead = again ? "" : text;
    setAnnouncement("");
    requestAnimationFrame(() => setAnnouncement(again ? `${text}\u00a0` : text));
  }, ANNOUNCE_MS);
}

/**
 * Ta bort ventende meldinger med `key`, f.eks. lesingen av en rad eleven har forlatt. Sier om
 * noe ble tatt bort, altså aldri lest opp.
 */
export function unannounce(key: string): boolean {
  const before = queued.length;
  queued = queued.filter((q) => q.key !== key);
  if (queued.length === 0) clearTimeout(timer);
  return queued.length < before;
}

/** Beskriv objektene og les dem opp etter `lead`. */
export async function announceObjects(lead: string, ids: number[]) {
  if (ids.length === 0) return;
  try {
    const described = await a11yApi.describe(ids.slice(0, 3));
    const more = ids.length > 3 ? ` ${t("a11y.more", { count: ids.length - 3 })}` : "";
    announce(`${lead} ${described.join(". ")}.${more}`);
  } catch (reason) {
    // Handlingen er utført; bare opplesningen uteble, så det logges uten å avbryte brukeren.
    warned("Kunne ikke beskrive objektene:", reason);
  }
}

/** Noe som ikke er verdt å avbryte brukeren for: loggfør det. */
function warned(what: string, reason: unknown) {
  console.warn(what, reason);
  logError(`${what} ${String(reason)}`);
}

// Opplest matematikk.

const spoken = new Map<string, string>();
const MAX_SPOKEN = 500;
/** Et uttrykk som endres mens noe dras eller animeres, leses først når det har roet seg. */
const SPEECH_SETTLE_MS = 150;
/** Uttrykkene som venter på neste samlede kall, med hvem som venter på hvert. Nøkkelen skiller
    avrundede svar (`approximate`) fra like tekster som ikke er det. */
interface Wanted {
  text: string;
  approximate: boolean;
  waiting: Set<(said: string) => void>;
}
let wanted = new Map<string, Wanted>();
const speechKey = (lang: string, text: string, approximate: boolean) =>
  `${lang} ${approximate ? "≈" : "="} ${text}`;
/** Tidtakeren for neste samlede kall, og løftet om at det regnes som underveis (`track`). */
let batchTimer: ReturnType<typeof setTimeout> | undefined;
let batchDone: (() => void) | undefined;

/**
 * Be om opplesningen av `source` i neste samlede kall. Kallet sendes når det har vært rolig i
 * [`SPEECH_SETTLE_MS`] etter den første forespørselen, så alle formlene som vises samtidig (en hel
 * CAS-logg) går i ett kall, ikke ett hver. Returverdien trekker forespørselen tilbake.
 */
function requestSpeech(source: string, approximate: boolean, done: (said: string) => void) {
  const key = speechKey("", source, approximate);
  let entry = wanted.get(key);
  if (!entry) wanted.set(key, (entry = { text: source, approximate, waiting: new Set() }));
  const { waiting } = entry;
  waiting.add(done);
  if (batchTimer === undefined) {
    batchDone = track();
    batchTimer = setTimeout(() => void flush(), SPEECH_SETTLE_MS);
  }
  return () => {
    waiting.delete(done);
    if (waiting.size === 0 && wanted.get(key) === entry) wanted.delete(key);
  };
}

async function flush() {
  batchTimer = undefined;
  const settled = batchDone;
  batchDone = undefined;
  const batch = wanted;
  wanted = new Map();
  const lang = language();
  const entries = [...batch.values()];
  const texts = entries.map((e) => e.text);
  // Kallet under regnes selv som underveis (`call`).
  if (texts.length === 0) {
    settled?.();
    return;
  }
  const sent = a11yApi.speech(
    texts,
    entries.map((e) => e.approximate),
  );
  settled?.();
  try {
    const said = await sent;
    entries.forEach((entry, i) => {
      if (spoken.size >= MAX_SPOKEN) spoken.clear();
      spoken.set(speechKey(lang, entry.text, entry.approximate), said[i]);
      entry.waiting.forEach((done) => done(said[i]));
    });
  } catch (reason) {
    // Formelen har fortsatt MathML.
    warned("Kunne ikke lage opplest matematikk:", reason);
  }
}

/**
 * Uttrykket i `text` lest opp; `undefined` til svaret har kommet. Forespørslene samles.
 * `approximate`: svaret vises som avrundet (≈); da står «omtrent» med i opplesningen.
 */
export function useSpeech(
  text: Accessor<string | undefined>,
  approximate: Accessor<boolean> = () => false,
): Accessor<string | undefined> {
  const [said, setSaid] = createSignal<string>();
  // Lesingen i beregningen, skrivingen og hentingen i anvendelsen (Solid 2).
  createEffect(
    () => ({ source: text(), lang: language(), moving: inMotion(), rounded: approximate() }),
    ({ source, lang, moving, rounded }) => {
      if (!source) {
        setSaid(undefined);
        return;
      }
      const found = spoken.get(speechKey(lang, source, rounded));
      if (found !== undefined) {
        setSaid(found);
        return;
      }
      // Det som er i bevegelse, leses opp når det står stille.
      if (moving) return;
      let current = true;
      const withdraw = requestSpeech(source, rounded, (value) => current && setSaid(value));
      return () => {
        current = false;
        withdraw();
      };
    },
  );
  return said;
}

/** `approximate`: raden viser svaret som avrundet (≈), så opplesningen sier «omtrent». */
export const speak = async (text: string, approximate = false) => {
  try {
    return (await a11yApi.speech([text], [approximate]))[0];
  } catch (reason) {
    warned("Kunne ikke lage opplest matematikk:", reason);
    return text;
  }
};

/** CAS-raden lest opp; inntastingen som den står når motoren ikke svarer. */
export const speakRow = async (
  row: number,
  input: string,
  lines: { text: string; sign: ResultSign }[],
) => {
  try {
    return await a11yApi.row(
      row,
      input,
      lines.map((line) => line.text),
      lines.map((line) => line.sign),
    );
  } catch (reason) {
    warned("Kunne ikke lage opplest matematikk:", reason);
    return input;
  }
};

// Bevegelse.

const motion = window.matchMedia("(prefers-reduced-motion: reduce)");
const [reducedMotion, setReducedMotion] = createSignal(motion.matches);
motion.addEventListener("change", (e) => setReducedMotion(e.matches));
export { reducedMotion };

// Mønstre.

export { patterns, setPatterns };

/** Strekmønster for hver av fargene i paletten, i fargenes rekkefølge. */
const DASHES: (number[] | null)[] = [null, [9, 5], [2, 4], [12, 4, 2, 4], [16, 6], [5, 3, 5, 9]];
/** Punktmerkene motoren kan tegne (`PointStyle`); punktene får dem etter tur. */
export const SHAPES = ["dot", "square", "diamond", "ring", "cross"] as const;
export type PatternShape = (typeof SHAPES)[number];

/** Merket et objekt har i grafikken når valget står på: streken og/eller punktmerket. */
export interface PatternMark {
  dash: number[] | null;
  shape: PatternShape;
  /** Objektet tegnes med strek (kurve, linje, mangekant …), ikke som punkt. */
  stroke: boolean;
}

/** Nummeret til fargen i paletten, fra 0. */
export function paletteIndex(color: string): number | undefined {
  const found = (OBJECT_PALETTE as readonly string[]).indexOf(color);
  return found < 0 ? undefined : found;
}

/** Slagene som tegnes med strek: de får strekmønsteret til fargen sin. */
const STROKED = new Set<ObjectKind>([
  "function",
  "equation",
  "curve",
  "conic",
  "line",
  "segment",
  "ray",
  "circle",
  "polygon",
  "vector",
  "inequality",
  "locus",
  "arc",
  "sector",
  "line3",
  "segment3",
  "circle3",
  "polygon3",
  "curve3",
]);
/**
 * Merket hvert objekt har når valget står på. Kurver får strek etter fargen i paletten. Punkter
 * har ingen palettfarge (frie punkter er svarte, avhengige grå), så de får punktmerke etter tur
 * etter tur, i rekkefølgen objektene ble laget; et punkt beholder merket så lenge det finnes, så
 * de andre ikke bytter merke når et punkt skjules eller tas bort (U10). Merket er det mønsteret
 * gir; det som faktisk tegnes i 2D, kan være annerledes når eleven har valgt stil selv, og det
 * står i `drawn` (`patterned`).
 */
const shapes = new Map<number, PatternShape>();
onNewDocument(() => shapes.clear());

/** Merket punktet `id` har; et nytt punkt får det første merket som ikke er i bruk. */
function shapeOf(id: number): PatternShape {
  let shape = shapes.get(id);
  if (!shape) {
    const used = new Set(shapes.values());
    shape = SHAPES.find((s) => !used.has(s)) ?? SHAPES[shapes.size % SHAPES.length];
    shapes.set(id, shape);
  }
  return shape;
}

const marks = createRoot(() =>
  createMemo(
    () => {
      const found = new Map<number, PatternMark>();
      if (!patterns()) return found;
      const all = objects();
      const present = new Set(all.map((o) => o.id));
      for (const id of shapes.keys()) if (!present.has(id)) shapes.delete(id);
      for (const o of all) {
        if (o.kind === "point" || o.kind === "point3") {
          const shape = shapeOf(o.id);
          if (o.visible) found.set(o.id, { dash: null, shape, stroke: false });
        } else if (o.visible && STROKED.has(o.kind)) {
          const index = paletteIndex(o.color);
          if (index !== undefined) {
            found.set(o.id, {
              dash: o.solidLine ? null : DASHES[index],
              shape: "dot",
              stroke: true,
            });
          }
        }
      }
      return found;
    },
    { equals: sameMarks },
  ),
);

/**
 * Samme merker for de samme objektene. Under draing gir hvert øyeblikksbilde nye objekter, men
 * sjelden nye merker; da står kartet, så tegningen og radene som leser det, ikke regnes om (E10).
 */
function sameMarks(a: ReadonlyMap<number, PatternMark>, b: ReadonlyMap<number, PatternMark>) {
  if (a.size !== b.size) return false;
  for (const [id, mark] of a) {
    const other = b.get(id);
    // `dash` er en av listene i `DASHES` eller `null`, så samme merke har samme liste.
    if (
      !other ||
      other.shape !== mark.shape ||
      other.stroke !== mark.stroke ||
      other.dash !== mark.dash
    )
      return false;
  }
  return true;
}

/** Det som ble tegnet i 2D sist, per objekt: den endelige stilen, med det eleven selv har valgt. */
const [drawn, setDrawn] = createRoot(() =>
  createSignal<ReadonlyMap<number, PatternMark>>(new Map()),
);
/** Det som sist ble satt i `drawn`; to visninger kan tegne i samme tick, før signalet er oppdatert. */
let drawnLast: ReadonlyMap<number, PatternMark> = new Map();
let drawnKey = "";

/**
 * Merket til objektet `id`, eller `undefined` når valget står av eller objektet ikke har noe. Er
 * objektet tegnet i 2D, er det den endelige stilen som gis, så raden og tegningen viser det samme.
 */
export function patternOf(id: number | null | undefined): PatternMark | undefined {
  if (id === null || id === undefined) return undefined;
  const planned = marks().get(id);
  return planned && (drawn().get(id) ?? planned);
}

/** Merket til et objekt uten mønster: en heltrukken strek, eller en prikk for et punkt. */
export const plainMark = (object: ObjectDto | undefined): PatternMark | undefined =>
  object && {
    dash: null,
    shape: "dot",
    stroke: object.kind !== "point" && object.kind !== "point3",
  };

/**
 * `patternOf` som en ren funksjon over merkene nå. Leses i en effekts beregning, så en visning som
 * slår opp merker i anvendelsen (3D), følger valget, fargene og det som er tegnet i 2D.
 */
export function patternLookup(): (id: number | null | undefined) => PatternMark | undefined {
  const planned = marks();
  if (planned.size === 0) return () => undefined;
  const final = drawn();
  return (id) => {
    if (id === null || id === undefined) return undefined;
    const mark = planned.get(id);
    return mark && (final.get(id) ?? mark);
  };
}

/**
 * Merkene `patterned` bruker, eller `null` når valget står av. Leses i en effekts beregning, så
 * tegningen følger valget og fargene; resultatet gis til `patterned` i anvendelsen.
 */
export function patternMarks(): ReadonlyMap<number, PatternMark> | null {
  return patterns() ? marks() : null;
}

/**
 * Tegnelisten der objekter i ulike farger også har ulike mønstre (`found` fra `patternMarks`).
 * Skriver det som faktisk tegnes til `drawn`, så den kalles i en effekts anvendelse.
 */
export function patterned(
  list: DrawList,
  found: ReadonlyMap<number, PatternMark> | null,
): DrawList {
  if (!found) return list;
  const final = new Map<number, PatternMark>();
  const result: DrawList = {
    items: list.items.map((item): DrawItem => {
      if (!("style" in item) || !("object" in item) || item.object === null) return item;
      const mark = found.get(item.object);
      if (!mark) return item;
      if (item.type === "point") {
        final.set(item.object, mark);
        return mark.shape === "dot" ? item : { ...item, type: "marker", shape: mark.shape };
      }
      // Et punkt med stil eleven har valgt (ring, kors …), tegnes slik og beholder den.
      if (item.type === "marker") {
        final.set(item.object, { ...mark, shape: item.shape });
        return item;
      }
      if (item.type === "polyline" || item.type === "circle" || item.type === "polygon") {
        // Behold strektypen fra grafikken. Fargemønsteret fyller inn automatisk strek.
        const dash = item.style.dash ?? mark.dash;
        final.set(item.object, { ...mark, dash });
        return { ...item, style: { ...item.style, dash } };
      }
      return item;
    }),
  };
  // Raden ved øyet viser det samme som er tegnet. Flere visninger tegner ulike objekter, så det
  // nye legges til det som står.
  const merged = new Map([...drawnLast, ...final]);
  const key = JSON.stringify([...merged]);
  if (key !== drawnKey) {
    drawnKey = key;
    drawnLast = merged;
    setDrawn(merged);
  }
  return result;
}
