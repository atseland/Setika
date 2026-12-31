//! Utførelsen av kommandoene, én funksjon per kommando.

use super::*;
use crate::{PointKind, Position};
use setika_expr::RelOp;
use setika_expr::domain::Bound;

type Wrong<'a> = &'a (dyn Fn() -> CasError + Sync);

pub(super) fn run(command: Command, args: &[Expr], mode: Mode, wrong: Wrong) -> Result<Expr> {
    let first = args.first().ok_or_else(wrong)?;
    let rest = &args[1..];
    match command {
        Command::Simplify => {
            alone(rest, wrong)?;
            let combined = crate::combine::combine_logs(&crate::simplify(first)?)?;
            crate::combine::shorter_with_lg_powers(&combined)
        }
        Command::Expand => {
            alone(rest, wrong)?;
            crate::expand(&crate::combine::expand_trig_sums(first)?)
        }
        Command::Parts(op) => crate::parts::evaluate(op, args, wrong),
        Command::ComplexFactor => {
            alone(rest, wrong)?;
            crate::complex_factor(first)
        }
        Command::Factor => {
            alone(rest, wrong)?;
            crate::factor(first)
        }
        Command::Solve | Command::ComplexSolve => {
            crate::solve::with_cubic_form(|| solve(command, first, rest, wrong))
        }
        Command::Derivative => derivative(first, rest, wrong),
        Command::Integral => integral(first, rest, wrong),
        Command::Substitute => substitute(first, rest, wrong),
        Command::Roots => crate::solve::with_cubic_form(|| points(command, first, rest, wrong))
            .map_err(needs_domain),
        Command::Extremum
        | Command::LocalMaximum
        | Command::LocalMinimum
        | Command::StationaryInflection
        | Command::Inflection => points(command, first, rest, wrong).map_err(needs_domain),
        Command::Tangent => tangent(first, rest, wrong),
        Command::Limit => limit(first, rest, wrong),
        Command::Numeric => decimals(first, rest, mode, wrong),
        Command::PartialFractions => partial_fractions(first, rest, wrong),
        Command::Sum => {
            let [index, from, to] = rest else { return Err(wrong()) };
            crate::sum(first, index, from, to)
        }
        Command::Product => {
            let [index, from, to] = rest else { return Err(wrong()) };
            crate::product(first, index, from, to)
        }
        Command::Factorial => {
            alone(rest, wrong)?;
            crate::simplify(&Expr::unary(setika_expr::UnaryOp::Factorial, first.clone()))
        }
        Command::Matrix(operation) => {
            alone(rest, wrong)?;
            matrix::operation(operation, first)
        }
        Command::Identity => {
            alone(rest, wrong)?;
            matrix::identity_expr(first)
        }
        Command::Taylor => taylor(first, rest, wrong),
        Command::Asymptote => asymptote(first, rest, wrong),
        Command::StandardForm => standard_form(first, rest, wrong),
        Command::StepSum(rule) => step_sum(rule, first, rest, wrong),
        Command::Ode => crate::solve_ode(args),
        Command::Side(right) => side(right, first, rest, wrong),
        Command::School(helper) => {
            if args.len() != helper.arity() {
                return Err(wrong());
            }
            school::run(helper, args)
        }
    }
}

/// Hvor mange likninger står i `e`, skrevet som liste eller bundet med «og»?
fn equation_count(e: &Expr) -> usize {
    let mut leaves = Vec::new();
    crate::inequality::conjuncts(e, &mut leaves);
    leaves.iter().filter(|e| matches!(e, Expr::Equation { .. } | Expr::Assign { .. })).count()
}

/// Kommandoen tar bare ett argument.
fn alone(rest: &[Expr], wrong: Wrong) -> Result<()> {
    if rest.is_empty() { Ok(()) } else { Err(wrong()) }
}

/// `Løs(likning)`, `Løs(likning; variabel)` og eventuelle antakelser eller et intervall etter det.
/// Finner den eksakte veien ikke svar, søkes det numerisk (se [`numeric_fallback`]).
fn solve(command: Command, first: &Expr, rest: &[Expr], wrong: Wrong) -> Result<Expr> {
    let found = solve_rows(command, first, rest, wrong)?;
    Ok(rounded_inside(first, found))
}

/// Sifrene appen viser et tallsvar med (`engine::DIGITS` i setika-api).
const SHOWN_DIGITS: i32 = 10;

/// E59 F6: en rot like ved en kant av definisjonsmengden (`ln(x² − 2)` nær `√2`) kan avrundes ut
/// av mengden. Da står tallet avrundet mot innsiden, med like mange siffer som appen viser.
fn rounded_inside(question: &Expr, found: Expr) -> Expr {
    let equations: Vec<&Expr> = match question {
        Expr::List(items) => items.iter().filter(|e| matches!(e, Expr::Equation { .. })).collect(),
        Expr::Equation { .. } => vec![question],
        _ => return found,
    };
    let [Expr::Equation { lhs, rhs }] = equations.as_slice() else { return found };
    let both = Expr::binary(BinaryOp::Sub, (**lhs).clone(), (**rhs).clone());
    let inside = |var: &str, v: f64| {
        decimal::decimal_expr(v, 17)
            .is_ok_and(|at| crate::in_domain(&both, var, &at).unwrap_or(true))
    };
    fn walk(e: &Expr, inside: &dyn Fn(&str, f64) -> bool) -> Expr {
        if let Expr::Equation { lhs, rhs } = e
            && let Expr::Symbol(var) = &**lhs
            && let Some(v) = decimal_value(rhs)
        {
            let shown = setika_expr::format::round_significant(v, SHOWN_DIGITS as u8);
            // Roten oppfyller likningen, så den ligger i mengden, selv når tallet med tolv siffer
            // fra løseren ikke gjør det. Blir tallet et heltall (en pol i `1`), viser appen alle
            // sifrene i stedet (E58 (3)).
            if shown.fract() != 0.0 && !inside(var, shown) {
                let step = 10f64.powi(v.abs().log10().floor() as i32 + 1 - SHOWN_DIGITS);
                let nearest = [shown + step, shown - step]
                    .into_iter()
                    .filter(|w| inside(var, *w))
                    .min_by(|a, b| (a - v).abs().total_cmp(&(b - v).abs()));
                if let Some(w) = nearest
                    && let Ok(value) = decimal::decimal_expr(w, SHOWN_DIGITS as u8)
                {
                    return Expr::equation((**lhs).clone(), value);
                }
            }
            return e.clone();
        }
        e.map_children(|c| walk(c, inside))
    }
    walk(&found, &inside)
}

/// Et desimaltall, også med minus foran.
fn decimal_value(e: &Expr) -> Option<f64> {
    match e {
        Expr::Number(n @ setika_expr::Number::Decimal { .. }) => Some(n.to_f64()),
        Expr::Unary { op: setika_expr::UnaryOp::Neg, expr } => decimal_value(expr).map(|v| -v),
        _ => None,
    }
}

