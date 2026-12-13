//! B18: e-notasjon (`1e-8`, `2E3`, `1.5e10`) leses som tierpotens og skrives som `10^n`, uten å
//! ødelegge `e` som Eulers tall. Tekst fra før endringen skrives om med [`legacy_exponents`] så
//! den betyr det samme som før.

use skolecas_expr::{
    EmptyEnv, ParseContext, eval_f64, legacy_exponents, parse, parse_legacy_with, to_latex, to_text,
};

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

fn legacy(src: &str) -> Result<skolecas_expr::Expr, skolecas_expr::ParseError> {
    parse_legacy_with(src, &ParseContext::default())
}

/// Omskrivingen, med mellomrom eller med parentes rundt tallet.
fn rewritten(src: &str, spaces: bool) -> String {
    legacy_exponents(src, spaces).unwrap_or_else(|e| panic!("{src}: {e:?}")).into_owned()
}

#[test]
fn old_text_keeps_its_meaning() {
    for (old, then) in OLD {
        // Den gamle lesingen er den `main` hadde.
        assert_eq!(to_text(&legacy(old).unwrap()), *then, "{old}");
        let new = rewritten(old, true);
        assert_eq!(text(&new), *then, "{old} → {new}");
    }
    close(&rewritten("2e-3", true), 2.0 * std::f64::consts::E - 3.0);
    assert_eq!(rewritten("2e-3", false), "(2)e-3");
    // Tekst uten e-notasjon røres ikke. Tegn lexeren ikke kan lese (`$n` i en CAS-rad), stopper
    // ikke omskrivingen av resten.
    assert_eq!(rewritten("2*10^(-3) + e", true), "2*10^(-3) + e");
    assert_eq!(rewritten("$1*2e-3", true), "$1*2 e-3");
    assert_eq!(rewritten("2e-3 + \"x", true), "2 e-3 + \"x");
}

/// Et ledd i en liste kan ikke få mellomrom. En `*` foran `e` endrer grupperingen etter en funksjon
/// uten parentes (GPT-review av B18, runde 2): `sin√2*e+3` er `sin(√2)·e + 3`, men før B18 var
/// `sin√2e+3` lik `sin(√2·e) + 3`. Parentes rundt tallet beholder den.
#[test]
fn a_list_item_keeps_its_grouping() {
    let then = legacy("sin√2e+3").unwrap();
    assert_eq!(to_text(&then), "sin(sqrt(2)*e) + 3");
    assert_ne!(parse("sin√2*e+3").unwrap(), then);
    assert_eq!(rewritten("sin√2e+3", false), "sin√(2)e+3");
    assert_eq!(parse("sin√(2)e+3").unwrap(), then);
}

/// For mange sammensetninger av det som kan stå foran og etter e-notasjon: omskrivingen lykkes
/// (den kontrollerer selv at treet er det samme som i den gamle lesingen, eller at begge er
/// feil), og uten mellomrom i originalen blir det ingen i omskrivingen.
#[test]
fn every_rewrite_keeps_the_old_reading() {
    let before = [
        "", "sin", "sin ", "√", "sin√", "sin√(", "1/", "2^", "-", "(", "x*", "x ", "3!", "f(",
        "ln ", "sqrt ", "{", "(1,", "2", "e", "x_", "|", "cos^2 ", "2·",
    ];
    let numbers = ["2e-3", "2e+3", "2e3", "1.5E2", ".5e1", "2e−3", "10e10"];
    let after = [
        "", "x", "!", "^2", ")", "%", "°", " x", "*x", "(x)", "e", "²", "}", "|", "'", "_1", "y+1",
    ];
    let mut count = 0;
    let mut failed = Vec::new();
    for b in before {
        for n in numbers {
            for a in after {
                let src = format!("{b}{n}{a}");
                // Et ledd i en liste har ikke mellomrom.
                for spaces in [true, false].into_iter().filter(|s| *s || !src.contains(' ')) {
                    match legacy_exponents(&src, spaces) {
                        Ok(new) => assert!(spaces || !new.contains(' '), "{src} → {new}"),
                        Err(_) => failed.push((src.clone(), spaces)),
                    }
                }
                count += 1;
            }
        }
    }
    assert_eq!(count, 24 * 7 * 17);
    // Uten mellomrom finnes ingen form for et funksjonsnavn inntil et tall som fortsetter med et
    // navn (`sin.5e1` er `sin(.5·e1)`): parentes og `*` avslutter argumentet, og `(.5e1)` er
    // e-notasjon. Slik tekst gir `file.legacyExponent` i stedet for et annet svar.
    assert!(failed.iter().all(|(src, spaces)| src.starts_with("sin.5e1") && !spaces), "{failed:?}");
    assert_eq!(failed.len(), 7, "{failed:?}");
}
