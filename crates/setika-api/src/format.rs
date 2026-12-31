//! Tall til visning, og tallet i et tallfelt.

use std::cell::Cell;

use setika_doc::{Language, Rounding, RoundingMode};
use setika_expr::format::{
    LEAST_LARGE_DIGITS, Precision, STANDARD_DECIMALS, decimals_power_digits, number_latex,
    number_text, round_decimals_text, trim_zeros,
};
use setika_expr::{BinaryOp, Expr, LanguageScope, Number, UnaryOp, language_scope};
use setika_geo::Construction;
use setika_geo::spreadsheet::parse_number;

use crate::{ErrorDto, ValueDto};

thread_local! {
    /// Dokumentets valg for visning av tall, satt av [`scope`].
    static ROUNDING: Cell<Option<Rounding>> = const { Cell::new(None) };
    static RADIANS: Cell<bool> = const { Cell::new(false) };
    /// Rundes en mantisse på standardform til n gjeldende siffer ([`round_standard_form`])? Av for
    /// et eksakt svar fra `Standardform(x)`, som beholder sifrene.
    static MANTISSA_DIGITS: Cell<bool> = const { Cell::new(true) };
}

/// Gjelder til verdien slippes; da kommer de forrige valgene tilbake.
#[must_use]
pub(crate) struct FormatScope(Option<Rounding>, bool, Option<LanguageScope>);

impl FormatScope {
    /// Skriv også ordene i svarene på dette språket så lenge verdien lever.
    pub(crate) fn in_language(mut self, language: Language) -> Self {
        self.2 = Some(language_scope(language.code()));
        self
    }
}

impl Drop for FormatScope {
    fn drop(&mut self) {
        ROUNDING.set(self.0);
        RADIANS.set(self.1);
    }
}

/// Vis tall med `rounding` (`None` er standardvisningen), og vinkler i radianer hvis `radians`.
pub(crate) fn scope(rounding: Option<Rounding>, radians: bool) -> FormatScope {
    FormatScope(ROUNDING.replace(rounding), RADIANS.replace(radians), None)
}

/// Skal vinkelobjekter vises i radianer?
pub(crate) fn radians() -> bool {
    RADIANS.get()
}

/// «2e-1 er lest som 2*10^(-1)»: sier fra at e-notasjon i `input` er en tierpotens og ikke har
/// Eulers tall i seg (B18, E38 (14)). `None` når inndataen ikke har noen.
pub(crate) fn scientific_note(input: &str) -> Option<ErrorDto> {
    let readings = setika_expr::scientific_readings(input);
    let list = readings
        .iter()
        .map(|(written, read)| format!("{written} = {read}"))
        .collect::<Vec<_>>()
        .join(", ");
    (!readings.is_empty())
        .then(|| setika_expr::msg!("cas.scientificReading", readings = list).into())
}

/// Tekst med full presisjon, til verdier som skal regnes videre med.
pub(crate) fn unrounded<T>(f: impl FnOnce() -> T) -> T {
    let _scope = scope(None, RADIANS.get());
    f()
}

/// Kjør `f` slik at en mantisse på standardform ikke rundes til gjeldende siffer: `Standardform(1234)`
/// er eksakt `1.234*10^3`, og et `=` står bare for et tall som har alle sifrene.
pub(crate) fn keep_mantissas<T>(f: impl FnOnce() -> T) -> T {
    let before = MANTISSA_DIGITS.replace(false);
    let out = f();
    MANTISSA_DIGITS.set(before);
    out
}

/// Tallet slik det står i et tallfelt: alle sifrene, uavhengig av dokumentets avrunding, så feltet
/// kan leses tilbake uten tap (grenser og parametre i sannsynlighetspanelet).
pub(crate) fn field_text(value: f64) -> String {
    unrounded(|| decimal_text(value))
}

/// Dokumentets nøyaktighet slik den gjelder her.
pub(crate) fn precision() -> Precision {
    match ROUNDING.get() {
        None => Precision::Standard,
        Some(Rounding { mode: RoundingMode::Standard, .. }) => Precision::StandardDecimals,
        Some(Rounding { mode: RoundingMode::SignificantFigures, digits }) => {
            Precision::Significant(digits)
        }
        Some(Rounding { mode: RoundingMode::Decimals, digits }) => Precision::Decimals(digits),
    }
}

