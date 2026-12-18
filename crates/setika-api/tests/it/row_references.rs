//! Brukerens testing 2026-12-17: `$n` viser det eleven ser i rad n (T5), punktene fra
//! `Toppunkt(f)` og liknende tegnes med en gang (T3), og `Høyreside`/`Venstreside` (T8).

use setika_api::{CasMode, CasResult, ResultSign, Session, SurfaceKind};
use setika_doc::{Rounding, RoundingMode};

use crate::common::{answer, code, names, put, put_at, ten_digits, ten_digits_on};

/// Appens standard: tre desimaler.
fn three_decimals() -> Session {
    let mut s = Session::new();
    let mut settings = s.settings();
    settings.rounding = Rounding { mode: RoundingMode::Decimals, digits: 3 };
    s.set_settings(settings);
    s
}

fn numeric(s: &mut Session, text: &str) -> setika_api::CasRowDto {
    let n = s.cas_rows().len() + 1;
    match s.cas_eval(n, text, CasMode::Numeric) {
        CasResult::Ok { row } => *row,
        CasResult::Error { error, .. } => panic!("{text}: {error:?}"),
    }
}

#[test]
fn a_reference_to_a_command_row_shows_its_answer_not_the_command() {
    let mut s = ten_digits();
    put(&mut s, "f(x) := x^3 - x");
    let top = put(&mut s, "Toppunkt(f)");
    let objects = names(&s).len();
    let r = put(&mut s, "$2");
    assert_eq!(answer(&r), answer(&top));
    assert_eq!(answer(&r), "{(-sqrt(3)/3, 2*sqrt(3)/9)}");
    // `$2` alene er et oppslag: ingen kopi av punktene i grafikken.
    assert!(!r.shown);
    assert_eq!(names(&s).len(), objects);
    // Med navn er det en ny liste, og svaret er punktene.
    let r = put(&mut s, "L := $2");
    assert_eq!(answer(&r), "L = {(-sqrt(3)/3, 2*sqrt(3)/9)}");
}

#[test]
fn a_reference_to_a_graph_does_not_draw_it_again() {
    let mut s = ten_digits();
    put(&mut s, "f(x) := x^2");
    let r = put(&mut s, "$1");
    assert_eq!(answer(&r), "x^2");
    assert!(!r.shown);
    assert_eq!(names(&s), ["f"]);
    // Et uttrykk uten navn tegnes ikke, og `$n` til det heller ikke (D344 K1).
    let mut s = ten_digits();
    put(&mut s, "x^2");
    assert!(!put(&mut s, "$1").shown);
    assert!(names(&s).is_empty());
    // I en ny definisjon er `$1` uttrykket.
    let r = put(&mut s, "g(x) := $1 + 1");
    assert_eq!(answer(&r), "g(x) = x^2 + 1");
}

#[test]
fn a_reference_to_a_decimal_row_shows_decimals_and_computes_exactly() {
    let mut s = three_decimals();
    let root = numeric(&mut s, "sqrt(2)");
    assert_eq!(root.result[0].value.text, "1.414");
    // Det eleven ser i rad 1, med samme tegn.
    let r = put(&mut s, "$1");
    assert_eq!(answer(&r), "1.414");
    assert_eq!(r.result[0].sign, ResultSign::Approx);
    // Bare visningen: radene regner med det eksakte svaret, ikke med 1.414 (1.414² = 1.999396).
    let r = put(&mut s, "$1^2");
    assert_eq!(answer(&r), "2");
    assert_eq!(r.result[0].sign, ResultSign::Equals);
    // Raden kan fortsatt byttes til eksakt form.
    assert!(s.cas_rows()[1].alternate);
    s.cas_flip(2);
    assert_eq!(answer(&s.cas_rows()[1]), "sqrt(2)");
    // Byttes rad 1 til eksakt modus, viser `$1` det eksakte svaret.
    put_at(&mut s, 1, "sqrt(2)");
    s.cas_flip(2);
    assert_eq!(answer(&s.cas_rows()[1]), "sqrt(2)");
}

#[test]
fn a_reference_to_an_approximate_solution_keeps_more_digits_than_shown() {
    let mut s = three_decimals();
    put(&mut s, "Løs(x^3 - 2x - 5 = 0)");
    let r = put(&mut s, "$1");
    assert_eq!(answer(&r), "x = 2.095");
    assert_eq!(r.result[0].sign, ResultSign::Approx);
    // Med 2.095 ville restleddet vært 0.005; med sifrene raden har, er det langt under.
    let r = put(&mut s, "Bytt(x^3 - 2x - 5; $1)");
    let shown = answer(&r);
    // Svaret står med tierpotens (`-2.597*10^-11`) eller som et vanlig tall.
    let rest = match shown.split_once("*10^") {
        Some((m, e)) => m.parse::<f64>().unwrap() * 10f64.powi(e.parse().unwrap()),
        None => shown.parse::<f64>().unwrap(),
    };
    assert!(rest.abs() < 1e-6, "{shown}");
}

