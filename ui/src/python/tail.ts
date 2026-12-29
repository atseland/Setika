// Den siste delen av en lang utskrift.

/** Mest tekst som holdes i resultatfeltet og lagres fra en kjøring. Eldre utskrift fjernes. */
export const MAX_CHARS = 200_000;

/** De siste `max` tegnene av `text`, fra en hel linje når det finnes et linjeskift der. */
export function tailOf(text: string, max: number): string {
  if (text.length <= max) return text;
  const from = text.length - max;
  if (text[from - 1] === "\n") return text.slice(from);
  const line = text.indexOf("\n", from) + 1;
  if (line > 0 && line < text.length) return text.slice(line);
  // Én lang linje: ikke midt i et surrogatpar.
  const code = text.charCodeAt(from);
  return text.slice(code >= 0xdc00 && code <= 0xdfff ? from + 1 : from);
}

/** Samler tekst og holder bare de siste `max` tegnene. */
export function createTail(max: number) {
  let text = "";
  let cut = false;
  const trim = () => {
    cut ||= text.length > max;
    text = tailOf(text, max);
  };
  return {
    add(more: string) {
      text += more;
      // Kuttes sjelden, så hvert tillegg ikke kopierer alt.
      if (text.length > 2 * max) trim();
    },
    /** Teksten, og om noe foran er borte. */
    read() {
      trim();
      return { text, cut };
    },
    clear() {
      text = "";
      cut = false;
    },
  };
}
