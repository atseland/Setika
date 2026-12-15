//! Delt hjelper for testene i denne kassen: en tekstlinje blir en rad i CAS-loggen, som når
//! eleven skriver den. Det er den eneste veien inn, så testene bygger testdata slik.
//! Integrasjonstestene har samme hjelper i `tests/it/common.rs`.

use skolecas_geo::Sliders;

use crate::{CasMode, CasResult, InputResult, Session};

/// En ny økt som viser ti gjeldende siffer (motorens egen visning), for tester der presisjonen
/// er poenget. Appens standard er tre desimaler (2026-12-15).
pub(crate) fn ten_digits() -> Session {
    let mut s = Session::new();
    let mut settings = s.settings();
    settings.rounding = crate::settings::FULL_ROUNDING;
    s.set_settings(settings);
    s
}

/// Skriv `text` som ny rad nederst i loggen; gir objektet raden laget (har raden ikke tegnet
/// noe, viser øyet det), eller feilen på raden.
pub(crate) fn eval(s: &mut Session, text: &str) -> InputResult {
    eval_with(s, text, Sliders::Reject)
}

/// Som [`eval`]; med `Sliders::Create` får navn som ikke er definert, felles glidere (`a := 1`
/// i rader før raden), slik eleven kan lage dem selv.
pub(crate) fn eval_with(s: &mut Session, text: &str, sliders: Sliders) -> InputResult {
    let len = s.cas_rows().len();
    let first = eval_once(s, text, sliders == Sliders::Create);
    // Glidere som eleven lager selv (`a := 1`, rader før raden): de er felles for alle rader.
    // «Lag glidere» på raden gir derimot glidere bare raden eier (G1, `row_sliders`).
    if sliders == Sliders::Create
        && let InputResult::Error { error, .. } = &first
        && error.code.starts_with("geo.undefinedName")
        && let Some(skolecas_expr::Param::List(names)) = error.params.get("names")
    {
        let names: Vec<String> = names
            .iter()
            .filter_map(|n| match n {
                skolecas_expr::Param::Text(t) => Some(t.clone()),
                _ => None,
            })
            .collect();
        if s.cas_rows().len() > len {
            s.cas_delete(len + 1);
        }
        for name in names {
            let next = s.cas_rows().len() + 1;
            s.cas_eval(next, &format!("{name} := 1"), CasMode::Exact);
            s.cas_show_with(next, true, Sliders::Reject);
        }
        return eval_once(s, text, sliders == Sliders::Create);
    }
    first
}

fn eval_once(s: &mut Session, text: &str, reshow: bool) -> InputResult {
    let before: Vec<u64> = s.objects().iter().map(|o| o.id).collect();
    let at = s.cas_rows().len() + 1;
    let row = match s.cas_eval(at, text, CasMode::Exact) {
        CasResult::Ok { row } => *row,
        CasResult::Error { error, start, end } => return InputResult::Error { error, start, end },
    };
    if let Some(error) = row.error {
        return InputResult::Error { error, start: 0, end: text.encode_utf16().count() };
    }
    // En rad som bare gir et tall eller en verdi, har ikke tegnet noe ennå: øyet viser den.
    let mut row = row;
    // En rad som alt er vist, vises på nytt med `Create` når `eval_with` fikk det valget; navn som
    // ikke er definert, er da alt gjort til felles glidere.
    if row.object.is_none() || reshow {
        let how = if row.object.is_some() { Sliders::Create } else { Sliders::Reject };
        row = match s.cas_show_with(at, true, how) {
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
