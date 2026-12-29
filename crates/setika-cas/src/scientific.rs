//! `Standardform(tall; siffer)`: tallet som `a·10^n` med `1 ≤ |a| < 10`.
//!
//! Uten antall siffer skrives tallet ut nøyaktig, og det går bare når desimalutviklingen tar
//! slutt (`1200000`, `0.000023`, `1/8`). Med antall siffer avrundes til så mange gjeldende siffer,
//! etter skolens regel (5 eller mer runder opp, bort fra null). Et tall med eksakt verdi
//! avrundes på brøken, ikke på et flyttall.
//!
//! Svaret er en vanlig `a*10^n`. Eksponent 0 gir bare `a`. Visningen av tall ellers (B18)
//! endres ikke: den bruker tierpotens bare utenfor 10^-7 til 10^15.

use num_bigint::BigInt;
use num_rational::BigRational;
use num_traits::{One, Signed, Zero};
use setika_expr::{BinaryOp, EmptyEnv, Expr, Number, eval_f64, msg};

use crate::error::{CasError, Result, invalid};
use crate::node::Node;

/// Flere siffer enn et flyttall har, gir ikke mer informasjon, og eksakte tall med lengre
/// utvikling er ikke skolestoff.
const MAX_DIGITS: u8 = 15;

pub(crate) fn standard_form(value: &Expr, digits: Option<u8>) -> Result<Expr> {
    // Sifferantallet sjekkes før verdien, så `Standardform(0; 0)` ikke gir 0 (E62 (5)).
    if digits.is_some_and(|d| !(1..=MAX_DIGITS).contains(&d)) {
        return invalid(msg!("cas.standardFormDigitsRange", max = MAX_DIGITS));
    }
    if !value.free_symbols().is_empty() {
        return invalid(msg!("cas.expectedNumber"));
    }
    let node = crate::simplify::simplify(&crate::convert::from_expr(value)?)?;
    if let Node::Num(r) = &node {
        return from_rational(r, digits);
    }
    let exact = crate::convert::to_expr(&node)?;
    // Rot, π og andre tall uten ferdig brøk: de har ingen avsluttet utvikling.
    let Some(digits) = digits else { return invalid(msg!("cas.standardFormDigits")) };
    let v = match eval_f64(&exact, &EmptyEnv) {
        Ok(v) if v.is_finite() => v,
        _ => return invalid(msg!("cas.expectedNumber")),
    };
    // Flyttallets korteste desimaltekst som brøk, så `2.675` avrundes som tallet som er skrevet.
    match Number::decimal(v).and_then(|n| n.to_rational()) {
        Some(r) => {
            let out = from_rational(&r, Some(digits));
            // Verdien kom fra et flyttall, så svaret er alltid tilnærmet.
            crate::budget::mark_rounded();
            out
        }
        None => Err(CasError::Undefined),
    }
}

fn from_rational(r: &BigRational, digits: Option<u8>) -> Result<Expr> {
    if r.is_zero() {
        return Ok(Expr::int(0));
    }
    let negative = r.is_negative();
    let magnitude = r.abs();
    let (mantissa, exponent) = match digits {
        Some(d) => {
            let (mantissa, exponent) = round_to(&magnitude, d);
            // Som `Numerisk`: et avrundet tall er tilnærmet, også når det regnes videre med.
            if value_of(&mantissa, exponent) != magnitude {
                crate::budget::mark_rounded();
            }
            (mantissa, exponent)
        }
        None => exact_digits(&magnitude)?,
    };
    Ok(assemble(&mantissa, exponent, negative))
}

/// `r` avrundet til `digits` gjeldende siffer, for tall flyttallene ikke rommer (`0.5^2000`).
pub(crate) fn rounded(r: &BigRational, digits: u8) -> Expr {
    let (mantissa, exponent) = round_to(&r.abs(), digits);
    assemble(&mantissa, exponent, r.is_negative())
}

/// Tallet `d₀.d₁d₂…·10^exponent` som brøk.
fn value_of(digits: &str, exponent: i32) -> BigRational {
    let n: BigInt = digits.parse().unwrap_or_default();
    let shift = exponent - (digits.len() as i32 - 1);
    let ten = BigInt::from(10);
    match shift >= 0 {
        true => BigRational::from_integer(n * ten.pow(shift as u32)),
        false => BigRational::new(n, ten.pow(shift.unsigned_abs())),
    }
}

/// Antall desimaler i `r` når desimalutviklingen tar slutt.
pub(crate) fn places(r: &BigRational) -> Option<u32> {
    let mut denominator = r.denom().clone();
    let (mut twos, mut fives) = (0u32, 0u32);
    let (two, five) = (BigInt::from(2), BigInt::from(5));
    while (&denominator % &two).is_zero() {
        denominator /= &two;
        twos += 1;
    }
    while (&denominator % &five).is_zero() {
        denominator /= &five;
        fives += 1;
    }
    denominator.is_one().then_some(twos.max(fives))
}

