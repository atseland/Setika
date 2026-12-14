//! Numeriske løsninger (søkene ligger i `skolecas-num`).

use std::time::Duration;

use super::*;
use crate::{budget, decimal};

/// Så lenge den eksakte veien får prøve før `NLøs` går over til det numeriske søket.
const EXACT_LIMIT: Duration = Duration::from_millis(1500);

/// Løsningene `Løs` finner eksakt, som desimaltall i samme form som det numeriske søket gir. `None`
/// når den eksakte veien feiler, går ut på tid, bare gir et delvis svar eller et søk som ikke er
/// bevist (da gjør kalleren det numeriske søket), eller når svaret er periodisk uten intervall.
///
/// Kjører i sitt eget budsjett med en kort tidsgrense: går tiden ut her, har det numeriske søket
/// fortsatt hele budsjettet. Merkene om tilnærming og ufullstendig søk settes tilbake, så et
/// forkastet forsøk ikke farger svaret.
pub(crate) fn exact_first(
    expr: &Expr,
    vars: &[String],
    range: Option<(f64, f64)>,
) -> Result<Option<Vec<Solution>>> {
    let approximated = budget::peek_approximated();
    let incomplete = budget::take_incomplete();
    // Kommandoene kjører allerede i ett budsjett: uten `outside` ville forsøket spist av det, og
    // gått det tomt, hadde det numeriske søket fått `TooLarge` uten å ha regnet.
    let found = budget::outside(|| {
        budget::with_time_limit(EXACT_LIMIT, || budget::run(&[expr], || exact(expr, vars, range)))
    });
    budget::set_approximated(approximated);
    budget::take_incomplete();
    if incomplete {
        budget::mark_incomplete();
    }
    match found {
        Ok(found) => Ok(found),
        // Uendelig mange løsninger er et bevist svar, ikke noe søket skal prøve på nytt.
        Err(CasError::Unsupported(m)) if m.code == "cas.verySolutions" => {
            Err(CasError::Unsupported(m))
        }
        Err(_) => Ok(None),
    }
}

fn exact(expr: &Expr, vars: &[String], range: Option<(f64, f64)>) -> Result<Option<Vec<Solution>>> {
    match as_equations(expr) {
        Expr::List(items) if items.len() > 1 => {
            if range.is_some() {
                Ok(None)
            } else {
                exact_system(&items, vars)
            }
        }
        Expr::List(items) if items.len() == 1 => {
            exact_equation(&items[0], &unknown(&items[0], vars)?, range)
        }
        e => {
            let var = unknown(&e, vars)?;
            exact_equation(&e, &var, range)
        }
    }
}

/// Verdien som flyttall: eksakte algebraiske tall regnes med høy presisjon først, så
/// `10^7 - sqrt(10^14 - 1)` ikke mister sifre.
fn value_of(node: &Node) -> Option<f64> {
    precise::evaluate(node)
        .and_then(|r| r.to_f64())
        .or_else(|| numeric::value(node))
        .filter(|v| v.is_finite())
}

fn exact_equation(
    expr: &Expr,
    var: &str,
    range: Option<(f64, f64)>,
) -> Result<Option<Vec<Solution>>> {
    if is_inequality(expr) || expr.free_symbols().iter().any(|s| s != var) {
        return Ok(None);
    }
    let roots = match range {
        None => equation(expr, var, Domain::Real)?,
        Some((a, b)) if a.is_finite() && b.is_finite() && a < b => {
            equation_between(expr, var, a, b)?
        }
        Some(_) => return Ok(None),
    };
    // En periodisk familie uten intervall er uendelig mange løsninger: der gjelder dagens melding.
    if range.is_none() && (roots.all || roots.list.iter().any(|r| r.param.is_some())) {
        return unsupported(msg!("cas.verySolutions"));
    }
    // Røtter som bare er funnet av et søk, er ikke bevist; det gjør det numeriske søket bedre.
    if roots.all || roots.list.iter().any(|r| r.param.is_some() || !(r.exact || r.proven)) {
        return Ok(None);
    }
    let mut values = Vec::new();
    for root in &roots.list {
        let Some(v) = value_of(&root.value) else { return Ok(None) };
        match range {
            Some((a, b)) => {
                let slack = 4.0 * f64::EPSILON * a.abs().max(b.abs()).max(1.0);
                if v >= a - slack && v <= b + slack {
                    values.push(v.clamp(a, b));
                }
            }
            None => values.push(v),
        }
    }
    values.sort_by(f64::total_cmp);
    values.dedup();
    Ok(Some(values.into_iter().map(|v| numeric_solution(var, v)).collect::<Result<_>>()?))
}

