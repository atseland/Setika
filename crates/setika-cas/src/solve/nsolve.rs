//! Numeriske løsninger (søkene ligger i `setika-num`).

use super::*;
use crate::budget;

pub(super) fn numeric_solution(var: &str, v: f64) -> Result<Solution> {
    Ok(Solution::Values {
        values: vec![(var.to_owned(), Root::displayed(v)?)],
        exact: false,
        conditions: Vec::new(),
    })
}

pub(super) fn function_of(expr: &Expr, var: &str) -> Result<Fun> {
    Fun::new(&convert::difference(expr)?, var)
}

/// Området det numeriske søket uten intervall dekker.
pub(crate) const SEARCHED: (f64, f64) = (-1e6, 1e6);

/// Et søk uten treff er ikke et bevis, og vises derfor ikke som en tom løsningsmengde.
pub(crate) fn nothing_found(a: f64, b: f64) -> CasError {
    CasError::Unsupported(msg!("cas.noSolutionInInterval", a = a, b = b))
}

/// Finner heller ikke det numeriske søket på hele tallinja noe nullpunkt?
pub(crate) fn search_is_empty(expr: &Expr, var: &str) -> bool {
    if expr.free_symbols().iter().any(|s| s != var) {
        return false;
    }
    let Ok(fun) = function_of(expr, var) else { return false };
    !budget::exhausted() && numeric::roots_global(&|x| fun.at(x)).is_empty()
}

/// Viser de symbolske metodene at det ikke finnes løsninger i `[a, b]`?
pub(crate) fn proves_no_roots(expr: &Expr, var: &str, (a, b): (f64, f64)) -> bool {
    let Ok(p) = Prepared::new(expr, var, Domain::Real) else { return false };
    if p.f.symbols().iter().any(|s| s != var) || p.is_identity(var) {
        return false;
    }
    let Ok(roots) = zeros(&double_angles(&prepare(&p.f, var)), var, Domain::Real, 0) else {
        return false;
    };
    let margin = 1e-6 * a.abs().max(b.abs()).max(1.0);
    !roots.all
        && roots.list.iter().all(|r| {
            r.param.is_none()
                && (is_unreal(&r.value)
                    || numeric::value(&r.value).is_some_and(|v| v < a - margin || v > b + margin))
        })
}

/// Numeriske løsninger av én likning i `[a, b]`, eller på hele tallinja.
pub(crate) fn numeric_roots(
    expr: &Expr,
    var: &str,
    range: Option<(f64, f64)>,
) -> Result<Vec<Solution>> {
    let fun = function_of(expr, var)?;
    let f = |x: f64| fun.at(x);
    let mut conditions = Vec::new();
    constraint::as_written(expr, var, &mut conditions);
    // `sqrt(u)` har ingen flyttallsverdi for `u < 0`, men `n!` har det for de fleste negative n.
    let allowed = |x: f64| {
        Root::approximate(x).is_none_or(|r| {
            let at = [(var.to_owned(), r.value)];
            conditions
                .iter()
                .filter(|c| matches!(c, Constraint::NonNegative(_)))
                .all(|c| c.allows(&at, false))
        })
    };
    let found = match range {
        Some((a, b)) if a.is_finite() && b.is_finite() && a < b => {
            let difference = convert::difference(expr)?;
            if let Some((from, to)) = zero_stretch(&difference, var, &conditions, (a, b)) {
                return unsupported(msg!("cas.holdsOnInterval", from = from, to = to));
            }
            let mut found = numeric::all_roots_in(&f, a, b)?;
            add_factor_roots(&mut found, &difference, &f, &conditions, var, (a, b))?;
            add_edge_roots(&mut found, &f, &conditions, var, (a, b));
            found.retain(|x| !in_hole(&conditions, var, *x) && allowed(*x));
            for v in edge::recover(&difference, var, &conditions, (a, b)) {
                if !found.iter().any(|x| (*x - v).abs() <= 4. * f64::EPSILON * v.abs()) {
                    found.push(v);
                }
            }
            found.sort_by(f64::total_cmp);
            // En rot tett ved en pol kan være fjernet av hulltesten. Sett den
            // bare tilbake når en eksakt løsning bekrefter at den ligger i mengden.
            if found.is_empty()
                && !conditions.is_empty()
                && let Ok(roots) = equation(expr, var, Domain::Real)
                && !roots.all
            {
                found.extend(
                    roots
                        .list
                        .iter()
                        .filter(|r| r.exact && r.param.is_none())
                        .filter_map(|r| numeric::value(&r.value))
                        .filter(|v| *v >= a && *v <= b && f(*v).is_finite()),
                );
            }
            if found.is_empty() && !proves_no_roots(expr, var, (a, b)) {
                return Err(nothing_found(a, b));
            }
            found
        }
        Some(_) => return invalid(msg!("cas.invalidInterval")),
        None => {
            let (mut found, endless) = global_roots(&f, &conditions, var);
            add_edge_roots(&mut found, &f, &conditions, var, (f64::NEG_INFINITY, f64::INFINITY));
            found.retain(|x| !in_hole(&conditions, var, *x) && allowed(*x));
            for v in edge::recover(&convert::difference(expr)?, var, &conditions, SEARCHED) {
                if !found.iter().any(|x| (*x - v).abs() <= 4. * f64::EPSILON * v.abs()) {
                    found.push(v);
                }
            }
            found.sort_by(f64::total_cmp);
            if endless {
                return unsupported(msg!("cas.verySolutions"));
            }
            if found.is_empty() {
                let (a, b) = SEARCHED;
                return unsupported(msg!("cas.noSolutionTryInterval", a = a, b = b));
            }
            found
        }
    };
    // Lista kommer fra et søk på et rutenett og er ikke bevist fullstendig (E20a). En tom liste
    // her er bevist (`proves_no_roots`).
    if !found.is_empty() {
        budget::mark_searched();
    }
    let difference = convert::difference(expr).ok();
    found
        .into_iter()
        .map(|v| match difference.as_ref().and_then(|d| simple_fraction(d, var, v)) {
            Some(exact) => Ok(Solution::Values {
                values: vec![(var.to_owned(), convert::to_expr(&exact)?)],
                exact: true,
                conditions: Vec::new(),
            }),
            None => numeric_solution(var, v),
        })
        .collect()
}

