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

/** Antall desimaler etter «Flere desimaler» (`step` 1) eller «Færre desimaler» (`step` −1). */
export function stepDecimals(text: string, step: 1 | -1): number {
  return Math.min(MAX_DECIMALS, Math.max(0, shownDecimals(text) + step));
}
