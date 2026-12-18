//! Kontrakten mot grensesnittet: `ui/src/generated/` skrives fra Rust, og testene feiler når de
//! kommer ut av takt. Oppdater filene med:
//!
//! ```text
//! UPDATE_TS=1 cargo test -p setika-api --test contract
//! ```

mod commands;
mod signatures;
mod typescript;

use std::path::PathBuf;

use setika_api::Language;
use setika_api::contract::{
    CUSTOM_TOOL_PREFIX, ENGINE_PANIC, EXAM_MODE_ENABLED, KNOB_PX, MENU_ACTIONS, POINT_LABEL_PX,
    PYTHON_FONT_SIZES, PYTHON_SPLIT, READ_COMMANDS, SHELL_COMMANDS, SLIDER_PX, THEMES, VIEW_IDS,
    WRITE_COMMANDS, app_ids, tool_ids,
};
use setika_api::rpc::{FILE_COMMANDS, reads_file};
use typescript::{Entry, input, listed, out};

const DTO: &str = "setika-api/src/dto.rs";
const MESSAGE: &str = "setika-expr/src/message.rs";
const SETTINGS: &str = "setika-api/src/settings.rs";
const MODEL: &str = "setika-doc/src/model.rs";
const PROPS: &str = "setika-api/src/props.rs";
const LOOK: &str = "setika-geo/src/look.rs";
const EXAM: &str = "setika-api/src/assignments/exam/record.rs";
const SHEET: &str = "setika-api/src/panels/sheet.rs";
const STATS: &str = "setika-api/src/panels/stats.rs";
const TABLE: &str = "setika-api/src/panels/table.rs";
const REGRESSION: &str = "setika-api/src/panels/regression.rs";
const TOOLS: &str = "setika-api/src/custom_tools.rs";
const ANIMATE: &str = "setika-api/src/render/animate.rs";
const PERSPECTIVES: &str = "setika-api/src/perspectives.rs";
const PROTOCOL: &str = "setika-api/src/protocol.rs";
const SNAPSHOT: &str = "setika-api/src/snapshot.rs";
const SPACE: &str = "setika-api/src/render/space.rs";
const PROBABILITY: &str = "setika-api/src/probability/dto.rs";
const CHART: &str = "setika-api/src/probability/chart.rs";
const HYPOTHESIS: &str = "setika-api/src/hypothesis.rs";
const PYTHON: &str = "setika-api/src/panels/python.rs";
const PYTHON_GRAPHICS: &str = "setika-api/src/panels/python_graphics.rs";
const FILES: &str = "setika-api/src/storage/files.rs";
const HELP: &str = "setika-api/src/commands_help.rs";
const COMPLETE: &str = "setika-api/src/commands_help/complete.rs";

