//! Det grensesnittet og skallet må vite om kommandoene og tegningen. Dette er den ene kilden:
//! `ui/src/generated/` skrives herfra (se `tests/contract`), og skallets motorkø leser listene
//! direkte.

pub use crate::guard::ENGINE_PANIC;
pub use crate::settings::{PYTHON_FONT_SIZES, PYTHON_SPLIT, THEMES, app_ids};

/// Om eksamensmodus kan startes. Det eneste flagget; grensesnittet får det i `ui/src/generated/`.
/// Eksamensmodus er bevisst avskrudd (brukerens beslutning 2026-12-07). Koden beholdes for et senere spor med SEB. Ikke slett, ikke slå på uten brukerens beslutning.
pub const EXAM_MODE_ENABLED: bool = false;

/// Visningene i planet.
pub const VIEW_IDS: [&str; 2] = ["graphics", "graphics2"];

/// Foran navnet på et verktøy brukeren har laget, i klikk og verktøyvalg: `custom:Navn`.
pub const CUSTOM_TOOL_PREFIX: &str = "custom:";

/// Valgene i menylinjen som grensesnittet utfører: filvalgene først, så resten, og «Om SkoleCAS»
/// sist.
pub const MENU_ACTIONS: [&str; 8] =
    ["new", "open", "save", "saveAs", "settings", "export", "print", "about"];

/// Navnene på de innebygde verktøyene.
pub fn tool_ids() -> Vec<&'static str> {
    crate::toolbox::ids()
}

// Kommandolistene leses fra registeret `crate::commands`, som også ruter kommandoene.
pub use crate::commands::{READ_COMMANDS, WRITE_COMMANDS};

/// Kommandoer som setter en absolutt verdi, så en nyere helt erstatter en eldre i samme
/// bevegelse.
pub const SUPERSEDABLE_COMMANDS: &[&str] =
    &["set_slider", "drag_slider", "move_point", "drag_object", "space_move_point", "move_slider"];

/// Lesekommandoer der en nyere for samme visning gjør en eldre i køen overflødig, når bare andre
/// lesinger står imellom: grensesnittet viser uansett bare det nyeste svaret.
pub const SUPERSEDABLE_READS: &[&str] = &["draw_list"];

/// Kommandoer skallet utfører selv; de går ikke til motoren.
pub const SHELL_COMMANDS: &[&str] = &["check_before_closing", "close_window"];

/// Skriftstørrelsen til punktnavn og gliderens tekst, i skjermpiksler.
pub const POINT_LABEL_PX: f64 = 21.0;
/// Lengden på sporet til en glider i grafikkfeltet, i skjermpiksler.
pub const SLIDER_PX: f64 = 140.0;
/// Radien til gliderknotten, i skjermpiksler.
pub const KNOB_PX: f64 = 7.0;
