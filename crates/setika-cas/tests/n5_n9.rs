//! N5 og N9 fra NDLA-evalen: flere ulikheter i `Løs`, og eksakte og forenklede svar. Tallene er egne.

use setika_cas::{CasError, Mode, clear_approximation, eval_command, was_approximated};
use setika_expr::{Expr, parse, to_text};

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
    assert_eq!(shown("Løs({sin(x) < 0, cos(x) > 0, 0 <= x < 2pi}; x)"), "{3*π/2 < x < 2*π}");
    assert_eq!(shown("Løs(sin(x) < 0, cos(x) > 0, 0 <= x < 2pi; x)"), "{3*π/2 < x < 2*π}");
    assert_eq!(shown("Løs(cos(x) < 0, sin(x) > 0, 0 <= x < 2pi; x)"), "{π/2 < x < π}");
    assert_eq!(shown("Løs(tan(x) > 0, sin(x) < 0, 0 <= x < 2pi; x)"), "{π < x < 3*π/2}");
}

#[test]
fn trig_sign_conditions_without_a_window_use_the_period() {
    assert_eq!(
        shown("Løs({sin(x) >= 0, cos(x) <= 0}; x)"),
        "{Når(2*π*k + π/2 <= x <= 2*π*k + π, Heltall(k))}"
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

// N9: eksakte svar, og ikke en brøk på 70 sifre.

#[test]
fn an_abs_integral_with_irrational_zeros_is_a_short_decimal() {
    let (out, approximated) = run("Integral(abs(x^3 + 4x^2 - 4); x, -3, 0)");
    assert!(approximated, "{out}");
    assert!(out.len() < 20, "{out}");
    // Nullpunkt som er eksakte beholder eksakt svar.
    assert_eq!(shown("Integral(abs(x^2 - 2); x, 0, 3)"), "3 + 8*sqrt(2)/3");
    assert_eq!(shown("Integral(abs(x^3 - x); x, -2, 2)"), "5");
}

#[test]
fn inflection_points_in_a_domain_are_exact() {
    let points = |text: &str| {
        let f = parse(text).unwrap();
        clear_approximation();
        let found = setika_cas::inflection_points(&f, "x", None).unwrap();
        assert!(!was_approximated(), "{text}");
        found.iter().map(to_text).collect::<Vec<_>>()
    };
    assert_eq!(points("f(x) := x^3/6 - x^2/2, -3 < x < 5"), ["(1, -1/3)"]);
    assert_eq!(points("f(x) := -1/3 x^3 - 1/2 x^2 + 2x, -4 <= x <= 2"), ["(-1/2, -13/12)"]);
}

#[test]
fn simplify_combines_logarithms_of_numbers() {
    for (input, expected) in [
        ("Forenkle(ln(2) + ln(3))", "ln(6)"),
        ("Forenkle(ln(30) - ln(5))", "ln(6)"),
        ("Forenkle(2*ln(3) + ln(2))", "ln(18)"),
        ("Forenkle(ln(2) + ln(3) + 5)", "5 + ln(6)"),
        ("Forenkle(lg(2) + lg(5))", "1"),
        ("Forenkle(ln(1/2) + ln(6))", "ln(3)"),
        // #82: uttrykket rundt den sammenslåtte logaritmen forenkles på nytt, så felles
        // faktorer i teller og nevner forkortes.
        ("Forenkle((ln(80) - ln(5))/ln(2))", "4"),
        ("Forenkle((lg(2) + lg(8))/lg(2))", "4"),
        ("Forenkle((ln(2) + ln(3))/ln(6))", "1"),
        ("Forenkle(ln(7)/ln(7))", "1"),
        ("Forenkle(ln(8)/ln(4))", "3/2"),
        ("Forenkle(lg(8)/lg(4))", "3/2"),
        ("Forenkle(lg(16))", "lg(16)"),
        ("Forenkle(lg(2) + lg(8))", "lg(16)"),
        // Et svar som allerede er én logaritme, og ukjente (positive eller ikke), står som de er.
        ("Forenkle(ln(4))", "2*ln(2)"),
        ("Forenkle(ln(x) + ln(y))", "ln(x) + ln(y)"),
        ("Forenkle(ln(2) + x*ln(3))", "x*ln(3) + ln(2)"),
    ] {
        assert_eq!(shown(input), expected, "{input}");
    }
}

#[test]
fn expand_writes_sine_and_cosine_of_sums() {
    for (input, expected) in [
        ("Utvid(sin(x + y))", "cos(x)*sin(y) + cos(y)*sin(x)"),
        ("Utvid(cos(x + y))", "cos(x)*cos(y) - sin(x)*sin(y)"),
        ("Utvid(sin(x - y))", "cos(y)*sin(x) - cos(x)*sin(y)"),
        ("Utvid(sin(x + pi/6))", "cos(x)/2 + sqrt(3)*sin(x)/2"),
        ("Utvid(cos(2x + y))", "cos(y)*cos(2*x) - sin(y)*sin(2*x)"),
        // Uten sum er det ingenting å skrive ut.
        ("Utvid(sin(2x))", "sin(2*x)"),
    ] {
        assert_eq!(shown(input), expected, "{input}");
    }
}
