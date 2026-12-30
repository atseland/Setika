// Regnearket: et rutenett som bare tegner cellene i utsnittet. Alt innhold ligger i Rust.
//
// Ett inntastingsfelt ligger over den aktive cellen. Det har fokus hele tiden, er usynlig til man
// begynner å skrive, og tar imot taster og utklippstavle.
//
// Her står verktøylinjen, formellinjen og kommandoene. Utsnittet (`sheetViewport`), redigeringen
// (`sheetEditing`), tastene (`sheetKeyboard`), pekeren (`sheetPointer`) og rutenettet (`SheetGrid`)
// har hver sin modul.
import type { EngineError } from "../../backend/api";
import { createEffect, createMemo, createSignal, flush, For, onSettled, Show } from "solid-js";
import { documentEpoch } from "../../state/documentScope";
import { flowApi } from "../../state/flow";
import { errorText, language, t } from "../../i18n";
import {
  cellName,
  edit,
  rangeName,
  selection,
  setSelection,
  setSheetProblem,
  setStatsRequest,
  settled,
  sheetApi,
  sheetProblem,
  commaRange,
  setCommaRange,
  splitColumns,
  setSplitColumns,
  statsRequest,
  type StatsRequest,
} from "../../sheet/sheet";
import { change, fail, revision } from "../../state";
import "../../styles/sheet.css";
import ContextMenu, { type MenuItem } from "../common/ContextMenu";
import SheetStatsDialog from "./SheetStatsDialog";
import SheetTools, { type ToolGroup } from "./SheetTools";
import { createPopup } from "../../shared/popup";
import ChartGallery from "./ChartGallery";
import SheetGrid from "./SheetGrid";
import { leftWithWindow } from "../../shared/windowFocus";
import { sheetClipboard } from "./sheetClipboard";
import { sheetEditing } from "./sheetEditing";
import { sheetKeyboard } from "./sheetKeyboard";
import { sheetPointer } from "./sheetPointer";
import { moved, sheetViewport, type SheetDom } from "./sheetViewport";
import { ariaBool } from "../../shared/aria";
import { reasonText } from "../../backend/transport";
import { Glyph, ToolIcon } from "../common/Icon";
import AngleBadge from "../view/AngleBadge";
import { graphicsShown, toggleGraphics } from "../../state/layout";

/** Gruppene som legges i «⋯» når linja er for smal, i rekkefølgen de står. Linja brytes aldri
 * (D339): formateringen foldes bort fra høyre, og «Diagram» og «Statistikk» sist. «Fil» og knappen
 * for grafikken blir alltid stående. */