fn solve_rows(command: Command, first: &Expr, rest: &[Expr], wrong: Wrong) -> Result<Expr> {
    let (stripped, conditions) = lift_conditions(first);
    if !conditions.is_empty() {
        // `Når(verdi, betingelse)` fra en rekke eller en funksjon med definisjonsmengde: verdien
        // står i likningen, betingelsen følger med som en del av oppgaven, så løsninger der rekken
        // divergerer eller funksjonen ikke er definert, forkastes.
        let combined = match stripped {
            Expr::List(mut items) => {
                items.extend(conditions);
                Expr::List(items)
            }
            other => {
                let mut items = vec![other];
                items.extend(conditions);
                Expr::List(items)
            }
        };
        return solve_rows(command, &combined, rest, wrong);
    }
    // `Løs(f(x) = 16)` med `f` definert på en mengde: likningen kommer med mengdens ulikheter,
    // som om de var skrevet etter variabelen.
    let (first, restriction) = match first {
        Expr::Assign { params: Some(_), pieces, .. } => match pieces.as_slice() {
            [Piece { value, condition: Some(domain) }] => (value, Some((first, domain))),
            _ => (first, None),
        },
        other => (other, None),
    };
    let extended =
        restriction.and_then(|(wrapper, domain)| restricted_solve(wrapper, rest, domain));
    let rest = extended.as_deref().unwrap_or(rest);
    // Den eksakte veien har sitt eget budsjett: går det tomt (`TooLarge`), har det numeriske søket
    // fortsatt sitt.
    set_only_searched(false);
    let (exact, searched) = crate::budget::searching(|| {
        if command == Command::Solve {
            crate::budget::outside(|| {
                crate::budget::run(&[first], || solve_exact(command, first, rest, wrong))
            })
        } else {
            solve_exact(command, first, rest, wrong)
        }
    });
    // Et søk uten treff viser ikke at likningen ikke har løsninger.
    let exact = match exact {
        Ok(Expr::List(found)) if command == Command::Solve && searched && found.is_empty() => {
            Err(CasError::CannotSolve)
        }
        other => other,
    };
    // Er svaret bare tall funnet ved søk, er det ikke bevist: det grundigere numeriske søket får
    // sjekke det (en rot like ved en pol kan ellers skrives som selve polen). Gir det ikke svar,
    // står det første.
    let exact = match exact {
        Ok(found) if command == Command::Solve && take_only_searched() => {
            let before = crate::budget::peek_approximated();
            let caveat = crate::budget::peek_caveat();
            let again = crate::budget::outside(|| {
                crate::budget::run(&[first], || numeric_fallback(first, rest))
            });
            match again {
                // Kom de første tallene fra en vei som teller røttene (polynomer), og finner søket
                // like mange, er lista fortsatt bevist fullstendig (E20a).
                Ok(better) => {
                    if !caveat.searched && same_count(&found, &better) {
                        crate::budget::set_caveat(caveat);
                    }
                    Ok(better)
                }
                // Finner det grundigere søket ingenting, er det første svaret ikke til å stole på
                // (en «rot» på kanten av definisjonsmengden).
                Err(e) if is_nothing_found(&e) => Err(e),
                Err(_) => {
                    crate::budget::set_approximated(before);
                    Ok(found)
                }
            }
        }
        other => other,
    };
    match exact {
        // Uendelig mange løsninger i et intervall: søket kan si hvor ulikheten holder.
        Err(CasError::Unsupported(m))
            if command == Command::Solve && m.code == msg!("cas.infinitelyManySolutions").code =>
        {
            let found = crate::budget::outside(|| {
                crate::budget::run(&[first], || numeric_fallback(first, rest))
            });
            // `|x − 3| + |x + 1| = 4` holder på `−1 ≤ x ≤ 3`: svaret er der både `≤` og `≥`
            // holder (E33, forslag fra implementereren), også med grenser på `x`.
            let both_ways = || match first {
                Expr::Equation { lhs, rhs } => {
                    let mut both = vec![
                        Expr::relation(RelOp::Le, (**lhs).clone(), (**rhs).clone()),
                        Expr::relation(RelOp::Ge, (**lhs).clone(), (**rhs).clone()),
                    ];
                    // Betingelsene (`x > 0`) hører til systemet av ulikheter.
                    let (conditions, others): (Vec<&Expr>, Vec<&Expr>) =
                        rest.iter().partition(|r| is_condition(r));
                    both.extend(conditions.into_iter().cloned());
                    let others: Vec<Expr> = others.into_iter().cloned().collect();
                    solve_exact(command, &Expr::List(both), &others, wrong).ok()
                }
                _ => None,
            };
            match found {
                // Søket fant stykket; ulikhetene gir det eksakt når de kan.
                Err(CasError::Unsupported(stretch)) if &*stretch.code == "cas.holdsOnInterval" => {
                    both_ways().ok_or(CasError::Unsupported(stretch))
                }
                // Gir ulikhetene ikke svar, står feilen.
                _ => both_ways().ok_or(CasError::Unsupported(m)),
            }
        }
        Err(e) if command == Command::Solve && numeric_fallback_applies(&e) => {
            // Det numeriske søket får sitt eget budsjett: den eksakte veien kan ha brukt mye.
            let found = crate::budget::outside(|| {
                crate::budget::run(&[first], || numeric_fallback(first, rest))
            });
            found.map_err(|f| numeric_failure(e, f))
        }
        other => other,
    }
}

/// Feilene der `Løs` går over til et numerisk søk: den eksakte veien ga opp (`CannotSolve`), brukte
/// opp budsjettet sitt (`TooLarge`), eller fant uendelig mange løsninger det kan søkes i et intervall etter. En bevist tom løsningsmengde
/// er et svar, ikke en feil, og kommer aldri hit.
fn numeric_fallback_applies(e: &CasError) -> bool {
    match e {
        CasError::CannotSolve | CasError::TooLarge => true,
        CasError::Unsupported(m) => m.code == msg!("cas.veryManySolutions").code,
        _ => false,
    }
}

/// Fant det numeriske søket ingenting (uten at det er et bevis for at løsningsmengden er tom)?
fn is_nothing_found(e: &CasError) -> bool {
    matches!(e, CasError::Unsupported(m)
        if ["cas.noSolutionInInterval", "cas.noSolutionTryInterval", "cas.numericNoSolution"]
            .contains(&&*m.code))
}

/// Feilen når heller det numeriske søket ikke ga svar. Et søk uten treff meldes som det
/// (`noSolutionInInterval`: ikke et bevis for at løsningsmengden er tom), og en likning som holder
/// på et helt stykke (`sign(x) = 1`) sier hvor; ellers gjelder feilen
/// fra den eksakte veien.
fn numeric_failure(exact: CasError, searched: CasError) -> CasError {
    let holds_on_stretch = matches!(&searched, CasError::Unsupported(m)
        if &*m.code == "cas.holdsOnInterval");
    // «Svært mange løsninger, oppgi et intervall» gjelder ikke når intervallet er oppgitt og tomt.
    let empty_interval = matches!((&exact, &searched), (CasError::Unsupported(e), CasError::Unsupported(s))
        if &*e.code == "cas.veryManySolutions" && &*s.code == "cas.noSolutionInInterval");
    if (is_nothing_found(&searched) || holds_on_stretch) && matches!(exact, CasError::CannotSolve)
        || empty_interval
    {
        searched
    } else {
        exact
    }
}

/// Den eksakte veien: likningen, ulikheten eller systemet løst symbolsk.
fn solve_exact(command: Command, first: &Expr, rest: &[Expr], wrong: Wrong) -> Result<Expr> {
    let found = solve_exact_in(command, first, rest, wrong)?;
    // `KLøs` løser over ℂ: «alle verdier» er da alle komplekse tall.
    Ok(if command == Command::Solve { found } else { crate::condition::over_complex(&found) })
}

fn solve_exact_in(command: Command, first: &Expr, rest: &[Expr], wrong: Wrong) -> Result<Expr> {
    let (vars, extra) = match rest.split_first() {
        Some((v, extra)) => match variables(v) {
            Some(vars) => (vars, extra),
            None => (Vec::new(), rest),
        },
        None => (Vec::new(), rest),
    };
    if matrix::involves(first) {
        if command != Command::Solve || !extra.is_empty() {
            return Err(wrong());
        }
        return Ok(solutions(matrix::solve(first, &vars)?));
    }
    // Vilkår på den ukjente (`0 < x < π`, og mengden til en funksjon i likningen) er en del av
    // oppgaven. Vilkår på de andre bokstavene er antakelser. I et system hører alle til oppgaven.
    let system = vars.len() > 1 || equation_count(first) > 1;
    let unknown = match vars.as_slice() {
        [] => crate::solve::default_variable(&first.free_symbols()).ok(),
        [v] => Some(v.clone()),
        _ => None,
    };
    if !extra.iter().all(is_assumption) {
        return Err(wrong());
    }
    let mut given = Vec::new();
    for e in extra {
        match e {
            Expr::List(items) => {
                items.iter().for_each(|i| leaves(i, BinaryOp::And, &mut given));
            }
            e => leaves(e, BinaryOp::And, &mut given),
        }
    }
    let (bounds, assumed): (Vec<&Expr>, Vec<&Expr>) = given
        .into_iter()
        .partition(|e| system || unknown.as_ref().is_some_and(|v| e.free_symbols().contains(v)));
    let mut assumptions = Assumptions::new();
    for e in assumed {
        assumptions.add_expr(e)?;
    }
    let question = match &unknown {
        Some(v) if vars.len() == 1 || !(system || bounds.is_empty()) => implicit_products(first, v),
        _ => first.clone(),
    };
    let question = if bounds.is_empty() {
        question
    } else {
        assumptions.check(&first.free_symbols())?;
        let mut items = match question {
            Expr::List(items) => items,
            other => vec![other],
        };
        items.extend(bounds.into_iter().cloned());
        Expr::List(items)
    };
    let question = match question {
        Expr::List(items) if items.iter().any(is_condition) => {
            Expr::List(items.into_iter().map(equals_zero).collect())
        }
        other => other,
    };
    let domain = if command == Command::Solve { Domain::Real } else { Domain::Complex };
    let mut list = crate::solve_assuming(&question, &vars, domain, &assumptions)?;
    angle::mark_periodic(&mut list, &question, &vars);
    Ok(solutions(list))
}

