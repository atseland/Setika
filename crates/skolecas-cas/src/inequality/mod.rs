//! Ulikheter i én variabel, løst med fortegnsskjema og vindusfront.

mod pieces;
mod sign_chart;
mod window;

use skolecas_expr::Expr;

use crate::condition::Assumptions;
use crate::error::{CasError, Result};
use crate::solve::Solution;
use pieces::same;
use sign_chart::{end_expr, set};
use window::{equation_with_bounds, inequality_with_bounds, opens_window, periodic_inequality};

/// Løs en ulikhet, eller flere kombinert med «og»/«eller».
pub(crate) fn solve_inequality(expr: &Expr, var: &str) -> Result<Vec<Solution>> {
    solve_inequality_assuming(expr, var, &Assumptions::new())
}

/// Som [`solve_inequality`]; antakelsene om parametrene brukes når grensene sjekkes mot røttene
/// i en likning med grenser (`Løs(f(x) = y, y > 0; x)` med `f` på en mengde).
pub(crate) fn solve_inequality_assuming(
    expr: &Expr,
    var: &str,
    assumptions: &Assumptions,
) -> Result<Vec<Solution>> {
    if let Some(solutions) = equation_with_bounds(expr, var, assumptions)? {
        return Ok(solutions);
    }
    let pieces = match set(expr, var) {
        Ok(pieces) => pieces,
        // Periodiske ulikheter med grenser på begge sider telles opp over vinduet.
        Err(e @ (CasError::CannotSolve | CasError::Unsupported(_))) if opens_window(&e) => {
            return match inequality_with_bounds(expr, var)? {
                Some(solutions) => Ok(solutions),
                None => periodic_inequality(expr, var)?.ok_or(e),
            };
        }
        Err(e) => return Err(e),
    };
    pieces
        .iter()
        .map(|p| {
            if p.low.node.is_none() && p.high.node.is_none() {
                return Ok(Solution::All { vars: vec![var.to_owned()] });
            }
            if p.low.node.is_some() && p.high.node.is_some() && same(&p.low, &p.high) {
                return Ok(Solution::Values {
                    values: vec![(var.to_owned(), end_expr(&p.low)?)],
                    exact: p.low.exact,
                    conditions: Vec::new(),
                });
            }
            Ok(Solution::Interval {
                conditions: vec![],
                var: var.to_owned(),
                interval: Expr::Interval {
                    start: Box::new(end_expr(&p.low)?),
                    end: Box::new(end_expr(&p.high)?),
                    start_closed: p.low.closed,
                    end_closed: p.high.closed,
                },
            })
        })
        .collect()
}
