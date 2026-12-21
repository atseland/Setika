// Tekstsvar med matte (src/answers/answerText.ts, D341): formlene lagres som `\(…\)` i teksten.
import { describe, expect, it } from "vitest";
import {
  answerLines,
  parseAnswer,
  serializeAnswer,
  typedLatex,
  type Piece,
} from "../src/answers/answerText";

const roundtrip = (pieces: Piece[]) => parseAnswer(serializeAnswer(pieces));

describe("tekstsvar med formler", () => {
  it("lagrer formler som LaTeX inne i teksten", () => {
    const pieces: Piece[] = [
      { kind: "text", text: "Nullpunktene er " },
      { kind: "math", latex: "x=1" },
      { kind: "text", text: " og " },
      { kind: "math", latex: "\\frac{x_1+x_2}{2}" },
      { kind: "text", text: ".\nNy linje" },
    ];
    expect(serializeAnswer(pieces)).toBe(
      "Nullpunktene er \\(x=1\\) og \\(\\frac{x_1+x_2}{2}\\).\nNy linje",
    );
    expect(roundtrip(pieces)).toEqual(pieces);
  });

  it("skråstrek i vanlig tekst kan ikke starte en formel", () => {
    const pieces: Piece[] = [{ kind: "text", text: "a\\(b) og \\ alene og $1" }];
    expect(serializeAnswer(pieces)).toBe("a\\\\(b) og \\\\ alene og $1");
    expect(roundtrip(pieces)).toEqual(pieces);
  });

  it("kommandoer og parenteser i formelen står", () => {
    for (const latex of ["\\left(x\\right)", "a\\\\)b", "\\sqrt{2}\\cdot\\pi", "f'(x)\\ne0"]) {
      expect(roundtrip([{ kind: "math", latex }])).toEqual([{ kind: "math", latex }]);
    }
  });

  it("tekst uten formler er seg selv, og en formel uten slutt blir tekst", () => {
    expect(parseAnswer("Svaret er 5.")).toEqual([{ kind: "text", text: "Svaret er 5." }]);
    expect(parseAnswer("x \\(y")).toEqual([{ kind: "text", text: "x \\(y" }]);
    expect(parseAnswer("")).toEqual([]);
    expect(serializeAnswer([{ kind: "math", latex: "" }])).toBe("");
  });
});

describe("linjene i et tekstsvar", () => {
  it("deler teksten på linjeskift og holder formlene hele", () => {
    expect(answerLines("a \\(x\\)\nb\n\nc")).toEqual([
      [
        { kind: "text", text: "a " },
        { kind: "math", latex: "x" },
      ],
      [{ kind: "text", text: "b" }],
      [],
      [{ kind: "text", text: "c" }],
    ]);
  });
});

describe("tegn skrevet før MathLive er lastet (E123)", () => {
  it("gir LaTeX som kan vises og lagres", () => {
    expect(typedLatex("x^2+1")).toBe("x^2+1");
    expect(typedLatex("a\\)b{c}%")).toBe("a\\backslash )b\\{c\\}\\%");
    const pieces: Piece[] = [{ kind: "math", latex: typedLatex("a\\)b{") }];
    expect(parseAnswer(serializeAnswer(pieces))).toEqual(pieces);
  });
});
