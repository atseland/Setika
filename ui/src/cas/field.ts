// Mattefeltet sett utenfra: hjelpere for kode som skriver i eller leser fra et felt uten å vite om
// det er et `<input>` eller CAS-feltets `<math-field>` (forslag, hjelp, skjermtastaturet).
import type { MathfieldElement } from "mathlive";

/**
 * `<math-field>` slik `components/math/MathField.tsx` setter det opp: `text` er tekstformen motoren leser
 * (utkastet), og `setText` setter tekst fra programmet (innliming, `$n`, hjelpen, e2e-testene).
 */
export interface CasMathField extends MathfieldElement {
  text: string;
  /** Ferdig når feltet viser teksten som matte. */
  setText: (text: string) => Promise<void>;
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
 */
export function textAround(field: MathfieldElement): { value: string; caret: number } {
  const before = asTyped(field.getValue(0, field.position, "ascii-math"));
  const rest = asTyped(field.getValue(field.position, field.lastOffset, "ascii-math"));
  return { value: before + rest, caret: before.length };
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
