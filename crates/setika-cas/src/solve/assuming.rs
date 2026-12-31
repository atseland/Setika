//! Inngangen til `solve`: velger løser for likning, ulikhet, system og «eller», og gir ukjent.

use setika_expr::msg;
use setika_expr::{BinaryOp, Expr};

use crate::budget;
use crate::command;
use crate::condition::Assumptions;
use crate::error::{Result, invalid, unsupported};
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

/// De ukjente løseren velger når ingen er oppgitt: flere likninger løses for flere bokstaver, én
/// for en. Tom når valget ikke er entydig.
pub(crate) fn chosen_unknowns(expr: &Expr) -> Vec<String> {
    let expr = &as_equations(expr);
    let mut leaves = Vec::new();
    inequality::conjuncts(expr, &mut leaves);
    let equations: Vec<Expr> =
        leaves.into_iter().filter(|e| matches!(e, Expr::Equation { .. })).cloned().collect();
    match equations.len() {
        0 | 1 => default_variable(&expr.free_symbols()).into_iter().collect(),
        _ => solve::system_variables(&equations),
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
        let found = solve_written(&expr, vars, domain, assumptions)?;
        // Hver side av `a eller b` er prøvd for seg.
        match &expr {
            Expr::Binary { op: BinaryOp::Or, .. } if !is_inequality(&expr) => Ok(found),
            _ => solve::counted(&expr, found),
        }
    })
}

/// Er `item` i et likningssett bare et tall?
fn is_constant(item: &Expr) -> bool {
    !matches!(item, Expr::Equation { .. } | Expr::List(_) | Expr::Call { .. })
        && !is_inequality(item)
        && item.free_symbols().is_empty()
}

/// [`solve_assuming`] uten kravet om hele tall i `nCr` og `nPr`; se [`solve::counted`].
fn solve_written(
    expr: &Expr,
    vars: &[String],
    domain: Domain,
    assumptions: &Assumptions,
) -> Result<Vec<Solution>> {
    // `{1, 2}` er en liste med tall, ikke et likningssett: `1 = 0` og `2 = 0` er ikke det eleven spør
    // om, så et tomt svar ville sett riktig ut. Ved siden av likninger er `0` kravet `0 = 0`, som
    // alltid holder.
    if let Expr::List(items) = expr
        && items.len() > 1
    {
        let (numbers, required): (Vec<&Expr>, Vec<&Expr>) =
            items.iter().partition(|item| is_constant(item));
        let zero = |e: &Expr| crate::decide(&Expr::equation(e.clone(), Expr::int(0))) == Some(true);
        if !numbers.is_empty() {
            if required.is_empty() || !numbers.into_iter().all(zero) {
                return invalid(msg!("cas.notList"));
            }
            let required = Expr::List(required.into_iter().cloned().collect());
            return solve_written(&required, vars, domain, assumptions);
        }
    }
    if let Some(found) = within(expr, vars, domain, assumptions)? {
        return Ok(found);
    }
    // Alternativer ved siden av andre krav på flere ukjente (`{x = 1 eller x = 2, y = x}`): ett
    // likningssett per alternativ.
    let mut required = Vec::new();
    match expr {
        Expr::List(items) => required.extend(items),
        other => command::leaves(other, BinaryOp::And, &mut required),
    }
    if vars.len() > 1
        && required.len() > 1
        && let Some(at) =
            required.iter().position(|e| matches!(e, Expr::Binary { op: BinaryOp::Or, .. }))
    {
        let mut alternatives = Vec::new();
        command::leaves(required[at], BinaryOp::Or, &mut alternatives);
        let mut out: Vec<Solution> = Vec::new();
        for one in alternatives {
            let mut items: Vec<Expr> = required.iter().map(|e| (*e).clone()).collect();
            items[at] = one.clone();
            for s in solve_assuming(&Expr::List(items), vars, domain, assumptions)? {
                if !out.contains(&s) {
                    out.push(s);
                }
            }
        }
        return Ok(out);
    }
    let one_equation = match expr {
        Expr::List(items) => items.len() == 1,
        Expr::Binary { op: BinaryOp::And | BinaryOp::Or, .. } => false,
        e => !is_inequality(e),
    };
    if !assumptions.is_empty() && !one_equation {
        return unsupported(msg!("cas.assumptionOneEquation"));
    }
    match expr {
        Expr::List(items) if items.len() == 1 => {
            solve_assuming(&items[0], vars, domain, assumptions)
        }
        Expr::List(items) if items.iter().any(is_inequality) => {
            inequality::solve_inequality(expr, &unknown(expr, vars)?)
        }
        Expr::List(items) => system(items, vars, domain),
        e if is_inequality(e) => inequality::solve_inequality(e, &unknown(e, vars)?),
        Expr::Binary { op: BinaryOp::And, .. } => {
            let mut parts = Vec::new();
            command::leaves(expr, BinaryOp::And, &mut parts);
            let parts: Vec<Expr> = parts.into_iter().cloned().collect();
            system(&parts, vars, domain)
        }
        Expr::Binary { op: BinaryOp::Or, .. } => {
            let mut parts = Vec::new();
            command::leaves(expr, BinaryOp::Or, &mut parts);
            let mut out: Vec<Solution> = Vec::new();
            // `(x = 1 og y = 2) eller (x = 2 og y = 1)`: hver side er et likningssett.
            if vars.len() > 1 {
                for p in parts {
                    for s in solve_assuming(p, vars, domain, assumptions)? {
                        if !out.contains(&s) {
                            out.push(s);
                        }
                    }
                }
                return Ok(out);
            }
            let var = unknown(expr, vars)?;
            for p in parts {
                for s in solve::counted(p, solve::single(p, &var, domain, assumptions)?)? {
                    if !out.contains(&s) {
                        out.push(s);
                    }
                }
            }
            Ok(out)
        }
        _ if vars.len() > 1 => system(std::slice::from_ref(expr), vars, domain),
        _ => {
            let var = unknown(expr, vars)?;
            match solve::linear_cases(expr, &var, domain, assumptions)? {
                Some(cases) => Ok(cases),
                None => solve::single(expr, &var, domain, assumptions),
            }
        }
    }
}

