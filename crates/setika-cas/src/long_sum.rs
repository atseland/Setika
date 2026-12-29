//! Summer med mange ledd: eksakt så lenge leddene trekkes sammen (`Sum(k; k, 1, 1000)` er
//! `500500`), ellers desimaltall. En eksakt sum av flere hundre røtter eller sinusverdier kan
//! ingen lese, og den er for tung å regne videre med (D81).

use setika_expr::{BinaryOp, Expr, msg};
use setika_num::RunningSum;

use crate::budget;
use crate::convert;
use crate::decimal::decimal_expr;
use crate::error::{CasError, Result, unsupported};
use crate::numeric::{Value, reliable, underflows};
use crate::reduce::balanced;

/// Flest ledd et eksakt svar får ha.
pub const EXACT_TERMS: usize = 100;
/// Størst relativ feil i et ledd regnet med flyttall, med god margin.
const TERM_ERROR: f64 = 1e-14;
/// Flest gjeldende siffer i summen.
const DIGITS: i32 = 15;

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
    sum: RunningSum,
    /// Summen av størrelsene til leddene, som avgjør hvor mange siffer som er til å stole på.
    size: f64,
}

impl Decimal {
    fn add(&mut self, term: &Expr) -> Result<()> {
        let value = number(term)?;
        self.sum.add(value);
        self.size += value.abs();
        Ok(())
    }

    /// Summen ganget med `factor`, med de sifrene som er sikre. Leddene kan ha nullet ut hverandre:
    /// er ingen siffer sikre, er summen 0.
    fn times(&self, factor: f64) -> Result<Expr> {
        let value = self.sum.value() * factor;
        let error = self.size * factor.abs() * TERM_ERROR;
        if !value.is_finite() || !error.is_finite() {
            return unsupported(msg!("cas.decimalOutOfRange"));
        }
        budget::mark_approximated();
        if value.abs() <= error {
            return Ok(Expr::int(0));
        }
        let digits = (value.abs() / error).log10().floor() as i32;
        decimal_expr(value, digits.clamp(1, DIGITS) as u8)
    }
}

/// Verdien av et ledd. Et ledd som er mindre enn det minste flyttallet (`e^(-1000)`), er 0.
fn number(term: &Expr) -> Result<f64> {
    let node = convert::from_expr(term)?;
    if underflows(&node) {
        return Ok(0.0);
    }
    match reliable(&node) {
        Value::Good(v) if v.is_finite() => Ok(v),
        Value::Cancelled(_) => unsupported(msg!("cas.unreliableDecimal")),
        _ => unsupported(msg!("cas.decimalOutOfRange")),
    }
}

impl LongSum {
    /// Legg til et tall.
    pub fn add(&mut self, term: Expr) -> Result<()> {
        if let Some(decimal) = &mut self.decimal {
            return decimal.add(&term);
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
            Ok(total) if longest_chain(&total) <= EXACT_TERMS => {
                self.exact = vec![total];
                Ok(())
            }
            Ok(_) | Err(CasError::TooLarge) => self.use_decimals(),
            Err(e) => Err(e),
        }
    }

    fn use_decimals(&mut self) -> Result<()> {
        let mut decimal = Decimal::default();
        for term in std::mem::take(&mut self.exact) {
            decimal.add(&term)?;
        }
        self.decimal = Some(decimal);
        Ok(())
    }

    fn total(&self, factor: Option<&Expr>) -> Result<Expr> {
        let sum = balanced(BinaryOp::Add, self.exact.clone()).unwrap_or(Expr::int(0));
        crate::simplify(&match factor {
            Some(factor) => Expr::binary(BinaryOp::Mul, factor.clone(), sum),
            None => sum,
        })
    }

    /// Summen, ganget med tallet `factor`.
    pub fn finish(mut self, factor: Option<&Expr>) -> Result<Expr> {
        if self.decimal.is_none() {
            let total = self.total(factor)?;
            if self.exact.len() <= EXACT_TERMS || longest_chain(&total) <= EXACT_TERMS {
                return Ok(total);
            }
            self.use_decimals()?;
        }
        self.decimal.unwrap_or_default().times(factor.map_or(Ok(1.0), number)?)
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
