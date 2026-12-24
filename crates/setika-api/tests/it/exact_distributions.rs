//! N9: binomisk og hypergeometrisk fordeling gir en kort brøk når argumentene er hele tall og
//! brøker; ellers står svaret som desimaltall, som før. Tallene er laget til testen.

use crate::common::{answer, put};
use setika_api::{CasMode, CasResult};
use std::time::Instant;

fn value(text: &str) -> String {
    answer(&put(&mut crate::common::ten_digits(), text))
}

#[test]
fn exact_arguments_give_a_short_fraction() {
    for (text, expected) in [
        ("Binomisk(10, 1/2, 3)", "15/128"),
        ("Binomisk(4, 1/2, 2)", "3/8"),
        ("Binomisk(10, 1/2, 3, sann)", "11/64"),
        ("Hypergeometrisk(6, 3, 2, 1)", "3/5"),
        ("Hypergeometrisk(6, 3, 2, 2, sann)", "1"),
        // Utenfor støtten og i halen.
        ("Binomisk(4, 1/2, 9)", "0"),
        ("Binomisk(4, 1/2, 9, sann)", "1"),
    ] {
        assert_eq!(value(text), expected, "{text}");
    }
}

#[test]
fn decimals_and_long_fractions_stay_decimal_numbers() {
    for (text, expected) in [
        ("Binomisk(10, 0.5, 3)", "0.1171875"),
        // Nevneren 6^10 er for lang til å stå som brøk.
        ("Binomisk(10, 1/6, 2)", "0.2907100492"),
    ] {
        assert_eq!(value(text), expected, "{text}");
    }
}

/// Svaret på en rad i den valgte modusen.
fn value_in(text: &str, mode: CasMode) -> String {
    let CasResult::Ok { row } = crate::common::ten_digits().cas_eval(1, text, mode) else {
        panic!("{text}")
    };
    serde_json::to_value(row).unwrap()["output"]["text"].as_str().unwrap().to_string()
}

#[test]
fn numeric_mode_keeps_the_decimal_number() {
    assert_eq!(value_in("Binomisk(10, 1/2, 3)", CasMode::Numeric), "0.1171875");
    assert_eq!(value_in("Binomisk(10, 1/2, 3)", CasMode::Exact), "15/128");
}

#[test]
fn a_long_cumulative_sum_is_not_summed_as_fractions() {
    let start = Instant::now();
    // Hele støtten er 1 uten regning; en lang sum tar ikke den eksakte veien.
    assert_eq!(value("Binomisk(2000, 1/6, 2000, sann)"), "1");
    assert_eq!(value("Hypergeometrisk(2000, 1000, 1000, 1000, sann)"), "1");
    assert_eq!(value("Binomisk(2000, 1/6, -1, sann)"), "0");
    let mid = value("Binomisk(2000, 1/6, 300, sann)");
    assert!(mid.starts_with("0.") || mid.starts_with("1"), "{mid}");
    assert!(start.elapsed().as_secs() < 2, "{:?}", start.elapsed());
}

/// Langt ute i halene, der x² flyter over, er sannsynligheten 0 eller 1 (før: 0.5).
#[test]
fn the_normal_distribution_far_out_in_the_tails() {
    for (text, expected) in [
        ("Normalfordeling(0, 1, 1e200)", "1"),
        ("Normalfordeling(0, 1, -1e200)", "0"),
        ("Normal(0, 1, 2e154)", "1"),
        ("Normal(0, 1, -2e154)", "0"),
    ] {
        assert_eq!(value(text), expected, "{text}");
    }
}
