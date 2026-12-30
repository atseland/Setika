// Formatgruppene i regnearkets verktøylinje (D339): fet og justering; prosent, desimaler og
// tusenskille; kantlinjer og bakgrunnsfarge. Hver knapp gjelder markeringen, som i Excel.
import { For, Show } from "solid-js";
import type { JSX } from "@solidjs/web";
import { t, type Key } from "../../i18n";
import { edit, selection, rangeName, sheetApi, type CellDto } from "../../sheet/sheet";
import { ariaBool } from "../../shared/aria";
import { arrowNav } from "../../shared/focus";
import { createPopup } from "../../shared/popup";
import { MAX_DECIMALS, currentDecimals, stepDecimals } from "../../sheet/decimals";

/** Ikonene, tegnet for appen (clean room). */
const ALIGN = {
  left: "M4 6h16M4 12h10M4 18h14",
  center: "M4 6h16M7 12h10M5 18h14",
  right: "M4 6h16M10 12h10M6 18h14",
} as const;

/** Fargene i «Bakgrunnsfarge ▾», lyse nok til at teksten kan leses. Er en verdi i dokumentet
 * (som Excel-fyll), ikke en temafarge. */
const FILLS: readonly { key: Key; rgb: number }[] = [
  { key: "sheet.fill.yellow", rgb: 0xffedaa },
  { key: "sheet.fill.green", rgb: 0xd4f0d2 },
  { key: "sheet.fill.blue", rgb: 0xd6e8fa },
  { key: "sheet.fill.pink", rgb: 0xf8d9e4 },
  { key: "sheet.fill.orange", rgb: 0xfde0c2 },
  { key: "sheet.fill.grey", rgb: 0xe4e9ec },
];

const Glyph = (props: { children: JSX.Element }) => (
  <svg class="ik" viewBox="0 0 24 24" aria-hidden="true">
    {props.children}
  </svg>
);

/** En knapp i verktøylinja: ikon eller kort tegn, navnet som `aria-label` og verktøytips. */
function Tool(props: {
  label: string;
  pressed?: boolean;
  disabled?: boolean;
  onClick: () => void;
  children: JSX.Element;
}) {
  return (
    <button
      type="button"
      class="ikonknapp sheet-tool"
      aria-label={props.label}
      title={props.label}
      aria-pressed={props.pressed === undefined ? undefined : ariaBool(props.pressed)}
      disabled={props.disabled}
      onClick={() => props.onClick()}
    >
      {props.children}
    </button>
  );
}

/** Gruppene i rekkefølgen de står i linja; panelet legger dem som ikke får plass, i «⋯» (D339). */
export type ToolGroup = "text" | "number" | "cell";

