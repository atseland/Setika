// #60 (eierens valg 2026-12-23, D101 og D92): et siffer eller punktum rett etter et hopp ut av
// eksponenten går inn igjen, og en `)` som lukker eksponentens første parentes går ut. Posisjonene er
// slik MathLive 0.111.4 gir dem (`getElementInfo` for hver posisjon).
import { describe, expect, it } from "vitest";
import {
  closesExponent,
  deleteFromExponent,
  exponentAt,
  forgetHop,
  inEmptyExponent,
  powerInExponent,
  textTyped,
  afterNumberExponent,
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
    executeCommand(command: string | [string, string]) {
      calls.push(typeof command === "string" ? command : `${command.join(" ")} @${field.position}`);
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
    expect(typeInExponent(field, "1")).toBe(true);
    expect(field.position).toBe(4);
    expect(typeInExponent(field, "4")).toBe(true);
    // Inn til etter 1 (posisjon 3), skriv 4, og ut igjen.
    expect(calls).toEqual(["insert 1 @2", "moveAfterParent", "insert 4 @3", "moveAfterParent"]);
    expect(field.position).toBe(5);
  });

  it("en død `^`-tast: MathLive hopper selv, og neste siffer går inn igjen", () => {
    // `3` er skrevet med tasten, `^1` kom som tekst (ingen tast), og markøren står etter `^1`.
    const { field, calls } = fake(typing.slice(2));
    typeInExponent(field, "3");
    expect(typeInExponent(field, "4")).toBe(false);
    textTyped(field);
    expect(calls).toEqual([]);
    expect(typeInExponent(field, "4")).toBe(true);
    expect(calls).toEqual(["insert 4 @3", "moveAfterParent"]);
  });

  it("etter pil, sletting, klikk eller ny tekst står sifferet der det skrives", () => {
    for (const between of ["ArrowLeft", "ArrowRight", "Backspace", " ", "+", "forget"]) {
      const { field } = fake(typing);
      typeInExponent(field, "1");
      if (between === "forget") forgetHop(field);
      else typeInExponent(field, between);
      expect(typeInExponent(field, "4"), between).toBe(false);
    }
    // Programmet har satt inn tekst (et svar eller en kommando), så feltet er ikke som etter hoppet
    // (review av S11).
    {
      const { field } = fake(typing);
      typeInExponent(field, "1");
      Object.defineProperty(field, "value", { get: () => "2+3^1" });
      expect(typeInExponent(field, "4")).toBe(false);
    }
    // Tekst uten tast der markøren ikke står etter en eksponent av sifre, glemmer hoppet.
    {
      const { field } = fake(typing);
      typeInExponent(field, "1");
      field.position = 1;
      textTyped(field);
      field.position = 4;
      expect(typeInExponent(field, "4")).toBe(false);
    }
    // Uten noe skrevet først (en lagret rad som redigeres).
    expect(typeInExponent(fake(typing.slice(2)).field, "4")).toBe(false);
    // Markøren står ikke rett etter eksponenten.
    const { field } = fake(typing);
    typeInExponent(field, "1");
    field.position = 1;
    expect(typeInExponent(field, "4")).toBe(false);
  });

  it("bare en eksponent av sifre og punktum tar sifferet", () => {
    const after = (list: [number, string][]) => {
      const { last, at } = spots(list);
      return afterNumberExponent(last, last, at);
    };
    expect(after(typing[2].spots)).toBe(true);
    expect(after(typing[4].spots)).toBe(true);
    // `5^{(11)}`, `x^{n}` og `x^{}`.
    expect(
      after([
        [0, ""],
        [0, "5"],
        [1, ""],
        [1, "("],
        [1, "1"],
        [1, "1"],
        [1, ")"],
        [0, "^{(11)}"],
      ]),
    ).toBe(false);
    expect(
      after([
        [0, ""],
        [0, "x"],
        [1, ""],
        [1, "n"],
        [0, "^n"],
      ]),
    ).toBe(false);
    expect(after(empty)).toBe(false);
  });

  it("`)` som lukker eksponentens første parentes går ut", () => {
    const closing = fake([
      { value: "5^{(11}", spots: open, position: 5 },
      { value: "5^{(11)}", spots: open, position: 6 },
      { value: "5^{(11)}", spots: open, position: 7 },
    ]);
    expect(typeInExponent(closing.field, ")")).toBe(true);
    expect(closing.calls).toEqual(["insert ) @5", "moveAfterParent"]);
  });

  it("andre tegn i eksponenten skrives av MathLive som før", () => {
    const { field, calls } = fake([{ value: "5^{(11}", spots: open, position: 5 }]);
    for (const key of ["+", "x", ",", "1", "("]) expect(typeInExponent(field, key)).toBe(false);
    expect(calls).toEqual([]);
  });
});

