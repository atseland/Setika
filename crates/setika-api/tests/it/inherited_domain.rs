//! Definisjonsmengden følger med inn i det som bygger på en avgrenset funksjon: arealfunksjonen
//! `A(t) := Integral(f; 0, t)` arver grensene til f (eierens valg 2026-12-24, #152), og en
//! funksjon eller et uttrykk med `f(…)` i får mengden til f (#150). Tallene er issuenes egne.

use setika_api::Session;
use setika_api::SurfaceKind::Plane;

use crate::common::{code, put, put_at, run_rows};
use crate::curve_functions::{drawn, with};

const F: &str = "f(x) := x^2, 0 <= x <= 1";

fn all(cases: &[(&[&str], &str)]) {
    for (rows, expected) in cases {
        assert_eq!(run_rows(rows), *expected, "{rows:?}");
    }
}

/// Den minste og største x-verdien grafen til `name` tegnes for.
fn x_range(s: &Session, name: &str) -> (f64, f64) {
    let points = drawn(s, name);
    let xs = points.iter().map(|p| p[0]);
    (xs.clone().fold(f64::INFINITY, f64::min), xs.fold(f64::NEG_INFINITY, f64::max))
}

#[test]
fn the_area_function_inherits_the_bounds_of_f() {
    all(&[
        (&[F, "A(t) := Integral(f; 0, t)"], "A(t) = t^3/3, 0 <= t <= 1"),
        (&[F, "A(t) := Integral(f(x); 0, t)"], "A(t) = t^3/3, 0 <= t <= 1"),
        (&[F, "A(x) := Integral(f; 0, x)"], "A(x) = x^3/3, 0 <= x <= 1"),
        (&[F, "A(t) := Integral(f; 0, 2t)"], "A(t) = 8*t^3/3, 0 <= t <= 1/2"),
        (&[F, "Integral(f; 0, t)"], "t^3/3, 0 <= t <= 1"),
        (&[F, "A(t) := Integral(f; 0, t)", "A(1)"], "1/3"),
        (&[F, "A(t) := Integral(f; 0, t)", "A(2)"], "ERR cas.undefinedAt"),
        (&[F, "A(t) := Integral(f; 0, t)", "Løs(A(t) = 1)"], "{}"),
        // Den nedre grensen utenfor mengden er fortsatt en feil, og to bokstavgrenser gir ikke
        // ett intervall for variabelen.
        (&[F, "A(t) := Integral(f; 2, t)"], "ERR cas.integralOutsideDomain"),
        (&[F, "A(t) := Integral(f; s, t)"], "ERR fn.domainNotCarried"),
        (&[F, "Integral(f; s, t)"], "ERR fn.domainNotCarried"),
        // En mengde som ikke er et intervall i variabelen, kan ikke arves.
        (&[F, "A(t) := Integral(f(x^2); 0, t)"], "ERR cas.integralDomainBounds"),
        // Uten mengde er det som før.
        (&["A(t) := Integral(2x; 0, t)", "A(3)"], "9"),
    ]);
}

#[test]
fn the_area_function_is_drawn_on_the_domain_and_follows_an_edit_of_f() {
    let mut s = with(Plane, F);
    let row = put(&mut s, "A(t) := Integral(f; 0, t)");
    assert!(row.shown, "{row:?}");
    let (low, high) = x_range(&s, "A");
    assert!(low.abs() < 0.01 && (high - 1.0).abs() < 0.01, "{low} {high}");
    // Ny mengde for f gir A ny mengde.
    put_at(&mut s, 1, "f(x) := x^2, 0 <= x <= 2");
    let row = put(&mut s, "A(2)");
    assert_eq!(code(&row), None, "{row:?}");
    assert_eq!(row.output.map(|o| o.text).as_deref(), Some("8/3"));
    let (low, high) = x_range(&s, "A");
    assert!(low.abs() < 0.01 && (high - 2.0).abs() < 0.01, "{low} {high}");
    assert_eq!(code(&put(&mut s, "A(3)")), Some("cas.undefinedAt"));
}