/// Sifrene (uten etterfølgende nuller) og eksponenten til et tall som har en avsluttet
/// desimalutvikling.
fn exact_digits(r: &BigRational) -> Result<(String, i32)> {
    let Some(places) = places(r) else { return invalid(msg!("cas.standardFormDigits")) };
    let scaled = r * BigInt::from(10).pow(places);
    let text = scaled.to_integer().to_string();
    let exponent = text.len() as i32 - 1 - places as i32;
    Ok((text.trim_end_matches('0').to_owned(), exponent))
}

/// Sifrene og eksponenten til `r` avrundet til `digits` gjeldende siffer (5 eller mer runder opp).
fn round_to(r: &BigRational, digits: u8) -> (String, i32) {
    let ten = BigInt::from(10);
    // Eksponenten til første siffer: tallet av sifre i heltallsdelen, eller nuller etter komma.
    let mut exponent = leading_exponent(r);
    let scale = |exponent: i32| {
        let shift = i32::from(digits) - 1 - exponent;
        match shift >= 0 {
            true => r * ten.pow(shift as u32),
            false => r / ten.pow(shift.unsigned_abs()),
        }
    };
    let rounded = |x: BigRational| (x + BigRational::new(1.into(), 2.into())).floor().to_integer();
    let mut n = rounded(scale(exponent));
    // 9.96 avrundet til to siffer er 10, som er 1.0·10^1.
    if n >= ten.pow(u32::from(digits)) {
        exponent += 1;
        n = rounded(scale(exponent));
    }
    let text = n.to_string();
    (text.trim_end_matches('0').to_owned(), exponent)
}

/// `e` slik at `10^e ≤ r < 10^(e+1)`, for `r > 0`.
fn leading_exponent(r: &BigRational) -> i32 {
    // Antall biter gir eksponenten på én eller to nær; resten telles.
    let bits = r.numer().bits() as f64 - r.denom().bits() as f64;
    let mut e = (bits * std::f64::consts::LOG10_2).floor() as i32;
    let ten = |e: i32| BigRational::from_integer(BigInt::from(10)).pow(e);
    while *r < ten(e) {
        e -= 1;
    }
    while *r >= ten(e + 1) {
        e += 1;
    }
    e
}

/// `±a·10^n` av sifrene `d₀d₁d₂…` (første siffer foran komma).
fn assemble(digits: &str, exponent: i32, negative: bool) -> Expr {
    let digits = if digits.is_empty() { "0" } else { digits };
    let mantissa = match digits.len() {
        1 => Expr::Number(Number::Integer(digits.to_owned())),
        _ => {
            let text = format!("{}.{}", &digits[..1], &digits[1..]);
            let value = text.parse::<f64>().unwrap_or(f64::NAN);
            Expr::Number(Number::Decimal { value, text })
        }
    };
    let mantissa = if negative { Expr::negate(mantissa) } else { mantissa };
    if exponent == 0 {
        return mantissa;
    }
    let power = Expr::binary(BinaryOp::Pow, Expr::int(10), Expr::int(i64::from(exponent)));
    Expr::binary(BinaryOp::Mul, mantissa, power)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn text(e: &Expr) -> String {
        setika_expr::to_text(e)
    }

    fn form(input: &str, digits: Option<u8>) -> String {
        let e = setika_expr::parse(input).unwrap();
        text(&standard_form(&e, digits).unwrap())
    }

    #[test]
    fn exact_numbers_keep_every_digit() {
        assert_eq!(form("1200000", None), "1.2*10^6");
        assert_eq!(form("0.000023", None), "2.3*10^-5");
        assert_eq!(form("1/8", None), "1.25*10^-1");
        assert_eq!(form("-4500", None), "-4.5*10^3");
        assert_eq!(form("7.06", None), "7.06");
        assert_eq!(form("0", None), "0");
        assert_eq!(form("3000", None), "3*10^3");
    }

    #[test]
    fn digits_round_by_the_school_rule() {
        assert_eq!(form("123456", Some(3)), "1.23*10^5");
        assert_eq!(form("0.000125", Some(2)), "1.3*10^-4");
        assert_eq!(form("9.96", Some(2)), "1*10^1");
        assert_eq!(form("2.675", Some(3)), "2.68");
        assert_eq!(form("-1/3", Some(3)), "-3.33*10^-1");
        assert_eq!(form("sqrt(2)*10^8", Some(4)), "1.414*10^8");
    }

    #[test]
    fn unfinished_expansions_need_digits() {
        let one_third = setika_expr::parse("1/3").unwrap();
        assert!(standard_form(&one_third, None).is_err());
        let root = setika_expr::parse("sqrt(2)").unwrap();
        assert!(standard_form(&root, None).is_err());
        assert!(standard_form(&setika_expr::parse("x").unwrap(), Some(3)).is_err());
        assert!(standard_form(&one_third, Some(0)).is_err());
        assert!(standard_form(&one_third, Some(16)).is_err());
    }
}