/// Et uttrykk uten likhetstegn i `Løs` er likningen `uttrykk = 0`, også ved siden av et vilkår:
/// `Løs(x^2 - 4, x > 0)`.
fn equals_zero(e: Expr) -> Expr {
    match e {
        Expr::Equation { .. }
        | Expr::Relation { .. }
        | Expr::Assign { .. }
        | Expr::List(_)
        | Expr::Binary { op: BinaryOp::And | BinaryOp::Or, .. } => e,
        e => Expr::equation(e, Expr::int(0)),
    }
}

/// `e` uten `Når(verdi, ulikheter…)`-merker (verdien blir stående), og ulikhetene fra dem.
/// Merker med andre betingelser enn ulikheter (heltallsparametre, grader) står urørt.
fn lift_conditions(e: &Expr) -> (Expr, Vec<Expr>) {
    let mut found = Vec::new();
    let out = lift(e, &mut found);
    (out, found)
}

/// En ulikhet, eller flere på rad (`-1/2 ≤ x ≤ 3`).
fn is_inequality(e: &Expr) -> bool {
    match e {
        Expr::Relation { .. } => true,
        Expr::Binary { op: BinaryOp::And, lhs, rhs } => is_inequality(lhs) && is_inequality(rhs),
        _ => false,
    }
}

fn lift(e: &Expr, found: &mut Vec<Expr>) -> Expr {
    if let Expr::Call { name, args } = e
        && name == crate::condition::WHEN
        && let Some((value, conds)) = args.split_first()
        && !conds.is_empty()
        && conds.iter().all(is_inequality)
    {
        found.extend(conds.iter().cloned());
        return lift(value, found);
    }
    e.map_children(|c| lift(c, found))
}

/// Argumentene til `Løs` med ulikhetene i definisjonsmengden `domain` lagt til etter variabelen,
/// foran vilkårene brukeren selv ga. `None` når det løses for en annen bokstav.
fn restricted_solve(wrapper: &Expr, rest: &[Expr], domain: &Expr) -> Option<Vec<Expr>> {
    let Expr::Assign { params: Some(params), pieces, .. } = wrapper else { return None };
    let [Piece { value, .. }] = pieces.as_slice() else { return None };
    let (var, extra) = match rest.split_first() {
        Some((v, extra)) if variables(v).is_some() => (variables(v)?, extra),
        _ => (vec![params.first()?.clone()], rest),
    };
    let [var] = var.as_slice() else { return None };
    if value.free_symbols().is_empty() {
        return None;
    }
    let mut leaves = Vec::new();
    super::leaves(domain, BinaryOp::And, &mut leaves);
    leaves.iter().all(|l| l.free_symbols().contains(var)).then(|| {
        let mut out = vec![Expr::symbol(var.clone())];
        out.extend(leaves.into_iter().chain(extra).cloned());
        out
    })
}

/// Det numeriske søket `Løs` går over til når den eksakte veien ikke finner svar (A9, brukerens
/// valg 2026-12-15). Svaret er tilnærmet, og søket som ikke finner noe, er ikke noe bevis: det
/// gir en feil og aldri en tom løsningsmengde. Betingelser i likningen (`6 <= x <= 12`) er
/// søkeområdet; mangler en grense, søkes det i [`crate::solve::SEARCHED`].
fn numeric_fallback(first: &Expr, rest: &[Expr]) -> Result<Expr> {
    let wrong = || CasError::CannotSolve;
    // `Løs({x^3 - x = 0.2, x >= 0.5, x <= 2})`: betingelsene i listen hører til søkeområdet.
    let (split, inside) = match first {
        Expr::List(items) if items.iter().any(is_condition) => {
            let (conds, eqs): (Vec<_>, Vec<_>) = items.iter().cloned().partition(is_condition);
            let one = match eqs.len() {
                1 => eqs.into_iter().next().unwrap_or_else(|| unreachable!()),
                _ => Expr::List(eqs),
            };
            (one, conds)
        }
        other => (other.clone(), Vec::new()),
    };
    let first = &split;
    let joined: Vec<Expr> = rest.iter().chain(&inside).cloned().collect();
    let rest = joined.as_slice();
    let (vars, conditions) = match rest.split_first() {
        Some((v, after)) => match variables(v) {
            Some(vars) => (vars, after),
            None => (Vec::new(), rest),
        },
        None => (Vec::new(), rest),
    };
    let flatten: Vec<Expr> = conditions
        .iter()
        .flat_map(|c| match c {
            Expr::List(items) => items.clone(),
            other => vec![other.clone()],
        })
        .collect();
    let list = if flatten.is_empty() {
        // Trappefunksjoner (`floor`) har hele intervaller av løsninger, som et søk uten intervall
        // ikke finner.
        if has_jumps(first) {
            return Err(wrong());
        }
        crate::numeric_solve(first, &vars)?
    } else {
        let all = flatten.iter().cloned().reduce(|a, b| Expr::binary(BinaryOp::And, a, b));
        let var = match vars.as_slice() {
            [v] => v.clone(),
            [] => {
                let mut free = flatten.iter().flat_map(Expr::free_symbols).collect::<Vec<_>>();
                free.dedup();
                match free.as_slice() {
                    [v] => v.clone(),
                    _ => return Err(wrong()),
                }
            }
            _ => return Err(wrong()),
        };
        let Some(condition) = all else { return Err(wrong()) };
        let bounds = setika_expr::domain::bounds(&condition, &var).map_err(|_| wrong())?;
        if has_jumps(first) && (bounds.lower.is_none() || bounds.upper.is_none()) {
            return Err(wrong());
        }
        let end = |b: Option<&Bound>, open: f64| b.map_or(Ok(open), |b| real(&b.value));
        let low = end(bounds.lower.as_ref(), crate::solve::SEARCHED.0)?;
        let high = end(bounds.upper.as_ref(), crate::solve::SEARCHED.1)?;
        let found = crate::numeric_solve_between(first, &var, low, high)?;
        // Grensene i søket er lukkede; ulikhetene (`0 < x`) avgjør hvilke treff som blir stående.
        let ends: Vec<Bound> = bounds.lower.into_iter().chain(bounds.upper).collect();
        let kept = within(found, &var, &condition, &ends, first);
        if kept.is_empty() {
            return Err(crate::solve::nothing_found(low, high));
        }
        kept
    };
    NUMERIC_USED.with(|used| used.set(true));
    Ok(solutions(list))
}

/// Har de to svarene like mange løsninger?
fn same_count(a: &Expr, b: &Expr) -> bool {
    matches!((a, b), (Expr::List(x), Expr::List(y)) if x.len() == y.len())
}

pub(super) fn set_only_searched(value: bool) {
    ONLY_SEARCHED.with(|f| f.set(value));
}

fn take_only_searched() -> bool {
    ONLY_SEARCHED.with(|f| f.replace(false))
}

/// Har uttrykket funksjoner med sprang (`floor`, `sign`)?
fn has_jumps(e: &Expr) -> bool {
    matches!(e, Expr::Call { name, .. } if crate::funcs::has_jumps(name))
        || e.children().into_iter().any(has_jumps)
}