/// Typene grensesnittet bruker.
const TYPES: &[Entry] = &[
    out(DTO, "Viewport", "Viewport"),
    out(DTO, "Style", "Style"),
    out(DTO, "AxisId", "AxisId"),
    out(DTO, "DrawItem", "DrawItem"),
    out(DTO, "DrawList", "DrawList"),
    out(DTO, "GraphicsFrame", "GraphicsFrame"),
    out(DTO, "ObjectKind", "ObjectKind"),
    out(DTO, "ValueDto", "Value"),
    out(DTO, "ResultSign", "ResultSign"),
    out(DTO, "ResultLine", "ResultLine"),
    out(DTO, "AnswerPart", "AnswerPart"),
    out(DTO, "AnswerPick", "AnswerPick"),
    out(DTO, "PickKind", "PickKind"),
    out(DTO, "Extremum", "Extremum"),
    out(DTO, "SliderDto", "Slider"),
    out("setika-api/src/session/slider.rs", "SweepPhase", "SweepPhase"),
    out("setika-api/src/session/surface.rs", "SurfaceKind", "SurfaceKind"),
    out(MESSAGE, "Param", "ErrorParam"),
    out(MESSAGE, "Message", "ErrorMessage"),
    out(DTO, "ErrorDto", "EngineError"),
    out(DTO, "ObjectDto", "ObjectDto"),
    out(DTO, "InputResult", "InputResult"),
    out(MODEL, "CasMode", "CasMode"),
    out(DTO, "CasStatus", "CasStatus"),
    out(DTO, "CasReading", "CasReading"),
    out(DTO, "InterpretationDto", "CasInterpretation"),
    out(MODEL, "Interpretation", "Interpretation"),
    out(DTO, "RowOfferDto", "RowOffer"),
    out(DTO, "RowForm", "RowForm"),
    out(DTO, "FormCycleDto", "FormCycle"),
    out(DTO, "RowSliderDto", "RowSlider"),
    out(DTO, "CasRowDto", "CasRow"),
    out(DTO, "CasResult", "CasResult"),
    out("setika-api/src/latex_input.rs", "LatexInputDto", "LatexInput"),
    out("setika-api/src/latex_input.rs", "InputLatexDto", "InputLatex"),
    input(DTO, "ToolClick", "ToolClick"),
    out("setika-api/src/toolbox.rs", "ValueKind", "ValueKind"),
    out("setika-api/src/toolbox.rs", "ValueQuestion", "ValueQuestion"),
    out(DTO, "ToolStatus", "ToolStatus"),
    out(DTO, "NextPickDto", "NextPick"),
    out(DTO, "ToolResult", "ToolResult"),
    out(DTO, "PickDto", "Pick"),
    out(DTO, "RecentDto", "RecentFile"),
    out(DTO, "DocumentState", "DocumentState"),
    out(DTO, "CalcDto", "CalcAnswer"),
    out(DTO, "CalcTranslation", "CalcTranslation"),
    out("setika-api/src/panels/calculator/history.rs", "CalcEntry", "CalcEntry"),
    out("setika-api/src/panels/calculator/history.rs", "CalcRun", "CalcRun"),
    out("setika-api/src/render/conic.rs", "ConicStandard", "ConicStandard"),
    out("setika-api/src/render/conic.rs", "ConicDto", "ConicInfo"),
    out("setika-api/src/storage/appdata.rs", "NoticeKind", "NoticeKind"),
    out("setika-api/src/storage/appdata.rs", "AppNotice", "AppNotice"),
    out(FILES, "Done", "Done"),
    out("setika-api/src/panels/sheet/files.rs", "CsvImport", "CsvImport"),
    out(PYTHON, "PythonProgramDto", "PythonProgramDto"),
    out(PYTHON, "PythonRunState", "PythonRunState"),
    out(PYTHON, "PythonRunSaved", "PythonRunSaved"),
    out(PYTHON, "OutputClip", "OutputClip"),
    out(PYTHON, "PythonImageData", "PythonImageData"),
    input(PYTHON, "PythonImageInput", "PythonImageInput"),
    out(PYTHON, "PythonOpened", "PythonOpened"),
    out(PYTHON, "PythonMoved", "PythonMoved"),
    out(PYTHON, "PythonDeleted", "PythonDeleted"),
    out(PYTHON, "PythonRestored", "PythonRestored"),
    input(PYTHON_GRAPHICS, "SeriesKind", "SeriesKind"),
    input(PYTHON_GRAPHICS, "PythonSeriesDto", "PythonSeriesItem"),
    input(PYTHON_GRAPHICS, "PythonSeries", "PythonSeries"),
    out(PYTHON_GRAPHICS, "PythonThinned", "PythonThinned"),
    out(PYTHON_GRAPHICS, "PythonSent", "PythonSent"),
    out("setika-api/src/flow.rs", "DeleteReport", "DeleteReport"),
    out("setika-api/src/flow.rs", "Substitution", "Substitution"),
    input(SNAPSHOT, "Known", "Known"),
    out("setika-api/src/assignments/tasks.rs", "TaskDto", "Task"),
    out("setika-api/src/assignments/tasks.rs", "TaskList", "TaskList"),
    out("setika-api/src/assignments/subtasks.rs", "SubtaskRow", "SubtaskRow"),
    out("setika-api/src/assignments/subtasks.rs", "Subtask", "Subtask"),
    out("setika-api/src/assignments/subtasks.rs", "Subtasks", "Subtasks"),
    out("setika-api/src/assignments/answers.rs", "AnswerRow", "AnswerRow"),
    out("setika-api/src/assignments/answers.rs", "OrphanAnswer", "OrphanAnswer"),
    out("setika-api/src/assignments/answers.rs", "FigureDto", "Figure"),
    out("setika-api/src/assignments/answer_images.rs", "AddedImage", "AddedImage"),
    out("setika-api/src/render/view_fit.rs", "Fitted", "Fitted"),
    input("setika-api/src/assignments/delivery.rs", "HeaderDto", "DeliveryHeader"),
    out("setika-api/src/assignments/delivery.rs", "DeliveryRow", "DeliveryRow"),
    out("setika-api/src/assignments/delivery.rs", "DeliverySection", "DeliverySection"),
    out("setika-api/src/assignments/delivery.rs", "DeliveryCell", "DeliveryCell"),
    out("setika-api/src/assignments/delivery.rs", "DeliveryImage", "DeliveryImage"),
    out("setika-api/src/assignments/delivery.rs", "DeliveryPython", "DeliveryPython"),
    out("setika-api/src/assignments/delivery.rs", "DeliveryTask", "DeliveryTask"),
    out("setika-api/src/assignments/delivery.rs", "DeliveryView", "DeliveryView"),
    out(SNAPSHOT, "ObjectList", "ObjectList"),
    out(SNAPSHOT, "RowAt", "CasRowAt"),
    out(SNAPSHOT, "RowList", "CasRowList"),
    out(SNAPSHOT, "Snapshot", "Snapshot"),
    out("setika-api/src/a11y.rs", "A11yObject", "A11yObject"),
    out("setika-api/src/a11y.rs", "A11yView", "A11yView"),
    out(SETTINGS, "DocSettings", "DocSettings"),
    out(SETTINGS, "PythonLayout", "PythonLayout"),
    out(SETTINGS, "PythonVerbosity", "PythonVerbosity"),
    out(SETTINGS, "MathFont", "MathFont"),
    out(SETTINGS, "PythonFigures", "PythonFigures"),
    out(SETTINGS, "PythonSettings", "PythonSettings"),
    out(SETTINGS, "AppSettings", "AppSettings"),
    out(SETTINGS, "PanelSize", "PanelSize"),
    out(SETTINGS, "LayoutState", "LayoutState"),
    out(SETTINGS, "ViewState", "ViewState"),
    input(SETTINGS, "ViewUpdate", "ViewUpdate"),
    out(SETTINGS, "ViewAck", "ViewAck"),
    out("setika-api/src/render/camera.rs", "OrbitState", "Orbit"),
    out(MODEL, "Rounding", "Rounding"),
    out(MODEL, "RoundingMode", "RoundingMode"),
    out(MODEL, "AnswerForm", "AnswerForm"),
    out(MODEL, "AngleUnit", "AngleUnit"),
    out(MODEL, "Labeling", "Labeling"),
    out(MODEL, "GraphicsView", "GraphicsSettings"),
    out(MODEL, "ViewportBounds", "Bounds"),
    out(MODEL, "GridType", "GridType"),
    out(LOOK, "Dash", "Dash"),
    out(LOOK, "PointStyle", "PointStyle"),
    out(LOOK, "LabelContent", "LabelContent"),
    out(PROPS, "PropsDto", "ObjectProps"),
    input(PROPS, "ObjectPatch", "ObjectPatch"),
    out(EXAM, "ExamEventKind", "ExamEventKind"),
    out(EXAM, "ExamEvent", "ExamEvent"),
    out(EXAM, "ExamCounts", "ExamCounts"),
    out("setika-api/src/exam_policy.rs", "ExamRules", "ExamRules"),
    out(EXAM, "ExamStatus", "ExamStatus"),
    out(EXAM, "ExamSummary", "ExamSummary"),
    out("setika-api/src/render/export.rs", "ImageRequest", "ImageRequest"),
    out("setika-sheet/src/format.rs", "Align", "Align"),
    out(SHEET, "CellKind", "CellKind"),
    out(SHEET, "ChartView", "ChartView"),
    out(SHEET, "ChartUnfit", "ChartUnfit"),
    out(SHEET, "ChartCard", "ChartCard"),
    out(SHEET, "ChartGallery", "ChartGallery"),
    out("setika-api/src/panels/sheet/graphics.rs", "ChartFigure", "ChartFigure"),
    out(SHEET, "CellDto", "CellDto"),
    out(SHEET, "CellPos", "Pos"),
    out(SHEET, "SheetSelection", "Selection"),
    out(SHEET, "SheetView", "SheetView"),
    out(SHEET, "SheetReply", "SheetReply"),
    listed(STATS, "Model", "Model", "MODELS"),
    out(STATS, "StatRow", "StatRow"),
    out(STATS, "BinDto", "Bin"),
    out(STATS, "PlotLabels", "PlotLabels"),
    out(STATS, "AxisEnds", "AxisEnds"),
    out(STATS, "OneVariable", "OneVariable"),
    out(STATS, "Regression", "Regression"),
    out(STATS, "StatsReply", "StatsReply"),
    out(STATS, "StatsCopy", "StatsCopy"),
    out(TABLE, "FunctionDto", "FunctionColumn"),
    out(TABLE, "TableRow", "TableRow"),
    out(TABLE, "TableDto", "Table"),
    out(TABLE, "TableReply", "TableReply"),
    out(TABLE, "ManualTable", "ManualTable"),
    out(TABLE, "ManualReply", "ManualReply"),
    out(TABLE, "Numbers", "NumberFields"),
    listed(REGRESSION, "ModelKind", "RegressionModel", "REGRESSION_MODELS"),
    input(REGRESSION, "ModelOptions", "RegressionOptions"),
    out(REGRESSION, "ModelFit", "ModelFit"),
    out(REGRESSION, "DataReply", "RegressionDataReply"),
    out(REGRESSION, "ModelsReply", "RegressionModelsReply"),
    out(TOOLS, "Scope", "ToolScope"),
    out(TOOLS, "InputInfo", "ToolPart"),
    out(TOOLS, "ToolInfo", "CustomTool"),
    out(TOOLS, "ToolShelves", "Shelves"),
    out(TOOLS, "Candidate", "Candidate"),
    input(TOOLS, "Create", "NewTool"),
    out(TOOLS, "ToolImport", "ToolImport"),
    out(ANIMATE, "AnimationFormat", "AnimationFormat"),
    input(ANIMATE, "AnimationRequest", "AnimationRequest"),
    out(ANIMATE, "Animatable", "Animatable"),
    out(ANIMATE, "Progress", "Progress"),
    out("setika-api/src/render/trace.rs", "TraceInfo", "TraceInfo"),
    out(PROTOCOL, "ProtocolStep", "ProtocolStep"),
    out(PROTOCOL, "Protocol", "Protocol"),
    out(PROTOCOL, "Format", "ProtocolFormat"),
    out(PERSPECTIVES, "Perspective", "Perspective"),
    out(PERSPECTIVES, "Scope", "PerspectiveScope"),
    out(PERSPECTIVES, "Perspectives", "Perspectives"),
    out(SPACE, "SceneQuality", "Quality"),
    input(SPACE, "SpaceToolClick", "SpaceClick"),
    out("setika-space/src/scene.rs", "Style3", "Style3"),
    out(SPACE, "Position", "Vec3"),
    out(SPACE, "SceneBox", "ViewBox"),
    out(SPACE, "SceneItem", "Item3"),
    out(SPACE, "SceneDto", "Scene"),
    out(SPACE, "SpaceFit", "SpaceFit"),
    out(HELP, "Field", "Field"),
    listed(HELP, "Category", "Category", "CATEGORIES"),
    out(HELP, "SignatureDto", "HelpSignature"),
    out(HELP, "ExampleDto", "Example"),
    out(HELP, "HelpDto", "Help"),
    out(HELP, "HelpGroup", "HelpGroup"),
    out(HELP, "HelpItem", "HelpItem"),
    out(HELP, "PreparedExample", "PreparedExample"),
    input(COMPLETE, "CompletionContext", "CompletionContext"),
    out(COMPLETE, "SuggestionKind", "SuggestionKind"),
    out(COMPLETE, "Suggestion", "CompletionSuggestion"),
    out(COMPLETE, "SignatureHint", "SignatureHint"),
    out(COMPLETE, "Completion", "Completion"),
    out(COMPLETE, "CommandAt", "CommandAt"),
    listed(PROBABILITY, "Mode", "Mode", "MODES"),
    input(PROBABILITY, "BoundKey", "BoundKey"),
    out(PROBABILITY, "Settings", "Settings"),
    out(PROBABILITY, "Tab", "Tab"),
    out(PROBABILITY, "Panel", "Panel"),
    out(PROBABILITY, "FieldError", "FieldError"),
    out(PROBABILITY, "Parameter", "Parameter"),
    out(PROBABILITY, "Bound", "Bound"),
    out(PROBABILITY, "Moments", "Moments"),
    out(PROBABILITY, "Approximation", "Approximation"),
    out(PROBABILITY, "Outcome", "Outcome"),
    out(PROBABILITY, "Computed", "Computed"),
    out(CHART, "Bar", "Bar"),
    out(CHART, "Sample", "Sample"),
    out(CHART, "Chart", "Chart"),
    out(CHART, "Tick", "Tick"),
    out(CHART, "Mark", "Mark"),
    listed(HYPOTHESIS, "TestKind", "TestKind", "TESTS"),
    listed(HYPOTHESIS, "TestSide", "TestSide", "TEST_SIDES"),
    out(HYPOTHESIS, "TestWarning", "TestWarning"),
    out(HYPOTHESIS, "TestSettings", "TestSettings"),
    out(HYPOTHESIS, "Hypotheses", "Hypotheses"),
    out(HYPOTHESIS, "Quantity", "Quantity"),
    out(HYPOTHESIS, "NullDistribution", "NullDistribution"),
    out(HYPOTHESIS, "TestOutcome", "TestOutcome"),
    out(HYPOTHESIS, "TestReply", "TestReply"),
];

