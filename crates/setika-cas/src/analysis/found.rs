//! Nullpunktene til en funksjon som løsninger med eksakthetsmerke, med søk i definisjonsmengden.

use setika_expr::Expr;
use setika_expr::msg;

use crate::analysis;
use crate::analysis::domain::{Ends, domain_of, given_ends};
use crate::budget;
use crate::convert;
use crate::error::{CasError, Result};
use crate::function::{body, function_node};
use crate::numeric;
use crate::simplify::simplify;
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
        // En bit som bare gjelder i ett punkt (`0, x = 2`): verdien der avgjør, ikke likningen.
        if let Some(at) = given_ends(expr, var).as_ref().and_then(Ends::point) {
            let at = solve::Root::exact(simplify(&convert::from_expr(at)?)?);
            let value = simplify(&f.subs(var, &at.value))?;
            if !value.has_symbols() {
                let inside = |(a, b)| numeric::value(&at.value).is_some_and(|v| a <= v && v <= b);
                let is_root = value.is_zero()
                    && range.is_none_or(inside)
                    && domain.iter().all(|c| c.holds(var, &at));
                return Ok(is_root.then_some(at).into_iter().collect());
            }
        }
        // Også en definisjonsmengde med begge ender er et intervall funksjonen kan være null på.
        let stretch_range = range.or_else(|| given_ends(expr, var).and_then(|e| e.range()));
        if let Some(range) = stretch_range
            && let Some((from, to)) = solve::zero_stretch(&f, var, &domain, range)
        {
            return Err(CasError::Unsupported(msg!("cas.zeroOnInterval", from = from, to = to)));
        }
        let (mut found, mut searched) =
            budget::searching(|| analysis::roots(&f, var, range, &domain));
        // Med en oppgitt definisjonsmengde løses likningen først eksakt, og mengden fjerner
        // løsningene utenfor. Går det ikke, letes det numerisk i mengden.
        let mut range = range;
        let unsettled = searched && found.as_ref().is_ok_and(Vec::is_empty);
        if range.is_none()
            && (is_open_ended(&found) || unsettled)
            && let Some(inside) = given_ends(expr, var).and_then(|e| e.range())
        {
            range = Some(inside);
            (found, searched) = budget::searching(|| analysis::roots(&f, var, range, &domain));
        }
        // Et numerisk søk uten treff er ikke et bevis for at det ikke finnes nullpunkter.
        let found = match (found, range) {
            (Ok(list), Some((a, b)))
                if list.is_empty() && !solve::proves_no_roots(body, var, (a, b)) =>
            {
                Err(solve::nothing_found(a, b))
            }
            (Ok(list), None) if list.is_empty() && searched => {
                let (a, b) = solve::SEARCHED;
                Err(solve::nothing_found(a, b))
            }
            (Err(CasError::CannotSolve), None) if solve::search_is_empty(body, var) => {
                let (a, b) = solve::SEARCHED;
                Err(solve::nothing_found(a, b))
            }
            (found, _) => found,
        };
        solve::counted_roots(body, var, found?)
    })
}
