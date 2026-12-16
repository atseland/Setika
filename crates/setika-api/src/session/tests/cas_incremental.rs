//! En endring regner bare ut radene den kan ha betydd noe for ([`crate::cas::rows::Memo`]), og en ny
//! rad nederst tolker ikke radene over en gang til. Debug-bygg sammenligner gjenbruken med en full
//! utregning; her sjekkes også hvor mange rader som regnes ut, og at svarene stemmer.

use super::cas_differential::compare;
use super::*;

fn session(texts: &[&str]) -> Session {
    let mut s = Session::new();
    for text in texts {
        add(&mut s, text);
    }
    s.cas_rows();
    s
}

fn count(s: &Session) -> usize {
    document::rows(&s.surface.construction).len()
}

fn write(s: &mut Session, row: usize, text: &str) {
    match s.cas_eval(row, text, CasMode::Exact) {
        CasResult::Ok { .. } => {}
        CasResult::Error { error, .. } => panic!("{text}: {error:?}"),
    }
}

fn add(s: &mut Session, text: &str) {
    let row = count(s) + 1;
    write(s, row, text);
}

/// Svarene eller feilkodene, etter at de er sammenlignet med en full utregning.
fn answers(s: &Session) -> Vec<String> {
    compare(s, &["cas_incremental".to_owned()]);
    let text = |r: &CasRowDto| match (&r.error, &r.output) {
        (Some(e), _) => e.code.clone(),
        (None, Some(o)) => o.text.clone(),
        (None, None) => String::new(),
    };
    s.cas_rows().iter().map(text).collect()
}

/// Radene som ble regnet ut i siste gjennomgang.
fn redone(s: &Session) -> usize {
    s.cas_rows();
    s.surface.row_memo.borrow().redone
}

const SETUP: &[&str] = &["a := 3", "b := a + 1", "f(x) := x^2 + b", "1 + 1", "f(2)", "$4 * 5"];

#[test]
fn a_new_row_at_the_bottom_only_computes_itself() {
    let mut s = session(SETUP);
    for (text, want) in
        [("2 + 3", "5"), ("g(x) := 2 x", "g(x) = 2*x"), ("g(a) + f(1)", "11"), ("$5 + $4", "10")]
    {
        add(&mut s, text);
        assert_eq!(redone(&s), 1, "{text}");
        assert_eq!(answers(&s).last().unwrap(), want, "{text}");
    }
}

/// En ny rad som lager et objekt med et navn radene over leser som fritt, gir dem noe nytt å lese.
#[test]
fn a_new_row_redoes_the_rows_that_read_its_name() {
    let mut s = session(&["x(Q) + 1", "2 + 2"]);
    add(&mut s, "Q := (1, 2)");
    assert_eq!(redone(&s), 2);
    assert_eq!(answers(&s)[..2], ["x*Q + 1", "4"]);
}

/// `2x` til `3x` bytter ingen navn: raden og den som leser den, regnes ut én gang hver, uten at
/// gjennomgangen forkastes og alt regnes på nytt.
#[test]
fn a_new_coefficient_redoes_the_row_and_its_readers_once() {
    for (first, second, answer) in
        [("f(x) := 2x", "f(x) := 3x", "9"), ("f(x) := 2x + 1", "f(x) := 12x + 1", "37")]
    {
        let mut s = session(&[first, "f(3)", "1 + 1", "2 + 2"]);
        write(&mut s, 1, second);
        assert_eq!(redone(&s), 2, "{second}");
        let answers = answers(&s);
        assert_eq!(answers[2..], ["2", "4"], "{second}");
        assert_eq!(answers[1], answer, "{second}");
    }
}

#[test]
fn an_edit_in_the_middle_redoes_the_rows_that_depend_on_it() {
    let mut s = session(SETUP);
    write(&mut s, 1, "a := 5");
    // `a`, `b`, `f` og `f(2)`; `1 + 1` og `$4 * 5` leser ingenting som er endret.
    assert_eq!(redone(&s), 4);
    assert_eq!(answers(&s), ["a = 5", "b = 6", "f(x) = x^2 + 6", "2", "10", "10"]);
    write(&mut s, 4, "1 + 7");
    assert_eq!(redone(&s), 2);
    assert_eq!(answers(&s)[3..], ["8", "10", "40"]);
}

#[test]
fn deleting_and_moving_a_row_gives_the_same_answers_as_a_full_evaluation() {
    let mut s = session(SETUP);
    assert!(s.cas_delete(1));
    assert_eq!(answers(&s)[..3], ["b = a + 1", "f(x) = x^2 + a + 1", "2"]);
    add(&mut s, "z = 5");
    add(&mut s, "7 + 1");
    let before = count(&s);
    s.cas_move_to_space(before - 1).expect("flytt til 3D");
    // Flyttingen velger 3D.
    s.set_surface(SurfaceKind::Plane);
    assert_eq!(count(&s), before - 1);
    assert_eq!(answers(&s).last().unwrap(), "8");
    add(&mut s, "9 + 1");
    assert_eq!(redone(&s), 1);
    assert_eq!(answers(&s).last().unwrap(), "10");
}

#[test]
fn undo_and_redo_give_the_answers_of_each_state() {
    let mut s = session(SETUP);
    let first = answers(&s);
    add(&mut s, "f(1)");
    let second = answers(&s);
    write(&mut s, 1, "a := 7");
    let third = answers(&s);
    s.undo();
    assert_eq!(answers(&s), second);
    s.undo();
    assert_eq!(answers(&s), first);
    s.redo();
    assert_eq!(answers(&s), second);
    add(&mut s, "f(3)");
    assert_eq!(answers(&s).last().unwrap(), "13");
    s.undo();
    s.redo();
    assert_eq!(answers(&s).last().unwrap(), "13");
    assert_ne!(third, second);
}

#[test]
fn an_opened_file_reuses_its_rows_for_the_first_new_row() {
    let s = session(SETUP);
    let document = s.to_document().expect("dokument");
    let mut opened = Session::new();
    opened.load_document(&document).expect("lasting");
    let before = answers(&opened);
    add(&mut opened, "f(3)");
    assert_eq!(redone(&opened), 1);
    assert_eq!(answers(&opened)[..before.len()], before);
    assert_eq!(answers(&opened).last().unwrap(), "13");
}

#[test]
fn rows_with_their_own_sliders_and_points_on_curves_follow_new_rows() {
    let mut s = session(&["h(x) := c x^2"]);
    assert!(matches!(s.cas_show_with(1, true, Sliders::Create), CasResult::Ok { .. }));
    add(&mut s, "r(t) := (t, t^2)");
    add(&mut s, "Punkt(r)");
    add(&mut s, "h(2)");
    assert_eq!(answers(&s).last().unwrap(), "4*c");
    add(&mut s, "Punkt(r(a))");
    add(&mut s, "1 + 1");
    // Viste rader med egne glidere regnes alltid ut på nytt (`Trace::tried`); de andre ikke.
    assert!(redone(&s) < count(&s));
    let found = answers(&s);
    assert_eq!(found[3], "4*c");
    assert_eq!(found.last().unwrap(), "2");
}
