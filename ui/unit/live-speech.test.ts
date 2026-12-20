// B13 (WCAG 3.1.2): MathLives faste engelske ord i `aria-live` byttes med appens ord, og
// formeldelene (fra SRE) og mellomrommene MathLive bruker for å gjenta en kunngjøring, står.
import { describe, expect, it } from "vitest";
import nb from "../src/i18n/nb.json";
import { localizeLive } from "../src/cas/liveSpeech";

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
