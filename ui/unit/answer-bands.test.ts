// Båndene regnearket i besvarelsen deles i (src/answers/bands.ts, #80).
import { describe, expect, it } from "vitest";
import { bands } from "../src/answers/bands";
import type { DeliveryCell } from "../src/generated/dto";

const grid = (cols: number, rows = 2): DeliveryCell[] =>
  Array.from({ length: rows * cols }, (_, i) => ({
    row: Math.floor(i / cols),
    col: i % cols,
    text: String(i),
  })) as DeliveryCell[];

describe("bands (#80)", () => {
  it("holder sju kolonner samlet, ikke A–F og G for seg", () => {
    expect(bands(grid(7)).map((band) => band.cols)).toEqual([[0, 1, 2, 3, 4, 5, 6]]);
  });
  it("deler en bred tabell jevnt", () => {
    expect(bands(grid(12)).map((band) => band.cols.length)).toEqual([6, 6]);
    expect(bands(grid(21)).map((band) => band.cols.length)).toEqual([7, 7, 7]);
  });
  it("teller bare kolonnene som har celler", () => {
    const cells = [
      { row: 0, col: 0, text: "a" },
      { row: 0, col: 25, text: "b" },
    ] as DeliveryCell[];
    expect(bands(cells).map((band) => band.cols)).toEqual([[0, 25]]);
  });
  it("gir ingen bånd uten celler", () => {
    expect(bands([])).toEqual([]);
  });
});
