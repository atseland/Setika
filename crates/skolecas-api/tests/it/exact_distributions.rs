//! N9: binomisk og hypergeometrisk fordeling gir en kort brøk når argumentene er hele tall og
//! brøker; ellers står svaret som desimaltall, som før. Tallene er laget til testen.

use crate::common::{answer, put};
use skolecas_api::Session;

fn value(text: &str) -> String {
    answer(&put(&mut Session::new(), text))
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
