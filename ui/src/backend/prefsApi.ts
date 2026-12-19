// Kommandoene for innstillinger, egenskaper, eksport og eksamensmodus
// (crates/setika-api/src/{settings,props,render/export,assignments/exam}.rs).
import { call } from "./transport";
import type {
  DocSettings,
  AppSettings,
  ViewUpdate,
  ImageRequest,
  ExamEventKind,
  ExamProfile,
} from "../generated/dto";
export type {
  RoundingMode,
  AngleUnit,
  Labeling,
  GridType,
  Bounds,
  GraphicsSettings,
  DocSettings,
  AppSettings,
  LayoutState,
  ViewState,
  ViewUpdate,
  Dash,
  PointStyle,
  LabelContent,
  ObjectProps,
  ImageRequest,
  ExamCounts,
  ExamStatus,
  ExamSummary,
  ExamEventKind,
} from "../generated/dto";

export const prefsApi = {
  appSettings: () => call("app_settings"),
  setAppSettings: (settings: AppSettings) => call("set_app_settings", { settings }),
  setSettings: (settings: DocSettings) => call("set_settings", { settings }),
  viewState: () => call("view_state"),
  setViewState: (update: ViewUpdate) => call("set_view_state", { update }),
  objectProps: (ids: number[]) => call("object_props", { ids }),
  moveSlider: (id: number, x: number, y: number, gesture: number) =>
    call("move_slider", { id, x, y, gesture }),
  renderSvg: (request: ImageRequest) => call("render_svg", { ...request }),
  saveSvg: (request: ImageRequest) => call("export_svg", { ...request }),
  savePng: (data: string, request?: ImageRequest, pdf = false) =>
    call(pdf ? "export_graphic_pdf" : "export_png", { data, request }),
  saveMarkdown: () => call("export_markdown"),
  saveCsv: () => call("export_csv"),
  examStart: (start: { blockPaste: boolean; profile: ExamProfile; candidate: string }) =>
    call("exam_start", { ...start, utcOffsetMinutes: -new Date().getTimezoneOffset() }),
  examStatus: () => call("exam_status"),
  examEvent: (kind: ExamEventKind) => call("exam_event", { kind }),
  examEnd: () => call("exam_end"),
  saveExamLog: () => call("exam_save_log"),
  examSummary: () => call("exam_summary"),
  examLogSeen: () => call("exam_log_seen"),
};
