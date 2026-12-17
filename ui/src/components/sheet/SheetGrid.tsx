// Rutenettet: overskriftene, cellene i utsnittet, merkingen og inntastingsfeltet over den aktive
// cellen.
import SheetChart from "./SheetChart";
import ChartSend from "./ChartSend";
import RenameSubtask from "./RenameSubtask";
import { createMemo, For, Show } from "solid-js";
import { t } from "../../i18n";
import { leftWithWindow } from "../../shared/windowFocus";
import { cellName, COLS, columnName, edit, ROWS, selection, sheetApi } from "../../sheet/sheet";
import type { sheetClipboard } from "./sheetClipboard";
import type { SheetEditing } from "./sheetEditing";
import type { SheetPointer } from "./sheetPointer";
import type { SheetDom, SheetViewport } from "./sheetViewport";
import { ariaBool } from "../../shared/aria";

import { cellInk } from "./cellInk";
export default function SheetGrid(props: {
  formulas: boolean;
  dom: SheetDom;
  view: SheetViewport;
  cell: SheetEditing;
  pointer: SheetPointer;
  clipboard: ReturnType<typeof sheetClipboard>;
  onKeyDown: (event: KeyboardEvent) => void;
  onMenu: (at: { x: number; y: number }) => void;
}) {
  // oxlint-disable-next-line solid/reactivity -- hjelperne lages én gang i SheetPanel og byttes ikke
  const { dom, view, cell, pointer } = props;
  const editorBox = () => {
    const p = cell.editing()?.at ?? selection().active;
    return {
      left: `${view.offsets()[p.col]}px`,
      top: `${view.rowTop(p.row)}px`,
      "min-width": `${view.widthOf(p.col)}px`,
      height: `${view.rowHeight()}px`,
    };
  };
  const visibleEditor = () => {
    const e = cell.editing();
    return e !== undefined && e.mode !== "bar";
  };

  return (
    <div
      class="sheet-grid"
      role="grid"
      aria-label={t("panel.sheet")}
      aria-rowcount={ROWS}
      aria-colcount={COLS}
    >
      <div class="sheet-corner" />
      <div class="sheet-columns">
        <div role="row" style={{ transform: `translateX(${-view.scroll().left}px)` }}>
          <For keyed={false} each={view.colList()}>
            {(col) => (
              <div
                role="columnheader"
                class={[
                  "sheet-head",
                  { selected: col() >= view.area().left && col() <= view.area().right },
                ]}
                style={{ left: `${view.offsets()[col()]}px`, width: `${view.widthOf(col())}px` }}
                onPointerDown={(e) => {
                  e.preventDefault();
                  if (e.button === 0) pointer.selectHeader(false, col(), e.shiftKey);
                }}
                onContextMenu={(e) => {
                  e.preventDefault();
                  pointer.selectHeader(false, col(), false);
                  props.onMenu({ x: e.clientX, y: e.clientY });
                }}
              >
                {columnName(col())}
                <span
                  class="sheet-resize"
                  aria-hidden="true"
                  title={t("sheet.resize", { column: columnName(col()) })}
                  onPointerDown={(e) => pointer.resizeStart(e, col())}
                  onDblClick={() => void edit(() => sheetApi.columnWidth(col(), null))}
                />
              </div>
            )}
          </For>
        </div>
      </div>
      <div class="sheet-rows">
        <div style={{ transform: `translateY(${-view.scroll().top}px)` }}>
          <For keyed={false} each={view.rowList()}>
            {(row) => (
              <div
                // Radnummeret leses fra radens egen overskrift.
                aria-hidden="true"
                class={[
                  "sheet-head",
                  { selected: row() >= view.area().top && row() <= view.area().bottom },
                ]}
                style={{ top: `${view.rowTop(row())}px` }}
                onPointerDown={(e) => {
                  e.preventDefault();
                  if (e.button === 0) pointer.selectHeader(true, row(), e.shiftKey);
                }}
                onContextMenu={(e) => {
                  e.preventDefault();
                  pointer.selectHeader(true, row(), false);
                  props.onMenu({ x: e.clientX, y: e.clientY });
                }}
              >
                {row() + 1}
              </div>
            )}
          </For>
        </div>
      </div>
      <div ref={dom.body} class="sheet-body" onScroll={view.scrolled}>
        <div
          ref={dom.content}
          class="sheet-content"
          style={{ width: `${view.offsets()[COLS]}px`, height: `${view.rowTop(ROWS)}px` }}
          onPointerDown={pointer.pointerDown}
          onPointerMove={pointer.pointerMove}
          onPointerUp={pointer.pointerUp}
          onLostPointerCapture={pointer.release}
          onDblClick={pointer.doubleClick}
          onContextMenu={(e) => {
            e.preventDefault();
            props.onMenu({ x: e.clientX, y: e.clientY });
          }}
        >
          <For keyed={false} each={view.rowList()}>
            {(row) => {
              // Ett abonnement per synlig rad i stedet for ett per celle og attributt.
              const offsets = createMemo(() => view.offsets());
              const cells = createMemo(() => view.cells());
              const selected = createMemo(() => {
                const area = view.area();
                return row() >= area.top && row() <= area.bottom ? area : undefined;
              });
              return (
                <div
                  class="sheet-row"
                  role="row"
                  aria-rowindex={row() + 1}
                  style={{ top: `${view.rowTop(row())}px` }}
                >
                  <span class="visually-hidden" role="rowheader">
                    {row() + 1}
                  </span>
                  <For keyed={false} each={view.colList()}>
                    {(col) => {
                      const content = createMemo(() => cells().get(row() * COLS + col()));
                      const marked = () => {
                        const area = selected();
                        return !!area && col() >= area.left && col() <= area.right;
                      };
                      const name = () => cellName({ col: col(), row: row() });
                      return (
                        <div
                          class={[
                            "sheet-cell",
                            content()?.kind ?? "empty",
                            `align-${content()?.align ?? "auto"}`,
                            { bold: content()?.bold },
                          ]}
                          role="gridcell"
                          data-cell={name()}
                          aria-colindex={col() + 1}
                          aria-selected={ariaBool(marked())}
                          title={
                            // Tomme celler leser ikke «Vis formler»: ellers abonnerer hver celle
                            // i rutenettet på bryteren (HUGE_FAN_OUT i Solid 2).
                            content() && (content()?.kind === "error" || props.formulas)
                              ? content()?.input
                              : undefined
                          }
                          style={{
                            background:
                              content()?.background != null
                                ? "#" + content()?.background?.toString(16).padStart(6, "0")
                                : undefined,
                            color: cellInk(content()?.background),
                            border: content()?.border ? "1px solid currentColor" : undefined,
                            left: `${offsets()[col()]}px`,
                            width: `${offsets()[col() + 1] - offsets()[col()]}px`,
                          }}
                        >
                          {content()?.input.trimStart().startsWith("=") && props.formulas
                            ? content()?.input
                            : content()?.text}
                        </div>
                      );
                    }}
                  </For>
                </div>
              );
            }}
          </For>
          <For each={view.view().markers}>
            {([row, l]) => (
              <div
                class="sheet-divider"
                style={{
                  top: `${view.rowTop(row) - view.rowHeight()}px`,
                  left: `${view.scroll().left}px`,
                }}
                onPointerDown={(e) => e.stopPropagation()}
                onDblClick={(e) => e.stopPropagation()}
              >
                <b>{l})</b>
                <RenameSubtask letter={l} />
                <button
                  type="button"
                  class="tekstknapp"
                  onClick={() => void edit(() => sheetApi.style("A" + (row + 1), "marker", ""))}
                >
                  {t("sheet.removeMarker")}
                </button>
              </div>
            )}
          </For>
          <For each={view.view().charts}>
            {(chart, index) => {
              let grab: { x: number; y: number } | undefined;
              return (
                <div
                  class="sheet-chart"
                  style={{
                    left: `${view.offsets()[chart.col]}px`,
                    top: `${view.rowTop(chart.row)}px`,
                  }}
                  onDblClick={(e) => e.stopPropagation()}
                  onContextMenu={(e) => e.stopPropagation()}
                  onPointerDown={(e) => {
                    e.stopPropagation();
                    if (e.button !== 0 || e.target.closest("button, select")) return;
                    const rect = e.currentTarget.getBoundingClientRect();
                    grab = { x: e.clientX - rect.left, y: e.clientY - rect.top };
                    e.currentTarget.setPointerCapture(e.pointerId);
                  }}
                  onPointerMove={(e) => {
                    if (!grab) return;
                    const box = dom.content.getBoundingClientRect();
                    e.currentTarget.style.left = Math.max(0, e.clientX - box.left - grab.x) + "px";
                    e.currentTarget.style.top = Math.max(0, e.clientY - box.top - grab.y) + "px";
                  }}
                  onPointerUp={(e) => {
                    if (!grab) return;
                    const rect = e.currentTarget.getBoundingClientRect();
                    grab = undefined;
                    const p = view.positionOf(
                      new MouseEvent("mouseup", { clientX: rect.left + 1, clientY: rect.top + 1 }),
                    );
                    void edit(() => sheetApi.style(cellName(p), "moveChart", String(index())));
                  }}
                  title={t("sheet.moveChart")}
                >
                  <button
                    type="button"
                    class="tekstknapp"
                    aria-label={t("sheet.removeChart")}
                    onClick={() =>
                      void edit(() => sheetApi.style("A1", "removeChart", String(index())))
                    }
                  >
                    ×
                  </button>
                  <SheetChart data={chart} />
                  <Show when={chart.kind === "line" || chart.kind === "histogram"}>
                    <ChartSend index={index()} data={chart} />
                  </Show>
                </div>
              );
            }}
          </For>
          <div class="sheet-selection" style={view.box(selection())}>
            <span class="sheet-fill" aria-hidden="true" onPointerDown={pointer.startFill} />
          </div>
          <Show when={pointer.fillTo()}>
            {(target) => <div class="sheet-preview" style={view.box(target())} />}
          </Show>
          {/* Redigeringsfeltet er den aktive cellen i rutenettet. */}
          <div role="row">
            <div role="gridcell">
              <input
                ref={dom.sink}
                type="text"
                class={["sheet-editor", { editing: visibleEditor() }]}
                style={editorBox()}
                size={Math.max(1, cell.editing()?.text.length ?? 1)}
                aria-label={t("sheet.cell", { cell: cellName(selection().active) })}
                aria-description={view.cellAt(selection().active)?.text}
                spellcheck="false"
                autocomplete="off"
                onKeyDown={(event) => props.onKeyDown(event)}
                onInput={(e) => {
                  const value = e.currentTarget.value;
                  if (cell.editing()) cell.setText(value);
                  else cell.begin("enter", value);
                }}
                onBlur={(e) => {
                  // Vindusbytte sender ikke inn; teksten blir stående i cellen.
                  if (leftWithWindow(e)) return;
                  const current = cell.editing();
                  if (!current || current.mode === "bar") return;
                  if (e.relatedTarget !== dom.bar) cell.commit();
                }}
                onCopy={(e) => {
                  if (cell.editing()) return;
                  e.preventDefault();
                  props.clipboard.copy(false, e.clipboardData);
                }}
                onCut={(e) => {
                  if (cell.editing()) return;
                  e.preventDefault();
                  props.clipboard.copy(true, e.clipboardData);
                }}
                onPaste={(e) => {
                  if (cell.editing()) return;
                  e.preventDefault();
                  props.clipboard.paste(e.clipboardData?.getData("text/plain") ?? "");
                }}
              />
            </div>
          </div>
        </div>
      </div>
    </div>
  );
}
