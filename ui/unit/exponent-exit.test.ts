// #60 (eierens valg 2026-12-23, D101 og D92): et siffer eller punktum rett etter et hopp ut av
// eksponenten går inn igjen, og en `)` som lukker eksponentens første parentes går ut. Posisjonene er
// slik MathLive 0.111.4 gir dem (`getElementInfo` for hver posisjon).
import { describe, expect, it } from "vitest";
import {
  closesExponent,
  exponentAt,
  forgetHop,
  inEmptyExponent,
  type Spot,
  typeInExponent,
} from "../src/cas/exponentExit";

const spots = (list: [number, string][]) => {
  const all: Spot[] = list.map(([depth, latex]) => ({ depth, latex }));
  return { last: all.length - 1, at: (o: number) => all[o] };
};

// `3^{}`: markøren i den tomme eksponenten (2).
const empty: [number, string][] = [
  [0, ""],
  [0, "3"],
  [1, ""],
  [0, "^{}"],
];
// `5^{(11}`: markøren etter 11 (5).
const open: [number, string][] = [
  [0, ""],
  [0, "5"],
  [1, ""],
  [1, "("],
  [1, "1"],
  [1, "1"],
  [0, "^{(11}"],
];
// `x_{1}^{(2}`: indeks og eksponent; markøren etter 2 (6) og etter indeksen (3).
const both: [number, string][] = [
  [0, ""],
  [0, "x"],
  [1, ""],
  [1, "1"],
  [1, ""],
  [1, "("],
  [1, "2"],
  [0, "_1^{(2}"],
];
// `\frac{x^2}{(x}`: markøren etter x i nevneren (8).
const fraction: [number, string][] = [
  [0, ""],
  [1, ""],
  [1, "x"],
  [2, ""],
  [2, "2"],
  [1, "^2"],
  [1, ""],
  [1, "("],
  [1, "x"],
  [0, "\\frac{x^2}{(x}"],
];

describe("eksponenten i mattefeltet", () => {
  it("finner eksponenten, men ikke indeksen eller nevneren", () => {
    const at = (list: [number, string][], caret: number) => {
      const { last, at } = spots(list);
      return exponentAt(caret, last, at);
    };
    expect(at(empty, 2)).toEqual({ start: 2, parent: 3 });
    expect(at(open, 5)).toEqual({ start: 2, parent: 6 });
    expect(at(both, 6)).toEqual({ start: 4, parent: 7 });
    expect(at(both, 3)).toBeUndefined();
    expect(at(fraction, 8)).toBeUndefined();
    expect(at(fraction, 4)).toEqual({ start: 3, parent: 5 });
    expect(at(open, 1)).toBeUndefined();
  });

  it("tom eksponent", () => {
    const { last, at } = spots(empty);
    expect(inEmptyExponent(2, last, at)).toBe(true);
    const o = spots(open);
    expect(inEmptyExponent(5, o.last, o.at)).toBe(false);
  });

  it("`)` går ut bare når den lukker eksponentens første parentes", () => {
    const closes = (list: [number, string][], caret = list.length - 2) => {
      const { last, at } = spots(list);
      return closesExponent(caret, last, at);
    };
    expect(closes(open)).toBe(true);
    expect(closes(both)).toBe(true);
    // `2^{((x}`: den indre parentesen lukkes, eleven blir i eksponenten.
    expect(
      closes([
        [0, ""],
        [0, "2"],
        [1, ""],
        [1, "("],
        [1, "("],
        [1, "x"],
        [0, "^{((x}"],
      ]),
    ).toBe(false);
    // `2^{(x)}`: parentesen er alt lukket; en ny `)` blir i eksponenten (og gir lesefeil).
    expect(
      closes([
        [0, ""],
        [0, "2"],
        [1, ""],
        [1, "("],
        [1, "x"],
        [1, ")"],
        [0, "^{(x)}"],
      ]),
    ).toBe(false);
    // `2^{x+(1}`: eksponenten startet ikke med `(`.
    expect(
      closes([
        [0, ""],
        [0, "2"],
        [1, ""],
        [1, "x"],
        [1, "+"],
        [1, "("],
        [1, "1"],
        [0, "^{x+(1}"],
      ]),
    ).toBe(false);
    // Markøren midt i eksponenten (etter `(`): ingenting.
    expect(closes(open, 3)).toBe(false);
    // Nevneren er brøkens regel (#75).
    expect(closes(fraction)).toBe(false);
  });
});

