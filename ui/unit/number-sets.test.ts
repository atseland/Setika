import katex from "katex";
import { describe, expect, it } from "vitest";
import { numberSets } from "../src/cas/numberSets";

const mathml = (latex: string) => numberSets(katex.renderToString(latex, { output: "mathml" }));

describe("numberSets", () => {
  it("setter tallmengdene med sine egne tegn", () => {
    expect(mathml("2 n \\in \\mathbb{Z}")).toContain("<mo>∈</mo><mi>ℤ</mi>");
    expect(mathml("x \\in \\mathbb{R}")).toContain("<mi>ℝ</mi>");
  });

  it("lar vanlige bokstaver stå", () => {
    expect(mathml("Z + R")).toContain("<mi>Z</mi>");
  });
});
