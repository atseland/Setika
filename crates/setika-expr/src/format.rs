//! Tall som tekst. All visning av tall (algebra, regneark, tabeller, statistikk, sannsynlighet,
//! eksport og opplesning) går gjennom denne modulen, så avrunding og tierpotens har én regel.
//!
//! Desimaltegnet er punktum. Tall utenfor `10^-7 ≤ |v| < 10^15` skrives med tierpotens
//! (`2.5·10^-12`). Udefinerte tall er `?`, uendelig `∞`.

/// Gjeldende siffer når dokumentet ikke har valgt noe annet.
pub const STANDARD_DIGITS: u8 = 10;

/// Minste og største tierpotens (`log10`) som skrives rett ut.
const PLAIN: std::ops::Range<i32> = -7..15;

/// Hvor nøyaktig tall vises.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Precision {
    /// [`STANDARD_DIGITS`] gjeldende siffer.
    #[default]
    Standard,
    /// Standardvisningen (D5): [`STANDARD_DECIMALS`] desimaler, og et desimaltall fra 100 000 står
    /// på standardform.
    StandardDecimals,
    /// Høyst så mange desimaler, også fra 100 000 (eierens valg 2026-12-24, #91), også når
    /// antallet er det samme som i standardvisningen.
    Decimals(u8),
    /// Høyst så mange gjeldende siffer.
    Significant(u8),
}

/// Sifrene i et tall: verdien er `0.d₀d₁d₂… · 10^point`. Ingen sifre betyr 0.
///
/// Avrunding skjer her og bare her (skoleregelen): siffer 5 eller mer runder opp, og siden vi
/// runder tallets størrelse, rundes negative tall vekk fra null. Sifrene er den korteste
/// desimalteksten som gir tilbake samme `f64` (`1.005`, ikke `1.00499999999999989…`), slik
/// eleven leser tallet. `format!("{:.2}")` runder derimot den eksakte binærverdien med halv til
/// partall og gir `0.12` for `1/8`.
struct Digits {
    digits: Vec<u8>,
    point: i32,
}

impl Digits {
    /// Størrelsen til et endelig tall.
    fn of(value: f64) -> Self {
        let text = format!("{:e}", value.abs());
        let (mantissa, exponent) = text.split_once('e').unwrap_or((&text, "0"));
        let digits = mantissa.bytes().filter(u8::is_ascii_digit).map(|b| b - b'0').collect();
        let mut out = Self { digits, point: exponent.parse::<i32>().unwrap_or(0) + 1 };
        out.trim();
        out
    }

    fn trim(&mut self) {
        while self.digits.last() == Some(&0) {
            self.digits.pop();
        }
        if self.digits.is_empty() {
            self.point = 0;
        }
    }

    /// Behold `keep` sifre fra starten (negativt: ingen), og rund opp når neste siffer er ≥ 5.
    fn round_to(&mut self, keep: i64) {
        let Ok(keep) = usize::try_from(keep) else {
            self.digits.clear();
            return self.trim();
        };
        if keep >= self.digits.len() {
            return;
        }
        let up = self.digits[keep] >= 5;
        self.digits.truncate(keep);
        if up {
            let mut i = keep;
            loop {
                if i == 0 {
                    self.digits.insert(0, 1);
                    self.point += 1;
                    break;
                }
                i -= 1;
                if self.digits[i] == 9 {
                    self.digits[i] = 0;
                } else {
                    self.digits[i] += 1;
                    break;
                }
            }
        }
        self.trim();
    }

    fn round_decimals(&mut self, places: usize) {
        self.round_to(i64::from(self.point) + places as i64);
    }

    fn round_significant(&mut self, digits: u8) {
        self.round_to(i64::from(digits.max(1)));
    }

    fn is_zero(&self) -> bool {
        self.digits.is_empty()
    }

    fn text(&self) -> String {
        self.digits.iter().map(|d| char::from(b'0' + d)).collect()
    }

