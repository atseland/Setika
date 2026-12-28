//! Oppsummeringer av flere ledd, eksakt: `Sum`, `Produkt`, `Min`, `Maks`, `Snitt`, `Median`,
//! `Kvartil1`, `Kvartil3`, `Variasjonsbredde`, `Varians`, `Standardavvik` (og P-variantene) og `Antall`.
//!
//! Dette er den ene eksakte regnemåten. Listekommandoene, den symbolske motorens rekkeutvidelse
//! og alle navn som skrives på flere måter (`Maks`, `max`, `Max`) kommer hit; flyttallsversjonen
//! er [`setika_num::summarize`], og plassene medianen og kvartilene leses fra er felles
//! ([`setika_num::median_places`], [`setika_num::quartile_halves`]).

use std::cmp::Ordering;

use num_bigint::BigInt;
use num_rational::BigRational;
use num_traits::{One, Signed, ToPrimitive};
use setika_expr::commands::ListOp;
use setika_expr::{BinaryOp, Expr, msg};

use crate::convert;
use crate::error::{Result, invalid, unsupported};
use crate::node::{self, Node};
use crate::precise;
use crate::simplify::{sign_proven, simplify};

/// Et balansert tre, så lange summer ikke gir dype uttrykk.
pub fn balanced(op: BinaryOp, mut terms: Vec<Expr>) -> Option<Expr> {
    while terms.len() > 1 {
        let mut next = Vec::with_capacity(terms.len().div_ceil(2));
        let mut rest = terms.into_iter();
        while let Some(a) = rest.next() {
            next.push(match rest.next() {
                Some(b) => Expr::binary(op, a, b),
                None => a,
            });
        }
        terms = next;
    }
    terms.pop()
}

/// `items` i stigende rekkefølge etter nøklene: tallverdien og det eksakte uttrykket, først den
/// første nøkkelen, så den neste (koordinatene til et punkt). Flyttall skiller ikke alltid to
/// eksakte tall som ligger tett (`2^53` og `2^53 + 1`), så naboer som er like eller nesten like som
/// flyttall, ordnes eksakt ([`compare`]). Kan rekkefølgen ikke avgjøres, er svaret en feil (#209):
/// da ville `Variasjonsbredde` kunnet bli negativ. Innsettingen er lineær når flyttallene alt står
/// riktig.
pub fn sort_exact<T>(items: Vec<(Vec<(f64, Expr)>, T)>) -> Result<Vec<T>> {
    let mut sorted = items;
    sorted.sort_by(|a, b| {
        let pairs = a.0.iter().zip(&b.0);
        pairs.fold(Ordering::Equal, |o, (p, q)| o.then_with(|| p.0.total_cmp(&q.0)))
    });
    for i in 1..sorted.len() {
        let mut k = i;
        while k > 0 && less(&sorted[k].0, &sorted[k - 1].0)? {
            sorted.swap(k, k - 1);
            k -= 1;
        }
    }
    Ok(sorted.into_iter().map(|(_, item)| item).collect())
}

fn less(a: &[(f64, Expr)], b: &[(f64, Expr)]) -> Result<bool> {
    for (p, q) in a.iter().zip(b) {
        match compare(p, q) {
            Some(Ordering::Equal) => {}
            Some(order) => return Ok(order == Ordering::Less),
            None => return unsupported(msg!("list.orderUndecided")),
        }
    }
    Ok(false)
}

/// Rekkefølgen på tallinja: flyttallene når de er klart ulike, ellers fortegnet til den eksakte
/// differansen. `None` når den ikke kan avgjøres. Står det et navn igjen i uttrykket (`x(A)` der
/// `A` er et punkt i figuren), er flyttallet verdien, og det avgjør.
fn compare(a: &(f64, Expr), b: &(f64, Expr)) -> Option<Ordering> {
    let rough = a.0.total_cmp(&b.0);
    if a.1 == b.1 {
        return Some(Ordering::Equal);
    }
    if (a.0 - b.0).abs() > 1e-10 * a.0.abs().max(1.0) {
        return Some(rough);
    }
    if [a, b].iter().any(|(_, e)| !e.free_symbols().is_empty()) {
        return Some(rough);
    }
    let (p, q) = (convert::from_expr(&a.1).ok()?, convert::from_expr(&b.1).ok()?);
    let difference = simplify(&node::sub(p.clone(), q.clone())).ok()?;
    if let Some(sign) = sign_proven(&difference) {
        return Some(sign.cmp(&0));
    }
    let (x, y) = (precise::evaluate(&p)?, precise::evaluate(&q)?);
    let scale = x.abs().max(BigRational::one());
    if (&x - &y).abs() > scale / BigRational::from_integer(BigInt::one() << PROVEN_BITS) {
        return Some(x.cmp(&y));
    }
    // `sqrt(3 + 2*sqrt(2))` og `1 + sqrt(2)` er samme tall, men forenklingen ser det ikke alltid.
    let ((m, d), (n, e)) = (complexity(&p)?, complexity(&q)?);
    ((m + n).saturating_mul(d.saturating_mul(e)) <= PROVEN_BITS).then_some(Ordering::Equal)
}

