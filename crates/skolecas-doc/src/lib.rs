//! Dokumentmodell, filformatet `.skcas`, gjenoppretting og tekstbasert eksport.
//!
//! Objekter lagres som kanonisk tekst og tolkes på nytt av den som laster dokumentet.
//! Denne craten kjenner derfor verken uttrykkstreet, geometrikjernen eller CAS-motoren.
// unwrap/expect bare i src, ikke i hjelpekode under tests/ og examples/ (S13, orkestratorens forslag).
#![warn(clippy::unwrap_used, clippy::expect_used)]

mod error;
mod export;
mod file;
mod limits;
mod model;
mod python;
mod recovery;
mod toolfile;
mod web_files;

pub use error::DocError;
pub use export::{export_cas_rows_markdown, export_objects_csv};
pub use file::remove_stale_temp_files;
pub use file::{
    DiskStamp, FILE_EXTENSION, disk_stamp, from_bytes, load, load_stamped, save, save_stamped,
    to_bytes, write_atomic,
};
pub use limits::{
    MAX_ANSWER_CHARS, MAX_CAS_ROWS, MAX_CELLS, MAX_FILE_BYTES, MAX_HEADER_CHARS,
    MAX_PYTHON_ALT_CHARS, MAX_PYTHON_FILE_BYTES, MAX_PYTHON_IMAGE_BYTES, MAX_PYTHON_IMAGES,
    MAX_PYTHON_OUTPUT_BYTES, MAX_TASK_NAME_CHARS, MAX_TASKS, is_subtask_letter,
};
pub use model::{
    AngleUnit, AnswerForm, Camera, CasMode, CasOutput, CasRow, CasSlider, Document, FormatVersion,
    GraphicsView, GridType, Header, Interpretation, LabelMode, Labeling, Language, Layout,
    LineDash, Metadata, ObjectRecord, Panel, PointStyle, Rounding, RoundingMode, Settings, Style,
    SubApp, SurfaceContent, Task, UnknownFields, View3d, ViewportBounds, Views,
};
pub use python::{
    FILE_TYPES as PYTHON_FILE_TYPES, MAIN_PROGRAM as PYTHON_MAIN, PythonImage, PythonProgram,
    PythonRun, fingerprint as python_fingerprint, valid_file_name as valid_python_file_name,
};
pub use recovery::{Autosave, MAX_RECENT_FILES, Orphan, RecentFiles, orphans, set_aside};
pub use toolfile::{Archive, MAX_TOOL_BYTES, TOOL_EXTENSION, tools_from_bytes, tools_to_bytes};
pub use web_files::read_up_to;
#[cfg(target_arch = "wasm32")]
pub use web_files::web;
