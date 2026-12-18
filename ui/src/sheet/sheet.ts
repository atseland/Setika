// Regnearket sett fra grensesnittet: kommandoene i crates/setika-api/src/panels/{sheet,stats}.rs,
// celleadresser og valgene som overlever at panelet skjules.
import { createSignal } from "solid-js";
import { onNewDocument, onPendingEdits } from "../state/documentScope";
import { errorText } from "../i18n";
import { SHEET_COLS, SHEET_ROWS } from "../generated/contract";
import { change } from "../state";
import { call } from "../backend/transport";
import type {
  CellDto,
  DocSettings,
  Pos,
  Selection,
  SheetView,
  SheetReply,
  StatsReply,
  OneVariable,
  Model,
  Regression,
} from "../generated/dto";
import type { Commands } from "../generated/commands";
export type {
  CellDto,
  Pos,
  Selection,
  SheetView,
  SheetReply,
  StatsReply,
  OneVariable,
  Model,
  Regression,
};
import { MODELS } from "../generated/dto";
import { serial } from "../backend/queue";
import { createWording } from "../shared/wording";
export { MODELS };

export const COLS = SHEET_COLS;
export const ROWS = SHEET_ROWS;

export const sheetApi = {
  /** Tolk en adresse brukeren har skrevet; `null` når den ikke er gyldig. */
  address: (text: string) => call("sheet_address", { text }),
  view: (row: number, rows: number, col: number, cols: number) =>
    call("sheet_view", { row, rows, col, cols }),
  set: (cell: string, text: string) => call("sheet_set", { cell, text }),
  clear: (range: string) => call("sheet_clear", { range }),
  copy: (range: string, inputs: boolean) => call("sheet_copy", { range, inputs }),
  paste: (cell: string, text: string) => call("sheet_paste", { cell, text }),
  copyPaste: (source: string, destination: string) =>
    call("sheet_copy_paste", { source, destination }),
  fill: (source: string, down: boolean, count: number) =>
    call("sheet_fill", { source, down, count }),
  structure: (rows: boolean, remove: boolean, at: number, count: number) =>
    call("sheet_structure", { rows, delete: remove, at, count }),
  columnWidth: (col: number, width: number | null) => call("sheet_column_width", { col, width }),
  style: (range: string, property: string, value: string) =>
    call("sheet_style", { range, property, value }),
  chart: (args: Commands["sheet_chart"]["args"]) => call("sheet_chart", args),
  /** Diagramgalleriet for området: kortene og forslaget til aksenavn (D339). */
  gallery: (range: string) => call("sheet_chart_gallery", { range }),
  chartFigure: (index: number, relative: boolean) =>
    call("sheet_chart_figure", { index, relative }),
  chartToGraphics: (args: Commands["sheet_chart_to_graphics"]["args"]) =>
    call("sheet_chart_to_graphics", args),
  exportExcel: () => call("sheet_export_xlsx"),
  bold: (range: string, bold: boolean) => call("sheet_bold", { range, bold }),
  makeList: (range: string, points: boolean) => call("sheet_make_list", { range, points }),
  usePoints: (range: string) => call("sheet_use_points", { range }),
  importCsv: (cell: string) => call("sheet_import_csv", { cell }),
  commaAsDecimal: () => call("sheet_comma_as_decimal"),
  exportCsv: () => call("sheet_export_csv"),
  statsOne: (range: string) => call("stats_one", { range }),
  regression: (range: string, model: Model) => call("stats_regression", { range, model }),
  toGraphics: (range: string, model: Model, settings: DocSettings) =>
    call("stats_to_graphics", { range, model, settings }),
};

export function columnName(col: number): string {
  let n = col + 1;
  let name = "";
  while (n > 0) {
    n -= 1;
    name = String.fromCharCode(65 + (n % 26)) + name;
    n = Math.floor(n / 26);
  }
  return name;
}

export const cellName = (p: Pos) => `${columnName(p.col)}${p.row + 1}`;

export function bounds({ active, end }: Selection) {
  return {
    left: Math.min(active.col, end.col),
    right: Math.max(active.col, end.col),
    top: Math.min(active.row, end.row),
    bottom: Math.max(active.row, end.row),
  };
}

export function rangeName(s: Selection): string {
  const b = bounds(s);
  const first = cellName({ col: b.left, row: b.top });
  const last = cellName({ col: b.right, row: b.bottom });
  return first === last ? first : `${first}:${last}`;
}

const A1: Pos = { col: 0, row: 0 };
export const [selection, setSelection] = createSignal<Selection>({ active: A1, end: A1 });
/** Diagrammet eleven har markert i arket; «Diagram ▾» bytter da typen på det (D339). */
export const [chartIndex, setChartIndex] = createSignal<number>();
/** `row` er rulleposisjonen i radhøyder, så den holder når radhøyden endres mens arket er borte. */
export const scrollMemory = { left: 0, row: 0 };

/** Statistikkdialogen som er åpen. */
export interface StatsRequest {
  range: string;
  /** Det samme området som grenser. */
  area: ReturnType<typeof bounds>;
  mode: "one" | "two";
  /** Delen av merkingen «Én variabel» åpner med. */
  part?: string;
}
export const [statsRequest, setStatsRequest] = createSignal<StatsRequest>();
export const [sheetProblem, setSheetProblem] = createWording();
/** Området der tall med desimalkomma nettopp ble satt inn som tekst. */
export const [commaRange, setCommaRange] = createSignal<string>();
/** Meldingen er at en CSV ble lest som to kolonner, som kan være riktig, så den er ingen feil. */
export const [splitColumns, setSplitColumns] = createSignal(false);

const changes = serial();

/** Endringer sendes i rekkefølge, så rask skriving ikke bytter om på angrestegene. */
export function edit(send: () => Promise<SheetReply>, written?: string): Promise<unknown> {
  return changes(async () => {
    const reply = await change(send());
    if (!reply) return;
    setCommaRange(reply.error?.code === "decimalCommaCells" ? written : undefined);
    setSplitColumns(false);
    const { error } = reply;
    setSheetProblem(error ? () => errorText(error) : undefined);
  });
}

/** Ferdig når endringene som er sendt, er utført. */
export const settled = () => changes.settled();

/** Kjør `send` etter det som alt står i køen, så utklipp og endringer skjer i samme rekkefølge. */
export const inOrder = <T>(send: () => Promise<T>): Promise<T> => changes(send);

onPendingEdits(settled);
onNewDocument(() => {
  setSelection({ active: A1, end: A1 });
  setChartIndex(undefined);
  scrollMemory.left = 0;
  scrollMemory.row = 0;
  setStatsRequest(undefined);
  setSheetProblem();
  setCommaRange(undefined);
  setSplitColumns(false);
});
