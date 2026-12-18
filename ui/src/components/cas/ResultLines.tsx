// Linjene under et svar. Motoren bestemmer hvilke linjer som vises og med hvilket tegn; her settes
// de bare opp.
import { For, Show } from "solid-js";
import type { ResultLine, ResultSign } from "../../backend/api";
import { t, type Key } from "../../i18n";
import Formula from "../common/Formula";
import { hole } from "../../cas/answerMarks";
import { clickAnswer, pickable, pressAnswer, registerLine } from "../../cas/answerPick";
import "../../styles/answer-pick.css";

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
  /** Flatene fra motoren vises (klikk på svar, D342). */
  parts?: boolean;
}) {
  const sign = () => SIGNS[props.line.sign];
  const shown = () =>
    props.bare && SHOWN_BY_BUTTON.includes(props.line.sign) ? "" : `${sign().latex} `;
  // Med flater står hver flate mellom merker som Formula gjør om til sitt eget `<mrow>`.
  const parts = () => (props.parts && props.line.parts?.length ? props.line.parts : undefined);
  const value = () =>
    parts()
      ?.map((p, i) => (p.pick ? hole(i, p.latex) : p.latex))
      .join("") ?? props.line.value.latex;
  return (
    <Formula
      latex={`${props.space ?? ""}${shown()}${value()}`}
      parts={parts() !== undefined}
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
  /**
   * Klikk på svar (D342): en flate setter inn verdien, et klikk ellers på linjen hele svaret.
   * Bare i CAS-loggen og besvarelsen, ikke i kalkulatoren.
   */
  pick?: boolean;
}) {
  const bare = () => !!props.bare && bareAnswer(props.lines);
  return (
    <For keyed={false} each={props.lines}>
      {(line) => (
        <div
          class="result-line"
          data-sign={line().sign}
          data-pickable={props.pick && pickable(line()) ? "" : undefined}
          ref={(el) => registerLine(el, line)}
          onPointerDown={(e) => props.pick && pickable(line()) && pressAnswer(e.currentTarget)}
          onClick={(e) => props.pick && clickAnswer(e, line())}
        >
          <ResultFormula
            line={line()}
            space={props.space}
            wrap={props.wrap}
            bare={bare()}
            parts={props.pick}
          />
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