    /// Skrevet ut med nøyaktig `places` desimaler.
    fn fixed(&self, places: usize) -> String {
        let digit = |i: i64| {
            let digit = usize::try_from(i).ok().and_then(|i| self.digits.get(i));
            digit.map_or('0', |d| char::from(b'0' + d))
        };
        let point = i64::from(self.point);
        let mut out = if point <= 0 { "0".to_owned() } else { (0..point).map(digit).collect() };
        if places > 0 {
            out.push('.');
            out.extend((0..places as i64).map(|i| digit(point + i)));
        }
        out
    }

    /// Mantissen `d.ddd` og tierpotensen. Tallet må ikke være null.
    fn scientific(&self) -> (String, i32) {
        let text = self.text();
        let (first, rest) = text.split_at(1);
        let mantissa = if rest.is_empty() { first.to_owned() } else { format!("{first}.{rest}") };
        (mantissa, self.point - 1)
    }
}

/// `-` foran teksten for et negativt tall, men ikke når alt ble rundet til null.
fn signed(value: f64, zero: bool, text: String) -> String {
    if value < 0.0 && !zero { format!("-{text}") } else { text }
}

/// `value` (ikke null, endelig) som mantisse `1 ≤ |m| < 10` og tierpotens, avrundet til `digits`
/// gjeldende siffer fra tallets korteste desimaltekst, som resten av modulen (skolens regel).
/// Å dele på en tierpotens først gir `0.0001135/1e-4 = 1.1349999999999998`, og dermed 1.13, ikke 1.14.
pub fn scientific_parts(value: f64, digits: u8) -> (f64, i32) {
    let mut d = Digits::of(value.abs());
    d.round_significant(digits);
    let (mantissa, exponent) = d.scientific();
    (mantissa.parse().unwrap_or(1.0), exponent)
}

/// Tallet avrundet til `digits` gjeldende siffer.
pub fn round_significant(value: f64, digits: u8) -> f64 {
    if !value.is_finite() || value == 0.0 {
        return value;
    }
    let mut d = Digits::of(value);
    d.round_significant(digits);
    if d.is_zero() {
        return 0.0;
    }
    let sign = if value < 0.0 { "-" } else { "" };
    format!("{sign}0.{}e{}", d.text(), d.point).parse().unwrap_or(value)
}

/// Tallet avrundet til `places` desimaler, skrevet med nøyaktig så mange (`2.00`). Negative tall
/// som blir null, skrives uten minus.
pub fn round_decimals_text(value: f64, places: usize) -> String {
    if !value.is_finite() {
        return special(value).unwrap_or("?").to_owned();
    }
    let mut d = Digits::of(value);
    d.round_decimals(places);
    signed(value, d.is_zero(), d.fixed(places))
}

/// Fjern overflødige nuller etter desimalpunktet.
pub fn trim_zeros(text: &str) -> &str {
    if text.contains('.') { text.trim_end_matches('0').trim_end_matches('.') } else { text }
}

fn special(value: f64) -> Option<&'static str> {
    if value.is_nan() {
        Some("?")
    } else if value.is_infinite() {
        Some(if value > 0.0 { "∞" } else { "-∞" })
    } else if value == 0.0 {
        Some("0")
    } else {
        None
    }
}

/// Høyst `digits` gjeldende siffer, uten overflødige nuller. Med `keep_integer` beholdes alle
/// sifre foran desimalpunktet (standardvisningen); ellers rundes også de (`12300`).
fn significant(value: f64, digits: u8, keep_integer: bool) -> String {
    let mut d = Digits::of(value);
    let keep_all = keep_integer && d.point <= 15;
    let keep =
        if keep_all { i32::from(digits.max(1)).max(d.point) } else { i32::from(digits.max(1)) };
    d.round_to(i64::from(keep));
    if d.is_zero() {
        return "0".to_owned();
    }
    let text = if PLAIN.contains(&(d.point - 1)) {
        d.fixed((d.digits.len() as i32 - d.point).max(0) as usize)
    } else {
        let (mantissa, exponent) = d.scientific();
        format!("{mantissa}·10^{exponent}")
    };
    signed(value, false, text)
}

