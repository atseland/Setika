//! Symbolsk motor: eksakt regning, forenkling, løsning, derivasjon og integrasjon.
//!
//! Alle funksjonene tar og gir [`Expr`]. Internt oversettes uttrykkene til en kanonisk form med
//! eksakte brøker. Desimaltall i inndata tolkes eksakt (`0.1` er 1/10); bruk [`numeric`] eller
//! [`Mode::Numeric`] for desimalsvar. CAS-radene i `setika-api` skriver svaret med desimaler når
//! raden har desimaltall ([`decimalize`], brukerens valg 2026-12-07).
//!
//! ```
//! use setika_expr::{parse, to_text};
//!
//! let e = parse("x^2 - 5x + 6").unwrap();
//! assert_eq!(to_text(&setika_cas::factor(&e).unwrap()), "(x - 3)*(x - 2)");
//! let d = setika_cas::derivative(&e, "x", 1).unwrap();
//! assert_eq!(to_text(&d), "2*x - 5");
//! ```
// unwrap/expect bare i src, ikke i hjelpekode under tests/ og examples/ (S13, orkestratorens forslag).
#![warn(clippy::unwrap_used, clippy::expect_used)]

mod analysis;
mod angle;
mod arith;
mod asymptote;
mod budget;
mod calculus;
mod combine;
mod command;
mod condition;
mod conic_pair;
mod constraint;
mod convert;
mod decimal;
mod enclosure;
mod error;
mod factor;
mod funcs;
mod function;
mod graph;
mod growth;
mod inequality;
mod integrate;
mod interval;
mod linear;
mod long_sum;
mod map_parts;
mod matrix;
mod mpoly;
mod node;
mod numeric;
mod ode;
mod on_curve;
mod order;
mod partial;
mod parts;
mod placeholder;
mod precise;
mod rational_series;
mod reduce;
mod riemann;
mod school;
mod scientific;
mod series;
mod sign;
mod simplify;
mod solve;
mod space_exact;
mod taylor;
mod undefined;
mod upoly;
mod vector;
mod verify;

use setika_expr::{BinaryOp, EmptyEnv, Expr, eval_f64};

pub use analysis::PointKind;
pub use angle::{
    degree_mark, degree_marked, degree_solutions, is_integer_mark, periodic_parts, signed_terms,
    with_periods_apart,
};
#[cfg(target_arch = "wasm32")]
pub use budget::set_cancel_probe;
pub use budget::{
    calculation_cancelled, cancel_calculation, cancellable, clock,
    independent_calculations_allowed, time_limit, with_time_limit,
};
pub use command::command_names;
pub use command::{
    Mode, Where, command_op, counted_names, eval_command, eval_command_written, eval_graph,
    integral_between, is_command, is_matrix_command, nothing_found, rewrites, takes_function,
    tangent_curve_is_second,
};
pub use condition::{
    ALL, ALL_COMPLEX, Assumptions, Sign, SplitAnswer, WHEN, all_unknowns, condition_text,
    display_latex, display_text, has_conditions, interval_union, join_solutions, solution_groups,
    solutions_as_statement, split_condition,
};
pub use constraint::{
    Derived, Origin, computed_scope, derived_mark, derived_scope, derived_since, holes,
    lost_conditions, remember_derivative, remembering_derived, replace_derived, undefined_message,
    undefined_where, written_domain,
};
pub use decimal::{decimalize, has_decimal};
pub use enclosure::Enclosed;
pub use error::{CasError, Result};
pub use graph::{
    GraphPoint, GraphPoints, MAX_FAMILY_POINTS, PointFamily, Wanted, graph_points, graph_points_in,
};
pub use inequality::solution_intervals;
pub use long_sum::{EXACT_TERMS, LongSum, longest_chain};
pub use on_curve::{Position, ROUNDED, beside_when_exact, position};
pub use order::with_display_order;
pub use undefined::{chosen_arguments, computed_parts, undefined_here, undefined_part};

/// Har et kall siden forrige [`clear_approximation`] regnet noe numerisk fordi motoren ikke fant
/// eksakt form (et integral uten elementær antiderivert, en grense funnet numerisk)? Merket
/// gjelder tråden og leses av kalleren, som bestemmer hvordan svaret vises.
pub fn was_approximated() -> bool {
    budget::peek_approximated() == Approximation::Numeric
}

