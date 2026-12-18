// Bildet av grafikkfeltet i Fordelinger (R7): normaltilnærmingen, advarselen og tegnforklaringen
// kommer med, slik feltet viser dem.
import assert from "node:assert/strict";
import { describe, it } from "vitest";
import type { Approximation, Chart, Moments } from "../src/generated/dto";
import { distributionFigure, equals } from "../src/probability/figures";

const texts = {
  approximation: "Normaltilnærming",
  poor: "Variansen er under 5, så tilnærmingen er grov.",
  exact: "Fordelingen",
  normal: "Normaltilnærming",
  command: "I CAS:",
};
const moments: Moments = { mean: "1", variance: "0.9", deviation: "≈ 0.949" };
const chart = (curve: number) =>
  ({ approximation: Array(curve).fill([0, 0, 0]) }) as unknown as Chart;
const view = (approximation?: Approximation) => ({
  title: "Binomisk fordeling, n = 10, p = 0.1",
  chart: chart(approximation ? 3 : 0),
  look: { discrete: true, cumulative: false, axis: "X" },
  moments,
  approximation,
  command: "Binomisk(10, 0.1, 2, sann)",
  result: "P(X ≤ 2) ≈ 0.93",
});

describe("bildet av Fordelinger", () => {
  it("tar med normaltilnærmingen, advarselen og tegnforklaringen", () => {
    const approx: Approximation = {
      probability: 0.95,
      text: "≈ 0.95",
      mean: "1",
      deviation: "≈ 0.949",
      reasonable: false,
    };
    const f = distributionFigure(view(approx), texts);
    assert.deepEqual(f.box.at(-1), ["Normaltilnærming", "≈ 0.95"]);
    assert.equal(f.note, texts.poor);
    assert.deepEqual(f.legend, ["Fordelingen", "Normaltilnærming"]);
    assert.match(f.alt, /Normaltilnærming ≈ 0\.95/);
    assert.match(f.alt, /grov/);
    assert.match(f.alt, /σ ≈ 0\.949/);
  });
  it("uten tilnærming: bare E(X), Var(X) og σ, ingen tegnforklaring", () => {
    const f = distributionFigure(view(), texts);
    assert.equal(f.box.length, 3);
    assert.equal(f.note, undefined);
    assert.equal(f.legend, undefined);
    assert.equal(f.command, "I CAS: Binomisk(10, 0.1, 2, sann)");
  });
  it("et avrundet tall skrives med ≈, et eksakt med =", () => {
    assert.equal(equals("5"), "= 5");
    assert.equal(equals("≈ 1.581"), "≈ 1.581");
  });
});
