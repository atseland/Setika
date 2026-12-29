import { Show } from "solid-js";
import type { Failure } from "../../backend/api";
import { errorText, t } from "../../i18n";
import { makeSlidersLabel, SLIDERS_SHORTCUT, undefinedNames } from "../../toolbox/sliders";
import Formula from "../common/Formula";

/**
 * Feilen med teksten den gjelder. `latex`: mattefeltets innhold kunne ikke leses som tekst (`latex.*`),
 * så kilden er feltets LaTeX, vist som formel slik eleven skrev den (#102).
 */
export type SourcedFailure = Failure & { source: string; latex?: string };

/**
 * Feilmelding i elevens ord, med det feilaktige stedet i teksten markert. Kortet er aldri rødt:
 * `fysikk-flate` med et rolig ikon. Gjelder feilen navn som ikke er definert, og `onCreateSliders`
 * er gitt, har den en knapp som sender det samme på nytt med glidere.
 */
export default function InputError(props: {
  error: SourcedFailure;
  id?: string;
  onCreateSliders?: () => void;
  onCorrect?: (source: string) => void;
}) {
  const correction = () => {
    const { code, params, source, start, end } = props.error;
    // D367: `z(x, y) := uttrykk` i rommet skrives som flaten `z = uttrykk`, hele raden.
    if (
      props.onCorrect &&
      code === "parse.coordinateName" &&
      typeof params?.suggestion === "string"
    ) {
      return {
        label: t("input.writeAsSurface", { surface: params.suggestion }),
        source: params.suggestion,
      };
    }
    // D402: likningene med klammer, eller linjen som vektorfunksjon, hele raden.
    if (
      props.onCorrect &&
      (code === "row.parameterBraces" || code === "row.parameterDomain") &&
      typeof params?.suggestion === "string"
    ) {
      return {
        label: t("input.correctDecimal", { number: params.suggestion }),
        source: params.suggestion,
      };
    }
    if (
      props.onCorrect &&
      (code === "parse.product" ||
        code === "parse.spacedProduct" ||
        code === "parse.notAFunction" ||
        code === "parse.functionPower" ||
        code === "parse.inverseNotation" ||
        code === "parse.pointPairName") &&
      typeof params?.suggestion === "string"
    ) {
      return {
        label: t("input.correctDecimal", { number: params.suggestion }),
        source: source.slice(0, start) + params.suggestion + source.slice(end),
      };
    }
    const number = params?.name;
    if (!props.onCorrect || code !== "decimalComma" || typeof number !== "string") return;
    if (source.slice(start, end) !== number.replace(".", ",")) return;
    return {
      label: t("input.correctDecimal", { number }),
      source: source.slice(0, start) + number + source.slice(end),
    };
  };
  const names = () => (props.onCreateSliders ? undefinedNames(props.error) : []);
  return (
    <div class="error melding-boks feilkort" role="alert" id={props.id}>
      <svg class="ik" viewBox="0 0 24 24" aria-hidden="true">
        <circle cx="12" cy="12" r="9" />
        <path d="M12 7.5v5.5M12 16.5h.01" />
      </svg>
      <div class="feil-innhold">
        <p>{errorText(props.error)}</p>
        <Show
          when={props.error.latex}
          fallback={
            <code>
              {props.error.source.slice(0, props.error.start)}
              <mark>{props.error.source.slice(props.error.start, props.error.end) || " "}</mark>
              {props.error.source.slice(props.error.end)}
            </code>
          }
        >
          {(latex) => (
            <code>
              {/* En tom boks fra skjermtastaturet er en plassholder i MathLive, ikke i KaTeX. */}
              <Formula latex={latex().replaceAll("\\placeholder{}", "\\square")} />
            </code>
          )}
        </Show>
        <Show when={correction()}>
          {(fix) => (
            <button
              type="button"
              class="tekstknapp kant chip"
              onMouseDown={(event) => event.preventDefault()}
              onClick={() => props.onCorrect?.(fix().source)}
            >
              {fix().label}
            </button>
          )}
        </Show>
        <Show when={names().length > 0}>
          <p class="feil-handlinger">
            <button
              type="button"
              class="tekstknapp kant chip"
              title={t("algebra.makeSlidersKey")}
              aria-keyshortcuts={SLIDERS_SHORTCUT}
              onClick={() => props.onCreateSliders?.()}
            >
              {makeSlidersLabel(names())}
            </button>{" "}
            <span class="hint">{t("algebra.makeSlidersKey")}</span>
          </p>
        </Show>
      </div>
    </div>
  );
}
