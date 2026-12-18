// Halen av verktøylinja (D344): Regresjon og Vis grafikken står fast ytterst i alle bredder.
// Verditabell ligger i Graf, og Steg for steg i «Visning» og «Alle verktøy».
import { Show } from "solid-js";
import { t } from "../../i18n";
import { ariaBool } from "../../shared/aria";
import { closeRegression } from "../../sheet/regression";
import { app, drill, graphicsHideable, graphicsShown, toggleGraphics } from "../../state/layout";
import { selectTool } from "../../toolbox/geometryTools";
import { operationId } from "../../toolbox/workTools";
import { ToolIcon } from "../common/Icon";
import AngleBadge from "../view/AngleBadge";

export default function ToolbarTail() {
  const regression = () => drill() === "regression";
  return (
    <>
      <AngleBadge />
      <Show when={app() === "cas"}>
        <button
          type="button"
          class="ikonknapp"
          aria-pressed={ariaBool(regression())}
          aria-label={t("panel.regression")}
          data-tips={t("panel.regression")}
          onClick={() => {
            if (!regression())
              selectTool(operationId("regression"), undefined, { remember: false });
            // Regresjon lukkes først når tabellen er skrevet (`closeRegression`).
            else void closeRegression();
          }}
        >
          <ToolIcon name="regression" />
        </button>
      </Show>
      <Show when={graphicsHideable()}>
        <button
          type="button"
          class="ikonknapp"
          aria-pressed={ariaBool(graphicsShown())}
          aria-label={t("panel.showGraphics")}
          data-tips={graphicsShown() ? t("panel.hideGraphics") : t("panel.showGraphics")}
          onClick={toggleGraphics}
        >
          <ToolIcon name="graphics" />
        </button>
      </Show>
      <Show when={app() === "threeD"}>
        <div id="space-actions" />
      </Show>
    </>
  );
}