type Group = ToolGroup | "formulas" | "data";
const GROUPS: readonly Group[] = ["text", "number", "cell", "formulas", "data"];
const FOLD_ORDER: readonly Group[] = ["formulas", "cell", "number", "text", "data"];
/** Plassen «⋯» tar: knappen og gruppens luft og skillelinje. */
const MORE_WIDTH = 46;
export default function SheetPanel() {
  // Fylles av `ref` når elementene lages.
  const [formulas, setFormulas] = createSignal(false);
  const dom = {} as SheetDom;
  const view = sheetViewport(dom);
  const cell = sheetEditing(view, dom);
  const clipboard = sheetClipboard(moved);
  const [menu, setMenu] = createSignal<{ x: number; y: number }>();
  const [fileMenu, setFileMenu] = createSignal<{
    x: number;
    y: number;
    items: MenuItem[];
    opener: HTMLElement;
  }>();
  const [address, setAddress] = createSignal<string>();
  /** Det eleven skrev i adressefeltet som ikke er en adresse. Det står til hen retter det. */
  const [badAddress, setBadAddress] = createSignal<string>();
  const pointer = sheetPointer(view, cell, dom, () => setMenu(undefined));

  // Kommandoer.

  function structure(rows: boolean, remove: boolean) {
    const b = view.area();
    const at = rows ? b.top : b.left;
    const count = rows ? b.bottom - b.top + 1 : b.right - b.left + 1;
    cell.endRun();
    void edit(() => sheetApi.structure(rows, remove, at, count));
  }

  async function makeList(points: boolean) {
    const range = rangeName(selection());
    await settled();
    const result = await change(sheetApi.makeList(range, points));
    if (result?.status === "error") setSheetProblem(() => errorText(result));
    else setSheetProblem();
  }

  async function statistics() {
    const range = rangeName(selection());
    const b = view.area();
    const born = documentEpoch();
    await settled();
    const request = await suggested(range, b);
    if (born === documentEpoch()) setStatsRequest(request);
  }

  // To tallkolonner er x og y, ikke ett datasett: dialogen viser y-kolonnen for seg.
  async function suggested(range: string, area: StatsRequest["area"]): Promise<StatsRequest> {
    const width = area.right - area.left + 1;
    if (width < 2) return { range, area };
    try {
      const numeric = await flowApi.statsColumns(range);
      const pairs = width === 2 && numeric.length === 2;
      if (pairs || numeric.length === 1) {
        const { top, bottom } = area;
        const col = numeric[numeric.length - 1];
        const part = rangeName({ active: { col, row: top }, end: { col, row: bottom } });
        return { range, area, part };
      }
    } catch (reason) {
      fail(reason);
    }
    return { range, area };
  }

  async function fileCommand(command: "import" | "export" | "xlsx") {
    await settled();
    const { active } = selection();
    let notice: EngineError | null | undefined;
    setCommaRange(undefined);
    setSplitColumns(false);
    try {
      if (command === "import") notice = (await sheetApi.importCsv(cellName(active))).notice;
      else if (command === "xlsx") notice = (await sheetApi.exportExcel()).notice;
      else await sheetApi.exportCsv();
      const found = notice;
      setSheetProblem(found ? () => errorText(found) : undefined);
    } catch (reason) {
      setSheetProblem(() => t("sheet.csvFailed", { reason: reasonText(reason) }));
    }
    await change(Promise.resolve());
    setSplitColumns(notice?.code === "sheet.csvCommaColumns");
    // Bare tall som ble tekst, kan gjøres om til tall.
    if (notice?.code !== "sheet.numbersAsText") return;
    // Det som ble lest inn, ligger nedenfor og til høyre for cellen det ble satt inn i.
    const end = {
      col: Math.max(active.col, view.lastCol()),
      row: Math.max(active.row, view.lastRow()),
    };
    setCommaRange(rangeName({ active, end }));
  }

  const importItem = (): MenuItem => ({
    label: t("sheet.import"),
    run: () => void fileCommand("import"),
  });
  const exportItems = (): MenuItem[] => [
    { label: t("sheet.export"), run: () => void fileCommand("export") },
    { label: t("sheet.exportExcel"), run: () => void fileCommand("xlsx") },
  ];
  function openFileMenu(opener: HTMLElement, items: MenuItem[]) {
    const box = opener.getBoundingClientRect();
    setFileMenu({ x: box.left, y: box.bottom + 4, items, opener });
  }

  function toggleBold() {
    const range = rangeName(selection());
    const bold = !view.cellAt(selection().active)?.bold;
    void edit(() => sheetApi.bold(range, bold));
  }

  const twoColumns = () => view.area().right - view.area().left === 1;

  function menuItems(): MenuItem[] {
    const items: (MenuItem | false)[] = [
      { label: t("sheet.cut"), run: () => clipboard.copy(true) },
      { label: t("sheet.copy"), run: () => clipboard.copy(false) },
      { label: t("sheet.paste"), run: () => void clipboard.pasteFromClipboard() },
      { label: t("sheet.clear"), run: cell.clearSelection },
      !view.view().markers.some(([row]) => row === view.area().top) &&
        !!view.view().next && {
          label: t("sheet.marker"),
          run: () => {
            const row = view.area().top;
            const letter = view.view().next;
            if (letter) void edit(() => sheetApi.style("A" + (row + 1), "marker", letter));
          },
        },
      view.view().markers.some(([row]) => row === view.area().top) && {
        label: t("sheet.removeMarker"),
        run: () => void edit(() => sheetApi.style("A" + (view.area().top + 1), "marker", "")),
      },
      { label: t("sheet.insertRow"), run: () => structure(true, false) },
      { label: t("sheet.deleteRow"), run: () => structure(true, true) },
      { label: t("sheet.insertColumn"), run: () => structure(false, false) },
      { label: t("sheet.deleteColumn"), run: () => structure(false, true) },
      { label: t("sheet.bold"), run: toggleBold },
      { label: t("sheet.makeList"), run: () => void makeList(false) },
      twoColumns() && { label: t("sheet.makePoints"), run: () => void makeList(true) },
      { label: t("sheet.analysis"), run: () => void statistics() },
    ];
    return items.filter((i): i is MenuItem => i !== false);
  }

  function menuAtActive() {
    const p = selection().active;
    view.reveal(p);
    const rect = dom.content.getBoundingClientRect();
    setMenu({
      x: rect.left + view.offsets()[p.col] + 16,
      y: rect.top + view.rowTop(p.row) + view.rowHeight(),
    });
  }

  const { keys, editorKeys } = sheetKeyboard(view, cell, dom, {
    toggleBold,
    openMenu: menuAtActive,
  });

  // Navneboksen.

  function resetAddress() {
    setAddress(undefined);
    setBadAddress(undefined);
  }

  // En annen merking betyr at eleven har gått videre: feltet viser den, ikke det som ble avvist.
  const marked = createMemo(() => rangeName(selection()));
  createEffect(marked, resetAddress, { defer: true });

  /**
   * Klikket som gir feltet fokus, markerer alt, så det eleven skriver, erstatter adressen; neste klikk
   * setter markøren. Markeres når knappen slippes: nettleseren setter markøren når den trykkes ned.
   */
  let entering = false;
  function pressAddress(event: MouseEvent & { currentTarget: HTMLInputElement }) {
    entering = event.button === 0 && document.activeElement !== event.currentTarget;
  }
  function releaseAddress(event: MouseEvent & { currentTarget: HTMLInputElement }) {
    if (!entering) return;
    entering = false;
    event.preventDefault();
    event.currentTarget.select();
  }

  async function goTo(event: KeyboardEvent) {
    if (event.isComposing) return;
    const typed = address() ?? rangeName(selection());
    if (event.key === "Escape" || (event.key === "Enter" && !typed.trim())) {
      event.preventDefault();
      resetAddress();
      return cell.focus();
    }
    if (event.key !== "Enter") return;
    event.preventDefault();
    const born = documentEpoch();
    const next = await sheetApi.address(typed);
    // Svaret gjelder ikke lenger når dokumentet er byttet eller eleven har skrevet videre.
    if (born !== documentEpoch() || typed !== (address() ?? rangeName(selection()))) return;
    if (!next) return void setBadAddress(typed);
    resetAddress();
    setSelection(next);
    view.reveal(next.active);
    cell.focus();
  }

  // Oppryddingen fra `onSettled` kjører før panelets egne `onCleanup`, som i 1.x.
  onSettled(() => () => {
    cell.commit();
    setStatsRequest(undefined);
  });

  // Menyen gjaldt innholdet slik det var.
  createEffect(
    revision,
    () => {
      setMenu(undefined);
    },
    { defer: true },
  );

  let toolbar: HTMLDivElement | undefined;
  const [folded, setFolded] = createSignal(0);
  const isFolded = (g: Group) => FOLD_ORDER.indexOf(g) < folded();
  const more = createPopup({ focus: "button" });
  /** Hvor mange grupper som foldes bort: alle legges ut og måles, og de som ikke får plass, flyttes
   * til «⋯». Skjer før skjermen tegnes (ResizeObserver), så linja blinker ikke. */
  function fitTools() {
    const bar = toolbar;
    if (!bar) return;
    const css = getComputedStyle(bar);
    const room =
      bar.clientWidth - Number.parseFloat(css.paddingLeft) - Number.parseFloat(css.paddingRight);
    setFolded(0);
    flush();
    if (bar.scrollWidth <= bar.clientWidth) return;
    // `offsetWidth` er avrundet, så hver gruppe regnes 1 px bredere.
    const width = (g: Element | null) => (g instanceof HTMLElement ? g.offsetWidth + 1 : 0);
    let used = [...bar.children].reduce((sum, g) => sum + width(g), 0);
    used += MORE_WIDTH;
    let count = 0;
    while (count < FOLD_ORDER.length && used > room)
      used -= width(bar.querySelector(`:scope > [data-group="${FOLD_ORDER[count++]}"]`));
    setFolded(count);
    flush();
  }
  onSettled(() => {
    const bar = toolbar;
    if (!bar) return;
    // Gruppen til høyre blir bredere når merket for grader kommer.
    const right = bar.querySelector<HTMLElement>(".sheet-view");
    let measured = "";
    const watch = new ResizeObserver(() => {
      const now = `${bar.clientWidth} ${right?.offsetWidth ?? 0}`;
      if (now === measured) return;
      measured = now;
      fitTools();
    });
    watch.observe(bar);
    if (right) watch.observe(right);
    return () => watch.disconnect();
  });
  // Tekstene endrer bredden på gruppene. Målingen venter til effekten er ferdig: inne i den tegner
  // ikke `flush` gruppene ut igjen, og den foldede linja ville blitt målt.
  createEffect(language, () => queueMicrotask(fitTools), { defer: true });

  const group = (g: Group) => {
    switch (g) {
      case "formulas":
        return (
          <div class="sheet-group" data-group={g}>
            <button
              type="button"
              class="ikonknapp sheet-tool"
              aria-label={t("sheet.showFormulas")}
              title={t("sheet.showFormulas")}
              aria-pressed={ariaBool(formulas())}
              onClick={() => setFormulas(!formulas())}
            >
              <i aria-hidden="true" class="sheet-glyph sheet-fx" data-glyph={t("sheet.fxGlyph")} />
            </button>
          </div>
        );
      case "data":
        return (
          <div class="sheet-group" data-group={g}>
            <ChartGallery charts={view.view().charts} />
            <button
              type="button"
              class="tekstknapp sheet-text"
              aria-pressed={ariaBool(statsRequest() !== undefined)}
              onClick={() => void statistics()}
            >
              {t("sheet.statistics")}
            </button>
          </div>
        );
      case "text":
      case "number":
      case "cell":
        return <SheetTools active={view.cellAt(selection().active)} bold={toggleBold} group={g} />;
    }
  };

  return (
    <div class="panel-body sheet">
      <div
        ref={(el) => {
          toolbar = el;
        }}
        class="verktoyrad sheet-tools"
        role="toolbar"
        aria-label={t("sheet.toolbar")}
      >
        <div class="sheet-group">
          <button
            type="button"
            class="tekstknapp sheet-text"
            aria-haspopup="menu"
            aria-expanded={ariaBool(fileMenu() !== undefined)}
            onClick={(e) => openFileMenu(e.currentTarget, [importItem(), ...exportItems()])}
          >
            {t("sheet.file")}
            <Glyph small d="m6 9 6 6 6-6" />
          </button>
        </div>
        <For each={GROUPS.filter((g) => g !== "data" && !isFolded(g))}>{(g) => group(g)}</For>
        <Show when={folded() > 0}>
          <div class="sheet-group sheet-more">
            <span class="sheet-popup-anker">
              <button
                ref={more.setButton}
                type="button"
                class="ikonknapp sheet-tool"
                aria-label={t("sheet.more")}
                title={t("sheet.more")}
                aria-haspopup="true"
                aria-expanded={ariaBool(more.open())}
                aria-controls={more.open() ? more.panelId : undefined}
                onClick={more.toggle}
              >
                <svg class="ik" viewBox="0 0 24 24" aria-hidden="true">
                  <path d="M5 12h.01M12 12h.01M19 12h.01" stroke-width="3" />
                </svg>
              </button>
              <Show when={more.open()}>
                <div
                  ref={more.setPanel}
                  id={more.panelId}
                  class="meny sheet-more-menu"
                  role="group"
                  aria-label={t("sheet.more")}
                >
                  <For each={GROUPS.filter(isFolded)}>{(g) => group(g)}</For>
                </div>
              </Show>
            </span>
          </div>
        </Show>
        <Show when={!isFolded("data")}>{group("data")}</Show>
        <div class="sheet-group sheet-view">
          <AngleBadge />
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
        </div>
      </div>
      <div class="sheet-bar">
        <input
          type="text"
          class="felt liten-felt sheet-address"
          aria-label={t("sheet.address")}
          value={address() ?? rangeName(selection())}
          aria-invalid={ariaBool(badAddress() !== undefined)}
          aria-describedby={badAddress() === undefined ? undefined : "sheet-address-problem"}
          onMouseDown={pressAddress}
          onMouseUp={releaseAddress}
          onInput={(e) => {
            setAddress(e.currentTarget.value);
            setBadAddress(undefined);
          }}
          onKeyDown={(event) => void goTo(event).catch(fail)}
          onBlur={(event) =>
            !leftWithWindow(event) && badAddress() === undefined && setAddress(undefined)
          }
          spellcheck="false"
          autocomplete="off"
        />
        <input
          ref={dom.bar}
          type="text"
          data-complete="sheet"
          role="combobox"
          aria-autocomplete="list"
          aria-expanded="false"
          aria-controls="completions"
          class="felt liten-felt sheet-formula"
          aria-label={t("sheet.formula")}
          placeholder={t("sheet.formulaHint")}
          value={cell.editing()?.text ?? view.inputOf(selection().active)}
          onFocus={() => {
            const e = cell.editing();
            if (e) cell.setEditing({ ...e, mode: "bar" });
            else cell.begin("bar");
          }}
          onInput={(e) => cell.setText(e.currentTarget.value)}
          onKeyDown={(event) => {
            if (event.isComposing) return;
            const current = cell.editing();
            if (current) editorKeys(event, current);
          }}
          onBlur={(event) =>
            !leftWithWindow(event) && event.relatedTarget !== dom.sink && cell.commit()
          }
          spellcheck="false"
          autocomplete="off"
        />
      </div>
      <Show when={badAddress()}>
        {(address) => (
          <p class="error" role="alert" id="sheet-address-problem">
            {t("sheet.addressUnknown", { address: address() })}
          </p>
        )}
      </Show>
      <Show when={sheetProblem()}>
        <p class={splitColumns() ? "hint" : "error"} role={splitColumns() ? "status" : "alert"}>
          {sheetProblem()}
          <Show when={splitColumns()}>
            <button type="button" onClick={() => void edit(() => sheetApi.commaAsDecimal())}>
              {t("sheet.commaAsDecimal")}
            </button>
          </Show>
          <Show when={commaRange()}>
            {(range) => (
              <button type="button" onClick={() => void edit(() => sheetApi.usePoints(range()))}>
                {t("sheet.usePoints")}
              </button>
            )}
          </Show>
        </p>
      </Show>
      <SheetGrid
        formulas={formulas()}
        dom={dom}
        view={view}
        cell={cell}
        pointer={pointer}
        clipboard={clipboard}
        onKeyDown={keys}
        onMenu={setMenu}
      />
      <Show when={fileMenu()}>
        {(at) => (
          <ContextMenu
            x={at().x}
            y={at().y}
            label={t("sheet.file")}
            items={at().items}
            returnFocus={at().opener}
            onClose={() => setFileMenu(undefined)}
          />
        )}
      </Show>
      <Show when={menu()}>
        {(at) => (
          <ContextMenu
            x={at().x}
            y={at().y}
            label={t("sheet.menu", { range: rangeName(selection()) })}
            items={menuItems()}
            onClose={() => setMenu(undefined)}
          />
        )}
      </Show>
      <Show when={statsRequest()} keyed>
        {(request) => (
          <SheetStatsDialog request={request} onClose={() => setStatsRequest(undefined)} />
        )}
      </Show>
    </div>
  );
}