/// Hvor langt svaret siden forrige [`clear_approximation`] er fra eksakt: også et tall avrundet
/// med `Numerisk` teller (se [`Approximation`]).
pub fn approximation() -> Approximation {
    budget::peek_approximated()
}

/// Sett merket til `value`; brukes av en kaller som husker et svar sammen med merket.
pub fn set_approximation(value: Approximation) {
    budget::set_approximated(value);
}

/// Sett merket til minst `value`: kalleren regnet selv en del av svaret med flyttall.
pub fn raise_approximation(value: Approximation) {
    budget::raise_approximated(value);
}

/// Nullstill merket og forbeholdene ([`caveat`]) før et nytt spørsmål.
pub fn clear_approximation() {
    budget::set_approximated(Approximation::Exact);
    budget::set_caveat(Caveat::default());
}

/// Forbeholdene ved svarene siden forrige [`clear_approximation`]: røtter funnet ved søk, eller en
/// faktorisering som ga opp. Leses av kalleren, som viser en merknad (E20a, E20b).
pub fn caveat() -> Caveat {
    budget::peek_caveat()
}

/// Sett forbeholdene; brukes av en kaller som husker et svar sammen med dem.
pub fn set_caveat(value: Caveat) {
    budget::set_caveat(value);
}
pub use budget::{Approximation, Caveat};
pub use ode::{OdeNames, ode_names};
pub use partial::partial_fractions;
pub use reduce::{balanced, exact_order, reduce, sort_exact};
pub use series::{product, sum};
pub use solve::{Domain, Solution, default_variable, loses_count, solve_assuming};
pub use space_exact::command as space_measure;
pub use space_exact::{plane_line, plane_line_beside};
pub use vector::{
    lower as lower_vectors, lower_with_source, midpoint_hint, point_difference, point_operation,
};

use analysis::domain::{domain_of, given_ends};
use analysis::found::roots_found;
use function::{body, function_node, is_vector, vector_parts};
use map_parts::map_parts;
pub use map_parts::{split_conditions, with_conditions};
use node::Node;
use solve::{as_equations, unknown};

/// Forenkle: regn eksakt, slå sammen like ledd, forkort brøker og bruk kjente identiteter.
pub fn simplify(expr: &Expr) -> Result<Expr> {
    budget::run(&[expr], || map_parts(expr, &|n| convert::to_expr(&simplify::simplify(&n)?)))
}

/// Er en sammenligning mellom uttrykk uten ukjente (`2^40 > 3^25`, `1/3 = 2/6`, også satt sammen
/// med `¬`, `∧` og `∨`) sann? Regnet eksakt. `None` når den har ukjente, ikke er en sammenligning
/// eller ikke kan avgjøres.
pub fn decide(expr: &Expr) -> Option<bool> {
    fn comparison(e: &Expr) -> bool {
        match e {
            Expr::Relation { .. } | Expr::Equation { .. } => true,
            Expr::Unary { op: setika_expr::UnaryOp::Not, expr } => comparison(expr),
            Expr::Binary { op: BinaryOp::And | BinaryOp::Or, lhs, rhs } => {
                comparison(lhs) && comparison(rhs)
            }
            _ => false,
        }
    }
    if !comparison(expr) || !expr.free_symbols().is_empty() {
        return None;
    }
    budget::run(&[expr], || convert::truth(expr)).ok().flatten()
}

