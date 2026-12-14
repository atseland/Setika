//! CAS-rader som bruker navn fra figuren, sier det under svaret. Objekter uten rad finnes bare når
//! Python har sendt dem til grafikken («Send til grafikk»); alt skrevet i CAS er rader og regnes
//! ikke som figuren. Testene bruker derfor punktlister fra Python som figurens navn.

use crate::common::{answer, make, mark, row};
use skolecas_api::{
    CasMode, CasResult, CasRowDto, PythonSeries, PythonSeriesDto, SeriesKind, Session,
};

fn eval(s: &mut Session, line: usize, text: &str, mode: CasMode) -> CasRowDto {
    row(s.cas_eval(line, text, mode))
}

#[test]
fn local_definitions_and_rows_without_names_have_no_mark() {
    let mut s = Session::new();
    make(&mut s, "a = 2");
    let base = s.cas_rows().len();
    let local = eval(&mut s, base + 1, "b := 3", CasMode::Exact);
    assert_eq!(mark(&local), None);
    let uses_local = eval(&mut s, base + 2, "b + 1", CasMode::Exact);
    assert_eq!((answer(&uses_local).as_str(), mark(&uses_local)), ("4", None));
    assert_eq!(mark(&eval(&mut s, base + 3, "1 + 1", CasMode::Exact)), None);
    // Et lokalt navn skygger for figuren.
    let shadowed = eval(&mut s, base + 4, "a := 7", CasMode::Exact);
    assert_eq!(mark(&shadowed), None);
    assert_eq!(mark(&eval(&mut s, base + 5, "a + 1", CasMode::Exact)), None);
}

#[test]
fn objects_a_row_has_shown_itself_are_not_figure_names() {
    let mut s = Session::new();
    eval(&mut s, 1, "x^2", CasMode::Keep);
    assert!(matches!(s.cas_show(1, true), CasResult::Ok { .. }));
    let name = s.objects()[0].name.clone().unwrap();
    let uses = eval(&mut s, 2, &format!("{name}(3)"), CasMode::Exact);
    assert_eq!(answer(&uses), "9");
    assert_eq!(mark(&uses), None);
}

/// Sender en punktliste med navnet `name` fra Python til grafikken: et objekt uten rad.
fn send(s: &mut Session, name: &str, count: usize) {
    let points = (0..count).map(|i| Some([i as f64, 2.0 * i as f64])).collect();
    let series = vec![PythonSeriesDto { name: name.to_owned(), kind: SeriesKind::Points, points }];
    s.python_to_graphics(PythonSeries { series, view: None }).expect("sendt");
}

#[test]
fn a_row_written_first_is_marked_once_the_figure_defines_its_names() {
    let mut s = Session::new();
    let before = eval(&mut s, 1, "Antall(xs) + 1", CasMode::Exact);
    assert_eq!(mark(&before), None);
    send(&mut s, "xs", 2);
    let after = &s.cas_rows()[0];
    assert_eq!(answer(after), "3");
    assert_eq!(mark(after).as_deref(), Some("Fra figuren: xs"));
}

#[test]
fn the_mark_follows_the_figure() {
    let mut s = Session::new();
    send(&mut s, "xs", 2);
    let first = eval(&mut s, 1, "Antall(xs) + 1", CasMode::Exact);
    assert_eq!((answer(&first).as_str(), mark(&first).as_deref()), ("3", Some("Fra figuren: xs")));
    send(&mut s, "xs", 4);
    let moved = &s.cas_rows()[0];
    assert_eq!((answer(moved).as_str(), mark(moved).as_deref()), ("5", Some("Fra figuren: xs")));
}

#[test]
fn solve_gets_both_the_note_and_the_mark() {
    let mut s = Session::new();
    send(&mut s, "xs", 2);
    let solved = eval(&mut s, 1, "x^2 + Antall(xs) = 0", CasMode::Solve);
    assert_eq!(answer(&solved), "{}");
    assert!(solved.note.is_some(), "tom løsningsmengde forklares");
    assert_eq!(mark(&solved).as_deref(), Some("Fra figuren: xs"));
}

#[test]
fn references_inherit_the_mark_and_local_names_carry_it() {
    let mut s = Session::new();
    send(&mut s, "xs", 2);
    let first = eval(&mut s, 1, "Antall(xs) + 1", CasMode::Exact);
    let second = eval(&mut s, 2, "$1 * 10", CasMode::Exact);
    assert_eq!(answer(&second), "30");
    assert_eq!(mark(&first), mark(&second));
    // En lokal definisjon bygget på figuren bærer merket videre.
    let local = eval(&mut s, 3, "k := Antall(xs) + 1", CasMode::Exact);
    assert_eq!(mark(&local).as_deref(), Some("Fra figuren: xs"));
    let used = eval(&mut s, 4, "k^2", CasMode::Exact);
    assert_eq!(answer(&used), "9");
    assert_eq!(mark(&used).as_deref(), Some("Fra figuren: xs"));
    // `#n` kopierer teksten og følger ikke med, så den nye raden har ingenting fra figuren.
    let copied = eval(&mut s, 5, "#2 + 1", CasMode::Exact);
    assert_eq!(answer(&copied), "31");
    assert_eq!(mark(&copied), None);
}

// En funksjon fra figuren viser definisjonen i merket («Fra figuren: f(x) = x^2»), men funksjoner
// skrevet i CAS er rader og er ikke lenger «fra figuren»; bare lister fra Python er det.
#[test]
fn objects_from_the_figure_show_their_name() {
    let mut s = Session::new();
    send(&mut s, "xs", 3);
    let count = eval(&mut s, 1, "Antall(xs)", CasMode::Exact);
    assert_eq!(answer(&count), "3");
    assert_eq!(mark(&count).as_deref(), Some("Fra figuren: xs"));
}

#[test]
fn the_markdown_export_carries_the_mark() {
    let mut s = Session::new();
    send(&mut s, "xs", 2);
    eval(&mut s, 1, "Antall(xs) + 1", CasMode::Exact);
    eval(&mut s, 2, "5 + 1", CasMode::Exact);
    let text = s.export_markdown().unwrap();
    assert!(text.contains("| 3<br>Fra figuren: xs |"), "{text}");
    assert!(text.contains("| 6 |"), "{text}");
}
