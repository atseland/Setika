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
