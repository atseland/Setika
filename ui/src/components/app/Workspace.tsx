import { hasToolHeader, allToolsOpen, selectTool } from "../../toolbox/geometryTools";
import {
  operationId,
  pendingOperation,
  setPendingOperation,
  operationTitle,
} from "../../toolbox/workTools";
import ToolColumn from "../toolbar/ToolColumn";
import AllTools from "../toolbar/AllTools";
// Kortene for det aktive arbeidsområdet: fast bredde for panelene, og grafikken tar resten.
import {
  createEffect,
  createSignal,
  For,
  lazy,
  Match,
  onSettled,
  Show,
  Loading,
  Switch,
} from "solid-js";
import { t } from "../../i18n";
import { ANALYSIS_ICONS } from "../../toolbox/objectActions";
import { keyboardOpen } from "../../cas/keyboard";
import { setPropertiesFor } from "../../state/selection";
import { closeRegression } from "../../sheet/regression";

import {
  app,
  drill,
  graphicsHideable,
  graphicsShown,
  panels,
  setDrill,
  setPanelWidth,
  sizedSplit,
  toggleGraphics,
  widthOf,
  type PanelId,
} from "../../state/layout";
import MathKeyboard from "../math/MathKeyboard";
import Panelhode from "../common/Panelhode";
import Splitter from "../common/Splitter";
import AngleBadge from "../view/AngleBadge";
import CalculatorPanel from "../cas/CalculatorPanel";
import CasPanel from "../cas/CasPanel";
import GraphicsView from "../view/GraphicsView";
import ProbabilityPanel from "../probability/ProbabilityPanel";
import ProtocolPanel from "../view/ProtocolPanel";
import SheetPanel from "../sheet/SheetPanel";
import RegressionPanel from "../sheet/RegressionPanel";
import TablePanel from "../sheet/TablePanel";
import { ariaBool } from "../../shared/aria";

// three.js lastes først når 3D-panelet vises.
const SpaceView = lazy(() => import("../view/SpaceView"));
// CodeMirror og Ruff lastes først når Python-panelet vises, og Pyodide startes først da.
const PythonPanel = lazy(() => import("../python/PythonPanel"));

function Content(props: { panel: PanelId }) {
  return (
    <Switch fallback={<p class="hint">{t("panel.later")}</p>}>
      <Match when={props.panel === "probability"}>
        <ProbabilityPanel />
      </Match>
      <Match when={props.panel === "cas"}>
        {/* Loggen beholder teksten og valget mens Verditabell eller Steg for steg er åpen. */}
        <div class="panel-slot" hidden={drill() !== undefined}>
          <CasPanel />
        </div>
        <Show when={drill() === "table"}>
          <TablePanel />
        </Show>
        <Show when={drill() === "protocol"}>
          <ProtocolPanel />
        </Show>
        <Show when={drill() === "regression"}>
          <RegressionPanel />
        </Show>
      </Match>
      <Match when={props.panel === "calculator"}>
        <CalculatorPanel />
      </Match>
      <Match when={props.panel === "graphics"}>
        <GraphicsView view="graphics" />
      </Match>
      <Match when={props.panel === "graphics2"}>
        <GraphicsView view="graphics2" />
      </Match>
      <Match when={props.panel === "sheet"}>
        <SheetPanel />
      </Match>
      {/* Suspense bare rundt de lazy kortene: de vises når koden er lastet, uten noe imens. */}
      <Match when={props.panel === "python"}>
        <Loading>
          <PythonPanel />
        </Loading>
      </Match>
      <Match when={props.panel === "graphics3d"}>
        <Loading>
          <SpaceView />
        </Loading>
      </Match>
    </Switch>
  );
}

const ICON = {
  table: ANALYSIS_ICONS.table,
  protocol: "M10 6h10M10 12h10M10 18h10M4 5l1.5-1v4M4 12h2l-2 3h2",
  graphics: "M3 4h18v16H3zM6 16c3-8 5-8 6-4s3 4 6-4",
  regression: "M4 20 20 6M6 15h.01M9 14h.01M11 10h.01M15 10h.01M17 6h.01",
};
const Glyph = (props: { d: string }) => (
  <svg class="ik" viewBox="0 0 24 24" aria-hidden="true">
    <path d={props.d} />
  </svg>
);

/** Panelhodet for panelene som har ett; grafikken og Python har ingen (tittelen er bare for skjermlesere). */
function Header(props: { panel: PanelId }) {
  const cas = () => props.panel === "cas";
  // Verditabell og Steg for steg åpnes i stedet for CAS-loggen.
  const opened = () => (cas() ? drill() : undefined);
  const title = () => t(`panel.${opened() ?? props.panel}`);
  return (
    <Panelhode
      title={title()}
      back={
        opened()
          ? {
              label: t("panel.cas"),
              // Regresjon lukkes først når tabellen er skrevet (`closeRegression`).
              onClick: () =>
                opened() === "regression" ? void closeRegression() : setDrill(undefined),
            }
          : undefined
      }
    >
      <Show when={["cas", "sheet"].includes(props.panel)}>
        <AngleBadge />
      </Show>
      <Show when={graphicsHideable() && props.panel === "sheet"}>
        <button
          type="button"
          class="ikonknapp"
          aria-pressed={ariaBool(graphicsShown())}
          aria-label={t("panel.showGraphics")}
          title={graphicsShown() ? t("panel.hideGraphics") : t("panel.showGraphics")}
          onClick={toggleGraphics}
        >
          <Glyph d={ICON.graphics} />
        </button>
      </Show>
    </Panelhode>
  );
}

