//! Under draing endres noen få objekter og rader av mange. `ui_snapshot` skal da bare bygge
//! dem på nytt: objektene huskes per objekt (`ObjectDtos`), starten på radene (`Starts`),
//! navnene per rad, og en uendret rad er den samme `Arc` som sist (E10). Debug-bygg sammenligner
//! hver hurtigvei med en full utregning; her sjekkes at hurtigveiene faktisk tas.

use super::cas_differential::compare;
use super::*;
use std::sync::Arc;

fn write(s: &mut Session, row: usize, text: &str) {
    match s.cas_eval(row, text, CasMode::Exact) {
        CasResult::Ok { .. } => {}
        CasResult::Error { error, .. } => panic!("{text}: {error:?}"),
    }
}

/// Mange rader som viser hvert sitt punkt uten navn i teksten: grafikken gir navnet, og raden
/// får det lagt på (`names::name_rows`).
fn many_points(count: usize) -> Session {
    let mut s = Session::new();
    for k in 0..count {
        write(&mut s, k + 1, &format!("({k}, 1)"));
    }
    s
}

/// Punktet rad `row` (fra 1) viser.
fn shown_by(s: &Session, row: usize) -> u64 {
    s.cas_rows()[row - 1].object.unwrap_or_else(|| panic!("rad {row} viser et punkt"))
}

/// Ett bilde i draingen: flytt punktet og hent det `ui_snapshot` henter.
fn frame(s: &mut Session, point: u64, x: f64) -> (Vec<Arc<ObjectDto>>, Vec<Arc<CasRowDto>>) {
    assert!(s.move_point(point, x, 2.0, 0.01, Some(7)));
    (s.shown_objects(), s.shared_cas_rows())
}

#[test]
fn dragging_a_point_in_the_middle_rebuilds_only_what_reads_it() {
    let mut s = many_points(24);
    s.shown_objects();
    s.cas_rows();
    let point = shown_by(&s, 12);
    // Første bilde: draingen begynner.
    let (_, rows_before) = frame(&mut s, point, 2.5);
    let starts = s.surface.row_memo.borrow().starts_built();
    crate::cas::names::NAME_WALKS.set(0);
    let (objects, rows) = frame(&mut s, point, 2.6);
    // Bare punktet er nytt.
    let rebuilt = s.surface.object_dtos.borrow().rebuilt;
    assert_eq!(rebuilt, 1, "{rebuilt} av {} objekter bygget på nytt", objects.len());
    // Starten på radene er den samme: navnene, slagene og foreldrene er ikke endret.
    assert_eq!(s.surface.row_memo.borrow().starts_built(), starts, "starten bygget på nytt");
    // Navngivingen fant kilden til raden midt i uten å gå gjennom radene over.
    assert_eq!(crate::cas::names::NAME_WALKS.get(), 0, "navngivingen gikk gjennom radene");
    // De andre radene er de samme som sist, så JSON-en deres kan gjenbrukes.
    let new: Vec<usize> = rows
        .iter()
        .zip(&rows_before)
        .enumerate()
        .filter(|(_, (now, was))| !Arc::ptr_eq(now, was))
        .map(|(i, _)| i + 1)
        .collect();
    assert_eq!(new.len(), 1, "rader som ikke er de samme som sist: {new:?}");
    compare(&s, &["dra punktet i rad 12".to_owned()]);
}
