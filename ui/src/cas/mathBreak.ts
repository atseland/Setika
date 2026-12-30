// Linjebrudd i lange svar. MathML-formler kan ikke brytes av nettleseren, så LaTeX-en deles først
// ved relasjoner og regnetegn på øverste nivå (utenfor parenteser, klammer og brøker) og hver del
// settes som egen formel som kan havne på neste linje.
//
// Delene hører sammen i grupper: én løsning (`x = 0`) er én gruppe. Linja brytes mellom gruppene, og
// inne i en gruppe bare når gruppen alene er bredere enn linja (`fitGroups`).

// Merkene rundt en flate (klikk på svar) teller ikke når det avgjøres om et tegn er et fortegn
// eller om delen har innhold.
import { MARK_LATEX } from "./answerMarks";

/** Kommandoer som en ny linje kan begynne med: sammenligninger og «eller/og». */
const BREAK_BEFORE = new Set([
  "approx",
  "neq",
  "ne",
  "leq",
  "geq",
  "le",
  "ge",
  "lor",
  "land",
  "vee",
  "wedge",
  "equiv",
  "to",
  "rightarrow",
  "Rightarrow",
  "Leftrightarrow",
]);

/** Kommandoer som gjør at et påfølgende + eller − er et fortegn, ikke et regnetegn. */
const OPERATOR =
  /[=<>+\-,([{&]$|\\(?:cdot|times|div|pm|mp|left|to|rightarrow|approx|neq|leq|geq|lor|land)\s*$/;

/** Skillet mellom en klamme og definisjonsmengden. */
const BRACE_END = "\\end{cases},\\;";

/** Deler LaTeX ved øverste nivås relasjoner, + / − og etter komma. Uttrykk
    det ikke er trygt å dele (matriser, løsningsmengder med `\begin`) og uttrykk uten brudd gir ett
    element. */
export function breakLatex(latex: string): string[] {
  if (latex.includes("\\begin") || latex.includes("&") || latex.includes("\\\\")) {
    // Klammen deles aldri, men definisjonsmengden etter den kan stå på neste linje.
    const end = latex.indexOf(BRACE_END);
    if (end < 0) return [latex];
    return [latex.slice(0, end + BRACE_END.length), latex.slice(end + BRACE_END.length)];
  }
  const parts: string[] = [];
  let start = 0;
  let depth = 0;
  let bars = false;
  // Inne i `\{ … \}` deles det ikke etter komma: en liste kan ha tusenvis av elementer.
  let set = 0;
  // Har delen noe annet enn et ledende tegn (→, ≈ …) foran det som skal brytes?
  const hasBody = (end: number) =>
    latex
      .slice(start, end)
      .replace(MARK_LATEX, "")
      .replace(/\\(?:rightarrow|to|approx|checkmark|Rightarrow)\b|[=\s]|\\[ ,;:!]/g, "") !== "";
  const cut = (at: number) => {
    if (depth === 0 && !bars && hasBody(at)) {
      parts.push(latex.slice(start, at));
      start = at;
    }
  };
  for (let i = 0; i < latex.length; i++) {
    const c = latex[i];
    if (c === "\\") {
      const name = /^[A-Za-z]+/.exec(latex.slice(i + 1))?.[0];
      if (name === undefined) {
        i += 1; // `\{`, `\,` …
        if (latex[i] === "{") set += 1;
        else if (latex[i] === "}") set -= 1;
        // `uttrykk,\; mengde`: definisjonsmengden kan stå på neste linje.
        if (latex[i] === ";" && latex[i - 2] === ",") cut(i + 1);
        continue;
      }
      if (name === "left") {
        depth += 1;
        i += name.length;
        // Skilletegnet etter \left hører til kommandoen.
        if (latex[i + 1] === "\\")
          i += 1 + (/^[A-Za-z]+/.exec(latex.slice(i + 2))?.[0].length ?? 1);
        else i += 1;
        continue;
      }
      if (name === "right") {
        depth -= 1;
        i += name.length;
        if (latex[i + 1] === "\\")
          i += 1 + (/^[A-Za-z]+/.exec(latex.slice(i + 2))?.[0].length ?? 1);
        else i += 1;
        continue;
      }
      // `… \quad (k \in \mathbb{Z})`: tillegget etter svaret kan stå på neste linje.
      if (BREAK_BEFORE.has(name) || name === "quad") cut(i);
      i += name.length;
      continue;
    }
    if (c === "{" || c === "(" || c === "[") depth += 1;
    else if (c === "}" || c === ")" || c === "]") depth -= 1;
    else if (c === "|") bars = !bars;
    else if (c === "=" || c === "<" || c === ">") cut(i);
    // `x = 4, y = -1`; `,\;` deles etter mellomrommet (over).
    else if (c === "," && set === 0 && !latex.startsWith("\\;", i + 1)) cut(i + 1);
    else if (
      (c === "+" || c === "-") &&
      !OPERATOR.test(latex.slice(start, i).replace(MARK_LATEX, "").trimEnd())
    )
      cut(i);
  }
  parts.push(latex.slice(start));
  return parts;
}

/** Slutter delen med komma? Da begynner et nytt uttrykk etter den. */
export const endsWithComma = (part: string) => /,(?:\\;)?\s*$/.test(part);

/** Delene fra `breakLatex` samlet i grupper som holdes på én linje når de får plass: en ny gruppe
    begynner ved «eller/og», ved tillegget etter `\quad` og etter komma. */
export function breakGroups(parts: string[]): string[][] {
  const groups: string[][] = [];
  for (const [i, part] of parts.entries()) {
    const starts = /^\s*\\(?:lor|land|vee|wedge|quad)(?![A-Za-z])/.test(part);
    if (i === 0 || starts || endsWithComma(parts[i - 1])) groups.push([part]);
    else groups[groups.length - 1].push(part);
  }
  return groups;
}

/** Blokken som bestemmer linjebredden rundt `node`. En `inline-block` (`.math`) hoppes over: den vokser
    med innholdet, så det som er for bredt, ville alltid fått plass i den. */
export function lineBlock(node: Element): HTMLElement | null {
  let block = node.parentElement;
  while (block && getComputedStyle(block).display.startsWith("inline")) block = block.parentElement;
  return block;
}

/** Bredden på linja `node` står i. */
function lineWidth(node: Element): number {
  const block = lineBlock(node);
  if (!block) return 0;
  const css = getComputedStyle(block);
  return (
    block.clientWidth - Number.parseFloat(css.paddingLeft) - Number.parseFloat(css.paddingRight)
  );
}

/** Lar gruppene i `root` som alene er bredere enn linja, brytes inni seg (`.math-loose`), og begynne på en ny linje. De måles
    her og ikke med `inline-block`: WebKit regner en rot for bred der og gir luft etter gruppen. */
export function fitGroups(root: Element) {
  for (const group of root.querySelectorAll<HTMLElement>(".math-group")) {
    group.classList.remove("math-loose");
    const room = lineWidth(group);
    if (room > 0 && group.offsetWidth > room + 1) group.classList.add("math-loose");
  }
}