/// Tallet i et tallfelt, likt for alle feltene (tabeller, sannsynlighet, dialoger): et datatall
/// slik regnearkcellene leser det (`2.5`, `−3`, `2e-3`), ellers et uttrykk som `sqrt(2)`. `None`
/// når teksten ikke kan leses eller regnes ut til et tall; uendelig kan være svaret.
pub(crate) fn field_value(c: &Construction, text: &str) -> Option<f64> {
    parse_number(text).or_else(|| c.eval(&c.parse(text.trim()).ok()?).ok()).filter(|v| !v.is_nan())
}

/// Uttrykket slik det vises: lange desimaltall rundes av etter dokumentets valg.
pub(crate) fn rounded_expr(expr: &Expr) -> Expr {
    let mut out = expr.clone();
    leave_out_ones(&mut out);
    if ROUNDING.get().is_some() {
        round_numbers(&mut out);
    }
    out
}

/// Uttrykket med alle desimaltall avrundet, også uten et valg i dokumentet.
pub(crate) fn short_expr(expr: &Expr) -> Expr {
    let mut out = expr.clone();
    leave_out_ones(&mut out);
    round_numbers(&mut out);
    out
}

/// Uttrykket til visning med små desimaltall (`0 < |v| < 10^-7`) på standardform, slik
/// `setika_expr::format` skriver tall: `3.978*10^-19`, ikke 18 nuller (runde 2: L2-C-7). Bare
/// for teksten; tallet motoren regner videre med, er det samme desimaltallet.
pub(crate) fn small_in_powers(expr: &Expr) -> Expr {
    let mut out = expr.clone();
    powers(&mut out);
    out
}

/// Et svar med `≈`, der heltall med flere sifre enn `digits` står på standardform med `digits`
/// gjeldende siffer når sifrene ikke kan stemme: nuller i stedet for de siste sifrene
/// (`21638510640`, regnet av et avrundet tall; runde 2: L2-C-3), eller flere sifre enn de 15 et
/// avrundet svar gir videre (`468225142717393209600`; E35 (6) og (7)). Bare tallene byttes, i
/// teksten og i LaTeX, så resten av linjen (`∨`, `når`) står som før.
pub(crate) fn rounded_whole_in_powers(value: &ValueDto, digits: u8) -> ValueDto {
    swap_whole(value, digits, |run, trimmed| {
        run.len() > usize::from(digits)
            && (trimmed <= usize::from(digits) || run.len() > LARGE_WHOLE)
    })
}

/// Heltall fra 10^15 i hele svaret skrives med tierpotens (B18: «Tierpotens skrives som 10^n»).
/// `exact`: eksakt modus, der sifrene står når tierpotensen ville tatt bort noen
/// (`2^60`); et tall med høyst `digits` gjeldende siffer er det samme tallet på begge former
/// (`3*10^20`). Numerisk modus avrunder til `digits` sifre. Bare visningen av hele svaret; det
/// motoren regner videre med, er uendret (forslag fra implementereren, B18-resten).
pub(crate) fn large_whole_in_powers(value: &ValueDto, digits: u8, exact: bool) -> ValueDto {
    swap_whole(value, digits, |run, trimmed| {
        run.len() > LARGE_WHOLE && (!exact || trimmed <= usize::from(digits))
    })
}

/// Heltall fra 10^15 (16 sifre) står med tierpotens i visningen.
const LARGE_WHOLE: usize = 15;

