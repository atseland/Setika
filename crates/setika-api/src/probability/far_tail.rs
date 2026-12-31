//! Sannsynligheter som er nærmere 0 eller 1 enn `10^-1000`, men ikke lik (`Normalfordeling(0, 1, -80)`).
//!
//! Bare logaritmen av avstanden er kjent. Tallet har derfor ingen verdi som kan regnes videre med:
//! kallet blir stående i svaret og i radene under, vises som `≈ 0` eller `≈ 1`, og en sammenligning
//! avgjøres av fortegnet og logaritmen. Der det ikke går, er det en feil, aldri et erstatningstall.

use setika_expr::{BinaryOp, EmptyEnv, Expr, Message, Number, RelOp, UnaryOp, eval_f64, msg};
use setika_geo::Construction;

use super::cas::{called, number};
use crate::cas::engine;

/// Så mange desimaler skrives høyst for en sannsynlighet flyttallet runder til 0 eller 1.
pub(super) const MOST_PLACES: i32 = 1000;

/// Største eksponent en slik potens ganges ut med.
const MOST_FACTORS: u32 = 100;

/// Avstanden fra et tall: fortegnet og titallslogaritmen.
#[derive(Clone, Copy)]
struct Gap {
    positive: bool,
    log: f64,
}

impl Gap {
    /// Summen av to avstander. `None` når de er like store med hvert sitt fortegn, så langt
    /// logaritmene er kjent.
    fn plus(self, other: Gap) -> Option<Gap> {
        let (large, small) = if self.log >= other.log { (self, other) } else { (other, self) };
        // Begge kan være så små at heller ikke logaritmen er et tall.
        let apart = small.log - large.log;
        if large.positive == small.positive {
            let more = if apart.is_nan() { 0.0 } else { 10f64.powf(apart).ln_1p() };
            return Some(Gap { log: large.log + more / std::f64::consts::LN_10, ..large });
        }
        let noise = 1e-6 + 1e-9 * large.log.abs();
        (apart < -noise).then(|| Gap {
            log: large.log + (-10f64.powf(apart)).ln_1p() / std::f64::consts::LN_10,
            ..large
        })
    }

    fn times(self, factor: &Expr) -> Option<Gap> {
        let factor = Gap::of(factor)?;
        Some(Gap { positive: self.positive == factor.positive, log: self.log + factor.log })
    }

    /// Et kjent tall som ikke er 0, som avstand fra 0.
    fn of(number: &Expr) -> Option<Gap> {
        let is = |op| {
            setika_cas::decide(&Expr::relation(op, number.clone(), Expr::int(0))) == Some(true)
        };
        let positive = is(RelOp::Gt);
        (positive || is(RelOp::Lt)).then_some(())?;
        Some(Gap { positive, log: log_size(number)? })
    }
}

/// Titallslogaritmen til absoluttverdien av `e`, også når tallet er utenfor flyttallene
/// (`10^(-1500)`).
fn log_size(e: &Expr) -> Option<f64> {
    let number = eval_f64(e, &EmptyEnv).ok().filter(|v| v.is_normal());
    if let Some(number) = number {
        return Some(number.abs().log10());
    }
    match e {
        Expr::Number(Number::Integer(digits)) => log_digits(digits),
        Expr::Number(Number::Rational { num, den }) => Some(log_digits(num)? - log_digits(den)?),
        Expr::Unary { op: UnaryOp::Neg, expr } => log_size(expr),
        Expr::Binary { op: BinaryOp::Mul, lhs, rhs } => Some(log_size(lhs)? + log_size(rhs)?),
        Expr::Binary { op: BinaryOp::Div, lhs, rhs } => Some(log_size(lhs)? - log_size(rhs)?),
        Expr::Binary { op: BinaryOp::Pow, lhs, rhs } => {
            Some(log_size(lhs)? * eval_f64(rhs, &EmptyEnv).ok()?)
        }
        _ => None,
    }
}

/// Titallslogaritmen til et helt tall skrevet med `digits`.
fn log_digits(digits: &str) -> Option<f64> {
    let digits = digits.trim_start_matches('-');
    let (first, rest) = digits.split_at_checked(17).unwrap_or((digits, ""));
    Some(first.parse::<f64>().ok()?.log10() + rest.len() as f64)
}

/// `whole` pluss avstanden, når den ikke er 0.
struct Beside {
    whole: Expr,
    gap: Option<Gap>,
}

