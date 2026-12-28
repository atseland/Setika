// Mattefeltet sett utenfra: hjelpere for kode som skriver i eller leser fra et felt uten å vite om
// det er et `<input>` eller CAS-feltets `<math-field>` (forslag, hjelp, skjermtastaturet).
import type { MathfieldElement } from "mathlive";
import { partNames, type LivePlace } from "./liveSpeech";

/**
 * `<math-field>` slik `components/math/MathField.tsx` setter det opp: `text` er tekstformen motoren leser
 * (utkastet), og `setText` setter tekst fra programmet (innliming, `$n`, hjelpen, e2e-testene).
 */
export interface CasMathField extends MathfieldElement {
  text: string;
  /** Ferdig når feltet viser teksten som matte. */
  setText: (text: string) => Promise<void>;
  /** Feltet det eleven skriver nå, hører til: dette, eller neste rads når Enter venter på svaret. */
  typingField: () => CasMathField;
}

export const isMathField = (node: unknown): node is CasMathField =>
  node instanceof HTMLElement && node.localName === "math-field" && "setText" in node;

/**
 * Elementet skjermleseren står i (E74): i et mattefelt er det MathLives tastemottaker i
 * skyggetreet (`role=textbox`), ikke `<math-field>`. MathLive gir bare navnet videre dit, så
 * rollen og tilstandene for fullføringslisten settes der. Ellers feltet selv.
 */
export function ariaField(field: Element): HTMLElement | undefined {
  if (!isMathField(field)) return field instanceof HTMLElement ? field : undefined;
  return field.shadowRoot?.querySelector<HTMLElement>(".ML__keyboard-sink") ?? undefined;
}

/** ID-referansene feltene bruker, og egenskapen som setter dem som elementer. */
const REFS = {
  "aria-describedby": "ariaDescribedByElements",
  "aria-activedescendant": "ariaActiveDescendantElement",
  "aria-controls": "ariaControlsElements",
} as const;
export type AriaRef = keyof typeof REFS;

/**
 * Setter en ID-referanse på elementet skjermleseren står i. ID-er når ikke inn i et skyggetre,
 * så i et mattefelt settes elementene selv (ARIA-refleksjon), og bare de som finnes nå.
 */
export function setAriaRef(field: Element, name: AriaRef, ids: readonly string[]) {
  const target = ariaField(field);
  if (!target) return;
  if (target === field) {
    if (ids.length) target.setAttribute(name, ids.join(" "));
    else target.removeAttribute(name);
    return;
  }
  const found = ids.flatMap((id) => document.getElementById(id) ?? []);
  if (name === "aria-activedescendant") target.ariaActiveDescendantElement = found[0] ?? null;
  else target[REFS[name]] = found.length ? found : null;
}

/** ID-ene `setAriaRef` satte, lest fra elementet skjermleseren står i. */
export function ariaRef(field: Element, name: AriaRef): string[] {
  const target = ariaField(field);
  if (!target) return [];
  if (target === field) return (target.getAttribute(name) ?? "").split(" ").filter(Boolean);
  const value =
    name === "aria-activedescendant"
      ? [target.ariaActiveDescendantElement]
      : (target[REFS[name]] ?? []);
  return value.flatMap((element) => (element?.id ? [element.id] : []));
}

/** Setter en vanlig ARIA-tilstand (`aria-expanded`, `aria-invalid`) der skjermleseren står. */
export function setAria(field: Element, name: string, value: string | undefined) {
  const target = ariaField(field);
  if (!target) return;
  if (value === undefined) target.removeAttribute(name);
  else target.setAttribute(name, value);
}

/**
 * Feltet som tekst, og markøren i den: MathLives ascii-math, godt nok for ordet og kommandoen ved
 * markøren (forslagene og hjelpen). Ascii-math skiller bokstaver med mellomrom («F a k t»); de
 * fjernes, så navnene står slik eleven skrev dem.
 *
 * MathLive gir et utsnitt som krysser en gren uten strukturen: med markøren i eksponenten ble `e^x`
 * til `ex`, som er starten på `exp` (#155). Grenene markøren står i, skrives derfor med tegnet
 * foran og parenteser rundt: `e^(x`.
 */
