// MathLives `aria-live`-tekst i CAS-feltet på appens språk (B13, WCAG 3.1.2). Formelen selv leses av
// Speech Rule Engine (`speech.ts`); ordene rundt den («start of numerator», «deleted:») er faste
// engelske ord i MathLives `defaultAnnounceHook` (0.111.4), og byttes her. Ren modul uten DOM, så
// den testes i node (`ui/unit/live-speech.test.ts`).
import type { Key } from "../i18n";

/** MathLives navn på delene (`relationName`), og ordet vi bruker. Resten blir «delen». */
const PARTS: Record<string, Key> = {
  mathfield: "a11y.field.part.field",
  "math field": "a11y.field.part.field",
  numerator: "a11y.field.part.numerator",
  denominator: "a11y.field.part.denominator",
  fraction: "a11y.field.part.fraction",
  radicand: "a11y.field.part.radicand",
  "square root": "a11y.field.part.root",
  index: "a11y.field.part.index",
  "superscript and subscript": "a11y.field.part.supsub",
  "subscript-superscript": "a11y.field.part.supsub",
  superscript: "a11y.field.part.superscript",
  subscript: "a11y.field.part.subscript",
  delimiter: "a11y.field.part.delimiter",
  text: "a11y.field.part.text",
  array: "a11y.field.part.array",
  group: "a11y.field.part.group",
  placeholder: "a11y.field.part.placeholder",
  prompt: "a11y.field.part.placeholder",
};

/** Navnet på en del, og `undefined` der MathLives eget navn får stå. */
type PartName = Key | undefined;
/** `inside`: delen markøren står i. `out`: delene den gikk ut av, i MathLives rekkefølge. */
export interface LivePlace {
  inside: PartName;
  out: PartName[];
}

/**
 * MathLives navn gjelder leddet foran markøren, ikke delen den står i, og er «first» eller «parent»
 * for de fleste (#36). Her er navnene fra formelen selv: delen markøren står i (`inside`, gren `at`),
 * og hele leddet den går ut av (`whole`). `latex` er leddet grenen hører til.
 */
export function partNames(latex: string, at: number): { inside: PartName; whole: PartName } {
  const both = (key: Key) => ({ inside: key, whole: key });
  if (/^\\([dtc]?frac|binom)/.test(latex))
    return {
      inside: at === 0 ? "a11y.field.part.numerator" : "a11y.field.part.denominator",
      whole: "a11y.field.part.fraction",
    };
  if (latex.startsWith("\\sqrt"))
    return {
      inside:
        latex.startsWith("\\sqrt[") && at === 0
          ? "a11y.field.part.index"
          : "a11y.field.part.radicand",
      whole: "a11y.field.part.root",
    };
  if (/^\\left(\||\\vert|\\lvert)/.test(latex)) return both("a11y.field.part.abs");
  if (latex.startsWith("\\left")) return both("a11y.field.part.delimiter");
  if (latex.startsWith("\\begin"))
    return { inside: "a11y.field.part.cell", whole: "a11y.field.part.array" };
  if (/^\\(overrightarrow|vec)(?![a-z])/.test(latex)) return both("a11y.field.part.vector");
  if (/^\\(operatorname|mathrm)/.test(latex)) return both("a11y.field.part.name");
  if (/^[_^]/.test(latex))
    return {
      inside:
        latex.startsWith("_") && at === 0
          ? "a11y.field.part.subscript"
          : "a11y.field.part.superscript",
      whole: undefined,
    };
  return { inside: undefined, whole: undefined };
}
const OTHER = [
  "accented",
  "box",
  "chemical formula",
  "cross out",
  "extensible symbol",
  "error",
  "first",
  "LaTeX",
  "line",
  "operator",
  "over-under",
  "rule",
  "space",
  "spacing",
  "parent",
];
// Lengste navn først, så «superscript and subscript» ikke blir «superscript».
const NAMES = [...Object.keys(PARTS), ...OTHER]
  .sort((a, b) => b.length - a.length)
  .map((name) => name.replace(/[.*+?^${}()|[\]\\-]/g, "\\$&"))
  .join("|");
const PATTERN = new RegExp(
  `^deleted: |(^|;)selected: |out of (${NAMES})(?=;)|start of (${NAMES}): |; end of (${NAMES})`,
  "g",
);

type Translate = (key: Key, params?: Record<string, string | number>) => string;

/**
 * MathLives engelske tekst med appens ord. Formeldelene (fra SRE) og mellomrommene står. `place` er
 * delene av formelen teksten gjelder (`livePlace`); uten den brukes MathLives egne navn.
 */
export function localizeLive(text: string, t: Translate, place?: LivePlace): string {
  let left = 0;
  const part = (name: string) => t(PARTS[name] ?? "a11y.field.part.other");
  return text.replace(PATTERN, (match, before, out, start, end) => {
    if (match.startsWith("deleted")) return `${t("a11y.field.deleted")}: `;
    if (match.endsWith("selected: ")) return `${before}${t("a11y.field.selected")}: `;
    if (out) {
      const whole = place?.out[left++];
      return t("a11y.field.out", { part: whole ? t(whole) : part(out) });
    }
    const inside = place?.inside ? t(place.inside) : part(start ?? end);
    if (start) return `${t("a11y.field.start", { part: inside })}: `;
    return `; ${t("a11y.field.end", { part: inside })}`;
  });
}

/** Tegnene MathLive ikke lager MathML av, så talen mangler dem, og det samme skrevet med tegn den leser. */
const UNREAD: [RegExp, string][] = [
  [/\\(?:coloneqq|colonequals)(?![a-zA-Z])/g, ":="],
  [/\\overline(?![a-zA-Z])/g, "\\bar"],
];

/** `latex` slik det skal leses opp; uendret når MathLive leser alt i det (#215). */
export const spokenLatex = (latex: string) =>
  UNREAD.reduce((all, [sign, read]) => all.replace(sign, read), latex);

const LIVE =
  /^((?:out of [^;]+;)*(?:deleted: |selected: |start of [^:;]+: )?)(.*?)(; end of .*)?$/s;

/**
 * MathLives engelske `aria-live`-tekst, der leddet den gjelder (`latex`), er satt inn når MathLive ikke
 * leste det: tegnene i `UNREAD`, og et tegn MathLive bare kan lese i en hel formel (`\\ne`, #215).
 */
export function fillLive(text: string, latex: string, speak: (latex: string) => string): string {
  const match = LIVE.exec(text.replace(/ [\u00a0\u202f] $/, ""));
  const readable = spokenLatex(latex);
  if (!match || !latex.trim()) return text;
  const [, lead, read, end = ""] = match;
  if (read.trim() && readable === latex) return text;
  const said = speak(readable).trim();
  return said ? lead + said + end : text;
}
