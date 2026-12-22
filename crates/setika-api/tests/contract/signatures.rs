//! Hva hver kommando tar inn og svarer: kilden til `ui/src/generated/commands.ts`, der `call` i
//! `transport.ts` henter typene sine.
//!
//! Argumentene er structen handleren leser (`arguments::<T>`), oppgitt som kildefil og navn, og
//! generatoren skriver feltene ut. Svaret er typen i `reply(…)` (eller det handleren returnerer):
//! en Rust-type fra listen over typer i `main.rs`, eller `ts:` foran TypeScript når Rust bare
//! bygger en `json!` eller et tomt objekt. Testene under krever at tabellen dekker nøyaktig
//! kommandolistene i kontrakten, og at structen står i grenen til kommandoen i modulen sin.
//! Svaret sjekkes ved bygging: grenen skriver typen (`reply::<CasResult>(…)`), og filkommandoene
//! har den i raden sin i `FILES` (`file!("save", Writes, save => Done)`), så kompilatoren krever at
//! handleren svarer med den. Testen krever at typen der er typen tabellen oppgir.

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
    sig("pick", of(RPC, "At"), "Option<PickDto>"),
    sig("probability_compute", of(PROBABILITY_RS, "Compute"), "Computed"),
    sig("probability_nudge", of(PROBABILITY_RS, "Nudge"), "Option<Settings>"),
    sig("probability_save", of(PROBABILITY_RS, "Save"), "bool"),
    sig("probability_settings", Args::None, "Panel"),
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
    sig("sheet_chart_gallery", of(SHEET_RS, "Range"), "ChartGallery"),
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
    sig("stats_pairs", of(FLOW_STATS, "Range"), "StatsReply<Vec<[f64; 2]>>"),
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
    arm_in(command, prefer).map(|(_, arm)| arm)
}

