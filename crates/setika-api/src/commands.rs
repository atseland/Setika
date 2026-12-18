//! Registeret over motorens kommandoer: hvert navn står her, og bare her, med tilgangsklasse og
//! hvilken modul som utfører det. `rpc::call` ruter etter eksakt navn mot tabellen (ingen
//! prefiks og ingen rekkefølge), og `contract::READ_COMMANDS`/`WRITE_COMMANDS` er de samme
//! linjene, så en kommando kan ikke være rutet uten å ha en tilgangsklasse, og omvendt.
//!
//! Et navn som ikke står her, gir `rpc.unknownCommand` uten å nå noen modul. En ny kommando føres
//! i riktig seksjon her og får en gren i modulens `rpc` (eller i `rpc::dispatch` for `Core`).
//! Kommandoer som skallet eller filkommandoene eier, står i `contract::SHELL_COMMANDS` og
//! `files::FILE_COMMANDS`.

/// Om kommandoen bare leser (og skallets kø kan hoppe over eldre kall) eller endrer dokumentet,
/// økten eller appens valg.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Access {
    /// Endrer ingenting.
    Read,
    /// Endrer noe og kan aldri byttes om.
    Write,
    /// Bare for testene (finnes ikke i grensesnittets kontrakt).
    Internal,
}

/// Modulen som utfører kommandoen.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Route {
    /// `rpc::dispatch`: økten, historikken og dokumentet.
    Core,
    A11y,
    Animate,
    Answers,
    Clipboard,
    Conic,
    CustomTools,
    Delivery,
    Fit,
    Flow,
    Help,
    LatexInput,
    Perspectives,
    Probability,
    Protocol,
    Python,
    Regression,
    Settings,
    Sheet,
    Snapshot,
    Space,
    Stats,
    Table,
    Tasks,
    Trace,
    VectorForm,
}

macro_rules! registry {
    (
        read { $($read:literal => $read_route:ident,)* }
        write { $($write:literal => $write_route:ident,)* }
        internal { $($internal:literal => $internal_route:ident,)* }
    ) => {
        /// Kommandoer som bare leser.
        pub const READ_COMMANDS: &[&str] = &[$($read),*];
        /// Kommandoer som endrer dokumentet, økten eller appens valg.
        pub const WRITE_COMMANDS: &[&str] = &[$($write),*];

        /// Tilgangsklassen og modulen til en kommando, eller `None` når navnet ikke finnes.
        /// Et duplisert navn her gir «unreachable pattern», som feiler bygget.
        pub fn lookup(name: &str) -> Option<(Access, Route)> {
            match name {
                $($read => Some((Access::Read, Route::$read_route)),)*
                $($write => Some((Access::Write, Route::$write_route)),)*
                $($internal => Some((Access::Internal, Route::$internal_route)),)*
                _ => None,
            }
        }

        /// Alle kommandoene i registeret med klasse og modul.
        #[cfg(test)]
        pub const ALL: &[(&str, Access, Route)] = &[
            $(($read, Access::Read, Route::$read_route),)*
            $(($write, Access::Write, Route::$write_route),)*
            $(($internal, Access::Internal, Route::$internal_route),)*
        ];
    };
}

