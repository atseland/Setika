// Hvordan en glider skrives som tekst: grenser og verdier med ekte minustegn, og uten flyttallstøy.
import type { CasRow } from "../backend/api";

/** Minustegnet er det ekte (−), som i matematikken. */
export const minus = (value: number) => String(value).replace("-", "−");

/** Verdien til en glider, uten støy fra flyttall (`0.30000000000000004` blir `0.3`). */
export const sliderValueText = (value: number) => minus(Number(value.toPrecision(12)));

/** Glidene en rad eier som `a = 3, b = 1` (visningsnavn og verdi), eller `undefined` uten glidere. */
export function rowSliderValues(row: Pick<CasRow, "rowSliders">): string | undefined {
  const sliders = row.rowSliders ?? [];
  if (sliders.length === 0) return undefined;
  return sliders.map((s) => `${s.name} = ${sliderValueText(s.slider.value)}`).join(", ");
}
