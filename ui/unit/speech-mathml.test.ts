// B13: opplesningen i CAS-feltet skal beskrive uttrykket CAS regner ut. Testene leser LaTeX gjennom
// MathLives MathML og ekte Speech Rule Engine med appens oppsett, og to uttrykk CAS regner ulikt
// skal ikke høres likt ut.
import { readFileSync } from "node:fs";
import { createRequire } from "node:module";
import { convertLatexToMathMl } from "mathlive/ssr";
import { beforeAll, describe, expect, it } from "vitest";
import { FACTOR_LETTERS, forSpeech, SRE_OPTIONS } from "../src/cas/speechMathml";

interface Sre {
  setupEngine(o: Record<string, unknown>): Promise<unknown>;
  engineReady(): Promise<unknown>;
  toSpeech(m: string): string;
}
const SRE = createRequire(import.meta.url)("speech-rule-engine") as Sre;

const LOCALES = ["nb", "nn", "en"] as const;
const commands = new Set(["Løs", "Deriver"]);

async function speaker(locale: (typeof LOCALES)[number]) {
  await SRE.setupEngine({ ...SRE_OPTIONS, locale });
  await SRE.engineReady();
}
function say(latex: string, locale: string, functions: string[] = []) {
  const mathml = forSpeech(convertLatexToMathMl(latex), {
    commands,
    functions: new Set(functions),
    groupExponents: locale !== "en",
  });
  return SRE.toSpeech(`<math>${mathml}</math>`);
}

describe.each(LOCALES)("opplesning på %s", (locale) => {
  beforeAll(() => speaker(locale));

  // F3: slutten på rot, absoluttverdi, brøk og eksponent høres.
  it.each([
    ["\\sqrt{x+1}", "\\sqrt{x}+1"],
    ["\\sqrt[3]{x+1}", "\\sqrt[3]{x}+1"],
    ["\\left|x+1\\right|", "\\left|x\\right|+1"],
    ["\\frac{x+1}{2+1}", "\\frac{x+1}{2}+1"],
    ["e^{2x+1}", "e^{2x}+1"],
    ["x^{n+1}+1", "x^{n+2}"],
  ])("%s og %s leses ulikt", (a, b) => {
    expect(say(a, locale)).not.toBe(say(b, locale));
  });

  // F2: motoren regner `2\frac{1}{3}` som 2·(1/3), ikke som blandet tall.
  it("leser 2\\frac{1}{3} som et produkt", () => {
    expect(say("2\\frac{1}{3}", locale)).toBe(say("2\\cdot\\frac{1}{3}", locale));
  });

  // F1: en funksjon i dokumentet, og en bokstav motoren kaller, leses som kall; bokstaver motoren
  // ganger, står som produkt.
  it("leser h(2) som kall og a(b+c) som produkt", () => {
    const call = say("h\\left(2\\right)", locale, ["h"]);
    expect(call).toBe(say("g\\left(2\\right)", locale, ["g"]).replace(/\bg\b/, "h"));
    expect(say("h(2)", locale)).toBe(call);
    expect(say("ab(2)", locale, ["ab"])).not.toBe(say("ab(2)", locale));
    // `a` er ikke en funksjon: produkt, som motoren; er den det, et kall.
    const product = convertLatexToMathMl("a(b+c)");
    expect(forSpeech(product, { commands, functions: new Set(), groupExponents: true })).toBe(
      product,
    );
    expect(say("a(b+c)", locale)).not.toBe(say("a(b+c)", locale, ["a"]));
    // Er motoren ikke sikker på kallet, leses produktet: `\left(…\right)` uten gangetegn fra
    // MathLive, og en bokstav inni en kommando (variabelen det løses for).
    expect(say("t\\left(3\\right)", locale)).toBe(say("t(3)", locale));
    expect(say("t\\left(3\\right)", locale)).not.toBe(say("t(3)", locale, ["t"]));
    expect(say("h\\left(2\\right)", locale)).toBe(call);
    const solve = say("Løs(q(1-q)=0;q)", locale);
    expect(solve).not.toBe(say("Løs(q(1-q)=0;q)", locale, ["q"]));
    const solveMathml = forSpeech(convertLatexToMathMl("Løs(q(1-q)=0;q)"), {
      commands,
      functions: new Set(),
      groupExponents: true,
    });
    expect(solveMathml).toContain("<mi>Løs</mi><mo>&#x2061;</mo>");
    expect(solveMathml).not.toContain("<mi>q</mi><mo>&#x2061;</mo>");
  });
});

it("bokstavene som ganges, er de samme som i motoren", () => {
  const rust = readFileSync(
    new URL("../../crates/setika-expr/src/builtins.rs", import.meta.url),
    "utf8",
  );
  expect(rust).toContain(`FACTOR_LETTERS: &str = "${FACTOR_LETTERS}";`);
});