/// Tallet slik det vises med valgt nøyaktighet.
pub fn number_text(value: f64, precision: Precision) -> String {
    if let Some(text) = special(value) {
        return text.to_owned();
    }
    match precision {
        Precision::Standard => significant(value, STANDARD_DIGITS, true),
        // Sifrene foran desimalpunktet følger også valget.
        Precision::Significant(digits) => significant(value, digits, false),
        Precision::Decimals(_) | Precision::StandardDecimals => decimals_text(value, precision),
    }
}

/// Desimalene i standardvisningen (D5, `Rounding::DEFAULT`).
pub const STANDARD_DECIMALS: u8 = 3;

/// Flest gjeldende siffer et desimaltall vises med: flere bærer ikke et flyttall (#91).
const CARRIED_DIGITS: i32 = 15;

/// Færrest gjeldende siffer på standardformen et stort tall får når desimalene ikke kan vises
/// (PLs valg 2026-12-24, S18), som i standardvisningen (D5).
pub const LEAST_LARGE_DIGITS: u8 = 3;

impl Precision {
    /// Antall desimaler, når valget er desimaler.
    pub fn decimals(self) -> Option<u8> {
        match self {
            Precision::StandardDecimals => Some(STANDARD_DECIMALS),
            Precision::Decimals(digits) => Some(digits),
            Precision::Standard | Precision::Significant(_) => None,
        }
    }
}

/// Tallet med høyst så mange desimaler som `precision` gir (brukerens valg 2026-12-15). Står det
/// på standardform ([`decimals_power_digits`]), er det med så mange gjeldende siffer. Heltall står
/// som de er.
fn decimals_text(value: f64, precision: Precision) -> String {
    if value.abs() >= 1e15 {
        return significant(value, STANDARD_DIGITS, true);
    }
    if let Some(digits) = decimals_power_digits(value, precision) {
        let mut d = Digits::of(value);
        d.round_significant(digits);
        let (mantissa, exponent) = d.scientific();
        return signed(value, false, format!("{mantissa}·10^{exponent}"));
    }
    let places = usize::from(precision.decimals().unwrap_or(STANDARD_DECIMALS).min(15));
    let mut d = Digits::of(value);
    d.round_decimals(places);
    trim_zeros(&signed(value, d.is_zero(), d.fixed(places))).to_owned()
}

/// Gjeldende siffer i standardformen et desimaltall skrives med når valget er desimaler og tallet
/// ikke kan vises med dem. `None` når det kan, og for heltall.
///
/// - Rundes tallet til 0 selv om det ikke er 0: så mange gjeldende siffer som desimaler, minst
///   ett (brukerens valg 2026-12-15).
/// - Fra 100 000 i standardvisningen (D5), og for et valgt antall desimaler når tallet ville fått
///   flere gjeldende siffer enn et flyttall bærer (#91): så mange gjeldende siffer som
///   desimaler, minst [`LEAST_LARGE_DIGITS`] og høyst 15.
pub fn decimals_power_digits(value: f64, precision: Precision) -> Option<u8> {
    let digits = precision.decimals()?;
    if !value.is_finite() || value == 0.0 || value.fract() == 0.0 || value.abs() >= 1e15 {
        return None;
    }
    let places = digits.min(15);
    let mut d = Digits::of(value);
    d.round_decimals(usize::from(places));
    if d.is_zero() {
        return Some(digits.max(1));
    }
    let large = d.point > 5
        && (precision == Precision::StandardDecimals
            || d.point + i32::from(places) > CARRIED_DIGITS);
    large.then(|| digits.clamp(LEAST_LARGE_DIGITS, 15))
}

/// Høyst `digits` gjeldende siffer av tallet, med standardreglene for tierpotens.
pub fn significant_text(value: f64, digits: u8) -> String {
    number_text(value, Precision::Significant(digits.min(STANDARD_DIGITS)))
}