thread_local! {
    /// Besto det siste svaret fra `solve_exact` bare av tall funnet ved søk?
    static ONLY_SEARCHED: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    /// Gikk siste `Løs` over til det numeriske søket? Telleregelen (`counts`) trenger å vite det.
    static NUMERIC_USED: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Nullstill merket for et nytt kall.
pub(super) fn clear_numeric_used() {
    NUMERIC_USED.with(|used| used.set(false));
}

/// Brukte kallet siden [`clear_numeric_used`] det numeriske søket?
pub(super) fn numeric_used() -> bool {
    NUMERIC_USED.with(std::cell::Cell::get)
}

/// Treffene i det lukkede intervallet mellom `ends` som oppfyller `condition`; en betingelse som
/// ikke kan avgjøres, holder treffet igjen. Et avrundet treff ved en ende avgjøres av [`at_end`].
fn within(
    found: Vec<Solution>,
    var: &str,
    condition: &Expr,
    ends: &[Bound],
    equation: &Expr,
) -> Vec<Solution> {
    let satisfied = |x: &Expr, exact: bool| {
        if !exact && let Some(kept) = real(x).ok().and_then(|v| at_end(v, ends, var, equation)) {
            return kept;
        }
        crate::substitute(condition, var, x).ok().and_then(|c| crate::decide(&c)) != Some(false)
    };
    found
        .into_iter()
        .filter(|s| match s {
            Solution::Values { values, exact, .. } => {
                values.iter().all(|(name, x)| name != var || satisfied(x, *exact))
            }
            _ => true,
        })
        .collect()
}

/// Skal det avrundede treffet `v` ved en ende av søkeområdet beholdes? `None` når det ikke ligger
/// ved en ende. Et treff har tolv sifre, så roten `2π` ble `6.28318530718 > 2π` og falt ut av
/// `x <= 2π`, og `π/2` ble `1.57079632679 < π/2` og ble med i `x < π/2`. Derfor spørres enden selv:
/// - Er den en løsning, er treffet enden, og hører med når intervallet er lukket der.
/// - Er den bevist ikke en løsning, også fordi likningen er udefinert der (`ln(x - 2)` i 2), er treffet
///   en rot innenfor: søket gikk bare i intervallet.
/// - Kan det ikke avgjøres, teller et treff som er enden i alle sifre, som enden.
fn at_end(v: f64, ends: &[Bound], var: &str, equation: &Expr) -> Option<bool> {
    // En dobbel rot finnes bare med halvparten av sifrene.
    const NEAR: f64 = 1e-7;
    // Halve siste siffer av tolv, med margin for søket selv.
    const ROUNDED: f64 = 1e-11;
    ends.iter().find_map(|end| {
        let e = real(&end.value).ok()?;
        let distance = (v - e).abs() / e.abs().max(1.0);
        if distance > NEAR {
            return None;
        }
        let zero = match equation {
            Expr::Equation { .. } => equation.clone(),
            other => Expr::equation(other.clone(), Expr::int(0)),
        };
        let solves =
            crate::substitute(&zero, var, &end.value).ok().and_then(|at| crate::decide(&at));
        match solves {
            Some(true) => Some(end.closed),
            _ if distance > ROUNDED => None,
            Some(false) => Some(true),
            None if undefined_at(&zero, var, &end.value) => Some(true),
            None => Some(end.closed),
        }
    })
}

/// Bryter `at` et krav likningen stiller (`ln(x - 2)` i 2)?
fn undefined_at(equation: &Expr, var: &str, at: &Expr) -> bool {
    let Ok(at) = crate::convert::from_expr(at) else { return false };
    let mut demands = Vec::new();
    crate::constraint::as_written(equation, var, &mut demands);
    let at = [(var.to_owned(), at)];
    demands.iter().any(|c| !c.allows(&at, true))
}

fn derivative(first: &Expr, rest: &[Expr], wrong: Wrong) -> Result<Expr> {
    let (f, hint) = function(first)?;
    let (var, order) = match rest {
        [] => (variable_of(&f, hint)?, 1),
        [a] => match symbol(a) {
            Some(v) => (own_variable(&f, hint.as_deref(), v, false)?, 1),
            None => (variable_of(&f, hint)?, derivative_order(a, wrong)?),
        },
        [v, k] => (
            own_variable(&f, hint.as_deref(), symbol(v).ok_or_else(wrong)?, false)?,
            derivative_order(k, wrong)?,
        ),
        _ => return Err(wrong()),
    };
    crate::derivative(&f, &var, order)
}

/// Analysens fundamentalteorem: `d/dx ∫ f(t) dt` fra `a(x)` til `b(x)` er `f(b)·b' − f(a)·a'`.
/// Integranden trenger ikke ha en elementær antiderivert. `None` når argumentene ikke har den
/// formen, og da regnes uttrykket som vanlig.
pub(super) fn fundamental_theorem(args: &[Expr]) -> Option<Result<Expr>> {
    let Expr::Call { name, args: inner } = args.first()? else { return None };
    if command_op(name) != Some(CasOp::Integral) {
        return None;
    }
    let [body, Expr::Symbol(t), a, b] = inner.as_slice() else { return None };
    let var = match &args[1..] {
        [] => {
            let mut free = b.free_symbols();
            free.extend(a.free_symbols());
            crate::solve::default_variable(&free).ok()?
        }
        [Expr::Symbol(v)] => v.clone(),
        _ => return None,
    };
    let moves = |e: &Expr| e.free_symbols().contains(&var);
    // Er integrasjonsvariabelen den samme (`Integral(ln(x); x, 1, x)`), er den i `body` bundet.
    if (!moves(a) && !moves(b)) || (*t != var && moves(body)) {
        return None;
    }
    let term = |bound: &Expr| -> Result<Option<Expr>> {
        if !moves(bound) {
            return Ok(None);
        }
        let value = crate::substitute(body, t, bound)?;
        let slope = crate::derivative(bound, &var, 1)?;
        Ok(Some(Expr::binary(BinaryOp::Mul, value, slope)))
    };
    let result = (|| {
        let upper = term(b)?;
        let lower = term(a)?;
        let sum = match (upper, lower) {
            (Some(u), Some(l)) => Expr::binary(BinaryOp::Sub, u, l),
            (Some(u), None) => u,
            (None, Some(l)) => Expr::unary(setika_expr::UnaryOp::Neg, l),
            (None, None) => return Err(CasError::CannotIntegrate),
        };
        crate::simplify(&sum)
    })();
    Some(result)
}

fn integral(first: &Expr, rest: &[Expr], wrong: Wrong) -> Result<Expr> {
    let (f, hint) = function(first)?;
    match rest {
        [] => crate::integrate(&f, &variable_of(&f, hint)?),
        [v] => crate::integrate(
            &f,
            &own_variable(&f, hint.as_deref(), symbol(v).ok_or_else(wrong)?, false)?,
        ),
        [a, b] => crate::integrate_definite(&f, &variable_of(&f, hint)?, a, b),
        [v, a, b] => {
            let var = own_variable(&f, hint.as_deref(), symbol(v).ok_or_else(wrong)?, false)?;
            crate::integrate_definite(&f, &var, a, b)
        }
        _ => Err(wrong()),
    }
}

/// Navnene og verdiene i `Bytt(uttrykk; x = 3, y = 2)` og `Bytt(uttrykk; x, 3)`.
pub(crate) fn substitution_pairs(rest: &[Expr]) -> Option<Vec<(String, Expr)>> {
    let items = match rest {
        [] => return None,
        [v, value] if symbol(v).is_some() => {
            return Some(vec![(symbol(v)?.to_owned(), value.clone())]);
        }
        [Expr::List(items)] => items.as_slice(),
        other => other,
    };
    items
        .iter()
        .map(|e| match e {
            Expr::Equation { lhs, rhs } => Some((symbol(lhs)?.to_owned(), (**rhs).clone())),
            Expr::Assign { name, params: None, pieces } => {
                Some((name.clone(), pieces[0].value.clone()))
            }
            _ => None,
        })
        .collect()
}

fn substitute(first: &Expr, rest: &[Expr], wrong: Wrong) -> Result<Expr> {
    let pairs = substitution_pairs(rest).ok_or_else(wrong)?;
    // Røttene av en løsningsmengde kan falle sammen når en parameter får en verdi
    // (`x = -2 ∨ x = -2` for `x^2 + b x + 4 = 0` med b = 4): hver rot står én gang (E33).
    // Bare alternative løsninger av samme ukjente slås sammen (`condition::solution_groups`, med
    // `Når(løsning, vilkår)` som løsningen); en vanlig liste av likninger beholder alle ledd.
    let solutions = |e: &Expr| match e {
        Expr::List(items) => {
            let bases = items
                .iter()
                .map(|i| match i {
                    Expr::Call { name, args }
                        if name == crate::condition::WHEN && !args.is_empty() =>
                    {
                        args[0].clone()
                    }
                    other => other.clone(),
                })
                .collect();
            crate::condition::solution_groups(&Expr::List(bases)).is_some()
        }
        _ => false,
    };
    // En verdi der uttrykket slik det er skrevet ikke er definert, gir en feil (D345), ikke verdien av
    // det forenklede uttrykket. En løsningsmengde og et svar med vilkår har egne regler.
    if !solutions(first)
        && !crate::has_conditions(first)
        && let at = crate::constraint::undefined_where(first, &pairs, false)
        && let Some(error) = crate::constraint::undefined_message(&at)
        && crate::undefined::applies(first, &pairs)
    {
        return Err(CasError::InvalidInput(error));
    }
    let substituted = crate::substitute_all(first, &pairs)?;
    let all_values = |e: &Expr| crate::condition::all_unknowns(e).is_some_and(|a| a.len() == 1);
    // Grenen der alle verdier løser likningen (`x ∈ ℝ når a = 0 og b = 0`), som gjelder etter
    // `Bytt`, rommer de andre røttene: den står alene (E35).
    let had_all_branch = matches!(first, Expr::List(items) if items.iter().any(|i| {
        matches!(i, Expr::Call { name, args } if name == crate::condition::WHEN
            && args.first().is_some_and(all_values))
    }));
    match substituted {
        Expr::List(items) if had_all_branch && items.iter().any(all_values) => {
            Ok(Expr::List(items.into_iter().filter(all_values).take(1).collect()))
        }
        Expr::List(items) if solutions(first) && solutions(&Expr::List(items.clone())) => {
            let mut once: Vec<Expr> = Vec::with_capacity(items.len());
            for item in items {
                if !once.contains(&item) {
                    once.push(item);
                }
            }
            Ok(Expr::List(once))
        }
        other => Ok(other),
    }
}

/// Et helt tall fra 1: nummeret på et punkt (`Ekstremalpunkt(f, 1)`).
fn positive_whole(e: &Expr) -> bool {
    eval_f64(e, &EmptyEnv).is_ok_and(|v| v >= 1.0 && v.fract() == 0.0 && v.is_finite())
}

/// En punktkommando tar definisjonsmengden på funksjonen, ikke et intervall som `Løs`.
fn needs_domain(e: CasError) -> CasError {
    match e {
        CasError::Unsupported(m) if m.code == msg!("cas.veryManySolutions").code => {
            CasError::Unsupported(msg!("cas.veryManyPoints"))
        }
        other => other,
    }
}

/// Nullpunkter, topp-, bunn-, terrasse- og vendepunkter.
fn points(command: Command, first: &Expr, rest: &[Expr], wrong: Wrong) -> Result<Expr> {
    let (f, hint) = function(first)?;
    let body = f.clone();
    let f = keep_domain(first, f);
    // Kommandoene har også formen med nummer på punktet (`Toppunkt(f, 2)`), som figuren lager. Et
    // nummer som ikke er et helt tall fra 1, sier hva som gjelder i stedet for å vise bruken uten
    // nummer (E106).
    let numbered = matches!(
        command,
        Command::Roots
            | Command::Extremum
            | Command::LocalMaximum
            | Command::LocalMinimum
            | Command::StationaryInflection
            | Command::Inflection
    );
    let var = match rest {
        [] => variable_of(&f, hint)?,
        [v] if numbered && v.free_symbols().is_empty() && !positive_whole(v) => {
            return invalid(msg!("cas.pointNumber"));
        }
        [v] => own_variable(&body, hint.as_deref(), symbol(v).ok_or_else(wrong)?, true)?,
        // Definisjonsmengden hører til funksjonen; et intervall som argument finnes ikke lenger,
        // heller ikke etter et nummer på punktet (`Ekstremalpunkt(f, 1, -20, 20)`, E106).
        [_, _] => return invalid(msg!("cas.intervalRemoved")),
        [n, a, b]
            if numbered
                && (n.free_symbols().is_empty() || matches!(n, Expr::Symbol(_)))
                && a.free_symbols().is_empty()
                && b.free_symbols().is_empty() =>
        {
            return invalid(msg!("cas.intervalRemoved"));
        }
        _ => return Err(wrong()),
    };
    let kinds: &[PointKind] = match command {
        // Med ukjente tall (`a*x^2 - 4`) avhenger nullpunktene av dem: svaret har de samme vilkårene
        // som `Løs`, og definisjonsmengden tar bort løsningene utenfor.
        Command::Roots if body.free_symbols().iter().any(|s| *s != var) => {
            return general_zeros(&f, &var, wrong);
        }
        Command::Roots => {
            return match crate::roots(&f, &var, None) {
                Ok(list) => Ok(Expr::List(list)),
                // Uendelig mange nullpunkter: den generelle løsningen, på samme form som
                // `Løs(f = 0)` (`x = k·π (k ∈ ℤ)`). En halvåpen definisjonsmengde gir grenser på
                // `k`: `Løs({f = 0, x ≥ 0}; x)` gir `x = k·π (k ∈ ℤ, k ≥ 0)`.
                Err(CasError::Unsupported(m))
                    if m.code == msg!("cas.infinitelyManyPoints").code =>
                {
                    general_zeros(&f, &var, wrong)
                }
                Err(e) => Err(e),
            };
        }
        Command::Inflection => return Ok(Expr::List(crate::inflection_points(&f, &var, None)?)),
        Command::LocalMaximum => &[PointKind::Maximum],
        Command::LocalMinimum => &[PointKind::Minimum],
        Command::StationaryInflection => &[PointKind::Terrace],
        // Et terrassepunkt er ikke et ekstremalpunkt; det finnes bare via `Terrassepunkt`.
        _ => &[PointKind::Maximum, PointKind::Minimum],
    };
    let found = match crate::stationary_points(&f, &var, None, None, kinds) {
        Ok(found) => found,
        Err(CasError::Unsupported(m))
            if m.code == msg!("cas.infinitelyManyPoints").code
                && !kinds.contains(&PointKind::Terrace) =>
        {
            return general_extrema(&f, &var, kinds).map_err(|e| match e {
                CasError::Unsupported(_) => CasError::Unsupported(m),
                other => other,
            });
        }
        Err(e) => return Err(e),
    };
    // `Ekstremalpunkt` gir flere typer i samme liste; da står typen foran hvert punkt.
    let labelled = kinds.len() > 1;
    Ok(Expr::List(
        found
            .into_iter()
            .map(|(kind, point)| match labelled {
                true => Expr::equation(Expr::symbol(label(kind)), point),
                false => point,
            })
            .collect(),
    ))
}

/// Topp- og bunnpunktene som familier med heltallsparameter: `(π/2 + k·2π, 1)` med `k ∈ ℤ`.
/// Typen står foran punktet når flere typer er med, som i den endelige listen.
fn general_extrema(f: &Expr, var: &str, kinds: &[PointKind]) -> Result<Expr> {
    let node = crate::function::function_node(f)?;
    let strict = crate::analysis::domain::given_domain(f).is_some();
    let domain = crate::analysis::domain::domain_of(f, var)?;
    let Some(families) = crate::analysis::periodic::extrema(&node, var, (&domain, strict))? else {
        return unsupported(msg!("cas.infinitelyManyPoints"));
    };
    let mut known = f.free_symbols();
    known.insert(var.to_owned());
    let Some(name) = angle::PERIODIC_NAMES.iter().find(|n| !known.contains(**n)) else {
        return unsupported(msg!("cas.infinitelyManyPoints"));
    };
    let k = crate::node::sym(name);
    let labelled = kinds.len() > 1;
    let mut items = Vec::new();
    for family in families {
        let Some(kind) = family.kind.filter(|k| kinds.contains(k)) else { continue };
        let x = crate::simplify::expand(&family.x.subs(&family.param, &k))?;
        // Verdien er den samme for hele familien: regn den ut for `k = 0` og kontroller resten.
        let at = |i: i64| family.value.subs(&family.param, &crate::node::n(i));
        let y = crate::simplify::simplify(&at(0))?;
        let same = |i: i64| {
            let (a, b) = (crate::numeric::value(&at(i)), crate::numeric::value(&y));
            a.zip(b).is_some_and(|(a, b)| (a - b).abs() <= 1e-9 * (1.0 + b.abs()))
        };
        if y.has_symbols() || ![1, 2, 3, -1, -2].into_iter().all(same) {
            return unsupported(msg!("cas.infinitelyManyPoints"));
        }
        let point = Expr::Tuple(vec![crate::convert::to_expr(&x)?, crate::convert::to_expr(&y)?]);
        let item = match labelled {
            true => Expr::equation(Expr::symbol(label(kind)), point),
            false => point,
        };
        let mut args = vec![item];
        for c in family.limits.constraints(&k) {
            args.push(crate::condition::relation(&c)?);
        }
        args.push(Expr::call(angle::INTEGER, vec![Expr::symbol(*name)]));
        items.push(Expr::call(crate::condition::WHEN, args));
    }
    Ok(Expr::List(items))
}

/// Den generelle løsningen av `f = 0`, som `Løs` skriver den. Har funksjonen en definisjonsmengde
/// med grenser på den ukjente, følger de med som i `Løs({f = 0, x ≥ 0}; x)`.
fn general_zeros(f: &Expr, var: &str, wrong: Wrong) -> Result<Expr> {
    let body = crate::function::body(f)?;
    let equation = Expr::equation(body.clone(), Expr::int(0));
    if let Some(domain) = crate::analysis::domain::given_domain(f) {
        let Some(bounds) = restricted_solve(f, &[], domain) else {
            return unsupported(msg!("cas.infinitelyManyPoints"));
        };
        return solve(Command::Solve, &equation, &bounds, wrong);
    }
    if equation.free_symbols().iter().any(|s| s != var) {
        return solve(Command::Solve, &equation, &[Expr::symbol(var)], wrong);
    }
    let vars = [var.to_owned()];
    let mut list = crate::solve_assuming(&equation, &vars, Domain::Real, &Assumptions::new())?;
    angle::mark_periodic(&mut list, &equation, &vars);
    Ok(solutions(list))
}

/// Navnet på typen, det samme som kommandoen som finner den.
fn label(kind: PointKind) -> &'static str {
    commands::norwegian(Op::Cas(match kind {
        PointKind::Maximum => CasOp::LocalMaximum,
        PointKind::Minimum => CasOp::LocalMinimum,
        PointKind::Terrace => CasOp::StationaryInflection,
    }))
}