/// Så mange biter av verdiene fra [`precise::evaluate`] brukes (`π` har 265 der).
const PROVEN_BITS: u64 = 250;

/// Bitene `b` og graden `d` til et uttrykk av brøker og røtter: er det ulikt null, er det større enn
/// omtrent `2^(-b·d)`, fordi produktet av de konjugerte er en brøk ulik null. To verdier som er like
/// med flere biter enn det, er samme tall. `None` for `π`, `e` og funksjoner.
fn complexity(node: &Node) -> Option<(u64, u64)> {
    match node {
        Node::Num(r) => Some((r.numer().bits() + r.denom().bits(), 1)),
        Node::Add(parts) | Node::Mul(parts) => {
            parts.iter().try_fold((0u64, 1u64), |(bits, degree), part| {
                let (b, d) = complexity(part)?;
                Some((bits.saturating_add(b + 1), degree.saturating_mul(d)))
            })
        }
        Node::Pow(base, exponent) => {
            let exponent = exponent.as_num()?;
            let (bits, degree) = complexity(base)?;
            let (p, q) = (exponent.numer().abs().to_u64()?, exponent.denom().to_u64()?);
            // En nevner er så liten som de konjugerte lar den være.
            let bits = if exponent.is_negative() { bits.saturating_mul(degree) } else { bits };
            Some((bits.saturating_mul(p), degree.saturating_mul(q)))
        }
        _ => None,
    }
}

/// Oppsummeringen `op` av `items` som et forenklet, eksakt uttrykk. `values` er tallverdien til
/// hvert ledd (like mange som leddene); de brukes bare til rekkefølgen for `Min`, `Maks`, `Median`,
/// kvartilene og `Variasjonsbredde` ([`sort_exact`]). Kaller må ha sjekket at alle leddene er tall.
pub fn reduce(op: ListOp, items: &[Expr], values: &[f64]) -> Result<Expr> {
    let n = items.len();
    if op == ListOp::Count {
        return Ok(Expr::int(n as i64));
    }
    let needed = match op {
        ListOp::Sum | ListOp::Product => 0,
        ListOp::DeviationSample | ListOp::VarianceSample => 2,
        _ => 1,
    };
    if n < needed {
        return invalid(msg!("list.tooFew"));
    }
    let add = |v: Vec<Expr>| balanced(BinaryOp::Add, v).unwrap_or_else(|| Expr::int(0));
    let over = |e: Expr, d: usize| Expr::binary(BinaryOp::Div, e, Expr::int(d as i64));
    let mean = || over(add(items.to_vec()), n);
    let order = || {
        sort_exact(
            values.iter().zip(items).map(|(v, e)| (vec![(*v, e.clone())], e.clone())).collect(),
        )
    };
    // Medianen av `count` ledd fra plass `from` i den sorterte rekken.
    let median_of =
        |sorted: &[Expr], from: usize, count: usize| match setika_num::median_places(from, count) {
            (k, None) => sorted[k].clone(),
            (k, Some(l)) => over(add(vec![sorted[k].clone(), sorted[l].clone()]), 2),
        };
    let variance = |divisor: usize| -> Result<Expr> {
        let middle = crate::simplify(&mean())?;
        let squares = items
            .iter()
            .map(|x| {
                let d = Expr::binary(BinaryOp::Sub, x.clone(), middle.clone());
                Expr::binary(BinaryOp::Pow, d, Expr::int(2))
            })
            .collect();
        Ok(over(add(squares), divisor))
    };
    let root = |e: Expr| Expr::call("sqrt", vec![e]);
    let exact = match op {
        ListOp::Sum => add(items.to_vec()),
        ListOp::Product => balanced(BinaryOp::Mul, items.to_vec()).unwrap_or(Expr::int(1)),
        ListOp::Min => order()?.swap_remove(0),
        ListOp::Max => order()?.swap_remove(n - 1),
        ListOp::Range => {
            let sorted = order()?;
            Expr::binary(BinaryOp::Sub, sorted[n - 1].clone(), sorted[0].clone())
        }
        ListOp::Mean => mean(),
        ListOp::Median => median_of(&order()?, 0, n),
        ListOp::Quartile1 | ListOp::Quartile3 => {
            let sorted = order()?;
            if n == 1 {
                sorted[0].clone()
            } else {
                let (lower, upper) = setika_num::quartile_halves(n);
                let (from, count) = if op == ListOp::Quartile1 { lower } else { upper };
                median_of(&sorted, from, count)
            }
        }
        ListOp::Variance => variance(n)?,
        ListOp::VarianceSample => variance(n - 1)?,
        ListOp::Deviation => root(variance(n)?),
        ListOp::DeviationSample => root(variance(n - 1)?),
        _ => return invalid(msg!("list.notSummary")),
    };
    crate::simplify(&exact)
}
