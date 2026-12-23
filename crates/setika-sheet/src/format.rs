//! Utseende per celle og tallformatering.

use serde::{Deserialize, Serialize};
use setika_expr::format::{
    Precision, fixed_text, number_text, round_decimals_text, scientific_parts, trim_zeros,
};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Align {
    /// Tall til høyre, tekst til venstre (avgjøres av visningen).
    #[default]
    Auto,
    Left,
    Center,
    Right,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct CellFormat {
    /// Fast antall desimaler; `None` gir automatisk avrunding.
    pub decimals: Option<u8>,
    pub bold: bool,
    pub percent: bool,
    pub thousands: bool,
    pub border: bool,
    pub background: Option<u32>,
    pub align: Align,
}

impl CellFormat {
    pub fn is_default(&self) -> bool {
        *self == Self::default()
    }
}

/// Tallet som tekst slik cellen viser det: formatet i cellen går foran `precision`, som er
/// dokumentets valg. Reglene for tierpotens er [`setika_expr::format`] sine.
pub(crate) fn format_number(v: f64, decimals: Option<u8>, precision: Precision) -> String {
    match decimals {
        Some(d) => fixed_text(v, d),
        None => number_text(v, precision),
    }
}

/// Skrivemåtene en celle med «Automatisk» kan vise tallet med, fra den lengste til den korteste,
/// som Excels standardformat (eierens valg 2026-12-23, #67): høyst `digits` desimaler uten
/// tierpotens, så færre desimaler, så tierpotens med færre gjeldende siffer. Visningen velger den
/// første som får plass i kolonnen, og viser `###` når ingen gjør det. Et tall som rundes til 0
/// med `digits` desimaler, beholder tierpotensen (D5). Fra 10^15 står tallet alltid med
/// tierpotens: først slik cellen ellers viser det, så kortere. Tom når tallet bare har én
/// skrivemåte.
pub(crate) fn fitting_texts(v: f64, digits: u8) -> Vec<String> {
    if !v.is_finite() || v == 0.0 {
        return Vec::new();
    }
    let huge = v.abs() >= 1e15;
    let mut out: Vec<String> = Vec::new();
    let mut push = |text: String| {
        if !out.contains(&text) {
            out.push(text);
        }
    };
    if huge {
        push(number_text(v, Precision::Decimals(digits)));
    }
    for places in (0..=usize::from(digits.min(15))).rev().filter(|_| !huge) {
        let text = round_decimals_text(v, places);
        if text.trim_start_matches('-').chars().all(|c| c == '0' || c == '.') {
            break;
        }
        push(trim_zeros(&text).to_owned());
    }
    for significant in (1..=digits.clamp(1, 15)).rev() {
        let (mantissa, exponent) = scientific_parts(v, significant);
        let sign = if v < 0.0 { "-" } else { "" };
        push(format!("{sign}{mantissa}·10^{exponent}"));
    }
    if out.len() < 2 { Vec::new() } else { out }
}

/// Tallet som tekst til utklippstavlen: kan limes inn og leses igjen (`1.5e20`), uavhengig av
/// avrundingen i dokumentet.
pub(crate) fn exchange_number(v: f64, decimals: Option<u8>) -> String {
    format_number(v, decimals, Precision::Standard).replace("·10^", "e")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers() {
        let standard = |v| format_number(v, None, Precision::Standard);
        assert_eq!(standard(0.1 + 0.2), "0.3");
        assert_eq!(standard(1.0 / 3.0), "0.3333333333");
        assert_eq!(standard(42.0), "42");
        assert_eq!(standard(1.5e20), "1.5·10^20");
        assert_eq!(standard(2.5e-12), "2.5·10^-12");
        assert_eq!(format_number(1.0 / 3.0, None, Precision::Decimals(2)), "0.33");
        assert_eq!(format_number(1.0 / 3.0, Some(4), Precision::Decimals(2)), "0.3333");
        assert_eq!(format_number(2.0, Some(2), Precision::Standard), "2.00");
        assert_eq!(format_number(-0.001, Some(1), Precision::Standard), "0.0");
        assert_eq!(standard(-0.0), "0");
        assert_eq!(exchange_number(2.5e-12, None), "2.5e-12");
    }

    /// #67: «Automatisk» runder av til færre desimaler før tierpotens, som Excel.
    #[test]
    fn fitting_texts_round_before_the_power_of_ten() {
        let fit = |v| fitting_texts(v, 3);
        assert_eq!(fit(275431.6), ["275431.6", "275432", "2.75·10^5", "2.8·10^5", "3·10^5"]);
        assert_eq!(
            fit(5000.0 / 3.0),
            ["1666.667", "1666.67", "1666.7", "1667", "1.67·10^3", "1.7·10^3", "2·10^3"]
        );
        assert_eq!(fit(-347.81926)[..3], ["-347.819", "-347.82", "-347.8"]);
        // Avrundingen kan gi et siffer til.
        assert_eq!(fit(99999.96), ["99999.96", "100000", "1·10^5"]);
        // Heltall får tierpotens først når sifrene ikke får plass.
        assert_eq!(fit(7654321.0), ["7654321", "7.65·10^6", "7.7·10^6", "8·10^6"]);
        // Et tall som blir 0 med tre desimaler, står med tierpotens (D5), aldri som 0 eller -0.
        assert_eq!(fit(-0.000123), ["-1.23·10^-4", "-1.2·10^-4", "-1·10^-4"]);
        assert_eq!(fit(0.5), ["0.5", "1", "5·10^-1"]);
        assert!(fit(0.0).is_empty());
        assert!(fit(f64::NAN).is_empty());
        // Fra 10^15 er det bare tierpotens, men den kortes ned som ellers.
        assert_eq!(
            fit(-1234567890123456.0),
            ["-1.23456789·10^15", "-1.23·10^15", "-1.2·10^15", "-1·10^15"]
        );
        assert!(fit(2e15).is_empty());
    }
}
