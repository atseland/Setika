//! Trappesummer og trapesmetoden: `NedreTrappesum(f; a, b, n)`, `ØvreTrappesum(f; a, b, n)` og
//! `Trapesmetoden(f; a, b, n)`. Intervallet fra `a` til `b` deles i `n` like brede deler, og
//! svaret er eksakt.
//!
//! Den nedre (øvre) summen bruker minste (største) verdi funksjonen har i hver del, ikke bare i
//! endene: topp- og bunnpunkter inne i en del tas med. En kontroll av noen punkter i hver del
//! gir feil heller enn et svar som ser riktig ut, når minste eller største verdi ikke ble funnet
//! (en knekk som i `abs(x)`).

use skolecas_expr::{BinaryOp, BindVar, EmptyEnv, Expr, eval_f64, msg};

use crate::PointKind;
use crate::error::{CasError, Result, invalid, unsupported};

/// Flest deler. Hver del er en forenkling, og summen skal ikke bli et uttrykk ingen kan lese.
pub(crate) const MAX_PARTS: u32 = 1000;

/// Punktene som prøves i hver del for å fange en minste eller største verdi som ikke ble funnet.
const PROBES: usize = 5;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Rule {
    Lower,
    Upper,
    Trapezoid,
}

pub(crate) fn step_sum(
    rule: Rule,
    f: &Expr,
    var: &str,
    (a, b): (&Expr, &Expr),
    parts: u32,
) -> Result<Expr> {
    let body = crate::function::body(f)?;
    let (from, to) = (number(a)?, number(b)?);
    if from >= to {
        return invalid(msg!("cas.stepSumInterval"));
    }
    if !(1..=MAX_PARTS).contains(&parts) {
        return invalid(msg!("cas.stepSumParts", max = MAX_PARTS));
    }
    let n = i64::from(parts);
    // En pol i intervallet gir ingen sum, og et intervall utenfor definisjonsmengden heller ikke.
    if crate::has_pole(f, var, from, to)? {
        return unsupported(msg!("cas.stepSumPole"));
    }
    for end in [a, b] {
        if !crate::in_domain(f, var, end)? {
            return unsupported(msg!("cas.stepSumDomain"));
        }
    }
    // Definisjonsmengden kan ha et hull mellom endene (`sqrt(x^2 - 1)` på `[-2, 2]`).
    if crate::has_domain_gap(f, var, from, to)? {
        return unsupported(msg!("cas.stepSumDomain"));
    }
    let width = Expr::binary(
        BinaryOp::Div,
        Expr::binary(BinaryOp::Sub, b.clone(), a.clone()),
        Expr::int(n),
    );
    let at = |i: i64| {
        let step = Expr::binary(BinaryOp::Mul, Expr::int(i), width.clone());
        crate::simplify(&Expr::binary(BinaryOp::Add, a.clone(), step))
    };
    let value_at = |x: &Expr| crate::substitute(body, var, x);
    let sum = |terms: Vec<Expr>| crate::balanced(BinaryOp::Add, terms).unwrap_or(Expr::int(0));
    let total = match rule {
        Rule::Trapezoid => {
            let mut terms = Vec::new();
            for i in 0..=n {
                let value = value_at(&at(i)?)?;
                let weight = if i == 0 || i == n { 1 } else { 2 };
                terms.push(Expr::binary(BinaryOp::Mul, Expr::int(weight), value));
            }
            Expr::binary(
                BinaryOp::Mul,
                Expr::binary(BinaryOp::Div, width.clone(), Expr::int(2)),
                sum(terms),
            )
        }
        Rule::Lower | Rule::Upper => {
            let critical = critical_points(f, var, from, to)?;
            let mut terms = Vec::new();
            for i in 0..n {
                let (left, right) = (at(i)?, at(i + 1)?);
                terms.push(extreme(rule, body, var, &left, &right, &critical, &value_at)?);
            }
            Expr::binary(BinaryOp::Mul, width, sum(terms))
        }
    };
    crate::simplify(&total)
}

fn number(e: &Expr) -> Result<f64> {
    match eval_f64(e, &EmptyEnv) {
        Ok(v) if v.is_finite() => Ok(v),
        _ => invalid(msg!("cas.expectedNumber")),
    }
}

/// `x`-verdiene til topp- og bunnpunkter i intervallet, som eksakte uttrykk.
fn critical_points(f: &Expr, var: &str, from: f64, to: f64) -> Result<Vec<Expr>> {
    let kinds = [PointKind::Maximum, PointKind::Minimum];
    let found = match crate::stationary_points(f, var, Some((from, to)), None, &kinds) {
        Ok(found) => found,
        // Uendelig mange (periodiske) punkter: funksjonen kan ikke leses av her.
        Err(CasError::Unsupported(_)) => return unsupported(msg!("cas.stepSumExtrema")),
        Err(e) => return Err(e),
    };
    Ok(found
        .into_iter()
        .filter_map(|(_, point)| match point {
            Expr::Tuple(mut xy) if xy.len() == 2 => Some(xy.swap_remove(0)),
            _ => None,
        })
        .collect())
}

/// Den minste (nedre) eller største (øvre) verdien funksjonen har fra `left` til `right`.
fn extreme(
    rule: Rule,
    body: &Expr,
    var: &str,
    left: &Expr,
    right: &Expr,
    critical: &[Expr],
    value_at: &dyn Fn(&Expr) -> Result<Expr>,
) -> Result<Expr> {
    let (lo, hi) = (number(left)?, number(right)?);
    let mut candidates = vec![left.clone(), right.clone()];
    for x in critical {
        let v = number(x)?;
        if v > lo && v < hi {
            candidates.push(x.clone());
        }
    }
    let better = |a: f64, b: f64| if rule == Rule::Lower { a < b } else { a > b };
    let mut best: Option<(f64, Expr)> = None;
    for x in &candidates {
        let value = value_at(x)?;
        let v = number(&value)?;
        if best.as_ref().is_none_or(|(w, _)| better(v, *w)) {
            best = Some((v, value));
        }
    }
    let (best_value, best_expr) = best.ok_or(CasError::Undefined)?;
    for k in 1..=PROBES {
        let x = lo + (hi - lo) * k as f64 / (PROBES + 1) as f64;
        let env = BindVar { name: var, value: x, parent: &EmptyEnv };
        if let Ok(v) = eval_f64(body, &env)
            && v.is_finite()
            && better(v, best_value)
            && (v - best_value).abs() > 1e-9 * (1.0 + best_value.abs())
        {
            return unsupported(msg!("cas.stepSumExtrema"));
        }
    }
    Ok(best_expr)
}
