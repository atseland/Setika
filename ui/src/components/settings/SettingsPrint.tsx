// Utskriftsvisningen: grafikken som vektorbilde, objektene og CAS-radene, uten knapper og paneler.
import { createDeferred, For, Show, untrack } from "solid-js";
import type { ObjectDto, ResultLine } from "../../backend/api";
import { imageRequest } from "../../document/exporting";
import { t } from "../../i18n";
import { panels } from "../../state/layout";
import { booleanValue, rowLines } from "../../cas/lists";
import { rowSliderValues } from "../../cas/sliderText";
import { prefsApi } from "../../backend/prefsApi";
import { snapshot3d } from "../../space/snapshot";
import { casRows, documentState, fail, objects } from "../../state";
import { printPage } from "../../backend/transport";
import Formula from "../common/Formula";
import ResultLines from "../cas/ResultLines";
import { useCover } from "../../shared/cover";
import { pngUrl, svgUrl } from "../../canvas/canvas";
import Note from "../cas/Note";

/** Linjene objektet står med på skjermen; ja/nei-svar skrives med ord. */
const printed = (o: ObjectDto): ResultLine[] => {
  const answer = booleanValue(o);
  return answer ? [{ sign: "equals", value: answer }] : o.result;
};

export default function SettingsPrint(props: { onClose: () => void }) {
  let view!: HTMLDivElement;
  // Uten 2D-grafikk på skjermen skrives bare 3D-visningen ut. Panelene da visningen ble åpnet.
  const shown = untrack(panels);
  const space = shown.includes("graphics3d");
  const flat = !space || shown.includes("graphics");
  // Bildene er øyeblikksbilder fra da visningen ble åpnet: `untrack`, så kameraet (for eksempel
  // automatisk rotering i 3D) og størrelsen ikke bestiller nye bilder.
  const picture = createDeferred(
    () =>
      untrack(() =>
        space
          ? snapshot3d(2, false)
              .then(pngUrl)
              .catch((reason) => (fail(reason), undefined))
          : undefined,
      ),
    { loadingValue: undefined },
  );
  const image = createDeferred(
    () =>
      untrack(() =>
        flat
          ? prefsApi
              .renderSvg(imageRequest("graphics", 1, false))
              .then(svgUrl)
              .catch((reason) => (fail(reason), undefined))
          : undefined,
      ),
    { loadingValue: undefined },
  );
  useCover(() => view);
  // Objekter en CAS-rad eier, står på raden sin; listen tar bare med resten.
  const listed = () => {
    const owned = new Set(casRows().flatMap((row) => row.owns ?? []));
    return objects().filter((o) => o.visible && !owned.has(o.id));
  };

  return (
    <div
      ref={view}
      class="print-view"
      role="dialog"
      aria-modal="true"
      aria-label={t("print.title")}
      onKeyDown={(event) => {
        if (event.key !== "Escape") return;
        event.preventDefault();
        props.onClose();
      }}
    >
      <div class="print-actions">
        <button
          type="button"
          class="tekstknapp primar"
          onClick={() => void printPage(props.onClose).catch(fail)}
        >
          {t("print.print")}
        </button>
        <button type="button" onClick={() => props.onClose()}>
          {t("common.close")}
        </button>
      </div>
      <article>
        <h1>{documentState().name ?? t("document.untitled")}</h1>
        <Show when={image()}>{(src) => <img src={src()} alt={t("panel.graphics")} />}</Show>
        <Show when={picture()}>{(src) => <img src={src()} alt={t("panel.graphics3d")} />}</Show>
        <Show when={listed().length > 0}>
          <h2>{t("algebra.list")}</h2>
          <ul>
            <For each={listed()}>
              {(o) => (
                <li>
                  <Formula latex={o.latex} text={o.text} />
                  <ResultLines lines={printed(o)} space="\\quad " />
                  <Show when={o.note}>{(note) => <Note note={note()} />}</Show>
                </li>
              )}
            </For>
          </ul>
        </Show>
        <Show when={casRows().length > 0}>
          <h2>{t("panel.cas")}</h2>
          <ol>
            <For each={casRows()}>
              {(row) => (
                <Show
                  when={!row.subtask}
                  fallback={
                    /* Et deloppgavemerke er en overskrift, som i CAS-loggen; nummeret beholdes. */
                    <li class="print-subtask">
                      <h3>{row.subtask})</h3>
                      <Show when={row.note}>{(note) => <Note note={note()} />}</Show>
                    </li>
                  }
                >
                  <li>
                    <Show when={row.inputViewLatex} fallback={<code>{row.input}</code>}>
                      <Formula latex={row.inputViewLatex} text={row.input} />
                    </Show>
                    <ResultLines lines={rowLines(row)} space="\\quad " />
                    {/* Verdiene glidene raden eier har nå; svaret over står symbolsk. */}
                    <Show when={rowSliderValues(row)}>{(values) => <p>{values()}</p>}</Show>
                    <Show when={row.fromFigure}>
                      {(figure) => <Note class="cas-figure" note={figure()} />}
                    </Show>
                    {/* Punktene raden laget uten egen rad, som under raden på skjermen. */}
                    <Show when={row.newPoints}>
                      {(points) => <Note class="cas-new-points" note={points()} />}
                    </Show>
                    <Show when={row.note}>{(note) => <Note note={note()} />}</Show>
                  </li>
                </Show>
              )}
            </For>
          </ol>
        </Show>
      </article>
    </div>
  );
}
