// B13 (WCAG 3.1.2): MathLives faste engelske ord i `aria-live` byttes med appens ord, og
// formeldelene (fra SRE) og mellomrommene MathLive bruker for å gjenta en kunngjøring, står.
import { describe, expect, it } from "vitest";
import nb from "../src/i18n/nb.json";
import { fillLive, localizeLive, partNames, spokenLatex } from "../src/cas/liveSpeech";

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

  // #36: MathLive kaller delene «first» og «parent»; navnet kommer fra formelen.
  it("bruker navnet fra formelen der den har et", () => {
    const abs = partNames("\\left|x\\right|", 0);
    const fraction = partNames("\\frac{x}{2}", 1);
    expect(localizeLive("x; end of parent", t, { inside: abs.inside, out: [] })).toBe(
      "x; slutt på tallverdien",
    );
    expect(
      localizeLive("out of fraction;out of parent;start of first: ", t, {
        inside: partNames("\\left(x\\right)", 0).inside,
        out: [fraction.whole, abs.whole],
      }),
    ).toBe("ut av brøken;ut av tallverdien;start på parentesen: ");
    expect(localizeLive("x; end of parent", t, { inside: undefined, out: [] })).toBe(
      "x; slutt på delen",
    );
  });

  it.each([
    ["\\frac{1}{2}", 0, "telleren", "brøken"],
    ["\\frac{1}{2}", 1, "nevneren", "brøken"],
    ["\\sqrt{x}", 0, "rotuttrykket", "roten"],
    ["\\sqrt[3]{x}", 0, "rotindeksen", "roten"],
    ["\\sqrt[3]{x}", 1, "rotuttrykket", "roten"],
    ["\\left(x\\right)", 0, "parentesen", "parentesen"],
    ["\\left|x\\right|", 0, "tallverdien", "tallverdien"],
    ["\\begin{pmatrix}1 & 2\\end{pmatrix}", 1, "cellen", "tabellen"],
    ["\\overrightarrow{AB}", 0, "vektoren", "vektoren"],
    ["\\operatorname{sin}", 0, "funksjonsnavnet", "funksjonsnavnet"],
  ])("%s, gren %i", (latex, at, inside, whole) => {
    const names = partNames(latex, at);
    expect([t(names.inside ?? ""), t(names.whole ?? "")]).toEqual([inside, whole]);
  });

  it("skiller indeks og eksponent, og lar MathLive navngi hele leddet", () => {
    expect(partNames("_1^2", 0).inside).toBe("a11y.field.part.subscript");
    expect(partNames("_1^2", 1).inside).toBe("a11y.field.part.superscript");
    expect(partNames("^2", 0)).toEqual({ inside: "a11y.field.part.superscript", whole: undefined });
  });
});

// #215: det MathLive ikke leser, settes inn i teksten.
describe("fillLive", () => {
  const speak = (latex: string) => `<${latex}>`;

  it("setter inn leddet når MathLive ikke leste det", () => {
    expect(fillLive("", "\\ne", speak)).toBe("<\\ne>");
    expect(fillLive("; end of mathfield \u00a0 ", "\\coloneqq", speak)).toBe(
      "<:=>; end of mathfield",
    );
    expect(fillLive("deleted: ", "\\coloneqq", speak)).toBe("deleted: <:=>");
    expect(fillLive("out of radicand;", "\\overline{x}", speak)).toBe("out of radicand;<\\bar{x}>");
  });

  it("leser hele utvalget på nytt når noe i det mangler", () => {
    expect(fillLive("selected: f x", "f\\coloneqq x", speak)).toBe("selected: <f:= x>");
  });

  it("lar teksten stå når MathLive leste alt, og når det ikke er noe å lese", () => {
    expect(fillLive("x; end of mathfield \u202f ", "x", speak)).toBe("x; end of mathfield \u202f ");
    expect(fillLive("start of numerator: ", "", speak)).toBe("start of numerator: ");
    expect(fillLive("", "\\,", () => "")).toBe("");
  });

  it("lar kommandoer som bare begynner likt, stå", () => {
    expect(spokenLatex("\\overlinesegment{AB}")).toBe("\\overlinesegment{AB}");
  });
});
