//! L3-C-2: flyttallsstøy i koordinater vises som 0, mens verdien i konstruksjonen er uendret.

use crate::common::eval_with;
use skolecas_api::{InputResult, ObjectDto, Session, Sliders};

fn make(s: &mut Session, text: &str) -> ObjectDto {
    match eval_with(s, text, Sliders::Create) {
        InputResult::Ok { object } => *object,
        other => panic!("{text}: {other:?}"),
    }
}

/// Alt objektet viser av verdi, samlet i én tekst.
fn shown(o: &ObjectDto) -> String {
    let mut parts: Vec<String> =
        o.decimal_value.iter().chain(&o.exact_value).map(|v| v.text.clone()).collect();
    parts.extend(o.result.iter().map(|l| l.value.text.clone()));
    parts.join(" | ")
}

#[test]
fn a_rotated_point_shows_zero_not_noise() {
    let mut s = Session::new();
    make(&mut s, "A = (1, 0)");
    make(&mut s, "O = (0, 0)");
    let b = make(&mut s, "B = Roter(A, O, 90°)");
    let text = shown(&b);
    assert!(text.contains("(0, 1)"), "{text}");
    assert!(!text.contains("10^"), "{text}");
}

#[test]
fn circle_and_ellipse_crossings_show_clean_coordinates() {
    let mut s = Session::new();
    make(&mut s, "el: x^2/9 + y^2/4 = 1");
    make(&mut s, "c = Sirkel((0, 0), 2)");
    let p = make(&mut s, "Skjæring(el, c, 1)");
    let text = shown(&p);
    assert!(!text.contains("10^"), "{text}");
}

#[test]
fn a_real_small_coordinate_is_kept() {
    let mut s = Session::new();
    let p = make(&mut s, "P = Midtpunkt((0, 0), (0.000002, 6))");
    let text = shown(&p);
    assert!(text.contains("10^-6") || text.contains("0.000001"), "{text}");
}
