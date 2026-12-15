//! Inngangen til `solve`: velger løser for likning, ulikhet, system og «eller», og gir ukjent.

use skolecas_expr::msg;
use skolecas_expr::{BinaryOp, Expr};

use crate::budget;
use crate::command;
use crate::condition::Assumptions;
use crate::error::{Result, unsupported};
use crate::inequality;
use crate::solve::{self, Domain, Solution, default_variable};

/// `navn = verdi` på øverste nivå er en likning når den skal løses.
pub(crate) fn as_equations(expr: &Expr) -> Expr {
    match expr {
        Expr::Assign { name, params: None, .. } => match expr.assigned_value() {
            Some(value) => Expr::equation(Expr::symbol(name.clone()), value.clone()),
            None => expr.clone(),
        },
        Expr::Assign { .. } => expr.assigned_value().unwrap_or(expr).clone(),
        Expr::List(v) => Expr::List(v.iter().map(as_equations).collect()),
        Expr::Binary { op: op @ (BinaryOp::And | BinaryOp::Or), lhs, rhs } => {
            Expr::binary(*op, as_equations(lhs), as_equations(rhs))
        }
        other => other.clone(),
    }
}

pub(crate) fn is_inequality(e: &Expr) -> bool {
    match e {
        Expr::Relation { .. } => true,
        Expr::Binary { op: BinaryOp::And | BinaryOp::Or, lhs, rhs } => {
            is_inequality(lhs) || is_inequality(rhs)
        }
        _ => false,
    }
}

pub(crate) fn unknown(expr: &Expr, vars: &[String]) -> Result<String> {
    match vars {
        [] => default_variable(&expr.free_symbols()),
        [v] => Ok(v.clone()),
        _ => unsupported(msg!("cas.oneVariableInequality")),
    }
}

/// Som [`solve_in`], med antakelser om fortegnet til symbolene. Betingelser som følger av
/// antakelsene vises ikke, og løsninger som strider mot dem faller bort.
pub fn solve_assuming(
    expr: &Expr,
    vars: &[String],
    domain: Domain,
    assumptions: &Assumptions,
) -> Result<Vec<Solution>> {
    budget::run(&[expr], || {
        let expr = as_equations(expr);
        let one_equation = match &expr {
            Expr::List(items) => items.len() == 1,
            Expr::Binary { op: BinaryOp::And | BinaryOp::Or, .. } => false,
            e => !is_inequality(e),
        };
        // En likning med grenser på den ukjente (`f(x) = y` med `f` på en mengde): antakelsene om
        // parametrene hjelper når grensene sjekkes mot røttene.
        let bounded_equation = matches!(&expr, Expr::List(items)
            if items.len() >= 2
                && matches!(items[0], Expr::Equation { .. })
                && items[1..].iter().all(|i| matches!(i, Expr::Relation { .. })));
        if !assumptions.is_empty() && bounded_equation {
            return inequality::solve_inequality_assuming(
                &expr,
                &unknown(&expr, vars)?,
                assumptions,
            );
        }
        if !assumptions.is_empty() && !one_equation {
            return unsupported(msg!("cas.assumptionOneEquation"));
        }
        match &expr {
            Expr::List(items) if items.len() == 1 => {
                solve_assuming(&items[0], vars, domain, assumptions)
            }
            // Likninger i flere ukjente med ulikheter som vilkår: løs systemet, behold det som holder.
            Expr::List(items)
                if vars.len() > 1
                    && items.iter().any(is_inequality)
                    && items.iter().any(|i| matches!(i, Expr::Equation { .. })) =>
            {
                solve::system_within(items, vars)
            }
            Expr::List(items) if items.iter().any(is_inequality) => {
                inequality::solve_inequality(&expr, &unknown(&expr, vars)?)
            }
            Expr::List(items) => solve::system(items, vars),
            e if is_inequality(e) => inequality::solve_inequality(e, &unknown(e, vars)?),
            Expr::Binary { op: BinaryOp::And, .. } => {
                let mut parts = Vec::new();
                command::leaves(&expr, BinaryOp::And, &mut parts);
                let parts: Vec<Expr> = parts.into_iter().cloned().collect();
                solve::system(&parts, vars)
            }
            Expr::Binary { op: BinaryOp::Or, .. } => {
                let mut parts = Vec::new();
                command::leaves(&expr, BinaryOp::Or, &mut parts);
                let var = unknown(&expr, vars)?;
                let mut out: Vec<Solution> = Vec::new();
                for p in parts {
                    for s in solve::single(p, &var, domain, assumptions)? {
                        if !out.contains(&s) {
                            out.push(s);
                        }
                    }
                }
                Ok(out)
            }
            _ if vars.len() > 1 => solve::system(std::slice::from_ref(&expr), vars),
            _ => {
                let var = unknown(&expr, vars)?;
                match solve::linear_cases(&expr, &var, domain, assumptions)? {
                    Some(cases) => Ok(cases),
                    None => solve::single(&expr, &var, domain, assumptions),
                }
            }
        }
    })
}