#[test]
fn points_on_a_graph_are_drawn_when_the_row_is_entered() {
    let mut s = ten_digits();
    put(&mut s, "f(x) := x^3 - x");
    for (text, shown) in [
        ("Toppunkt(f)", "{(-sqrt(3)/3, 2*sqrt(3)/9)}"),
        ("Bunnpunkt(f)", "{(sqrt(3)/3, -2*sqrt(3)/9)}"),
        ("Vendepunkt(f)", "{(0, 0)}"),
    ] {
        let r = put(&mut s, text);
        assert!(r.shown, "{text}");
        // Svaret er motorens, uten navnet på listen.
        assert_eq!(answer(&r), shown, "{text}");
        assert_eq!(r.result[0].sign, ResultSign::Equals, "{text}");
    }
    // Ingen punkter: ingenting å tegne.
    assert!(!put(&mut s, "Terrassepunkt(f)").shown);
    // Tall, uttrykk og løsninger tegnes ikke.
    for text in ["2 + 3", "a*b", "Løs(f(x) = 0)", "Deriver(x^3)"] {
        assert!(!put(&mut s, text).shown, "{text}");
    }
}

#[test]
fn a_drawn_point_follows_the_function_and_goes_with_the_row() {
    let mut s = ten_digits();
    put(&mut s, "f(x) := x^3 - x");
    put(&mut s, "Toppunkt(f)");
    let before = names(&s).len();
    assert_eq!(before, 2);
    put_at(&mut s, 1, "f(x) := x^3 - 3x");
    let r = s.cas_rows().swap_remove(1);
    assert!(r.shown);
    assert_eq!(answer(&r), "{(-1, 2)}");
    // Ingen toppunkt: listen er tom, og raden står.
    put_at(&mut s, 1, "f(x) := x^2");
    assert_eq!(answer(&s.cas_rows()[1]), "{}");
    assert!(s.cas_delete(2));
    assert_eq!(names(&s), ["f"]);
}

#[test]
fn points_on_a_graph_are_not_drawn_in_space() {
    let mut s = ten_digits_on(SurfaceKind::Space);
    put(&mut s, "f(x) := x^3 - x");
    let r = put(&mut s, "Toppunkt(f)");
    assert!(!r.shown);
    assert_eq!(answer(&r), "{(-sqrt(3)/3, 2*sqrt(3)/9)}");
}

#[test]
fn right_and_left_side_take_solution_number_n() {
    let mut s = ten_digits();
    put(&mut s, "Løs(x^2 = 4)");
    assert_eq!(answer(&put(&mut s, "Høyreside($1, 1)")), "-2");
    assert_eq!(answer(&put(&mut s, "Høyreside($1, 2)")), "2");
    assert_eq!(answer(&put(&mut s, "Venstreside($1, 2)")), "x");
    // Uten nummer: alle høyresidene.
    assert_eq!(answer(&put(&mut s, "Høyreside($1)")), "{-2, 2}");
    // Én likning trenger ikke nummer.
    assert_eq!(answer(&put(&mut s, "Høyreside(x + 1 = 3)")), "3");
    assert_eq!(answer(&put(&mut s, "Venstreside(x + 1 = 3)")), "x + 1");
    assert_eq!(answer(&put(&mut s, "RightSide(2x = 6, 1)")), "6");
    // En løsning av et likningssett gir sidene som en liste.
    put_at(&mut s, 9, "Løs({x + y = 3, x - y = 1})");
    assert_eq!(answer(&put(&mut s, "Høyreside($9, 1)")), "{2, 1}");
    // En periodisk løsning har k i høyresiden.
    put_at(&mut s, 11, "Løs(sin(x) = 0)");
    assert_eq!(answer(&put(&mut s, "Høyreside($11, 1)")), "π*k");
}

#[test]
fn right_side_refuses_numbers_outside_and_rows_without_equations() {
    let mut s = ten_digits();
    put(&mut s, "Løs(x^2 = 4)");
    for text in ["Høyreside($1, 3)", "Høyreside($1, 0)", "Høyreside($1, 1.5)"] {
        assert_eq!(code(&put(&mut s, text)), Some("cas.sideNumber"), "{text}");
    }
    assert_eq!(code(&put(&mut s, "Høyreside(x^2 + 1)")), Some("cas.sideNotEquation"));
    put_at(&mut s, 6, "Løs(x^2 = -1)");
    assert_eq!(code(&put(&mut s, "Høyreside($6, 1)")), Some("cas.sideNoSolutions"));
    assert_eq!(code(&put(&mut s, "Høyreside($6)")), Some("cas.sideNoSolutions"));
}

#[test]
fn right_side_of_an_approximate_solution_is_approximate_and_precise() {
    let mut s = three_decimals();
    put(&mut s, "Løs(x^3 - 2x - 5 = 0)");
    let r = put(&mut s, "Høyreside($1, 1)");
    assert_eq!(answer(&r), "2.095");
    assert_eq!(r.result[0].sign, ResultSign::Approx);
    // Høyresiden er tallet raden har, ikke 2.095.
    let r = put(&mut s, "Høyreside($1, 1)^3 - 2Høyreside($1, 1) - 5");
    assert_ne!(answer(&r), "0.005");
}