/// Bytter hvert helt tall som står alene i `value` og som `swap(sifre, sifre uten bakerste
/// nuller)` godtar, med standardform. Tall som ikke lar seg lese som flyttall, står som de er.
fn swap_whole(value: &ValueDto, digits: u8, accept: impl Fn(&str, usize) -> bool) -> ValueDto {
    let swap = |text: &str, latex: bool| {
        let mut out = String::with_capacity(text.len());
        let mut rest = text;
        while let Some(start) = rest.find(|c: char| c.is_ascii_digit()) {
            let end =
                rest[start..].find(|c: char| !c.is_ascii_digit()).map_or(rest.len(), |e| start + e);
            let run = &rest[start..end];
            out.push_str(&rest[..start]);
            // Et helt tall alene: ikke en del av et desimaltall, et navn eller en eksponent, og
            // ikke en nevner eller et grunntall, der `m*10^k` ville bundet feil (`x/1*10^12`).
            let before = out.chars().next_back();
            let operator = out.trim_end().chars().next_back();
            let after = rest[end..].trim_start().chars().next();
            // En indeks (`a_{1000000000000000}`) er en del av navnet (E38 (27)).
            let denominator =
                latex && (out.ends_with("}{") || out.ends_with("^{") || out.ends_with("_{"));
            let alone = !before.is_some_and(|c| c.is_alphanumeric() || matches!(c, '.' | '_'))
                && !operator.is_some_and(|c| matches!(c, '/' | '^'))
                && !after.is_some_and(|c| matches!(c, '.' | '^'))
                && !rest[end..].starts_with('.')
                && !denominator;
            let standard = (alone && accept(run, run.trim_end_matches('0').len()))
                .then(|| run.parse::<f64>().ok().filter(|v| v.is_finite()))
                .flatten()
                .and_then(|v| setika_cas::standard_form(v, digits))
                .map(|e| crate::cas::engine::shown(&e));
            match standard {
                Some(s) if latex => out.push_str(&s.latex),
                Some(s) => out.push_str(&s.text),
                None => out.push_str(run),
            }
            rest = &rest[end..];
        }
        out.push_str(rest);
        out
    };
    ValueDto { text: swap(&value.text, false), latex: swap(&value.latex, true) }
}

/// Tallet på standardform, med minus foran når `negative` er sant. Under det minste normale flyttallet
/// leses sifrene av teksten (#271).
fn small_standard_form(number: &Number, negative: bool) -> Option<Expr> {
    let value = number.to_f64();
    match value.abs() < f64::MIN_POSITIVE {
        true => setika_cas::standard_form_of(number, negative, 15),
        false => setika_cas::standard_form(if negative { -value } else { value }, 15),
    }
}

fn powers(expr: &mut Expr) {
    match expr {
        Expr::Number(number)
            if matches!(number, Number::Decimal { .. }) && number.to_f64().abs() < 1e-7 =>
        {
            // Sifrene står allerede avrundet i tallet; 15 siffer tar bare bort flyttallsstøy.
            if let Some(standard) = small_standard_form(number, false) {
                *expr = standard;
            }
        }
        // `-5*10^-9`, ikke `-(5*10^-9)`.
        Expr::Unary { op: UnaryOp::Neg, expr: inner }
            if let Expr::Number(number @ Number::Decimal { value, .. }) = &**inner
                && value.abs() < 1e-7
                && let Some(standard) = small_standard_form(number, true) =>
        {
            *expr = standard;
        }
        Expr::Unary { expr, .. } => powers(expr),
        Expr::Binary { lhs, rhs, .. }
        | Expr::Equation { lhs, rhs }
        | Expr::Relation { lhs, rhs, .. } => {
            powers(lhs);
            powers(rhs);
        }
        Expr::Call { args: items, .. } | Expr::List(items) | Expr::Tuple(items) => {
            items.iter_mut().for_each(powers);
        }
        Expr::Assign { pieces, .. } => {
            for piece in pieces {
                powers(&mut piece.value);
            }
        }
        _ => {}
    }
}

/// Gjeldende siffer i standardformen et desimaltall skrives med, når valget er desimaler og tallet
/// ikke kan vises slik; se [`decimals_power_digits`].
fn power_digits(value: f64) -> Option<u8> {
    decimals_power_digits(value, precision())
}

/// Tierpotensen i `10^k` med et helt tall `k`.
fn ten_power(expr: &Expr) -> Option<i64> {
    let Expr::Binary { op: BinaryOp::Pow, lhs, rhs } = expr else { return None };
    let whole = |e: &Expr| match e {
        Expr::Number(Number::Integer(text)) => text.parse::<i64>().ok(),
        _ => None,
    };
    if whole(lhs)? != 10 {
        return None;
    }
    match &**rhs {
        Expr::Unary { op: UnaryOp::Neg, expr } => whole(expr).map(|k| -k),
        other => whole(other),
    }
}