/// Er `a` og `b` nøyaktig samme svar (`1/2` og `0.5`, `x + 1` og `x + 1`)? Like former først,
/// så lister, likninger og tilordninger (med kravene) del for del, tall avgjort eksakt med [`decide`] og
/// uttrykk med ukjente ved at forskjellen forenkles til 0. Det som ikke kan avgjøres, teller som
/// forskjellig.
pub fn same_value(a: &Expr, b: &Expr) -> bool {
    let all = |a: &[Expr], b: &[Expr]| {
        a.len() == b.len() && a.iter().zip(b).all(|(x, y)| same_value(x, y))
    };
    match (a, b) {
        _ if a == b => true,
        (Expr::Assign { pieces: p, .. }, Expr::Assign { pieces: q, .. }) => {
            p.len() == q.len()
                && p.iter().zip(q).all(|(p, q)| {
                    same_value(&p.value, &q.value)
                        && match (&p.condition, &q.condition) {
                            (Some(p), Some(q)) => same_value(p, q),
                            (p, q) => p.is_none() && q.is_none(),
                        }
                })
        }
        (Expr::List(a), Expr::List(b)) | (Expr::Tuple(a), Expr::Tuple(b)) => all(a, b),
        (Expr::Equation { lhs: a, rhs: b }, Expr::Equation { lhs: c, rhs: d }) => {
            same_value(a, c) && same_value(b, d)
        }
        // Samme form del for del: løsninger (`x = 1/2 ∨ x = -1/2`), betingelser og kall som
        // `Hvis`. Ulike deler avgjøres under, som uttrykk.
        (Expr::Binary { op, lhs: a, rhs: b }, Expr::Binary { op: other, lhs: c, rhs: d })
            if op == other && same_value(a, c) && same_value(b, d) =>
        {
            true
        }
        (Expr::Relation { op, lhs: a, rhs: b }, Expr::Relation { op: other, lhs: c, rhs: d }) => {
            op == other && same_value(a, c) && same_value(b, d)
        }
        (Expr::Call { name, args: a }, Expr::Call { name: other, args: b })
            if name == other && all(a, b) =>
        {
            true
        }
        _ if a.free_symbols().is_empty() && b.free_symbols().is_empty() => {
            decide(&Expr::equation(a.clone(), b.clone())) == Some(true)
        }
        _ => simplify(&Expr::binary(BinaryOp::Sub, a.clone(), b.clone()))
            .is_ok_and(|d| d == Expr::int(0)),
    }
}

/// Multipliser ut parenteser.
pub fn expand(expr: &Expr) -> Result<Expr> {
    budget::run(&[expr], || {
        map_parts(expr, &|n| {
            let spread = simplify::expand(&n)?;
            let combined = simplify::simplify(&spread)?;
            // Går nevneren helt opp, brukes den forkortede formen.
            let polynomial = !combined.any(&|x| {
                matches!(x, Node::Pow(b, e)
                if b.has_symbols() && e.as_num().is_some_and(num_traits::Signed::is_negative))
            });
            let result = if polynomial { simplify::expand(&combined)? } else { spread };
            convert::to_expr(&result)
        })
    })
}

/// Faktoriser med komplekse røtter også for andregradsfaktorer.
pub fn complex_factor(expr: &Expr) -> Result<Expr> {
    budget::run(&[expr], || map_parts(expr, &|n| checked_factor(&n, Domain::Complex)))
}

/// Faktoriseringen til `Faktoriser`: merker svaret når en faktor som står, ikke er vist
/// irredusibel (E20b).
fn checked_factor(node: &Node, domain: Domain) -> Result<Expr> {
    let (factored, proven) = factor::over_checked(node, domain)?;
    if !proven {
        budget::mark_factor_unproven();
    }
    Ok(factored)
}

/// Faktoriser med reelle røtter. Heltall primtallsfaktoriseres.
pub fn factor(expr: &Expr) -> Result<Expr> {
    budget::run(&[expr], || map_parts(expr, &|n| checked_factor(&n, Domain::Real)))
}

/// Løs en likning, ulikhet eller et system (liste, eller likninger bundet med «og») over de
/// reelle tallene. Tom `vars` velger ukjente automatisk.
pub fn solve(expr: &Expr, vars: &[String]) -> Result<Vec<Solution>> {
    solve_in(expr, vars, Domain::Real)
}

/// Som [`solve()`], men med valgfritt tallområde.
pub fn solve_in(expr: &Expr, vars: &[String], domain: Domain) -> Result<Vec<Solution>> {
    solve_assuming(expr, vars, domain, &Assumptions::default())
}

/// Det numeriske søket alene, uten eksakt løsning først: det `Løs` faller tilbake på. Egen inngang
/// for testene av søket.
pub fn numeric_search(expr: &Expr, vars: &[String]) -> Result<Vec<Solution>> {
    budget::run(&[expr], || numeric_solve(expr, vars))
}

