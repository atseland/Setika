// Linjene under et svar. Motoren bestemmer hvilke linjer som vises og med hvilket tegn; her settes
// de bare opp.
import { For, Show } from "solid-js";
import type { ResultLine, ResultSign } from "../../backend/api";
import { t, type Key } from "../../i18n";
import Formula from "../common/Formula";

export const SIGNS: Record<ResultSign, { latex: string; lead: Key }> = {
  equals: { latex: "=", lead: "a11y.equals" },
  approx: { latex: "\\approx", lead: "a11y.approx" },
  gives: { latex: "\\rightarrow", lead: "a11y.gives" },
  check: { latex: "\\checkmark", lead: "a11y.kept" },
};

/** Tegnene CAS-raden ikke skriver foran svaret: knappen til høyre viser formen (D337). */
const SHOWN_BY_BUTTON: ResultSign[] = ["approx", "check"];

/**
 * Står svaret uten tegn foran i CAS-raden? Bare når hele svaret har formen knappen viser (første
 * linje er ≈ eller ✓); en ≈-linje under et eksakt svar beholder tegnet.
 */
export const bareAnswer = (lines: ResultLine[]) =>
  lines.length > 0 && SHOWN_BY_BUTTON.includes(lines[0].sign);

export function ResultFormula(props: {
  line: ResultLine;
  space?: string;
  wrap?: boolean;
  /** Uten ≈ og ✓ foran svaret; skjermleseren får dem fortsatt lest. */
  bare?: boolean;
}) {
  const sign = () => SIGNS[props.line.sign];
  const shown = () =>
    props.bare && SHOWN_BY_BUTTON.includes(props.line.sign) ? "" : `${sign().latex} `;
  return (
    <Formula
      latex={`${props.space ?? ""}${shown()}${props.line.value.latex}`}
      text={props.line.value.text}
      lead={sign().lead}
      approximate={props.line.sign === "approx"}
      wrap={props.wrap}
    />
  );
}

export default function ResultLines(props: {
  lines: ResultLine[];
  space?: string;
  wrap?: boolean;
  /** CAS-raden: ≈ og ✓ står på knappen, ikke foran svaret (`bareAnswer`). */
  bare?: boolean;
}) {
  const bare = () => !!props.bare && bareAnswer(props.lines);
  return (
    <For keyed={false} each={props.lines}>
      {(line) => (
        <div class="result-line" data-sign={line().sign}>
          <ResultFormula line={line()} space={props.space} wrap={props.wrap} bare={bare()} />
          {/* Betingelsen som gjelder alle løsningene: under svaret, og leses etter det. */}
          <Show when={line().condition}>
            {(condition) => (
              <div class="result-condition">
                <Formula
                  latex={`${props.space ?? ""}\\text{${t("cas.condition")} } ${condition().latex}`}
                  text={condition().text}
                />
              </div>
            )}
          </Show>
        </div>
      )}
    </For>
  );
}