fn exact_system(items: &[Expr], vars: &[String]) -> Result<Option<Vec<Solution>>> {
    let vars = if vars.is_empty() { system_variables(items) } else { vars.to_vec() };
    if vars.len() != items.len() || vars.len() > 3 {
        return Ok(None);
    }
    let solutions =
        solve_assuming(&Expr::List(items.to_vec()), &vars, Domain::Real, &Assumptions::default())?;
    let mut points = Vec::new();
    for solution in solutions {
        if matches!(solution, Solution::All { .. }) {
            return unsupported(msg!("cas.verySolutions"));
        }
        let Solution::Values { values, exact: true, conditions } = solution else {
            return Ok(None);
        };
        if !conditions.is_empty() {
            return Ok(None);
        }
        // En variabel som kan velges fritt, eller som står igjen i en annen, gir uendelig mange punkter.
        let free = values.len() != vars.len()
            || values.iter().any(|(_, e)| e.free_symbols().iter().any(|s| vars.contains(s)));
        if free {
            return unsupported(msg!("cas.verySolutions"));
        }
        let mut point = Vec::new();
        for var in &vars {
            let Some((_, e)) = values.iter().find(|(v, _)| v == var) else { return Ok(None) };
            // Samme presise regning som for enkeltlikninger, så en liten koordinat som
            // `500000 - sqrt(250000000000 - 1)` ikke mister sifre.
            let precise = convert::from_expr(e).ok().and_then(|n| value_of(&n));
            match precise.map_or_else(|| eval_f64(e, &EmptyEnv).ok(), Some) {
                Some(v) if v.is_finite() => point.push(v),
                _ => return Ok(None),
            }
        }
        points.push(point);
    }
    points.sort_by(|a, b| a.partial_cmp(b).unwrap_or(Ordering::Equal));
    points.dedup();
    points
        .into_iter()
        .map(|p| {
            let values = vars
                .iter()
                .zip(p)
                .map(|(v, x)| Ok((v.clone(), decimal::decimal_expr(x, 17)?)))
                .collect::<Result<Vec<_>>>()?;
            Ok(Solution::Values { values, exact: false, conditions: Vec::new() })
        })
        .collect::<Result<Vec<_>>>()
        .map(Some)
}

pub(super) fn numeric_solution(var: &str, v: f64) -> Result<Solution> {
    Ok(Solution::Values {
        values: vec![(var.to_owned(), decimal::decimal_expr(v, 17)?)],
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
    let found = match range {
        Some((a, b)) if a.is_finite() && b.is_finite() && a < b => {
            let difference = convert::difference(expr)?;
            if let Some((from, to)) = zero_stretch(&difference, var, &conditions, (a, b)) {
                return unsupported(msg!("cas.holdsOnInterval", from = from, to = to));
            }
            let mut found = numeric::all_roots_in(&f, a, b)?;
            add_factor_roots(&mut found, &difference, &f, &conditions, var, (a, b))?;
            add_edge_roots(&mut found, &f, &conditions, var, (a, b));
            found.retain(|x| !in_hole(&conditions, var, *x));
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
            found.retain(|x| !in_hole(&conditions, var, *x));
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
    found.into_iter().map(|v| numeric_solution(var, v)).collect()
}

/// Newtons metode for et kvadratisk system fra flere startpunkter.
pub(crate) fn numeric_system(equations: &[Expr], vars: &[String]) -> Result<Vec<Solution>> {
    use skolecas_expr::Env;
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
    let found = skolecas_num::search::newton_system(n, eval)?;
    if found.is_empty() {
        return unsupported(msg!("cas.numericNoSolution"));
    }
    found
        .into_iter()
        .map(|p| {
            let values = vars
                .iter()
                .zip(p)
                .map(|(v, x)| {
                    let x = if x.abs() < 1e-11 { 0.0 } else { x };
                    Ok((v.clone(), decimal::decimal_expr(x, 17)?))
                })
                .collect::<Result<Vec<_>>>()?;
            Ok(Solution::Values { values, exact: false, conditions: Vec::new() })
        })
        .collect()
}
