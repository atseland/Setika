//! Knappen til høyre i CAS-raden (D337): formen svaret står i (= ≈ ✓) og hva neste klikk gir.
//! Klikkene går rundt = → ≈ → ✓ → =; former raden ikke har, hoppes over.

use RowForm::{Decimal, Exact, Keep};
use setika_api::{CasMode, CasReading, CasRowDto, RowForm, Session};
use setika_doc::{AnswerForm, Interpretation, Rounding, RoundingMode};

fn session(form: AnswerForm) -> Session {
    let mut s = Session::new();
    let mut settings = s.settings();
    settings.answer_form = form;
    settings.rounding = Rounding { mode: RoundingMode::Decimals, digits: 3 };
    s.set_settings(settings);
    s
}

fn at(s: &Session, n: usize) -> CasRowDto {
    s.cas_rows().swap_remove(n - 1)
}

/// Formen nå og neste form.
fn form(s: &Session, n: usize) -> (RowForm, Option<RowForm>) {
    let f = at(s, n).form.expect("raden har knapp");
    (f.now, f.next)
}

/// Klikk på knappen og gi formen raden står i etterpå.
fn click(s: &mut Session, n: usize) -> (RowForm, Option<RowForm>) {
    s.cas_cycle(n);
    form(s, n)
}

fn text(s: &Session, n: usize) -> String {
    at(s, n).result.iter().map(|l| l.value.text.clone()).collect::<Vec<_>>().join(" | ")
}

#[test]
fn an_exact_answer_goes_round_exact_decimal_keep() {
    let mut s = session(AnswerForm::Exact);
    s.cas_eval(1, "2/3 + 1/4", CasMode::Exact);
    assert_eq!(form(&s, 1), (Exact, Some(Decimal)));
    assert_eq!(text(&s, 1), "11/12");
    assert_eq!(click(&mut s, 1), (Decimal, Some(Keep)));
    assert_eq!(text(&s, 1), "0.917");
    assert_eq!(click(&mut s, 1), (Keep, Some(Exact)));
    assert_eq!(at(&s, 1).mode, CasMode::Keep);
    assert_eq!(text(&s, 1), "2/3 + 1/4");
    assert_eq!(click(&mut s, 1), (Exact, Some(Decimal)));
    assert_eq!((at(&s, 1).mode, text(&s, 1)), (CasMode::Exact, "11/12".to_owned()));
    // Hvert klikk er ett angresteg.
    s.undo();
    assert_eq!(form(&s, 1), (Keep, Some(Exact)));
    s.undo();
    assert_eq!(form(&s, 1), (Decimal, Some(Keep)));
}

#[test]
fn an_answer_without_a_decimal_form_skips_it() {
    let mut s = session(AnswerForm::Exact);
    s.cas_eval(1, "(x + 1)^2", CasMode::Exact);
    assert_eq!(form(&s, 1), (Exact, Some(Keep)));
    assert_eq!(click(&mut s, 1), (Keep, Some(Exact)));
    assert_eq!(text(&s, 1), "(x + 1)^2");
    assert_eq!(click(&mut s, 1), (Exact, Some(Keep)));
}

#[test]
fn a_numeric_solution_goes_between_decimal_and_keep_and_says_why() {
    let mut s = session(AnswerForm::Exact);
    s.cas_eval(1, "Løs(cos(x) = x)", CasMode::Exact);
    let f = at(&s, 1).form.unwrap();
    assert_eq!((f.now, f.next, f.approximate), (Decimal, Some(Keep), true));
    // Merknaden står i hintet; den er fortsatt radens merknad for utskriften.
    assert_eq!(f.reason.map(|r| r.code), Some("cas.searchedSolutions".to_owned()));
    assert_eq!(at(&s, 1).note.map(|n| n.code), Some("cas.searchedSolutions".to_owned()));
    assert_eq!(click(&mut s, 1), (Keep, Some(Exact)));
    assert!(!at(&s, 1).form.unwrap().approximate);
    assert_eq!(click(&mut s, 1), (Decimal, Some(Keep)));
    assert!(at(&s, 1).form.unwrap().approximate);
}

