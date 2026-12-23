// Den loddrette aksen i diagrammene fra regnearket (#78, #93): runde steg og plass til aksetallene.

/** Aksen fra `low` til `high` med steget `step`, og tallene den skal ha. */
export interface Axis {
  low: number;
  high: number;
  ticks: number[];
}

/** Flest steg aksen deles i; et rundt steg gir fire til seks. */
const MOST_STEPS = 6;

/**
 * En akse som rommer `low` til `high` (med 0, for diagrammene starter i 0), delt i steg på 1, 2
 * eller 5 ganger en tierpotens, med endene på et helt antall steg. Tallene har ikke flyttallsrusk
 * (`0.30000000000000004`).
 */
export function niceAxis(low: number, high: number): Axis {
  let lo = Math.min(low, 0);
  let hi = Math.max(high, 0);
  if (!(Number.isFinite(lo) && Number.isFinite(hi))) return { low: 0, high: 1, ticks: [0, 1] };
  if (lo === hi) hi = lo + 1;
  const power = Math.floor(Math.log10((hi - lo) / MOST_STEPS));
  for (const exponent of [power, power + 1]) {
    for (const m of [1, 2, 5]) {
      const step = m * 10 ** exponent;
      const first = Math.floor(lo / step + 1e-9);
      const last = Math.ceil(hi / step - 1e-9);
      if (last - first > MOST_STEPS) continue;
      // Tallet leses fra desimalform, så 0.1 · 3 blir 0.3, også for svært små steg (`toFixed`
      // tåler bare 100 desimaler).
      const at = (k: number) => Number(`${k * m}e${exponent}`);
      const ticks = Array.from({ length: last - first + 1 }, (_, i) => at(first + i));
      // Nær det største flyttallet kan steget eller enden bli uendelig; da passer ikke steget.
      const covers = ticks[0] <= lo && ticks[ticks.length - 1] >= hi;
      if (!(Number.isFinite(step) && ticks.every(Number.isFinite) && covers)) continue;
      lo = ticks[0];
      hi = ticks[ticks.length - 1];
      return { low: lo, high: hi, ticks };
    }
  }
  return { low: lo, high: hi, ticks: [lo, hi] };
}

/**
 * Øvre anslag for bredden av `text` i en skrift på `size` enheter: hvert tegn regnes som det
 * bredeste sifferet i skriftene diagrammet kan stå i (0.648 em i Atkinson Hyperlegible Next, 0.715 em
 * i OpenDyslexic). Anslaget måler ikke, så det virker også i utskriftskopien, der ingenting har høyde.
 */
export function textWidth(text: string, size: number): number {
  return text.length * size * 0.72;
}
