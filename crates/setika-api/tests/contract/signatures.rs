//! Hva hver kommando tar inn og svarer: kilden til `ui/src/generated/commands.ts`, der `call` i
//! `transport.ts` henter typene sine.
//!
//! Argumentene er structen handleren leser (`arguments::<T>`), oppgitt som kildefil og navn, og
//! generatoren skriver feltene ut. Svaret er typen i `reply(…)` (eller det handleren returnerer):
//! en Rust-type fra listen over typer i `main.rs`, eller `ts:` foran TypeScript når Rust bare
//! bygger en `json!` eller et tomt objekt. Testene under krever at tabellen dekker nøyaktig
//! kommandolistene i kontrakten, og at structen står i grenen til kommandoen i modulen sin.
//! Det testene ikke kan se, er at svaret handleren faktisk gir, er typen oppgitt her.

use crate::typescript::{Args, Signature};

const RPC: &str = "setika-api/src/rpc.rs";
const A11Y: &str = "setika-api/src/a11y.rs";
const ANSWERS: &str = "setika-api/src/assignments/answers.rs";
const ANSWER_IMAGES: &str = "setika-api/src/assignments/answer_images.rs";
const CLIPBOARD: &str = "setika-api/src/panels/sheet/clipboard.rs";
const CONIC: &str = "setika-api/src/render/conic.rs";
const DELIVERY: &str = "setika-api/src/assignments/delivery.rs";
const EXPORT: &str = "setika-api/src/render/export.rs";
const FIT: &str = "setika-api/src/render/view_fit.rs";
const FLOW: &str = "setika-api/src/flow.rs";
const LATEX: &str = "setika-api/src/latex_input.rs";
const SETTINGS_RPC: &str = "setika-api/src/settings_rpc.rs";
const TASKS: &str = "setika-api/src/assignments/tasks.rs";
const TRACE: &str = "setika-api/src/render/trace.rs";
const VECTOR: &str = "setika-api/src/render/vector_form.rs";

const fn sig(command: &'static str, args: Args, reply: &'static str) -> Signature {
    Signature { command, args, reply }
}

const fn of(file: &'static str, name: &'static str) -> Args {
    Args::Rust(file, name)
}