/// Som [`numeric_search`], i `[a, b]`.
pub fn numeric_search_between(expr: &Expr, var: &str, a: f64, b: f64) -> Result<Vec<Solution>> {
    budget::run(&[expr], || numeric_solve_between(expr, var, a, b))
}

/// Det numeriske søket etter løsninger av en likning eller et system, i budsjettet kalleren har
/// satt opp. `Løs` går hit når den eksakte veien ikke finner svar.
fn numeric_solve(expr: &Expr, vars: &[String]) -> Result<Vec<Solution>> {
    match as_equations(expr) {
        Expr::List(items) if items.len() > 1 => solve::numeric_system(&items, vars),
        Expr::List(items) if items.len() == 1 => numeric_solve(&items[0], vars),
        e => solve::numeric_roots(&e, &unknown(&e, vars)?, None),
    }
}

/// Alle numeriske løsninger i `[a, b]`.
fn numeric_solve_between(expr: &Expr, var: &str, a: f64, b: f64) -> Result<Vec<Solution>> {
    solve::numeric_roots(&as_equations(expr), var, Some((a, b)))
}

/// Den deriverte av orden `order`, forenklet.
pub fn derivative(expr: &Expr, var: &str, order: u32) -> Result<Expr> {
    // Den deriverte er alltid en vektor, også av punktformen `(x(t), y(t))` (B27).
    if let Some(r) = vector::componentwise(vector_parts(expr), true, &|c| derivative(c, var, order))
    {
        return r;
    }
    budget::run(&[expr], || {
        convert::to_expr(&calculus::derivative(&function_node(expr)?, var, order)?)
    })
}

/// En antiderivert (uten integrasjonskonstant).
pub fn integrate(expr: &Expr, var: &str) -> Result<Expr> {
    if let Some(r) =
        vector::componentwise(vector_parts(expr), is_vector(expr), &|c| integrate(c, var))
    {
        return r;
    }
    budget::run(&[expr], || {
        convert::to_expr(&integrate::antiderivative(&function_node(expr)?, var)?)
    })
}

/// Bestemt integral. Eksakt når en antiderivert finnes, ellers et desimaltall.
pub fn integrate_definite(expr: &Expr, var: &str, a: &Expr, b: &Expr) -> Result<Expr> {
    if let Some(r) = vector::componentwise(vector_parts(expr), is_vector(expr), &|c| {
        integrate_definite(c, var, a, b)
    }) {
        return r;
    }
    budget::run(&[expr, a, b], || {
        let body = body(expr)?;
        if solve::has_unreal_constant(body) {
            return Err(CasError::Undefined);
        }
        let f = convert::from_expr(body)?;
        let mut conditions = Vec::new();
        constraint::as_written(body, var, &mut conditions);
        let (a, b) = (convert::from_expr(a)?, convert::from_expr(b)?);
        let (value, exact) = integrate::definite(&f, &conditions, var, &a, &b)?;
        let (value, limits) = integrate::reach::restricted(value, &f, &conditions, var, &a, &b)?;
        let value = convert::to_expr(&value)?;
        let value = if exact { value } else { decimal::approximate(&value, 12)? };
        Ok(with_conditions(value, limits))
    })
}

/// Grenseverdien av `expr` når `var` går mot `point` (kan være `∞`).
pub fn limit(expr: &Expr, var: &str, point: &Expr) -> Result<Expr> {
    limit_side(expr, var, point, None)
}

