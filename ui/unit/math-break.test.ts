import { describe, expect, it } from "vitest";
import { breakLatex } from "../src/cas/mathBreak";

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
