// Linjene under et svar. Motoren bestemmer hvilke linjer som vises og med hvilket tegn; her settes
// de bare opp.
import { For, Show } from "solid-js";
import type { ResultLine, ResultSign } from "../../backend/api";
import { t, type Key } from "../../i18n";
import Formula from "../common/Formula";
import { hole } from "../../cas/answerMarks";
import { clickAnswer, pickable, pressAnswer, registerLine } from "../../cas/answerPick";
import { shownApproximate } from "../../cas/approximate";
import "../../styles/answer-pick.css";

export const SIGNS: Record<ResultSign, { latex: string; text: string; lead: Key }> = {
  equals: { latex: "=", text: "=", lead: "a11y.equals" },
  approx: { latex: "\\approx", text: "≈", lead: "a11y.approx" },
  gives: { latex: "\\rightarrow", text: "→", lead: "a11y.gives" },
  check: { latex: "\\checkmark", text: "✓", lead: "a11y.kept" },
};

/**
 * Tegnet CAS-raden ikke skriver foran svaret: knappen til høyre viser formen (D337). `≈` står
 * alltid i selve svaret når det vises avrundet (D374).
 */
const SHOWN_BY_BUTTON: ResultSign[] = ["check"];

/** Står svaret uten tegn foran i CAS-raden? Bare når raden er beholdt uregnet (✓). */
export const bareAnswer = (lines: ResultLine[]) =>
  lines.length > 0 && SHOWN_BY_BUTTON.includes(lines[0].sign);

export function ResultFormula(props: {
  line: ResultLine;
  space?: string;
  wrap?: boolean;
  /** Uten ✓ foran svaret; skjermleseren får det fortsatt lest. */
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

/**
 * Svaret som tekst (Lineær matematikk). Flatene står som `<span>` med samme nummer som i
 * formelen; motoren sier hvor hver står i teksten (`pick.at`).
 */
function LinearFormula(props: { line: ResultLine; bare?: boolean; parts?: boolean }) {
  const sign = () =>
    props.bare && SHOWN_BY_BUTTON.includes(props.line.sign)
      ? ""
      : `${SIGNS[props.line.sign].text} `;
  const pieces = () => {
    const text = props.line.value.text;
    const picks = props.parts
      ? (props.line.parts ?? [])
          .flatMap((p, part) =>
            p.pick ? [{ part, at: p.pick.at, length: p.pick.text.length }] : [],
          )
          .sort((a, b) => a.at - b.at)
      : [];
    const out: { text: string; part?: number }[] = [];
    let from = 0;
    for (const { part, at, length } of picks) {
      if (at < from || at + length > text.length) continue;
      if (at > from) out.push({ text: text.slice(from, at) });
      out.push({ text: text.slice(at, at + length), part });
      from = at + length;
    }
    if (from < text.length) out.push({ text: text.slice(from) });
    return out;
  };
  return (
    <>
      {sign()}
      <For each={pieces()}>
        {(piece) => (
          <Show when={piece.part !== undefined} fallback={piece.text}>
            <span class="svar-flate" data-part={piece.part}>
              {piece.text}
            </span>
          </Show>
        )}
      </For>
    </>
  );
}

export default function ResultLines(props: {
  lines: ResultLine[];
  space?: string;
  wrap?: boolean;
  /** CAS-raden: ✓ står på knappen, ikke foran svaret (`bareAnswer`). */
  bare?: boolean;
  /**
   * Klikk på svar (D342): en flate setter inn verdien, et klikk ellers på linjen hele svaret.
   * Bare i CAS-loggen og besvarelsen, ikke i kalkulatoren.
   */
  pick?: boolean;
  /** Svaret som tekst (Lineær matematikk), med de samme flatene. */
  linear?: boolean;
}) {
  const bare = () => !!props.bare && bareAnswer(props.lines);
  return (
    <For keyed={false} each={props.lines}>
      {(line) => (
        <div
          class={["result-line", { "result-linear": props.linear }]}
          data-sign={line().sign}
          data-approximate={shownApproximate(line()) ? "" : undefined}
        >
          {/* Klikkflaten er selve svaret; betingelsen under setter ikke inn noe. */}
          <span
            class="result-answer"
            data-pickable={props.pick && pickable(line()) ? "" : undefined}
            ref={(el) => registerLine(el, line)}
            onPointerDown={(e) => props.pick && pickable(line()) && pressAnswer(e.currentTarget)}
            onClick={(e) => props.pick && clickAnswer(e, line())}
          >
            <Show
              when={props.linear}
              fallback={
                <ResultFormula
                  line={line()}
                  space={props.space}
                  wrap={props.wrap}
                  bare={bare()}
                  parts={props.pick}
                />
              }
            >
              <LinearFormula line={line()} bare={bare()} parts={props.pick} />
            </Show>
          </span>
          {/* Betingelsen som gjelder alle løsningene: under svaret, og leses etter det. */}
          <Show when={line().condition}>
            {(condition) => (
              <Show
                when={props.linear}
                fallback={
                  <div class="result-condition">
                    <Formula
                      latex={`${props.space ?? ""}\\text{${t("cas.condition")} } ${condition().latex}`}
                      text={condition().text}
                    />
                  </div>
                }
              >
                {/* Teksten fra motoren er inntastingsformen, «når a ≥ 0»; «når» står alt i teksten. */}
                {` ${t("cas.condition")} ${condition().text.replace(/^når /, "")}`}
              </Show>
            )}
          </Show>
        </div>
      )}
    </For>
  );
}
