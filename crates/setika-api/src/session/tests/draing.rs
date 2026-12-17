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

/// Grafikken er panorert: søkeutsnittet er nytt. Radene ser det bare gjennom objektene som leter
/// i det, så de andre radene regnes ikke ut på nytt. Før ble alt regnet ut, ca. 300 ms i den
/// store fila ved første dra etter åpning og etter hver panorering (E10).
#[test]
fn a_new_search_view_keeps_rows_that_do_not_search() {
    let mut s = many_points(24);
    let before = s.shared_cas_rows();
    pan(&mut s, 500.0);
    let rows = s.shared_cas_rows();
    let new: Vec<usize> = rows
        .iter()
        .zip(&before)
        .enumerate()
        .filter(|(_, (now, was))| !Arc::ptr_eq(now, was))
        .map(|(i, _)| i + 1)
        .collect();
    assert!(new.is_empty(), "rader regnet ut på nytt med nytt utsnitt: {new:?}");
    compare(&s, &["panorer".to_owned()]);
}

/// Rader som eier punkter funnet i utsnittet, og rader som leser dem (`x(A)`), får det nye
/// utsnittet med seg, også uten annen endring: radene er de samme som en full utregning gir, også
/// når et punkt er dratt etterpå.
#[test]
fn rows_that_search_follow_the_search_view() {
    let mut s = Session::new();
    for (row, text) in
        ["f(x) := sin(x)", "A := Nullpunkt(f)", "Ekstremalpunkt(f)", "x(A)", "(1, 2)"]
            .iter()
            .enumerate()
    {
        write(&mut s, row + 1, text);
    }
    let point = shown_by(&s, 5);
    let at_home = s.shared_cas_rows();
    pan(&mut s, 500.0);
    let rows = s.shared_cas_rows();
    compare(&s, &["panorer til x = 500".to_owned()]);
    let json = |rows: &[Arc<CasRowDto>]| {
        rows.iter().map(|r| serde_json::to_string(&**r).unwrap_or_default()).collect::<Vec<_>>()
    };
    assert_ne!(
        json(&rows),
        json(&at_home),
        "radene er de samme i det nye utsnittet; testen prøver ikke det den skal"
    );
    frame(&mut s, point, 3.0);
    compare(&s, &["panorer, så dra".to_owned()]);
    pan(&mut s, -500.0);
    frame(&mut s, point, 3.1);
    compare(&s, &["panorer tilbake, så dra".to_owned()]);
}

/// Panorer grafikken så utsnittet begynner ved `x`, slik `set_view_state` gjør.
fn pan(s: &mut Session, x: f64) {
    let view = &mut s.frame.views.graphics.viewport;
    view.xmax = x + (view.xmax - view.xmin);
    view.xmin = x;
    s.sync_search_view();
}

/// Et dratt punkt på et objekt får ny parameter i raden (`PunktPå(c, 0.35)`, E111). Raden regnes
/// ut på nytt, men starten på radgjennomgangen er den samme: kallet har like mange argumenter.
#[test]
fn dragging_a_point_on_an_object_keeps_the_start() {
    let mut s = many_points(12);
    write(&mut s, 13, "c: x^2 + y^2 = 4");
    write(&mut s, 14, "W := PunktPå(c, 0.3)");
    for k in 15..24 {
        write(&mut s, k, &format!("({k}, 1)"));
    }
    let point = s.construction().find("W").expect("W").0;
    let input = |s: &Session| s.cas_rows()[13].input.clone();
    let before = input(&s);
    frame(&mut s, point, 0.5);
    let starts = s.surface.row_memo.borrow().starts_built();
    let (_, rows_before) = frame(&mut s, point, 1.0);
    assert_ne!(input(&s), before, "raden fikk ikke ny parameter; testen prøver ikke det den skal");
    let (_, rows) = frame(&mut s, point, 1.5);
    assert_eq!(s.surface.row_memo.borrow().starts_built(), starts, "starten bygget på nytt");
    let new = rows.iter().zip(&rows_before).filter(|(now, was)| !Arc::ptr_eq(now, was)).count();
    assert!(new <= 2, "{new} rader regnet ut på nytt");
    compare(&s, &["dra punktet på sirkelen".to_owned()]);
}