/// Alle kommandoene grensesnittet kan sende, i alfabetisk rekkefølge.
pub const SIGNATURES: &[Signature] = &[
    sig("a11y_describe", of(A11Y, "Describe"), "Vec<String>"),
    sig("a11y_row", of(A11Y, "Reading"), "String"),
    sig("a11y_speech", of(A11Y, "Speech"), "Vec<String>"),
    sig("a11y_tool_pick", of(A11Y, "Pick"), "ToolResult"),
    sig("a11y_view", of(A11Y, "Look"), "A11yView"),
    sig("anim_cancel", Args::None, "bool"),
    sig("anim_objects", of("setika-api/src/render/animate.rs", "Look"), "Vec<Animatable>"),
    sig("anim_save", Args::None, "Done"),
    sig("anim_start", of("setika-api/src/render/animate.rs", "Start"), "Progress"),
    sig("anim_step", Args::None, "Progress"),
    sig("answer_add_image", of(ANSWER_IMAGES, "AddImage"), "AddedImage"),
    sig("answer_attachments", of(ANSWERS, "Choices"), "()"),
    sig("answer_delete_image", of(ANSWER_IMAGES, "ImageRef"), "TaskList"),
    sig("answer_figure", of(ANSWERS, "Figure"), "FigureDto"),
    sig("answer_image", of(ANSWER_IMAGES, "ImageRef"), "PythonImageData"),
    sig("answer_python_image", of(ANSWERS, "PythonImage"), "PythonImageData"),
    sig("answer_scene", of(ANSWERS, "Request"), "SceneDto"),
    sig("answer_set", of(ANSWERS, "SetAnswer"), "TaskList"),
    sig("answer_set_figure", of(ANSWERS, "SetFigure"), "ts:Record<string, never>"),
    sig("app_notices", Args::None, "Vec<AppNotice>"),
    sig("app_settings", Args::None, "AppSettings"),
    sig("apply_suggestion", of(RPC, "Suggest"), "SuggestionResult"),
    sig("calc_clear", Args::None, "bool"),
    sig("calc_history", Args::None, "Vec<CalcEntry>"),
    sig("calc_restore", Args::None, "Vec<CalcEntry>"),
    sig("calc_run", of(RPC, "Text"), "CalcRun"),
    sig("cas_add_subtask", of(RPC, "SubtaskLetter"), "CasResult"),
    sig("cas_check", of(RPC, "Check"), "CasResult"),
    sig("cas_cycle", of(RPC, "Row"), "CasResult"),
    sig("cas_delete", of(RPC, "Row"), "Option<DeleteReport>"),
    sig("cas_eval", of(RPC, "CasInput"), "CasResult"),
    sig("cas_include", of(RPC, "Include"), "CasResult"),
    sig("cas_interpret", of(RPC, "Interpret"), "CasResult"),
    sig("cas_move_to_space", of(RPC, "Row"), "DocumentState"),
    sig("cas_rows", Args::None, "Vec<CasRowDto>"),
    sig("cas_show", of(RPC, "Show"), "CasResult"),
    sig("cas_substitution", of(FLOW, "Substitute"), "Option<Substitution>"),
    sig("cas_use_values", of(RPC, "Row"), "String"),
    sig("check_before_closing", Args::None, "()"),
    sig("close_window", Args::Raw("{ save: boolean }"), "bool"),
    sig("conic_form", of(CONIC, "Form"), "bool"),
    sig("customtool_candidates", of(TOOLS_RS, "Outputs"), "Vec<Candidate>"),
    sig("customtool_copy", of(TOOLS_RS, "Named"), "ToolShelves"),
    sig("customtool_create", of(TOOLS_RS, "Create"), "ToolShelves"),
    sig("customtool_delete", of(TOOLS_RS, "Named"), "ToolShelves"),
    sig("customtool_export", of(TOOLS_RS, "Export"), "Done"),
    sig("customtool_import", of(TOOLS_RS, "Import"), "ToolImport"),
    sig("customtool_list", Args::None, "ToolShelves"),
    sig("customtool_move", of(TOOLS_RS, "Move"), "ToolShelves"),
    sig("customtool_update", of(TOOLS_RS, "Update"), "ToolShelves"),
    sig("delivery_set_header", of(DELIVERY, "HeaderDto"), "ts:Record<string, never>"),
    sig("delivery_set_log", of(DELIVERY, "SetLog"), "ts:Record<string, never>"),
    sig(
        "delivery_set_unanswered_hidden",
        of(DELIVERY, "SetUnansweredHidden"),
        "ts:Record<string, never>",
    ),
    sig("delivery_view", Args::None, "DeliveryView"),
    sig("document_state", Args::None, "DocumentState"),
    sig("drag_object", of(RPC, "Drag"), "bool"),
    sig("drag_slider", of(RPC, "DragKnob"), "bool"),
    sig("draw_list", of(RPC, "View"), "GraphicsFrame"),
    sig("duplicate_object", of(RPC, "Id"), "InputResult"),
    sig("end_gesture", of(RPC, "Release"), "bool"),
    sig("exam_end", Args::None, "ExamSummary"),
    sig("exam_event", of(SETTINGS_RPC, "Event"), "ExamStatus"),
    sig("exam_log_seen", Args::None, "ExamStatus"),
    sig("exam_save_log", Args::None, "Done"),
    sig("exam_start", of(SETTINGS_RPC, "Start"), "ExamStatus"),
    sig("exam_status", Args::None, "ExamStatus"),
    sig("exam_summary", Args::None, "Option<ExamSummary>"),
    sig("export_csv", Args::None, "Done"),
    sig("export_graphic_pdf", of(EXPORT, "Png"), "Done"),
    sig("export_markdown", Args::None, "Done"),
    sig("export_pages_pdf", of("setika-api/src/storage/files.rs", "PagesPdf"), "Done"),
    sig("export_pdf", of("setika-api/src/storage/files.rs", "Pdf"), "Done"),
    sig("export_png", of(EXPORT, "Png"), "Done"),
    sig("export_protocol", of(EXPORT, "Written"), "Done"),
    sig("export_svg", of(EXPORT, "ImageRequest"), "Done"),
    sig("help_command", of(HELP_RS, "Named"), "Vec<HelpDto>"),
    sig("help_command_at", of(HELP_RS, "AtArgs"), "Option<CommandAt>"),
    sig("help_complete", of(HELP_RS, "CompleteArgs"), "Completion"),
    sig("help_example", of(HELP_RS, "ExampleArgs"), "PreparedExample"),
    sig("help_list", of(HELP_RS, "ListArgs"), "Vec<HelpItem>"),
    sig("input_to_latex", of(LATEX, "Text"), "InputLatexDto"),
    sig("latex_to_input", of(LATEX, "Latex"), "LatexInputDto"),
    sig("move_point", of(RPC, "Move"), "bool"),
    sig("move_slider", of(SETTINGS_RPC, "MoveSlider"), "bool"),
    sig("new_document", Args::None, "()"),
    sig("nudge_point", of(FLOW, "Nudge"), "bool"),
    sig("number_fields", of(TABLE_RS, "Texts"), "Numbers"),
    sig("object_props", of(SETTINGS_RPC, "Ids"), "Vec<PropsDto>"),
    sig("open", of("setika-api/src/storage/files.rs", "Open"), "Done"),
    sig("perspective_delete", of(PERSPECTIVES_RS, "Delete"), "Perspectives"),
    sig("perspective_save", of(PERSPECTIVES_RS, "Save"), "Perspectives"),
    sig("perspectives", Args::None, "Perspectives"),
    sig("pick", of(RPC, "At"), "Option<PickDto>"),
    sig("probability_compute", of(PROBABILITY_RS, "Compute"), "Computed"),
    sig("probability_nudge", of(PROBABILITY_RS, "Nudge"), "Option<Settings>"),
    sig("probability_post", of(PROBABILITY_RS, "Save"), "CasResult"),
    sig("probability_save", of(PROBABILITY_RS, "Save"), "bool"),
    sig("probability_settings", Args::None, "Settings"),
    sig("probability_test", of(PROBABILITY_RS, "Run"), "TestReply"),
    sig("protocol", Args::None, "Protocol"),
    sig("protocol_step", of("setika-api/src/protocol.rs", "Show"), "Option<usize>"),
    sig("python_code", of(PYTHON_RS, "PythonCode"), "PythonProgramDto"),
    sig("python_export_file", of(PYTHON_RS, "Export"), "Done"),
    sig("python_delete", of(PYTHON_RS, "PythonLetter"), "PythonDeleted"),
    sig("python_move", of(PYTHON_RS, "PythonMove"), "PythonMoved"),
    sig("python_open_file", Args::None, "PythonOpened"),
    sig("python_restore", Args::None, "PythonRestored"),
    sig("python_save_bytes", of(PYTHON_RS, "SaveBytes"), "Done"),
    sig("python_set_code", of(PYTHON_RS, "PythonCode"), "PythonRunState"),
    sig("python_set_run", of(PYTHON_RS, "PythonRunInput"), "PythonRunSaved"),
    sig(
        "python_to_graphics",
        of("setika-api/src/panels/python_graphics.rs", "PythonSeries"),
        "PythonSent",
    ),
    sig("recent_files", Args::None, "Vec<RecentDto>"),
    sig("recover", of(RPC, "Accept"), "()"),
    sig("recoverable", Args::None, "Option<String>"),
    sig("redo", Args::None, "bool"),
    sig("refresh_pending", Args::None, "bool"),
    sig("regression_apply", of(REGRESSION_RS, "Apply"), "CasResult"),
    sig("regression_data_set", of(REGRESSION_RS, "DataSet"), "DataReply"),
    sig("regression_datasets", Args::None, "Vec<ManualTable>"),
    sig("regression_models", of(REGRESSION_RS, "Models"), "ModelsReply"),
    sig("regression_overlay", of(REGRESSION_RS, "Overlay"), "DrawList"),
    sig("render_svg", of(EXPORT, "ImageRequest"), "String"),
    sig("save", of("setika-api/src/storage/files.rs", "Save"), "Done"),
    sig("scene3", of(SPACE_RS, "SceneArgs"), "SceneDto"),
    sig("set_app_settings", of(SETTINGS_RPC, "NewAppSettings"), "AppSettings"),
    sig("set_settings", of(SETTINGS_RPC, "NewSettings"), "DocSettings"),
    sig("set_slider", of(RPC, "Slide"), "bool"),
    sig("set_surface", of(RPC, "Surface"), "DocumentState"),
    sig("set_view_state", of(SETTINGS_RPC, "Update"), "ViewAck"),
    sig("sheet_address", of(SHEET_RS, "Typed"), "Option<SheetSelection>"),
    sig("sheet_style", of(SHEET_RS, "Style"), "SheetReply"),
    sig("sheet_chart", of(SHEET_RS, "ChartArgs"), "SheetReply"),
    sig("sheet_chart_headers", of(SHEET_RS, "Range"), "ChartHeaders"),
    sig("sheet_chart_figure", of(SHEET_RS, "Figure"), "ChartFigure"),
    sig("sheet_chart_to_graphics", of(SHEET_RS, "SendChart"), "SheetReply"),
    sig("sheet_bold", of(SHEET_RS, "Bold"), "SheetReply"),
    sig("sheet_clear", of(SHEET_RS, "Range"), "SheetReply"),
    sig("sheet_comma_as_decimal", Args::None, "SheetReply"),
    sig("sheet_clip", of(CLIPBOARD, "Copy"), "String"),
    sig("sheet_column_width", of(SHEET_RS, "Width"), "SheetReply"),
    sig("sheet_copy", of(SHEET_RS, "Copy"), "String"),
    sig("sheet_copy_paste", of(SHEET_RS, "CopyPaste"), "SheetReply"),
    sig("sheet_export_xlsx", Args::None, "CsvImport"),
    sig("sheet_export_csv", Args::None, "Done"),
    sig("sheet_fill", of(SHEET_RS, "Fill"), "SheetReply"),
    sig("sheet_import_csv", of(SHEET_RS, "Cell"), "CsvImport"),
    sig("sheet_make_list", of(SHEET_RS, "List"), "InputResult"),
    sig("sheet_paste", of(SHEET_RS, "Set"), "SheetReply"),
    sig("sheet_paste_clip", of(CLIPBOARD, "Paste"), "SheetReply"),
    sig("sheet_set", of(SHEET_RS, "Set"), "SheetReply"),
    sig("sheet_structure", of(SHEET_RS, "Structure"), "SheetReply"),
    sig("sheet_use_points", of(SHEET_RS, "Range"), "SheetReply"),
    sig("sheet_view", of(SHEET_RS, "Window"), "SheetView"),
    sig("space_fit", Args::None, "Option<SpaceFit>"),
    sig("space_move_point", of(SPACE_RS, "MoveArgs"), "bool"),
    sig("space_tool_click", of(SPACE_RS, "ClickArgs"), "ToolResult"),
    sig("stats_columns", of(FLOW, "Range"), "Vec<u16>"),
    sig("stats_one", of(FLOW_STATS, "Range"), "StatsReply<OneVariable>"),
    sig("stats_regression", of(FLOW_STATS, "Fitting"), "StatsReply<Regression>"),
    sig("stats_to_graphics", of(FLOW_STATS, "Copying"), "StatsReply<StatsCopy>"),
    sig("suggestions", of(RPC, "Id"), "Vec<SuggestionDto>"),
    sig("sweep_slider", of(RPC, "Sweep"), "Option<SweepPhase>"),
    sig("table_functions", Args::None, "Vec<FunctionDto>"),
    sig("table_manual", Args::None, "Vec<ManualTable>"),
    sig("table_manual_set", of(TABLE_RS, "Manual"), "ManualReply"),
    sig("table_values", of(TABLE_RS, "Values"), "TableReply"),
    sig("task_add", of(TASKS, "Add"), "TaskList"),
    sig("task_delete", of(TASKS, "Id"), "TaskList"),
    sig("task_list", Args::None, "TaskList"),
    sig("task_move", of(TASKS, "Move"), "TaskList"),
    sig("task_rename", of(TASKS, "Rename"), "TaskList"),
    sig("task_restore", Args::None, "TaskList"),
    sig("task_select", of(TASKS, "Id"), "TaskList"),
    sig("tool_cancel", Args::None, "bool"),
    sig("tool_click", of(RPC, "Click"), "ToolResult"),
    sig("tool_preview", of(RPC, "Preview"), "DrawList"),
    sig("tool_value", of(RPC, "Text"), "ToolResult"),
    sig("trace_clear", of(TRACE, "Clear"), "bool"),
    sig("trace_info", Args::None, "TraceInfo"),
    sig("view_fit", of(FIT, "Fit"), "Option<Fitted>"),
    sig("trace_keep", of(TRACE, "Keep"), "TraceInfo"),
    sig("ui_snapshot", of("setika-api/src/snapshot.rs", "Arguments"), "Snapshot"),
    sig("undo", Args::None, "bool"),
    sig("undo_at", of(FLOW, "At"), "bool"),
    sig("update_object", of(RPC, "Update"), "InputResult"),
    sig("vector_form", of(VECTOR, "Form"), "InputResult"),
    sig("view_state", Args::None, "ViewState"),
];

