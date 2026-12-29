//! Ulikheter i én variabel, løst med fortegnsskjema og vindusfront.

mod parametric;
mod pieces;
mod sign_chart;
mod window;

use std::cell::RefCell;
use std::collections::VecDeque;

use setika_expr::Expr;

use crate::budget;
use crate::condition::Assumptions;
use crate::error::{CasError, Result};
use crate::solve::{Domain, Solution};
use pieces::same;
use sign_chart::{end_expr, set};
pub(crate) use window::conjuncts;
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
    let identity = identity_in_window(expr, var, assumptions)?;
    let mut found = solved(expr, var, assumptions)?;
    for piece in identity {
        if !found.contains(&piece) {
            found.push(piece);
        }
    }
    Ok(found)
}

/// E90 med grenser: `Løs(x^2/x = a x, -5 <= x <= 5; x)`. Tilfellene der likningen gjelder for
/// alle verdier av den ukjente (`a = 1`), med grensene: likningen og grensene løses på nytt med
/// parameterverdiene satt inn, og betingelsene følger med.
fn identity_in_window(expr: &Expr, var: &str, assumptions: &Assumptions) -> Result<Vec<Solution>> {
    let mut leaves = Vec::new();
    conjuncts(expr, &mut leaves);
    let mut equations = leaves.iter().filter(|e| matches!(e, Expr::Equation { .. }));
    let (Some(equation), None) = (equations.next(), equations.next()) else {
        return Ok(Vec::new());
    };
    if leaves.len() < 2 || equation.free_symbols().iter().all(|s| s == var) {
        return Ok(Vec::new());
    }
    let Ok(cases) = equation_cases(equation, var, assumptions) else {
        return Ok(Vec::new());
    };
    let mut out = Vec::new();
    for case in cases {
        let identity = match &case {
            Solution::Values { values, .. } => {
                matches!(values.as_slice(), [(v, Expr::Symbol(s))] if v == var && s == var)
            }
            Solution::Interval { .. } => true,
            Solution::All { .. } => false,
        };
        let fixed: Vec<(String, Expr)> = case
            .conditions()
            .iter()
            .filter_map(|c| match c {
                Expr::Equation { lhs, rhs } => match &**lhs {
                    Expr::Symbol(p) if p != var && !rhs.free_symbols().contains(var) => {
                        Some((p.clone(), (**rhs).clone()))
                    }
                    _ => None,
                },
                _ => None,
            })
            .collect();
        if !identity || fixed.is_empty() {
            continue;
        }
        let conditions: Vec<Expr> =
            case.conditions().iter().filter(|c| !c.free_symbols().contains(var)).cloned().collect();
        let set = put(expr, &fixed);
        let Ok(pieces) = solve_inequality(&set, var) else { continue };
        for piece in pieces {
            out.push(match piece {
                Solution::Interval { var, interval, .. } => {
                    Solution::Interval { var, interval, conditions: conditions.clone() }
                }
                Solution::Values { values, exact, .. } => {
                    Solution::Values { values, exact, conditions: conditions.clone() }
                }
                Solution::All { vars } => Solution::Values {
                    values: vars.into_iter().map(|v| (v.clone(), Expr::symbol(&v))).collect(),
                    exact: true,
                    conditions: conditions.clone(),
                },
            });
        }
    }
    Ok(out)
}

/// Løsningene av en likning med andre ukjente, med de samme tilfellene som `Løs` uten grenser.
fn equation_cases(equation: &Expr, var: &str, assumptions: &Assumptions) -> Result<Vec<Solution>> {
    match crate::solve::linear_cases(equation, var, Domain::Real, assumptions)? {
        Some(cases) => Ok(cases),
        None => crate::solve::single(equation, var, Domain::Real, assumptions),
    }
}

/// `e` med verdiene satt inn for navnene, uten forenkling (`x^2/x` beholder kravet `x ≠ 0`).
pub(crate) fn put(e: &Expr, fixed: &[(String, Expr)]) -> Expr {
    match e {
        Expr::Symbol(s) => {
            fixed.iter().find(|(p, _)| p == s).map_or_else(|| e.clone(), |(_, v)| v.clone())
        }
        _ => e.map_children(|c| put(c, fixed)),
    }
}

/// Et vilkår om en variabel og intervallene der det gjelder.
type Known = (Expr, String, Option<Vec<Expr>>);

/// Vilkårene som huskes. En forskrift spørres på nytt hver gang figuren regnes ut.
const KNOWN: usize = 32;

thread_local! {
    static INTERVALS: RefCell<VecDeque<Known>> = const { RefCell::new(VecDeque::new()) };
}

/// Intervallene der vilkåret `expr` om `var` gjelder (`|x| < 2` gir `⟨-2, 2⟩`), i stigende
/// rekkefølge. `None` når de ikke lar seg finne eksakt. Svaret er bestemt av `expr` og `var` alene
/// og huskes, også når det er `None`, med mindre utregningen ble avbrutt.
pub fn solution_intervals(expr: &Expr, var: &str) -> Option<Vec<Expr>> {
    let known = INTERVALS.with_borrow(|known| {
        known.iter().find(|(e, v, _)| v == var && e == expr).map(|(.., found)| found.clone())
    });
    if let Some(found) = known {
        return found;
    }
    let exactly = || -> Option<Vec<Expr>> {
        let pieces = set(expr, var).ok()?;
        pieces
            .iter()
            .map(|p| {
                (p.low.exact && p.high.exact).then_some(())?;
                Some(Expr::Interval {
                    start: Box::new(end_expr(&p.low).ok()?),
                    end: Box::new(end_expr(&p.high).ok()?),
                    start_closed: p.low.closed,
                    end_closed: p.high.closed,
                })
            })
            .collect()
    };
    let found = budget::run(&[expr], || Ok(budget::unmarked(exactly))).ok()?;
    if !budget::exhausted() {
        INTERVALS.with_borrow_mut(|known| {
            known.truncate(KNOWN - 1);
            known.push_front((expr.clone(), var.to_owned(), found.clone()));
        });
    }
    found
}

fn solved(expr: &Expr, var: &str, assumptions: &Assumptions) -> Result<Vec<Solution>> {
    if let Some(solutions) = parametric::linear(expr, var, assumptions)? {
        return Ok(solutions);
    }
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
