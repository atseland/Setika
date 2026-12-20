// Tall i tekst fra grensesnittet: tusenskille etter språket, men desimaltegnet er alltid punktum
// (docs/ARCHITECTURE.md, «Desimaltegnet er punktum»). Bruk denne i stedet for Intl.NumberFormat.
import type { Language } from "../state/choices";

const locale = (lang: Language) => (lang === "en" ? "en-GB" : "nb-NO");

/** `n` formatert for språket `lang`, med punktum som desimaltegn. */
export function formatNumber(
  n: number,
  lang: Language,
  options?: Intl.NumberFormatOptions,
): string {
  return new Intl.NumberFormat(locale(lang), options)
    .formatToParts(n)
    .map((part) => (part.type === "decimal" ? "." : part.value))
    .join("");
}
