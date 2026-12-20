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

/** MathLives engelske tekst med appens ord. Formeldelene (fra SRE) og mellomrommene står. */
export function localizeLive(text: string, t: Translate): string {
  const part = (name: string) => t(PARTS[name] ?? "a11y.field.part.other");
  return text.replace(PATTERN, (match, before, out, start, end) => {
    if (match.startsWith("deleted")) return `${t("a11y.field.deleted")}: `;
    if (match.endsWith("selected: ")) return `${before}${t("a11y.field.selected")}: `;
    if (out) return t("a11y.field.out", { part: part(out) });
    if (start) return `${t("a11y.field.start", { part: part(start) })}: `;
    return `; ${t("a11y.field.end", { part: part(end) })}`;
  });
}
