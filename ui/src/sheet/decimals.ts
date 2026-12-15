/** Flest desimaler et regnearkformat kan ha (som lista «Desimaler» og motoren). */
export const MAX_DECIMALS = 15;

/**
 * Antall desimaler en celle viser nå, lest av teksten motoren skrev (ingen formatering i
 * TypeScript): sifrene etter punktum i tallet eller mantissen. Tekst uten desimaler gir 0.
 */
export function shownDecimals(text: string): number {
  const mantissa = text.split("·10^")[0] ?? "";
  const match = /\d\.(\d+)/.exec(mantissa);
  return match?.[1]?.length ?? 0;
}

/** Antall desimaler etter «Flere desimaler» (`step` 1) eller «Færre desimaler» (`step` −1). */
export function stepDecimals(text: string, step: 1 | -1): number {
  return Math.min(MAX_DECIMALS, Math.max(0, shownDecimals(text) + step));
}