const TOOLS_RS: &str = "setika-api/src/custom_tools.rs";
const HELP_RS: &str = "setika-api/src/commands_help.rs";
const TABLE_RS: &str = "setika-api/src/panels/table.rs";
const PERSPECTIVES_RS: &str = "setika-api/src/perspectives.rs";
const PROBABILITY_RS: &str = "setika-api/src/probability.rs";
const PYTHON_RS: &str = "setika-api/src/panels/python.rs";
const REGRESSION_RS: &str = "setika-api/src/panels/regression.rs";
const SPACE_RS: &str = "setika-api/src/render/space.rs";
const SHEET_RS: &str = "setika-api/src/panels/sheet.rs";
const FLOW_STATS: &str = "setika-api/src/panels/stats.rs";

/// Alle navn i kommandolistene til kontrakten (motoren, skallet og filkommandoene).
fn contract_names() -> Vec<&'static str> {
    use setika_api::contract::{READ_COMMANDS, SHELL_COMMANDS, WRITE_COMMANDS};
    use setika_api::rpc::FILE_COMMANDS;
    let mut all: Vec<&str> =
        [READ_COMMANDS, WRITE_COMMANDS, SHELL_COMMANDS, &FILE_COMMANDS[..]].concat();
    all.sort_unstable();
    all
}