/// Som [`arm_of`], med filen grenen står i.
fn arm_in(command: &str, prefer: Option<&str>) -> Option<(std::path::PathBuf, String)> {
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
        return Some((path, rest[..end].to_owned()));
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

/// Kommandoene som ikke har en gren i setika-api, med grunnen.
const UNCHECKED_REPLIES: &[(&str, &str)] = &[
    ("check_before_closing", "skallet svarer (src-tauri, setika-web og e2e-serveren)"),
    ("close_window", "skallet svarer (src-tauri, setika-web og e2e-serveren)"),
];

/// Kommandoer der hele funksjonen er grenen: ruten kaller den uten å se på navnet.
const WHOLE_FUNCTIONS: &[(&str, &str, &str)] =
    &[("ui_snapshot", "setika-api/src/snapshot.rs", "pub(crate) fn rpc(")];

/// Svartypen i Rust for et svar som bare er skrevet i TypeScript.
const TS_REPLIES: &[(&str, &str)] = &[("ts:Record<string, never>", "Empty")];

/// Typene i `reply::<T>(` i `text`.
fn replied_types(text: &str) -> Vec<String> {
    let mut found = Vec::new();
    let mut rest = text;
    while let Some(start) = rest.find("reply::<") {
        let after = &rest[start + "reply::<".len()..];
        let mut depth = 1;
        let end = after
            .char_indices()
            .find(|(_, c)| {
                match c {
                    '<' => depth += 1,
                    '>' => depth -= 1,
                    _ => {}
                }
                depth == 0
            })
            .map(|(i, _)| i)
            .expect("lukket <>");
        found.push(after[..end].split_whitespace().collect::<String>());
        rest = &after[end..];
    }
    found
}

/// Filen og raden i `FILES` (`storage/files.rs`) for en filkommando, og typen etter `=>`.
fn file_row(command: &str) -> (std::path::PathBuf, String) {
    let path = super::root().join("crates/setika-api/src/storage/files.rs");
    let text = std::fs::read_to_string(&path).expect("files.rs");
    let needle = format!("file!(\"{command}\",");
    let start = text.find(&needle).unwrap_or_else(|| panic!("{command}: ingen rad i FILES"));
    let row = &text[start..start + text[start..].find("),").expect("slutten på raden")];
    let reply = row.rsplit("=>").next().expect("=> type").split_whitespace().collect();
    (path, reply)
}

/// Navnene `file` importerer, med stien foran (`use dto::{Panel, Settings}` gir `["dto"]`
/// for `Panel`).
fn imports(file: &std::path::Path) -> Vec<(Vec<String>, String)> {
    fn walk(tree: &syn::UseTree, path: &mut Vec<String>, out: &mut Vec<(Vec<String>, String)>) {
        match tree {
            syn::UseTree::Path(p) => {
                path.push(p.ident.to_string());
                walk(&p.tree, path, out);
                path.pop();
            }
            syn::UseTree::Name(n) => out.push((path.clone(), n.ident.to_string())),
            syn::UseTree::Rename(r) => out.push((path.clone(), r.rename.to_string())),
            syn::UseTree::Group(g) => g.items.iter().for_each(|t| walk(t, path, out)),
            syn::UseTree::Glob(_) => {}
        }
    }
    let text = std::fs::read_to_string(file).expect("kilde");
    let parsed = syn::parse_file(&text).expect("rust");
    let mut out = Vec::new();
    for item in &parsed.items {
        if let syn::Item::Use(u) = item {
            walk(&u.tree, &mut Vec::new(), &mut out);
        }
    }
    out
}

/// Definerer `file` en type med navnet `name` selv?
fn defines(file: &std::path::Path, name: &str) -> bool {
    let text = std::fs::read_to_string(file).expect("kilde");
    let parsed = syn::parse_file(&text).expect("rust");
    let mut items = Vec::new();
    crate::typescript::flatten(parsed.items, &mut items);
    items.iter().any(|item| match item {
        syn::Item::Struct(s) => s.ident == name,
        syn::Item::Enum(e) => e.ident == name,
        syn::Item::Type(t) => t.ident == name,
        _ => false,
    })
}

/// Hvor mange kildefiler i `crates/*/src` som definerer hvert typenavn.
fn definers(crates: &std::path::Path) -> std::collections::HashMap<String, usize> {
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
    for krate in std::fs::read_dir(crates).expect("crates").flatten() {
        let src = krate.path().join("src");
        if src.is_dir() {
            walk(&src, &mut files);
        }
    }
    let mut count = std::collections::HashMap::new();
    for file in files {
        let text = std::fs::read_to_string(&file).expect("kilde");
        let parsed = syn::parse_file(&text).expect("rust");
        let mut items = Vec::new();
        crate::typescript::flatten(parsed.items, &mut items);
        let mut names: Vec<String> = items
            .iter()
            .filter_map(|item| match item {
                syn::Item::Struct(s) => Some(s.ident.to_string()),
                syn::Item::Enum(e) => Some(e.ident.to_string()),
                syn::Item::Type(t) => Some(t.ident.to_string()),
                _ => None,
            })
            .collect();
        names.sort_unstable();
        names.dedup();
        for name in names {
            *count.entry(name).or_insert(0) += 1;
        }
    }
    count
}

/// Modulnavnet til en kildefil: `probability/dto.rs` er `dto`, `sheet/mod.rs` er `sheet`.
fn module_of(file: &str) -> &str {
    let mut parts = file.trim_end_matches(".rs").rsplit('/');
    match parts.next() {
        Some("mod" | "lib") => parts.next().unwrap_or(""),
        Some(name) => name,
        None => "",
    }
}

/// Typen grenen (eller raden i `FILES`) svarer med, er typen tabellen oppgir, og navnene i den er
/// typene listen i `main.rs` peker på. Kompilatoren har alt sjekket at handleren svarer med typen
/// i grenen; et navn som finnes flere steder (`Settings`, `Panel`, `Snapshot`), må handleren ha
/// fra filen listen oppgir: definert der, eller importert fra modulen med det navnet.
#[test]
fn the_declared_reply_is_what_the_handler_sends() {
    let crates = super::root().join("crates");
    let definers = definers(&crates);
    let mut checked = 0;
    for s in SIGNATURES {
        if UNCHECKED_REPLIES.iter().any(|(c, _)| *c == s.command) {
            continue;
        }
        let wanted = TS_REPLIES
            .iter()
            .find(|(ts, _)| *ts == s.reply)
            .map_or(s.reply, |(_, rust)| rust)
            .split_whitespace()
            .collect::<String>();
        assert!(!wanted.starts_with("ts:"), "{}: {} har ingen Rust-type", s.command, s.reply);
        let (file, sent) = if setika_api::rpc::FILE_COMMANDS.contains(&s.command) {
            let (file, reply) = file_row(s.command);
            (file, vec![reply])
        } else if let Some((_, file, start)) = WHOLE_FUNCTIONS.iter().find(|w| w.0 == s.command) {
            let path = crates.join(file);
            let text = std::fs::read_to_string(&path).expect("kilde");
            let from = text.find(start).expect("funksjonen");
            let body = &text[from..from + text[from..].find("\n}\n").expect("slutten")];
            (path, replied_types(body))
        } else {
            let prefer = match s.args {
                Args::Rust(file, _) => Some(file),
                _ => None,
            };
            let (file, arm) = arm_in(s.command, prefer)
                .unwrap_or_else(|| panic!("{}: fant ingen gren i setika-api", s.command));
            let bare = arm.matches("reply(").count() + arm.matches("json!(").count();
            assert_eq!(bare, 0, "{}: grenen svarer uten typen (`reply::<T>(…)`)", s.command);
            (file, replied_types(&arm))
        };
        assert!(!sent.is_empty(), "{}: grenen svarer ikke med `reply::<T>(…)`", s.command);
        for ty in &sent {
            assert_eq!(
                ty, &wanted,
                "{}: handleren svarer med {ty}, tabellen sier {wanted}",
                s.command
            );
        }
        let here =
            file.strip_prefix(&crates).expect("under crates/").to_string_lossy().into_owned();
        let names = wanted.split(|c: char| !c.is_alphanumeric() && c != '_');
        for name in names.filter(|n| !n.is_empty()) {
            let Some(entry) = super::TYPES.iter().find(|e| e.rust == name) else { continue };
            if entry.file == here || definers.get(name).copied().unwrap_or(0) < 2 {
                continue;
            }
            let module = module_of(entry.file);
            let imported = imports(&file)
                .into_iter()
                .any(|(path, n)| n == name && path.last().is_some_and(|m| m == module));
            assert!(
                imported && !defines(&file, name),
                "{}: {name} finnes flere steder, og {here} har den ikke fra {}",
                s.command,
                entry.file
            );
        }
        checked += 1;
    }
    assert!(checked + UNCHECKED_REPLIES.len() == SIGNATURES.len(), "bare {checked} sjekket");
}