/// Felt der Rust har en tekst eller en annen type enn den grensesnittet skal bruke. Verdiene
/// kommer fra typene over og fra konstantene i `contract.ts`.
const OVERRIDES: &[(&str, &str)] = &[
    ("ToolClick.xRange", "[number, number] | null"),
    ("ViewUpdate.graphics", "Bounds | null"),
    ("ViewUpdate.graphics2", "Bounds | null"),
    ("AppSettings.language", "Language"),
    ("CalcTranslation.language", "Language"),
    ("CompletionContext.language", "Language"),
    ("AppSettings.theme", "Theme"),
    ("ImageRequest.view", "ViewId"),
    ("AnimationRequest.view", "ViewId"),
    ("Settings.distribution", "Distribution"),
    ("Settings.params", "Partial<Record<Distribution, Record<string, string>>>"),
    ("Computed.distribution", "Distribution"),
    ("TestSettings.kind", "TestKind"),
    ("TestSettings.alternative", "TestSide"),
];

/// Som `OVERRIDES`, men for argumentstructene i kommandoene (nøkkelen er Rust-navnet).
const ARG_OVERRIDES: &[(&str, &str)] = &[
    ("Request.view", "ViewBox"),
    ("Values.start", "number | string"),
    ("Values.end", "number | string"),
    ("Values.step", "number | string"),
];