registry! {
    read {
        "a11y_describe" => A11y,
        "a11y_row" => A11y,
        "a11y_speech" => A11y,
        "a11y_view" => A11y,
        "anim_objects" => Animate,
        "answer_figure" => Answers,
        "answer_image" => Answers,
        "answer_python_image" => Answers,
        "answer_scene" => Answers,
        "app_settings" => Settings,
        "calc_history" => Core,
        "cas_rows" => Core,
        "cas_substitution" => Flow,
        "customtool_candidates" => CustomTools,
        "customtool_list" => CustomTools,
        "delivery_view" => Delivery,
        "document_state" => Core,
        "draw_list" => Core,
        "exam_status" => Settings,
        "exam_summary" => Settings,
        "help_command" => Help,
        "help_command_at" => Help,
        "help_complete" => Help,
        "help_list" => Help,
        "input_to_latex" => LatexInput,
        "latex_to_input" => LatexInput,
        "number_fields" => Table,
        "object_props" => Settings,
        "perspectives" => Perspectives,
        "pick" => Core,
        "probability_compute" => Probability,
        "probability_nudge" => Probability,
        "probability_settings" => Probability,
        "probability_test" => Probability,
        "protocol" => Protocol,
        "python_code" => Python,
        "recent_files" => Core,
        "recoverable" => Core,
        "regression_datasets" => Regression,
        "regression_models" => Regression,
        "regression_overlay" => Regression,
        "render_svg" => Settings,
        "scene3" => Space,
        "sheet_address" => Sheet,
        "sheet_chart_figure" => Sheet,
        "sheet_chart_headers" => Sheet,
        "sheet_copy" => Sheet,
        "sheet_view" => Sheet,
        "stats_columns" => Flow,
        "stats_one" => Stats,
        "stats_regression" => Stats,
        "suggestions" => Core,
        "table_functions" => Table,
        "table_manual" => Table,
        "table_values" => Table,
        "task_list" => Tasks,
        "tool_preview" => Core,
        "trace_info" => Trace,
        "view_fit" => Fit,
        "ui_snapshot" => Snapshot,
        "view_state" => Settings,
    }
    write {
        "a11y_tool_pick" => A11y,
        "anim_cancel" => Animate,
        "anim_start" => Animate,
        "anim_step" => Animate,
        "answer_add_image" => Answers,
        "answer_attachments" => Answers,
        "answer_delete_image" => Answers,
        "answer_set" => Answers,
        "answer_set_figure" => Answers,
        "app_notices" => Core,
        "apply_suggestion" => Core,
        "calc_clear" => Core,
        "calc_restore" => Core,
        "calc_run" => Core,
        "cas_add_subtask" => Core,
        "cas_check" => Core,
        "cas_cycle" => Core,
        "cas_delete" => Core,
        "cas_eval" => Core,
        "cas_include" => Core,
        "cas_interpret" => Core,
        "cas_move_to_space" => Core,
        "cas_show" => Core,
        "cas_use_values" => Core,
        "conic_form" => Conic,
        "customtool_copy" => CustomTools,
        "customtool_create" => CustomTools,
        "customtool_delete" => CustomTools,
        "customtool_move" => CustomTools,
        "customtool_update" => CustomTools,
        "delivery_set_header" => Delivery,
        "delivery_set_log" => Delivery,
        "delivery_set_unanswered_hidden" => Delivery,
        "drag_object" => Core,
        "drag_slider" => Core,
        "duplicate_object" => Core,
        "end_gesture" => Core,
        "exam_end" => Settings,
        "exam_event" => Settings,
        "exam_log_seen" => Settings,
        "exam_start" => Settings,
        "help_example" => Help,
        "move_point" => Core,
        "move_slider" => Settings,
        "new_document" => Core,
        "nudge_point" => Flow,
        "perspective_delete" => Perspectives,
        "perspective_save" => Perspectives,
        "probability_post" => Probability,
        "probability_save" => Probability,
        "protocol_step" => Protocol,
        "python_delete" => Python,
        "python_move" => Python,
        "python_restore" => Python,
        "python_set_code" => Python,
        "python_set_run" => Python,
        "python_to_graphics" => Python,
        "recover" => Core,
        "redo" => Core,
        "refresh_pending" => Core,
        "regression_apply" => Regression,
        "regression_data_set" => Regression,
        "set_app_settings" => Settings,
        "set_settings" => Settings,
        "set_slider" => Core,
        "set_surface" => Core,
        "set_view_state" => Settings,
        "sheet_chart" => Sheet,
        "sheet_chart_to_graphics" => Sheet,
        "sheet_style" => Sheet,
        "sheet_bold" => Sheet,
        "sheet_clear" => Sheet,
        "sheet_comma_as_decimal" => Sheet,
        "sheet_clip" => Clipboard,
        "sheet_column_width" => Sheet,
        "sheet_copy_paste" => Sheet,
        "sheet_fill" => Sheet,
        "sheet_make_list" => Sheet,
        "sheet_paste" => Sheet,
        "sheet_paste_clip" => Clipboard,
        "sheet_set" => Sheet,
        "sheet_structure" => Sheet,
        "sheet_use_points" => Sheet,
        "space_fit" => Space,
        "space_move_point" => Space,
        "space_tool_click" => Space,
        "stats_to_graphics" => Stats,
        "sweep_slider" => Core,
        "table_manual_set" => Table,
        "task_add" => Tasks,
        "task_delete" => Tasks,
        "task_move" => Tasks,
        "task_rename" => Tasks,
        "task_restore" => Tasks,
        "task_select" => Tasks,
        "tool_cancel" => Core,
        "tool_click" => Core,
        "tool_value" => Core,
        "trace_clear" => Trace,
        "trace_keep" => Trace,
        "undo" => Core,
        "undo_at" => Flow,
        "update_object" => Core,
        "vector_form" => VectorForm,
    }
    internal {
        "autosave" => Core,
        "sheet_cell" => Sheet,
        "test_panic" => Core,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use std::collections::BTreeSet;

    fn unknown(command: &str) -> bool {
        let mut host = crate::Host::new(None);
        matches!(crate::rpc::call(&mut host, command, json!({})),
            Err(e) if e.code == "rpc.unknownCommand")
    }

    /// Hver kommando i registeret når en gren i modulen den peker på. Mangler grenen, eller peker
    /// registeret på feil modul, svarer modulen `rpc.unknownCommand`.
    #[test]
    fn every_registered_command_reaches_a_handler() {
        for (name, access, route) in ALL {
            // En panic med vilje (bare i debug), og ikke noe å kjøre uten argumenter.
            if *name == "test_panic" {
                continue;
            }
            assert!(!unknown(name), "{name} ({access:?}, {route:?}) når ingen gren i modulen");
        }
    }

    #[test]
    fn a_name_is_in_exactly_one_list_with_one_access_class() {
        let names: BTreeSet<&str> = ALL.iter().map(|(name, ..)| *name).collect();
        assert_eq!(names.len(), ALL.len(), "et navn står to ganger i registeret");
        for name in crate::contract::SHELL_COMMANDS
            .iter()
            .chain(crate::storage::files::FILE_COMMANDS.iter())
        {
            assert!(!names.contains(name), "{name} er både skall-/filkommando og motorkommando");
        }
        for (name, access, _) in ALL {
            let listed_as = (READ_COMMANDS.contains(name), WRITE_COMMANDS.contains(name));
            let expected = match access {
                Access::Read => (true, false),
                Access::Write => (false, true),
                Access::Internal => (false, false),
            };
            assert_eq!(listed_as, expected, "{name}: kontrakten og registeret er uenige");
        }
    }

    /// Navn som bare ligner på en kommando (samme prefiks), havner ikke i en modul.
    #[test]
    fn unregistered_names_are_unknown() {
        for name in ["", "sheet_nope", "stats_nope", "task_nope", "anim_nope", "help_nope", "nope"]
        {
            assert!(unknown(name), "{name} skulle vært ukjent");
            assert_eq!(lookup(name), None);
        }
    }
}
