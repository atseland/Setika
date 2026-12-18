/** Flest desimaler et regnearkformat kan ha (som lista «Desimaler» og motoren). */
export const MAX_DECIMALS = 15;

/**
 * Antall desimaler en celle viser nå, lest av teksten motoren skrev (ingen formatering i
 * TypeScript): sifrene etter punktum. På standardform (`1.23·10^-4`) er det desimalene tallet ville
 * hatt skrevet ut (6), ikke mantissens, ellers ga «Flere desimaler» `0.000`. Tekst uten desimaler
 * gir 0.
 */
export function shownDecimals(text: string): number {
  const at = text.indexOf("·10^");
  const mantissa = at < 0 ? text : text.slice(0, at);
  const digits = /\d\.(\d+)/.exec(mantissa)?.[1]?.length ?? 0;
  const exponent = at < 0 ? 0 : Number.parseInt(text.slice(at + 4), 10);
  return Math.max(0, digits - (Number.isNaN(exponent) ? 0 : exponent));
}

/** Det knappene trenger av den aktive cellen. */
export interface DecimalsCell {
  text: string;
  decimals: number | null;
}

/**
 * Antall desimaler knappene går ut fra: det lagrede formatet når cellen har et, ellers det cellen
 * viser. Formatet gjelder hele markeringen, så en tom celle eller en tekstoverskrift som første
 * celle må ikke lese 0 fra teksten (da ga to trykk på «Flere desimaler» én desimal begge gangene).
 */
export function currentDecimals(cell: DecimalsCell | undefined): number {
  return cell?.decimals ?? shownDecimals(cell?.text ?? "");
}

/** Antall desimaler etter «Flere desimaler» (`step` 1) eller «Færre desimaler» (`step` −1). */
export function stepDecimals(cell: DecimalsCell | undefined, step: 1 | -1): number {
  return Math.min(MAX_DECIMALS, Math.max(0, currentDecimals(cell) + step));
}
