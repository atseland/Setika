// B13: opplesningen i CAS-feltet skal beskrive uttrykket CAS regner ut. Testene leser LaTeX gjennom
// MathLives MathML og ekte Speech Rule Engine med appens oppsett, og to uttrykk CAS regner ulikt
// skal ikke høres likt ut.
import { createRequire } from "node:module";
import { convertLatexToMathMl } from "mathlive/ssr";
import { beforeAll, describe, expect, it } from "vitest";
import { forSpeech, SRE_OPTIONS } from "../src/cas/speechMathml";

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
    // #36 (3): sammensatte indekser og grensene i sum og integral.
    ["x_{n+1}", "x_{n}+1"],
    ["x_{n+1}^{2}", "x_{n}+1^{2}"],
    ["a_{2k}", "a_{2}k"],
    ["\\sum_{k=1}^{n+1}k", "\\sum_{k=1}^{n}1+k"],
    ["\\sum_{k=1}^{n}k", "\\sum_{k}^{n}=1k"],
    ["\\int_{0}^{x+1}t", "\\int_{0}^{x}t+1"],
    ["\\int_{a+1}^{b}t", "\\int_{a}^{b}1+t"],
    ["\\sum_{k=1}k", "\\sum_{k}=1k"],
    ["\\int_{a+1}t", "\\int_{a}1+t"],
  ])("%s og %s leses ulikt", (a, b) => {
    expect(say(a, locale)).not.toBe(say(b, locale));
  });

  // Et negativt tall, et tall og en bokstav som indeks får ingen parentes, og heller ikke den nedre
  // grensen under summetegnet, som SRE avslutter selv («fra … til»).
  it.each(["x_{-1}", "a_{12}", "x_{n}", "\\sum_{k=1}^{n}k", "\\int_{0+1}^{2}t", "\\sum_{k=1}k"])(
    "%s står uten ny parentes i indeksen",
    (latex) => {
      const mathml = convertLatexToMathMl(latex);
      const out = forSpeech(mathml, { commands, functions: new Set(), groupExponents: false });
      expect(out).toBe(mathml);
    },
  );

  // F2: motoren regner `2\frac{1}{3}` som 2·(1/3), ikke som blandet tall.
  it("leser 2\\frac{1}{3} som et produkt", () => {
    expect(say("2\\frac{1}{3}", locale)).toBe(say("2\\cdot\\frac{1}{3}", locale));
  });

  // F1: en funksjon i dokumentet og en kommando leses som kall. Et annet navn foran `(` er ingen
  // funksjon (G4): raden gir en feil, og opplesningen står som MathLive gir den.
  it("leser h(2) som kall bare når h er en funksjon", () => {
    const call = say("h\\left(2\\right)", locale, ["h"]);
    expect(call).toBe(say("g\\left(2\\right)", locale, ["g"]).replace(/\bg\b/, "h"));
    expect(say("h(2)", locale, ["h"])).toBe(call);
    expect(say("h(2)", locale)).not.toBe(call);
    expect(say("ab(2)", locale, ["ab"])).not.toBe(say("ab(2)", locale));
    const product = convertLatexToMathMl("a(b+c)");
    expect(forSpeech(product, { commands, functions: new Set(), groupExponents: true })).toBe(
      product,
    );
    expect(say("a(b+c)", locale)).not.toBe(say("a(b+c)", locale, ["a"]));
    // `\left(…\right)` uten gangetegn fra MathLive leses som uten `\left`.
    expect(say("t\\left(3\\right)", locale)).toBe(say("t(3)", locale));
    expect(say("t\\left(3\\right)", locale)).not.toBe(say("t(3)", locale, ["t"]));
    const solveMathml = forSpeech(convertLatexToMathMl("Løs(q\\cdot(1-q)=0;q)"), {
      commands,
      functions: new Set(),
      groupExponents: true,
    });
    expect(solveMathml).toContain("<mi>Løs</mi><mo>&#x2061;</mo>");
    expect(solveMathml).not.toContain("<mi>q</mi><mo>&#x2061;</mo>");
  });
});
