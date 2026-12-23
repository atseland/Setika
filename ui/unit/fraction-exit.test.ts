// #75 (eierens valg Q7): et komma på nevnerens øverste nivå og en `)` uten partner i nevneren går ut
// av brøken; ellers blir eleven i brøken (B15). Posisjonene er slik MathLive 0.111.4 gir dem
// (`getElementInfo` for hver posisjon, tastet tegn for tegn).
import { describe, expect, it } from "vitest";
import { leavesFraction, type Spot } from "../src/cas/fractionExit";

const spots = (list: [number, string][]) => {
  const all: Spot[] = list.map(([depth, latex]) => ({ depth, latex }));
  return { last: all.length - 1, at: (o: number) => all[o] };
};
const leaves = (key: string, list: [number, string][], caret = list.length - 2) => {
  const { last, at } = spots(list);
  return leavesFraction(key, caret, last, at);
};

// `(3/5*10`: markøren etter 10 i nevneren.
const vector: [number, string][] = [
  [0, ""],
  [0, "("],
  [1, ""],
  [1, "3"],
  [1, ""],
  [1, "5"],
  [1, "\\cdot"],
  [1, "1"],
  [1, "0"],
  [0, "\\frac{3}{5\\cdot10}"],
];
// `Utvid(x/(x-1)`: markøren etter `)` i nevneren, som lukker parentesen der.
const closed: [number, string][] = [
  [0, ""],
  [0, "("],
  [1, ""],
  [1, "x"],
  [1, ""],
  [1, "("],
  [1, "x"],
  [1, "-"],
  [1, "1"],
  [1, ")"],
  [0, "\\frac{x}{(x-1)}"],
];

describe("leavesFraction", () => {
  it("et komma på nevnerens øverste nivå går ut av brøken", () => {
    expect(leaves(",", vector)).toBe(true);
  });

  it("en ) uten partner i nevneren går ut, en ) med partner blir", () => {
    expect(leaves(")", closed)).toBe(true);
    // `x/(x-1`: denne `)` lukker parentesen i nevneren.
    expect(leaves(")", closed.slice(0, -2).concat([[0, "\\frac{x}{(x-1}"]]))).toBe(false);
  });

  it("et komma inni en parentes i nevneren blir stående (1/f(2,3))", () => {
    const call: [number, string][] = [
      [0, ""],
      [1, ""],
      [1, "1"],
      [1, ""],
      [1, "f"],
      [1, "("],
      [1, "2"],
      [0, "\\frac{1}{f(2}"],
    ];
    expect(leaves(",", call)).toBe(false);
  });

  it("et komma inni en liste eller vektor i nevneren blir stående (review av S8)", () => {
    for (const [open, close] of [
      ["\\lbrace", "\\rbrace"],
      ["[", "]"],
    ]) {
      const list: [number, string][] = [
        [0, ""],
        [1, ""],
        [1, "1"],
        [1, ""],
        [1, open],
        [1, "2"],
        [0, `\\frac{1}{${open}2}`],
      ];
      expect(leaves(",", list)).toBe(false);
      // Lukket liste: kommaet etter den står på nevnerens øverste nivå og går ut.
      const closedList = list.slice(0, -1).concat([
        [1, close],
        [0, "\\frac{1}{x}"],
      ]);
      expect(leaves(",", closedList)).toBe(true);
    }
  });

  it("i telleren, i eksponenten og andre tegn skjer ingenting", () => {
    // Markøren etter 3 i telleren.
    expect(leaves(",", vector, 3)).toBe(false);
    // `2^(3`: komma og ) i eksponenten (D92).
    const power: [number, string][] = [
      [0, ""],
      [0, "2"],
      [1, ""],
      [1, "("],
      [1, "3"],
      [0, "^{(3}"],
    ];
    expect(leaves(",", power)).toBe(false);
    expect(leaves(")", power)).toBe(false);
    // `5*8/4*2` følger B15: `*` og sifre blir i nevneren.
    expect(leaves("*", vector)).toBe(false);
    expect(leaves("2", vector)).toBe(false);
    // Øverste nivå.
    expect(leaves(",", vector, 1)).toBe(false);
  });

  it("komma i en eksponent inni nevneren blir i eksponenten", () => {
    const deep: [number, string][] = [
      [0, ""],
      [1, ""],
      [1, "a"],
      [1, ""],
      [1, "b"],
      [2, ""],
      [2, "("],
      [2, "2"],
      [1, "^{(2}"],
      [0, "\\frac{a}{b^{(2}}"],
    ];
    expect(leaves(",", deep, 7)).toBe(false);
  });
});
