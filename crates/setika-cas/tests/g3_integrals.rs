//! G3/G8: eksakte bestemte integraler (abs, π-former, delvis integrasjon) og analysens
//! fundamentalteorem.

use setika_cas::{CasError, Mode, eval_command};
use setika_expr::{Expr, parse, to_text};

fn run(input: &str) -> Result<String, CasError> {
    let expr = parse(input).unwrap_or_else(|e| panic!("{input}: {e}"));
    let Expr::Call { name, args } = expr else { panic!("ikke en kommando: {input}") };
    eval_command(&name, &args, Mode::Exact).map(|e| to_text(&e))
}

fn shown(input: &str) -> String {
    run(input).unwrap_or_else(|e| format!("FEIL: {e}"))
}

fn table(rows: &[(&str, &str)]) {
    for (input, expected) in rows {
        assert_eq!(shown(input), *expected, "{input}");
    }
}

#[test]
fn absolute_value_splits_at_the_zeros() {
    table(&[
        ("Integral(abs(x^2 - 4x + 3); x, 0, 3)", "8/3"),
        ("Integral(abs(x^3 - x^2 - 6x); x, -2, 3)", "253/12"),
        ("Integral(abs(cos(x) sqrt(sin(x))); x, 0, pi)", "4/3"),
        ("Integral(abs(sin(x)); x, 0, 4 pi)", "8"),
        ("Integral(abs(x); x, 3, -2)", "-13/2"),
        ("Integral(abs(x^2 - 1) + abs(x - 1/2); x, 0, 2)", "13/4"),
        ("Integral(abs(x^2 + 1); x, 0, 1)", "4/3"),
        ("Integral(abs(e^x - 2); x, 0, 2)", "e^2 - 7 + 4*ln(2)"),
    ]);
}

#[test]
fn circles_and_roots_of_quadratics_give_pi() {
    table(&[
        ("Integral(sqrt(4 - x^2); x, -2, 2)", "2*π"),
        ("Integral((3 + sqrt(1 - x^2))^2 - (3 - sqrt(1 - x^2))^2; x, -1, 1)", "6*π"),
        ("Integral(sqrt(2x - x^2); x, 0, 2)", "π/2"),
        ("Integral(sqrt(x^2 + 1); x, 0, 1)", "ln(1 + sqrt(2))/2 + sqrt(2)/2"),
        ("Integral(sqrt(2 - x) sqrt(1 + (Deriver(sqrt(2 - x); x))^2); x, 0, 2)", "13/6"),
        ("Integral(sqrt(x) sqrt(1 + (Deriver(sqrt(x); x))^2); x, 1, 2)", "9/4 - 5*sqrt(5)/12"),
    ]);
}

#[test]
fn logarithm_times_a_fractional_power_by_parts() {
    table(&[
        ("Integral(ln(x)/sqrt(x); x)", "2*sqrt(x)*ln(x) - 4*sqrt(x)"),
        ("Integral(ln(x)/sqrt(x); x, 1, 9)", "12*ln(3) - 8"),
    ]);
}

#[test]
fn fundamental_theorem_needs_no_antiderivative() {
    table(&[
        ("Deriver(Integral(cos(t^2); t, 0, x); x)", "cos(x^2)"),
        ("Deriver(Integral(sqrt(t^2 + 1); t, 1, x); x)", "sqrt(x^2 + 1)"),
        ("Deriver(Integral(cos(t^2); t, x, x^2); x)", "2*x*cos(x^4) - cos(x^2)"),
    ]);
}

/// Et produkt av `sin` og `cos` med ulike vinkler: den doble vinkelen skrives om, så svaret blir det
/// substitusjon gir, og ellers blir produktet en sum.
#[test]
fn products_of_sine_and_cosine_with_different_angles() {
    table(&[
        ("Integral(sin(x)*sin(2x); x)", "2*sin(x)^3/3"),
        ("Integral(sin(2x)*cos(x); x)", "-2*cos(x)^3/3"),
        ("Integral(cos(x)*cos(2x); x)", "sin(x) - 2*sin(x)^3/3"),
        ("Integral(sin(2x)*cos(3x); x)", "cos(x)/2 - cos(5*x)/10"),
        ("Integral(sin(x)*sin(x + 1); x)", "x*cos(1)/2 - sin(2*x + 1)/4"),
        ("Integral(sin(x)^2*cos(2x); x)", "-x/4 + sin(2*x)/4 - sin(4*x)/16"),
        ("Integral(x*sin(x)*cos(x); x)", "sin(2*x)/8 - x*cos(2*x)/4"),
        ("Integral(e^x*sin(x)*cos(x); x)", "e^x*(sin(2*x) - 2*cos(2*x))/10"),
        ("Integral(sin(x)*sin(2x); x, 0, pi/2)", "2/3"),
        ("Integral(sin(x)^6; x, 0, 2pi)", "5*π/8"),
        ("Integral(sin(3x)*sin(5x); x, 0, pi)", "0"),
        // Samme vinkel går fortsatt om substitusjon.
        ("Integral(sin(x)*cos(x); x)", "sin(x)^2/2"),
    ]);
}

#[test]
fn powers_of_tangent_and_quotients_of_sine_and_cosine() {
    table(&[
        ("Integral(tan(x)^3; x)", "ln(abs(cos(x))) + tan(x)^2/2"),
        ("Integral(tan(x)^4; x)", "x + tan(x)^3/3 - tan(x)"),
        ("Integral(1/tan(x); x)", "ln(abs(sin(x)))"),
        ("Integral(1/tan(x)^2; x, pi/4, pi/2)", "1 - π/4"),
        ("Integral(sin(x)^2/cos(x)^2; x)", "tan(x) - x"),
        ("Integral(sin(x)^3/cos(x)^2; x)", "cos(x) + 1/cos(x)"),
        ("Integral(tan(x)*cos(x); x)", "-cos(x)"),
        ("Integral(tan(x)^3; x, -1, 1)", "0"),
        ("Integral(tan(x)/cos(x)^2; x)", "tan(x)^2/2"),
    ]);
    for pole in ["tan(x)^3; x, 0, pi", "1/tan(x)^2; x, -1, 1", "sin(x)^3/cos(x)^2; x, 0, pi"] {
        let answer = run(&format!("Integral({pole})")).unwrap_err();
        assert_eq!(answer.message().code, "cas.divergentIntegral", "{pole}");
    }
}

#[test]
fn a_polynomial_over_cosine_squared_by_parts() {
    table(&[
        ("Integral(x/cos(x)^2; x)", "x*tan(x) + ln(abs(cos(x)))"),
        ("Integral((3x + 2)/cos(x)^2; x)", "3*x*tan(x) + 2*tan(x) + 3*ln(abs(cos(x)))"),
        ("Integral(x*tan(x)^2; x)", "-x^2/2 + x*tan(x) + ln(abs(cos(x)))"),
        ("Integral(x/sin(x)^2; x)", "ln(abs(sin(x))) - x*cos(x)/sin(x)"),
    ]);
    // `x·tan(x)` har ingen antiderivert med vanlige funksjoner.
    assert_eq!(run("Integral(x^2/cos(x)^2; x)"), Err(CasError::CannotIntegrate));
}