/// `Tangent(punkt, f)`, og `Tangent(punkt, f, n)` for tangent nr. `n` når det går flere gjennom
/// punktet (som for en sirkel).
fn tangent(first: &Expr, rest: &[Expr], wrong: Wrong) -> Result<Expr> {
    let (second, number) = match rest {
        [second] => (second, None),
        [second, n] => {
            let index = eval_f64(n, &EmptyEnv)
                .ok()
                .filter(|v| v.fract() == 0.0 && *v >= 1.0)
                .ok_or_else(|| CasError::InvalidInput(msg!("cas.tangentNumber")))?;
            (second, Some(index as usize))
        }
        _ => return Err(wrong()),
    };
    let all = all_tangents(first, second, wrong)?;
    let Some(n) = number else { return Ok(all) };
    let mut lines = match all {
        Expr::List(lines) => lines,
        line => vec![line],
    };
    if n > lines.len() {
        return Err(CasError::InvalidInput(msg!("cas.tangentNumber")));
    }
    Ok(lines.swap_remove(n - 1))
}

/// Er funksjonen i `Tangent` det andre argumentet? Både `Tangent(a, f)`, `Tangent(punkt, f)` og
/// `Tangent(f, a)` godtas.
pub fn curve_is_second(first: &Expr, second: &Expr) -> bool {
    let is_position = |e: &Expr| {
        !matches!(e, Expr::Assign { .. })
            && (matches!(e, Expr::Tuple(_)) || e.free_symbols().is_empty())
    };
    // Har punktet ukjente tall (`Tangent(2/k, f)`, `Tangent(b, x^2)`), er ingen av dem et punkt etter
    // `is_position`; da er funksjonen den som har x, og punktet den andre.
    let has_x = |e: &Expr| {
        e.free_symbols().contains("x") || matches!(e, Expr::Assign { params: Some(_), .. })
    };
    // `x = 1` og `x = a` er uttrykkelige punktangivelser og har forrang foran gjettingen etter x.
    // `y = 3` er en funksjon (en vannrett linje), ikke et punkt.
    let explicit = |e: &Expr| match e {
        Expr::Equation { lhs, rhs } => match &**lhs {
            Expr::Symbol(name) => {
                let free = rhs.free_symbols();
                name != "y" && !free.contains(name) && !free.contains("x")
            }
            _ => false,
        },
        _ => false,
    };
    match (has_x(first), has_x(second)) {
        _ if explicit(second) && !explicit(first) => false,
        _ if explicit(first) && !explicit(second) => true,
        (false, true) => true,
        (true, false) => false,
        _ => is_position(first) && !is_position(second),
    }
}

