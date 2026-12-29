//! En funksjon eleven har definert i en annen variabel enn `x` (E65): kommandoene bruker
//! funksjonens egen variabel og skiller den fra punktet og parameterne.

use crate::common::run_rows;

#[test]
fn the_tangent_uses_the_variable_of_the_function() {
    let f = "f(t) := t^2";
    assert_eq!(run_rows(&[f, "Tangent(b, f)"]), "y = 2*b*t - b^2");
    assert_eq!(run_rows(&[f, "Tangent(b, f(t))"]), "y = 2*b*t - b^2");
    assert_eq!(run_rows(&[f, "Tangent(b, f(s))"]), "y = 2*b*s - b^2");
    assert_eq!(run_rows(&[f, "Tangent(2, f)"]), "y = 4*t - 4");
    assert_eq!(run_rows(&["q(t) := a t^2", "Tangent(b, q)"]), "y = 2*a*b*t - a*b^2");
    // Bokstaven i kallet står også i forskriften: da er kallet uttrykket det gir.
    assert_eq!(run_rows(&["r(t) := x t^2", "Tangent(1, r(x))"]), "l: y = 3*x - 2");
}

#[test]
fn other_commands_use_the_variable_of_the_function() {
    let f = "f(t) := t^2";
    let roots = "{t = -sqrt(b) når b ≥ 0, t = sqrt(b) når b ≥ 0}";
    assert_eq!(run_rows(&[f, "Løs(f = b)"]), roots);
    assert_eq!(run_rows(&[f, "Løs(f(t) = b)"]), roots);
    assert_eq!(run_rows(&[f, "Nullpunkt(f - b)"]), roots);
    assert_eq!(run_rows(&[f, "Deriver(f + b)"]), "2*t");
    assert_eq!(run_rows(&[f, "Integral(f + b)"]), "t^3/3 + b*t");
    // En variabel eleven har skrevet, gjelder fortsatt.
    assert_eq!(run_rows(&[f, "Løs(f(t) = b; b)"]), "b = t^2");
}

/// Nullpunktene til en funksjon med ukjente tall har vilkårene `Løs` gir, og de som ligger utenfor
/// definisjonsmengden, er ikke med.
#[test]
fn zeros_with_unknown_numbers_have_the_conditions_of_the_equation() {
    for body in ["a*x^2 - 4", "a*x + b", "x^2 - a", "e^x - a", "a*x", "sqrt(x) - a", "a/x - 1"] {
        let solved = run_rows(&[&format!("Løs({body} = 0; x)")]);
        assert!(solved.contains("når"), "{body}: {solved}");
        assert_eq!(run_rows(&[&format!("Nullpunkt({body}; x)")]), solved, "{body}");
        assert_eq!(run_rows(&[&format!("f(x) := {body}"), "Nullpunkt(f)"]), solved, "{body}");
    }
    let bounded = "f(x) := x^2 - a, x > 0";
    assert_eq!(run_rows(&[bounded, "Nullpunkt(f)"]), "{x = sqrt(a) når a > 0}");
    let bounded = "f(x) := x^2 - a, 0 < x < 5";
    assert_eq!(run_rows(&[bounded, "Nullpunkt(f)"]), "{x = sqrt(a) når 0 < a < 25}");
}

/// Et likningssett løses for alle ukjente; funksjonens variabel gjettes bare for én likning.
#[test]
fn an_equation_set_with_a_function_is_solved_for_every_unknown() {
    let f = "f(t) := t^2";
    for command in ["Løs", "KLøs", "NLøs"] {
        let got = run_rows(&[f, &format!("{command}({{y = f(t), y = t + 2}})")]);
        assert!(!got.contains("{}") && got.contains("y"), "{command}: {got}");
    }
    assert_eq!(run_rows(&[f, "Løs({y = f(t), y = t + 2})"]), "(t = -1, y = 1) ∨ (t = 2, y = 4)");
}
