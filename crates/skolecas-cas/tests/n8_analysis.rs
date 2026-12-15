//! N8: analyse som manglet i NDLA-evalen (liste-regning, rotuttrykk, uegentlige integraler, rekker
//! og funksjonsdrøfting med parameter). Tallene er egne.

use skolecas_cas::{CasError, Mode, clear_approximation, eval_command, was_approximated};
use skolecas_expr::{Expr, parse, to_text};

/// Svaret som tekst (eller feilkoden), og om det er en tilnærming.
fn run(input: &str) -> (String, bool) {
    let expr = parse(input).unwrap_or_else(|e| panic!("{input}: {e}"));
    let Expr::Call { name, args } = expr else { panic!("ikke en kommando: {input}") };
    clear_approximation();
    let out = match eval_command(&name, &args, Mode::Exact) {
        Ok(e) => to_text(&e),
        Err(CasError::NoLimit) => "noLimit".into(),
        Err(e) => e.message().code.to_string(),
    };
    (out, was_approximated())
}

fn shown(input: &str) -> String {
    let (out, approximated) = run(input);
    assert!(!approximated, "{input}: svaret er en tilnærming ({out})");
    out
}

// Gruppe 2: liste-regning.

#[test]
fn lists_work_elementwise_with_a_number() {
    assert_eq!(shown("Forenkle({4, 5, 6} * 10)"), "{40, 50, 60}");
    assert_eq!(shown("Forenkle({1, 2, 3} + 1)"), "{2, 3, 4}");
    assert_eq!(shown("Forenkle(10 - {1, 2, 3})"), "{9, 8, 7}");
    assert_eq!(shown("Forenkle({2, 5} ^ 2)"), "{4, 25}");
    assert_eq!(shown("Forenkle(-{1, 2})"), "{-1, -2}");
}

#[test]
fn lists_work_elementwise_with_lists() {
    assert_eq!(shown("Forenkle({1, 2, 3, 4} * {2, 5, 8, 1} / 10)"), "{1/5, 1, 12/5, 2/5}");
}

#[test]
fn lists_of_different_length_give_a_code() {
    assert_eq!(run("Forenkle({1, 2} + {1, 2, 3})").0, "cas.listLength");
}

// Gruppe 3: rotuttrykk.

#[test]
fn integrals_of_roots_of_powers() {
    assert_eq!(shown("Integral(sqrt(x^5); x)"), "2*x^(7/2)/7");
    assert_eq!(shown("Integral(nroot(x^2, 3); x)"), "3*x^(5/3)/5");
    assert_eq!(shown("Integral(1/sqrt(x^3); x)"), "-2/sqrt(x)");
    assert_eq!(shown("Integral(sqrt(x^3); x, 0, 4)"), "64/5");
}

#[test]
fn integrals_of_roots_with_a_square_factor() {
    assert_eq!(shown("Integral(sqrt(x^2 - 5 x^4); x, 0, 1/sqrt(5))"), "1/15");
}

#[test]
fn a_complex_antiderivative_of_a_real_integrand_is_refused() {
    assert_eq!(run("Integral(sqrt(x^3 - x^2); x)").0, "cas.cannotIntegrate");
}

// Gruppe 4: uegentlige integraler.

#[test]
fn gaussian_integrals_over_infinite_intervals() {
    assert_eq!(shown("Integral(e^(-x^2); x, -inf, inf)"), "sqrt(π)");
    assert_eq!(shown("Integral(e^(-x^2); x, 0, inf)"), "sqrt(π)/2");
    assert_eq!(shown("Integral(x^2 e^(-x^2); x, -inf, inf)"), "sqrt(π)/2");
    assert_eq!(shown("Integral(x^3 e^(-x^2); x, -inf, 0)"), "-1/2");
    assert_eq!(shown("Integral(1/sqrt(2 π) e^(-x^2 / 2); x, -inf, inf)"), "1");
}

#[test]
fn a_gaussian_with_unknown_sign_is_not_guessed() {
    assert_eq!(run("Integral(e^(-a x^2); x, -inf, inf)").0, "cas.improperUnknown");
}

