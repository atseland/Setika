// Et diagram i arket (D339): flyttes ved å dra, markeres med klikk, og tittel og akser skrives rett
// på diagrammet. «Vis verdier», «Send til grafikk» og «Fjern diagram» ligger i menyen ⋯. Tegningen
// (`SheetChart`) er den samme som i besvarelsen; feltene ligger over den bare her.
import { createEffect, createSignal, flush, Show } from "solid-js";
import type { Commands } from "../../generated/commands";
import type { ChartView } from "../../generated/dto";
import { t, type Key } from "../../i18n";
import { sendChart } from "../../sheet/dataView";
import { chartIndex, edit, setChartIndex, sheetApi } from "../../sheet/sheet";
import { longPress } from "../../shared/longPress";
import ContextMenu, { type MenuSection } from "../common/ContextMenu";
import { valuesChange } from "./ChartGallery";
import SheetChart, { axisNameX } from "./SheetChart";

type Text = "title" | "x" | "y";

/** Hvor feltet står på tegningen, i prosent av `viewBox` 640 × 356 (som tekstene i `SheetChart`). */
/** Diagrammet står 480 px bredt i arket (640 enheter): tekstene gjøres større, så aksetallene og
 * kategoriene leses som ca. 13 px, ikke skalert ned med tegningen (som `CHART_TEXT` i besvarelsen). */
const SHEET_TEXT = 1.25;
/** Bredden diagrammet står med i arket når panelet har plass. */
const CHART_PX = 480;
/** Smaleste diagrammet krymper til før det heller flyttes mot venstre (tekstene blir da ca. 11 px). */
const CHART_MIN_PX = 400;

const PLACE: Record<Text, { left?: string; top: string; key: Key; empty: Key }> = {
  title: { left: "50%", top: "1%", key: "sheet.chartTitle", empty: "sheet.chartTitleEmpty" },
  // Uten `left`: feltet følger aksetallene (`axisNameX`, #109), med kanten der tegningen setter navnet.
  y: { top: "9.5%", key: "sheet.axisY", empty: "sheet.axisY" },
  x: { left: "54%", top: "84%", key: "sheet.axisX", empty: "sheet.axisX" },
};

/** Ett tekstfelt på diagrammet. Teksten lagres når feltet forlates eller ved Enter (ett angresteg). */
function ChartText(props: {
  which: Text;
  chart: ChartView;
  onSave: (text: string) => void;
  /** Teksten står fast: histogrammets y-akse er alltid frekvenstetthet (D330). */
  fixed?: boolean;
}) {
  // Det eleven skriver, til det er lagret; nye svar fra motoren overskriver det ikke.
  const [draft, setDraft] = createSignal<string>();
  const place = () => PLACE[props.which];
  /** Teksten feltet viser: er det tomt, står navnet på feltet der, og det skal få plass (#223). */
  const shown = () => (draft() ?? props.chart[props.which]) || t(place().empty);
  const save = (input: HTMLInputElement) => {
    const text = draft();
    setDraft(undefined);
    if (text !== undefined && text !== props.chart[props.which]) props.onSave(text);
    else input.value = props.chart[props.which];
  };
  return (
    <input
      type="text"
      class={["sheet-chart-text", `sheet-chart-${props.which}`]}
      style={{
        left: place().left ?? `${(axisNameX(props.chart, SHEET_TEXT) / 640) * 100}%`,
        top: place().top,
      }}
      aria-label={t(place().key)}
      placeholder={t(place().empty)}
      readonly={props.fixed}
      value={draft() ?? props.chart[props.which]}
      size={Math.max(4, shown().length + 1)}
      spellcheck="false"
      autocomplete="off"
      onPointerDown={(e) => e.stopPropagation()}
      onInput={(e) => setDraft(e.currentTarget.value)}
      onKeyDown={(e) => {
        e.stopPropagation();
        if (e.key === "Enter") e.currentTarget.blur();
        else if (e.key === "Escape") {
          // Skrivingen må gjelde før `blur` under leser utkastet.
          setDraft(undefined);
          flush();
          e.currentTarget.value = props.chart[props.which];
          e.currentTarget.blur();
        }
      }}
      onBlur={(e) => save(e.currentTarget)}
    />
  );
}

