// Delt tilstand for autoforslag og kommandohjelp: hvilke felt som har forslag, hva brukeren nylig
// har valgt, og om hjelpen er framme.
import { createSignal } from "solid-js";
import { helpApi, type Field } from "./helpApi";
import { drill, panels, setDrill, showPanel } from "./layout";
import { fail } from "./state";
import { recentHelp, setRecentHelp } from "./choices";
import { isMathField, textBeforeCaret, withPlaceholders, type CasMathField } from "./cas/field";

/** Et felt med forslag: et vanlig `<input>` eller CAS-feltets `<math-field>` (B15). */
export type TextTarget = HTMLInputElement | CasMathField;

/** Feltene med autoforslag er merket `data-complete="<felt>"`. */
export const fieldInput = (node: unknown): TextTarget | undefined =>
  (node instanceof HTMLInputElement || isMathField(node)) &&
  node.dataset.complete &&
  !node.closest("dialog")
    ? node
    : undefined;

export const fieldOf = (input: TextTarget) => input.dataset.complete as Field;

/**
 * Teksten forslagene og hjelpen leser, og markøren i den. I mattefeltet er det stykket fram til
 * markøren som tekst, så markøren står sist.
 */
export function textAt(input: TextTarget): { value: string; caret: number } {
  if (input instanceof HTMLInputElement) {
    return { value: input.value, caret: input.selectionStart ?? input.value.length };
  }
  const value = textBeforeCaret(input);
  return { value, caret: value.length };
}

const MOST_RECENT = 10;

export const recent = recentHelp;

export function remember(id: string) {
  setRecentHelp([id, ...recent().filter((r) => r !== id)].slice(0, MOST_RECENT));
}

export interface HelpRequest {
  /** Kommandoen som skal vises først. */
  topic?: string;
  /** Feltet hjelpen ble åpnet fra; eksempler settes inn der. */
  origin?: TextTarget;
  /** Satt når hjelpen åpnes fra Python-editoren: bare Python-kategorien vises, og eksempler settes inn der. */
  python?: { query: string; insert: (code: string) => void };
}

export const [helpRequest, setHelpRequest] = createSignal<HelpRequest>();

let last: TextTarget | undefined;
export const touched = (input: TextTarget) => void (last = input);

/** Vis hjelpen, for kommandoen under markøren når den åpnes fra et felt. */
export async function openHelp(input?: TextTarget) {
  const origin = input ?? (last?.isConnected ? last : undefined);
  let topic: string | undefined;
  if (input) {
    try {
      const { value, caret } = textAt(input);
      const found = await helpApi.commandAt(value, caret);
      topic = found?.name;
    } catch (reason) {
      fail(reason);
    }
  }
  setHelpRequest({ topic, origin });
}

/** Vis hjelpen for Python-editoren, med ordet ved markøren som søk. */
export function openPythonHelp(query: string, insert: (code: string) => void) {
  setHelpRequest({ python: { query, insert } });
}

/** Settes mens koden selv skriver i et felt, så det ikke regnes som inntasting. */
export let writing = false;

/** Erstatt `from`..`to` og la panelet få vite om det, som ved inntasting. */
export function write(input: HTMLInputElement, text: string, from: number, to: number) {
  writing = true;
  try {
    input.setRangeText(text, from, to, "end");
    input.dispatchEvent(new Event("input", { bubbles: true }));
  } finally {
    writing = false;
  }
}

/**
 * Mattefeltet: bytt ut `back` tegn foran markøren med `text`, der `placeholders` (fra..til i
 * `text`) blir plassholdere; den første merkes. Feltet får vite det som ved inntasting.
 */
export function writeMath(
  field: CasMathField,
  text: string,
  placeholders: readonly [number, number][],
  back: number,
) {
  writing = true;
  try {
    const at = field.position;
    if (back > 0) field.selection = { ranges: [[Math.max(0, at - back), at]] };
    field.insert(withPlaceholders(text, placeholders), {
      format: "latex",
      selectionMode: placeholders.length > 0 ? "placeholder" : "after",
    });
    field.dispatchEvent(new Event("input", { bubbles: true }));
  } finally {
    writing = false;
  }
}

const frame = () => new Promise((done) => requestAnimationFrame(done));

function mainInput(field: Field) {
  // Utforsk (`algebra`) er borte; det som hørte til der, skrives i CAS.
  const selector: Record<Field, string> = {
    algebra: 'math-field[data-complete="cas"]',
    cas: 'math-field[data-complete="cas"]',
    calculator: 'input[data-complete="calculator"]',
    sheet: 'input[data-complete="sheet"]',
  };
  // I CAS er det den tomme raden nederst.
  return fieldInput([...document.querySelectorAll(selector[field])].at(-1));
}

/**
 * Feltet et eksempel settes inn i når hjelpen ikke er åpnet fra et felt. Utforsk (`algebra`) er
 * borte, og CAS tar alt den tok, så et eksempel derfra går til CAS.
 */
export function exampleField(fields: Field[]): Field {
  const [first] = fields;
  return first === "algebra" ? "cas" : first;
}

/** Sett en eksempellinje inn i feltet den hører til, og vis panelet hvis det er skjult. */
export async function insertLine(line: string, to: Field, origin?: TextTarget) {
  const field = to === "algebra" ? "cas" : to;
  // CAS skjuler inntastingen mens Verditabell eller Steg for steg er åpen.
  if (field === "cas" && drill() !== undefined) {
    setDrill(undefined);
    await frame();
  }
  const same = origin?.isConnected && fieldOf(origin) === field;
  let input = same ? origin : mainInput(field);
  if (!input) {
    if (!panels().includes(field)) showPanel(field);
    await frame();
    input = mainInput(field);
  }
  if (!input) return;
  input.focus();
  const text = field === "sheet" ? `=${line}` : line;
  if (isMathField(input)) return input.setText(text);
  write(input, text, 0, input.value.length);
  input.setSelectionRange(text.length, text.length);
}
