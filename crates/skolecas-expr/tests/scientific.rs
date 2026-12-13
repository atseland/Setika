//! B18: e-notasjon (`1e-8`, `2E3`, `1.5e10`) leses som tierpotens og skrives som `10^n`, uten å
//! ødelegge `e` som Eulers tall. Tekst fra før endringen skrives om med [`legacy_exponents`] så
//! den betyr det samme som før.

use skolecas_expr::{EmptyEnv, eval_f64, legacy_exponents, parse, to_latex, to_text};

fn text(src: &str) -> String {
    to_text(&parse(src).unwrap_or_else(|e| panic!("{src}: {e:?}")))
}

fn value(src: &str) -> f64 {
    eval_f64(&parse(src).unwrap_or_else(|e| panic!("{src}: {e:?}")), &EmptyEnv)
        .unwrap_or_else(|e| panic!("{src}: {e:?}"))
}

fn close(src: &str, expected: f64) {
    let found = value(src);
    assert!((found - expected).abs() <= 1e-12 * expected.abs().max(1.0), "{src}: {found}");
}

#[test]
fn exponent_notation_is_a_power_of_ten() {
    for (src, tree) in [
        ("1e-8", "1*10^(-8)"),
        ("2E3", "2*10^3"),
        ("2e-3", "2*10^(-3)"),
        ("1.5e10", "1.5*10^10"),
        ("2e+3", "2*10^3"),
        ("2e−3", "2*10^(-3)"),
        (".5e3", ".5*10^3"),
    ] {
        assert_eq!(parse(src).unwrap(), parse(tree).unwrap(), "{src}");
    }
    close("1e-8", 1e-8);
    close("2E3", 2000.0);
    close("2e-3", 0.002);
    close("1.5e10", 1.5e10);
    close("1e-8 * 1e8", 1.0);
}

#[test]
fn the_number_is_one_unit() {
    close("1/2e3", 0.0005);
    close("2e3^2", 4e6);
    close("-2e-3^2", -4e-6);
    close("sin 2e-3", 0.002f64.sin());
    assert_eq!(text("2e-3 x"), "2*10^-3*x");
    // En bokstav rett etter eksponenten: ingen e-notasjon, som i regnearkets formler.
    assert_eq!(text("2e-3x"), "2*e - 3*x");
}

#[test]
fn written_as_a_power_of_ten() {
    assert_eq!(text("2e-3"), "2*10^-3");
    assert_eq!(to_latex(&parse("2e-3").unwrap()), r"2 \cdot 10^{-3}");
    assert_eq!(to_latex(&parse("1.5E10").unwrap()), r"1.5 \cdot 10^{10}");
    // Ingen `e` i det som skrives ut, så teksten betyr det samme om den leses igjen.
    assert!(!text("1e-8").contains('e'));
}

#[test]
fn eulers_number_and_names_are_unchanged() {
    let e = std::f64::consts::E;
    close("2e", 2.0 * e);
    close("e^2", e * e);
    close("2*e-3", 2.0 * e - 3.0);
    close("2 e-3", 2.0 * e - 3.0);
    close("2e - 3", 2.0 * e - 3.0);
    assert_eq!(text("2e+x"), "2*e + x");
    assert_eq!(text("xe-3"), "x*e - 3");
    assert_eq!(text("x2e-3"), "x2*e - 3");
    assert_eq!(text("2e3x"), "2*e3*x");
    assert_eq!(text("2e_1"), "2*e_1");
    assert_eq!(text("E3"), "E3");
    assert_eq!(text("\"2e-3\""), "\"2e-3\"");
}

/// Tekst fra en fil lagret før B18, og det den ble lest som da (fasit fra `main` før endringen).
const OLD: &[(&str, &str)] = &[
    ("1/2e-3", "1/2*e - 3"),
    ("sin 2e-3", "sin(2*e) - 3"),
    ("2^3e-1", "2^3*e - 1"),
    ("2e3", "2*e3"),
    ("2E3", "2*E3"),
    ("1.5e10", "1.5*e10"),
    ("2e+3", "2*e + 3"),
    ("2e−3", "2*e - 3"),
    (".5e3", ".5*e3"),
    ("2e3x", "2*e3*x"),
    ("2e-3x", "2*e - 3*x"),
    ("x2e-3", "x2*e - 3"),
    ("f(x) = 3e-2x^2", "f(x) = 3*e - 2*x^2"),
    ("Løs(2e-3 x = 4)", "Løs(2*e - 3*x = 4)"),
    ("\"2e-3\" + 2e-3", "\"2e-3\" + 2*e - 3"),
    ("a := 2e-3", "a = 2*e - 3"),
    ("(1,2e-3)", "(1, 2*e - 3)"),
    ("{1e1, 2e2}", "{1*e1, 2*e2}"),
    ("2e-3!", "2*e - 3!"),
    ("-2e-3^2", "-2*e - 3^2"),
    ("2e3^2", "2*e3^2"),
    ("1e999", "1*e999"),
    ("2e-3 = y", "2*e - 3 = y"),
    ("3e2e1", "3*e2*e1"),
    ("1/2e3", "1/2*e3"),
    ("√2e-3", "sqrt(2)*e - 3"),
    ("2e-3%", "2*e - 3%"),
    ("2e3°", "2*e3°"),
    ("sin 2e3", "sin(2*e3)"),
    ("2E-3+E3", "2*E - 3 + E3"),
];

#[test]
fn old_text_keeps_its_meaning() {
    for (old, then) in OLD {
        let rewritten = legacy_exponents(old);
        assert_eq!(text(&rewritten), *then, "{old} → {rewritten}");
    }
    close(&legacy_exponents("2e-3"), 2.0 * std::f64::consts::E - 3.0);
    // Tekst uten e-notasjon røres ikke. Tegn lexeren ikke kan lese (`$n` i en CAS-rad), stopper
    // ikke omskrivingen av resten.
    assert_eq!(legacy_exponents("2*10^(-3) + e"), "2*10^(-3) + e");
    assert_eq!(legacy_exponents("$1*2e-3"), "$1*2 e-3");
    assert_eq!(legacy_exponents("2e-3 + \"x"), "2 e-3 + \"x");
}
