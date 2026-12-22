//! Beta runde 2, gruppe R2-GEO: geometri i CAS-radene, slik appen kjører dem
//! (`e6019582:docs/review/2026-12-13/beta/runde2/funn.md`).

use setika_api::{CasMode, CasResult, CasRowDto, Session};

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

fn answer(row: &CasRowDto) -> String {
    row.output.as_ref().map(|o| o.text.clone()).unwrap_or_else(|| panic!("{:?}", row.error))
}

/// L3-C-5/L3-G-3: en mangekant avsluttet med første hjørne har areal.
#[test]
fn a_polygon_closed_with_its_first_corner_has_an_area() {
    assert_eq!(answer(&last(&["Areal(Mangekant((0,0),(4,0),(4,3),(0,0)))"])), "6");
    let row = last(&["p:=Mangekant((0,0),(2,0),(2,2),(0,2),(0,0))", "Areal(p)"]);
    assert_eq!(answer(&row), "4");
}

/// L3-G-2: et hjørne skrevet som regnestykke omgår ikke kontrollen av kryssende mangekanter.
#[test]
fn computed_corners_are_checked_for_crossings() {
    for corner in [
        "(4,3)",
        "(2,1)+[2,2]",
        "(0,0)+2*[2,1.5]",
        "(0,0)+[2,1.5]*2",
        "(0,0)+[8,6]/2",
        "(0,0)-[-4,-3]",
    ] {
        let text = format!("Areal(Mangekant((0,0),{corner},(0,3),(1,0)))");
        assert_eq!(code(&last(&[&text])).as_deref(), Some("geo.polygonCrosses"), "{text}");
    }
    // Det samme hjørnet i en enkel mangekant gir arealet.
    assert_eq!(answer(&last(&["Areal(Mangekant((0,0),(1,0),(2,1)+[2,2],(0,3)))"])), "15/2");
}
