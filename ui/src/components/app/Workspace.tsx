import { examRules } from "../../state/exam";
import { hasToolHeader, allToolsOpen } from "../../toolbox/geometryTools";
import { pendingOperation, setPendingOperation, operationTitle } from "../../toolbox/workTools";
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
  Switch,
  untrack,
} from "solid-js";
import { t } from "../../i18n";
import { keyboardOpen, setKeyboardOpen } from "../../cas/keyboard";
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
  tool,
  widthOf,
  type PanelId,
} from "../../state/layout";
import { stacked } from "../../state/viewport";
import MathKeyboard from "../math/MathKeyboard";
import LoadGuard from "../common/LoadGuard";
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
import { ToolIcon } from "../common/Icon";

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
        <Show when={drill() === "protocol" && examRules().stepByStep}>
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
      <Match when={props.panel === "sheet"}>
        <SheetPanel />
      </Match>
      {/* Bare rundt de lazy kortene: de vises når koden er lastet, uten noe imens, og med «Prøv
          igjen» når den ikke lot seg laste. */}
      <Match when={props.panel === "python"}>
        <LoadGuard load={PythonPanel.preload}>
          <PythonPanel />
        </LoadGuard>
      </Match>
      <Match when={props.panel === "graphics3d"}>
        <LoadGuard load={SpaceView.preload}>
          <SpaceView />
        </LoadGuard>
      </Match>
    </Switch>
  );
}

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
          <ToolIcon name="graphics" />
        </button>
      </Show>
    </Panelhode>
  );
}

const HEADED: PanelId[] = ["cas", "sheet"];
/** SpaceView legger visningsmenyen i den felles verktøylinjen. */
const OWN_HEADER: PanelId[] = ["graphics3d"];

export default function Workspace() {
  // Egenskapsdialogen hører til delappen; en gammel forespørsel følger ikke med videre.
  createEffect(
    app,
    () => {
      setPropertiesFor(undefined);
    },
    { defer: true },
  );
  // På smal skjerm kan grafikken være skjult av tastaturet (shell.css). Et verktøy brukes i grafikken,
  // og en grafoperasjon (Skjæring) venter på et valg der.
  createEffect(
    () => [tool(), pendingOperation()] as const,
    ([now, operation]) => {
      if ((now !== "move" || operation) && untrack(stacked)) setKeyboardOpen(false);
    },
    { defer: true },
  );
  // Fast bredde bare når et annet panel deler plassen; ellers fyller panelet flaten.
  const fixed = (panel: PanelId) => (panels().length > 1 ? widthOf(panel) : undefined);
  const grid = (panel: PanelId) => panel === "graphics" || panel === "graphics3d";
  /** Panelet tastaturet dokkes i når det ikke ligger over grafikken. */
  const dock = () =>
    stacked() || !graphicsShown()
      ? panels()
          .filter((p) => !grid(p))
          .at(-1)
      : undefined;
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
            <ToolColumn />
            <Show when={allToolsOpen()}>
              <AllTools />
            </Show>
            {/* Statusområdet står fast; bare innholdet kommer og går (WCAG 4.1.3, B6). */}
            <div role="status">
              <Show when={pendingOperation()}>
                {(job) => (
                  <div class="work-pick">
                    <b>{operationTitle(job().op)}</b>
                    {t(
                      job().first !== undefined
                        ? "work.second"
                        : ["roots", "extrema", "inflection", "intersections"].includes(job().op)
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
            </div>
          </section>
        )}
      </Show>
      <main class={["workspace kropp", { stablet: stacked() }]} ref={main}>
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
              <Show when={grid(panel) && keyboardOpen() && !stacked()}>
                <MathKeyboard />
              </Show>
              {/* Uten grafikk (Kalkulator, skjult grafikk) og på smal skjerm er tastaturet dokket nederst i
                panelet, så feltet og tastene over det rykker opp i stedet for å bli dekket. */}
              <Show when={keyboardOpen() && panel === dock()}>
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