/// `m*10^k` med et desimaltall `m` (`3.435973837*10^10`) rundet til `n` gjeldende siffer når
/// valget er `n` desimaler eller `n` gjeldende siffer: svaret står alt på standardform, og der er
/// det sifrene som teller, ikke desimalene (E38 (28)). Rundingen følger tallets siffer, og et
/// mantisseskifte (`9.995*10^5` til `1*10^6`, ikke `10*10^5`) flytter eksponenten (E38 (29)).
fn round_standard_form(lhs: &Expr, rhs: &Expr) -> Option<Expr> {
    let precision = precision();
    if precision == Precision::Standard || !MANTISSA_DIGITS.get() {
        return None;
    }
    let k = ten_power(rhs)?;
    // Et stort tall med desimaler valgt står på standardform fordi regningen ikke bærer sifrene
    // foran desimalpunktet: minst tre gjeldende siffer, som D5 (PLs valg 2026-12-24, S18). Et lite
    // tall har så mange gjeldende siffer som desimaler.
    let n = match precision {
        Precision::Significant(n) => n,
        _ => {
            let n = precision.decimals().unwrap_or(STANDARD_DECIMALS);
            if k > 0 { n.max(LEAST_LARGE_DIGITS) } else { n }
        }
    };
    let (negative, value) = match lhs {
        Expr::Number(Number::Decimal { value, .. }) => (false, *value),
        Expr::Unary { op: UnaryOp::Neg, expr } => match &**expr {
            Expr::Number(Number::Decimal { value, .. }) => (true, *value),
            _ => return None,
        },
        _ => return None,
    };
    if !(1.0..10.0).contains(&value) {
        return None;
    }
    let (mantissa, shift) = setika_expr::format::scientific_parts(value, n.max(1));
    let mantissa = if mantissa.fract() == 0.0 {
        Expr::int(mantissa as i64)
    } else {
        Expr::Number(Number::decimal(mantissa)?)
    };
    let mantissa = if negative { Expr::negate(mantissa) } else { mantissa };
    let power = Expr::binary(BinaryOp::Pow, Expr::int(10), Expr::int(k + i64::from(shift)));
    Some(Expr::binary(BinaryOp::Mul, mantissa, power))
}

fn round_numbers(expr: &mut Expr) {
    match expr {
        Expr::Binary { op: BinaryOp::Mul, lhs, rhs }
            if let Some(standard) = round_standard_form(lhs, rhs) =>
        {
            *expr = standard;
        }
        // `Standardform(123456)` er eksakt `1.23456*10^5` ([`keep_mantissas`]).
        Expr::Binary { op: BinaryOp::Mul, rhs, .. }
            if !MANTISSA_DIGITS.get() && ten_power(rhs).is_some() => {}
        Expr::Number(Number::Decimal { value, .. })
            if let Some(digits) = power_digits(*value)
                && let Some(standard) = setika_cas::standard_form(*value, digits) =>
        {
            *expr = standard;
        }
        // `-1.23*10^5`, ikke `-(1.23*10^5)`.
        Expr::Unary { op: UnaryOp::Neg, expr: inner }
            if let Expr::Number(Number::Decimal { value, .. }) = **inner
                && let Some(digits) = power_digits(value)
                && let Some(standard) = setika_cas::standard_form(-value, digits) =>
        {
            *expr = standard;
        }
        Expr::Number(Number::Decimal { value, .. }) => {
            let text = decimal_text(*value);
            if let Ok(parsed @ Expr::Number(_)) = setika_expr::parse(&text) {
                *expr = parsed;
            }
        }
        Expr::Assign { pieces, .. } => {
            for piece in pieces {
                round_numbers(&mut piece.value);
            }
        }
        other => other.children_mut().into_iter().for_each(round_numbers),
    }
}

/// `x` for `1.00001*x`, `x/1.00001` og `x^1.00001` når tallet vises som 1: `1*x` ser ut som et ledd
/// eleven kan forkorte. Et tall ganget med et tall står.
fn leave_out_ones(expr: &mut Expr) {
    match *expr {
        // Vilkårene rundes ikke, se [`round_numbers`].
        Expr::Assign { ref mut pieces, .. } => {
            pieces.iter_mut().for_each(|piece| leave_out_ones(&mut piece.value));
        }
        ref mut other => other.children_mut().into_iter().for_each(leave_out_ones),
    }
    let Expr::Binary { op, lhs, rhs } = expr else { return };
    let kept = match op {
        BinaryOp::Mul => shown_as_one(lhs)
            .map(|negative| (&**rhs, negative))
            .or_else(|| shown_as_one(rhs).map(|negative| (&**lhs, negative))),
        BinaryOp::Div => shown_as_one(rhs).map(|negative| (&**lhs, negative)),
        BinaryOp::Pow => shown_as_one(rhs).filter(|negative| !negative).map(|_| (&**lhs, false)),
        _ => None,
    };
    let Some((kept, negative)) = kept.filter(|(kept, _)| !kept.free_symbols().is_empty()) else {
        return;
    };
    *expr = if negative { Expr::negate(kept.clone()) } else { kept.clone() };
}

