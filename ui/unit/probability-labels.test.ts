// Verditekstene over stolpene (S2): samme regel for alle fordelinger.
import assert from "node:assert/strict";
import { describe, it } from "vitest";
import { barLabel, showsLabels } from "../src/probability/labels";

const width = (t: string) => t.length * 7;

describe("verditekst over stolpene", () => {
  it("binomisk og hypergeometrisk med 11 stolper får tekst på samme vilkår", () => {
    const binomial = ["0.001", "0.01", "0.044", "0.117", "0.205", "0.246"];
    // Hypergeometrisk har små ytterverdier skrevet med tierpotens.
    const hypergeometric = ["0.003", "0.027", "0.109", "0.228", "1.8·10^-5", "2.6·10^-8"];
    const slot = 60;
    assert.equal(showsLabels(slot, binomial, width), true);
    assert.equal(showsLabels(slot, hypergeometric, width), true);
  });
  it("et tall med tierpotens får ingen tekst", () => {
    assert.equal(barLabel("1.8·10^-5"), undefined);
    assert.equal(barLabel("0.044"), "0.044");
  });
  it("trange stolper får ingen tekst", () => {
    assert.equal(showsLabels(30, ["0.044", "0.117"], width), false);
    assert.equal(showsLabels(60, ["1·10^-9"], width), false);
  });
});
