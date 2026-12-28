//! Under draing endres noen få objekter og rader av mange. `ui_snapshot` skal da bare bygge
//! dem på nytt: objektene huskes per objekt (`ObjectDtos`), navnene per rad, og en uendret rad er den samme `Arc` som sist (E10). Debug-bygg sammenligner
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
    crate::cas::names::NAME_WALKS.set(0);
    let (objects, rows) = frame(&mut s, point, 2.6);
    // Bare punktet er nytt.
    let rebuilt = s.surface.object_dtos.borrow().rebuilt;
    assert_eq!(rebuilt, 1, "{rebuilt} av {} objekter bygget på nytt", objects.len());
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

/// D374: en rad med `≈` lagt inn i svaret (`a := 1.23456`, `sqrt(2)` som punkt) er den samme `Arc`
/// som sist når et annet punkt dras, så JSON-en gjenbrukes også for den.
#[test]
fn rows_with_approx_in_the_answer_are_kept_while_dragging() {
    let mut s = many_points(6);
    write(&mut s, 7, "a := 1.23456");
    write(&mut s, 8, "(1, sqrt(2))");
    write(&mut s, 9, "Skjæring(x^2 + y^2 = 4, y = x)");
    assert!(s.cas_rows()[6].output.as_ref().unwrap().text.contains(" ≈ "));
    let point = shown_by(&s, 3);
    let (_, rows_before) = frame(&mut s, point, 2.5);
    let (_, rows) = frame(&mut s, point, 2.6);
    let new: Vec<usize> = rows
        .iter()
        .zip(&rows_before)
        .enumerate()
        .filter(|(_, (now, was))| !Arc::ptr_eq(now, was))
        .map(|(i, _)| i + 1)
        .collect();
    assert_eq!(new, [3], "rader som ikke er de samme som sist");
    compare(&s, &["dra punktet i rad 3".to_owned()]);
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
/// ut på nytt, men ikke radene som ikke leser punktet.
#[test]
fn dragging_a_point_on_an_object_recomputes_few_rows() {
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
    let (_, rows_before) = frame(&mut s, point, 1.0);
    assert_ne!(input(&s), before, "raden fikk ikke ny parameter; testen prøver ikke det den skal");
    let (_, rows) = frame(&mut s, point, 1.5);
    let new = rows.iter().zip(&rows_before).filter(|(now, was)| !Arc::ptr_eq(now, was)).count();
    assert!(new <= 2, "{new} rader regnet ut på nytt");
    compare(&s, &["dra punktet på sirkelen".to_owned()]);
}

/// Objektene `ui_snapshot` får fra bufferen, mot en full bygging med tom buffer (det release-bygget
/// gir, uten debug-sjekken).
fn same_as_full_build(s: &Session, after: &str) {
    let json = |objects: Vec<Arc<ObjectDto>>| {
        objects.iter().map(|o| serde_json::to_string(&**o).unwrap_or_default()).collect::<Vec<_>>()
    };
    let buffered = json(s.shown_objects());
    let kept = std::mem::take(&mut *s.surface.object_dtos.borrow_mut());
    let full = json(s.shown_objects());
    *s.surface.object_dtos.borrow_mut() = kept;
    assert_eq!(buffered, full, "objektene fra bufferen er ikke en full bygging etter {after}");
}

fn object(s: &mut Session, text: &str) -> u64 {
    match eval(s, text) {
        InputResult::Ok { object } => object.id,
        other => panic!("{text}: {other:?}"),
    }
}

/// Et objekt som bygger på et objekt som leser celler, bygges også på nytt når cellen endres:
/// cellen er ingen forelder, men `g` leser `f` (D1).
#[test]
fn what_builds_on_a_cell_reader_follows_the_cell() {
    let mut s = Session::new();
    s.sheet_set("A1", "1").expect("celle");
    object(&mut s, "f(x) = A1*x");
    object(&mut s, "g(x) = 1/f(x)");
    object(&mut s, "P = (1, f(1))");
    s.shown_objects();
    s.sheet_set("A1", "0").expect("celle");
    same_as_full_build(&s, "A1 = 0");
    s.sheet_set("A1", "2").expect("celle");
    same_as_full_build(&s, "A1 = 2");
}

/// En utsatt utregning som blir ferdig med samme svar, endrer ikke objektet, men det venter ikke
/// lenger (D2).
#[test]
fn a_deferred_answer_that_arrives_unchanged_is_no_longer_pending() {
    let mut s = Session::new();
    s.set_defer_policy(Some(DeferPolicy { budget: std::time::Duration::ZERO }));
    let a = object(&mut s, "a = 1");
    let g = object(&mut s, "g = Deriver(x^3 + 7*a; x)");
    object(&mut s, "h(x) = g(x) + 1");
    s.shown_objects();
    assert!(s.set_slider(a, 2.0, Some(7)));
    let held = s.shown_objects();
    let pending = held.iter().find(|o| o.id == g).expect("g");
    assert!(pending.pending, "g venter ikke; testen prøver ikke det den skal");
    assert!(s.release_gesture(Some(7)));
    same_as_full_build(&s, "slipp");
}

/// Under draing av et punkt og med en glider brukes starten på radgjennomgangen om igjen (#5),
/// og radene som leser det som dras, regnes likevel ut på nytt: direkte, gjennom en annen rad
/// (`$n`), gjennom et objekt som bygger på punktet og gjennom en funksjon.
#[test]
fn rows_that_read_what_is_dragged_follow_it() {
    let mut s = Session::new();
    // Glideren får rad 1.
    let k = object(&mut s, "k = 2");
    for (row, text) in [
        "A = (1, 1)",
        "x(A) + 2",
        "$3 * 10",
        "B = Midtpunkt(A, (3, 4))",
        "x(B)",
        "f(x) := x(A) x",
        "f(3)",
        "g(x) := k x",
        "g(2)",
        "(5, 5)",
    ]
    .into_iter()
    .enumerate()
    {
        write(&mut s, row + 2, text);
    }
    let point = s.construction().find("A").expect("A").0;
    let answers = |s: &Session| {
        s.cas_rows()
            .iter()
            .map(|r| r.output.as_ref().map(|o| o.text.clone()).unwrap_or_default())
            .collect::<Vec<_>>()
    };
    let starts = |s: &Session| s.surface.row_memo.borrow().same_starts;
    s.shown_objects();
    frame(&mut s, point, 4.0);
    let before = starts(&s);
    frame(&mut s, point, 5.0);
    assert!(
        starts(&s) > before,
        "starten ble ikke brukt om igjen; testen prøver ikke det den skal"
    );
    assert_eq!(answers(&s)[2..8], ["7", "70", "(4, 3)", "4", "f(x) = 5*x", "15"].map(String::from));
    compare(&s, &["dra A".to_owned()]);
    assert!(s.release_gesture(Some(7)));
    assert!(s.set_slider(k, 2.5, Some(8)));
    s.shared_cas_rows();
    let before = starts(&s);
    assert!(s.set_slider(k, 3.0, Some(8)));
    s.shared_cas_rows();
    assert!(starts(&s) > before, "starten ble ikke brukt om igjen med glideren");
    assert_eq!(answers(&s)[9], "6");
    compare(&s, &["glider k".to_owned()]);
}

/// Et svar under draing går mellom eksakt og avrundet (avstanden er 2.5 for (1.5, 2) og ≈ 2.625 for
/// (1.7, 2)). Bare radene som leser den, regnes ut på nytt, både gjennom navnet, en funksjon og
/// `$n`; de andre radene beholdes.
#[test]
fn an_answer_that_turns_rounded_only_redoes_its_readers() {
    let mut s = Session::new();
    for (row, text) in [
        "A = (4, 1)",
        "d := Avstand(A, (0, 0))",
        "$2 + 1",
        "d / 3",
        "g(x) := d x",
        "g(2)",
        "(5, 5)",
        "Løs(x^2 = 3)",
        "sqrt(2) + 1",
        "2 / 7",
    ]
    .into_iter()
    .enumerate()
    {
        write(&mut s, row + 1, text);
    }
    let point = s.construction().find("A").expect("A").0;
    s.shown_objects();
    frame(&mut s, point, 1.0);
    let mut forms = std::collections::BTreeSet::new();
    for x in [1.5, 1.7, 1.5, 0.3, 4.0, 1.5] {
        frame(&mut s, point, x);
        let redone = s.surface.row_memo.borrow().redone;
        assert!(redone <= 6, "x = {x}: {redone} rader regnet ut på nytt");
        forms.insert(s.cas_rows()[1].form.as_ref().is_some_and(|f| f.approximate));
        compare(&s, &[format!("dra A til {x}")]);
    }
    assert_eq!(forms.len(), 2, "svaret skiftet aldri form: {forms:?}");
}

/// #149: en kommando under en «Lag glidere»-rad (`Ekstremalpunkt(f)`) regnes én gang per dragning
/// med glidertallene; det symbolske kallet regnes ikke på nytt.
#[test]
fn a_command_below_a_slider_row_is_computed_once_per_drag() {
    let mut s = Session::new();
    write(&mut s, 1, "f(x) := a x^2 + k x");
    assert!(matches!(s.cas_show_with(1, true, Sliders::Create), CasResult::Ok { .. }));
    let a = s.cas_rows()[0].row_sliders.iter().find(|r| r.name == "a").unwrap().id;
    let drag = |s: &mut Session, value: f64| {
        let before = s.cas().computed();
        assert!(s.set_slider(a, value, Some(3)));
        let _ = s.cas_rows();
        s.cas().computed() - before
    };
    drag(&mut s, 2.0);
    let alone = drag(&mut s, 3.0);
    for (row, text) in [(2, "Ekstremalpunkt(f)"), (3, "Integral(f(x); 0, 1)")] {
        write(&mut s, row, text);
    }
    drag(&mut s, 4.0);
    assert_eq!(drag(&mut s, -1.0), alone + 2);
    assert_eq!(s.cas_rows()[2].output.as_ref().map(|o| o.text.as_str()), Some("1/6"));
}

/// #174: `N = Nullpunkt(f)` binder N til nullpunktet motoren fant, ikke til utsnittet: etter en
/// panorering er radene de samme som en full utregning gir, og `N` er det samme punktet.
#[test]
fn a_named_root_is_the_same_point_in_another_view() {
    let mut s = Session::new();
    for (row, text) in
        ["f(x) := (x - 20)(x + 1)", "N = Nullpunkt(f)", "N", "x(N)"].iter().enumerate()
    {
        write(&mut s, row + 1, text);
    }
    let text = |s: &Session, row: usize| s.cas_rows()[row].output.clone().map(|o| o.text);
    assert_eq!(text(&s, 2).as_deref(), Some("(-1, 0)"));
    pan(&mut s, 500.0);
    compare(&s, &["panorer til x = 500".to_owned()]);
    assert_eq!(text(&s, 2).as_deref(), Some("(-1, 0)"));
    assert_eq!(text(&s, 3).as_deref(), Some("-1"));
}

/// #174 R3: `P = Nullpunkt(g, 2)` for en periodisk funksjon er punktet nr. 2 i utsnittet. Raden
/// og `P` under følger det når utsnittet flyttes, og er de samme som en ny utregning.
#[test]
fn a_numbered_root_follows_the_view_in_the_row_and_below() {
    let mut s = Session::new();
    for (row, text) in ["g(x) := sin(x)", "P = Nullpunkt(g, 2)", "P"].iter().enumerate() {
        write(&mut s, row + 1, text);
    }
    let text = |s: &Session, row: usize| s.cas_rows()[row].output.clone().map(|o| o.text);
    let first = text(&s, 2);
    assert_eq!(text(&s, 1).map(|t| t.replace("P ≈ ", "")), first);
    pan(&mut s, 500.0);
    compare(&s, &["panorer til x = 500".to_owned()]);
    assert_ne!(text(&s, 2), first, "utsnittet er flyttet");
    assert_eq!(text(&s, 1).map(|t| t.replace("P ≈ ", "")), text(&s, 2));
}
