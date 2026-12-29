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

/// `Løs` og `NLøs` leter bare i mengden til funksjonene i likningen, også når eleven selv gir
/// vilkår, når argumentet ikke er bare variabelen, og i et system.
#[test]
fn solving_stays_in_the_domain_of_the_function() {
    let half = "f(x) := x^2, x > 0";
    let window = "g(x) := x^2, 0 <= x <= 5";
    all(&[
        (&[half, "Løs(f(x) = 4, x < 3)"], "x = 2"),
        (&[half, "Løs(f(x) = 4, x > 3)"], "{}"),
        (&[half, "Løs(f(x) > 4)"], "x > 2"),
        (&[half, "Løs(f(x) > 4, x < 3)"], "2 < x < 3"),
        (&[half, "Løs(f(x - 1) = 4)"], "x = 3"),
        (&[half, "Løs(f(2x) = 4)"], "x = 1"),
        (&[half, "NLøs(f(x) = 0.25, x < 3)"], "x = 0.5"),
        (&[half, "Løs({f(x) = y, y = 4}; x, y)"], "x = 2, y = 4"),
        (&[half, "Løs({f(x) = y, x + y = 6})"], "x = 2, y = 4"),
        (&[half, "Løs({f(a) = 4, a + b = 3}; a, b)"], "a = 2, b = 1"),
        (&[half, "Løs(f(x) = a; a)"], "{a = x^2 når x > 0}"),
        (&[window, "Løs(g(x) = a; x)"], "{x = sqrt(a) når 0 <= a <= 25}"),
        (&[window, "Løs(g(x) = a, a > 0; x)"], "{x = sqrt(a) når 0 <= a <= 25}"),
        (&[window, "Løs(g(x) = 9, x < 2)"], "{}"),
    ]);
}

