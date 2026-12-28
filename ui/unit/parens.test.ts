// #47 (D387): når `(` lukkes, når `)` går forbi den som står der, og hva et tomt par er. Posisjonene
// er slik MathLive 0.111.4 gir dem (`getElementInfo` for hver posisjon).
import { describe, expect, it } from "vitest";
import { closes, endsBlock, inEmptyPair, stepsOver } from "../src/cas/parens";
import type { Spot } from "../src/cas/exponentExit";

/** Tegnene på øverste nivå, med den tomme posisjonen først. */
const flat = (text: string) => {
  const all: Spot[] = ["", ...text.split("")].map((latex) => ({ depth: 0, latex }));
  return { last: all.length - 1, at: (o: number) => all[o] ?? { depth: 0, latex: "" } };
};

describe("parentesene i CAS-feltet", () => {
  it("lukker sist i feltet, foran ) og foran skilletegn, ikke foran innhold", () => {
    const cases: [string, number, boolean][] = [
      ["", 0, true],
      ["2*", 2, true],
      ["f()", 2, true],
      ["f(,2)", 2, true],
      ["x+1", 0, false],
      ["f(x)", 2, false],
      // En `)` uten partner venter på akkurat denne `(`.
      ["x)", 1, false],
      ["2)", 2, false],
    ];
    for (const [text, caret, want] of cases) {
      const { last, at } = flat(text);
      expect(closes(caret, last, at), `${text} ved ${caret}`).toBe(want);
    }
  });

  it("går forbi en ) bare når parentesene går opp", () => {
    const cases: [string, number, boolean][] = [
      ["(x)", 2, true],
      ["((x)", 3, false],
      ["(x)", 3, false],
      ["(x", 2, false],
      // En åpen parentes lenger til høyre trenger ikke denne `)`.
      ["f(x)+g(y", 3, true],
      ["((x)+g(y)", 3, false],
      ["(a+(b)+c)", 5, true],
      ["x)", 1, false],
    ];
    for (const [text, caret, want] of cases) {
      const { last, at } = flat(text);
      expect(stepsOver(caret, last, at), `${text} ved ${caret}`).toBe(want);
    }
  });

  it("kjenner et tomt par, og ikke et over grensen til en annen gren", () => {
    const { last, at } = flat("f()");
    expect(inEmptyPair(2, last, at)).toBe(true);
    expect(inEmptyPair(3, last, at)).toBe(false);
    // `\frac{(}{)}`: `(` sist i telleren og `)` først i nevneren.
    const fraction: Spot[] = [
      { depth: 0, latex: "" },
      { depth: 1, latex: "" },
      { depth: 1, latex: "(" },
      { depth: 1, latex: "" },
      { depth: 1, latex: ")" },
      { depth: 0, latex: "\\frac{(}{)}" },
    ];
    expect(inEmptyPair(2, 5, (o) => fraction[o])).toBe(false);
  });

  it("går ut av en parentes motoren har skrevet som én blokk", () => {
    const block: Spot[] = [
      { depth: 0, latex: "" },
      { depth: 1, latex: "" },
      { depth: 1, latex: "x" },
      { depth: 0, latex: "\\left(x\\right)" },
    ];
    expect(endsBlock(2, 3, (o) => block[o])).toBe(true);
    expect(endsBlock(1, 3, (o) => block[o])).toBe(false);
  });
});
