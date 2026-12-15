import { createSignal, For, Show } from "solid-js";
import { SHEET_CHART_TYPES } from "../../generated/contract";
import { t } from "../../i18n";
import { edit, selection, rangeName, sheetApi, type CellDto } from "../../sheet/sheet";
import { ariaBool } from "../../shared/aria";
import { MAX_DECIMALS, shownDecimals, stepDecimals } from "../../sheet/decimals";

export default function SheetTools(props: { active?: CellDto; bold: () => void }) {
  const [panel, setPanel] = createSignal("");
  const [kind, setKind] = createSignal("column");
  const [title, setTitle] = createSignal("");
  const [x, setX] = createSignal("");
  const [y, setY] = createSignal("");
  const toggle = (p: string) => setPanel(panel() === p ? "" : p);
  const range = () => rangeName(selection());
  const style = (key: string, v: string) => void edit(() => sheetApi.style(range(), key, v));
  const flag = (key: "percent" | "thousands" | "border") =>
    style(key, props.active?.[key] ? "0" : "1");
  // Som i Excel: ett steg fra antallet cellen viser nå; formatet gjelder hele markeringen.
  const moreDecimals = (step: 1 | -1) =>
    style("decimals", String(stepDecimals(props.active?.text ?? "", step)));
  const shown = () => shownDecimals(props.active?.text ?? "");
  const add = () => {
    const args = {
      range: range(),
      kind: kind(),
      title: title(),
      x: x(),
      y: kind() === "histogram" ? t("sheet.density") : y(),
    };
    void edit(() => sheetApi.chart(args));
    setPanel("");
  };
  return (
    <>
      <button
        type="button"
        class="tekstknapp kant"
        aria-pressed={ariaBool(panel() === "format")}
        onClick={() => toggle("format")}
      >
        {t("sheet.format")}
      </button>
      <button
        type="button"
        class="tekstknapp kant"
        aria-pressed={ariaBool(panel() === "chart")}
        onClick={() => toggle("chart")}
      >
        {t("sheet.chart")}
      </button>
      <Show when={panel() === "format"}>
        <div class="sheet-options">
          <button
            type="button"
            class="tekstknapp kant"
            aria-pressed={ariaBool(!!props.active?.bold)}
            onClick={() => props.bold()}
          >
            {t("sheet.bold")}
          </button>
          <button
            type="button"
            class="tekstknapp kant"
            aria-pressed={ariaBool(!!props.active?.percent)}
            onClick={() => flag("percent")}
          >
            %
          </button>
          <label>
            {t("sheet.decimals")}{" "}
            <select
              class="felt liten-felt"
              value={String(props.active?.decimals ?? "")}
              onChange={(e) => style("decimals", e.currentTarget.value)}
            >
              <option value="">{t("sheet.auto")}</option>
              <For each={Array.from({ length: 16 }, (_, i) => i)}>
                {(n) => <option value={n}>{n}</option>}
              </For>
            </select>
          </label>
          <button
            type="button"
            class="tekstknapp kant"
            disabled={shown() >= MAX_DECIMALS}
            onClick={() => moreDecimals(1)}
          >
            {t("sheet.moreDecimals")}
          </button>
          <button
            type="button"
            class="tekstknapp kant"
            disabled={shown() === 0}
            onClick={() => moreDecimals(-1)}
          >
            {t("sheet.fewerDecimals")}
          </button>
          <button
            type="button"
            class="tekstknapp kant"
            aria-pressed={ariaBool(!!props.active?.thousands)}
            onClick={() => flag("thousands")}
          >
            {t("sheet.thousands")}
          </button>
          <select
            class="felt liten-felt"
            aria-label={t("sheet.format")}
            value={props.active?.align ?? "auto"}
            onChange={(e) => style("align", e.currentTarget.value)}
          >
            <For each={["auto", "left", "center", "right"] as const}>
              {(a) => <option value={a}>{t(`sheet.${a}`)}</option>}
            </For>
          </select>
          <button
            type="button"
            class="tekstknapp kant"
            aria-pressed={ariaBool(!!props.active?.border)}
            onClick={() => flag("border")}
          >
            {t("sheet.border")}
          </button>
          <label>
            {t("sheet.background")}{" "}
            <input
              type="color"
              value={"#" + (props.active?.background ?? 0xffedaa).toString(16).padStart(6, "0")}
              onChange={(e) => style("background", e.currentTarget.value)}
            />
          </label>
          <button type="button" class="tekstknapp" onClick={() => style("background", "")}>
            {t("sheet.resetFill")}
          </button>
        </div>
      </Show>
      <Show when={panel() === "chart"}>
        <div class="sheet-options">
          <span>{kind() === "histogram" ? t("sheet.histHelp") : t("sheet.chartHelp")}</span>
          <b>{range()}</b>
          <select
            class="felt liten-felt"
            aria-label={t("sheet.chart")}
            value={kind()}
            onChange={(e) => setKind(e.currentTarget.value)}
          >
            <For each={SHEET_CHART_TYPES}>
              {(k) => <option value={k}>{t(`sheet.${k}`)}</option>}
            </For>
          </select>
          <input
            class="felt liten-felt"
            placeholder={t("sheet.chartTitle")}
            value={title()}
            onInput={(e) => setTitle(e.currentTarget.value)}
          />
          <Show when={kind() !== "pie"}>
            <input
              class="felt liten-felt"
              placeholder={t("sheet.axisX")}
              value={x()}
              onInput={(e) => setX(e.currentTarget.value)}
            />
            <input
              class="felt liten-felt"
              placeholder={t("sheet.axisY")}
              disabled={kind() === "histogram"}
              value={kind() === "histogram" ? t("sheet.density") : y()}
              onInput={(e) => setY(e.currentTarget.value)}
            />
          </Show>
          <button type="button" class="tekstknapp kant" onClick={add}>
            {t("sheet.apply")}
          </button>
        </div>
      </Show>
    </>
  );
}