/// Navnene overstyringene over henter fra `contract.ts`.
const PRELUDE: &str = r#"import type { Distribution, Language, Theme, ViewId } from "./contract";

export type { ViewId };
"#;

const HEADER: &str = "// GENERERT fra Rust av crates/setika-api/tests/contract. Ikke rediger.\n\
// Oppdater med: UPDATE_TS=1 cargo test -p setika-api --test contract\n";

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn check(name: &str, wanted: &str) {
    let path = root().join("ui/src/generated").join(name);
    if std::env::var_os("UPDATE_TS").is_some() {
        std::fs::create_dir_all(path.parent().expect("mappe")).expect("mappen");
        std::fs::write(&path, wanted).expect("skrive");
        return;
    }
    let found = std::fs::read_to_string(&path).unwrap_or_default().replace("\r\n", "\n");
    assert!(
        found == wanted,
        "ui/src/generated/{name} stemmer ikke med Rust. Kjør: UPDATE_TS=1 cargo test -p \
         setika-api --test contract"
    );
}

fn quoted(values: &[&str]) -> String {
    values.iter().map(|v| format!("\n  \"{v}\",")).collect()
}

/// En liste med verdier og typen for dem.
fn list(name: &str, one: &str, values: &[&str]) -> String {
    format!(
        "export const {name} = [{}\n] as const;\nexport type {one} = (typeof {name})[number];\n",
        quoted(values)
    )
}