#[test]
fn a_row_with_only_one_form_has_a_grey_button_and_clicks_change_nothing() {
    let mut s = session(AnswerForm::Exact);
    s.cas_eval(1, "f(x) := x^3 - 2x", CasMode::Exact);
    s.cas_eval(2, "a := 2", CasMode::Exact);
    s.cas_eval(3, "2 == 2", CasMode::Exact);
    for n in 1..=3 {
        assert_eq!(form(&s, n), (Exact, None), "rad {n}");
        let before = at(&s, n);
        assert_eq!(click(&mut s, n), (Exact, None), "rad {n}");
        assert_eq!(at(&s, n), before, "rad {n}");
    }
    // En definisjon med desimalform bytter mellom = og ≈, uten ✓.
    s.cas_eval(4, "b := 1/3", CasMode::Exact);
    assert_eq!(form(&s, 4), (Exact, Some(Decimal)));
    assert_eq!(click(&mut s, 4), (Decimal, Some(Exact)));
    assert_eq!(click(&mut s, 4), (Exact, Some(Decimal)));
}

#[test]
fn rows_without_an_answer_have_no_button() {
    let mut s = session(AnswerForm::Exact);
    s.cas_eval(1, "f(x) := x", CasMode::Exact);
    s.cas_eval(2, "f(x) := x^2", CasMode::Exact);
    s.cas_eval(3, "b)", CasMode::Exact);
    assert!(at(&s, 2).error.is_some());
    assert_eq!(at(&s, 2).form, None);
    assert_eq!(at(&s, 3).form, None);
    // Et klikk på en rad uten knapp endrer ingenting.
    let before = at(&s, 2);
    s.cas_cycle(2);
    assert_eq!(at(&s, 2), before);
}

#[test]
fn keep_then_exact_shows_the_exact_answer_also_when_the_document_shows_decimals() {
    let mut s = session(AnswerForm::Decimal);
    s.cas_eval(1, "2/3 + 1/4", CasMode::Exact);
    assert_eq!(form(&s, 1), (Decimal, Some(Keep)));
    assert_eq!(click(&mut s, 1), (Keep, Some(Exact)));
    assert_eq!(click(&mut s, 1), (Exact, Some(Decimal)));
    assert_eq!(text(&s, 1), "11/12");
    // `$1` alene viser svaret i samme form som rad 1; fra ✓ blir den også eksakt.
    s.cas_eval(2, "$1", CasMode::Exact);
    s.cas_cycle(1);
    assert_eq!(form(&s, 2), (Decimal, Some(Keep)));
    s.cas_cycle(2);
    assert_eq!(click(&mut s, 2), (Exact, Some(Decimal)));
}

#[test]
fn a_numeric_row_goes_to_keep_and_then_to_exact() {
    let mut s = session(AnswerForm::Exact);
    s.cas_eval(1, "2/3", CasMode::Numeric);
    assert_eq!(form(&s, 1), (Decimal, Some(Keep)));
    assert_eq!(click(&mut s, 1), (Keep, Some(Exact)));
    assert_eq!(click(&mut s, 1), (Exact, Some(Decimal)));
    assert_eq!((at(&s, 1).mode, text(&s, 1)), (CasMode::Exact, "2/3".to_owned()));
}

#[test]
fn keep_remembers_the_command_and_an_edit_forgets_it() {
    let mut s = session(AnswerForm::Exact);
    s.cas_eval(1, "x^2 = 2", CasMode::Solve);
    let solved = text(&s, 1);
    assert_eq!(form(&s, 1), (Exact, Some(Decimal)));
    click(&mut s, 1);
    assert_eq!(click(&mut s, 1), (Keep, Some(Exact)));
    assert_eq!(text(&s, 1), "x^2 = 2");
    assert_eq!(click(&mut s, 1), (Exact, Some(Decimal)));
    assert_eq!((at(&s, 1).mode, text(&s, 1)), (CasMode::Solve, solved));
    // Er raden skrevet om, er kommandoen glemt: ✓ → = regner eksakt.
    s.cas_cycle(1);
    s.cas_cycle(1);
    s.cas_eval(1, "x^2 = 3", CasMode::Keep);
    s.cas_cycle(1);
    assert_eq!(at(&s, 1).mode, CasMode::Exact);
}