const HEADED: PanelId[] = ["cas", "sheet"];
/** SpaceView legger visningsmenyen i den felles verktøylinjen. */
const OWN_HEADER: PanelId[] = ["graphics3d"];

/** Verditabell, Regresjon og Steg for steg i verktøylinja: knappen viser og skjuler panelet (T19). */
function DrillButton(props: { id: "table" | "regression" | "protocol"; class?: string }) {
  const open = () => drill() === props.id;
  return (
    <button
      type="button"
      class={["ikonknapp", props.class]}
      aria-pressed={ariaBool(open())}
      aria-label={t(`panel.${props.id}`)}
      data-tips={t(`panel.${props.id}`)}
      onClick={() => {
        if (!open()) selectTool(operationId(props.id), undefined, { remember: false });
        // Regresjon lukkes først når tabellen er skrevet (`closeRegression`).
        else if (props.id === "regression") void closeRegression();
        else setDrill(undefined);
      }}
    >
      <Glyph d={ICON[props.id]} />
    </button>
  );
}

function SharedActions() {
  return (
    <>
      <AngleBadge />
      <Show when={app() === "cas"}>
        <For each={["table", "regression"] as const}>
          {(id) => <DrillButton id={id} class="ekstra-handling" />}
        </For>
      </Show>
      <DrillButton id="protocol" />
      <Show when={graphicsHideable()}>
        <button
          type="button"
          class="ikonknapp"
          aria-pressed={ariaBool(graphicsShown())}
          aria-label={t("panel.showGraphics")}
          data-tips={graphicsShown() ? t("panel.hideGraphics") : t("panel.showGraphics")}
          onClick={toggleGraphics}
        >
          <Glyph d={ICON.graphics} />
        </button>
      </Show>
      <Show when={app() === "threeD"}>
        <div id="space-actions" />
      </Show>
    </>
  );
}

export default function Workspace() {
  // Egenskapsdialogen hører til delappen; en gammel forespørsel følger ikke med videre.
  createEffect(
    app,
    () => {
      setPropertiesFor(undefined);
    },
    { defer: true },
  );
  // Fast bredde bare når et annet panel deler plassen; ellers fyller panelet flaten.
  const fixed = (panel: PanelId) => (panels().length > 1 ? widthOf(panel) : undefined);
  const grid = (panel: PanelId) => panel === "graphics" || panel === "graphics3d";
  let main!: HTMLElement;
  const [room, setRoom] = createSignal(0);
  onSettled(() => {
    const watch = new ResizeObserver(() => setRoom(main.clientWidth - 1));
    watch.observe(main);
    return () => watch.disconnect();
  });
  return (
    <>
      <Show when={hasToolHeader() ? app() : undefined} keyed>
        {(_app) => (
          <section aria-label={t("work.label")}>
            <ToolColumn trailing={<SharedActions />} />
            <Show when={allToolsOpen()}>
              <AllTools />
            </Show>
            <Show when={pendingOperation()}>
              {(job) => (
                <div class="work-pick" role="status">
                  <b>{operationTitle(job().op)}</b>
                  {t(
                    job().first !== undefined
                      ? "work.second"
                      : ["roots", "extrema", "intersections"].includes(job().op)
                        ? "work.function"
                        : "work.pick",
                  )}
                  <button
                    type="button"
                    class="tekstknapp"
                    onClick={() => setPendingOperation(undefined)}
                  >
                    {t("work.cancel")}
                  </button>
                </div>
              )}
            </Show>
          </section>
        )}
      </Show>
      <main class="workspace kropp" ref={main}>
        <For each={panels()}>
          {(panel) => (
            <section
              id={`panel-${panel}`}
              class={[`panel panel-${panel}`, { "panel-fast": fixed(panel) !== undefined }]}
              style={fixed(panel) ? { "--bredde": `${fixed(panel)}px` } : undefined}
              aria-label={t(`panel.${panel}`)}
            >
              <Show
                when={HEADED.includes(panel) && (panel !== "cas" || !!drill())}
                fallback={
                  <Show when={!OWN_HEADER.includes(panel)}>
                    <h2 class="visually-hidden">{t(`panel.${panel}`)}</h2>
                  </Show>
                }
              >
                <Header panel={panel} />
              </Show>
              <Content panel={panel} />
              {/* Over grafikken, aldri over panelet. */}
              <Show when={grid(panel) && keyboardOpen()}>
                <MathKeyboard />
              </Show>
              {/* Uten grafikk (Kalkulator, skjult grafikk) er tastaturet dokket nederst i det siste panelet,
                så feltet og tastene over det rykker opp i stedet for å bli dekket. */}
              <Show
                when={keyboardOpen() && !graphicsShown() && panel === panels()[panels().length - 1]}
              >
                <MathKeyboard docked />
              </Show>
            </section>
          )}
        </For>
        <Show when={sizedSplit()}>
          {(split) => (
            <Splitter
              value={split().width}
              default={split().fallback}
              room={room}
              controls={`panel-${split().panel}`}
              onChange={setPanelWidth}
            />
          )}
        </Show>
      </main>
    </>
  );
}
