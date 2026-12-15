//! N5 og N9 fra NDLA-evalen: flere ulikheter i `Løs`, og eksakte og forenklede svar. Tallene er egne.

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

// N5: fortegnskrav for to trigonometriske funksjoner.

#[test]
fn two_trig_sign_conditions_on_an_interval() {
    assert_eq!(shown("Løs({sin(x) < 0, cos(x) > 0, 0 <= x < 2pi}; x)"), "{3*π/2 < x and x < 2*π}");
    assert_eq!(shown("Løs(sin(x) < 0, cos(x) > 0, 0 <= x < 2pi; x)"), "{3*π/2 < x and x < 2*π}");
    assert_eq!(shown("Løs(cos(x) < 0, sin(x) > 0, 0 <= x < 2pi; x)"), "{π/2 < x and x < π}");
    assert_eq!(shown("Løs(tan(x) > 0, sin(x) < 0, 0 <= x < 2pi; x)"), "{π < x and x < 3*π/2}");
}

#[test]
fn trig_sign_conditions_without_a_window_use_the_period() {
    assert_eq!(
        shown("Løs({sin(x) >= 0, cos(x) <= 0}; x)"),
        "{Når(2*π*k + π/2 <= x and x <= 2*π*k + π, Heltall(k))}"
    );
}

// N5: likninger med ulikheter som vilkår.

#[test]
fn a_system_keeps_only_the_solutions_that_fit_the_conditions() {
    assert_eq!(shown("Løs({x*y = 6, x + y = 5, x > 2, y > 0}; x, y)"), "{{x = 3, y = 2}}");
    assert_eq!(shown("Løs(x*y = 6, x + y = 5, x > 2, y > 0; x, y)"), "{{x = 3, y = 2}}");
    assert_eq!(shown("Løs(p/q = 1/2, p^2 + q^2 = 125, p > 0, q > 0; p, q)"), "{{p = 5, q = 10}}");
    assert_eq!(shown("Løs({x*y = 6, x + y = 5, x > 7}; x, y)"), "{}");
}

#[test]
fn conditions_on_a_system_with_free_unknowns_cannot_be_decided() {
    assert_eq!(run("Løs({x + y = 5, x > 0}; x, y)").0, "cas.boundUndecided");
    assert_eq!(run("Løs({x*y = 6, x + y = a, x > 0}; x, y)").0, "cas.boundUndecided");
}

#[test]
fn an_equation_with_an_expression_condition_and_a_window() {
    assert_eq!(shown("Løs({sin(v) = 1/2, cos(v) > 0, 0 <= v < 2pi}; v)"), "{v = π/6}");
    assert_eq!(shown("Løs(sin(v) = 1/2, cos(v) < 0, 0 <= v < 2pi; v)"), "{v = 5*π/6}");
}
