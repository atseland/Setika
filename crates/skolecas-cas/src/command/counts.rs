//! Antall ledd som ukjent i `Løs` (L2-C-1): `Løs(Sum(2k; k, 1, n) = 110; n)`.
//!
//! Den lukkede formen av en rekke med bokstav i grensen (`n(n + 1)`) er et polynom som også har
//! negative og ikke-hele røtter, men rekken er bare definert når grensen er et helt tall fra
//! `nedre − 1` (tom sum) og oppover. Rekkekallene leses før de regnes ut: grensen legges til
//! oppgaven, og løsningene der grensen ikke er et helt tall, tas bort.
//!
//! Grensen kan være et uttrykk (`2n`, `n − 1`; runde 2: L2-C-1). Da er det grensen som må være et
//! helt tall, ikke den ukjente: ledd nummer 2n = 11 gir n = 11/2 (rettingsrunde 1).

use skolecas_expr::{BinaryOp, EmptyEnv, Expr, RelOp, eval_f64, msg};

use super::{Command, command, lookup};
use crate::condition::WHEN;
use crate::convert;
use crate::error::{CasError, Result, unsupported};
use crate::school::Helper;
use crate::solve::Solution;

/// En grense i en rekke som avhenger av en bokstav (`n`, `2n`, `n − 1`), med minste verdi
/// rekken er definert for.
#[derive(Clone)]
pub(super) struct Count {
    pub(super) bound: Expr,
    pub(super) least: i64,
}

/// Grensene i rekkene i `e` som inneholder en bokstav (`n` i `Sum(2k; k, 1, n)`).
pub(super) fn counted(e: &Expr, out: &mut Vec<Count>) {
    if let Expr::Call { name, args } = e
        && let Some((op, _)) = lookup(name)
    {
        match command(op) {
            Command::Sum => {
                let flat = skolecas_expr::commands::series_arguments(args);
                if let Some([_, Expr::Symbol(k), from, to]) = flat.as_deref()
                    && !to.free_symbols().is_empty()
                    && !to.free_symbols().contains(k)
                    && let Ok(from) = eval_f64(from, &EmptyEnv)
                    && from.fract() == 0.0
                    && from.abs() < 1e9
                {
                    out.push(Count { bound: to.clone(), least: from as i64 - 1 });
                }
            }
            Command::School(
                Helper::ArithmeticSum
                | Helper::GeometricSum
                | Helper::ArithmeticTerm
                | Helper::GeometricTerm,
            ) => {
                if let [_, _, n] = args.as_slice()
                    && !n.free_symbols().is_empty()
                {
                    out.push(Count { bound: n.clone(), least: 1 });
                }
            }
            _ => {}
        }
    }
    for c in e.children() {
        counted(c, out);
    }
}

/// Navnene i grensene [`counted`] leser i `e` (`m` og `n` i `Sum(k; k, 1, m*n)`). Den som kjenner
/// verdiene, setter dem inn før `Løs` kontrollerer grensen (T4-G-3).
pub fn counted_names(e: &Expr) -> std::collections::BTreeSet<String> {
    let mut out = Vec::new();
    counted(e, &mut out);
    out.iter().flat_map(|c| c.bound.free_symbols()).collect()
}

/// Oppgaven med grensene på antallet lagt til: `Sum(…) = 110` blir `Sum(…) = 110 og n ≥ 0`.
/// Er det et system av ulikheter (`Løs(a < b, c > d)`), får grensene stå som egne ledd.
pub(super) fn bounded(first: &Expr, counts: &[Count]) -> Expr {
    if let Expr::List(items) = first {
        let bounds =
            counts.iter().map(|c| Expr::relation(RelOp::Ge, c.bound.clone(), Expr::int(c.least)));
        return Expr::List(items.iter().cloned().chain(bounds).collect());
    }
    counts.iter().fold(first.clone(), |acc, c| {
        let bound = Expr::relation(RelOp::Ge, c.bound.clone(), Expr::int(c.least));
        Expr::binary(BinaryOp::And, acc, bound)
    })
}

