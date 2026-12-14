//! Delt hjelper for testene i denne kassen: en tekstlinje blir en rad i CAS-loggen, som når
//! eleven skriver den. Det er den eneste veien inn, så testene bygger testdata slik.
//! Integrasjonstestene har samme hjelper i `tests/it/common.rs`.

use skolecas_geo::Sliders;

use crate::{CasMode, CasResult, InputResult, Session};

/// Skriv `text` som ny rad nederst i loggen; gir objektet raden laget (har raden ikke tegnet
/// noe, viser øyet det), eller feilen på raden.
pub(crate) fn eval(s: &mut Session, text: &str) -> InputResult {
    eval_with(s, text, Sliders::Reject)
}

/// Som [`eval`]; med `Sliders::Create` får navn som ikke er definert, glidere, slik knappen
/// «Lag glidere» på raden gjør.
pub(crate) fn eval_with(s: &mut Session, text: &str, sliders: Sliders) -> InputResult {
    let before: Vec<u64> = s.objects().iter().map(|o| o.id).collect();
    let at = s.cas_rows().len() + 1;
    let mut row = match s.cas_eval(at, text, CasMode::Exact) {
        CasResult::Ok { row } => *row,
        CasResult::Error { error, start, end } => return InputResult::Error { error, start, end },
    };
    if let Some(error) = row.error {
        return InputResult::Error { error, start: 0, end: text.encode_utf16().count() };
    }
    if row.object.is_none() || sliders == Sliders::Create {
        row = match s.cas_show_with(at, true, sliders) {
            CasResult::Ok { row } => *row,
            CasResult::Error { error, start, end } => {
                return InputResult::Error { error, start, end };
            }
        };
    }
    let now = s.objects();
    let made = now
        .iter()
        .find(|o| row.object == Some(o.id))
        .or_else(|| now.iter().rev().find(|o| !before.contains(&o.id)));
    match made {
        Some(object) => InputResult::Ok { object: Box::new(object.clone()) },
        None => panic!("{text}: raden laget ikke noe objekt: {row:?}"),
    }
}

/// Slett objektet ved å slette raden som viser det, med alt som bygger på det. `false` når
/// ingen rad viser objektet.
pub(crate) fn delete_object(s: &mut Session, id: u64) -> bool {
    let row = s.cas_rows().iter().find(|r| r.object == Some(id)).map(|r| r.row);
    row.is_some_and(|row| s.cas_delete(row))
}
