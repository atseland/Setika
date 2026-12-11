// Veien mellom mattefeltets LaTeX og motorens tekstsyntaks (B15, brukerens valg b og c). Dette er
// det eneste stedet som kaller `latex_to_input` og `input_to_latex`. Utkast, filer og angre bruker
// tekstformen; LaTeX finnes bare i feltet.
import type { InputLatex, LatexInput } from "../generated/dto";
import { call } from "../transport";

/** Feltets LaTeX som tekst motoren leser. Kaster motorens feil (`latex.*`) når LaTeX-en ikke kan leses. */
export async function latexToInput(latex: string): Promise<string> {
  if (latex.trim() === "") return "";
  return (await call<LatexInput>("latex_to_input", { latex })).text;
}

/**
 * Tekst (innliming, skjermtastaturet, `$n`, en rad uten `inputLatex`) som LaTeX til feltet, lest
 * med vanlig regnerekkefølge og dokumentets navn. `null`: motoren kan ikke gjøre den om; feltet
 * viser den da som tekst.
 */
export async function inputToLatex(text: string): Promise<string | null> {
  if (text.trim() === "") return "";
  return (await call<InputLatex>("input_to_latex", { text })).latex;
}

/**
 * `^` og `~` kan ikke skrives `\^` og `\~` i tekstmodus: MathLive leser dem som aksenter og
 * sluker tegnet etter, så feltet viste «Løs(x^» for teksten «Løs(x^2 = ». Samme skrivemåte som
 * `escape_text` i `skolecas-expr/src/latex.rs`.
 */
const TEXT_ESCAPES: Record<string, string> = {
  "\\": "\\textbackslash{}",
  "^": "\\textasciicircum{}",
  "~": "\\textasciitilde{}",
};

/** Tekst feltet viser uendret, for en rad motoren ikke kan gjøre om til LaTeX. */
export const asText = (text: string) =>
  `\\text{${text.replace(/[\\{}$&#^_%~]/g, (c) => TEXT_ESCAPES[c] ?? `\\${c}`)}}`;
