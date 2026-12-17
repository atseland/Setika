//! Tallene i panelet som tekst: gjeldende siffer, sannsynlighet og prosent, og om teksten står
//! uavkortet.

use setika_expr::format::{round_significant, significant_text};

use crate::format::decimal_text;

/// Desimaltekst med høyst `digits` gjeldende siffer.
pub(crate) fn significant(value: f64, digits: u8) -> String {
    significant_text(value, digits)
}

/// En sannsynlighet, skrevet som alle andre desimalsvar (dokumentets avrunding, 2026-12-15), så
/// panelet og posten i besvarelsen viser det samme. Regnefeil rundes bort først, så en eksakt
/// halvveisverdi (0,9453125) runder opp som for hånd, selv når regnefeilen har lagt den en
/// hårsbredd under.
pub(crate) fn probability_text(p: f64) -> String {
    value_text(p)
}

/// Et regnet tall i panelet (forventning, standardavvik, testobservator, konfidensintervall,
/// pekerlinjen i grafen): dokumentets avrunding, tre desimaler som standard, som resten av appen
/// (D331). Regnefeil rundes bort først, som i [`probability_text`].
pub(crate) fn value_text(value: f64) -> String {
    decimal_text(round_significant(value, 12))
}

/// Står `value` uavkortet i [`value_text`]? Relativ toleranse 1e-12, så små tall som
/// `1.23456·10^-13` ikke regnes som uavkortet; 0 står uavkortet.
pub(crate) fn value_exact(value: f64) -> bool {
    let shown: f64 = value_text(value).replace("·10^", "e").parse().unwrap_or(f64::NAN);
    (value - shown).abs() <= 1e-12 * value.abs()
}

/// Står `p` uavkortet i `probability_text(p)`? Regelen for `=` og `≈` i sannsynlighetsvisningen:
/// `=` bare når avrundingen ikke endret verdien (utover regnefeil, 1e-12; relativt for
/// sannsynligheter under 1, så 9.09·10^-13 ikke regnes som 0), ellers `≈`.
pub(crate) fn probability_exact(p: f64) -> bool {
    let shown: f64 = probability_text(p).replace("·10^", "e").parse().unwrap_or(f64::NAN);
    (p - shown).abs() <= 1e-12 * p.abs().min(1.0)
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