#[test]
fn a_divergent_tail_is_reported() {
    assert_eq!(run("Integral(1/x * sqrt(1 + 1/x^4); x, 1, inf)").0, "cas.divergentIntegral");
    assert_eq!(run("Integral(sqrt(x)/(x + 1); x, 1, inf)").0, "cas.divergentIntegral");
}

// Gruppe 5: rekker.

#[test]
fn zeta_values_and_telescoping_series() {
    assert_eq!(shown("Sum(1/n^2; n, 1, inf)"), "π^2/6");
    assert_eq!(shown("Sum(1/n^4; n, 1, inf)"), "π^4/90");
    assert_eq!(shown("Sum(1/(n+1)^2; n, 1, inf)"), "π^2/6 - 1");
    assert_eq!(shown("Sum(1/(n (n+1)); n, 1, inf)"), "1");
    assert_eq!(shown("Sum(1/(4 n^2 - 1); n, 1, inf)"), "1/2");
    assert_eq!(shown("Sum(1/(n^2 - 1); n, 2, inf)"), "3/4");
    assert_eq!(shown("Sum(1/(n (n+1)); n, 1, N)"), "N/(N + 1)");
}

#[test]
fn alternating_and_half_integer_series() {
    assert_eq!(shown("Sum((-1)^n / n^2; n, 1, inf)"), "-π^2/12");
    assert_eq!(shown("Sum(1/(2 n - 1)^2; n, 1, inf)"), "π^2/8");
    assert_eq!(shown("Sum((-1)^n / (n (n+1)); n, 1, inf)"), "1 - 2*ln(2)");
}

#[test]
fn arithmetic_geometric_series() {
    assert_eq!(shown("Sum(n / 2^n; n, 1, inf)"), "2");
    assert_eq!(shown("Sum(n^2 / 2^n; n, 0, inf)"), "6");
    assert_eq!(shown("Sum(n^2 / 3^n; n, 2, inf)"), "7/6");
}

#[test]
fn series_without_a_closed_form_or_that_diverge_give_codes() {
    assert_eq!(run("Sum(1/n; n, 1, inf)").0, "cas.seriesDiverges");
    assert_eq!(run("Sum(1/n^3; n, 1, inf)").0, "cas.noClosedForm");
    assert_eq!(run("Sum(1/(n^2 + 1); n, 1, inf)").0, "cas.noClosedForm");
}

#[test]
fn closed_forms_agree_with_partial_sums() {
    // Kontroll mot en sum av mange ledd, for rekker der svaret ikke er et enkelt tall.
    let sum = |f: &dyn Fn(f64) -> f64| (1..=200_000).map(|n| f(f64::from(n))).sum::<f64>();
    let close = |a: f64, b: f64| (a - b).abs() < 1e-4;
    assert!(close(sum(&|n| 1.0 / (n * n)), std::f64::consts::PI.powi(2) / 6.0));
    assert!(close(sum(&|n| (-1f64).powf(n) / (n * (n + 1.0))), 1.0 - 2.0 * 2f64.ln()));
    let (text, _) = run("Numerisk(Sum((-1)^n / (n (n+1)); n, 1, inf))");
    assert!(text.starts_with("-0.386"), "{text}");
}

// Gruppe 1: funksjonsdrøfting med parameter.

#[test]
fn stationary_points_with_a_parameter_whose_sign_is_known() {
    assert_eq!(shown("Bunnpunkt(a^2 x^2 - 4 a^2 x)"), "{(2, -4*a^2)}");
    assert_eq!(shown("Bunnpunkt(x^2 - 2 b x)"), "{(b, -b^2)}");
    assert_eq!(shown("Vendepunkt(a x^3 - 3 a x)"), "{(0, 0)}");
    assert_eq!(shown("Vendepunkt(a x e^(-k x))"), "{(2/k, 2*a/(e^2*k))}");
}

#[test]
fn the_type_of_a_point_that_depends_on_the_sign_of_a_parameter_gives_a_code() {
    assert_eq!(run("Toppunkt(a x^2 - 4 a x)").0, "cas.parameterSign");
    assert_eq!(run("Ekstremalpunkt(a x e^(-k x))").0, "cas.parameterSign");
    // x = ±sqrt(b) finnes bare for b > 0.
    assert_eq!(run("Toppunkt(x^3 - 3 b x)").0, "cas.parameterSign");
}