fn all_tangents(first: &Expr, second: &Expr, wrong: Wrong) -> Result<Expr> {
    // En kurve gitt ved en likning i x og y (`x^3 + y^3 = 3x y`, E21 (2)).
    match (implicit_curve(first), implicit_curve(second)) {
        (Some(curve), None) => return implicit_tangent(curve, second, wrong),
        (None, Some(curve)) => return implicit_tangent(curve, first, wrong),
        _ => {}
    }
    let (at, f) = if curve_is_second(first, second) { (first, second) } else { (second, first) };
    let (body, hint) = function(f)?;
    let var = variable_of(&body, hint)?;
    let x = match at {
        Expr::Tuple(p) => p.first().ok_or_else(wrong)?,
        Expr::Equation { rhs, .. } => rhs,
        other => other,
    };
    let source = keep_domain(f, body.clone());
    // Et punkt utenfor grafen gir tangentene gjennom punktet (E21 (3)); ellers ville bare
    // x-verdien blitt brukt i stillhet.
    if let Expr::Tuple(p) = at
        && let [_, y] = p.as_slice()
        && !(crate::in_domain(&source, &var, x)? && crate::on_graph(&body, &var, x, y)?)
    {
        return tangents_through(&source, &var, x, y);
    }
    // Feilen fra motoren står (`sqrt(x)` i origo har ikke noe stigningstall).
    crate::tangent(&source, &var, x)
}

/// Tangentene til grafen til `f` som går gjennom punktet `(x0, y0)` utenfor grafen: tangenten i
/// `a` går gjennom punktet når `f(a) + f'(a)·(x0 − a) = y0`. Svaret er tangentene etter stigende
/// `a`, som en liste når de er flere. Bare et endelig sett røtter godtas, så svaret aldri ser
/// fullstendig ut uten å være det.
fn tangents_through(f: &Expr, var: &str, x0: &Expr, y0: &Expr) -> Result<Expr> {
    let unclear = || CasError::InvalidInput(msg!("cas.tangentsFromPoint"));
    let slope = crate::derivative(f, var, 1)?;
    let run = Expr::binary(BinaryOp::Sub, x0.clone(), Expr::symbol(var));
    let line = Expr::binary(BinaryOp::Add, f.clone(), Expr::binary(BinaryOp::Mul, slope, run));
    let found = crate::solve(&Expr::equation(line, y0.clone()), &[var.to_owned()])
        .map_err(|_| unclear())?;
    let mut touching = Vec::new();
    for solution in found {
        let Solution::Values { values, exact, conditions } = solution else {
            return Err(unclear());
        };
        let [(name, a)] = values.as_slice() else { return Err(unclear()) };
        if name != var || !conditions.is_empty() {
            return Err(unclear());
        }
        if !exact {
            crate::budget::mark_approximated();
        }
        if crate::in_domain(f, var, a)? {
            touching.push(a.clone());
        }
    }
    let at = |a: &Expr| eval_f64(a, &EmptyEnv).unwrap_or(f64::NAN);
    touching.sort_by(|a, b| at(a).total_cmp(&at(b)));
    // F4: to røringspunkter kan gi samme linje (`(x² − 1)²` og `y = 0` i begge bunnpunktene).
    let mut lines: Vec<Expr> = Vec::new();
    for a in &touching {
        let line = crate::tangent(f, var, a)?;
        if !lines.iter().any(|l| crate::same_value(l, &line)) {
            lines.push(line);
        }
    }
    match lines.len() {
        0 => Err(CasError::InvalidInput(msg!("cas.noTangentFromPoint"))),
        1 => Ok(lines.remove(0)),
        _ => Ok(Expr::List(lines)),
    }
}

/// `Sirkel((a, b), r)` eller `Sirkel((a, b), (p, q))` skrevet rett ut, som `(x − a)² + (y − b)² − r²`,
/// så tangentene regnes som for sirkelen skrevet som likning (U2, E94).
fn written_circle(e: &Expr) -> Option<Expr> {
    use setika_expr::commands::{self, Op};
    let Expr::Call { name, args } = e else { return None };
    let circle = |tag: &str| {
        commands::named(name).any(|c| matches!(c.op, Op::Construction { tag: t, .. } if t == tag))
    };
    let [Expr::Tuple(center), edge] = args.as_slice() else { return None };
    let [a, b] = center.as_slice() else { return None };
    let sub = |u: Expr, v: &Expr| Expr::binary(BinaryOp::Sub, u, v.clone());
    let square = |u: Expr| Expr::binary(BinaryOp::Pow, u, Expr::int(2));
    let radius_squared = match edge {
        Expr::Tuple(p) if circle("CircleCenterPoint") => match p.as_slice() {
            [p, q] => {
                Expr::binary(BinaryOp::Add, square(sub(p.clone(), a)), square(sub(q.clone(), b)))
            }
            _ => return None,
        },
        Expr::Tuple(_) => return None,
        r if circle("CircleCenterRadius") && r.free_symbols().is_empty() => square(r.clone()),
        _ => return None,
    };
    let curve = Expr::binary(
        BinaryOp::Add,
        square(sub(Expr::symbol("x"), a)),
        square(sub(Expr::symbol("y"), b)),
    );
    Some(sub(curve, &radius_squared))
}

