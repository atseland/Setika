import { describe, expect, it } from "vitest";
import { breakGroups, breakLatex } from "../src/cas/mathBreak";
import { hole } from "../src/cas/answerMarks";

describe("linjebrudd ved definisjonsmengden", () => {
  it("bryter etter kommaet foran mengden, så den ikke skyves ut av panelet", () => {
    const parts = breakLatex("r(t) \\coloneqq \\left[t, 2 t\\right],\\; -3 \\le t \\le 3");
    expect(parts[0]).toBe("r(t) \\coloneqq \\left[t, 2 t\\right],\\;");
    expect(parts[1].trim()).toBe("-3");
  });

  it("deler aldri en klamme, men mengden etter den kan stå på neste linje", () => {
    const brace = "P(t)\\colon \\begin{cases} x = t \\\\ y = t^{2} \\end{cases}";
    expect(breakLatex(brace)).toEqual([brace]);
    expect(breakLatex(`\\rightarrow ${brace},\\; 0 \\le t \\le 3`)).toEqual([
      `\\rightarrow ${brace},\\;`,
      " 0 \\le t \\le 3",
    ]);
  });
});

describe("løsninger holdes samlet", () => {
  const lines = (latex: string) =>
    breakGroups(breakLatex(latex)).map((group) => group.join("").trim());

  it("bryter foran «eller», aldri mellom navnet og verdien", () => {
    expect(lines("\\rightarrow x = {-\\sqrt{3}} \\lor x = 0 \\lor x = \\sqrt{3}")).toEqual([
      "\\rightarrow x = {-\\sqrt{3}}",
      "\\lor x = 0",
      "\\lor x = \\sqrt{3}",
    ]);
    // Med flater for klikk på svar (D342).
    const marked = `x = ${hole(1, "-2")} \\lor x = ${hole(3, "2")}`;
    expect(lines(marked)).toEqual([`x = ${hole(1, "-2")}`, `\\lor x = ${hole(3, "2")}`]);
  });

  it("bryter etter komma mellom verdiene i et likningssystem og foran en mengde", () => {
    expect(lines("x = 4, y = {-1}")).toEqual(["x = 4,", "y = {-1}"]);
    expect(lines("f(x) = x^{2},\\; 0 \\le x \\le 5")).toEqual([
      "f(x) = x^{2},\\;",
      "0 \\le x \\le 5",
    ]);
  });

  it("lar tillegget etter en periodisk løsning stå på neste linje", () => {
    expect(lines("x = \\pi + k \\cdot 2\\pi \\quad (k \\in \\mathbb{Z})")).toEqual([
      "x = \\pi + k \\cdot 2\\pi",
      "\\quad (k \\in \\mathbb{Z})",
    ]);
  });

  it("har fortsatt bruddene inne i en løsning, til den som alene er for bred", () => {
    expect(breakGroups(breakLatex("x = a + b \\lor x = c"))[0]).toEqual(["x ", "= a ", "+ b "]);
  });

  it("deler ikke en liste eller et uttrykk uten komma og «eller» i grupper", () => {
    expect(breakLatex("\\{1, 2, 3\\}")).toHaveLength(1);
    expect(lines("f(x) = x^{2} + 1")).toHaveLength(1);
  });
});
