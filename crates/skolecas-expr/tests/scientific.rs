//! L3-C-3: vitenskapelig notasjon (`1e-8`, `2E3`, `1.5e3`) leses som tall, uten å ødelegge `e` som
//! Eulers tall, `E3` som navn eller `2e` som `2·e`.
//!
//! Regelen (forslag fra implementereren, ikke brukerens valg): sifre direkte etterfulgt av `e` eller
//! `E`, et valgfritt `+` eller `-`, og sifre, uten mellomrom, er ett tall `mantissa · 10^eksponent`
//! så sant tegnet etter eksponenten ikke er en bokstav, `_` eller `.`. Alt annet leses som før.

use skolecas_expr::{EmptyEnv, ParseContext, eval_f64, parse, parse_with, to_text};

fn text(src: &str) -> String {
    to_text(&parse(src).unwrap_or_else(|e| panic!("{src}: {e:?}")))
}

fn value(src: &str) -> f64 {
    eval_f64(&parse(src).unwrap_or_else(|e| panic!("{src}: {e:?}")), &EmptyEnv)
        .unwrap_or_else(|e| panic!("{src}: {e:?}"))
}

#[test]
fn scientific_notation_is_one_number() {
    assert_eq!(text("1e-8"), "0.00000001");
    assert_eq!(text("2E3"), "2000");
    assert_eq!(text("2e3"), "2000");
    assert_eq!(text("1.5e3"), "1500");
    assert_eq!(text("1.5e-3"), "0.0015");
    assert_eq!(text("2e+3"), "2000");
    assert_eq!(text("2e−3"), "0.002");
    assert_eq!(text("0.5e1"), "5");
    assert_eq!(text("120e-2"), "1.2");
    assert_eq!(text("1e0"), "1");
    assert!((value("1e-8") - 1e-8).abs() < 1e-20);
    assert!((value("3e2 + 1") - 301.0).abs() < 1e-12);
    assert!((value("2*1e-3") - 0.002).abs() < 1e-15);
}

#[test]
fn eulers_number_and_names_are_unchanged() {
    // `e` alene, `2e` og `2e^3` er fortsatt Eulers tall.
    assert!((value("e") - std::f64::consts::E).abs() < 1e-15);
    assert!((value("2e") - 2.0 * std::f64::consts::E).abs() < 1e-12);
    assert!((value("2e^3") - 2.0 * std::f64::consts::E.powi(3)).abs() < 1e-9);
    assert!((value("e - 8") - (std::f64::consts::E - 8.0)).abs() < 1e-12);
    // Med mellomrom er det en differanse: 2·e − 3.
    assert!((value("2e - 3") - (2.0 * std::f64::consts::E - 3.0)).abs() < 1e-12);
    // Et navn som `E3` uten tall foran er et navn, og et tall med bokstaver bak er som før.
    assert!(!text("E3").contains('0'));
    assert_ne!(text("2e3x"), "2000x");
}

#[test]
fn a_defined_name_wins_over_an_exponent() {
    let mut ctx = ParseContext::new();
    ctx.define_point("E3");
    assert_eq!(to_text(&parse_with("2E3", &ctx).unwrap()), "2*E3");
    // Med fortegn kan det ikke være et navn.
    assert_eq!(to_text(&parse_with("2E-3", &ctx).unwrap()), "0.002");
    assert_eq!(to_text(&parse_with("2E4", &ctx).unwrap()), "20000");
}

#[test]
fn too_large_exponents_are_refused() {
    assert!(parse("1e999").is_err());
    assert!(parse("1e-999").is_err());
}
