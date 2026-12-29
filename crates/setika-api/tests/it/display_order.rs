//! Svar viser symboler i den rekkefølgen eleven skrev dem i raden (bare visning).

use crate::common::run_one;

#[test]
fn factors_follow_the_students_order() {
    assert_eq!(run_one("Løs(p*V = n*R*T; T)"), "{T = p*V/(n*R) når n ≠ 0 og R ≠ 0}");
    assert_eq!(run_one("Løs(E = m*c^2; m)"), "{m = E/c^2 når c ≠ 0}");
}

#[test]
fn constants_stay_first() {
    let out = run_one("Løs(A = π r^2; r)");
    assert_eq!(out, "{r = -sqrt(A/π) når A ≥ 0, r = sqrt(A/π) når A ≥ 0}");
}

#[test]
fn terms_follow_the_students_order() {
    assert_eq!(run_one("Utvid((b + a)^2)"), "b^2 + 2*b*a + a^2");
    assert_eq!(run_one("Utvid((a + b)^2)"), "a^2 + 2*a*b + b^2");
}

#[test]
fn polynomial_in_one_variable_keeps_descending_degree() {
    assert_eq!(run_one("Utvid((x + 1)^2)"), "x^2 + 2*x + 1");
    assert_eq!(run_one("Utvid((z - 1)(z + 2))"), "z^2 + z - 2");
}

/// Motoren velger fortegnet alfabetisk. Svaret står likevel slik eleven skrev det: `x − a` blir ikke
/// til `−(a − x)`. (Med én bokstav står leddene etter grad, så `1/(1 − r)` er `−1/(r − 1)`.)
#[test]
fn differences_keep_the_students_direction() {
    for (question, expected) in [
        ("1/(x - a)", "1/(x - a)"),
        ("1/(a - x)", "1/(a - x)"),
        ("(x + 1)/(x - k)", "(x + 1)/(x - k)"),
        ("(p - q)/(s - r)", "(p - q)/(s - r)"),
        ("x*(a - x)", "x*(a - x)"),
        ("Derivert(1/(x - a); x)", "-1/(x - a)^2"),
        ("Derivert((x - a)/(x - b); x)", "(a - b)/(x - b)^2"),
        ("Integral(1/(x - a); x)", "ln(abs(x - a))"),
        ("Faktoriser(x^2 - (a + b)*x + a*b)", "(x - a)*(x - b)"),
        ("Faktoriser(a*x - x^2)", "x*(a - x)"),
    ] {
        assert_eq!(run_one(question), expected, "{question}");
    }
}
