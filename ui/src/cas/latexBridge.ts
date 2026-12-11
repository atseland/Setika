// Veien mellom mattefeltets LaTeX og motorens tekstsyntaks (B15, brukerens valg b og c). Dette er
// det eneste stedet som kaller `latex_to_input` og `input_to_latex`. Utkast, filer og angre bruker
// tekstformen; LaTeX finnes bare i feltet.
import { loadMathlive } from "./mathlive";

/**
 * MIDLERTIDIG til R1 (Rust leser LaTeX) er flettet inn: MathLives egne ascii-math-konverteringer.
 * De kjenner ikke norske kommandonavn, desimalkomma eller `:=`, så resultatet er omtrentlig.
 * Slettes sammen med grenen `false` under når `latex_to_input` finnes i `ui/src/generated`.
 */
const ENGINE_READS_LATEX: boolean = false;

/** Feltets LaTeX som tekst motoren leser. Kaster motorens feil (`msg!`-kode) når LaTeX-en ikke kan leses. */
export async function latexToInput(latex: string): Promise<string> {
  if (latex.trim() === "") return "";
  if (!ENGINE_READS_LATEX) return (await loadMathlive()).convertLatexToAsciiMath(latex);
  return "";
}

/**
 * Tekst (innliming, skjermtastaturet, `$n`, en lagret rad uten `inputLatex`) som LaTeX til feltet,
 * lest med vanlig regnerekkefølge. `null`: teksten kan ikke leses; feltet viser den da som tekst.
 */
export async function inputToLatex(text: string): Promise<string | null> {
  if (text.trim() === "") return "";
  if (!ENGINE_READS_LATEX) return (await loadMathlive()).convertAsciiMathToLatex(text);
  return null;
}

/** Tekst feltet viser uendret, for en rad motoren ikke kan gjøre om til LaTeX. */
export const asText = (text: string) =>
  `\\text{${text.replace(/[\\{}$&#^_%~]/g, (c) => (c === "\\" ? "\\textbackslash{}" : `\\${c}`))}}`;
