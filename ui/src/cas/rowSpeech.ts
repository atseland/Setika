// Hva en CAS-rad sier til skjermleseren (B29): svaret slik det leses og merknadene under det.
// Selve ordene for matematikken lages i Rust (`a11y_speech`, `a11y_row`). Ren modul uten DOM, så
// den testes i node (`ui/unit/row-speech.test.ts`).
import { shownApproximate } from "./approximate";
import type { CasRow, ResultSign } from "../backend/api";
import type { Key } from "../i18n";
import type { EngineError, ObjectDto } from "../generated/dto";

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
      .filter(shownApproximate)
      .map((line) => ({ text: line.value.text, sign: line.sign })),
  ];
}

/** Det raden har under svaret som gjelder objektet den eier: punkt, søk og graf (E74 (4)). */
export type RowObjectNotes = Pick<
  ObjectDto,
  "extremum" | "searched" | "incomplete" | "approximate" | "noValues" | "tooHeavy"
>;

/**
 * Merknadene under svaret, i rekkefølgen de står i raden, og til slutt tilbudet om glidere med
 * tasten. Det som står i raden, leses også (E74 (4)): ellers hører eleven ikke at grafen mangler
 * eller at «Lag glidere» venter.
 */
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
    | "undefinedNames"
  >,
  t: (key: Key, params?: Record<string, string | number>) => string,
  errorText: (note: EngineError) => string,
  object?: RowObjectNotes,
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
  const found = object
    ? [
        object.extremum && t(`row.extremum.${object.extremum}`),
        object.searched &&
          t("search.limited", { from: object.searched[0], to: object.searched[1] }),
        object.incomplete && t("search.incomplete"),
        object.approximate && t("search.approximate"),
        object.noValues && t("flow.noGraph"),
        object.tooHeavy && t("flow.tooHeavy"),
      ].filter((text): text is string => !!text)
    : [];
  // Raden spør om glidere bare uten feil; feilkortet har sin egen knapp og leses som varsel.
  const names = row.error ? [] : (row.undefinedNames ?? []);
  const sliders = names.length
    ? [
        `${t(names.length === 1 ? "algebra.makeSlider" : "algebra.makeSliders", {
          names: names.join(", "),
        })}, ${t("algebra.makeSlidersKey")}`,
      ]
    : [];
  return [...(decimal ? [decimal] : []), ...notes, ...found, ...sliders];
}

/** Setter delene sammen til én opplesning, med pause mellom og uten dobbelt punktum. */
export function sentences(parts: (string | undefined | null)[]): string {
  const said = parts.filter((part): part is string => !!part);
  return said.map((part, i) => (i < said.length - 1 ? part.replace(/\.$/, "") : part)).join(". ");
}