export default function SheetTools(props: {
  active?: CellDto;
  bold: () => void;
  group: ToolGroup;
}) {
  const range = () => rangeName(selection());
  const style = (key: string, v: string) => void edit(() => sheetApi.style(range(), key, v));
  const flag = (key: "percent" | "thousands" | "border") =>
    style(key, props.active?.[key] ? "0" : "1");
  // Som i Excel: ett steg fra det lagrede formatet, eller fra det cellen viser når den er
  // «Automatisk»; formatet gjelder hele markeringen.
  const step = (by: 1 | -1) => style("decimals", String(stepDecimals(props.active, by)));
  const shown = () => currentDecimals(props.active);
  const align = () => props.active?.align ?? "auto";
  // Trykk på valgt justering gir «Automatisk» igjen (tall til høyre, tekst til venstre).
  const setAlign = (a: keyof typeof ALIGN) => style("align", align() === a ? "auto" : a);
  const fill = createPopup({ focus: "button" });
  const hex = (rgb: number) => "#" + rgb.toString(16).padStart(6, "0");
  const pickFill = (rgb?: number) => {
    fill.close();
    style("background", rgb === undefined ? "" : hex(rgb));
  };
  return (
    <>
      <Show when={props.group === "text"}>
        <div
          class="sheet-group"
          data-group={props.group}
          role="group"
          aria-label={t("sheet.groupText")}
        >
          <Tool label={t("sheet.bold")} pressed={!!props.active?.bold} onClick={props.bold}>
            <b aria-hidden="true" class="sheet-glyph" data-glyph={t("sheet.boldLetter")} />
          </Tool>
          <For each={["left", "center", "right"] as const}>
            {(a) => (
              <Tool label={t(`sheet.${a}`)} pressed={align() === a} onClick={() => setAlign(a)}>
                <Glyph>
                  <path d={ALIGN[a]} />
                </Glyph>
              </Tool>
            )}
          </For>
        </div>
      </Show>
      <Show when={props.group === "number"}>
        <div
          class="sheet-group"
          data-group={props.group}
          role="group"
          aria-label={t("sheet.groupNumber")}
        >
          <Tool
            label={t("sheet.percent")}
            pressed={!!props.active?.percent}
            onClick={() => flag("percent")}
          >
            <span aria-hidden="true" class="sheet-glyph" data-glyph="%" />
          </Tool>
          <Tool label={t("sheet.fewerDecimals")} disabled={shown() === 0} onClick={() => step(-1)}>
            <span aria-hidden="true" class="sheet-glyph mono" data-glyph=".0←" />
          </Tool>
          <Tool
            label={t("sheet.moreDecimals")}
            disabled={shown() >= MAX_DECIMALS}
            onClick={() => step(1)}
          >
            <span aria-hidden="true" class="sheet-glyph mono" data-glyph=".00→" />
          </Tool>
          <Tool
            label={t("sheet.thousands")}
            pressed={!!props.active?.thousands}
            onClick={() => flag("thousands")}
          >
            <span aria-hidden="true" class="sheet-glyph mono" data-glyph="1 000" />
          </Tool>
          {/* Som «Generelt» i Excel: tilbake til desimalene motoren velger selv. */}
          <Tool
            label={t("sheet.autoDecimals")}
            disabled={props.active?.decimals == null}
            onClick={() => style("decimals", "")}
          >
            <span aria-hidden="true" class="sheet-glyph mono" data-glyph={t("sheet.autoGlyph")} />
          </Tool>
        </div>
      </Show>
      <Show when={props.group === "cell"}>
        <div
          class="sheet-group"
          data-group={props.group}
          role="group"
          aria-label={t("sheet.groupCell")}
        >
          <Tool
            label={t("sheet.border")}
            pressed={!!props.active?.border}
            onClick={() => flag("border")}
          >
            <Glyph>
              <rect x="4" y="4" width="16" height="16" />
              <path d="M12 4v16M4 12h16" stroke-dasharray="2 2" />
            </Glyph>
          </Tool>
          <span class="sheet-popup-anker">
            <button
              ref={fill.setButton}
              type="button"
              class="ikonknapp sheet-tool sheet-fill-button"
              aria-label={t("sheet.background")}
              title={t("sheet.background")}
              aria-haspopup="true"
              aria-expanded={ariaBool(fill.open())}
              aria-controls={fill.open() ? fill.panelId : undefined}
              onClick={fill.toggle}
            >
              <Glyph>
                <path d="M5 13l7-8 7 8-7 6z" />
              </Glyph>
              <i
                class="sheet-fill-swatch"
                style={{
                  background:
                    props.active?.background == null ? "transparent" : hex(props.active.background),
                }}
              />
              <svg class="ik ik-s" viewBox="0 0 24 24" aria-hidden="true">
                <path d="m6 9 6 6 6-6" />
              </svg>
            </button>
            <Show when={fill.open()}>
              <div
                ref={fill.setPanel}
                id={fill.panelId}
                class="meny sheet-fill-menu"
                role="group"
                aria-label={t("sheet.background")}
                onKeyDown={arrowNav}
              >
                <div class="sheet-fill-colors">
                  <For each={FILLS}>
                    {(f) => (
                      <button
                        type="button"
                        class="sheet-fill-color"
                        style={{ background: hex(f.rgb) }}
                        aria-label={t(f.key)}
                        title={t(f.key)}
                        onClick={() => pickFill(f.rgb)}
                      />
                    )}
                  </For>
                </div>
                <button type="button" class="menyvalg" onClick={() => pickFill()}>
                  {t("sheet.resetFill")}
                </button>
              </div>
            </Show>
          </span>
        </div>
      </Show>
    </>
  );
}