/// Vilkåret på et svar i en definisjon er definisjonsmengden når det er et intervall for
/// parameteren; ellers står det på svaret.
#[test]
fn a_condition_on_a_defined_answer_is_the_domain() {
    let series = "P(q) := Sum(q^k; k, 0, ∞)";
    let area = "F(x) := Integral(1/t^2; t, 1, x)";
    all(&[
        (&[series], "P(q) = -1/(q - 1), -1 < q < 1"),
        (&[series, "P(1/2)"], "2"),
        (&[series, "P(2)"], "ERR cas.undefinedAt"),
        (&[series, "Løs(P(q) = 1/3)"], "{}"),
        (&[area], "F(x) = (x - 1)/x, x > 0"),
        (&[area, "F(-1)"], "ERR cas.undefinedAt"),
        (&[area, "Løs(F(x) = 2)"], "{}"),
        (&["K(a) := Integral(1/x; x, b, a)"], "K(a) = ln(abs(a)) - ln(abs(b)) når b*a > 0"),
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

#[test]
fn a_function_built_on_a_bounded_function_has_its_domain() {
    all(&[
        (&[F, "g(x) := f(x - 1)"], "g(x) = (x - 1)^2, 1 <= x <= 2"),
        (&[F, "g(x) := f(x - 1)", "Integral(g; 0, 2)"], "ERR cas.integralOutsideDomain"),
        (&[F, "g(x) := f(x - 1)", "Integral(g; 1, 2)"], "1/3"),
        (&[F, "k(x) := f(x) + x"], "k(x) = x^2 + x, 0 <= x <= 1"),
        (&[F, "k(x) := f(x) + x", "k(3)"], "ERR cas.undefinedAt"),
        (&[F, "k(x) := f(x) + x", "k(1/2)"], "3/4"),
        (&[F, "m(x) := 2f(x)", "Løs(m(x) = 8)"], "{}"),
        (&[F, "u(x) := f(-x)"], "u(x) = x^2, -1 <= x <= 0"),
        (&[F, "p(x) := f(2x)"], "p(x) = 4*x^2, 0 <= x <= 1/2"),
        // Egen mengde og mengden til f: snittet.
        (&[F, "v(x) := f(x), x >= 1/2"], "v(x) = x^2, 1/2 <= x <= 1"),
        (&[F, "q(x) := Deriver(f)", "q(3)"], "ERR cas.undefinedAt"),
        (&[F, "q(x) := Deriver(f(x))"], "q(x) = 2*x, 0 <= x <= 1"),
        // Kan mengden ikke føres sikkert gjennom, er det en feil, aldri et svar uten den.
        (&[F, "h(x) := f(x^2)"], "ERR fn.domainNotCarried"),
        (&[F, "h(x) := f(sin(x))"], "ERR fn.domainNotCarried"),
        (&[F, "w(x) := f(x) + f(x + 2)"], "ERR fn.domainNotCarried"),
    ]);
}

#[test]
fn an_expression_with_a_bounded_function_keeps_its_domain() {
    all(&[
        (&[F, "Bytt(f(x) + x; x, 3)"], "ERR cas.undefinedAt"),
        (&[F, "Bytt(f(x) + x; x = 3)"], "ERR cas.undefinedAt"),
        (&[F, "Bytt(f(x) + x; x, 1/2)"], "3/4"),
        (&[F, "f(x) + x"], "x^2 + x, 0 <= x <= 1"),
        // En likning blir et objekt med navn, som ikke kan ha mengden: feil, aldri `eq1: y = x^2`
        // uten den (kontroll S23 F2).
        (&[F, "y = f(x)"], "ERR fn.domainNotCarried"),
        (&[F, "f(x) = 1/2"], "ERR fn.domainNotCarried"),
        (&[F, "y = f(1/2)"], "l: y = 1/4"),
        (&[F, "Faktoriser(f(x) - x)"], "x*(x - 1), 0 <= x <= 1"),
        (&[F, "Deriver(f)"], "2*x, 0 <= x <= 1"),
        (&[F, "Integral(f)"], "x^3/3, 0 <= x <= 1"),
        (&[F, "Løs(Deriver(f) = 4)"], "{}"),
        (&[F, "Løs(Deriver(f) = 1)"], "x = 1/2"),
        // Den omvendte har verdimengden til f som mengde, også i et uttrykk.
        (
            &["f(x) := 2x + 3, 0 <= x <= 1", "g(x) := Invers(f) + 1"],
            "g(x) = x/2 - 1/2, 3 <= x <= 5",
        ),
        (&["f(x) := 2x + 3, 0 <= x <= 1", "g(x) := Invers(f) + 1", "g(0)"], "ERR cas.undefinedAt"),
        // Et konstant svar gjelder også bare på mengden.
        (&["u(x) := 2x, 0 <= x <= 1", "Deriver(u)"], "2, 0 <= x <= 1"),
    ]);
}

#[test]
fn an_edit_of_f_moves_the_domain_of_g() {
    let mut s = with(Plane, F);
    put(&mut s, "g(x) := f(x - 1)");
    put_at(&mut s, 1, "f(x) := x^2, 0 <= x <= 2");
    let row = put(&mut s, "g(3)");
    assert_eq!(row.output.map(|o| o.text).as_deref(), Some("4"));
    assert_eq!(code(&put(&mut s, "g(4)")), Some("cas.undefinedAt"));
}

/// Mengden kastes ikke stille i det som bygger på arealfunksjonen eller funksjonsnavnet (kontroll
/// S23 F1, F3–F5, og `Grense` og trappesummer fra #150).
#[test]
fn the_domain_is_never_dropped_silently() {
    all(&[
        // F1: et navn uten parameter kan ikke ha en mengde i en fri bokstav.
        (&[F, "c := Integral(f; 0, t)"], "ERR fn.domainNotCarried"),
        (&[F, "c := f(t)"], "ERR fn.domainNotCarried"),
        (&[F, "c := f(1/2)"], "c = 1/4"),
        // F3: `Bytt` med funksjonsnavnet.
        (&[F, "Bytt(f; x, 3)"], "ERR cas.undefinedAt"),
        (&[F, "Bytt(f; x = 3)"], "ERR cas.undefinedAt"),
        (&[F, "Bytt(f; x, 1/2)"], "1/4"),
        // F4: en grense som er en avgrenset funksjon, gir sin mengde videre.
        (
            &[F, "g(t) := t, 0 <= t <= 1/2", "A(t) := Integral(f; 0, g(t))"],
            "A(t) = t^3/3, 0 <= t <= 1/2",
        ),
        (
            &[F, "g(t) := t, 0 <= t <= 1/2", "A(t) := Integral(f; 0, g(t))", "A(1)"],
            "ERR cas.undefinedAt",
        ),
        // F5 og #150: `Grense` i et punkt utenfor mengden, `Taylor` utenfor eller i et endepunkt.
        (&[F, "Grense(Integral(f; 0, t); t, 2)"], "ERR cas.undefinedAt"),
        (&[F, "Grense(f(x); x, 2)"], "ERR cas.undefinedAt"),
        (&[F, "Grense(f(x); x, 1/2)"], "1/4"),
        (&[F, "Grense(f(x); x, 1)"], "1"),
        // En ensidig grense mot et endepunkt går innenfra; fra utsiden finnes den ikke, og et åpent
        // endepunkt er med (review S23b F2).
        (&[F, "Grense(f(x); x, 1, -)"], "1"),
        (&[F, "Grense(f(x); x, 0, +)"], "0"),
        (&[F, "Grense(f(x); x, 1, +)"], "ERR cas.limitSideOutsideDomain"),
        (&[F, "Grense(f(x); x, 0, -)"], "ERR cas.limitSideOutsideDomain"),
        // Siden er `+` eller `-`, også for en delt forskrift.
        (&["g(x) := x^2, x < 1; x + 3, x >= 1", "Grense(g; x, 1, 1)"], "ERR cas.limitSide"),
        (&["f(x) := x^2, 0 <= x < 1", "Grense(f(x); x, 1, -)"], "1"),
        (&["f(x) := x^2, 0 <= x < 1", "Grense(f(x); x, 1)"], "1"),
        (&[F, "Grense(f(x); x, a)"], "ERR fn.domainNotCarried"),
        (&["h(x) := sqrt(x), x >= 0", "Grense(h(x); x, inf)"], "∞"),
        (&[F, "Taylor(f; 2, 2)"], "ERR cas.undefinedAt"),
        (&[F, "Taylor(f(x); x, 1, 2)"], "ERR cas.taylorUndefined"),
        (&[F, "Taylor(f(x); 1/2, 2)"], "1/4 + (x - 1/2) + (x - 1/2)^2"),
        (&[F, "Taylor(Integral(f; 0, t); 2, 2)"], "ERR cas.undefinedAt"),
        // Trappesummer over et uttrykk med `f` i.
        (&[F, "ØvreTrappesum(f(x) + 1; 0, 2, 4)"], "ERR cas.stepSumDomain"),
        (&[F, "ØvreTrappesum(f(x) + 1; 0, 1, 2)"], "13/8"),
    ]);
}

/// Raden gir feil, men objektet tegnes på mengden til f, som før.
#[test]
fn an_equation_with_a_bounded_function_is_drawn_on_its_domain() {
    let mut s = with(Plane, F);
    let row = put(&mut s, "y = f(x)");
    assert_eq!(code(&row), Some("fn.domainNotCarried"), "{row:?}");
    let (low, high) = x_range(&s, "eq1");
    assert!(low.abs() < 0.01 && (high - 1.0).abs() < 0.01, "{low} {high}");
}

/// `$n` for en funksjon med mengde eller delt forskrift er funksjonen selv, ikke bare uttrykket
/// i første bit; et navnløst svar med mengde kan ikke settes inn (kontroll S23).
#[test]
fn a_reference_keeps_the_domain() {
    all(&[
        (&[F, "Løs($1 = 1/4)"], "x = 1/2"),
        (&[F, "f(x)", "Løs($2 = 1/4)"], "x = 1/2"),
        (&[F, "f(x) + x", "$2 + 1"], "ERR fn.domainNotCarried"),
        (&[F, "k(x) := $1"], "k(x) = x^2, 0 <= x <= 1"),
        (&["f(x) := x^2", "Løs($1 = 1/4)"], "x = -1/2 ∨ x = 1/2"),
        (&["p(x) := x, x < 0; x^2, x >= 0", "Løs($1 = 4)"], "x = 2"),
    ]);
}