/// Nøyaktig `decimals` desimaler, også nuller (`2.00`).
pub fn fixed_text(value: f64, decimals: u8) -> String {
    if !value.is_finite() {
        return number_text(value, Precision::Standard);
    }
    if value.abs() >= 1e15 {
        return significant(value, STANDARD_DIGITS, true);
    }
    round_decimals_text(value, usize::from(decimals.min(15)))
}

/// Tall på en akse får tierpotens fra denne størrelsen, så merkene ikke går i hverandre.
const TICK_LIMIT: f64 = 1e6;

/// Et «pent» mellomrom mellom delestreker: minste tall på formen 1, 2 eller 5 ganger en
/// tierpotens som er minst `raw`. `tolerance` er hvor stor andel `raw` kan ligge over tallet uten
/// at det neste velges. `raw` må være positiv og endelig.
pub fn nice_step(raw: f64, tolerance: f64) -> f64 {
    let power = 10f64.powf(raw.log10().floor());
    let factor = [1.0, 2.0, 5.0].into_iter().find(|f| f * power >= raw * (1.0 - tolerance));
    factor.unwrap_or(10.0) * power
}

/// Tallmerket på en akse: så mange desimaler som steget mellom merkene krever.
pub fn tick_text(value: f64, step: f64) -> String {
    if !value.is_finite() || value.abs() < step.abs() * 1e-6 {
        return if value.is_finite() {
            "0".to_owned()
        } else {
            number_text(value, Precision::Standard)
        };
    }
    let step_exp = (step.abs().log10() + 1e-9).floor() as i32;
    if value.abs() >= TICK_LIMIT || step_exp < -6 {
        let places = (value.abs().log10().floor() as i32 - step_exp).clamp(0, 15) as usize;
        let text = format!("{value:.places$e}");
        let (mantissa, exponent) = text.split_once('e').unwrap_or((&text, "0"));
        return format!("{}·10^{exponent}", trim_zeros(mantissa));
    }
    format!("{value:.places$}", places = (-step_exp).max(0) as usize)
}

