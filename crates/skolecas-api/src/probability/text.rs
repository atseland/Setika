//! Tallene i panelet som tekst: gjeldende siffer, sannsynlighet og prosent, og om teksten står
//! uavkortet.

use skolecas_expr::format::significant_text;

use crate::format::decimal_text;

/// Desimaltekst med høyst `digits` gjeldende siffer.
pub(crate) fn significant(value: f64, digits: u8) -> String {
    significant_text(value, digits)
}

/// En sannsynlighet: seks desimaler, og tierpotens for de aller minste.
pub(crate) fn probability_text(p: f64) -> String {
    if p != 0.0 && p.abs() < 1e-4 {
        significant(p, 4)
    } else {
        // Slingringsmonnet runder eksakte halvveisverdier (0,9453125) opp, slik man gjør for
        // hånd, selv når regnefeilen har lagt dem en hårsbredd under.
        decimal_text((p * 1e6 + 1e-6).round() / 1e6)
    }
}

/// Står `p` uavkortet i `probability_text(p)`? Regelen for `=` og `≈` i sannsynlighetsvisningen:
/// `=` bare når avrundingen ikke endret verdien (utover regnefeil, 1e-12), ellers `≈`.
pub(crate) fn probability_exact(p: f64) -> bool {
    if p != 0.0 && p.abs() < 1e-4 {
        shows_exactly(p, 4)
    } else {
        (p - (p * 1e6 + 1e-6).round() / 1e6).abs() <= 1e-12
    }
}

/// Står `value` uavkortet når det skrives med `digits` gjeldende siffer? Relativ toleranse 1e-12.
pub(crate) fn shows_exactly(value: f64, digits: u8) -> bool {
    let rounded: f64 =
        format!("{:.*e}", usize::from(digits.max(1)) - 1, value).parse().unwrap_or(f64::NAN);
    (value - rounded).abs() <= 1e-12 * value.abs()
}

pub(crate) fn percent_text(p: f64) -> String {
    format!("{} %", significant(100.0 * p, 4))
}