/// Tabellen dekker nøyaktig kommandoene i `Command`: en ny kommando uten rad, eller en rad uten
/// kommando, feiler her.
#[test]
fn every_command_has_one_signature() {
    let named: Vec<&str> = SIGNATURES.iter().map(|s| s.command).collect();
    let mut sorted = named.clone();
    sorted.sort_unstable();
    sorted.dedup();
    assert_eq!(sorted.len(), named.len(), "en kommando har to rader i signatures.rs");
    let wanted = contract_names();
    let missing: Vec<_> = wanted.iter().filter(|c| !sorted.contains(c)).collect();
    let extra: Vec<_> = sorted.iter().filter(|c| !wanted.contains(c)).collect();
    assert!(missing.is_empty(), "kommandoer uten signatur i signatures.rs: {missing:?}");
    assert!(extra.is_empty(), "signaturer uten kommando i kontrakten: {extra:?}");
}

/// Teksten i grenen `"navn" => …` til neste gren, i alle kildefilene til setika-api (registeret
/// i `commands.rs` har samme form og hoppes over).
fn arm_of(command: &str, prefer: Option<&str>) -> Option<String> {
    fn walk(dir: &std::path::Path, out: &mut Vec<std::path::PathBuf>) {
        for entry in std::fs::read_dir(dir).expect("mappe").flatten() {
            let path = entry.path();
            if path.is_dir() {
                walk(&path, out);
            } else if path.extension().is_some_and(|e| e == "rs") {
                out.push(path);
            }
        }
    }
    let mut files = Vec::new();
    walk(&super::root().join("crates/setika-api/src"), &mut files);
    let needle = format!("\"{command}\" =>");
    // Filen structen står i, er modulen som tar imot kommandoen.
    files.sort_by_key(|path| {
        !prefer.is_some_and(|p| path.ends_with(p.trim_start_matches("setika-api/src/")))
    });
    for path in files {
        if path.ends_with("commands.rs") && path.parent().is_some_and(|p| p.ends_with("src")) {
            continue;
        }
        let text = std::fs::read_to_string(&path).expect("kilde");
        let Some(start) = text.find(&needle) else { continue };
        let rest = &text[start + needle.len()..];
        // Neste gren: en linje som begynner med et navn i anførselstegn og `=>`.
        let mut at = 0;
        let mut end = rest.len();
        for (index, line) in rest.lines().enumerate() {
            let t = line.trim_start();
            if index > 0 && (t.starts_with('"') && t.contains("\" =>") || t.starts_with("other =>"))
            {
                end = at;
                break;
            }
            at += line.len() + 1;
        }
        return Some(rest[..end].to_owned());
    }
    None
}