export default function ChartFrame(props: {
  chart: ChartView;
  index: number;
  left: number;
  top: number;
  /** Den synlige delen av arket: venstre kant (rullet) og bredde, i piksler. */
  visible: { left: number; width: number };
  /** Cellen øverst til venstre for et punkt i arket, for flyttingen. */
  cellAt: (x: number, y: number) => string;
  content: () => HTMLElement;
}) {
  let frame!: HTMLDivElement;
  /** Der pekeren tok tak i diagrammet, og om den har flyttet seg mer enn et skjelv (3 px). */
  let grab: { from: [number, number]; moved: boolean } | undefined;
  let cancelPress = () => {};
  const [menu, setMenu] = createSignal<{ x: number; y: number; opener: HTMLElement }>();
  const selected = () => chartIndex() === props.index;
  const hist = () => props.chart.kind === "histogram";
  const axes = () => props.chart.kind !== "pie";
  // Et diagram med venstrekanten i den synlige delen av arket går aldri ut over høyre kant av
  // panelet (#186). Mangler det plass, krymper det først ned mot `CHART_MIN_PX`, så det blir
  // stående ved cellen og ikke dekker dataene til venstre; holder ikke det, flyttes det mot venstre.
  // Hele tegningen krymper, aksetallene med. Står cellen utenfor synet, står diagrammet ved den.
  // Under et drag regnes det samme fra posisjonen pekeren foreslår, så diagrammet kan dras dit det
  // får plass når det krymper.
  const fit = (left: number) => {
    const right = props.visible.left + props.visible.width;
    if (left < props.visible.left || left >= right)
      return { left: Math.max(0, left), width: CHART_PX };
    const width = Math.min(
      props.visible.width,
      Math.max(CHART_MIN_PX, Math.min(CHART_PX, right - left)),
    );
    return { left: Math.max(0, Math.min(left, right - width)), width };
  };
  /** Posisjonen under et drag, til motoren har lagret flyttingen. */
  const [drag, setDrag] = createSignal<{ left: number; top: number }>();
  const shown = () => {
    const at = drag();
    return at ? { ...fit(at.left), top: at.top } : { ...fit(props.left), top: props.top };
  };

  // Klikk utenfor diagrammet (og utenfor «Diagram ▾») opphever markeringen.
  createEffect(selected, (on) => {
    if (!on) return;
    const outside = (event: PointerEvent) => {
      const target = event.target as Element;
      if (frame.contains(target) || target.closest(".sheet-popup-anker, .meny")) return;
      if (chartIndex() === props.index) setChartIndex(undefined);
    };
    document.addEventListener("pointerdown", outside, true);
    return () => document.removeEventListener("pointerdown", outside, true);
  });

  const openMenu = (at: { clientX: number; clientY: number }) => {
    // Et langt trykk har alt tatt tak i diagrammet; det skal stå der det sto.
    grab = undefined;
    setDrag(undefined);
    setChartIndex(props.index);
    setMenu({ x: at.clientX, y: at.clientY, opener: frame });
  };

  /** Bare feltene som endres, sendes; motoren beholder resten (to raske endringer). */
  const save = (change: Omit<Commands["sheet_chart"]["args"], "index">) => {
    const args = { index: props.index, ...change };
    void edit(() => sheetApi.chart(args));
  };
  const values = (on: boolean, frequency?: boolean) =>
    save(valuesChange(props.chart, on, frequency));
  const remove = () => {
    setChartIndex(undefined);
    const index = props.index;
    void edit(() => sheetApi.style("A1", "removeChart", String(index)));
  };

  function sections(): MenuSection[] {
    const shown = props.chart.showValues;
    const show = hist()
      ? [
          {
            label: t("sheet.valuesNone"),
            checked: !shown,
            run: () => values(false),
          },
          {
            label: t("sheet.valuesFrequency"),
            checked: shown && props.chart.frequency,
            run: () => values(true, true),
          },
          {
            label: t("sheet.valuesDensity"),
            checked: shown && !props.chart.frequency,
            run: () => values(true, false),
          },
        ]
      : [
          {
            label: t("sheet.valuesNone"),
            checked: !shown,
            run: () => values(false),
          },
          { label: t("sheet.showValues"), checked: shown, run: () => save({ showValues: true }) },
        ];
    const send =
      props.chart.kind === "line"
        ? [
            {
              label: t("sheet.sendToGraphics"),
              detail: t("sheet.sendLinked"),
              run: () => void sendChart(props.index, false, props.chart),
            },
          ]
        : hist()
          ? [
              {
                label: t("sheet.sendDensity"),
                detail: t("sheet.sendCopy"),
                run: () => void sendChart(props.index, false, props.chart),
              },
              {
                label: t("sheet.sendRelative"),
                detail: t("sheet.sendCopy"),
                run: () => void sendChart(props.index, true, props.chart),
              },
            ]
          : [];
    return [
      { heading: t("sheet.valuesHeading"), items: show },
      { items: send },
      { items: [{ label: t("sheet.removeChart"), run: remove }] },
    ];
  }

  return (
    <div
      ref={(el) => {
        frame = el;
        cancelPress = longPress(el, openMenu);
      }}
      class={["sheet-chart", { "er-valgt": selected() }]}
      style={{
        left: `${shown().left}px`,
        top: `${shown().top}px`,
        width: `${shown().width}px`,
      }}
      tabindex={0}
      role="group"
      aria-label={props.chart.title || t(`sheet.${props.chart.kind}` as "sheet.column")}
      title={t("sheet.moveChart")}
      data-kind={props.chart.kind}
      onDblClick={(e) => e.stopPropagation()}
      onContextMenu={(e) => {
        e.stopPropagation();
        e.preventDefault();
        openMenu(e);
      }}
      onKeyDown={(e) => {
        if (e.target !== frame) return;
        e.stopPropagation();
        if (e.key === "Delete" || e.key === "Backspace") {
          e.preventDefault();
          remove();
        }
      }}
      onFocus={() => setChartIndex(props.index)}
      onPointerDown={(e) => {
        e.stopPropagation();
        setChartIndex(props.index);
        if (e.button !== 0 || e.target.closest("button, input")) return;
        grab = { from: [e.clientX, e.clientY], moved: false };
        e.currentTarget.setPointerCapture(e.pointerId);
      }}
      onPointerMove={(e) => {
        if (!grab) return;
        grab.moved ||= Math.hypot(e.clientX - grab.from[0], e.clientY - grab.from[1]) > 3;
        if (!grab.moved) return;
        cancelPress();
        // Flyttingen regnes fra cellen diagrammet står ved, ikke fra den klemte visningen, så et
        // rent loddrett drag beholder kolonnen og et rent vannrett drag raden.
        setDrag({
          left: props.left + e.clientX - grab.from[0],
          top: Math.max(0, props.top + e.clientY - grab.from[1]),
        });
      }}
      onPointerCancel={() => {
        grab = undefined;
        setDrag(undefined);
      }}
      onPointerUp={() => {
        if (!grab) return;
        const moved = grab.moved;
        grab = undefined;
        // Et klikk uten drag flytter ikke diagrammet: den viste kanten kan være klemt inn fra
        // cellen, og cellen skal stå til eleven drar (#186). Den nye cellen er der den foreslåtte
        // posisjonen havner, ikke der den klemte visningen står.
        const to = drag();
        if (!moved || !to) return setDrag(undefined);
        const box = props.content().getBoundingClientRect();
        const cell = props.cellAt(box.left + to.left + 1, box.top + to.top + 1);
        const index = props.index;
        void edit(() => sheetApi.style(cell, "moveChart", String(index))).finally(() =>
          setDrag(undefined),
        );
      }}
    >
      <SheetChart data={{ ...props.chart, title: "", x: "", y: "" }} textScale={SHEET_TEXT} />
      <ChartText which="title" chart={props.chart} onSave={(title) => save({ title })} />
      <Show when={axes()}>
        <ChartText
          which="y"
          chart={props.chart}
          fixed={props.chart.kind === "histogram"}
          onSave={(y) => save({ y })}
        />
        <ChartText which="x" chart={props.chart} onSave={(x) => save({ x })} />
      </Show>
      <button
        type="button"
        class="ikonknapp sheet-chart-menu"
        aria-label={t("sheet.chartMenu")}
        title={t("sheet.chartMenu")}
        aria-haspopup="menu"
        aria-expanded={menu() ? "true" : "false"}
        onClick={(e) => {
          const box = e.currentTarget.getBoundingClientRect();
          setMenu({ x: box.left, y: box.bottom + 4, opener: e.currentTarget });
        }}
      >
        <svg class="ik" viewBox="0 0 24 24" aria-hidden="true">
          <circle cx="5" cy="12" r="1.2" />
          <circle cx="12" cy="12" r="1.2" />
          <circle cx="19" cy="12" r="1.2" />
        </svg>
      </button>
      <Show when={menu()}>
        {(at) => (
          <ContextMenu
            x={at().x}
            y={at().y}
            label={t("sheet.chartMenu")}
            sections={sections()}
            returnFocus={at().opener}
            onClose={() => setMenu(undefined)}
          />
        )}
      </Show>
    </div>
  );
}