/// Som [`limit`]. `above` er `Some(true)` for grensen ovenfra, `Some(false)` nedenfra.
pub fn limit_side(expr: &Expr, var: &str, point: &Expr, above: Option<bool>) -> Result<Expr> {
    if let Some(r) = vector::componentwise(vector_parts(expr), is_vector(expr), &|c| {
        limit_side(c, var, point, above)
    }) {
        return r;
    }
    budget::run(&[expr, point], || {
        if solve::has_unreal_constant(body(expr)?) {
            return Err(CasError::NoLimit);
        }
        let point = convert::from_expr(point)?;
        let mut conditions = Vec::new();
        constraint::as_written(body(expr)?, var, &mut conditions);
        calculus::require_defined_towards(&conditions, var, &point, above)?;
        let f = function_node(expr)?;
        if above.is_none()
            && calculus::is_infinite(&point)
            && let Some(cases) = calculus::parameter_cases_at_infinity(
                &f,
                var,
                num_traits::Signed::is_positive(&node::split_coeff(&point).0),
            )?
        {
            let branches = cases
                .into_iter()
                .map(|(value, condition)| {
                    Ok(Expr::call(WHEN, vec![convert::to_expr(&value)?, condition]))
                })
                .collect::<Result<Vec<_>>>()?;
            return Ok(Expr::List(branches));
        }
        let (value, exact) = match above {
            None => match calculus::limit(&f, var, &point) {
                // Er funksjonen bare definert på den ene siden, er det den siden som gjelder.
                Err(CasError::NoLimit) => {
                    let side = calculus::only_side(&conditions, var, &point);
                    let side = side.ok_or(CasError::NoLimit)?;
                    calculus::limit_from(&f, var, &point, side)?
                }
                found => found?,
            },
            Some(above) => calculus::limit_from(&f, var, &point, above)?,
        };
        if solve::is_unreal(&value) {
            return Err(CasError::NoLimit);
        }
        let value = convert::to_expr(&value)?;
        if exact { Ok(value) } else { decimal::approximate(&value, 6) }
    })
}

/// Sett inn `value` for `var` og forenkle.
pub fn substitute(expr: &Expr, var: &str, value: &Expr) -> Result<Expr> {
    budget::run(&[expr, value], || substitute_all(expr, &[(var.to_owned(), value.clone())]))
}

/// Sett inn flere verdier samtidig.
pub fn substitute_all(expr: &Expr, values: &[(String, Expr)]) -> Result<Expr> {
    budget::run(&values.iter().map(|(_, e)| e).chain([expr]).collect::<Vec<_>>(), || {
        // Midlertidige navn gjør innsettingen samtidig.
        let values: Vec<(String, Node)> = values
            .iter()
            .map(|(v, e)| Ok((v.clone(), convert::from_expr(e)?)))
            .collect::<Result<_>>()?;
        map_parts(expr, &|mut n| {
            for (i, (v, _)) in values.iter().enumerate() {
                n = n.subs(v, &node::sym(&placeholder::simultaneous(i)));
            }
            for (i, (_, x)) in values.iter().enumerate() {
                n = n.subs(&placeholder::simultaneous(i), x);
            }
            convert::to_expr(&simplify::simplify(&n)?)
        })
    })
}

/// Løs en differensiallikning. Første argument er likningen, resten betingelser (`y(0) = 3`) og
/// eventuelt variabelen. Svaret er `y = …`, eller en liste når det er flere grener eller
/// løsninger konstanten ikke gir.
pub fn solve_ode(args: &[Expr]) -> Result<Expr> {
    budget::run(&args.iter().collect::<Vec<_>>(), || ode::solve(args))
}

/// Desimaltilnærming med `digits` gjeldende siffer (1–15).
pub fn numeric(expr: &Expr, digits: u8) -> Result<Expr> {
    budget::run(&[expr], || {
        let digits = digits.clamp(1, 15);
        // `Numerisk(Numerisk(2^40))`: et avrundet tall på standardform forenkles ikke til et
        // heltall med oppdiktede nuller (runde 2: L2-C-3).
        let exact = match decimal::large_standard_form(expr, digits) {
            true => expr.clone(),
            false => simplify(expr)?,
        };
        decimal::approximate(&exact, digits)
    })
}

/// Punktene der to kurver `uttrykk = 0` av høyst andre grad i `x` og `y` møtes. Regnet i eksakte brøker
/// (et desimaltall er en eksakt brøk; andre tall har svært mange siffer), så det er sikkert om
/// kurvene møtes, berører hverandre eller går klar, der flyttall ikke skiller dem (#7, #219). Et
/// berøringspunkt står én gang. `None` når kurvene ikke er av den typen, eller har en hel linje felles.
pub fn exact_crossings(curves: [&Expr; 2]) -> Option<Vec<(f64, f64)>> {
    let found = budget::run(&curves, || {
        let [f, g] = curves.map(convert::from_expr);
        Ok(precise::crossings(&[f?, g?]))
    });
    found.ok().flatten()
}

