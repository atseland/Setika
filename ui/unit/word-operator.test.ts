// #286: når mellomrommet etter `og` og `eller` gjør ordet til et tegn. Posisjonene er slik MathLive
// gir dem (`getElementInfo` for hver posisjon).
import { describe, expect, it } from "vitest";
import type { Spot } from "../src/cas/exponentExit";
import { wordBefore } from "../src/cas/wordOperator";

const flat = (text: string) => {
  const all: Spot[] = ["", ...text.split("")].map((latex) => ({ depth: 0, latex }));
  return (offset: number) => all[offset] ?? { depth: 0, latex: "" };
};

describe("og og eller i CAS-feltet", () => {
  it("kjenner ordet når det står alene", () => {
    const cases: [string, number | undefined, string | undefined][] = [
      ["x>0og", undefined, "\\land"],
      ["(x>0)and", undefined, "\\land"],
      ["x>0eller", undefined, "\\lor"],
      ["x>0or", undefined, "\\lor"],
      // En bokstav foran: bare med mellomrommet eleven skrev.
      ["x>aog", 3, "\\land"],
      ["x>aog", undefined, undefined],
      ["2+blog", undefined, undefined],
      ["2+blog", 2, undefined],
      // Sifre kan høre til navnet foran. Med mellomrom etter dem er de et helt navn (`a1 og`).
      ["a1og", undefined, undefined],
      ["2+ab12og", undefined, undefined],
      ["a1og", 2, "\\land"],
      ["x>a10og", 3, "\\land"],
      ["x>10og", undefined, "\\land"],
      // Ingenting foran, og ord som bare ligner.
      ["og", undefined, undefined],
      ["og", 0, undefined],
      ["2Og", undefined, undefined],
      ["2constructor", undefined, undefined],
      ["x>0", 3, undefined],
    ];
    for (const [text, gap, want] of cases) {
      expect(wordBefore(text.length, gap, flat(text))?.latex, `${text} ${gap}`).toBe(want);
    }
  });

  it("leser bare sin egen gren", () => {
    // `x^{a}og`: eksponentens bokstav hører ikke til ordet. `x^{og}`: ordet står først i grenen.
    const at = (spots: [number, string][]) => (offset: number) => ({
      depth: spots[offset]?.[0] ?? 0,
      latex: spots[offset]?.[1] ?? "",
    });
    const after = at([
      [0, ""],
      [0, "x"],
      [1, ""],
      [1, "a"],
      [0, "^{a}"],
      [0, "o"],
      [0, "g"],
    ]);
    expect(wordBefore(6, undefined, after)).toEqual({ from: 4, latex: "\\land" });
    const inside = at([
      [0, ""],
      [0, "x"],
      [1, ""],
      [1, "o"],
      [1, "g"],
      [0, "^{og}"],
    ]);
    expect(wordBefore(4, undefined, inside)).toBeUndefined();
  });
});
