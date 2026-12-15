// Kommandoene i crates/skolecas-api/src/rpc.rs. Typene genereres fra Rust (ui/src/generated).
import { call } from "./transport";
import type {
  Viewport,
  Style,
  DrawItem,
  DrawList,
  ObjectKind,
  Value,
  ResultSign,
  ResultLine,
  Slider,
  EngineError,
  ObjectDto,
  ObjectPatch,
  InputResult,
  CasMode,
  CasInterpretation,
  Interpretation,
  CasRow,
  CasResult,
  Substitution,
  CalcAnswer,
  Suggestion,
  SuggestionResult,
  ToolClick,
  ToolResult,
  Pick,
  RecentFile,
  DocumentState,
  Known,
  Snapshot,
  ViewId,
  AppNotice,
  Done,
  NumberFields,
  SweepPhase,
  SurfaceKind,
  GraphicsFrame,
  CalcEntry,
  CalcRun,
} from "../generated/dto";
export type {
  Viewport,
  Style,
  DrawItem,
  DrawList,
  ObjectKind,
  Value,
  ResultSign,
  ResultLine,
  Slider,
  EngineError,
  ObjectDto,
  ObjectPatch,
  InputResult,
  CasMode,
  CasInterpretation,
  Interpretation,
  CasRow,
  CasResult,
  Substitution,
  CalcAnswer,
  Suggestion,
  SuggestionResult,
  ToolClick,
  ToolResult,
  Pick,
  RecentFile,
  DocumentState,
  Known,
  Snapshot,
  ViewId,
  AppNotice,
  Done,
  NumberFields,
  SweepPhase,
  SurfaceKind,
  GraphicsFrame,
  CalcEntry,
  CalcRun,
};

export type Vec2 = [number, number];

/** `start` og `end` er posisjoner i strengen (UTF-16). */
export type Failure = Extract<InputResult, { status: "error" }>;

export const api = {
  // Verdiene i tallfelt, lest av motoren.
  numberFields: (texts: string[]) => call("number_fields", { texts }),
  /** Endre definisjon, utseende eller innstillinger, som ett angresteg. */
  updateObjects: (ids: number[], patch: ObjectPatch) => call("update_object", { ids, patch }),
  updateObject: (id: number, patch: ObjectPatch) => call("update_object", { ids: [id], patch }),
  duplicateObject: (id: number) => call("duplicate_object", { id }),
  setSlider: (id: number, value: number, gesture: number | null) =>
    call("set_slider", { id, value, gesture }),
  /** Dra knotten til `offsetPx` fra venstre ende av sporet. */
  dragSlider: (id: number, offsetPx: number, gesture: number) =>
    call("drag_slider", { id, offsetPx, gesture }),
  /** `frames` er sekundene hvert bilde siden forrige kall varte, `from` svaret på det kallet. */
  sweepSlider: (id: number, from: SweepPhase | null, frames: number[], gesture: number) =>
    call("sweep_slider", { id, from, frames, gesture }),
  movePoint: (id: number, x: number, y: number, unitsPerPx: number, gesture: number | null) =>
    call("move_point", { id, x, y, unitsPerPx, gesture }),
  dragObject: (id: number, dx: number, dy: number, gesture: number) =>
    call("drag_object", { id, dx, dy, gesture }),
  endGesture: (gesture: number) => call("end_gesture", { gesture }),
  refreshPending: () => call("refresh_pending"),
  pick: (x: number, y: number, unitsPerPx: number) => call("pick", { x, y, unitsPerPx }),
  drawList: (view: ViewId, viewport: Viewport) => call("draw_list", { view, viewport }),
  /** Utsnittet som viser alt i en visning på `widthPx` × `heightPx`; `null` når ingenting vises. */
  viewFit: (widthPx: number, heightPx: number, ratio: number) =>
    call("view_fit", { widthPx, heightPx, ratio }),
  suggestions: (id: number) => call("suggestions", { id }),
  applySuggestion: (id: number, key: string) => call("apply_suggestion", { id, key }),
  undo: () => call("undo"),
  redo: () => call("redo"),
  toolClick: (click: ToolClick) => call("tool_click", { click }),
  toolValue: (text: string) => call("tool_value", { text }),
  toolCancel: () => call("tool_cancel"),
  toolPreview: (tool: string, viewport: Viewport, x: number, y: number) =>
    call("tool_preview", { tool, viewport, x, y }),
  casRows: () => call("cas_rows"),
  casEval: (row: number, text: string, mode: CasMode, request = 0) =>
    call("cas_eval", { row, text, mode, request }),
  /** Legg neste ledige deloppgavemerke til nederst; motoren velger bokstaven og raden. */
  casAddSubtask: () => call("cas_add_subtask"),
  /** Slett raden med det som bygger på objektet den viser; rapporten sier hva som gikk med. */
  casDelete: (row: number) => call("cas_delete", { row }),
  casSubstitution: (row: number, text: string, variable: string, value: string) =>
    call("cas_substitution", { row, text, variable, value }),
  /** Velg om raden er en definisjon eller en likning; uten valg gjelder reglene igjen. */
  casInterpret: (row: number, choice?: Interpretation) =>
    call("cas_interpret", { row, choice: choice ?? null }),
  /** Gjør en nektet `=`-rad om til en sjekk: `a = 3` blir `a == 3`. */
  casCheck: (row: number, input: string) => call("cas_check", { row, input }),
  casShow: (row: number, shown: boolean, createSliders = false) =>
    call("cas_show", { row, shown, createSliders }),
  /** Bytt svaret i raden til den andre formen enn dokumentets svarform, eller tilbake. */
  casFlip: (row: number) => call("cas_flip", { row }),
  /**
   * Flytt en 2D-rad med tilbudet `moveToSpace` til sist i 3D og velg 3D. Svaret er det samme som
   * `setSurface`. To angresteg, ett per flate. Feiler med `cas.cannotMove` uten tilbudet.
   */
  casMoveToSpace: (row: number) => call("cas_move_to_space", { row }),
  /**
   * Teksten som setter radglidernes verdier inn i raden (`g(x) := Bytt(f(x); a = 3)`). Feiler
   * med `cas.noRowSliders` uten glidere. Raden endres ikke.
   */
  casUseValues: (row: number) => call("cas_use_values", { row }),
  /** Regn ut med de tidligere svarene som `ans`; motoren husker utregningen. */
  calcRun: (text: string) => call("calc_run", { text }),
  calcHistory: () => call("calc_history"),
  calcClear: () => call("calc_clear"),
  calcRestore: () => call("calc_restore"),
  documentState: () => call("document_state"),
  /** Velg flaten (2D eller 3D); alle andre kommandoer gjelder den valgte flaten. */
  setSurface: (surface: SurfaceKind) => call("set_surface", { surface }),
  /** Alt som vises etter en endring; lister merket i `known` utelates når de er uendret. */
  snapshot: (known: Known) => call("ui_snapshot", { known }),
  newDocument: () => call("new_document"),
  /** `overwrite`: skriv over fila selv om den er endret på disk siden den ble åpnet eller lagret. */
  save: (saveAs: boolean, overwrite = false, copy = false) =>
    call("save", { saveAs, overwrite, copy }),
  open: (path: string | null) => call("open", { path }),
  recentFiles: () => call("recent_files"),
  recoverable: () => call("recoverable"),
  recover: (accept: boolean) => call("recover", { accept }),
  appNotices: () => call("app_notices"),
  closeWindow: (save: boolean) => call("close_window", { save }),
};