/// `c·b^(f(n)) = d` med et negativt tall `b` og antallet `n` bare i eksponenten, skrevet som
/// `f(n) = m` når `b^m = d/c` for et helt tall `m`. Et negativt grunntall er bare definert for
/// hele eksponenter (`2·(−3)^(n−1) = −54` gir `n − 1 = 3`), og løseren tar ikke slike potenser.
/// `None` når likningen har en annen form eller ingen hel `m` passer.
pub(super) fn negative_base(equation: &Expr, var: &str) -> Option<Expr> {
    const STAND_IN: &str = "Zpow";
    let Expr::Equation { lhs, rhs } = equation else { return None };
    if !rhs.free_symbols().is_empty() {
        return None;
    }
    let mut found: Vec<(Expr, Expr)> = Vec::new();
    fn collect(e: &Expr, var: &str, out: &mut Vec<(Expr, Expr)>) {
        if let Expr::Binary { op: BinaryOp::Pow, lhs, rhs } = e
            && lhs.free_symbols().is_empty()
            && rhs.free_symbols().contains(var)
        {
            out.push(((**lhs).clone(), (**rhs).clone()));
            return;
        }
        e.children().into_iter().for_each(|c| collect(c, var, out));
    }
    collect(lhs, var, &mut found);
    let [(base, exponent)] = found.as_slice() else { return None };
    let base_value = eval_f64(base, &EmptyEnv).ok().filter(|b| *b < 0.0)?;
    let power = Expr::binary(BinaryOp::Pow, base.clone(), exponent.clone());
    let alone = convert::replace(lhs, &|x| *x == power, &Expr::symbol(STAND_IN));
    if alone.free_symbols().iter().any(|s| s != STAND_IN) {
        return None;
    }
    let q = match crate::solve(&Expr::equation(alone, (**rhs).clone()), &[STAND_IN.to_owned()])
        .ok()?
        .as_slice()
    {
        [Solution::Values { values, exact: true, conditions }]
            if conditions.is_empty() && matches!(values.as_slice(), [(n, _)] if n == STAND_IN) =>
        {
            values[0].1.clone()
        }
        _ => return None,
    };
    let q_value = eval_f64(&q, &EmptyEnv).ok().filter(|q| q.is_finite() && *q != 0.0)?;
    let m = (q_value.abs().ln() / base_value.abs().ln()).round();
    if !m.is_finite() || m.abs() > 1000.0 {
        return None;
    }
    let m = Expr::int(m as i64);
    let holds = Expr::equation(Expr::binary(BinaryOp::Pow, base.clone(), m.clone()), q);
    (crate::decide(&holds) == Some(true)).then(|| Expr::equation(exponent.clone(), m))
}

/// Er `value` et helt tall? Avgjort eksakt; `None` når det ikke kan avgjøres.
fn is_whole(value: &Expr) -> Option<bool> {
    if let Some(n) = convert::from_expr(value).ok().and_then(|n| n.as_num().cloned()) {
        return Some(n.is_integer());
    }
    let v = eval_f64(value, &EmptyEnv).ok().filter(|v| v.is_finite())?;
    crate::decide(&Expr::equation(value.clone(), Expr::int(v.round() as i64)))
}

/// Er `var = value` et gyldig antall: hver grense er et helt tall, minst den minste verdien.
/// `None` når det ikke kan avgjøres.
fn valid(var: &str, value: &Expr, counts: &[Count]) -> Result<Option<bool>> {
    let mut known = true;
    for c in counts {
        let bound = crate::substitute(&c.bound, var, value)?;
        if !bound.free_symbols().is_empty() {
            return unsupported(msg!("cas.countWithParameters"));
        }
        let least = Expr::relation(RelOp::Ge, bound.clone(), Expr::int(c.least));
        match (is_whole(&bound), crate::decide(&least)) {
            (Some(false), _) | (_, Some(false)) => return Ok(Some(false)),
            (Some(true), Some(true)) => {}
            _ => known = false,
        }
    }
    Ok(known.then_some(true))
}

/// Grensene til et intervall i `var` (`a < n`, `n ≤ b`, `a < n og n < b`), med om de er lukket.
type Side = Option<(Expr, bool)>;

