// Fra diagramkortet til 2D-grafikken (B30 Q49): linjediagrammet kobles til cellene, histogrammet
// kopieres. Motorsiden er `panels/sheet/graphics.rs`. Står ikke i `SheetChart`, som også er i PDF-en.
import { createSignal, Show } from "solid-js";
import type { ChartView } from "../../generated/dto";
import { t } from "../../i18n";
import { sendChart } from "../../sheet/dataView";
import { onNewDocument } from "../../state/documentScope";

// Utenfor kortet: kortene bygges på nytt hver gang arket hentes.
const [relative, setRelative] = createSignal(false);
onNewDocument(() => setRelative(false));

export default function ChartSend(props: { index: number; data: ChartView }) {
  const histogram = () => props.data.kind === "histogram";
  return (
    <div class="sheet-chart-send">
      <Show when={histogram()}>
        <select
          class="felt liten-felt"
          aria-label={t("sheet.sendAs")}
          value={relative() ? "relative" : "density"}
          onChange={(e) => setRelative(e.currentTarget.value === "relative")}
        >
          <option value="density">{t("sheet.density")}</option>
          <option value="relative">{t("sheet.relativeDensity")}</option>
        </select>
      </Show>
      <button
        type="button"
        class="tekstknapp kant"
        onClick={() => void sendChart(props.index, histogram() && relative(), props.data)}
      >
        {t(histogram() ? "sheet.stats.toGraphics" : "sheet.sendToGraphics")}
      </button>
      <span>{t(histogram() ? "sheet.sendCopy" : "sheet.sendLinked")}</span>
    </div>
  );
}
