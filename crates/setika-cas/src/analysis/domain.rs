//! Definisjonsmengden en funksjon er gitt: betingelsene, endene og området et numerisk søk går over.

use std::cmp::Ordering;

use setika_expr::domain::Bound;
use setika_expr::{BinaryOp, Expr, Piece};

use crate::command::leaves;
use crate::constraint;
use crate::convert;
use crate::error::{CasError, Result};
use crate::function::body;
use crate::numeric;
use crate::simplify;
use crate::solve;

/// Definisjonsbetingelsene til en funksjon: de implisitte slik den er skrevet, og den
/// definisjonsmengden brukeren ga den (`f(x) := …, 0 <= x < 5`), i samme form.
pub(crate) fn domain_of(expr: &Expr, var: &str) -> Result<Vec<constraint::Constraint>> {
    let body = body(expr)?;
    if solve::has_unreal_constant(body) {
        return Err(CasError::Undefined);
    }
    let mut out = Vec::new();
    constraint::as_written(body, var, &mut out);
    if let Some(domain) = given_domain(expr) {
        constraint::given(domain, &mut out)?;
    }
    Ok(out)
}

/// Endene av den oppgitte definisjonsmengden, som tall og som eksakte uttrykk. En ende som mangler
/// eller ikke kan regnes ut, er `None`.
pub(crate) struct Ends {
    lower: Option<(f64, Expr)>,
    upper: Option<(f64, Expr)>,
}

impl Ends {
    /// Intervallet det kan letes numerisk i, når begge endene er endelige.
    pub(crate) fn range(&self) -> Option<(f64, f64)> {
        let (a, b) = (self.lower.as_ref()?.0, self.upper.as_ref()?.0);
        (a < b).then_some((a, b))
    }

    /// Verdien når mengden er ett punkt (`2 <= x <= 2`, vist `x = 2`).
    pub(crate) fn point(&self) -> Option<&Expr> {
        let ((_, from), (_, to)) = (self.lower.as_ref()?, self.upper.as_ref()?);
        (from == to).then_some(from)
    }
}

/// Definisjonsmengden brukeren ga funksjonen. En delt forskrift har ingen felles mengde, og
/// kommandoene avviser den før de kommer hit (se [`body`]).
pub(crate) fn given_domain(expr: &Expr) -> Option<&Expr> {
    match expr {
        Expr::Assign { pieces, .. } => match pieces.as_slice() {
            [Piece { condition: Some(domain), .. }] => Some(domain),
            _ => None,
        },
        _ => None,
    }
}

pub(crate) fn given_ends(expr: &Expr, var: &str) -> Option<Ends> {
    let mut parts = Vec::new();
    leaves(given_domain(expr)?, BinaryOp::And, &mut parts);
    let value = |b: Bound| {
        let exact = simplify::simplify(&convert::from_expr(&b.value).ok()?).ok()?;
        Some((numeric::value(&exact)?, b.value))
    };
    let (mut lower, mut upper) = (Vec::new(), Vec::new());
    for part in parts {
        let bounds = setika_expr::domain::bounds(part, var).ok()?;
        lower.extend(bounds.lower.map(value));
        upper.extend(bounds.upper.map(value));
    }
    // `f(x) - g(x)` er definert der begge er: den strengeste av endene gjelder.
    let strictest = |ends: Vec<Option<(f64, Expr)>>, order: Ordering| {
        let ends = ends.into_iter().collect::<Option<Vec<_>>>()?;
        ends.into_iter().reduce(|a, b| if b.0.total_cmp(&a.0) == order { b } else { a })
    };
    Some(Ends {
        lower: strictest(lower, Ordering::Greater),
        upper: strictest(upper, Ordering::Less),
    })
}

/// Området et numerisk søk går over for funksjonen `expr`: endene av definisjonsmengden den har,
/// og `view` på en side som mangler en ende (eller på begge, uten definisjonsmengde). `None` når
/// det mangler en ende og det ikke finnes noe utsnitt, eller området er tomt.
pub(crate) fn search_area(expr: &Expr, var: &str, view: Option<(f64, f64)>) -> Option<(f64, f64)> {
    let ends = given_ends(expr, var);
    let end = |own: Option<&(f64, Expr)>, seen: Option<f64>| own.map(|(v, _)| *v).or(seen);
    let a = end(ends.as_ref().and_then(|e| e.lower.as_ref()), view.map(|v| v.0))?;
    let b = end(ends.as_ref().and_then(|e| e.upper.as_ref()), view.map(|v| v.1))?;
    (a < b).then_some((a, b))
}