fn exact(e: &Expr) -> Option<Expr> {
    setika_cas::simplify(e).ok()
}

fn is_zero(e: &Expr) -> bool {
    *e == Expr::int(0)
}

impl Beside {
    fn plus(self, other: Beside) -> Option<Beside> {
        let gap = match (self.gap, other.gap) {
            (Some(a), Some(b)) => Some(a.plus(b)?),
            (a, b) => a.or(b),
        };
        Some(Beside { whole: exact(&Expr::binary(BinaryOp::Add, self.whole, other.whole))?, gap })
    }

    fn times(&self, other: &Beside) -> Option<Beside> {
        let part = |gap: Option<Gap>, factor: &Expr| match gap {
            Some(gap) if !is_zero(factor) => gap.times(factor).map(Some),
            _ => Some(None),
        };
        let gap = match (part(self.gap, &other.whole)?, part(other.gap, &self.whole)?) {
            (Some(a), Some(b)) => Some(a.plus(b)?),
            (None, None) => self
                .gap
                .zip(other.gap)
                .map(|(a, b)| Gap { positive: a.positive == b.positive, log: a.log + b.log }),
            (a, b) => a.or(b),
        };
        Some(Beside {
            whole: exact(&Expr::binary(BinaryOp::Mul, self.whole.clone(), other.whole.clone()))?,
            gap,
        })
    }

    /// Er avstanden fortsatt så liten at tallet kan vises som `whole`?
    fn close(self) -> Option<Beside> {
        self.gap.is_none_or(|g| g.log <= -f64::from(MOST_PLACES)).then_some(self)
    }

    /// Tallet som vises: `whole` når avstanden er borte i avrundingen. `10^(-1500)` ved siden av en
    /// større sannsynlighet er ikke svaret.
    fn shown(self) -> Option<Expr> {
        let hidden = match self.gap {
            Some(gap) if !is_zero(&self.whole) => gap.log < log_size(&self.whole)? - 15.0,
            _ => true,
        };
        hidden.then_some(self.whole)
    }

    /// Fortegnet til tallet.
    fn sign(&self) -> Option<i64> {
        let gap = match (is_zero(&self.whole), self.gap) {
            (true, None) => return Some(0),
            (true, Some(gap)) => gap,
            // Et tall som `10^(-1500)` kan selv være mindre enn avstanden.
            (false, Some(gap)) => Gap::of(&self.whole)?.plus(gap)?,
            (false, None) => Gap::of(&self.whole)?,
        };
        Some(if gap.positive { 1 } else { -1 })
    }
}

/// Avstanden kallet `e` ligger fra 0 eller 1, når den er mindre enn `10^-1000`.
fn far(e: &Expr, c: &Construction) -> Option<Beside> {
    let (command, args) = called(e, c)?;
    let (near_one, log) = command.beyond_float(&args)?;
    (log <= -f64::from(MOST_PLACES)).then(|| Beside {
        whole: Expr::int(i64::from(near_one)),
        gap: Some(Gap { positive: !near_one, log }),
    })
}

/// Har `e` en slik sannsynlighet i seg?
pub(crate) fn has_far_tail(e: &Expr, c: &Construction) -> bool {
    far(e, c).is_some() || e.children().into_iter().any(|child| has_far_tail(child, c))
}

fn value(e: &Expr, c: &Construction) -> Option<Beside> {
    if let Some(found) = far(e, c) {
        return Some(found);
    }
    if !has_far_tail(e, c) {
        return Some(Beside { whole: number(e, c)?, gap: None });
    }
    let found = match e {
        Expr::Unary { op: UnaryOp::Neg, expr } => value(expr, c)?.times(&whole(-1)),
        Expr::Binary { op: BinaryOp::Add, lhs, rhs } => value(lhs, c)?.plus(value(rhs, c)?),
        Expr::Binary { op: BinaryOp::Sub, lhs, rhs } => {
            value(lhs, c)?.plus(value(rhs, c)?.times(&whole(-1))?)
        }
        Expr::Binary { op: BinaryOp::Mul, lhs, rhs } => value(lhs, c)?.times(&value(rhs, c)?),
        Expr::Binary { op: BinaryOp::Div, lhs, rhs } if !has_far_tail(rhs, c) => {
            let below = number(rhs, c).filter(|n| !is_zero(n))?;
            let factor = exact(&Expr::binary(BinaryOp::Div, Expr::int(1), below))?;
            value(lhs, c)?.times(&Beside { whole: factor, gap: None })
        }
        Expr::Binary { op: BinaryOp::Pow, lhs, rhs } => {
            let power = eval_f64(rhs, &EmptyEnv).ok().filter(|n| n.fract() == 0.0)?;
            let base = value(lhs, c)?;
            (1.0..=f64::from(MOST_FACTORS)).contains(&power).then(|| {
                (1..power as u32).try_fold(whole(1).times(&base)?, |p, _| p.times(&base))
            })?
        }
        _ => None,
    };
    found?.close()
}