/// Er `e` et desimaltall som vises som 1 eller -1? Svaret er om det er negativt.
fn shown_as_one(e: &Expr) -> Option<bool> {
    match e {
        Expr::Unary { op: UnaryOp::Neg, expr } => shown_as_one(expr).map(|negative| !negative),
        Expr::Number(Number::Decimal { value, .. }) => match decimal_text(*value).as_str() {
            "1" => Some(false),
            "-1" => Some(true),
            _ => None,
        },
        _ => None,
    }
}

/// Desimalene en koordinat fra pekeren har når én skjermpiksel er `units_per_px` enheter, så den
/// følger oppløsningen. To uten et kjent mål.
pub(crate) fn pixel_decimals(units_per_px: f64) -> u8 {
    if units_per_px.is_finite() && units_per_px > 0.0 {
        (-units_per_px.log10()).ceil().clamp(0.0, 12.0) as u8
    } else {
        2
    }
}

/// Verdensenheter per skjermpiksel når ingen har klikket ennå; gir to desimaler.
pub(crate) const UNKNOWN_PIXEL: f64 = 0.01;

/// En klikket eller dratt koordinat: tallet med færrest desimaler innenfor pikselen pekeren traff,
/// ellers rundet til [`pixel_decimals`]. Origo og de andre hele tallene ligger ofte mellom to
/// piksler, så uten dette ga klikket nærmest 0 koordinaten ±0.01 (#202).
pub(crate) fn pixel_coordinate(value: f64, units_per_px: f64) -> f64 {
    let decimals = pixel_decimals(units_per_px);
    // `+ 0.0` gjør -0 til 0.
    let at = |digits: u8| {
        let scale = 10f64.powi(digits.into());
        (value * scale).round() / scale + 0.0
    };
    // Midt mellom to piksler er like nær begge; tillegget tar avrundingsfeilen i utsnittet.
    let reach = units_per_px / 2.0 * (1.0 + 1e-9);
    (0..decimals).map(at).find(|v| (v - value).abs() <= reach).unwrap_or_else(|| at(decimals))
}

/// Desimaltekst med dokumentets nøyaktighet, se [`setika_expr::format`].
pub(crate) fn decimal_text(value: f64) -> String {
    number_text(value, precision())
}

fn decimal_latex(value: f64) -> String {
    number_latex(&decimal_text(value))
}

/// Koordinatene til et punkt eller en vektor slik de vises: en komponent som er mindre enn
/// `1e-12` av den største i samme punkt, er flyttallsstøy (`cos 90° = 6.1·10^-17`) og vises som 0.
/// Bare visningen rettes; verdien i konstruksjonen er den samme. En komponent skjules bare når den
/// også er under `1e-10` i seg selv: `(10^6, 10^-7)` og `(10^12, 1)` er ekte koordinater. Et tall
/// alene, og komponenter som er like små som resten av punktet, beholdes.
pub(crate) fn tidy_coordinates<const N: usize>(parts: [f64; N]) -> [f64; N] {
    let largest = parts.iter().filter(|v| v.is_finite()).fold(0.0_f64, |m, v| m.max(v.abs()));
    parts.map(
        |v| {
            if v.is_finite() && v.abs() < 1e-12 * largest && v.abs() < 1e-10 { 0.0 } else { v }
        },
    )
}

/// En utregnet verdi: ett tall, et punkt eller en liste.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Value {
    Number(f64),
    Tuple(Vec<Value>),
    Vector(Vec<Value>),
    List(Vec<Value>),
}

impl Value {
    pub(crate) fn dto(&self) -> ValueDto {
        ValueDto { text: self.text(), latex: self.latex() }
    }