/// Grenen til kommandoen leser argumenter bare når tabellen har dem, og når den navngir structen
/// (`arguments::<T>` eller `: T = arguments`), er det den tabellen oppgir. Grener som sender
/// argumentene videre uten navn (`host.create(arguments(args)?)`), og kommandoer uten egen gren
/// (filkommandoene og utklippene), kan ikke sjekkes slik.
#[test]
fn the_declared_arguments_are_what_the_handler_reads() {
    let mut checked = 0;
    for s in SIGNATURES {
        let prefer = match s.args {
            Args::Rust(file, _) => Some(file),
            _ => None,
        };
        // Filkommandoene er funksjonspekere i `files.rs`, uten en gren å lese.
        if setika_api::rpc::FILE_COMMANDS.contains(&s.command) {
            continue;
        }
        let Some(arm) = arm_of(s.command, prefer) else { continue };
        let reads = arm.contains("arguments");
        if let Args::Rust(_, name) = s.args {
            assert!(reads, "{}: tabellen har argumenter, men grenen leser ingen", s.command);
            let named_here = arm.contains("arguments::<") || arm.contains("= arguments");
            if named_here {
                let ok = arm.contains(&format!("arguments::<{name}>"))
                    || arm.contains(&format!(": {name} = arguments"))
                    || arm.contains(&format!("{name} {{"))
                    || arm.contains(&format!("{name}>(args)"));
                assert!(ok, "{}: grenen leser en annen struct enn {name}", s.command);
            }
            checked += 1;
        } else if matches!(s.args, Args::None) {
            assert!(!reads, "{}: grenen leser argumenter, men tabellen har ingen", s.command);
            checked += 1;
        }
    }
    assert!(checked >= 120, "bare {checked} grener ble sjekket");
}
