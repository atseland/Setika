// GENERERT fra Rust av crates/setika-api/tests/contract. Ikke rediger.
// Oppdater med: UPDATE_TS=1 cargo test -p setika-api --test contract
import type { Language, ViewId } from "./contract";
import type { A11yView, AddedImage, Animatable, AnimationRequest, AppNotice, AppSettings, BoundKey, Bounds, CalcEntry, CalcRun, Candidate, CasMode, CasResult, CasRow, Category, ChartFigure, ChartGallery, CommandAt, Completion, CompletionContext, Computed, CsvImport, DeleteReport, DeliveryView, DocSettings, DocumentState, Done, DrawList, ExamEventKind, ExamStatus, ExamSummary, Field, Figure, Fitted, FunctionColumn, GraphicsFrame, Help, HelpItem, ImageRequest, InputLatex, InputResult, Interpretation, Known, LatexInput, LayoutState, ManualReply, ManualTable, Model, NumberFields, ObjectPatch, ObjectProps, OneVariable, PerspectiveScope, Perspectives, Pick, PreparedExample, Progress, Protocol, ProtocolFormat, PythonDeleted, PythonImageData, PythonImageInput, PythonMoved, PythonOpened, PythonProgramDto, PythonRestored, PythonRunSaved, PythonRunState, PythonSent, PythonSeriesItem, Quality, RecentFile, Regression, RegressionDataReply, RegressionModel, RegressionModelsReply, RegressionOptions, ResultSign, Scene, Selection, Settings, SheetReply, SheetView, Shelves, Snapshot, SpaceClick, SpaceFit, StatsCopy, StatsReply, Substitution, Suggestion, SuggestionResult, SurfaceKind, SweepPhase, TableReply, TaskList, TestReply, TestSettings, ToolClick, ToolImport, ToolResult, ToolScope, TraceInfo, ViewAck, ViewBox, ViewState, ViewUpdate, Viewport } from "./dto";

