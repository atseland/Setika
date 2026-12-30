// «Diagram ▾» og galleriet (D339): ett kort per diagramtype med forhåndsvisning av de markerte
// dataene. Typer som ikke passer, er grå med grunnen; regelen og forhåndsvisningen kommer fra
// motoren (`panels/sheet/charts.rs`). Er et diagram markert i arket, bytter kortet typen på det.
import { createEffect, createSignal, flush, For, Show } from "solid-js";
import type { ChartCard, ChartGallery as Gallery, ChartView } from "../../generated/dto";
import { t } from "../../i18n";
import { ariaBool } from "../../shared/aria";
import { createPopup } from "../../shared/popup";
import { fail } from "../../state";
import { chartIndex, edit, rangeName, selection, setChartIndex, sheetApi } from "../../sheet/sheet";
import SheetChart from "./SheetChart";
import { Glyph } from "../common/Icon";
import { pageZoom } from "../../shared/zoom";

/** Teksten under navnet på et grått kort. */
const UNFIT = {
  area: "sheet.unfit.area",
  oneSeries: "sheet.unfit.oneSeries",
  twoSeries: "sheet.unfit.twoSeries",
  intervals: "sheet.unfit.intervals",
  notNegative: "sheet.unfit.notNegative",
  zero: "sheet.unfit.zero",
  numbers: "sheet.unfit.numbers",
} as const;

/** Linja på et kort som passer, når typen leser dataene på en måte som kan overraske (#55). */
const NOTE = {
  namesOnXAxis: "sheet.note.namesOnXAxis",
  namesOnSectors: "sheet.note.namesOnSectors",
} as const;

const valueNote = (frequency: boolean) =>
  t(frequency ? "sheet.valuesFrequency" : "sheet.valuesDensity");

/** Endringen som gjør diagrammet om til `kind`; histogrammets y-akse er fast (D330), og fra
 * histogrammet tilbake får y-aksen forslaget fra overskriftene. */
function kindChange(chart: ChartView, kind: string, suggestedY: string) {
  if (kind === "histogram")
    return { kind, y: t("sheet.density"), valueNote: valueNote(chart.frequency) };
  if (chart.kind === "histogram") return { kind, y: suggestedY };
  return { kind };
}

/** Endringen av «Vis verdier» og tallet histogrammet viser, med teksten som sier hvilket. */
export function valuesChange(chart: ChartView, showValues: boolean, frequency = chart.frequency) {
  return chart.kind === "histogram"
    ? { showValues, frequency, valueNote: valueNote(frequency) }
    : { showValues };
}

