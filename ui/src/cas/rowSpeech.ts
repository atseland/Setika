// Hva en CAS-rad sier til skjermleseren (B29): svaret slik det leses og merknadene under det.
// Selve ordene for matematikken lages i Rust (`a11y_speech`, `a11y_row`). Ren modul uten DOM, så
// den testes i node (`ui/unit/row-speech.test.ts`).
import type { CasRow, ResultSign } from "../backend/api";
import type { Key } from "../i18n";
import type { EngineError } from "../generated/dto";

/** En linje av svaret, med tegnet raden viser foran den (`=`, `≈`, pil). */
export interface SpokenLine {
  text: string;
  sign: ResultSign;
}

/** Svaret slik det leses: hele svaret og hver ekstra `≈`-linje. `verdict` er «sann»/«usann». */
export function answerLines(
  row: Pick<CasRow, "output" | "result">,
  verdict?: string,
): SpokenLine[] {
  if (!row.output) return [];
  // En figurrad kan ha et svar uten svarlinjer.
  const sign = row.result.at(0)?.sign ?? "gives";
  const answer: SpokenLine = verdict
    ? { text: verdict, sign: "gives" }
    : { text: row.output.text, sign };
  return [
    answer,
    ...row.result
      .slice(1)
      .filter((line) => line.sign === "approx")
      .map((line) => ({ text: line.value.text, sign: line.sign })),
  ];
}

/** Merknadene under svaret, i rekkefølgen de står i raden. */
export function rowHints(
  row: Pick<
    CasRow,
    | "decimalSuggestion"
    | "pairDecimal"
    | "fromFigure"
    | "scientificNote"
    | "newPoints"
    | "error"
    | "note"
  >,
  t: (key: Key, params?: Record<string, string>) => string,
  errorText: (note: EngineError) => string,
): string[] {
  const decimal = row.decimalSuggestion
    ? row.pairDecimal
      ? t("input.pairDecimal", { number: row.pairDecimal })
      : t("input.commaSeparates")
    : undefined;
  const notes = [
    row.fromFigure,
    row.scientificNote,
    row.newPoints,
    // Forklaringen vises ikke sammen med en feil.
    row.error ? undefined : row.note,
  ].flatMap((note) => (note ? [errorText(note)] : []));
  return decimal ? [decimal, ...notes] : notes;
}

/** Setter delene sammen til én opplesning, med pause mellom og uten dobbelt punktum. */
export function sentences(parts: (string | undefined | null)[]): string {
  const said = parts.filter((part): part is string => !!part);
  return said.map((part, i) => (i < said.length - 1 ? part.replace(/\.$/, "") : part)).join(". ");
}
