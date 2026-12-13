//! Antall ledd som ukjent i `Løs` (L2-C-1): `Løs(Sum(2k; k, 1, n) = 110; n)`.
//!
//! Den lukkede formen av en rekke med bokstav som grense (`n(n + 1)`) er et polynom som også har
//! negative og ikke-hele røtter, men rekken er bare definert for hele `n` fra `nedre − 1` (tom sum)
//! og oppover. Rekkekallene leses før de regnes ut: grensen legges til oppgaven, og løsningene som
//! ikke er hele tall, tas bort.

use skolecas_expr::{BinaryOp, EmptyEnv, Expr, RelOp, eval_f64, msg};

use super::{Command, command, lookup};
use crate::condition::WHEN;
use crate::convert;
use crate::error::{Result, unsupported};
use crate::school::Helper;

/// Bokstaver som står som antall ledd eller øvre grense i en rekke i `e` (`n` i
/// `Sum(2k; k, 1, n)`), med minste verdi rekken er definert for.
pub(super) fn counted(e: &Expr, out: &mut Vec<(String, i64)>) {
    if let Expr::Call { name, args } = e
        && let Some((op, _)) = lookup(name)
    {
        match command(op) {
            Command::Sum => {
                let flat = skolecas_expr::commands::series_arguments(args);
                if let Some([_, _, from, Expr::Symbol(n)]) = flat.as_deref()
                    && let Ok(from) = eval_f64(from, &EmptyEnv)
                    && from.fract() == 0.0
                    && from.abs() < 1e9
                {
                    out.push((n.clone(), from as i64 - 1));
                }
            }
            Command::School(
                Helper::ArithmeticSum
                | Helper::GeometricSum
                | Helper::ArithmeticTerm
                | Helper::GeometricTerm,
            ) => {
                if let [_, _, Expr::Symbol(n)] = args.as_slice() {
                    out.push((n.clone(), 1));
                }
            }
            _ => {}
        }
    }
    for c in e.children() {
        counted(c, out);
    }
}

/// Oppgaven med grensen på antallet lagt til: `Sum(…) = 110` blir `Sum(…) = 110 og n ≥ 0`.
pub(super) fn bounded(first: &Expr, var: &str, least: i64) -> Expr {
    let bound = Expr::relation(RelOp::Ge, Expr::symbol(var), Expr::int(least));
    Expr::binary(BinaryOp::And, first.clone(), bound)
}

/// Løsningene der antallet er et helt tall. Ulikheter (intervaller) står som de er.
pub(super) fn whole(result: Expr, var: &str) -> Result<Expr> {
    let Expr::List(items) = result else { return Ok(result) };
    let mut kept = Vec::new();
    let mut dropped = false;
    for item in items {
        match &item {
            Expr::Equation { lhs, rhs } if matches!(&**lhs, Expr::Symbol(s) if s == var) => {
                if !rhs.free_symbols().is_empty() {
                    return unsupported(msg!("cas.countWithParameters"));
                }
                let integer = convert::from_expr(rhs)
                    .ok()
                    .and_then(|n| n.as_num().map(num_rational::BigRational::is_integer));
                if integer == Some(true) {
                    kept.push(item);
                } else {
                    dropped = true;
                }
            }
            Expr::Call { name, .. } if name == WHEN && item.free_symbols().contains(var) => {
                return unsupported(msg!("cas.countWithParameters"));
            }
            _ => kept.push(item),
        }
    }
    if kept.is_empty() && dropped {
        return unsupported(msg!("cas.countNotWhole"));
    }
    Ok(Expr::List(kept))
}

/// `NLøs`: tilnærmede løsninger der antallet er et helt tall fra `least` og oppover. `NLøs` tar
/// ikke imot grensen som betingelse, så røttene sjekkes etterpå (`n = -11` tas bort).
pub(super) fn whole_numeric(result: Expr, var: &str, least: i64) -> Result<Expr> {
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
            let v = eval_f64(rhs, &EmptyEnv).map_err(|_| crate::error::CasError::CannotSolve)?;
            let near = (v - v.round()).abs() <= 1e-9 * v.abs().max(1.0);
            if near && v.round() >= least as f64 {
                kept.push(item);
            } else {
                dropped = true;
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