fn sides(item: &Expr, var: &str) -> Option<(Side, Side)> {
    let is_var = |e: &Expr| matches!(e, Expr::Symbol(s) if s == var);
    match item {
        Expr::Relation { op, lhs, rhs } if is_var(lhs) && rhs.free_symbols().is_empty() => match op
        {
            RelOp::Gt => Some((Some((*rhs.clone(), false)), None)),
            RelOp::Ge => Some((Some((*rhs.clone(), true)), None)),
            RelOp::Lt => Some((None, Some((*rhs.clone(), false)))),
            RelOp::Le => Some((None, Some((*rhs.clone(), true)))),
            _ => None,
        },
        Expr::Relation { op, lhs, rhs } if is_var(rhs) && lhs.free_symbols().is_empty() => {
            let flipped = match op {
                RelOp::Gt => RelOp::Lt,
                RelOp::Ge => RelOp::Le,
                RelOp::Lt => RelOp::Gt,
                RelOp::Le => RelOp::Ge,
                _ => return None,
            };
            sides(&Expr::relation(flipped, (**rhs).clone(), (**lhs).clone()), var)
        }
        Expr::Binary { op: BinaryOp::And, lhs, rhs } => {
            let (a_lo, a_hi) = sides(lhs, var)?;
            let (b_lo, b_hi) = sides(rhs, var)?;
            let lo = match (a_lo, b_lo) {
                (Some(_), Some(_)) => return None,
                (lo, None) | (None, lo) => lo,
            };
            let hi = match (a_hi, b_hi) {
                (Some(_), Some(_)) => return None,
                (hi, None) | (None, hi) => hi,
            };
            Some((lo, hi))
        }
        _ => None,
    }
}

/// Har et begrenset intervall ingen hele tall (`9.51 < n < 10`)? Avgjort eksakt; `false` når
/// intervallet er ubegrenset eller det ikke kan avgjøres.
fn without_whole(item: &Expr, var: &str) -> bool {
    let Some((Some((lo, lo_closed)), Some((hi, hi_closed)))) = sides(item, var) else {
        return false;
    };
    let Ok(start) = eval_f64(&lo, &EmptyEnv) else { return false };
    if !start.is_finite() || start.abs() > 1e15 {
        return false;
    }
    let above = |m: i64| {
        let op = if lo_closed { RelOp::Ge } else { RelOp::Gt };
        crate::decide(&Expr::relation(op, Expr::int(m), lo.clone()))
    };
    let below = |m: i64| {
        let op = if hi_closed { RelOp::Le } else { RelOp::Lt };
        crate::decide(&Expr::relation(op, Expr::int(m), hi.clone()))
    };
    // Det minste hele tallet i intervallet ligger nær flyttallsverdien av den nedre grensen.
    let first = start.floor() as i64 - 1;
    for m in first..first + 4 {
        match above(m) {
            Some(true) => return below(m) == Some(false),
            Some(false) => {}
            None => return false,
        }
    }
    false
}

/// Verdien i likningen `var = verdi` blant `parts`.
fn count_value<'a>(parts: &'a [Expr], var: &str) -> Option<&'a Expr> {
    parts.iter().find_map(|p| match p {
        Expr::Equation { lhs, rhs } if matches!(&**lhs, Expr::Symbol(s) if s == var) => {
            Some(&**rhs)
        }
        _ => None,
    })
}

/// Løsningene der antallet er gyldig (se [`valid`]). Intervaller uten hele tall tas bort; de
/// andre står som de er.
pub(super) fn whole(result: Expr, var: &str, counts: &[Count]) -> Result<Expr> {
    let Expr::List(items) = result else { return Ok(result) };
    let mut kept = Vec::new();
    let mut dropped = false;
    for item in items {
        match &item {
            Expr::Equation { lhs, rhs } if matches!(&**lhs, Expr::Symbol(s) if s == var) => {
                if !rhs.free_symbols().is_empty() {
                    return unsupported(msg!("cas.countWithParameters"));
                }
                match valid(var, rhs, counts)? {
                    Some(true) => kept.push(item),
                    Some(false) => dropped = true,
                    None => return unsupported(msg!("cas.boundUndecided")),
                }
            }
            // Et system gir hver løsning som en liste av likninger (`n = 10, a = 110`).
            Expr::List(parts) if count_value(parts, var).is_some() => {
                let Some(rhs) = count_value(parts, var) else { continue };
                if !rhs.free_symbols().is_empty() {
                    return unsupported(msg!("cas.countWithParameters"));
                }
                match valid(var, rhs, counts)? {
                    Some(true) => kept.push(item),
                    Some(false) => dropped = true,
                    None => return unsupported(msg!("cas.boundUndecided")),
                }
            }
            Expr::Call { name, .. } if name == WHEN && item.free_symbols().contains(var) => {
                return unsupported(msg!("cas.countWithParameters"));
            }
            // Med grensen `2n` kan et intervall uten hele n ha hele 2n; det står som det er.
            _ if counts.iter().all(|c| matches!(&c.bound, Expr::Symbol(s) if s == var))
                && without_whole(&item, var) => {}
            _ => kept.push(item),
        }
    }
    if kept.is_empty() && dropped {
        return unsupported(msg!("cas.countNotWhole"));
    }
    Ok(Expr::List(kept))
}

