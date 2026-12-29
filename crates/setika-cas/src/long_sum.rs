//! Summer med mange ledd: eksakt så lenge leddene trekkes sammen (`Sum(k; k, 1, 1000)` er
//! `500500`), ellers desimaltall. En eksakt sum av flere hundre røtter eller sinusverdier kan
//! ingen lese, og den er for tung å regne videre med (D81).

use setika_expr::{BinaryOp, Expr, msg};
use setika_num::RunningSum;

use crate::budget;
use crate::convert;
use crate::decimal::decimal_expr;
use crate::error::{CasError, Result, unsupported};
use crate::node::Node;
use crate::numeric::{Value, reliable, trusted_digits, underflows};
use crate::reduce::balanced;
use crate::simplify::simplify;

/// Flest ledd et eksakt svar får ha.
pub const EXACT_TERMS: usize = 100;
/// Størst relativ feil i et ledd regnet med flyttall, med god margin.
const TERM_ERROR: f64 = 1e-14;
/// Flest gjeldende siffer i summen.
const DIGITS: i32 = 15;
/// Er færre siffer sikre, trekkes leddene sammen før det regnes videre.
const ENOUGH_DIGITS: i32 = 6;
/// Er færre siffer sikre også da, får summen ingen verdi.
const FEWEST_DIGITS: i32 = 3;
/// Største feil i en sum som står som 0: `Trapesmetoden(sin(x); 0, 2π, 720)` er 0, men det lar seg
/// ikke vise eksakt.
const ZERO_ERROR: f64 = 1e-9;

/// Antall ledd i den lengste summen eller faktorer i det lengste produktet i uttrykket; 1 når det
/// ikke har noen.
pub fn longest_chain(expr: &Expr) -> usize {
    fn is_sum(op: BinaryOp) -> Option<bool> {
        match op {
            BinaryOp::Add | BinaryOp::Sub => Some(true),
            BinaryOp::Mul | BinaryOp::Div => Some(false),
            _ => None,
        }
    }
    // Leddene i kjeden `expr` hører til. Hvert ledd måles for seg i `longest`.
    fn links(expr: &Expr, sum: bool, longest: &mut usize) -> usize {
        match expr {
            Expr::Binary { op, lhs, rhs } if is_sum(*op) == Some(sum) => {
                links(lhs, sum, longest) + links(rhs, sum, longest)
            }
            link => {
                *longest = longest_chain(link).max(*longest);
                1
            }
        }
    }
    if let Expr::Binary { op, .. } = expr
        && let Some(sum) = is_sum(*op)
    {
        let mut longest = 1;
        return links(expr, sum, &mut longest).max(longest);
    }
    expr.children().into_iter().map(longest_chain).max().unwrap_or(1)
}

/// En sum av tall som bygges ledd for ledd.
#[derive(Debug, Default)]
pub struct LongSum {
    /// Summen så langt og leddene som ikke er lagt til ennå. Tom når summen regnes i desimaltall.
    exact: Vec<Expr>,
    decimal: Option<Decimal>,
}

#[derive(Debug, Default)]
struct Decimal {
    /// Leddene, for når de nuller ut hverandre ([`Decimal::cancelled`]).
    terms: Vec<Node>,
    sum: RunningSum,
    /// Summen av det hvert ledd kan være feil, som avgjør hvor mange siffer som er til å stole på.
    error: f64,
}

impl Decimal {
    fn new(terms: Vec<Node>) -> Result<Decimal> {
        let mut decimal = Decimal::default();
        terms.into_iter().try_for_each(|term| decimal.add(term))?;
        Ok(decimal)
    }

    /// Leddene i summen `total`.
    fn of(total: &Expr) -> Result<Decimal> {
        Decimal::new(match convert::from_expr(total)? {
            Node::Add(terms) => terms,
            term => vec![term],
        })
    }

    fn add(&mut self, term: Node) -> Result<()> {
        let (value, error) = number(&term)?;
        self.sum.add(value);
        self.error += error;
        self.terms.push(term);
        Ok(())
    }

    /// Summen ganget med `factor`, med de sifrene som er sikre. `None` når færre enn `least` er det.
    fn times(&self, factor: Option<&Expr>, least: i32) -> Result<Option<Expr>> {
        let factor = scale(factor)?;
        let value = self.sum.value() * factor;
        let error = self.error * factor.abs();
        if !value.is_finite() || !error.is_finite() {
            return unsupported(msg!("cas.decimalOutOfRange"));
        }
        if value == 0.0 {
            return Ok(None);
        }
        // Uten feil i leddene er alle sifrene sikre.
        let digits = (value.abs() / error).log10().floor().min(f64::from(DIGITS)) as i32;
        if digits < least {
            return Ok(None);
        }
        budget::mark_approximated();
        decimal_expr(value, digits as u8).map(Some)
    }

