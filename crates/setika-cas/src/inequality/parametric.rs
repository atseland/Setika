//! Lineære ulikheter med parametre (E58 (5)): `Løs(a x > 1, a > 0; x)` gir `x > 1/a`. Fortegnet
//! til koeffisienten avgjør retningen; er det ukjent og det bare er én parameter, drøftes
//! tilfellene som for likninger (brukerens valg om drøfting).

use setika_expr::{Expr, RelOp, msg};

use super::window::conjuncts;
use crate::calculus;
use crate::condition::Assumptions;
use crate::constraint;
use crate::convert;
use crate::error::{Result, unsupported};
use crate::node::{self, Node};
use crate::sign::{negative, positive};
use crate::simplify::simplify;
use crate::solve::{self, Domain, Solution};

/// Svaret når `expr` er én lineær ulikhet i `var` med parametre, eventuelt med antakelser om
/// parametrene ved siden av. `None` når formen ikke passer.
pub(super) fn linear(expr: &Expr, var: &str, given: &Assumptions) -> Result<Option<Vec<Solution>>> {
    let mut leaves = Vec::new();
    match expr {
        Expr::List(items) => items.iter().for_each(|i| conjuncts(i, &mut leaves)),
        e => conjuncts(e, &mut leaves),
    }
    let (with_var, others): (Vec<&Expr>, Vec<&Expr>) =
        leaves.into_iter().partition(|e| e.free_symbols().contains(var));
    let [relation @ Expr::Relation { op, lhs, rhs }] = with_var.as_slice() else {
        return Ok(None);
    };
    if *op == RelOp::Ne {
        return Ok(None);
    }
    let mut assumptions = given.clone();
    if others.iter().any(|o| assumptions.add_expr(o).is_err()) {
        return Ok(None);
    }
    let mut domain = Vec::new();
    constraint::as_written(relation, var, &mut domain);
    if !domain.is_empty() {
        return Ok(None);
    }
    let d = simplify(&node::sub(convert::from_expr(lhs)?, convert::from_expr(rhs)?))?;
    if d.symbols().iter().all(|s| s == var) {
        return Ok(None);
    }
    let c1 = simplify(&calculus::derivative(&d, var, 1)?)?;
    let c0 = simplify(&d.subs(var, &node::n(0)))?;
    if c1.is_zero() || c1.symbols().contains(var) || c0.symbols().contains(var) {
        return Ok(None);
    }
    // `d = c1 x + c0`, ellers er ulikheten ikke lineær.
    let rebuilt = simplify(&node::sub(
        d.clone(),
        node::add(vec![node::mul(vec![c1.clone(), Node::Sym(var.to_owned())]), c0.clone()]),
    ))?;
    if !rebuilt.is_zero() {
        return Ok(None);
    }
    let bound = convert::to_expr(&simplify(&node::div(node::neg(c0.clone()), c1.clone()))?)?;
    let half = |flip: bool, conditions: Vec<Expr>| Solution::Interval {
        var: var.to_owned(),
        interval: interval(if flip { mirrored(*op) } else { *op }, bound.clone()),
        conditions,
    };
    if positive(&c1, &assumptions) {
        return Ok(Some(vec![half(false, Vec::new())]));
    }
    if negative(&c1, &assumptions) {
        return Ok(Some(vec![half(true, Vec::new())]));
    }
    let coefficient = convert::to_expr(&c1)?;
    let parameters: Vec<String> = d.symbols().into_iter().filter(|s| s != var).collect();
    let ([p], true) = (parameters.as_slice(), assumptions.is_empty()) else {
        // Retningen avhenger av fortegnet til koeffisienten, og drøfting med flere parametre
        // skjuler svaret: eleven kan oppgi fortegnet.
        return unsupported(msg!(
            "cas.inequalityParameterSign",
            coefficient = setika_expr::display_text(&coefficient),
            var = var
        ));
    };
    let zero = Expr::int(0);
    let sign = |op: RelOp| {
        let condition = Expr::relation(op, coefficient.clone(), zero.clone());
        // `a - 1 > 0` skrives `a > 1` når det går.
        match super::solve_inequality(&condition, p).as_deref() {
            Ok([piece @ Solution::Interval { conditions, .. }]) if conditions.is_empty() => {
                piece.to_expr()
            }
            _ => condition,
        }
    };
    let mut out = vec![half(false, vec![sign(RelOp::Gt)]), half(true, vec![sign(RelOp::Lt)])];
    // Der koeffisienten er null, står `c0 op 0` igjen: sann gir alle verdier av den ukjente.
    let at_zero = Expr::equation(coefficient, zero);
    let Ok(roots) = solve::single(&at_zero, p, Domain::Real, &Assumptions::new()) else {
        return Ok(None);
    };
    for root in roots {
        let Solution::Values { values, exact: true, conditions } = root else { return Ok(None) };
        let ([(_, value)], true) = (values.as_slice(), conditions.is_empty()) else {
            return Ok(None);
        };
        let rest = simplify(&c0.subs(p, &convert::from_expr(value)?))?;
        let Some(rest) = rest.as_num() else { return Ok(None) };
        let zero = num_rational::BigRational::from_integer(0.into());
        let holds = match op {
            RelOp::Lt => *rest < zero,
            RelOp::Le => *rest <= zero,
            RelOp::Gt => *rest > zero,
            RelOp::Ge => *rest >= zero,
            RelOp::Ne => unreachable!(),
        };
        if holds {
            out.push(Solution::Values {
                values: vec![(var.to_owned(), Expr::symbol(var))],
                exact: true,
                conditions: vec![Expr::equation(Expr::symbol(p), value.clone())],
            });
        }
    }
    Ok(Some(out))
}

/// `x op bound` som intervall.
fn interval(op: RelOp, bound: Expr) -> Expr {
    let inf = || Expr::Constant(setika_expr::Constant::Infinity);
    let (start, end, start_closed, end_closed) = match op {
        RelOp::Gt => (bound, inf(), false, false),
        RelOp::Ge => (bound, inf(), true, false),
        RelOp::Lt => (Expr::negate(inf()), bound, false, false),
        RelOp::Le => (Expr::negate(inf()), bound, false, true),
        RelOp::Ne => unreachable!("avvist over"),
    };
    Expr::Interval { start: Box::new(start), end: Box::new(end), start_closed, end_closed }
}

fn mirrored(op: RelOp) -> RelOp {
    match op {
        RelOp::Lt => RelOp::Gt,
        RelOp::Le => RelOp::Ge,
        RelOp::Gt => RelOp::Lt,
        RelOp::Ge => RelOp::Le,
        RelOp::Ne => RelOp::Ne,
    }
}