/// `NLøs`: tilnærmede løsninger der antallet er gyldig. `NLøs` tar ikke imot grensen som
/// betingelse, så røttene sjekkes etterpå (`n = -11` tas bort). En rot nær et helt tall godtas
/// bare når det hele tallet passer eksakt i `equation` (runde 2: L2-G-6), og vises da som det
/// hele tallet.
pub(super) fn whole_numeric(
    result: Expr,
    var: &str,
    counts: &[Count],
    equation: &Expr,
    conditions: &[Expr],
) -> Result<Expr> {
    let Expr::List(items) = result else { return Ok(result) };
    let mut kept = Vec::new();
    let mut dropped = false;
    for item in items {
        if let Expr::Equation { lhs, rhs } = &item
            && matches!(&**lhs, Expr::Symbol(s) if s == var)
        {
            if !rhs.free_symbols().is_empty() {
                return unsupported(msg!("cas.countWithParameters"));
            }
            let v = eval_f64(rhs, &EmptyEnv).map_err(|_| CasError::CannotSolve)?;
            let Some(m) = exact_near(var, v, counts, conditions) else {
                dropped = true;
                continue;
            };
            if valid(var, &m, counts)? != Some(true) {
                dropped = true;
                continue;
            }
            let holds = match crate::substitute(equation, var, &m) {
                Ok(e @ (Expr::Equation { .. } | Expr::Relation { .. })) => crate::decide(&e),
                _ => None,
            };
            match holds {
                Some(true) => kept.push(Expr::equation(Expr::symbol(var), m)),
                Some(false) => dropped = true,
                // Kan ikke avgjøres eksakt: roten står som den er, med ≈.
                None => kept.push(item),
            }
        } else {
            kept.push(item);
        }
    }
    if kept.is_empty() && dropped {
        return unsupported(msg!("cas.countNotWhole"));
    }
    Ok(Expr::List(kept))
}

/// Den eksakte verdien av `var` nær roten `v` der den første grensen er et helt tall: `n = 5` for
/// grensen `n`, `n = 11/2` for grensen `2n` når 2n ≈ 11. Av flere kandidater gjelder den nærmeste
/// som ikke bryter søkebetingelsene (`0 ≤ n ≤ 1`; rettingsrunde 2: ±10^-7 ligger begge nær 10^-7).
/// `None` når grensen ikke er nær et helt tall der, eller verdien ikke kan finnes eksakt.
fn exact_near(var: &str, v: f64, counts: &[Count], conditions: &[Expr]) -> Option<Expr> {
    let near = |x: f64| x.abs() < 1e15 && (x - x.round()).abs() <= 1e-9 * x.abs().max(1.0);
    let at_v = |e: &Expr| {
        let point = Expr::Number(skolecas_expr::Number::decimal(v)?);
        eval_f64(&crate::substitute(e, var, &point).ok()?, &EmptyEnv).ok()
    };
    let allowed = |x: &Expr| {
        conditions.iter().all(|c| {
            crate::substitute(c, var, x).map_or(true, |c| crate::decide(&c) != Some(false))
        })
    };
    let candidates = match counts.first() {
        None => vec![Expr::int(v.round() as i64)].into_iter().filter(|_| near(v)).collect(),
        Some(c) => {
            let b = at_v(&c.bound).filter(|b| near(*b))?;
            let target = Expr::int(b.round() as i64);
            if matches!(&c.bound, Expr::Symbol(s) if s == var) {
                vec![target]
            } else {
                crate::solve(&Expr::equation(c.bound.clone(), target), &[var.to_owned()])
                    .ok()?
                    .into_iter()
                    .filter_map(|s| match s {
                        Solution::Values { values, exact: true, conditions }
                            if conditions.is_empty() =>
                        {
                            match values.as_slice() {
                                [(name, x)] if name == var => Some(x.clone()),
                                _ => None,
                            }
                        }
                        _ => None,
                    })
                    .collect::<Vec<_>>()
            }
        }
    };
    candidates
        .into_iter()
        .filter_map(|x| eval_f64(&x, &EmptyEnv).ok().map(|f| ((f - v).abs(), x)))
        .filter(|(d, x)| *d <= 1e-6 * v.abs().max(1.0) && allowed(x))
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .map(|(_, x)| x)
}