    /// Summen når leddene har nullet ut hverandre: de trekkes sammen eksakt før det regnes videre.
    fn cancelled(self, factor: Option<&Expr>) -> Result<Expr> {
        let terms = self.terms.iter().map(convert::to_expr).collect::<Result<_>>()?;
        let rest = match simplified(&balanced(BinaryOp::Add, terms).unwrap_or(Expr::int(0))) {
            Ok(Node::Add(terms)) if terms.len() > EXACT_TERMS => Decimal::new(terms)?,
            Ok(total) => return product(factor, convert::to_expr(&total)?),
            Err(CasError::TooLarge) => self,
            Err(e) => return Err(e),
        };
        if let Some(value) = rest.times(factor, FEWEST_DIGITS)? {
            return Ok(value);
        }
        let error = rest.error * scale(factor)?.abs();
        if error > 0.0 && error <= ZERO_ERROR {
            budget::mark_approximated();
            return Ok(Expr::int(0));
        }
        unsupported(msg!("cas.unreliableDecimal"))
    }
}

/// Verdien av et ledd og hvor mye den kan være feil. Et ledd som er mindre enn det minste
/// flyttallet (`e^(-1000)`), er 0.
fn number(term: &Node) -> Result<(f64, f64)> {
    measured(term).or_else(|error| {
        // `sin(360π/360)` og `sin(1)^2 + cos(1)^2 - 1` er støy til de er forenklet.
        let simpler = simplified(&convert::to_expr(term)?)?;
        if simpler == *term { Err(error) } else { measured(&simpler) }
    })
}

fn measured(term: &Node) -> Result<(f64, f64)> {
    if term.is_zero() || underflows(term) {
        return Ok((0.0, 0.0));
    }
    match reliable(term) {
        // 0 i flyttall for noe som ikke er 0 (`ln(1 + 10^-20)`): sifrene er borte.
        Value::Cancelled(_) | Value::Good(0.0) => unsupported(msg!("cas.unreliableDecimal")),
        Value::Good(v) if v.is_finite() => {
            let digits = i32::from(trusted_digits(term, DIGITS as u8)?);
            Ok((v, v.abs() * 10f64.powi(-digits).max(TERM_ERROR)))
        }
        _ => unsupported(msg!("cas.decimalOutOfRange")),
    }
}

fn simplified(expr: &Expr) -> Result<Node> {
    budget::run(&[expr], || simplify(&convert::from_expr(expr)?))
}

/// Verdien av faktoren foran summen.
fn scale(factor: Option<&Expr>) -> Result<f64> {
    match factor {
        Some(factor) => number(&convert::from_expr(factor)?).map(|(value, _)| value),
        None => Ok(1.0),
    }
}

fn product(factor: Option<&Expr>, sum: Expr) -> Result<Expr> {
    crate::simplify(&match factor {
        Some(factor) => Expr::binary(BinaryOp::Mul, factor.clone(), sum),
        None => sum,
    })
}

impl LongSum {
    /// Legg til et tall.
    pub fn add(&mut self, term: Expr) -> Result<()> {
        if let Some(decimal) = &mut self.decimal {
            return decimal.add(convert::from_expr(&term)?);
        }
        self.exact.push(term);
        match self.exact.len() > 2 * EXACT_TERMS {
            true => self.settle(),
            false => Ok(()),
        }
    }

    /// Trekk sammen leddene. Er det fortsatt for mange, regnes resten i desimaltall.
    fn settle(&mut self) -> Result<()> {
        match self.total(None) {
            Ok(total) if longest_chain(&total) <= EXACT_TERMS => self.exact = vec![total],
            Ok(total) => self.decimal = Some(Decimal::of(&total)?),
            Err(CasError::TooLarge) => self.decimal = Some(self.terms()?),
            Err(e) => return Err(e),
        }
        Ok(())
    }

    fn total(&self, factor: Option<&Expr>) -> Result<Expr> {
        product(factor, balanced(BinaryOp::Add, self.exact.clone()).unwrap_or(Expr::int(0)))
    }

    /// Leddene slik de ble lagt til, som desimaltall.
    fn terms(&self) -> Result<Decimal> {
        Decimal::new(self.exact.iter().map(convert::from_expr).collect::<Result<_>>()?)
    }

    /// Summen, ganget med tallet `factor`.
    pub fn finish(self, factor: Option<&Expr>) -> Result<Expr> {
        let (decimal, factor) = match self.decimal {
            Some(decimal) => (decimal, factor),
            None => match self.total(factor) {
                Ok(total)
                    if self.exact.len() <= EXACT_TERMS || longest_chain(&total) <= EXACT_TERMS =>
                {
                    return Ok(total);
                }
                Ok(total) => (Decimal::of(&total)?, None),
                Err(CasError::TooLarge) => (self.terms()?, factor),
                Err(e) => return Err(e),
            },
        };
        match decimal.times(factor, ENOUGH_DIGITS)? {
            Some(value) => Ok(value),
            None => decimal.cancelled(factor),
        }
    }
}

