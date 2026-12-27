// Hva en CAS-rad sier til skjermleseren (B29): hvilke linjer av svaret som leses, og at
// merknadene under svaret blir med (Q38).
import { describe, expect, it } from "vitest";
import { answerLines, rowHints, sentences } from "../src/cas/rowSpeech";

const value = (text: string) => ({ text, latex: text });
const note = (code: string) => ({ code, params: {}, message: code });
const t = (key: string, params?: Record<string, string | number>) =>
  params ? `${key} ${Object.values(params).join(" ")}` : key;
const text = (n: { code: string }) => `${n.code}.`;

describe("answerLines", () => {
  it("leser hele svaret med tegnet raden viser, og ekstra ≈-linjer", () => {
    const row = {
      output: value("sin(1)"),
      result: [
        { sign: "equals" as const, value: value("sin(1)") },
        { sign: "approx" as const, value: value("0.841") },
      ],
    };
    expect(answerLines(row)).toEqual([
      { text: "sin(1)", sign: "equals" },
      { text: "0.841", sign: "approx" },
    ]);
  });

  it("leser hver linje i svaret, så ingen punkter mangler (D383)", () => {
    const row = {
      output: value("A = (-sqrt(2), -sqrt(2))"),
      result: [
        { sign: "gives" as const, value: value("A = (-sqrt(2), -sqrt(2))") },
        { sign: "gives" as const, value: value("A ≈ (-1.414, -1.414)") },
        { sign: "gives" as const, value: value("B = (sqrt(2), sqrt(2))") },
      ],
    };
    expect(answerLines(row)).toEqual([
      { text: "A = (-sqrt(2), -sqrt(2))", sign: "gives" },
      { text: "A ≈ (-1.414, -1.414)", sign: "gives" },
      { text: "B = (sqrt(2), sqrt(2))", sign: "gives" },
    ]);
  });

  it("leser sann eller usann i stedet for den nøytrale teksten", () => {
    const row = { output: value("true"), result: [] };
    expect(answerLines(row, "sann")).toEqual([{ text: "sann", sign: "gives" }]);
  });

  it("gir ingen linjer uten svar", () => {
    expect(answerLines({ output: null, result: [] })).toEqual([]);
  });
});

describe("rowHints", () => {
  const none = { error: null };

  it("tar med merknadene i rekkefølgen de står", () => {
    const row = {
      ...none,
      decimalSuggestion: "(2.5)",
      pairDecimal: "2.5",
      fromFigure: note("figur"),
      scientificNote: note("standardform"),
      newPoints: note("punkter"),
      note: note("forklaring"),
    };
    expect(rowHints(row, t, text)).toEqual([
      "input.pairDecimal 2.5",
      "figur.",
      "standardform.",
      "punkter.",
      "forklaring.",
    ]);
  });

  it("leser desimalhintet også når det ikke er et par, og ingen forklaring ved feil", () => {
    const row = { error: note("feil"), note: note("forklaring"), decimalSuggestion: "Maks(2.5)" };
    expect(rowHints(row, t, text)).toEqual(["input.commaSeparates"]);
  });

  it("leser punktet, søket, en graf som mangler og tilbudet om glidere (E74 (4))", () => {
    const row = { ...none, undefinedNames: ["a", "b"] };
    const object = {
      extremum: "max" as const,
      searched: [-10, 10] as [number, number],
      noValues: true,
    };
    expect(rowHints(row, t, text, object)).toEqual([
      "row.extremum.max",
      "search.limited -10 10",
      "flow.noGraph",
      "algebra.makeSliders a, b, algebra.makeSlidersKey",
    ]);
    // Med feil har feilkortet tilbudet, og raden spør ikke.
    expect(rowHints({ ...row, error: note("feil") }, t, text)).toEqual([]);
  });
});

describe("sentences", () => {
  it("skiller delene med punktum uten å doble det", () => {
    expect(sentences(["2", undefined, "Hint.", "Mer."])).toBe("2. Hint. Mer.");
    expect(sentences([undefined, ""])).toBe("");
  });
});