/// Verdien til et konstant uttrykk som flyttall, regnet med så mange siffer at den er riktig også når
/// store ledd nesten opphever hverandre (`(10^15 + sqrt(2)) - 10^15`), og 0 bare når
/// svært mange siffer er null (#219, #225). `None` når den ikke lar seg regne ut slik, eller det ikke
/// er avgjort.
pub fn precise_value(expr: &Expr) -> Option<f64> {
    let found = budget::run(&[expr], || Ok(enclosure::value(&convert::from_expr(expr)?)));
    num_traits::ToPrimitive::to_f64(&found.ok().flatten()?).filter(|v| v.is_finite())
}

/// Er `uttrykk = 0` samme kurve for de to uttrykkene, av høyst andre grad i `x` og `y`? Avgjort i
/// eksakte brøker, med desimaltall slik de er skrevet. `None` når koeffisientene ikke er rasjonale.
pub fn same_curve(curves: [&Expr; 2]) -> Option<bool> {
    let found = budget::run(&curves, || {
        let [f, g] = curves.map(convert::from_expr);
        Ok(precise::same_curve(&[f?, g?]))
    });
    found.ok().flatten()
}

/// `value` på standardform, `m·10^k` med `1 ≤ |m| < 10` og `digits` gjeldende siffer, til
/// visning. `None` for 0 og tall som ikke er endelige.
pub fn standard_form(value: f64, digits: u8) -> Option<Expr> {
    (value.is_finite() && value != 0.0)
        .then(|| decimal::standard_form(value.abs(), value < 0.0, digits.clamp(1, 15)).ok())
        .flatten()
}

/// [`standard_form`] av et tall flyttallene ikke rommer (`3.66*10^-350`). `None` for 0.
pub fn standard_form_of(number: &setika_expr::Number, negative: bool, digits: u8) -> Option<Expr> {
    let value = number.to_rational().filter(|r| !num_traits::Zero::is_zero(r))?;
    Some(scientific::rounded(&if negative { -value } else { value }, digits.clamp(1, 15)))
}

/// Er forskriften i `var` bevist definert for alle reelle tall, slik den er skrevet: ingen
/// nevner, rot, logaritme eller oppgitt definisjonsmengde som kan utelukke en verdi? Det som
/// ikke kan avgjøres, gir `false`. Til å avgjøre om to grafer er like med samme
/// definisjonsmengde (`x` og `x²/x` er det ikke).
pub fn defined_everywhere(expr: &Expr, var: &str) -> bool {
    let Ok(domain) = domain_of(expr, var) else { return false };
    let none = Assumptions::default();
    domain.iter().all(|c| c.proven(&none))
}

/// Nullpunktene til en funksjon som likninger `x = …`, eventuelt bare i et intervall. Er noen av
/// dem funnet numerisk, merkes svaret tilnærmet ([`was_approximated`]).
pub fn roots(expr: &Expr, var: &str, range: Option<(f64, f64)>) -> Result<Vec<Expr>> {
    let found = roots_found(expr, var, range)?;
    if found.iter().any(|r| !r.exact) {
        budget::mark_approximated();
    }
    found.iter().map(|r| Ok(Expr::equation(Expr::symbol(var), r.to_expr()?))).collect()
}

/// Et intervall med en pol må ikke gi en tilsynelatende global ekstremverdi.
pub fn has_pole(expr: &Expr, var: &str, a: f64, b: f64) -> Result<bool> {
    budget::run(&[expr], || {
        Ok(integrate::definite::singularity(
            &function_node(expr)?,
            &domain_of(expr, var)?,
            var,
            a,
            b,
            true,
        ))
    })
}

/// Mangler funksjonen definisjon et sted i `[a, b]`, også mellom endene?
pub fn has_domain_gap(expr: &Expr, var: &str, a: f64, b: f64) -> Result<bool> {
    budget::run(&[expr], || Ok(integrate::definite::domain_gap(&domain_of(expr, var)?, var, a, b)))
}

