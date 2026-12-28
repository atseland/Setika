// B13: opplesningen i CAS-feltet skal beskrive uttrykket CAS regner ut. Testene leser LaTeX gjennom
// MathLives MathML og ekte Speech Rule Engine med appens oppsett, og to uttrykk CAS regner ulikt
// skal ikke høres likt ut.
import { createRequire } from "node:module";
import { convertLatexToMathMl } from "mathlive/ssr";
import { beforeAll, describe, expect, it } from "vitest";
import { spokenLatex } from "../src/cas/liveSpeech";
import { commandNames, forSpeech, speechDocument, SRE_OPTIONS } from "../src/cas/speechMathml";
import help from "../src/generated/hjelp.json";

interface Sre {
  setupEngine(o: Record<string, unknown>): Promise<unknown>;
  engineReady(): Promise<unknown>;
  toSpeech(m: string): string;
}
const SRE = createRequire(import.meta.url)("speech-rule-engine") as Sre;

const LOCALES = ["nb", "nn", "en"] as const;
const commands = commandNames(help.commands);
/** `a11y.field.empty` på hvert språk. */
const EMPTY = { nb: "tom plass", nn: "tom plass", en: "empty slot" };

async function speaker(locale: (typeof LOCALES)[number]) {
  await SRE.setupEngine({ ...SRE_OPTIONS, locale });
  await SRE.engineReady();
}
function say(latex: string, locale: string, functions: string[] = []) {
  const mathml = speechDocument(convertLatexToMathMl(latex), {
    commands,
    functions: new Set(functions),
    groupExponents: locale !== "en",
    placeholder: EMPTY[locale as (typeof LOCALES)[number]],
  });
  return SRE.toSpeech(mathml);
}

describe.each(LOCALES)("opplesning på %s", (locale) => {
  beforeAll(() => speaker(locale));

  // #215: MathLive lager ingen MathML av disse; de leses som tegnene de står for.
  it("leser := fra skjermtastaturet og overstreken", () => {
    const read = (latex: string) => say(spokenLatex(latex), locale);
    expect(read("f(x)\\coloneqq x+1")).toBe(say("f(x):=x+1", locale));
    expect(read("\\overline{x}")).toMatch(locale === "en" ? /^x bar$/ : /^x strek$/);
    expect(read("\\ne")).toMatch(/lik|equal/);
  });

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
      const out = forSpeech(mathml, {
        commands,
        functions: new Set(),
        groupExponents: false,
        placeholder: "tom plass",
      });
      expect(out).toBe(mathml);
    },
  );

  // #156: tegnene MathLive skriver med navn fra HTML, leses, og gir aldri et ugyldig dokument.
  it.each([
    "x\\ne2",
    "2\\times3",
    "6\\div2",
    "\\infty",
    "\\alpha+\\omega",
    "\\lambda x",
    "x~y",
    "~",
  ])("%s har ingen navn XML ikke kjenner", (latex) => {
    const source = speechDocument(convertLatexToMathMl(latex), {
      commands,
      functions: new Set(),
      groupExponents: true,
      placeholder: EMPTY[locale],
    });
    expect(source.match(/&(?!#|amp;|lt;|gt;|quot;|apos;)[^;]*;/g)).toBeNull();
    expect(source).toMatch(/^<math [^>]*>.*<\/math>$/s);
    expect(say(latex, locale)).not.toMatch(/error|undefined/i);
  });
  it("leser ≠ og ikke bare tegnene rundt", () => {
    expect(say("x\\ne2", locale)).not.toBe(say("x=2", locale));
    expect(say("x\\ne2", locale)).toMatch(/lik|equal/);
  });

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
    expect(
      forSpeech(product, {
        commands,
        functions: new Set(),
        groupExponents: true,
        placeholder: "tom plass",
      }),
    ).toBe(product);
    expect(say("a(b+c)", locale)).not.toBe(say("a(b+c)", locale, ["a"]));
    // `\left(…\right)` uten gangetegn fra MathLive leses som uten `\left`.
    expect(say("t\\left(3\\right)", locale)).toBe(say("t(3)", locale));
    expect(say("t\\left(3\\right)", locale)).not.toBe(say("t(3)", locale, ["t"]));
    const solveMathml = forSpeech(convertLatexToMathMl("Løs(q\\cdot(1-q)=0;q)"), {
      commands,
      functions: new Set(),
      groupExponents: true,
      placeholder: "tom plass",
    });
    expect(solveMathml).toContain("<mi>Løs</mi><mo>&#x2061;</mo>");
    expect(solveMathml).not.toContain("<mi>q</mi><mo>&#x2061;</mo>");
  });

  // MathLive setter funksjonsanvendelse etter f, g og h, også inne i et navn: «Integ av ral».
  it("leser kommandonavn med f, g eller h som ett ord", () => {
    for (const name of ["Integral", "Tangent"])
      expect(say(`${name}(x)`, locale)).toBe(say("Deriver(x)", locale).replace("Deriver", name));
    expect(say("gx", locale)).toBe(say("ax", locale).replace("a", "g"));
    expect(say("g(2)", locale, ["g"])).toMatch(locale === "en" ? /^g of 2$/ : /^g av 2$/);
  });

  // Alle skrivemåtene motoren godtar, ikke bare navnet hjelpen viser (NVDA stavet «D e r i v e r t»).
  it("leser andre skrivemåter av en kommando som ett ord", () => {
    for (const name of ["Derivert", "Integrer", "Grenseverdi", "Derivative", "derivert"])
      expect(say(`${name}(x)`, locale)).toBe(say("Deriver(x)", locale).replace("Deriver", name));
  });

  // #117: en tom plass leses som ordet, aldri som XML-feil eller «spørsmålstegn».
  it.each(["\\placeholder{}", "\\frac{2}{\\placeholder{}}", "x^{\\placeholder{}}"])(
    "leser den tomme plassen i %s som et ord",
    (latex) => {
      const said = say(latex, locale);
      expect(said).toContain(EMPTY[locale]);
      expect(said).not.toMatch(/error|spørsmål|question|\?/i);
    },
  );

  it("lar et ? eleven har skrevet stå", () => {
    expect(say("2?", locale)).not.toContain(EMPTY[locale]);
  });

  // MathLive skriver `&nbsp;`, som XML ikke kjenner; SRE skal få MathML den kan lese.
  it("gjør &nbsp; om til et tallmerke", () => {
    const out = forSpeech("<mfrac><mi>x</mi><mi>&nbsp;</mi></mfrac>", {
      commands,
      functions: new Set(),
      groupExponents: true,
      placeholder: EMPTY[locale],
    });
    expect(out).not.toContain("&nbsp;");
    expect(SRE.toSpeech(`<math>${out}</math>`)).not.toMatch(/error/i);
  });
});