/// LaTeX for en tekst laget av funksjonene her.
pub fn number_latex(text: &str) -> String {
    match text {
        "?" => r"\text{?}".to_owned(),
        "∞" => r"\infty".to_owned(),
        "-∞" => r"-\infty".to_owned(),
        _ => match text.split_once("·10^") {
            Some((mantissa, exponent)) => format!(r"{mantissa} \cdot 10^{{{exponent}}}"),
            None => text.to_owned(),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_rule_for_powers_of_ten() {
        let standard = |v| number_text(v, Precision::Standard);
        for (value, expected) in [
            (0.1 + 0.2, "0.3"),
            (1.0 / 3.0, "0.3333333333"),
            (1.5e20, "1.5·10^20"),
            (2.5e-12, "2.5·10^-12"),
            (1e-7, "0.0000001"),
            (1e-8, "1·10^-8"),
            (1e14, "100000000000000"),
            (1e15, "1·10^15"),
            (-0.0, "0"),
            (f64::NAN, "?"),
            (f64::NEG_INFINITY, "-∞"),
        ] {
            assert_eq!(standard(value), expected, "{value}");
        }
    }

    #[test]
    fn halves_round_up_away_from_zero() {
        use Precision::{Decimals, Significant};
        for (precision, value, expected) in [
            (Decimals(2), 1.0 / 8.0, "0.13"),
            (Decimals(2), 9.0 / 8.0, "1.13"),
            (Decimals(2), 1.005, "1.01"),
            (Decimals(2), 0.045, "0.05"),
            (Decimals(1), 0.25, "0.3"),
            (Decimals(1), 0.35, "0.4"),
            (Decimals(0), 0.5, "1"),
            (Decimals(0), 2.5, "3"),
            (Decimals(0), 12.5, "13"),
            (Decimals(2), -0.125, "-0.13"),
            (Decimals(0), -2.5, "-3"),
            (Decimals(1), -0.35, "-0.4"),
            (Decimals(2), 9.995, "10"),
            (Decimals(2), 0.995, "1"),
            (Decimals(2), 0.004, "4·10^-3"),
            (Decimals(2), -0.004, "-4·10^-3"),
            (Decimals(2), -0.005, "-0.01"),
            (Decimals(0), -0.4, "-4·10^-1"),
            (Decimals(3), 1e-9, "1·10^-9"),
            (Significant(2), 0.125, "0.13"),
            (Significant(2), 1.25, "1.3"),
            (Significant(2), -1.25, "-1.3"),
            (Significant(3), 0.9995, "1"),
            (Significant(3), 99.95, "100"),
            (Significant(2), 99.5, "100"),
            (Significant(1), 0.95, "1"),
            (Significant(2), 1e15 * 0.995, "1·10^15"),
            (Significant(2), 1.25e20, "1.3·10^20"),
            (Significant(2), 1.25e-20, "1.3·10^-20"),
            (Significant(3), 9.995e-8, "0.0000001"),
            (Significant(3), 12350.0, "12400"),
            (Significant(3), 1e300, "1·10^300"),
            (Significant(3), 1.2345e-300, "1.23·10^-300"),
            (Significant(3), f64::MAX, "1.8·10^308"),
            (Significant(3), 5e-324, "5·10^-324"),
        ] {
            assert_eq!(number_text(value, precision), expected, "{precision:?} {value}");
        }
        assert_eq!(fixed_text(1.0 / 8.0, 2), "0.13");
        assert_eq!(fixed_text(1.005, 2), "1.01");
        assert_eq!(fixed_text(9.995, 2), "10.00");
        assert_eq!(fixed_text(-2.5, 0), "-3");
        assert_eq!(fixed_text(-0.004, 2), "0.00");
        assert_eq!(fixed_text(0.0, 2), "0.00");
        assert_eq!(fixed_text(-0.0, 2), "0.00");
        assert_eq!(fixed_text(-0.0, 0), "0");
        assert_eq!(fixed_text(123_456_789.987_654, 3), "123456789.988");
        assert_eq!(number_text(-0.0, Decimals(2)), "0");
        assert_eq!(round_significant(0.125, 2), 0.13);
        assert_eq!(round_significant(-1.25, 2), -1.3);
        assert_eq!(round_significant(0.9995, 3), 1.0);
        assert_eq!(round_significant(-0.0, 3).to_bits(), (-0.0f64).to_bits());
        assert_eq!(round_decimals_text(2.5, 0), "3");
        assert_eq!(round_decimals_text(f64::NAN, 2), "?");
        assert_eq!(round_decimals_text(f64::INFINITY, 2), "∞");
        assert_eq!(round_decimals_text(f64::NEG_INFINITY, 2), "-∞");
    }

    #[test]
    fn standard_is_unchanged_for_ordinary_numbers() {
        let standard = |v| number_text(v, Precision::Standard);
        for (value, expected) in [
            (0.1 + 0.2, "0.3"),
            (0.1 * 3.0, "0.3"),
            (2.0 / 3.0, "0.6666666667"),
            (std::f64::consts::PI, "3.141592654"),
            (123456789012.0, "123456789012"),
            (123456.789, "123456.789"),
            (99999.999999999, "100000"),
            (-1.5, "-1.5"),
            (0.5, "0.5"),
            (100.0, "100"),
            (1234567890123456.0, "1.23456789·10^15"),
        ] {
            assert_eq!(standard(value), expected, "{value}");
        }
    }

    /// Brukerens valg 2026-12-15: er svaret 0 med `n` desimaler selv om tallet ikke er 0, står det
    /// på standardform med `n` gjeldende siffer; fra 100 000 gjelder det bare standardvisningen
    /// (D5; eierens valg 2026-12-24, #91), og et valgt antall desimaler, også 3, gjelder der.
    /// Over grensen for siffer et flyttall bærer: standardform med minst tre gjeldende siffer
    /// (PLs valg 2026-12-24, S18). Heltall står som de er.
    #[test]
    fn decimals_switch_to_standard_form() {
        use Precision::{Decimals, StandardDecimals};
        for (precision, value, expected) in [
            (StandardDecimals, 0.00049, "4.9·10^-4"),
            (StandardDecimals, 0.0005, "0.001"),
            (StandardDecimals, -0.00012345, "-1.23·10^-4"),
            (StandardDecimals, 99999.9994, "99999.999"),
            (StandardDecimals, 99999.9996, "1·10^5"),
            (StandardDecimals, 123456.5, "1.23·10^5"),
            (StandardDecimals, -123456.5, "-1.23·10^5"),
            (StandardDecimals, 100000.0, "100000"),
            (StandardDecimals, 1048576.0, "1048576"),
            (StandardDecimals, 1e-9, "1·10^-9"),
            (StandardDecimals, 1.0 / 3.0, "0.333"),
            (StandardDecimals, 2.0, "2"),
            (StandardDecimals, 0.0, "0"),
            (Decimals(3), 0.00049, "4.9·10^-4"),
            (Decimals(3), 1.0 / 3.0, "0.333"),
            (Decimals(5), 0.0000012345678, "1.2346·10^-6"),
            (Decimals(0), 0.4, "4·10^-1"),
            (Decimals(2), 2.5e-12, "2.5·10^-12"),
            // #91: et valgt antall desimaler gjelder også fra 100 000, også 3.
            (Decimals(3), 123456.5, "123456.5"),
            (Decimals(3), 246913.578, "246913.578"),
            (Decimals(0), 246913.4, "246913"),
            (Decimals(1), 246913.4, "246913.4"),
            (Decimals(2), -246913.45, "-246913.45"),
            (Decimals(4), 123456.5, "123456.5"),
            (Decimals(0), 99999.6, "100000"),
            // Flere enn 15 gjeldende siffer bærer ikke et flyttall: standardform med minst tre.
            (Decimals(2), 1234567890123.45, "1234567890123.45"),
            (Decimals(3), 1234567890123.456, "1.23·10^12"),
            (Decimals(5), 1234567890123.456, "1.2346·10^12"),
            (Decimals(0), 3.44e14 + 0.5, "344000000000001"),
            (Decimals(1), 3.44e14 + 0.5, "3.44·10^14"),
            (Decimals(1), -3.44e14 - 0.5, "-3.44·10^14"),
        ] {
            assert_eq!(number_text(value, precision), expected, "{precision:?} {value}");
            let power = decimals_power_digits(value, precision).is_some();
            let needs = expected.contains("·10^") && value.fract() != 0.0;
            assert_eq!(power, needs, "{precision:?} {value}");
        }
    }

    #[test]
    fn chosen_precision() {
        use Precision::{Decimals, Significant};
        for (precision, value, expected) in [
            (Decimals(2), 1.0 / 3.0, "0.33"),
            (Decimals(2), 3e20, "3·10^20"),
            (Significant(3), 12345.6, "12300"),
            (Significant(1), 9.7, "10"),
        ] {
            assert_eq!(number_text(value, precision), expected, "{precision:?} {value}");
        }
        assert_eq!(fixed_text(2.0, 2), "2.00");
        assert_eq!(fixed_text(-0.001, 1), "0.0");
        assert_eq!(significant_text(1343.9163793441, 5), "1343.9");
        assert_eq!(round_significant(1.9899999999999998, 5), 1.99);
        assert_eq!(number_latex("1.5·10^20"), r"1.5 \cdot 10^{20}");
        for (value, step, expected) in [
            (3.0 * 0.1, 0.1, "0.3"),
            (-1.5, 0.5, "-1.5"),
            (20.0, 10.0, "20"),
            (3.0 * 1e-7, 1e-7, "3·10^-7"),
            (2_500_000.0, 500_000.0, "2.5·10^6"),
            (1_000_001.0, 1.0, "1.000001·10^6"),
            (1e-20, 1.0, "0"),
        ] {
            assert_eq!(tick_text(value, step), expected, "{value} {step}");
        }
    }
}
