import katex from "katex";
import { describe, expect, it } from "vitest";
import { hole, MARK_LATEX, markParts } from "../src/cas/answerMarks";
import { breakLatex } from "../src/cas/mathBreak";

const mathml = (latex: string, before?: string) =>
  markParts(katex.renderToString(latex, { output: "mathml" }), before);
const flates = (html: string) => [...html.matchAll(/data-part="(\d+)"/g)].map((m) => m[1]);

describe("flatene i et svar (klikk på svar, D342)", () => {
  it("en flate blir ett mrow med nummeret, og annotasjonen er den ekte LaTeX-en", () => {
    const [html, open] = mathml(`x = ${hole(1, "{-1}")} \\lor x = ${hole(3, "0")}`);
    expect(open).toBeUndefined();
    expect(flates(html)).toEqual(["1", "3"]);
    expect(html).not.toContain("@@");
    expect(html).toContain(
      '<annotation encoding="application/x-tex">x = {-1} \\lor x = 0</annotation>',
    );
  });

  it("en lang flate brytes ved regnetegnene som uten flater", () => {
    const right = "x^{9} + 2 x^{8} + 3 x^{7} - 4 x^{6}";
    const plain = breakLatex(`f(x) = ${right}`);
    const parts = breakLatex(`f(x) = ${hole(1, right)}`);
    expect(parts.length).toBe(plain.length);
    expect(parts.length).toBeGreaterThan(2);
    // Hver del har sin bit av flaten, og bitene er balanserte mrow-er.
    let open: string | undefined;
    for (const [i, part] of parts.entries()) {
      const [html, after] = mathml(part, open);
      open = after;
      expect(flates(html)).toEqual(i === 0 ? [] : ["1"]);
      expect(html.split("<mrow").length).toBe(html.split("</mrow>").length);
    }
    expect(open).toBeUndefined();
  });

  it("merkene endrer ikke hvor svaret brytes, heller ikke ved et fortegn først i en flate", () => {
    const strip = (parts: string[]) => parts.map((p) => p.replace(MARK_LATEX, ""));
    for (const [glue, pieces] of [
      ["x = # \\lor x = #", ["-\\sqrt{2}", "\\sqrt{2}"]],
      ["f(x) = #", ["-x^{2} + 3 x - 4"]],
      ["\\left\\{#,\\; #\\right\\}", ["-1", "2"]],
    ] as const) {
      let n = 0;
      const marked = glue.replace(/#/g, () => hole(n, pieces[n++]));
      n = 0;
      const plain = glue.replace(/#/g, () => pieces[n++]);
      expect(strip(breakLatex(marked))).toEqual(breakLatex(plain));
    }
  });
  it("et merke inntil annen tekst (lettlest: «eller») blir skilt ut", () => {
    const [html] = mathml(`x = ${hole(1, "{-1}")} \\text{ eller } x = ${hole(3, "0")}`);
    expect(html).not.toContain("@@");
    expect(flates(html)).toEqual(["1", "3"]);
    // Flate 1 slutter før «eller».
    expect(html).toMatch(/data-part="1"><mrow><mo>−<\/mo><mn>1<\/mn><\/mrow><\/mrow><mtext>/);
  });
});
