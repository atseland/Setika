// B13 (WCAG 3.1.2): MathLives faste engelske ord i `aria-live` byttes med appens ord, og
// formeldelene (fra SRE) og mellomrommene MathLive bruker for å gjenta en kunngjøring, står.
import { describe, expect, it } from "vitest";
import nb from "../src/i18n/nb.json";
import { localizeLive, nameCommands } from "../src/cas/liveSpeech";

const t = (key: string, params: Record<string, string | number> = {}) =>
  (nb as Record<string, string>)[key].replace(/\{(\w+)\}/g, (_, name) => String(params[name]));

describe("localizeLive", () => {
  it("bytter ordene rundt formelen", () => {
    expect(localizeLive("start of numerator: a \u00a0 ", t)).toBe("start på telleren: a \u00a0 ");
    expect(localizeLive("x kvadrat; end of mathfield \u202f ", t)).toBe(
      "x kvadrat; slutt på feltet \u202f ",
    );
    expect(localizeLive("out of superscript;out of fraction;pluss", t)).toBe(
      "ut av eksponenten;ut av brøken;pluss",
    );
    expect(localizeLive("deleted: 2", t)).toBe("slettet: 2");
    expect(localizeLive("out of radicand;selected: x pluss 1", t)).toBe(
      "ut av rotuttrykket;markert: x pluss 1",
    );
  });

  it("tar det lengste navnet og gir ukjente deler et eget ord", () => {
    expect(localizeLive("start of superscript and subscript: 2", t)).toBe(
      "start på eksponenten og indeksen: 2",
    );
    expect(localizeLive("start of over-under: x", t)).toBe("start på delen: x");
  });

  it("lar formeltekst stå", () => {
    expect(localizeLive("brøk med teller a og nevner 3", t)).toBe("brøk med teller a og nevner 3");
  });
});

describe("nameCommands", () => {
  const names = new Set(["Løs", "Deriver"]);
  const letters = (word: string) =>
    word
      .split("")
      .map((c) => `<mi>${c}</mi>`)
      .join("<mo>&#8290;</mo>");

  it("gjør et kjent kommandonavn foran en parentes til ett ord med funksjonsanvendelse", () => {
    const mathml = `<mrow>${letters("Løs")}<mo>&#8290;</mo><mrow><mo>(</mo><mi>x</mi><mo>)</mo></mrow></mrow>`;
    expect(nameCommands(mathml, names)).toBe(
      "<mrow><mi>Løs</mi><mo>&#x2061;</mo><mrow><mo>(</mo><mi>x</mi><mo>)</mo></mrow></mrow>",
    );
  });

  it("lar ukjente navn og bokstaver uten parentes stå", () => {
    const xy = `<mrow>${letters("xy")}<mo>&#8290;</mo><mrow><mo>(</mo><mn>3</mn><mo>)</mo></mrow></mrow>`;
    expect(nameCommands(xy, names)).toBe(xy);
    const bare = `<mrow>${letters("Løs")}</mrow>`;
    expect(nameCommands(bare, names)).toBe(bare);
  });
});