// #129 (PLs valg 2026-12-25): Backspace rett etter en eksponent sletter det siste tegnet i den.
describe("Backspace etter en eksponent", () => {
  const x2: [number, string][] = [
    [0, ""],
    [0, "x"],
    [1, ""],
    [1, "2"],
    [0, "^2"],
  ];
  const xEmpty: [number, string][] = [
    [0, ""],
    [0, "x"],
    [1, ""],
    [0, "^{}"],
  ];
  const x: [number, string][] = [
    [0, ""],
    [0, "x"],
  ];

  it("sletter sifferet, og en tom eksponent forsvinner med markøren etter grunntallet", () => {
    const { field, calls } = fake([
      { value: "x^2", spots: x2, position: 4 },
      { value: "x^{}", spots: xEmpty, position: 2 },
      { value: "x", spots: x, position: 1 },
    ]);
    expect(deleteFromExponent(field)).toBe(true);
    expect(calls).toEqual(["deleteBackward", "deleteBackward"]);
    expect(field.position).toBe(1);
    // `+` står etter grunntallet.
    expect(typeInExponent(field, "+")).toBe(false);
  });

  it("med sifre igjen står markøren etter eksponenten, og neste siffer går inn igjen (D101)", () => {
    const { field, calls } = fake([
      typing[4],
      { ...typing[1], position: 3 },
      { ...typing[1], position: 4 },
      typing[3],
      typing[4],
    ]);
    expect(deleteFromExponent(field)).toBe(true);
    expect(calls).toEqual(["deleteBackward", "moveAfterParent"]);
    expect(field.position).toBe(4);
    expect(typeInExponent(field, "5")).toBe(true);
    expect(calls.slice(2)).toEqual(["insert 5 @3", "moveAfterParent"]);
  });

  it("slutter eksponenten på en brøk, står markøren der MathLive går inn, så neste ⌫ sletter", () => {
    // `2^{\\sqrt{x}}`: MathLive går inn i roten uten å slette.
    const root: [number, string][] = [
      [0, ""],
      [0, "2"],
      [1, ""],
      [2, ""],
      [2, "x"],
      [1, "\\sqrt{x}"],
      [0, "^{\\sqrt{x}}"],
    ];
    const { field, calls } = fake([
      { value: "2^{\\sqrt{x}}", spots: root, position: 6 },
      { value: "2^{\\sqrt{x}}", spots: root, position: 4 },
    ]);
    expect(deleteFromExponent(field)).toBe(true);
    expect(calls).toEqual(["deleteBackward"]);
    expect(field.position).toBe(4);
  });

  it("andre steder gjør MathLive som før", () => {
    // Etter et vanlig tegn, inne i eksponenten og etter en brøk.
    for (const [spots, position] of [
      [x, 1],
      [x2, 3],
      [fraction, 9],
    ] as [[number, string][], number][]) {
      const { field, calls } = fake([{ value: "", spots, position }]);
      expect(deleteFromExponent(field)).toBe(false);
      expect(calls).toEqual([]);
    }
  });
});

describe("Potens rett etter en eksponent (skjermtastaturet, #130)", () => {
  // `2^{3}`, markøren etter eksponenten (4), og `2^{3^{}}` etter Potens.
  const two3: [number, string][] = [
    [0, ""],
    [0, "2"],
    [1, ""],
    [1, "3"],
    [0, "^3"],
  ];
  const nested: [number, string][] = [
    [0, ""],
    [0, "2"],
    [1, ""],
    [1, "3"],
    [2, ""],
    [1, "^{}"],
    [0, "^{3^{}}"],
  ];

  it("lager eksponenten inne i den som står, og overskriver den ikke", () => {
    const { field, calls } = fake([
      { value: "2^3", spots: two3, position: 4 },
      { value: "2^{3^{}}", spots: nested, position: 4 },
    ]);
    expect(powerInExponent(field)).toBe(true);
    // Inn til etter 3 (posisjon 3), og `^` der.
    expect(calls).toEqual(["typedText ^ @3"]);
    expect(field.position).toBe(4);
  });

  it("ellers lager MathLive eksponenten som før", () => {
    for (const [spots, position] of [
      [two3, 1],
      [two3, 3],
      [fraction, 9],
    ] as [[number, string][], number][]) {
      const { field, calls } = fake([{ value: "", spots, position }]);
      expect(powerInExponent(field)).toBe(false);
      expect(calls).toEqual([]);
    }
  });
});