export interface Commands {
  a11y_describe: {
    args: { ids: number[]; language: Language };
    reply: string[];
  };
  a11y_row: {
    args: { row: number; input: string; texts: string[]; signs: ResultSign[]; language: Language };
    reply: string;
  };
  a11y_speech: {
    args: { texts: string[]; language: Language; approximate?: boolean[] };
    reply: string[];
  };
  a11y_tool_pick: {
    args: { tool: string; id: number; viewport: Viewport };
    reply: ToolResult;
  };
  a11y_view: {
    args: { view: string; viewport: Viewport; language: Language };
    reply: A11yView;
  };
  anim_cancel: {
    args: object;
    reply: boolean;
  };
  anim_objects: {
    args: { viewport: Viewport };
    reply: Animatable[];
  };
  anim_save: {
    args: object;
    reply: Done;
  };
  anim_start: {
    args: { request: AnimationRequest };
    reply: Progress;
  };
  anim_step: {
    args: object;
    reply: Progress;
  };
  answer_add_image: {
    args: { source?: number | null; letter?: string | null; base64: string; alt?: string };
    reply: AddedImage;
  };
  answer_attachments: {
    args: { source?: number | null; sheet?: boolean | null; python?: boolean | null };
    reply: null;
  };
  answer_delete_image: {
    args: { source?: number | null; letter?: string | null; id: string };
    reply: TaskList;
  };
  answer_figure: {
    args: { source?: number | null; letter?: string | null; bounds?: Bounds | null; fitted?: boolean; widthPx: number; heightPx: number };
    reply: Figure;
  };
  answer_image: {
    args: { source?: number | null; letter?: string | null; id: string };
    reply: PythonImageData;
  };
  answer_python_image: {
    args: { source: number; letter?: string | null; id: string };
    reply: PythonImageData;
  };
  answer_scene: {
    args: { source: number; letter?: string | null; view: ViewBox };
    reply: Scene;
  };
  answer_set: {
    args: { source?: number | null; letter?: string | null; text: string };
    reply: TaskList;
  };
  answer_set_figure: {
    args: { source?: number | null; letter?: string | null; bounds?: Bounds | null };
    reply: Record<string, never>;
  };
  app_notices: {
    args: object;
    reply: AppNotice[];
  };
  app_settings: {
    args: object;
    reply: AppSettings;
  };
  apply_suggestion: {
    args: { id: number; key: string };
    reply: SuggestionResult;
  };
  calc_clear: {
    args: object;
    reply: boolean;
  };
  calc_history: {
    args: object;
    reply: CalcEntry[];
  };
  calc_restore: {
    args: object;
    reply: CalcEntry[];
  };
  calc_run: {
    args: { text: string };
    reply: CalcRun;
  };
  cas_add_subtask: {
    args: { letter: string };
    reply: CasResult;
  };
  cas_check: {
    args: { row: number; input: string };
    reply: CasResult;
  };
  cas_cycle: {
    args: { row: number };
    reply: CasResult;
  };
  cas_delete: {
    args: { row: number };
    reply: DeleteReport | null;
  };
  cas_eval: {
    args: { request?: number; row: number; text: string; mode: CasMode };
    reply: CasResult;
  };
  cas_include: {
    args: { row: number; input: string; included: boolean };
    reply: CasResult;
  };
  cas_interpret: {
    args: { row: number; choice?: Interpretation | null };
    reply: CasResult;
  };
  cas_move_to_space: {
    args: { row: number };
    reply: DocumentState;
  };
  cas_rows: {
    args: object;
    reply: CasRow[];
  };
  cas_show: {
    args: { row: number; shown: boolean; createSliders?: boolean };
    reply: CasResult;
  };
  cas_substitution: {
    args: { row: number; text: string; variable: string; value: string };
    reply: Substitution | null;
  };
  cas_use_values: {
    args: { row: number };
    reply: string;
  };
  check_before_closing: {
    args: object;
    reply: null;
  };
  close_window: {
    args: { save: boolean };
    reply: boolean;
  };
  conic_form: {
    args: { id: number; general: boolean };
    reply: boolean;
  };
  customtool_candidates: {
    args: { outputs: number[] };
    reply: Candidate[];
  };
  customtool_copy: {
    args: { scope: ToolScope; name: string };
    reply: Shelves;
  };
  customtool_create: {
    args: { name: string; help?: string; icon?: string; inputs: number[]; outputs: number[]; library?: boolean };
    reply: Shelves;
  };
  customtool_delete: {
    args: { scope: ToolScope; name: string };
    reply: Shelves;
  };
  customtool_export: {
    args: { scope: ToolScope; names: string[] };
    reply: Done;
  };
  customtool_import: {
    args: { scope: ToolScope };
    reply: ToolImport;
  };
  customtool_list: {
    args: object;
    reply: Shelves;
  };
  customtool_move: {
    args: { scope: ToolScope; name: string; delta: number };
    reply: Shelves;
  };
  customtool_update: {
    args: { scope: ToolScope; name: string; newName?: string | null; help?: string | null; icon?: string | null };
    reply: Shelves;
  };
  delivery_set_header: {
    args: { candidate: string; subject: string; date: string };
    reply: Record<string, never>;
  };
  delivery_set_log: {
    args: { attached: boolean };
    reply: Record<string, never>;
  };
  delivery_set_unanswered_hidden: {
    args: { hidden: boolean };
    reply: Record<string, never>;
  };
  delivery_view: {
    args: object;
    reply: DeliveryView;
  };
  document_state: {
    args: object;
    reply: DocumentState;
  };
  drag_object: {
    args: { id: number; dx: number; dy: number; gesture: number };
    reply: boolean;
  };
  drag_slider: {
    args: { id: number; offsetPx: number; gesture: number };
    reply: boolean;
  };
  draw_list: {
    args: { view: string; viewport: Viewport };
    reply: GraphicsFrame;
  };
  duplicate_object: {
    args: { id: number };
    reply: InputResult;
  };
  end_gesture: {
    args: { gesture?: number | null };
    reply: boolean;
  };
  exam_end: {
    args: object;
    reply: ExamSummary;
  };
  exam_event: {
    args: { kind: ExamEventKind };
    reply: ExamStatus;
  };
  exam_log_seen: {
    args: object;
    reply: ExamStatus;
  };
  exam_save_log: {
    args: object;
    reply: Done;
  };
  exam_start: {
    args: { blockPaste: boolean; utcOffsetMinutes?: number };
    reply: ExamStatus;
  };
  exam_status: {
    args: object;
    reply: ExamStatus;
  };
  exam_summary: {
    args: object;
    reply: ExamSummary | null;
  };
  export_csv: {
    args: object;
    reply: Done;
  };
  export_graphic_pdf: {
    args: { data: string; request?: ImageRequest | null };
    reply: Done;
  };
  export_markdown: {
    args: object;
    reply: Done;
  };
  export_pages_pdf: {
    args: { revision: string; images: string[] };
    reply: Done;
  };
  export_pdf: {
    args: { revision: string; pages: number };
    reply: Done;
  };
  export_png: {
    args: { data: string; request?: ImageRequest | null };
    reply: Done;
  };
  export_protocol: {
    args: { format: ProtocolFormat; language?: Language };
    reply: Done;
  };
  export_svg: {
    args: { view: ViewId; viewport: Viewport; scale?: number; transparent?: boolean };
    reply: Done;
  };
  help_command: {
    args: { name: string; language?: Language };
    reply: Help[];
  };
  help_command_at: {
    args: { text: string; caret: number };
    reply: CommandAt | null;
  };
  help_complete: {
    args: { text: string; caret: number; context?: CompletionContext };
    reply: Completion;
  };
  help_example: {
    args: { id: string; index: number; field?: Field; language?: Language; from_last_row?: boolean };
    reply: PreparedExample;
  };
  help_list: {
    args: { query?: string; category?: Category | null; language?: Language };
    reply: HelpItem[];
  };
  input_to_latex: {
    args: { text: string };
    reply: InputLatex;
  };
  latex_to_input: {
    args: { latex: string };
    reply: LatexInput;
  };
  move_point: {
    args: { id: number; x: number; y: number; unitsPerPx: number; gesture?: number | null };
    reply: boolean;
  };
  move_slider: {
    args: { id: number; x: number; y: number; gesture: number };
    reply: boolean;
  };
  new_document: {
    args: object;
    reply: null;
  };
  nudge_point: {
    args: { id: number; delta: [number, number, number]; unitsPerPx: number };
    reply: boolean;
  };
  number_fields: {
    args: { texts: string[] };
    reply: NumberFields;
  };
  object_props: {
    args: { ids: number[] };
    reply: ObjectProps[];
  };
  open: {
    args: { path?: string | null };
    reply: Done;
  };
  perspective_delete: {
    args: { name: string; scope: PerspectiveScope };
    reply: Perspectives;
  };
  perspective_save: {
    args: { name: string; scope: PerspectiveScope; layout: LayoutState };
    reply: Perspectives;
  };
  perspectives: {
    args: object;
    reply: Perspectives;
  };
  pick: {
    args: { x: number; y: number; unitsPerPx: number };
    reply: Pick | null;
  };
  probability_compute: {
    args: { settings: Settings; target?: string | null };
    reply: Computed;
  };
  probability_nudge: {
    args: { settings: Settings; bound: BoundKey; up: boolean };
    reply: Settings | null;
  };
  probability_post: {
    args: { settings: Settings };
    reply: CasResult;
  };
  probability_save: {
    args: { settings: Settings };
    reply: boolean;
  };
  probability_settings: {
    args: object;
    reply: Settings;
  };
  probability_test: {
    args: { test: TestSettings };
    reply: TestReply;
  };
  protocol: {
    args: object;
    reply: Protocol;
  };
  protocol_step: {
    args: { step?: number | null };
    reply: number | null;
  };
  python_code: {
    args: { text?: string; letter?: string | null };
    reply: PythonProgramDto;
  };
  python_export_file: {
    args: { name: string; text: string };
    reply: Done;
  };
  python_delete: {
    args: { letter?: string | null };
    reply: PythonDeleted;
  };
  python_move: {
    args: { from?: string | null; to?: string | null; confirmed?: boolean };
    reply: PythonMoved;
  };
  python_open_file: {
    args: object;
    reply: PythonOpened;
  };
  python_restore: {
    args: object;
    reply: PythonRestored;
  };
  python_save_bytes: {
    args: { name: string; base64: string };
    reply: Done;
  };
  python_set_code: {
    args: { text?: string; letter?: string | null };
    reply: PythonRunState;
  };
  python_set_run: {
    args: { letter?: string | null; code: string; output: string; images?: PythonImageInput[]; program?: number | null };
    reply: PythonRunSaved;
  };
  python_to_graphics: {
    args: { series: PythonSeriesItem[]; view?: Bounds | null };
    reply: PythonSent;
  };
  recent_files: {
    args: object;
    reply: RecentFile[];
  };
  recover: {
    args: { accept: boolean };
    reply: null;
  };
  recoverable: {
    args: object;
    reply: string | null;
  };
  redo: {
    args: object;
    reply: boolean;
  };
  refresh_pending: {
    args: object;
    reply: boolean;
  };
  regression_apply: {
    args: { id: number; model: RegressionModel; options: RegressionOptions };
    reply: CasResult;
  };
  regression_data_set: {
    args: { points?: number[]; id?: number | null; rows: [string, string][] };
    reply: RegressionDataReply;
  };
  regression_datasets: {
    args: object;
    reply: ManualTable[];
  };
  regression_models: {
    args: { id: number; options: RegressionOptions };
    reply: RegressionModelsReply;
  };
  regression_overlay: {
    args: { id: number; model?: RegressionModel | null; options: RegressionOptions; selected?: number | null; viewport: Viewport };
    reply: DrawList;
  };
  render_svg: {
    args: { view: ViewId; viewport: Viewport; scale?: number; transparent?: boolean };
    reply: string;
  };
  save: {
    args: { saveAs?: boolean };
    reply: Done;
  };
  scene3: {
    args: { view: ViewBox; quality?: Quality };
    reply: Scene;
  };
  set_app_settings: {
    args: { settings: AppSettings };
    reply: AppSettings;
  };
  set_settings: {
    args: { settings: DocSettings };
    reply: DocSettings;
  };
  set_slider: {
    args: { id: number; value: number; gesture?: number | null };
    reply: boolean;
  };
  set_surface: {
    args: { surface: SurfaceKind };
    reply: DocumentState;
  };
  set_view_state: {
    args: { update: ViewUpdate };
    reply: ViewAck;
  };
  sheet_address: {
    args: { text: string };
    reply: Selection | null;
  };
  sheet_style: {
    args: { range: string; property: string; value: string };
    reply: SheetReply;
  };
  sheet_chart: {
    args: { index?: number | null; range?: string | null; kind?: string | null; title?: string | null; x?: string | null; y?: string | null; showValues?: boolean | null; frequency?: boolean | null; valueNote?: string | null };
    reply: SheetReply;
  };
  sheet_chart_gallery: {
    args: { range: string };
    reply: ChartGallery;
  };
  sheet_chart_figure: {
    args: { index: number; relative: boolean };
    reply: ChartFigure;
  };
  sheet_chart_to_graphics: {
    args: { index: number; relative: boolean; settings: DocSettings };
    reply: SheetReply;
  };
  sheet_bold: {
    args: { range: string; bold: boolean };
    reply: SheetReply;
  };
  sheet_clear: {
    args: { range: string };
    reply: SheetReply;
  };
  sheet_comma_as_decimal: {
    args: object;
    reply: SheetReply;
  };
  sheet_clip: {
    args: { range: string; cut: boolean };
    reply: string;
  };
  sheet_column_width: {
    args: { col: number; width?: number | null };
    reply: SheetReply;
  };
  sheet_copy: {
    args: { range: string; inputs: boolean };
    reply: string;
  };
  sheet_copy_paste: {
    args: { source: string; destination: string };
    reply: SheetReply;
  };
  sheet_export_xlsx: {
    args: object;
    reply: CsvImport;
  };
  sheet_export_csv: {
    args: object;
    reply: Done;
  };
  sheet_fill: {
    args: { source: string; down: boolean; count: number };
    reply: SheetReply;
  };
  sheet_import_csv: {
    args: { cell: string };
    reply: CsvImport;
  };
  sheet_make_list: {
    args: { range: string; points: boolean };
    reply: InputResult;
  };
  sheet_paste: {
    args: { cell: string; text: string };
    reply: SheetReply;
  };
  sheet_paste_clip: {
    args: { destination: string; text: string };
    reply: SheetReply;
  };
  sheet_set: {
    args: { cell: string; text: string };
    reply: SheetReply;
  };
  sheet_structure: {
    args: { rows: boolean; delete: boolean; at: number; count: number };
    reply: SheetReply;
  };
  sheet_use_points: {
    args: { range: string };
    reply: SheetReply;
  };
  sheet_view: {
    args: { row: number; rows: number; col: number; cols: number };
    reply: SheetView;
  };
  space_fit: {
    args: object;
    reply: SpaceFit | null;
  };
  space_move_point: {
    args: { id: number; pos: [number, number, number]; unitsPerPx: number; gesture?: number | null };
    reply: boolean;
  };
  space_tool_click: {
    args: { click: SpaceClick };
    reply: ToolResult;
  };
  stats_columns: {
    args: { range: string };
    reply: number[];
  };
  stats_one: {
    args: { range: string };
    reply: StatsReply<OneVariable>;
  };
  stats_regression: {
    args: { range: string; model: Model };
    reply: StatsReply<Regression>;
  };
  stats_to_graphics: {
    args: { range: string; model: Model; settings: DocSettings };
    reply: StatsReply<StatsCopy>;
  };
  suggestions: {
    args: { id: number };
    reply: Suggestion[];
  };
  sweep_slider: {
    args: { id: number; from?: SweepPhase | null; frames: number[]; gesture: number };
    reply: SweepPhase | null;
  };
  table_functions: {
    args: object;
    reply: FunctionColumn[];
  };
  table_manual: {
    args: object;
    reply: ManualTable[];
  };
  table_manual_set: {
    args: { id?: number | null; rows: [string, string][] };
    reply: ManualReply;
  };
  table_values: {
    args: { ids: number[]; start: number | string; end: number | string; step: number | string };
    reply: TableReply;
  };
  task_add: {
    args: { name?: string | null };
    reply: TaskList;
  };
  task_delete: {
    args: { id: number };
    reply: TaskList;
  };
  task_list: {
    args: object;
    reply: TaskList;
  };
  task_move: {
    args: { id: number; to: number };
    reply: TaskList;
  };
  task_rename: {
    args: { id: number; name: string };
    reply: TaskList;
  };
  task_restore: {
    args: object;
    reply: TaskList;
  };
  task_select: {
    args: { id: number };
    reply: TaskList;
  };
  tool_cancel: {
    args: object;
    reply: boolean;
  };
  tool_click: {
    args: { click: ToolClick };
    reply: ToolResult;
  };
  tool_preview: {
    args: { tool: string; viewport: Viewport; x: number; y: number };
    reply: DrawList;
  };
  tool_value: {
    args: { text: string };
    reply: ToolResult;
  };
  trace_clear: {
    args: { id?: number | null };
    reply: boolean;
  };
  trace_info: {
    args: object;
    reply: TraceInfo;
  };
  view_fit: {
    args: { widthPx: number; heightPx: number; ratio?: number };
    reply: Fitted | null;
  };
  trace_keep: {
    args: { keep: boolean };
    reply: TraceInfo;
  };
  ui_snapshot: {
    args: { known?: Known };
    reply: Snapshot;
  };
  undo: {
    args: object;
    reply: boolean;
  };
  undo_at: {
    args: { revision: number };
    reply: boolean;
  };
  update_object: {
    args: { ids: number[]; patch: ObjectPatch };
    reply: InputResult;
  };
  vector_form: {
    args: { id: number; vector: boolean };
    reply: InputResult;
  };
  view_state: {
    args: object;
    reply: ViewState;
  };
}