/// En rot fra søket som er en enkel brøk (nevner høyst 12) og gir null ved eksakt innsetting, er
/// den eksakte roten (`Løs(acos(x) - 2 asin(x) = π)` gir −1/2, E64 (2)).
pub(super) fn simple_fraction(difference: &Node, var: &str, v: f64) -> Option<Node> {
    if !v.is_finite() || v.abs() > 1e6 {
        return None;
    }
    for q in 1..=12i64 {
        let p = (v * q as f64).round();
        if (p / q as f64 - v).abs() > 1e-9 * v.abs().max(1.0) {
            continue;
        }
        let value = node::num(BigRational::new(BigInt::from(p as i64), BigInt::from(q)));
        let at = simplify(&difference.subs(var, &value)).ok()?;
        return at.is_zero().then_some(value);
    }
    None
}

/// Newtons metode for et kvadratisk system fra flere startpunkter.
pub(crate) fn numeric_system(equations: &[Expr], vars: &[String]) -> Result<Vec<Solution>> {
    use setika_expr::Env;
    let vars = if vars.is_empty() { system_variables(equations) } else { vars.to_vec() };
    let n = vars.len();
    if n != equations.len() || n > 3 {
        return unsupported(msg!("cas.numericSystem"));
    }
    let functions = equations
        .iter()
        .map(|e| convert::to_expr(&convert::difference(e)?))
        .collect::<Result<Vec<_>>>()?;
    struct Point<'a>(&'a [String], &'a [f64]);
    impl Env for Point<'_> {
        fn var(&self, name: &str) -> Option<f64> {
            self.0.iter().position(|v| v == name).map(|i| self.1[i])
        }
    }
    let eval = |p: &[f64]| -> Result<Vec<f64>> {
        functions.iter().map(|f| Ok(eval_f64(f, &Point(&vars, p))?)).collect()
    };
    let mut found = setika_num::search::newton_system(n, eval)?;
    // Newton følger flyttallsfunksjonen, som kan ha verdier utenfor definisjonsmengden slik
    // likningene er skrevet (`n!` for negative n).
    let mut conditions = Vec::new();
    for (e, v) in equations.iter().flat_map(|e| vars.iter().map(move |v| (e, v))) {
        constraint::as_written(e, v, &mut conditions);
    }
    found.retain(|p| {
        let at: Vec<(String, Node)> = vars
            .iter()
            .zip(p)
            .filter_map(|(v, x)| Some((v.clone(), Root::approximate(*x)?.value)))
            .collect();
        conditions.iter().all(|c| c.allows(&at, false))
    });
    if found.is_empty() {
        return unsupported(msg!("cas.numericNoSolution"));
    }
    // Newton fra mange startpunkter kan overse løsninger (E20a).
    budget::mark_searched();
    found
        .into_iter()
        .map(|p| {
            let values = vars
                .iter()
                .zip(p)
                .map(|(v, x)| {
                    let x = if x.abs() < 1e-11 { 0.0 } else { x };
                    Ok((v.clone(), Root::displayed(x)?))
                })
                .collect::<Result<Vec<_>>>()?;
            Ok(Solution::Values { values, exact: false, conditions: Vec::new() })
        })
        .collect()
}
