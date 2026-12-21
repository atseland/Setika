// Tekstsvar med matte (D341): formlene lagres som LaTeX inne i teksten, `\(…\)`, og settes med
// MathML når svaret vises. En skråstrek eleven skriver i vanlig tekst lagres som `\\`, så den aldri
// kan starte en formel. Motoren lagrer teksten som den er (`answer_set`); bare grensesnittet leser
// formlene. Agentens valg (sporet `besvarelse`, 2026-12-18), ført i docs/besvarelse.md.

/** En bit av et svar: vanlig tekst (med linjeskift) eller en formel som LaTeX. */
export type Piece = { kind: "text"; text: string } | { kind: "math"; latex: string };

/** Bitene i det lagrede svaret `stored`. Tomme tekstbiter tas ikke med. */
export function parseAnswer(stored: string): Piece[] {
  const pieces: Piece[] = [];
  let text = "";
  let i = 0;
  const flushText = () => {
    if (text) pieces.push({ kind: "text", text });
    text = "";
  };
  while (i < stored.length) {
    const c = stored[i];
    if (c !== "\\") {
      text += c;
      i++;
      continue;
    }
    const next = stored[i + 1];
    if (next === "\\") {
      text += "\\";
      i += 2;
    } else if (next === "(") {
      // Formelen går til første `\)` som ikke er en del av en kommando (`\\)` er `\\` og `)`).
      let j = i + 2;
      let latex = "";
      let closed = false;
      while (j < stored.length) {
        if (stored[j] === "\\") {
          if (stored[j + 1] === ")") {
            closed = true;
            break;
          }
          latex += stored.slice(j, j + 2);
          j += 2;
        } else {
          latex += stored[j];
          j++;
        }
      }
      if (!closed) {
        // En formel uten slutt er tekst, så ingenting av det eleven skrev forsvinner.
        text += stored.slice(i);
        break;
      }
      flushText();
      if (latex) pieces.push({ kind: "math", latex });
      i = j + 2;
    } else {
      // En skråstrek som ikke er lagret av oss: tekst som den står.
      text += c;
      i++;
    }
  }
  flushText();
  return pieces;
}

/** Svaret slik det lagres. Tomme formler tas ikke med. */
export function serializeAnswer(pieces: Piece[]): string {
  return pieces
    .map((p) =>
      p.kind === "text" ? p.text.replaceAll("\\", "\\\\") : p.latex ? `\\(${p.latex}\\)` : "",
    )
    .join("");
}

/** Linjene i svaret, hver som biter; en formel står alltid på én linje. */
export function answerLines(stored: string): Piece[][] {
  const lines: Piece[][] = [[]];
  for (const piece of parseAnswer(stored)) {
    if (piece.kind === "math") {
      lines[lines.length - 1].push(piece);
      continue;
    }
    piece.text.split("\n").forEach((text, i) => {
      if (i > 0) lines.push([]);
      if (text) lines[lines.length - 1].push({ kind: "text", text });
    });
  }
  return lines;
}

/** LaTeX for tegn som ble skrevet før MathLive var lastet (E123): tegnene med egen mening i LaTeX
 * står som tegnene selv, så formelen alltid kan vises. `^` og `_` står, som når de skrives i feltet. */
export function typedLatex(typed: string): string {
  return typed.replace(/[\\{}#%&$~]/g, (c) =>
    c === "\\" ? "\\backslash " : c === "~" ? "\\sim " : `\\${c}`,
  );
}
