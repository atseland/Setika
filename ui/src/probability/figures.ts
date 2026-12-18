// Bildet av grafikkfeltet i Fordelinger (D340, D341): det samme som feltet viser, også
// normaltilnærmingen med advarselen og tegnforklaringen (R7). Rene funksjoner; tegningen står i
// `image.ts`.
import type { Look } from "../components/probability/ProbabilityChart";
import type { Approximation, Chart, Moments } from "../generated/dto";
import type { Figure } from "./image";

/** Det grafikkfeltet viser. */
export interface DistributionView {
  title: string;
  chart: Chart;
  look: Look;
  moments: Moments;
  approximation?: Approximation | null;
  command?: string | null;
  /** Utregningen som tekst: «P(X ≤ 3) ≈ 0.172». */
  result?: string;
}

/** Tekstene bildet trenger, på brukerens språk. */
export interface FigureTexts {
  approximation: string;
  poor: string;
  exact: string;
  normal: string;
  command: string;
}

/** `= 5` eller `≈ 1.581`: et avrundet tall har allerede `≈` foran (S1). */
export const equals = (text: string) => (text.startsWith("≈") ? text : `= ${text}`);

export function distributionFigure(v: DistributionView, texts: FigureTexts): Figure {
  const m = v.moments;
  const approx = v.approximation ?? undefined;
  const box: [string, string][] = [
    ["E(X)", m.mean],
    ["Var(X)", m.variance],
    ["σ", m.deviation],
  ];
  if (approx) box.push([texts.approximation, approx.text]);
  const note = approx && !approx.reasonable ? texts.poor : undefined;
  const alt = [
    v.title,
    v.result,
    `E(X) ${equals(m.mean)}, Var(X) ${equals(m.variance)}, σ ${equals(m.deviation)}`,
    approx ? `${texts.approximation} ${equals(approx.text)}` : undefined,
    note,
  ].filter((part) => part !== undefined && part !== "");
  return {
    title: v.title,
    chart: v.chart,
    look: v.look,
    box,
    note,
    legend: v.chart.approximation.length > 0 ? [texts.exact, texts.normal] : undefined,
    command: v.command ? `${texts.command} ${v.command}` : undefined,
    alt: `${alt.join(". ")}.`,
  };
}