#[test]
fn a_kept_command_survives_save_and_open() {
    let mut s = session(AnswerForm::Exact);
    s.cas_eval(1, "x^2 = 2", CasMode::Solve);
    s.cas_cycle(1);
    s.cas_cycle(1);
    let dir = std::env::temp_dir().join(format!("setika-form-cycle-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("behold.setika");
    setika_doc::save(&s.to_document().unwrap(), &path).unwrap();
    let mut t = Session::new();
    t.load_document(&setika_doc::load(&path).unwrap()).unwrap();
    std::fs::remove_dir_all(dir).ok();
    assert_eq!(at(&t, 1).mode, CasMode::Keep);
    t.cas_cycle(1);
    assert_eq!(at(&t, 1).mode, CasMode::Solve);
}

/// Rettingsrunden for D337, F1: eleven har valgt «likning» for `a = 5`. Knappen bytter bare
/// svarformen, så valget står etter ✓ → =, og `a + 1` under bruker ikke a = 5.
#[test]
fn the_form_button_keeps_the_choice_of_equation() {
    let mut s = session(AnswerForm::Exact);
    s.cas_eval(1, "a = 5", CasMode::Exact);
    s.cas_eval(2, "a + 1", CasMode::Exact);
    s.cas_interpret(1, Some(Interpretation::Equation));
    assert_eq!(text(&s, 2), "a + 1");
    assert_eq!(click(&mut s, 1).0, Keep);
    assert_eq!(click(&mut s, 1).0, Exact);
    assert_eq!(at(&s, 1).interpretation.map(|i| i.reading), Some(CasReading::Equation));
    assert_eq!(text(&s, 2), "a + 1");
}

/// F2: et svar som bare står med ≈ uten en eksakt form er tilnærmet (rav), med forklaringen,
/// også når tilnærmingen kommer fra svaret selv og ikke fra radene over.
#[test]
fn an_answer_with_only_a_decimal_form_is_approximate() {
    let mut s = session(AnswerForm::Exact);
    s.cas_eval(1, "f(x) := x + 2", CasMode::Exact);
    s.cas_eval(2, "Normal(0, 1, f(1), false)", CasMode::Exact);
    let f = at(&s, 2).form.expect("knapp");
    assert!(f.approximate);
    assert_eq!((f.now, f.next), (Decimal, Some(Keep)));
    assert_eq!(f.reason.map(|r| r.code).as_deref(), Some("cas.noExactForm"));
    // En regresjon er avrundet av seg selv; raden under bygger på den.
    let mut t = session(AnswerForm::Exact);
    for (n, row, code) in [
        (1, "p := RegLin({(0, 1/3), (1, 11/6), (2, 10/3)})", Some("cas.noExactForm")),
        (2, "p(1)", Some("cas.onlyApproximate")),
        (3, "RegEksp({(0, 1), (1, 3), (2, 4)})", Some("cas.noExactForm")),
        (4, "q := RegPoly({(0, 0), (1, 1), (2, 4)}; 2)", None),
    ] {
        t.cas_eval(n, row, CasMode::Exact);
        let f = at(&t, n).form.expect("knapp");
        assert_eq!(f.approximate, code.is_some(), "{row}");
        assert_eq!(f.reason.map(|r| r.code).as_deref(), code, "{row}");
    }
    // Numeriske skjæringspunkter: forklaringen er merknaden om søket.
    s.cas_eval(3, "g(x) := x^3 - 2x", CasMode::Exact);
    s.cas_eval(4, "h(x) := cos(x)", CasMode::Exact);
    s.cas_eval(5, "Skjæring(g, h)", CasMode::Exact);
    let f = at(&s, 5).form.expect("knapp");
    assert!(f.approximate);
    assert_eq!(f.reason.map(|r| r.code).as_deref(), Some("cas.searchedPoints"));
    // Et desimalsvar eleven har valgt, har en eksakt form og er ikke tilnærmet.
    s.cas_eval(6, "1/3", CasMode::Numeric);
    assert!(!at(&s, 6).form.expect("knapp").approximate);
    let mut d = session(AnswerForm::Decimal);
    d.cas_eval(1, "1/3", CasMode::Exact);
    assert!(!at(&d, 1).form.expect("knapp").approximate);
}

/// F3: en følgedefinisjon, og en funksjon med et vilkår som ikke kan løses, står uregnet selv om
/// raden er lagret eksakt. Knappen viser ✓, grå.
#[test]
fn a_definition_the_engine_keeps_shows_keep_and_is_grey() {
    let mut s = session(AnswerForm::Exact);
    s.cas_eval(1, "u(1) := 4", CasMode::Exact);
    s.cas_eval(2, "u(n) := u(n - 1) + 3", CasMode::Exact);
    s.cas_eval(3, "h(x) := Hvis(sin(x) < 0, -x, x^2)", CasMode::Exact);
    s.cas_eval(4, "u(5)", CasMode::Exact);
    for n in 1..=3 {
        assert_eq!(form(&s, n), (Keep, None), "rad {n}");
        assert!(at(&s, n).form.expect("knapp").reason.is_none());
    }
    assert_eq!(click(&mut s, 2), (Keep, None));
    assert_eq!(form(&s, 4), (Exact, Some(Keep)));
    assert_eq!(text(&s, 4), "16");
}