/// Likninger med ulikheter ved siden av (`{x^2 = a, x > 0, a > 4}`, og `f(x) = y` med `f` på en
/// mengde). `None` når `expr` ikke er det. Én likning løses med grensene på den ukjente, og et
/// system for seg; ulikhetene som er igjen, avgjøres med løsningen satt inn eller blir vilkår.
/// En grense på den ukjente gjør den reell, også i `KLøs`.
fn within(
    expr: &Expr,
    vars: &[String],
    domain: Domain,
    assumptions: &Assumptions,
) -> Result<Option<Vec<Solution>>> {
    let mut leaves = Vec::new();
    inequality::conjuncts(expr, &mut leaves);
    let (relations, equations): (Vec<Expr>, Vec<Expr>) =
        leaves.into_iter().cloned().partition(|e| matches!(e, Expr::Relation { .. }));
    if relations.is_empty()
        || equations.is_empty()
        || !equations.iter().all(|e| matches!(e, Expr::Equation { .. }))
    {
        return Ok(None);
    }
    if equations.len() > 1 || vars.len() > 1 {
        if !assumptions.is_empty() {
            return unsupported(msg!("cas.assumptionOneEquation"));
        }
        let found = system(&equations, vars, domain)?;
        return solve::keep_within(found, &relations).map(Some);
    }
    let var = unknown(expr, vars)?;
    let (bounds, others): (Vec<Expr>, Vec<Expr>) =
        relations.into_iter().partition(|r| r.free_symbols().contains(&var));
    let equation = equations.into_iter().next().unwrap_or_else(|| unreachable!());
    let found = if bounds.is_empty() {
        solve_assuming(&equation, std::slice::from_ref(&var), domain, assumptions)?
    } else {
        let whole = Expr::List(std::iter::once(equation.clone()).chain(bounds).collect());
        let found = inequality::solve_inequality_assuming(&whole, &var, assumptions)?;
        // Bare den positive roten er kjent: en negativ kan ligge innenfor grensene.
        if found.is_empty() && solve::symbolic_power(&equation, &var) {
            return unsupported(msg!("cas.positiveBase"));
        }
        found
    };
    if others.is_empty() { Ok(Some(found)) } else { solve::keep_within(found, &others).map(Some) }
}

/// Et likningssystem. Løseren finner bare reelle løsninger, så over ℂ godtas bare lineære
/// systemer: de har de samme løsningene. Et `{}` ville ellers vært galt for `{x + y = 2, x*y = 2}`.
fn system(equations: &[Expr], vars: &[String], domain: Domain) -> Result<Vec<Solution>> {
    if domain == Domain::Complex && !solve::is_linear_system(equations, vars)? {
        return unsupported(msg!("cas.complexSystem"));
    }
    solve::system(equations, vars)
}
