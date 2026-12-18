//! DTO-er og fasaden [`Session`] som frontend-kommandoene kaller.
//!
//! TypeScript-typene for JSON-formen skrives til `ui/src/generated/` (se [`contract`]).
//! Alle objekter ligger i [`setika_geo::Construction`]; CAS-radene regnes av den symbolske
//! motoren (`setika-cas`).
// unwrap/expect bare i src, ikke i hjelpekode under tests/ og examples/ (S13, orkestratorens forslag).
#![warn(clippy::unwrap_used, clippy::expect_used)]

mod a11y;
mod assignments;
mod panels;
mod render;
mod storage;
pub use panels::calculator::{CalcEntry, CalcRun};
mod commands;
mod flow;
pub use flow::DeleteReport;
pub use setika_cas::cancel_calculation;
#[cfg(target_arch = "wasm32")]
pub use setika_cas::set_cancel_probe;
pub use setika_doc::Language;
pub use setika_expr::{Message, Param, msg};
pub use setika_geo::Sliders;
mod custom_tools;
pub use assignments::answers::{AnswerRow, AnswerSection, AnswerView, FigureDto, OrphanAnswer};
pub use assignments::delivery::{
    DeliveryImage, DeliveryPython, DeliveryRow, DeliverySection, DeliveryTask, DeliveryView,
    HeaderDto,
};
pub use custom_tools::{Candidate, InputInfo, Scope as ToolScope, ToolInfo, ToolShelves};
pub use panels::python::{
    OUTPUT_EDGE, OUTPUT_SHOWN_WHOLE, OutputClip, PythonProgramDto, PythonRunSaved, PythonRunState,
};
pub use render::animate::{
    Animatable, AnimationFormat, AnimationRequest, Progress as AnimationProgress,
};
mod dynamics;
mod perspectives;
mod protocol;
mod templates;
pub use perspectives::{Perspective, Perspectives, Scope as PerspectiveScope};
pub use protocol::{Format as ProtocolFormat, Protocol, ProtocolStep};
pub use render::trace::TraceInfo;
mod cas;
pub mod commands_help;
pub mod contract;
mod dto;
mod errors;
pub mod exam_policy;
mod format;
mod guard;
mod latex_input;
pub use latex_input::{InputLatexDto, LatexInputDto};
mod props;
pub use panels::regression::{DataReply, MODEL_KINDS, ModelFit, ModelKind, ModelOptions};
mod result;
mod settings;
mod settings_rpc;
pub use render::camera::OrbitState;
pub mod hypothesis;
mod object;
mod perf;
pub mod probability;
pub mod rpc;
mod session;
mod snapshot;
mod solve_note;
#[cfg(test)]
mod test_support;
mod toolbox;
mod wire;

pub use a11y::{A11yObject, A11yView};
pub use assignments::exam::{
    ExamCounts, ExamEvent, ExamEventKind, ExamStatus, ExamSummary, exam_clock,
};
pub use assignments::subtasks::{Subtask, SubtaskRow, Subtasks};
pub use assignments::tasks::{TaskDto, TaskList, continue_task_ids, task_id_mark};
pub use dto::{
    AnswerPart, AnswerPick, CasMode, CasReading, CasResult, CasRowDto, CasStatus, DocumentState,
    DrawItem, DrawList, ErrorDto, Extremum, FormCycleDto, GraphicsFrame, InputResult,
    InterpretationDto, NextPickDto, ObjectDto, ObjectKind, PickDto, PickKind, RecentDto,
    ResultLine, ResultSign, RowForm, RowOfferDto, RowSliderDto, SliderDto, Style, ToolClick,
    ToolResult, ToolStatus, ValueDto, Viewport,
};
pub use dto::{CalcDto, CalcResult, CalcTranslation};
pub use exam_policy::ExamRules;
pub use panels::python_graphics::{
    MAX_POINTS as PYTHON_MAX_POINTS, PythonSent, PythonSeries, PythonSeriesDto, PythonThinned,
    SeriesKind,
};
pub use panels::sheet::{CellDto, CellKind, SHEET_CHART_TYPES, SheetReply, SheetView};
pub use panels::stats::{BinDto, Model, OneVariable, Regression, StatRow, StatsCopy, StatsReply};
pub use panels::table::{FunctionDto, ManualReply, ManualTable, TableDto, TableRow};
pub use props::{ObjectPatch, PropsDto};
pub use render::conic::{ConicDto, ConicStandard};
pub use render::export::ImageRequest;
pub use render::space::{SceneQuality, SpaceToolClick};
pub use session::{Session, SurfaceKind, SweepPhase};
pub use settings::{
    AppSettings, DocSettings, LayoutState, PanelSize, ViewAck, ViewState, ViewUpdate,
};
pub use snapshot::{Known, ObjectList, RowAt, RowList, Snapshot};
pub use storage::appdata::{AppNotice, NoticeKind};
pub use storage::files::same_file;
pub use storage::host::Host;
pub use toolbox::{ValueKind, ValueQuestion};