export function textAround(field: MathfieldElement): { value: string; caret: number } {
  const text = (from: number, to: number) => asTyped(field.getValue(from, to, "ascii-math"));
  let start = field.position;
  let end = start;
  let before = "";
  let rest = "";
  for (;;) {
    const branch = branchAt(field, end);
    if (!branch) break;
    const { starts, at, parent } = branch;
    const inside = starts.map((from, i) => [from, (starts[i + 1] ?? parent) - 1] as const);
    const other = ([from, to]: readonly [number, number]) => `(${text(from, to)})`;
    const earlier = inside.slice(0, at).map(other).join("");
    const later = inside
      .slice(at + 1)
      .map(other)
      .join("");
    before = `${earlier}${opening(field, branch)}(${text(inside[at][0], start)}${before}`;
    rest = `${rest}${text(end, inside[at][1])})${later}`;
    start = starts[0] - 1;
    end = parent;
  }
  before = text(0, start) + before;
  rest += text(end, field.lastOffset);
  return { value: before + rest, caret: before.length };
}

/** Der markøren står i formelen, og delene den gikk ut av siden `previous`, innerst først. */
export function livePlace(field: MathfieldElement, previous: number | undefined): LivePlace {
  const named = ({ at, parent }: Branch) =>
    partNames(field.getElementInfo(parent)?.latex ?? "", at);
  const here = branchAt(field, field.position);
  const out: LivePlace["out"] = [];
  let left =
    previous === undefined || Number.isNaN(previous) ? undefined : branchAt(field, previous);
  while (left && left.parent !== here?.parent) {
    out.push(named(left).whole);
    left = branchAt(field, left.parent);
  }
  return { inside: here && named(here).inside, out };
}

/** Grenen en posisjon står i: hvor grenene i atomet begynner, hvilken det er, og atomets posisjon. */
interface Branch {
  starts: number[];
  at: number;
  parent: number;
}

/**
 * Grenen (eksponent, indeks, teller, nevner, rot …) `offset` står i, eller `undefined` på øverste
 * nivå. Grenene står før atomet de hører til, og hver begynner med en tom posisjon.
 */
function branchAt(field: MathfieldElement, offset: number): Branch | undefined {
  const depth = (o: number) => field.getElementInfo(o)?.depth ?? 0;
  const level = depth(offset);
  if (level <= depth(0)) return undefined;
  const isStart = (o: number) => depth(o) === level && !field.getElementInfo(o)?.latex;
  let parent = offset + 1;
  while (parent <= field.lastOffset && depth(parent) >= level) parent++;
  const starts: number[] = [];
  for (let o = parent - 1; o > 0 && depth(o) >= level; o--) if (isStart(o)) starts.unshift(o);
  const at = starts.filter((o) => o <= offset).length - 1;
  return at < 0 || parent > field.lastOffset ? undefined : { starts, at, parent };
}

/** Tegnet foran grenen. `*` skiller en rot eller et tallverdi-tegn fra navnet foran. */
function opening(field: MathfieldElement, { at, parent }: Branch) {
  const latex = field.getElementInfo(parent)?.latex ?? "";
  if (latex.startsWith("_") && at === 0) return "_";
  if (latex.startsWith("^") || latex.startsWith("_")) return "^";
  return latex.startsWith("\\frac") && at > 0 ? "/" : "*";
}

/** Står markøren i en indeks? Den er en del av navnet (`x_max`), så der foreslås ingen kommandoer. */
export function inSubscript(field: MathfieldElement): boolean {
  const branch = branchAt(field, field.position);
  return branch !== undefined && opening(field, branch) === "_";
}

const asTyped = (ascii: string) => ascii.replace(/(?<=\p{L}) (?=\p{L})/gu, "");

/** LaTeX for en tekst med plassholdere (`from..to` i `text`) fra motoren, til `insert`. */
export function withPlaceholders(text: string, placeholders: readonly [number, number][]) {
  let latex = "";
  let at = 0;
  for (const [from, to] of [...placeholders].sort((a, b) => a[0] - b[0])) {
    latex += escape(text.slice(at, from)) + "\\placeholder{}";
    at = to;
  }
  return latex + escape(text.slice(at));
}

/**
 * Tekst som LaTeX tegn for tegn: navn, tall og parenteser som i feltet, spesialtegnene med `\`.
 * Mellomrom faller bort, som når de skrives i feltet (F5).
 */
const escape = (text: string) =>
  text.replace(/[\\{}$&#%~ ]/g, (c) => (c === " " ? "" : c === "\\" ? "\\backslash " : `\\${c}`));

/** Markørens plass på skjermen, til forslagslista. */
export function caretBox(field: MathfieldElement): DOMRect | undefined {
  return field.getElementInfo(Math.max(0, field.position))?.bounds;
}