export default function ChartGallery(props: { charts: readonly ChartView[] }) {
  const USABLE = ".sheet-gallery-card:not([aria-disabled='true'])";
  const popup = createPopup({ focus: USABLE });
  const [gallery, setGallery] = createSignal<Gallery>();
  let opener: HTMLButtonElement | undefined;
  let panel: HTMLDivElement | undefined;
  /** Panelet klipper det som går under kanten, så i lave vinduer ruller galleriet selv. */
  const fit = () => {
    const card = panel?.closest(".panel");
    if (!panel || !card) return;
    const zoom = pageZoom();
    const room = card.getBoundingClientRect().bottom - panel.getBoundingClientRect().top;
    panel.style.maxHeight = `${Math.max(120, room / zoom - 8)}px`;
  };
  // Kortene kommer etter svaret fra motoren, etter at `createPopup` har prøvd å flytte fokus. Står
  // fokus fortsatt på knappen (åpnet med tastaturet), går det til første kort som kan brukes.
  const arrived = (reply: Gallery) => {
    setGallery(reply);
    flush();
    fit();
    if (popup.open() && opener && document.activeElement === opener)
      panel?.querySelector<HTMLElement>(USABLE)?.focus();
  };
  const selected = () => {
    const i = chartIndex();
    return i === undefined ? undefined : props.charts.at(i);
  };
  const range = () => selected()?.range ?? rangeName(selection());
  createEffect(
    () => (popup.open() ? range() : ""),
    (area) => {
      setGallery(undefined);
      if (!area) return;
      let current = true;
      sheetApi
        .gallery(area)
        .then((reply) => current && arrived(reply))
        .catch(fail);
      return () => {
        current = false;
      };
    },
  );

  function pick(card: ChartCard) {
    const found = gallery();
    if (card.unfit || !found) return;
    popup.close();
    const chart = selected();
    const index = chartIndex();
    if (chart && index !== undefined) {
      const change = { index, ...kindChange(chart, card.kind, found.y) };
      void edit(() => sheetApi.chart(change));
      return;
    }
    const count = props.charts.length;
    const hist = card.kind === "histogram";
    const args = {
      range: range(),
      kind: card.kind,
      x: found.x,
      y: hist ? t("sheet.density") : found.y,
      frequency: true,
      valueNote: hist ? valueNote(true) : "",
    };
    void edit(async () => {
      const reply = await sheetApi.chart(args);
      // Det nye diagrammet er markert, så tittel og akser kan skrives med en gang.
      if (!reply.error) setChartIndex(count);
      return reply;
    });
  }

  return (
    <span class="sheet-popup-anker sheet-gallery-anker">
      <button
        ref={(el) => {
          opener = el;
          popup.setButton(el);
        }}
        type="button"
        class="tekstknapp sheet-text"
        aria-haspopup="true"
        aria-expanded={ariaBool(popup.open())}
        aria-controls={popup.open() ? popup.panelId : undefined}
        onClick={popup.toggle}
      >
        {t("sheet.chart")}
        <Glyph small d="m6 9 6 6 6-6" />
      </button>
      <Show when={popup.open()}>
        <div
          ref={(el) => {
            panel = el;
            popup.setPanel(el);
          }}
          id={popup.panelId}
          class="meny sheet-gallery"
          role="group"
          aria-label={t("sheet.chart")}
        >
          <p class="hint">{t(selected() ? "sheet.galleryChange" : "sheet.galleryInsert")}</p>
          <Show when={gallery()?.firstRowIsData}>
            <p class="hint">{t("sheet.firstRowIsData")}</p>
          </Show>
          <div class="sheet-gallery-cards">
            <For each={gallery()?.cards ?? []}>
              {(card) => (
                <button
                  type="button"
                  class={["sheet-gallery-card", { "er-aktiv": selected()?.kind === card.kind }]}
                  data-kind={card.kind}
                  aria-disabled={ariaBool(!!card.unfit)}
                  aria-describedby={
                    card.unfit || card.note ? `${popup.panelId}-${card.kind}` : undefined
                  }
                  onClick={() => pick(card)}
                >
                  <span class="sheet-gallery-preview" aria-hidden="true">
                    <Show when={card.preview} fallback={<EmptyPreview />}>
                      {(preview) => <SheetChart data={preview()} />}
                    </Show>
                  </span>
                  <span class="sheet-gallery-name">
                    {t(`sheet.${card.kind}` as "sheet.column")}
                  </span>
                  <Show when={card.unfit}>
                    {(why) => (
                      <span class="sheet-gallery-why" id={`${popup.panelId}-${card.kind}`}>
                        {t(UNFIT[why()])}
                      </span>
                    )}
                  </Show>
                  <Show when={card.note}>
                    {(note) => (
                      <span class="sheet-gallery-why" id={`${popup.panelId}-${card.kind}`}>
                        {t(NOTE[note()])}
                      </span>
                    )}
                  </Show>
                </button>
              )}
            </For>
          </div>
        </div>
      </Show>
    </span>
  );
}

/** Plassen til forhåndsvisningen på et grått kort, så kortene er like høye. */
const EmptyPreview = () => <svg class="sheet-chart-svg" viewBox="0 0 640 356" />;