#[cfg(test)]
mod tests {
    use setika_expr::parse;

    use super::*;

    fn sum(count: i64, term: impl Fn(i64) -> String) -> (String, bool) {
        budget::set_approximated(budget::Approximation::Exact);
        let mut sum = LongSum::default();
        for k in 1..=count {
            sum.add(parse(&term(k)).unwrap()).unwrap();
        }
        let total = sum.finish(None).unwrap();
        (setika_expr::to_text(&total), budget::peek_approximated() != budget::Approximation::Exact)
    }

    #[test]
    fn terms_that_combine_stay_exact() {
        assert_eq!(sum(1000, |k| k.to_string()), ("500500".to_owned(), false));
        assert_eq!(sum(1000, |k| format!("{k}*π")), ("500500*π".to_owned(), false));
        assert_eq!(
            sum(300, |k| format!("{k}*sqrt(2) - 1")),
            ("45150*sqrt(2) - 300".to_owned(), false)
        );
    }

    #[test]
    fn many_different_terms_give_a_decimal() {
        assert!(!sum(100, |k| format!("sin({k})")).1);
        // Summen av sin(k) for k = 1 … n er sin(n/2)·sin((n + 1)/2)/sin(1/2).
        for n in [101_i64, 250, 1000] {
            let (text, approximate) = sum(n, |k| format!("sin({k})"));
            let half = n as f64 / 2.0;
            let expected = half.sin() * (half + 0.5).sin() / 0.5_f64.sin();
            assert!(approximate, "{n}");
            assert!((text.parse::<f64>().unwrap() - expected).abs() < 1e-11, "{n}: {text}");
        }
    }

    #[test]
    fn tiny_terms_count_as_zero() {
        let (text, approximate) = sum(400, |k| format!("e^(-{k}^2)"));
        assert!(approximate);
        assert!((text.parse::<f64>().unwrap() - 0.386_318_602_413_326).abs() < 1e-13, "{text}");
    }

    /// Leddene nuller ut hverandre: det som er igjen, regnes riktig, og null er eksakt.
    #[test]
    fn cancelled_terms_are_added_exactly_first() {
        let (text, approximate) = sum(300, |k| format!("10^16*(-1)^{k} + ln({k} + 1)"));
        assert!(approximate);
        let expected: f64 = (1..=300).map(|k| f64::from(k + 1).ln()).sum();
        assert!((text.parse::<f64>().unwrap() - expected).abs() < 1e-9, "{text}");
        assert_eq!(
            sum(403, |k| format!("({k} - 202)*ln(abs({k} - 202) + 2)")),
            ("0".into(), false)
        );
    }

    /// Leddene nuller ut hverandre, men det lar seg ikke vise eksakt.
    #[test]
    fn a_sum_that_is_zero_within_the_error_is_zero() {
        let (text, approximate) = sum(600, |k| match k {
            1..=300 => format!("sin({k})"),
            _ => format!("-2*sin({0}/2)*cos({0}/2)", k - 300),
        });
        assert_eq!((text.as_str(), approximate), ("0", true));
        // Et ledd som er støy til det er forenklet.
        let term = convert::from_expr(&parse("sin(1)^2 + cos(1)^2 - 1").unwrap()).unwrap();
        assert_eq!(number(&term).unwrap(), (0.0, 0.0));
    }

    /// `ln(1 + k/10^20)` er 0 i flyttall, men ikke 0. Da er det ingen sifre å vise.
    #[test]
    fn lost_digits_give_no_value() {
        let mut sum = LongSum::default();
        let total = (1..=150)
            .try_for_each(|k| sum.add(parse(&format!("10^20*ln(1 + {k}/10^20)")).unwrap()))
            .and_then(|()| sum.finish(None));
        let Err(error) = total else { panic!("{total:?}") };
        assert_eq!(error.message().code, "cas.unreliableDecimal");
    }

    /// Ledd som nuller ut hverandre, gir 0, ikke støy fra avrundingen.
    #[test]
    fn cancelled_terms_give_zero() {
        let mut sum = LongSum::default();
        for k in 1..=150 {
            sum.add(parse(&format!("ln({k} + 1/3)")).unwrap()).unwrap();
        }
        for k in 1..=150 {
            sum.add(parse(&format!("-ln({k} + 1/3)")).unwrap()).unwrap();
        }
        assert_eq!(setika_expr::to_text(&sum.finish(None).unwrap()), "0");
    }
}
