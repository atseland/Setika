//! Nullpunktene til en funksjon som løsninger med eksakthetsmerke, med søk i definisjonsmengden.

use setika_expr::Expr;
use setika_expr::msg;

use crate::analysis;
use crate::analysis::domain::{domain_of, given_ends};
use crate::budget;
use crate::error::{CasError, Result};
use crate::function::{body, function_node};
use crate::solve;

/// Lot ikke likningen seg løse for hele tallinja: ingen eksakt form, eller uendelig mange løsninger?
/// Da letes det i definisjonsmengden, hvis funksjonen har en.
pub(crate) fn is_open_ended<T>(found: &Result<T>) -> bool {
    match found {
        Err(CasError::CannotSolve) => true,
        Err(CasError::Unsupported(m)) => {
            [msg!("cas.infinitelyManyPoints"), msg!("cas.veryManySolutions")]
                .iter()
                .any(|open| m.code == open.code)
        }
        _ => false,
    }
}

/// Nullpunktene til [`roots`] som løsninger, med det de vet om hvor eksakte de er.
pub(crate) fn roots_found(
    expr: &Expr,
    var: &str,
    range: Option<(f64, f64)>,
) -> Result<Vec<solve::Root>> {
    budget::run(&[expr], || {
        let body = body(expr)?;
        let (f, domain) = (function_node(expr)?, domain_of(expr, var)?);
        // Også en definisjonsmengde med begge ender er et intervall funksjonen kan være null på.
        let stretch_range = range.or_else(|| given_ends(expr, var).and_then(|e| e.range()));
        if let Some(range) = stretch_range
            && let Some((from, to)) = solve::zero_stretch(&f, var, &domain, range)
        {
            return Err(CasError::Unsupported(msg!("cas.zeroOnInterval", from = from, to = to)));
        }
        let mut found = analysis::roots(&f, var, range, &domain);
        // Med en oppgitt definisjonsmengde løses likningen først eksakt, og mengden fjerner
        // løsningene utenfor. Går det ikke, letes det numerisk i mengden.
        let mut range = range;
        if range.is_none()
            && is_open_ended(&found)
            && let Some(inside) = given_ends(expr, var).and_then(|e| e.range())
        {
            range = Some(inside);
            found = analysis::roots(&f, var, range, &domain);
        }
        // Et numerisk søk uten treff er ikke et bevis for at det ikke finnes nullpunkter.
        match (found, range) {
            (Ok(list), Some((a, b)))
                if list.is_empty() && !solve::proves_no_roots(body, var, (a, b)) =>
            {
                Err(solve::nothing_found(a, b))
            }
            (Err(CasError::CannotSolve), None) if solve::search_is_empty(body, var) => {
                let (a, b) = solve::SEARCHED;
                Err(solve::nothing_found(a, b))
            }
            (found, _) => found,
        }
    })
}