    fn text(&self) -> String {
        let join = |v: &[Value]| v.iter().map(Value::text).collect::<Vec<_>>().join(", ");
        match self {
            Value::Number(n) => decimal_text(*n),
            Value::Vector(v) => format!("[{}]", join(v)),
            Value::Tuple(v) => format!("({})", join(v)),
            Value::List(v) => format!("{{{}}}", join(v)),
        }
    }

    fn latex(&self) -> String {
        // Hvert ledd får fortegnsgruppen for seg (`({-1.642}, 0.5)`), som i `setika_expr::to_latex`;
        // ellers la `fenced` den rundt hele innholdet (`({-1.642, 0.5})`).
        let signed = |v: &Value| match v.latex() {
            l if l.starts_with('-') => format!("{{{l}}}"),
            l => l,
        };
        let join = |v: &[Value]| v.iter().map(signed).collect::<Vec<_>>().join(", ");
        match self {
            Value::Number(n) => decimal_latex(*n),
            Value::Vector(v) => setika_expr::fenced("[", "]", &join(v)),
            Value::Tuple(v) => setika_expr::fenced("(", ")", &join(v)),
            Value::List(v) => setika_expr::fenced(r"\{", r"\}", &join(v)),
        }
    }
}

/// Tallet som uttrykk, avrundet til `decimals` desimaler, slik parseren ville laget det.
pub(crate) fn number_expr(value: f64, decimals: usize) -> Expr {
    let value = if value.is_finite() { value } else { 0.0 };
    let magnitude = value.abs();
    let text = trim_zeros(&round_decimals_text(magnitude, decimals)).to_owned();
    let number = if text.contains('.') {
        Number::Decimal { value: text.parse().unwrap_or(magnitude), text: text.clone() }
    } else {
        Number::Integer(text.clone())
    };
    let expr = Expr::Number(number);
    if value < 0.0 && text.chars().any(|c| ('1'..='9').contains(&c)) {
        Expr::negate(expr)
    } else {
        expr
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use setika_expr::to_text;

    #[test]
    fn field_value_accepts_percentage_expressions() {
        assert_eq!(field_value(&Construction::new(), "95 %"), Some(0.95));
    }

    /// E38 (27): en indeks er en del av navnet, i LaTeX som i teksten.
    #[test]
    fn indices_keep_their_digits() {
        let value = ValueDto {
            text: "a_1000000000000000 + 1".into(),
            latex: "a_{1000000000000000} + 1".into(),
        };
        let out = large_whole_in_powers(&value, 10, true);
        assert_eq!((out.text, out.latex), (value.text.clone(), value.latex.clone()));
        let out = rounded_whole_in_powers(&value, 10);
        assert_eq!((out.text, out.latex), (value.text, value.latex));
    }

    /// L2-C-3: bare tall som står alene, byttes; nevnere, grunntall og eksponenter står.
    #[test]
    fn rounded_whole_numbers_in_text() {
        let swap = |text: &str, latex: &str| {
            let value = ValueDto { text: text.into(), latex: latex.into() };
            let out = rounded_whole_in_powers(&value, 10);
            (out.text, out.latex)
        };
        assert_eq!(
            swap("x = -21638510640 ∨ x = 21638510640", "x = {-21638510640}"),
            (
                "x = -2.163851064*10^10 ∨ x = 2.163851064*10^10".into(),
                r"x = {-2.163851064 \cdot 10^{10}}".into()
            )
        );
        assert_eq!(
            swap("310268301700*x/1000000000000", r"\frac{310268301700 x}{1000000000000}"),
            (
                "3.102683017*10^11*x/1000000000000".into(),
                r"\frac{3.102683017 \cdot 10^{11} x}{1000000000000}".into()
            )
        );
        for kept in
            ["21638510640^2", "x^21638510640", "0.21638510640", "a_21638510640", "18518518351851"]
        {
            assert_eq!(swap(kept, kept).0, kept);
        }
    }

    #[test]
    fn decimals() {
        let cases = [
            (0.1 + 0.2, "0.3"),
            (2.0, "2"),
            (-1.5, "-1.5"),
            (std::f64::consts::PI, "3.141592654"),
            (1.0 / 3.0, "0.3333333333"),
            (1e20, "1·10^20"),
            (2.5e-9, "2.5·10^-9"),
            (f64::NAN, "?"),
            (f64::NEG_INFINITY, "-∞"),
        ];
        for (value, expected) in cases {
            assert_eq!(decimal_text(value), expected, "{value}");
        }
    }

    /// L3-C-2: støy ved siden av en vanlig koordinat vises som 0; ekte små tall beholdes.
    #[test]
    fn coordinate_noise_is_hidden_but_small_values_stay() {
        let text = |p: [f64; 2]| {
            let [x, y] = tidy_coordinates(p);
            format!("({}, {})", decimal_text(x), decimal_text(y))
        };
        assert_eq!(text([6.123233995736766e-17, 1.0]), "(0, 1)");
        assert_eq!(text([8.498308346e-16, -2.0]), "(0, -2)");
        assert_eq!(text([-4.440892098500626e-16, 2.0]), "(0, 2)");
        assert_eq!(text([2.0, -2.220_446_049_250_313e-16]), "(2, 0)");
        // Ekte små verdier: begge små, eller bare liten nok til å være et tall noen skrev.
        assert_eq!(text([1e-9, 3.0]), "(1·10^-9, 3)");
        assert_eq!(text([3e-14, 4e-14]), "(3·10^-14, 4·10^-14)");
        assert_eq!(text([0.0, 0.0]), "(0, 0)");
    }

    /// Codex-review: støy skjules bare når komponenten også er liten i seg selv.
    #[test]
    fn coordinate_noise_needs_absolute_smallness_too() {
        assert_eq!(tidy_coordinates([1e6, 1e-7]), [1e6, 1e-7]);
        assert_eq!(tidy_coordinates([1e12, 1.0]), [1e12, 1.0]);
        assert_eq!(tidy_coordinates([1e12, 1e-13]), [1e12, 0.0]);
        // Akkurat på den relative grensen er tallet ekte.
        assert_eq!(tidy_coordinates([1.0, 1e-12]), [1.0, 1e-12]);
    }

    #[test]
    fn chosen_rounding() {
        use RoundingMode::{Decimals, SignificantFigures};
        let cases = [
            (Decimals, 2, 1.0 / 3.0, "0.33"),
            (Decimals, 0, 2.7, "3"),
            (Decimals, 4, 2.0, "2"),
            (Decimals, 2, -0.001, "-1·10^-3"),
            (SignificantFigures, 3, 12345.6, "12300"),
            (SignificantFigures, 3, 0.000123456, "0.000123"),
            (SignificantFigures, 1, 9.7, "10"),
            (SignificantFigures, 2, std::f64::consts::PI, "3.1"),
        ];
        for (mode, digits, value, expected) in cases {
            let _scope = scope(Some(Rounding { mode, digits }), false);
            assert_eq!(decimal_text(value), expected, "{mode:?} {digits} {value}");
            assert_eq!(unrounded(|| decimal_text(1.0 / 3.0)), "0.3333333333");
        }
        assert_eq!(decimal_text(1.0 / 3.0), "0.3333333333");
    }

    #[test]
    fn chosen_rounding_takes_halves_up() {
        use RoundingMode::{Decimals, SignificantFigures};
        let cases = [
            (Decimals, 2, 1.0 / 8.0, "0.13"),
            (Decimals, 2, 1.005, "1.01"),
            (Decimals, 1, 0.25, "0.3"),
            (Decimals, 0, 0.5, "1"),
            (Decimals, 0, 2.5, "3"),
            (Decimals, 0, -2.5, "-3"),
            (SignificantFigures, 2, 0.125, "0.13"),
            (SignificantFigures, 2, 1.25, "1.3"),
        ];
        for (mode, digits, value, expected) in cases {
            let _scope = scope(Some(Rounding { mode, digits }), false);
            assert_eq!(decimal_text(value), expected, "{mode:?} {digits} {value}");
        }
    }

    #[test]
    fn numbers_look_parsed() {
        let cases = [(3.0, 2, "3"), (-0.25, 2, "-0.25"), (0.30000000000000004, 1, "0.3")];
        for (value, decimals, expected) in cases {
            let expr = number_expr(value, decimals);
            assert_eq!(to_text(&expr), expected);
            assert_eq!(setika_expr::parse(expected).unwrap(), expr);
        }
        assert_eq!(to_text(&number_expr(-0.001, 1)), "0");
        assert_eq!(to_text(&number_expr(0.125, 2)), "0.13");
    }
}
