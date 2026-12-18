// Navnet et eksportert program og bildene fra det får (D343): etter oppgaven og deloppgaven, som
// `oppgave1-d.py`. Navnet må bestå Rusts sjekk (`setika_doc::valid_python_file_name`): bokstaver,
// sifre, `_` og `-`, høyst 40 tegn før punktumet.

/** Lengste stamme Rust godtar (`MAX_STEM_CHARS`). */
const MAX_STEM = 40;

/** Stammen uten filtype: oppgavenavnet med små bokstaver, uten mellomrom og tegn som ikke kan stå
 * i et filnavn, og `-d` for deloppgaven. `program` når navnet ikke har noe brukbart. */
export function programStem(task: string, letter: string): string {
  const suffix = letter === "" ? "" : `-${letter}`;
  const kept = task
    .normalize("NFC")
    .toLowerCase()
    .match(/[\p{L}\p{N}_-]/gu);
  const base = (kept ?? []).slice(0, MAX_STEM - suffix.length).join("") || "program";
  return base + suffix;
}

/** Filnavnet programmet eksporteres med. */
export const programFile = (task: string, letter: string) => `${programStem(task, letter)}.py`;