/// `F(x, y) = G(x, y)` som `F − G` når likningen er en kurve i x og y og ikke en funksjon
/// (`y = …`, `f(x) = …`).
pub(crate) fn implicit_curve(e: &Expr) -> Option<Expr> {
    if let Some(circle) = written_circle(e) {
        return Some(circle);
    }
    let Expr::Equation { lhs, rhs } = e else { return None };
    if crate::function::body(e).is_ok() {
        return None;
    }
    let free = e.free_symbols();
    (free.contains("x") && free.contains("y"))
        .then(|| Expr::binary(BinaryOp::Sub, (**lhs).clone(), (**rhs).clone()))
}

/// Hvor `(x0, y0)` ligger i forhold til kurven `curve = 0`. Avstanden dit er omtrent |F| / |∇F|.
pub(crate) fn implicit_position(curve: &Expr, x0: &Expr, y0: &Expr) -> Result<Position> {
    let values = [("x".to_owned(), x0.clone()), ("y".to_owned(), y0.clone())];
    let at_point = |e: &Expr| crate::simplify(&crate::substitute_all(e, &values)?);
    let number = |e: &Expr| eval_f64(e, &EmptyEnv).unwrap_or(f64::NAN);
    let off = at_point(curve)?;
    let slope = |v: &str| Result::Ok(number(&at_point(&crate::derivative(curve, v, 1)?)?));
    let far = crate::ROUNDED * (1.0 + number(x0).hypot(number(y0)));
    let near = number(&off).abs() <= far * f64::hypot(slope("x")?, slope("y")?);
    let decimals = crate::has_decimal(x0) || crate::has_decimal(y0);
    Ok(crate::position(&off, decimals, near))
}

/// Uttrykket og variabelen til funksjonen `curve`.
pub(crate) fn curve_body(curve: &Expr) -> Option<(Expr, String)> {
    let (body, hint) = function(curve).ok()?;
    let var = variable_of(&body, hint).ok()?;
    Some((body, var))
}

/// Tangenten til kurven `curve = 0` i punktet `at`: normalen er gradienten (F_x, F_y) i punktet.
fn implicit_tangent(curve: Expr, at: &Expr, wrong: Wrong) -> Result<Expr> {
    let Expr::Tuple(p) = at else { return Err(wrong()) };
    let [x0, y0] = p.as_slice() else { return Err(wrong()) };
    let values = [("x".to_owned(), x0.clone()), ("y".to_owned(), y0.clone())];
    let at_point = |e: &Expr| crate::simplify(&crate::substitute_all(e, &values)?);
    // Eksakt der det kan avgjøres (F3: `1/10^10` er ikke null); toleransen bare ellers.
    let zero = |e: &Expr| match crate::decide(&Expr::equation(e.clone(), Expr::int(0))) {
        Some(answer) => answer,
        None => eval_f64(e, &EmptyEnv).is_ok_and(|v| v.abs() <= 1e-9),
    };
    let mut fx = at_point(&crate::derivative(&curve, "x", 1)?)?;
    let mut fy = at_point(&crate::derivative(&curve, "y", 1)?)?;
    match implicit_position(&curve, x0, y0)? {
        // Et punkt utenfor kurven gir tangentene gjennom punktet, som for grafer (E94).
        Position::Beside => return implicit_tangents_through(&curve, x0, y0, wrong),
        Position::Rounded => {
            crate::budget::mark_approximated();
            // Avrundingsresten i en vannrett eller loddrett tangent (`PunktPå(c, 180°)`) er null.
            let number = |e: &Expr| eval_f64(e, &EmptyEnv).unwrap_or(f64::NAN);
            let length = number(&fx).hypot(number(&fy));
            for part in [&mut fx, &mut fy] {
                if number(part).abs() <= 1e-9 * length {
                    *part = Expr::int(0);
                }
            }
        }
        Position::On => {}
    }
    match (zero(&fx), zero(&fy)) {
        (true, true) => Err(CasError::InvalidInput(msg!("cas.tangentSingular"))),
        (_, true) => Ok(Expr::equation(Expr::symbol("x"), x0.clone())),
        _ => {
            // y = y0 − F_x/F_y · (x − x0)
            let x = Expr::binary(BinaryOp::Sub, Expr::symbol("x"), x0.clone());
            let slope = Expr::binary(BinaryOp::Div, fx, fy);
            let rise = Expr::binary(BinaryOp::Mul, slope, x);
            // Linjen gjennom punktet skrives som tangenten til en funksjon (`y = a*x + b`).
            crate::tangent(&Expr::binary(BinaryOp::Sub, y0.clone(), rise), "x", x0)
        }
    }
}

/// Tangentene til kurven `curve = 0` gjennom punktet `(x0, y0)` utenfor kurven: røringspunktet
/// `(x, y)` ligger på kurven, og tangenten der går gjennom punktet når
/// `F_x·(x0 − x) + F_y·(y0 − y) = 0`. Som for grafer godtas bare et endelig sett røringspunkter, så
/// svaret aldri ser fullstendig ut uten å være det. Singulære punkter (F_x = F_y = 0) har ingen
/// tangent og hoppes over.
fn implicit_tangents_through(curve: &Expr, x0: &Expr, y0: &Expr, wrong: Wrong) -> Result<Expr> {
    // `Tangent(a, f)` finnes ikke for en kurve, så rådet er et punkt på kurven.
    let unclear = || CasError::InvalidInput(msg!("cas.tangentOffCurve"));
    let fx = crate::derivative(curve, "x", 1)?;
    let fy = crate::derivative(curve, "y", 1)?;
    let towards = |d: Expr, a: &Expr, v: &str| {
        Expr::binary(BinaryOp::Mul, d, Expr::binary(BinaryOp::Sub, a.clone(), Expr::symbol(v)))
    };
    let through = Expr::binary(BinaryOp::Add, towards(fx, x0, "x"), towards(fy, y0, "y"));
    // På kurven (F = 0) kan 2F legges til uten å endre løsningene. For et kjeglesnitt blir vilkåret
    // da lineært (polaren til punktet), og systemet løses eksakt: et punkt inne i sirkelen gir et
    // bevist tomt svar i stedet for et søk som ikke fant noe.
    let polar = crate::simplify(&Expr::binary(
        BinaryOp::Add,
        through.clone(),
        Expr::binary(BinaryOp::Mul, Expr::int(2), curve.clone()),
    ))?;
    let linear = ["x", "y"].iter().all(|v| {
        crate::derivative(&polar, v, 1)
            .is_ok_and(|d| !d.free_symbols().iter().any(|n| n == "x" || n == "y"))
    });
    let through = if linear { polar } else { through };
    let system = Expr::List(vec![
        Expr::equation(curve.clone(), Expr::int(0)),
        Expr::equation(through, Expr::int(0)),
    ]);
    let found = crate::solve(&system, &["x".to_owned(), "y".to_owned()]).map_err(|_| unclear())?;
    let mut touching = Vec::new();
    for solution in found {
        let Solution::Values { values, exact, conditions } = solution else {
            return Err(unclear());
        };
        let value = |name: &str| values.iter().find(|(v, _)| v == name).map(|(_, e)| e.clone());
        let (Some(x), Some(y)) = (value("x"), value("y")) else { return Err(unclear()) };
        if !conditions.is_empty() {
            return Err(unclear());
        }
        if !exact {
            crate::budget::mark_approximated();
        }
        touching.push((x, y));
    }
    // Er de to, går det med klokka fra den første til den andre, sett fra punktet: samme rekkefølge
    // som i figuren (`compute/lines.rs::tangent` i setika-geo), så nummeret gir samme linje.
    if let [a, b] = touching.as_slice() {
        let at = |e: &Expr| eval_f64(e, &EmptyEnv).unwrap_or(f64::NAN);
        let to = |(x, y): &(Expr, Expr)| (at(x) - at(x0), at(y) - at(y0));
        let ((ax, ay), (bx, by)) = (to(a), to(b));
        if ax * by - ay * bx > 0.0 {
            touching.reverse();
        }
    }
    let mut lines: Vec<Expr> = Vec::new();
    for (x, y) in touching {
        let line = match implicit_tangent(curve.clone(), &Expr::Tuple(vec![x, y]), wrong) {
            Ok(line) => line,
            Err(CasError::InvalidInput(m)) if m.code == "cas.tangentSingular" => continue,
            Err(_) => return Err(unclear()),
        };
        if !lines.iter().any(|l| crate::same_value(l, &line)) {
            lines.push(line);
        }
    }
    match lines.len() {
        0 => Err(CasError::InvalidInput(msg!("cas.noTangentFromPoint"))),
        1 => Ok(lines.remove(0)),
        _ => Ok(Expr::List(lines)),
    }
}