/**
 * Et felt med én tilstand om gangen: `states` er LaTeX-en og posisjonene MathLive ville gitt, og
 * `insert` og `moveAfterParent` går til neste tilstand.
 */
function fake(states: { value: string; spots: [number, string][]; position: number }[]) {
  let i = 0;
  const calls: string[] = [];
  const field = {
    get value() {
      return states[i].value;
    },
    get lastOffset() {
      return states[i].spots.length - 1;
    },
    position: states[0].position,
    getElementInfo: (o: number) => {
      const [depth, latex] = states[i].spots[o];
      return { depth, latex };
    },
    insert(text: string) {
      calls.push(`insert ${text} @${field.position}`);
      i++;
      field.position = states[i].position;
      return true;
    },
    executeCommand(command: string) {
      calls.push(command);
      i++;
      field.position = states[i].position;
      return true;
    },
  };
  return { field, calls };
}

// `3^`, `1`, `4`: tilstandene underveis.
const typing = [
  { value: "3^{}", spots: empty, position: 2 },
  {
    value: "3^1",
    spots: [
      [0, ""],
      [0, "3"],
      [1, ""],
      [1, "1"],
      [0, "^1"],
    ] as [number, string][],
    position: 3,
  },
  {
    value: "3^1",
    spots: [
      [0, ""],
      [0, "3"],
      [1, ""],
      [1, "1"],
      [0, "^1"],
    ] as [number, string][],
    position: 4,
  },
  {
    value: "3^{14}",
    spots: [
      [0, ""],
      [0, "3"],
      [1, ""],
      [1, "1"],
      [1, "4"],
      [0, "^{14}"],
    ] as [number, string][],
    position: 4,
  },
  {
    value: "3^{14}",
    spots: [
      [0, ""],
      [0, "3"],
      [1, ""],
      [1, "1"],
      [1, "4"],
      [0, "^{14}"],
    ] as [number, string][],
    position: 5,
  },
];

describe("tastene i eksponenten", () => {
  it("et siffer i tom eksponent hopper ut, og neste siffer går inn igjen og ut på nytt", () => {
    const { field, calls } = fake(typing);
    expect(typeInExponent(field, "1", true)).toBe(true);
    expect(field.position).toBe(4);
    expect(typeInExponent(field, "4", true)).toBe(true);
    // Inn til etter 1 (posisjon 3), skriv 4, og ut igjen.
    expect(calls).toEqual(["insert 1 @2", "moveAfterParent", "insert 4 @3", "moveAfterParent"]);
    expect(field.position).toBe(5);
  });

  it("etter en annen tast, et klikk eller en endring står sifferet der det skrives", () => {
    for (const between of ["ArrowLeft", "+", "forget"]) {
      const { field } = fake(typing);
      typeInExponent(field, "1", true);
      if (between === "forget") forgetHop(field);
      else typeInExponent(field, between, true);
      expect(typeInExponent(field, "4", true), between).toBe(false);
    }
    // Markøren er flyttet uten tast.
    const { field } = fake(typing);
    typeInExponent(field, "1", true);
    field.position = 1;
    expect(typeInExponent(field, "4", true)).toBe(false);
  });

  it("skjermtastaturet: bare `)` går ut, sifre blir der de skrives", () => {
    const { field } = fake(typing);
    expect(typeInExponent(field, "1", false)).toBe(false);
    const closing = fake([
      { value: "5^{(11}", spots: open, position: 5 },
      { value: "5^{(11)}", spots: open, position: 6 },
      { value: "5^{(11)}", spots: open, position: 7 },
    ]);
    expect(typeInExponent(closing.field, ")", false)).toBe(true);
    expect(closing.calls).toEqual(["insert ) @5", "moveAfterParent"]);
  });

  it("andre tegn i eksponenten skrives av MathLive som før", () => {
    const { field, calls } = fake([{ value: "5^{(11}", spots: open, position: 5 }]);
    for (const key of ["+", "x", ",", "1", "("])
      expect(typeInExponent(field, key, true)).toBe(false);
    expect(calls).toEqual([]);
  });
});