/// Utsnittskommandoene med alle skrivemåtene fra registeret, som oppføringer i et objekt.
fn view_commands() -> String {
    use setika_expr::commands::{self, Op, ViewOp};
    [("zoomIn", ViewOp::ZoomIn), ("zoomOut", ViewOp::ZoomOut), ("setView", ViewOp::SetView)]
        .iter()
        .map(|(key, op)| {
            let row = commands::get(Op::View(*op)).expect("utsnittskommandoen står i registeret");
            let names: Vec<&str> = row.spellings().collect();
            format!("\n  {key}: [{}\n  ],", quoted(&names).replace("\n  ", "\n    "))
        })
        .collect()
}

#[test]
fn generated_types_are_up_to_date() {
    let types = typescript::declarations(&root().join("crates"), TYPES, OVERRIDES);
    check("dto.ts", &format!("{HEADER}{PRELUDE}\n{types}"));
}

#[test]
fn generated_command_map_is_up_to_date() {
    let overrides = [OVERRIDES, ARG_OVERRIDES].concat();
    let map =
        typescript::commands(&root().join("crates"), TYPES, &overrides, signatures::SIGNATURES);
    check("commands.ts", &format!("{HEADER}{map}"));
}

#[test]
fn generated_constants_are_up_to_date() {
    let mut commands: Vec<&str> =
        [READ_COMMANDS, WRITE_COMMANDS, SHELL_COMMANDS, &FILE_COMMANDS[..]].concat();
    commands.sort_unstable();
    let union: String = commands.iter().map(|c| format!("\n  | \"{c}\"")).collect();
    let distributions: Vec<&str> =
        setika_num::DistributionFamily::ALL.iter().map(|f| f.id()).collect();
    let languages = Language::ALL.map(Language::code);
    let text = format!(
        "{HEADER}\n\
         /** Alle kommandoene grensesnittet kan sende. */\n\
         export type Command ={union};\n\n\
         /** Kommandoer som kan vise en filvelger. */\n\
         export const FILE_COMMANDS: readonly Command[] = [{files}\n];\n\
         /** Filkommandoene som leser en fil brukeren velger (webappen viser velgeren først). */\n\
         export const FILE_READS: readonly Command[] = [{reads}\n];\n\
         /** Den største filen en filkommando leser (`.setika`); webappen leser aldri mer enn dette pluss én byte av en valgt fil, så motoren ser at den er for stor. */\n\
         export const MAX_FILE_BYTES = {max_file};\n\n\
         {lists}\n\
         /** Skrivemåtene til utsnittskommandoene, fra kommandoregisteret. Grensesnittet utfører dem. */\n\
         export const VIEW_COMMANDS = {{{view}\n}} as const;\n\n\
         /** Feilkoden når motoren har krasjet og blitt startet på nytt. */\n\
         export const ENGINE_PANIC = \"{ENGINE_PANIC}\";\n\
         /** Foran navnet på et verktøy brukeren har laget. */\n\
         export const CUSTOM_TOOL_PREFIX = \"{CUSTOM_TOOL_PREFIX}\";\n\n\
         /** Om eksamensmodus kan startes. Eksamensmodus er bevisst avskrudd (brukerens beslutning 2026-12-07); se docs/eksamensmodus.md. */\n\
         export const EXAM_MODE_ENABLED = {EXAM_MODE_ENABLED};\n\n\
         /** Skriftstørrelsen til punktnavn og gliderens tekst, i skjermpiksler. */\n\
         export const POINT_LABEL_PX = {POINT_LABEL_PX};\n\
         /** Lengden på sporet til en glider i grafikkfeltet, i skjermpiksler. */\n\
         export const SLIDER_PX = {SLIDER_PX};\n\
         /** Radien til gliderknotten, i skjermpiksler. */\n\
         export const KNOB_PX = {KNOB_PX};\n\n\
         /** Skriftstørrelsene i Python-editoren. */\n\
         export const PYTHON_FONT_SIZES = [{sizes}] as const;\n\
         /** Grensene for kodefeltets andel av bredden, i prosent. */\n\
         export const PYTHON_SPLIT_MIN = {split_min};\n\
         export const PYTHON_SPLIT_MAX = {split_max};\n\n\
         /** Størrelsen på regnearket. */\n\
         export const SHEET_COLS = {cols};\n\
         export const SHEET_ROWS = {rows};\n\n\
         /** CSS-variablene objekter får farge fra, i rekkefølge. */\n\
         export const OBJECT_PALETTE = [{palette}\n] as const;\n",
        files = quoted(&FILE_COMMANDS),
        reads = quoted(&FILE_COMMANDS.into_iter().filter(|c| reads_file(c)).collect::<Vec<_>>()),
        max_file = setika_doc::MAX_FILE_BYTES,
        view = view_commands(),
        lists = [
            list("SHEET_CHART_TYPES", "SheetChartType", setika_api::SHEET_CHART_TYPES),
            list("DISTRIBUTIONS", "Distribution", &distributions),
            list("LANGUAGES", "Language", &languages),
            list("THEMES", "Theme", &THEMES),
            list("APPS", "AppId", &app_ids()),
            list("VIEWS", "ViewId", &VIEW_IDS),
            list("MENU_ACTIONS", "MenuAction", &MENU_ACTIONS),
            list("TOOL_IDS", "ToolId", &tool_ids()),
        ]
        .concat(),
        sizes = PYTHON_FONT_SIZES.map(|n| n.to_string()).join(", "),
        split_min = PYTHON_SPLIT.start(),
        split_max = PYTHON_SPLIT.end(),
        cols = setika_geo::spreadsheet::MAX_COLS,
        rows = setika_geo::spreadsheet::MAX_ROWS,
        palette = quoted(&setika_geo::PALETTE),
    );
    check("contract.ts", &text);
}

#[test]
fn app_versions_match_workspace() {
    for path in ["src-tauri/tauri.conf.json", "ui/package.json"] {
        let file = std::fs::read_to_string(root().join(path)).expect(path);
        let config: serde_json::Value = serde_json::from_str(&file).expect(path);
        assert_eq!(config["version"], env!("CARGO_PKG_VERSION"), "{path}");
    }
}