/// Lokale topp- og bunnpunkter i det indre av definisjonsmengden.
pub fn extrema(expr: &Expr, var: &str, range: Option<(f64, f64)>) -> Result<Vec<Expr>> {
    let kinds = [PointKind::Maximum, PointKind::Minimum];
    let points = stationary_points(expr, var, range, None, &kinds)?;
    Ok(points.into_iter().map(|(_, point)| point).collect())
}

/// Punktene til en funksjon. Uten et valgt intervall (`whole`) er en tom liste et svar om at punktet
/// ikke finnes. Kommer den fra et søk, er det ikke vist, og svaret er en feil (D18).
fn points_or_unknown<T: Send>(
    expr: &Expr,
    whole: bool,
    search: impl FnOnce() -> Result<Vec<T>> + Send,
) -> Result<Vec<T>> {
    budget::run(&[expr], || {
        let before = budget::peek_caveat();
        budget::set_caveat(Caveat::default());
        let found = search();
        let caveat = budget::peek_caveat();
        budget::set_caveat(before.or(caveat));
        match found {
            Ok(list) if whole && list.is_empty() && caveat.searched => {
                Err(CasError::Unsupported(setika_expr::msg!("cas.noPointsFound")))
            }
            found => found,
        }
    })
}

/// Punktene av typene `wanted` (topp, bunn, terrasse) i stigende rekkefølge etter `x`, med typen
/// hvert har. `ends` er endepunktene av det lukkede intervallet `range`; uten dem er
/// definisjonsmengden slik uttrykket er skrevet, eller den oppgitte mengden funksjonen har. Bare
/// et lukket endepunkt av mengden er et punkt.
pub fn stationary_points(
    expr: &Expr,
    var: &str,
    range: Option<(f64, f64)>,
    ends: Option<(&Expr, &Expr)>,
    wanted: &[PointKind],
) -> Result<Vec<(PointKind, Expr)>> {
    let whole = range.is_none() && ends.is_none();
    points_or_unknown(expr, whole, || {
        let node = function_node(expr)?;
        if analysis::parametric::applies(&node, var) {
            let restricted =
                range.is_some() || ends.is_some() || analysis::domain::given_domain(expr).is_some();
            return analysis::parametric::stationary(
                &node,
                var,
                restricted,
                &domain_of(expr, var)?,
                wanted,
            );
        }
        let root = |e: &Expr| -> Result<solve::Root> {
            let value = simplify::simplify(&convert::from_expr(e)?)?;
            numeric::value(&value).ok_or(CasError::Undefined)?;
            Ok(solve::Root::exact(value))
        };
        let (mut range, mut found_ends) = (range, [None, None]);
        if let Some((a, b)) = ends {
            found_ends = [Some(root(a)?), Some(root(b)?)];
        } else if let Some(given) = given_ends(expr, var) {
            range = range.or(given.range());
        }
        let domain = domain_of(expr, var)?;
        let mut found = analysis::stationary(&node, var, range, found_ends, &domain, wanted);
        if range.is_none() && ends.is_none() {
            // Uten den oppgitte mengden: er det ingen punkter på hele tallinja, er det ingen i den.
            let written = domain_of(body(expr)?, var)?;
            found = analysis::periodic::any_in_a_period(found, &node, var, 1, &written, |period| {
                analysis::stationary(&node, var, Some(period), [None, None], &written, wanted)
            });
        }
        Ok(found?.into_iter().map(|c| (c.kind, c.point)).collect())
    })
}

/// Vendepunkter.
pub fn inflection_points(expr: &Expr, var: &str, range: Option<(f64, f64)>) -> Result<Vec<Expr>> {
    points_or_unknown(expr, range.is_none(), || {
        let node = function_node(expr)?;
        if analysis::parametric::applies(&node, var) {
            let restricted = range.is_some() || analysis::domain::given_domain(expr).is_some();
            return analysis::parametric::inflections(
                &node,
                var,
                restricted,
                &domain_of(expr, var)?,
            );
        }
        let range = range.or_else(|| given_ends(expr, var).and_then(|e| e.range()));
        let domain = domain_of(expr, var)?;
        let found = analysis::inflections(&node, var, range, &domain);
        if range.is_some() {
            return found;
        }
        let written = domain_of(body(expr)?, var)?;
        analysis::periodic::any_in_a_period(found, &node, var, 2, &written, |period| {
            analysis::inflections(&node, var, Some(period), &written)
        })
    })
}

