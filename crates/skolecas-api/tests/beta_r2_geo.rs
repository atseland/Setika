//! Beta runde 2, gruppe R2-GEO: geometri i CAS-radene, slik appen kjører dem
//! (`docs/review/2026-12-13/beta/runde2/funn.md`).

use skolecas_api::{CasMode, CasResult, CasRowDto, Session};

/// Radene i en ny økt; svaret på siste rad.
fn last(rows: &[&str]) -> CasRowDto {
    let mut s = Session::new();
    let mut found = None;
    for (i, text) in rows.iter().enumerate() {
        found = Some(match s.cas_eval(i + 1, text, CasMode::Exact) {
            CasResult::Ok { row } => *row,
            CasResult::Error { error, .. } => panic!("{text}: {error:?}"),
        });
    }
    found.expect("minst én rad")
}

fn code(row: &CasRowDto) -> Option<String> {
    row.error.as_ref().map(|e| e.code.clone())
}

/// L3-G-4/L3-C-8: like grafer gir meldingen i CAS også, ikke kommandoen uregnet. L3-C-3: grafer
/// som bare er like etter omskriving, gir ingen punkter i avrundingsstøyen.
#[test]
fn equal_graphs_say_so_in_a_cas_row() {
    for (f, g) in [("x^2", "x^2"), ("2^x", "e^(x*ln(2))"), ("10^x", "e^(x*ln(10))")] {
        let row = last(&[&format!("f(x):={f}"), &format!("g(x):={g}"), "Skjæring(f,g)"]);
        assert_eq!(code(&row).as_deref(), Some("geo.sameGraphs"), "{f}, {g}: {:?}", row.output);
        assert!(row.owns.is_empty(), "{f}, {g}: {:?}", row.owns);
    }
}