fn limit(first: &Expr, rest: &[Expr], wrong: Wrong) -> Result<Expr> {
    let (f, hint) = function(first)?;
    // Siste argument `+` eller `-` (tekst fra parseren) velger ensidig grense.
    let (rest, above) = match rest {
        [_, _, Expr::Text(t)] => match t.as_str() {
            "+" => (&rest[..2], Some(true)),
            "-" | "−" => (&rest[..2], Some(false)),
            _ => return Err(CasError::InvalidInput(msg!("cas.limitSide"))),
        },
        [_, _, _] => return Err(CasError::InvalidInput(msg!("cas.limitSide"))),
        _ => (rest, None),
    };
    match rest {
        [a] => crate::limit_side(&f, &variable_of(&f, hint)?, a, above),
        [v, a] => {
            let var = own_variable(&f, hint.as_deref(), symbol(v).ok_or_else(wrong)?, false)?;
            crate::limit_side(&f, &var, a, above)
        }
        _ => Err(wrong()),
    }
}

fn decimals(first: &Expr, rest: &[Expr], mode: Mode, wrong: Wrong) -> Result<Expr> {
    let digits = match (rest, mode) {
        ([], Mode::Numeric { digits }) => digits,
        ([], Mode::Exact) => 10,
        ([d], _) => whole(d, 15.0).filter(|d| *d > 0).ok_or_else(wrong)? as u8,
        _ => return Err(wrong()),
    };
    let result = crate::numeric(first, digits)?;
    // Et avrundet tall er tilnærmet: regnes det videre med (`Numerisk(2^60) + 1`), er svaret
    // ikke eksakt (runde 2: L2-C-4). Merket sier bare at svaret er avrundet; sifrene som ble bedt
    // om, står (rettingsrunde 1). `Numerisk(x + 1)` er ikke avrundet.
    if !crate::same_value(first, &result) {
        crate::budget::mark_rounded();
    }
    Ok(result)
}

fn partial_fractions(first: &Expr, rest: &[Expr], wrong: Wrong) -> Result<Expr> {
    let (f, hint) = function(first)?;
    let var = match rest {
        [] => hint,
        [v] => Some(symbol(v).ok_or_else(wrong)?.to_owned()),
        _ => return Err(wrong()),
    };
    crate::partial_fractions(&f, var.as_deref())
}

fn taylor(first: &Expr, rest: &[Expr], wrong: Wrong) -> Result<Expr> {
    let (f, hint) = function(first)?;
    let (var, a, order) = match rest {
        [a, order] => (variable_of(&f, hint)?, a, order),
        [v, a, order] => {
            (own_variable(&f, hint.as_deref(), symbol(v).ok_or_else(wrong)?, false)?, a, order)
        }
        _ => return Err(wrong()),
    };
    let order = whole(order, 1e6).ok_or_else(wrong)?;
    crate::taylor::polynomial(&f, &var, a, order)
}

/// `Asymptote(f)` og `Asymptote(f; x)`.
fn asymptote(first: &Expr, rest: &[Expr], wrong: Wrong) -> Result<Expr> {
    let (f, hint) = function(first)?;
    let var = match rest {
        [] => variable_of(&f, hint)?,
        [v] => own_variable(&f, hint.as_deref(), symbol(v).ok_or_else(wrong)?, true)?,
        _ => return Err(wrong()),
    };
    let f = keep_domain(first, f);
    crate::asymptote::asymptotes(&f, &var)
}

/// `Standardform(tall)` og `Standardform(tall; siffer)`.
fn standard_form(first: &Expr, rest: &[Expr], wrong: Wrong) -> Result<Expr> {
    let digits = match rest {
        [] => None,
        [d] => Some(whole(d, 255.0).ok_or_else(wrong)? as u8),
        _ => return Err(wrong()),
    };
    crate::scientific::standard_form(first, digits)
}

/// `NedreTrappesum(f; a, b, n)` (og med variabelen først: `f; x, a, b, n`).
fn step_sum(rule: Rule, first: &Expr, rest: &[Expr], wrong: Wrong) -> Result<Expr> {
    let (f, hint) = function(first)?;
    let f = keep_domain(first, f);
    let (var, rest) = match rest {
        [v @ Expr::Symbol(_), tail @ ..] if tail.len() == 3 => {
            (own_variable(&f, hint.as_deref(), symbol(v).ok_or_else(wrong)?, false)?, tail)
        }
        [_, _, _] => (variable_of(&f, hint)?, rest),
        _ => return Err(wrong()),
    };
    let [a, b, n] = rest else { return Err(wrong()) };
    let parts = whole(n, f64::from(u32::MAX)).ok_or_else(|| {
        CasError::InvalidInput(msg!("cas.stepSumParts", max = crate::riemann::MAX_PARTS))
    })?;
    crate::riemann::step_sum(rule, &f, &var, (a, b), parts)
}

/// `Høyreside(likninger, n)` og `Venstreside(…)`: siden av likning nummer n i en liste av likninger
/// eller løsninger (`Løs(x^2 = 4)` gir `x = -2 ∨ x = 2`, så `Høyreside($1, 2)` er 2). Uten nummer
/// gir én likning siden sin og flere en liste av sidene. En løsning av et likningssett
/// (`x = 2, y = 1`) gir sidene som en liste (T8).
fn side(right: bool, first: &Expr, rest: &[Expr], wrong: Wrong) -> Result<Expr> {
    fn statements(e: &Expr, out: &mut Vec<Expr>) {
        match e {
            Expr::Binary { op: BinaryOp::Or, lhs, rhs } => {
                statements(lhs, out);
                statements(rhs, out);
            }
            Expr::List(items) => items.iter().for_each(|i| out.push(i.clone())),
            other => out.push(other.clone()),
        }
    }
    fn of(right: bool, e: &Expr) -> Result<Expr> {
        match e {
            Expr::Equation { lhs, rhs } => crate::simplify(if right { rhs } else { lhs }),
            // Én løsning av et likningssett: `x = 2 ∧ y = 1` eller `(x = 2, y = 1)`.
            Expr::Binary { op: BinaryOp::And, lhs, rhs } => {
                let mut sides = match of(right, lhs)? {
                    Expr::List(items) if matches!(**lhs, Expr::Binary { .. }) => items,
                    one => vec![one],
                };
                sides.push(of(right, rhs)?);
                Ok(Expr::List(sides))
            }
            Expr::Tuple(items) | Expr::List(items) if !items.is_empty() => {
                Ok(Expr::List(items.iter().map(|i| of(right, i)).collect::<Result<_>>()?))
            }
            // En periodisk løsning (`x = k·π` der k er et helt tall): siden har k i seg. Andre
            // vilkår ville falt bort uten at det synes, så de gir feil. Det gjør ulikheter også: med
            // bare sidene ville `x < -2 ∨ x > 2` blitt `{-2, 2}`, som svaret på en likning.
            Expr::Call { name, args } if name == crate::condition::WHEN => match args.as_slice() {
                [equation, Expr::Call { name: kind, .. }] if kind == angle::INTEGER => {
                    of(right, equation)
                }
                _ => invalid(msg!("cas.sideNotEquation")),
            },
            _ => invalid(msg!("cas.sideNotEquation")),
        }
    }
    let mut all = Vec::new();
    statements(first, &mut all);
    if matches!(first, Expr::List(items) if items.is_empty()) {
        return invalid(msg!("cas.sideNoSolutions"));
    }
    match rest {
        [] => match all.as_slice() {
            [one] => of(right, one),
            many => Ok(Expr::List(many.iter().map(|e| of(right, e)).collect::<Result<_>>()?)),
        },
        [n] => {
            let count = all.len();
            let index = eval_f64(n, &EmptyEnv)
                .ok()
                .filter(|v| v.fract() == 0.0 && *v >= 1.0 && *v <= count as f64)
                .ok_or_else(|| CasError::InvalidInput(msg!("cas.sideNumber", count = count)))?;
            of(right, &all[index as usize - 1])
        }
        _ => Err(wrong()),
    }
}