/// Ligger punktet `(x, y)` på grafen til `expr`? Svaret er tilnærmet når punktet er skrevet med
/// desimaltall og bare nesten ligger der ([`position`]).
pub fn on_graph(expr: &Expr, var: &str, x: &Expr, y: &Expr) -> Result<bool> {
    let value = substitute(expr, var, x)?;
    if same_value(&value, y) {
        return Ok(true);
    }
    let number = |e: &Expr| eval_f64(e, &EmptyEnv).ok().filter(|v| v.is_finite());
    let near = match (number(&value), number(y)) {
        (Some(v), Some(w)) => (v - w).abs() <= ROUNDED * (1.0 + w.abs()),
        _ => false,
    };
    // Langt unna trenger ikke den eksakte forskjellen.
    if !near {
        return Ok(false);
    }
    let off = Expr::binary(BinaryOp::Sub, value, y.clone());
    let found = position(&off, has_decimal(x) || has_decimal(y), near);
    if found == Position::Rounded {
        budget::mark_approximated();
    }
    Ok(found != Position::Beside)
}

/// Ligger `var = at` innenfor definisjonsmengden til `expr`?
pub fn in_domain(expr: &Expr, var: &str, at: &Expr) -> Result<bool> {
    budget::run(&[expr, at], || {
        let at = convert::from_expr(at)?;
        let conditions = domain_of(expr, var)?;
        let root = solve::Root::exact(at);
        Ok(conditions.iter().all(|c| c.holds(var, &root)))
    })
}

/// Punktene der funksjonen kan få eller miste definisjon: de reelle nullpunktene til nevnere,
/// røtter og logaritmer, og endene av en oppgitt definisjonsmengde, eksakt og stigende. Mellom to
/// nabopunkter er funksjonen enten definert overalt eller ingen steder. Gir `Err` når punktene
/// ikke kan finnes eksakt og alle sammen (`tan(x)` har uendelig mange), så den som spør, ikke
/// overser et hull eller en ende (E107). Med `range` letes det bare mellom de to endene, så
/// `tan(x)` på `[0, 1]` har ingen punkter og `tan(x)` på `[1, 2]` bare `π/2`.
pub fn domain_breaks(expr: &Expr, var: &str, range: Option<(f64, f64)>) -> Result<Vec<Expr>> {
    budget::run(&[expr], || {
        let none = Assumptions::default();
        let mut found: Vec<(f64, Expr)> = Vec::new();
        for c in domain_of(expr, var)? {
            if c.proven(&none) {
                continue;
            }
            let g = convert::to_expr(c.argument())?;
            if !g.free_symbols().contains(var) {
                return Err(CasError::CannotSolve);
            }
            // `tan(x)` har uendelig mange poler, men i et avgrenset intervall bare de heltallene
            // familien `π/2 + k·π` gir der.
            let roots = match roots_found(&g, var, None) {
                Ok(list) => list,
                Err(e) => range
                    .and_then(|r| analysis::exact_zeros(c.argument(), var, r, &[]))
                    .map(|(list, _)| list)
                    .ok_or(e)?,
            };
            for root in roots {
                if !root.exact || root.param.is_some() || !root.conditions.is_empty() {
                    return Err(CasError::CannotSolve);
                }
                let x = numeric::value(&root.value).ok_or(CasError::CannotSolve)?;
                found.push((x, convert::to_expr(&root.value)?));
            }
        }
        found.sort_by(|a, b| a.0.total_cmp(&b.0));
        found.dedup_by(|a, b| a.0.to_bits() == b.0.to_bits());
        Ok(found.into_iter().map(|(_, e)| e).collect())
    })
}

/// Tangenten i `var = at`, som likningen `y = …`.
pub fn tangent(expr: &Expr, var: &str, at: &Expr) -> Result<Expr> {
    budget::run(&[expr, at], || {
        let at = convert::from_expr(at)?;
        let conditions = domain_of(expr, var)?;
        let root = solve::Root::exact(at.clone());
        if !conditions.iter().all(|c| c.holds(var, &root)) {
            return Err(CasError::Undefined);
        }
        analysis::tangent(&function_node(expr)?, var, &at)
    })
}