fn whole(n: i64) -> Beside {
    Beside { whole: Expr::int(n), gap: None }
}

fn unknown() -> Message {
    msg!("prob.beyondDigits")
}

/// Svaret `answer` med hver sammenligning av slike tall avgjort: sidene byttes med tall som står i
/// samme forhold. Et uttrykk med et slikt tall står som det er når det kan vises, ellers er det en
/// feil. Like ledd er trukket sammen, så `p - p` er 0 og `p/p` er 1.
pub(super) fn settled(answer: &Expr, c: &Construction) -> Result<Expr, Message> {
    if !has_far_tail(answer, c) {
        return Ok(answer.clone());
    }
    let sides = match answer {
        Expr::Relation { lhs, rhs, .. } | Expr::Equation { lhs, rhs, .. } => Some((lhs, rhs)),
        _ => None,
    };
    if let Some((lhs, rhs)) = sides
        && super::cas::is_constant(answer)
    {
        let gap = Expr::binary(BinaryOp::Sub, (**lhs).clone(), (**rhs).clone());
        let gap = exact(&gap).unwrap_or(gap);
        let sign = value(&gap, c).and_then(|v| v.sign()).ok_or_else(unknown)?;
        let mut sides = [Expr::int(sign), Expr::int(0)].into_iter();
        return Ok(answer.map_children(|_| sides.next().unwrap_or_else(|| Expr::int(0))));
    }
    let inner = engine::numeric_of(answer);
    if inner != answer && !engine::is_statement(inner) {
        return settled(inner, c);
    }
    // Sidene i et sammensatt utsagn, leddene i en liste, og vilkårene i `Hvis`.
    let split =
        matches!(answer, Expr::List(_) | Expr::Tuple(_) | Expr::Assign { params: None, .. })
            || engine::is_statement(answer)
            || matches!(answer, Expr::Call { .. }) && far(answer, c).is_none();
    if split && sides.is_none() {
        let settled = answer.try_map_children(|child| settled(child, c))?;
        return match settled {
            Expr::Call { .. } if has_far_tail(&settled, c) => Err(unknown()),
            settled => Ok(settled),
        };
    }
    let short = exact(answer).unwrap_or_else(|| answer.clone());
    if !has_far_tail(&short, c) {
        return Ok(short);
    }
    value(&short, c).and_then(Beside::shown).map(|_| short).ok_or_else(unknown)
}

/// Tallet som desimaltall når det ikke er helt: avstanden gjør det tilnærmet uansett.
fn in_decimals(number: Expr) -> Expr {
    match &number {
        Expr::Number(Number::Integer(_)) => number,
        _ => setika_cas::decimalize(&number, 15).unwrap_or(number),
    }
}

/// `answer` slik det vises: hvert uttrykk med en slik sannsynlighet er tallet det ligger ved. `None`
/// når det ikke er noen.
pub(crate) fn far_tail_shown(answer: &Expr, c: &Construction) -> Option<Expr> {
    fn go(e: &Expr, c: &Construction) -> Expr {
        match e {
            _ if !has_far_tail(e, c) => e.clone(),
            Expr::List(_) | Expr::Tuple(_) | Expr::Assign { .. } => {
                e.map_children(|child| go(child, c))
            }
            _ => value(e, c).and_then(Beside::shown).map_or_else(|| e.clone(), in_decimals),
        }
    }
    has_far_tail(answer, c).then(|| go(answer, c))
}

/// Er `answer` et desimaltall så stort at flyttallet ikke har alle sifrene?
pub(crate) fn beyond_float_digits(answer: &Expr) -> bool {
    let answer = answer.assigned_value().unwrap_or(answer);
    let answer = match answer {
        Expr::Unary { op: UnaryOp::Neg, expr } => expr,
        answer => answer,
    };
    matches!(answer, Expr::Number(Number::Decimal { value, .. }) if value.abs() >= 1e15)
}
