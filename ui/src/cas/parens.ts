// CAS-feltet lukker parentesen eleven åpner (#47, eierens valg D387): `(` gir `()` med markøren
// mellom. Reglene for `)`, Backspace, markert tekst og innhold til høyre er agentens forslag.
// MathLives `smartFence` brukes ikke; den ødela kommandonavn (`mathlive.ts`). Parentesene er vanlige
// tegn i feltet, så reglene leser bare det som står der, og gjelder også en lagret eller innlimt rad.
// Ren modul uten DOM, testet i `ui/unit/parens.test.ts`.
import type { Spot } from "./exponentExit";

type At = (offset: number) => Spot;

/** Det en ny `(` kan stå rett foran og likevel få en `)`: slutten av en parentes, og skilletegn. */
const BEFORE = new Set([")", "]", "\\rbrack", "\\rbrace", "\\}", ",", ";"]);

/** Grenen `caret` står i: første og siste posisjon (den første er tom). */
function branch(caret: number, last: number, at: At): { from: number; to: number } {
  const { depth } = at(caret);
  const starts = (o: number) => at(o).depth === depth && at(o).latex === "";
  let from = caret;
  while (from > 0 && !starts(from)) from--;
  let to = caret;
  while (to < last && at(to + 1).depth >= depth && !starts(to + 1)) to++;
  return { from, to };
}

/** `(` minus `)` på grenens eget nivå. */
function surplus(caret: number, last: number, at: At): number {
  const { depth } = at(caret);
  const { from, to } = branch(caret, last, at);
  let open = 0;
  for (let o = from + 1; o <= to; o++) {
    if (at(o).depth !== depth) continue;
    if (at(o).latex === "(") open++;
    else if (at(o).latex === ")") open--;
  }
  return open;
}

/** Tegnet rett til høyre på samme nivå; `undefined` sist i grenen. */
function next(caret: number, last: number, at: At): Spot | undefined {
  return branch(caret, last, at).to > caret ? at(caret + 1) : undefined;
}

/**
 * Får `(` skrevet ved `caret` en `)`? Ikke når det står innhold rett til høyre (eleven setter
 * parentes rundt noe som finnes), og ikke når `)` alt står der uten partner.
 */
export function closes(caret: number, last: number, at: At): boolean {
  const right = next(caret, last, at);
  if (!right) return surplus(caret, last, at) >= 0;
  return (
    right.depth === at(caret).depth && BEFORE.has(right.latex) && surplus(caret, last, at) >= 0
  );
}

/**
 * Hopper `)` skrevet ved `caret` over den som står der? Bare når hver `(` som er åpen ved markøren,
 * får sin `)` til høyre. Parenteser som åpnes lenger til høyre, teller ikke (`f(x|)+g(y`).
 */
export function stepsOver(caret: number, last: number, at: At): boolean {
  if (next(caret, last, at)?.latex !== ")") return false;
  const { depth } = at(caret);
  const { from, to } = branch(caret, last, at);
  // `(` og `)` uten partner på samme side av markøren.
  const unmatched = (start: number, end: number) => {
    let [opened, closed] = [0, 0];
    for (let o = start; o <= end; o++) {
      if (at(o).depth !== depth) continue;
      if (at(o).latex === "(") opened++;
      else if (at(o).latex === ")") {
        if (opened > 0) opened--;
        else closed++;
      }
    }
    return { opened, closed };
  };
  const { opened } = unmatched(from + 1, caret);
  return opened > 0 && unmatched(caret + 1, to).closed >= opened;
}

/** Står markøren i et tomt par, `(|)`? */
export function inEmptyPair(caret: number, last: number, at: At): boolean {
  return caret > 0 && at(caret).latex === "(" && next(caret, last, at)?.latex === ")";
}

/**
 * Står markøren sist i en parentes motoren har skrevet som én blokk (`\left(…\right)`, rundt en
 * brøk)? Da går `)` ut av den.
 */
export function endsBlock(caret: number, last: number, at: At): boolean {
  if (at(caret).depth === 0 || next(caret, last, at) || surplus(caret, last, at) > 0) return false;
  return caret < last && /^\\left\s*\(/.test(at(caret + 1).latex);
}

/** Det funksjonene under bruker av MathLives felt. */
type Field = {
  position: number;
  lastOffset: number;
  selection: { ranges: [number, number][] };
  selectionIsCollapsed: boolean;
  getElementInfo(offset: number): { depth?: number; latex?: string } | undefined;
  getValue(from: number, to: number, format: "latex"): string;
  executeCommand(command: "moveAfterParent" | "deleteBackward"): boolean;
  insert(text: string, options: { format: "latex"; selectionMode: "after" }): boolean;
  dispatchEvent(event: Event): boolean;
};

const spotsOf =
  (field: Field): At =>
  (offset) => {
    const info = field.getElementInfo(offset);
    return { depth: info?.depth ?? 0, latex: info?.latex ?? "" };
  };

/** Si fra at markøren eller teksten er endret, som ved inntasting. */
const touched = (field: Field) => field.dispatchEvent(new Event("input", { bubbles: true }));

/** Går utvalget over leddene i én gren? Ellers er det ikke noe å sette parentes rundt. */
function whole(at: At, from: number, to: number): boolean {
  const { depth } = at(from);
  if (at(to).depth !== depth) return false;
  for (let o = from + 1; o <= to; o++) {
    if (at(o).depth < depth || (at(o).depth === depth && at(o).latex === "")) return false;
  }
  return true;
}

/**
 * Skriv `(` eller `)` etter reglene over, fra tastaturet og skjermtastaturet. Gir `true` når tasten
 * er tatt; ellers skriver MathLive tegnet.
 */
export function typeParen(field: Field, key: string): boolean {
  if (key !== "(" && key !== ")") return false;
  const at = spotsOf(field);
  const write = (latex: string) => field.insert(latex, { format: "latex", selectionMode: "after" });
  if (!field.selectionIsCollapsed) {
    if (key === ")" || field.selection.ranges.length !== 1) return false;
    const [a, b] = field.selection.ranges[0];
    const [from, to] = [Math.min(a, b), Math.max(a, b)];
    const marked = field.getValue(from, to, "latex");
    if (/^\\placeholder(?:\{\}|\[\]\{\})?$/.test(marked)) {
      write("()");
      field.position -= 1;
    } else if (whole(at, from, to)) write(`(${marked})`);
    else return false;
    return true;
  }
  const caret = field.position;
  if (key === "(") {
    if (!closes(caret, field.lastOffset, at)) return false;
    write("()");
    field.position -= 1;
    return true;
  }
  if (stepsOver(caret, field.lastOffset, at)) field.position = caret + 1;
  else if (endsBlock(caret, field.lastOffset, at)) field.executeCommand("moveAfterParent");
  else return false;
  touched(field);
  return true;
}

/** Backspace i et tomt par fjerner begge parentesene, som ett steg i angre. `true`: tasten er tatt. */
export function deleteEmptyPair(field: Field): boolean {
  const caret = field.position;
  if (!field.selectionIsCollapsed || !inEmptyPair(caret, field.lastOffset, spotsOf(field)))
    return false;
  field.selection = { ranges: [[caret - 1, caret + 1]] };
  field.executeCommand("deleteBackward");
  touched(field);
  return true;
}
