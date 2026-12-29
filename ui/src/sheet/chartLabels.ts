// Plasseringen av tallene i diagrammene i regnearket («Vis verdier», B30), og linjestykkene. Ren geometri i viewBox-
// enhetene til `SheetChart`: tallet står vannrett når det får plass i bredden, ellers stående, og
// inni søylen når den er lang nok, ellers utenfor. Får det ikke plass med lesbar skrift, gis `null`
// (diagrammet sier da fra). Teksten selv lages i Rust, så skjerm, PDF og Excel har samme tall.

export interface Label {
  text: string;
  /** Midten av tallet. */
  cx: number;
  cy: number;
  /** Plassen tallet tar, etter eventuell dreiing. */
  width: number;
  height: number;
  size: number;
  /** Stående, lest nedenfra og opp. */
  rotate: boolean;
}

/** Søylen fra `from` (nullinjen eller segmentet under) til `to` (enden), i y-retningen nedover. */
export interface Bar {
  x: number;
  width: number;
  from: number;
  to: number;
  text: string;
}

/** Omtrentlig tegnbredde for sifre, som andel av skriftstørrelsen. */
const CHAR = 0.6;
const MAX_SIZE = 13;
const MIN_SIZE = 9;

type Fit = Omit<Label, "cx" | "cy">;

/** Største lesbare skrift teksten får i `width` × `height`; vannrett går foran stående. */
export function fit(text: string, width: number, height: number): Fit | null {
  const long = Math.max(text.length, 1) * CHAR;
  const flat = Math.min(MAX_SIZE, width / long, height);
  if (flat >= MIN_SIZE)
    return { text, size: flat, rotate: false, width: long * flat, height: flat };
  // Dreiing hjelper bare når det er bredden som mangler; i en lav søyle står tallet heller utenfor.
  if (long * MIN_SIZE <= width) return null;
  const up = Math.min(MAX_SIZE, width, height / long);
  if (up >= MIN_SIZE) return { text, size: up, rotate: true, width: up, height: long * up };
  return null;
}

/** Tallet på en søyle: inni ved enden, ellers like utenfor. */
export function barLabel(bar: Bar): Label | null {
  const cx = bar.x + bar.width / 2;
  // Retningen fra enden og innover i søylen: nedover for en søyle som går opp.
  const inward = bar.to > bar.from ? -1 : 1;
  const inside = fit(bar.text, bar.width - 2, Math.abs(bar.to - bar.from) - 6);
  if (inside) return { ...inside, cx, cy: bar.to + inward * (3 + inside.height / 2) };
  const outside = fit(bar.text, bar.width, Infinity);
  return outside && { ...outside, cx, cy: bar.to - inward * (2 + outside.height / 2) };
}

/**
 * Segmentene i én stablet søyle: tallet står inni segmentet, og et tynt segment får det i luften til
 * høyre for søylen, flyttet oppover så to tall ikke dekker hverandre. `slot` er bredden søylen har.
 * Kommer et tall ved siden av høyere enn `top`, utelates det.
 */
export function stackLabels(segments: Bar[], slot: number, top: number): (Label | null)[] {
  const labels: (Label | null)[] = segments.map((bar) => {
    const inside = fit(bar.text, bar.width - 2, Math.abs(bar.to - bar.from) - 2);
    return inside && { ...inside, cx: bar.x + bar.width / 2, cy: (bar.from + bar.to) / 2 };
  });
  const middle = (i: number) => (segments[i].from + segments[i].to) / 2;
  const beside = segments
    .map((_, i) => i)
    .filter((i) => !labels[i])
    .sort((a, b) => middle(b) - middle(a));
  let above = Infinity;
  for (const i of beside) {
    const bar = segments[i];
    const side = fit(bar.text, slot - bar.width - 2, MAX_SIZE - 2);
    if (!side || side.rotate) continue;
    const cy = Math.min(middle(i), above - side.height / 2 - 2);
    if (cy - side.height / 2 < top) continue;
    above = cy - side.height / 2;
    labels[i] = { ...side, cx: bar.x + bar.width + 1 + side.width / 2, cy };
  }
  return labels;
}

/**
 * Tallene ved punktene som deler x-verdi i et linjediagram: over hvert punkt, og flyttet høyere opp
 * så de verken dekker hverandre eller et annet punkt. Kommer et tall høyere enn `top`, utelates det.
 */
export function pointLabels(
  points: { y: number; text: string }[],
  x: number,
  slot: number,
  top: number,
): (Label | null)[] {
  const labels: (Label | null)[] = points.map(() => null);
  const lowestFirst = points.map((_, i) => i).sort((a, b) => points[b].y - points[a].y);
  let above = Infinity;
  for (const i of lowestFirst) {
    const size = fit(points[i].text, slot - 2, Infinity);
    if (!size) continue;
    let cy = Math.min(points[i].y - 6 - size.height / 2, above - 1 - size.height / 2);
    // Et punkt som ville havnet under tallet, skyver tallet opp over punktet.
    for (const other of lowestFirst) {
      const y = points[other].y;
      if (y - 4 < cy + size.height / 2 && y + 4 > cy - size.height / 2)
        cy = y - 5 - size.height / 2;
    }
    if (cy - size.height / 2 < top) continue;
    above = cy - size.height / 2;
    labels[i] = { ...size, cx: x, cy };
  }
  return labels;
}

/** Punktene i ett linjestykke av gangen: linjen går ikke over et hull (`null`). `i` er plassen i raden. */
export function unbroken(values: (number | null)[]): { i: number; v: number }[][] {
  const parts: { i: number; v: number }[][] = [[]];
  values.forEach((v, i) => {
    if (v === null) parts.push([]);
    else parts[parts.length - 1].push({ i, v });
  });
  return parts.filter((part) => part.length > 0);
}
