//! Hva slags kommando et kall er, og hvilke navn den binder.

use super::*;

/// Hva en kommando gjør, så langt det har betydning for variabler og typer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Family {
    Solve,
    Derivative,
    Integral,
    /// `IntegralMellom(f, g; a, b)`: regnes som `Integral(f - g; a, b)`, se [`between`].
    Between,
    Substitute,
    /// Nullpunkter, ekstremalpunkter og vendepunkter.
    Analysis,
    Limit,
    Tangent,
    /// Forenkle, utvide, faktorisere og tilnærme.
    Rewrite,
    /// Trappesummer og trapesmetoden: `f; a, b, n` eller `f; x, a, b, n`.
    StepSum,
    /// `LøsODE`: den ukjente funksjonen og variabelen settes ikke inn.
    Ode,
}

pub(super) fn family(name: &str) -> Option<Family> {
    Some(match cas::command_op(name)? {
        CasOp::Solve | CasOp::ComplexSolve => Family::Solve,
        CasOp::Derivative => Family::Derivative,
        // `Taylor(f; x, a, n)`: variabelen settes ikke inn.
        CasOp::Integral | CasOp::Taylor => Family::Integral,
        CasOp::IntegralBetween => Family::Between,
        CasOp::Substitute => Family::Substitute,
        CasOp::LowerSum | CasOp::UpperSum | CasOp::TrapezoidRule => Family::StepSum,
        CasOp::FunctionAsymptote
        | CasOp::Roots
        | CasOp::Extremum
        | CasOp::LocalMaximum
        | CasOp::LocalMinimum
        | CasOp::StationaryInflection
        | CasOp::Inflection => Family::Analysis,
        CasOp::Limit => Family::Limit,
        CasOp::Tangent => Family::Tangent,
        CasOp::Ode => Family::Ode,
        CasOp::Simplify
        | CasOp::Expand
        | CasOp::PolynomialDivision
        | CasOp::RealPart
        | CasOp::ImaginaryPart
        | CasOp::Conjugate
        | CasOp::Argument
        | CasOp::ComplexFactor
        | CasOp::Factor
        | CasOp::Numeric
        | CasOp::PartialFractions
        | CasOp::Sum
        | CasOp::Product
        | CasOp::Factorial
        | CasOp::Determinant
        | CasOp::Inverse
        | CasOp::Transpose
        | CasOp::Rank
        | CasOp::Echelon
        | CasOp::Identity
        | CasOp::Percent
        | CasOp::GrowthFactor
        | CasOp::PercentFromFactor
        | CasOp::PercentChange
        | CasOp::ArithmeticTerm
        | CasOp::ArithmeticSum
        | CasOp::GeometricTerm
        | CasOp::StandardForm
        | CasOp::LeftSide
        | CasOp::RightSide
        | CasOp::GeometricSum => Family::Rewrite,
    })
}

/// Er uttrykket en løsning av en likning, `Løs(…)`, `NLøs(…)` (samme kommando) eller `KLøs(…)`?
pub(crate) fn is_solution(expr: &Expr) -> bool {
    matches!(expr, Expr::Call { name, .. }
        if family(name) == Some(Family::Solve))
}

pub(super) fn series(name: &str, args: &[Expr]) -> Option<Series> {
    let row = commands::find(Owner::Series, name)?;
    match row.op {
        Op::Series(Series::Sequence) if row.arity.accepts(args.len()) => Some(Series::Sequence),
        // Rekken har valgene etter semikolon: `Sum(k^2; k, 1, 10)`.
        Op::Series(series @ (Series::Sum | Series::Product))
            if commands::series_arguments(args).is_some() =>
        {
            Some(series)
        }
        _ => None,
    }
}

/// Argumentene til en rekke eller følge som flate ledd: leddet, variabelen og grensene.
pub(super) fn series_flat(kind: Series, args: &[Expr]) -> std::borrow::Cow<'_, [Expr]> {
    let flat = match kind {
        Series::Sequence => setika_expr::sequence::finite_arguments(args).ok(),
        _ => commands::series_arguments(args),
    };
    match flat {
        Some(flat) => std::borrow::Cow::Owned(flat),
        None => std::borrow::Cow::Borrowed(args),
    }
}

/// Løpevariabelen i en sum. `e` og `i` leses som konstanter av parseren, men er her vanlige navn.
pub(super) fn series_variable(e: &Expr) -> Option<(String, Option<Constant>)> {
    match e {
        Expr::Symbol(s) => Some((s.clone(), None)),
        Expr::Constant(c @ Constant::E) => Some(("e".to_owned(), Some(*c))),
        Expr::Constant(c @ Constant::I) => Some(("i".to_owned(), Some(*c))),
        _ => None,
    }
}

/// Løpevariabelen og leddet, der konstanten med samme navn er byttet ut med variabelen.
pub(super) fn series_body(args: &[Expr]) -> Option<(String, Expr)> {
    if args.len() < 4 {
        return None;
    }
    let (var, constant) = series_variable(&args[1])?;
    let body = match constant {
        Some(c) => rewrite(&args[0], &|e| {
            matches!(e, Expr::Constant(k) if *k == c).then(|| Expr::symbol(var.clone()))
        }),
        None => args[0].clone(),
    };
    Some((var, body))
}

/// `f''` er funksjonen `f` derivert to ganger.
pub(super) fn primed(name: &str) -> Option<(&str, u32)> {
    let base = name.trim_end_matches('\'');
    let order = name.len() - base.len();
    (order > 0 && !base.is_empty()).then_some((base, order as u32))
}

/// Definisjonen av den deriverte funksjonen `f'`, når `f` er en funksjon av én variabel og `f'`
/// ikke er definert selv.
pub(super) fn derived_function(
    name: &str,
    lookup: &dyn Lookup,
) -> Option<(Vec<String>, Expr, u32)> {
    let (base, order) = primed(name)?;
    if lookup.binding(name).is_some() {
        return None;
    }
    let binding = lookup.binding(base)?.callable();
    match binding.single_function()? {
        (params, body) if params.len() == 1 => Some((params.to_vec(), body.clone(), order)),
        _ => None,
    }
}

/// Parameteren til den deriverte `f'`, også når `f` har delt forskrift. `None` når `f` ikke er en
/// funksjon av én variabel, eller `f'` er definert selv.
pub(super) fn derived_parameter(name: &str, lookup: &dyn Lookup) -> Option<String> {
    let (base, _) = primed(name)?;
    if lookup.binding(name).is_some() {
        return None;
    }
    match lookup.binding(base)?.callable() {
        Binding::Function { mut params, .. } if params.len() == 1 => params.pop(),
        _ => None,
    }
}

/// Hva den symbolske motoren leser et kall som.
pub(super) enum Reading {
    /// En listekommando; `Sum(l)` av en liste er ikke CAS-summen.
    List(lists::Op),
    Regression(fit::Command),
    Series(Series),
    Command(Family),
}

/// Eierne spørres i rekkefølgen i [`commands::PRECEDENCE`]; den første som kjenner kallet igjen,
/// får det. Om et objekt brukeren har definert med samme navn går foran en følge eller en
/// CAS-kommando, avgjør den som spør.
pub(super) fn reading(name: &str, args: &[Expr], lookup: &dyn Lookup) -> Option<Reading> {
    commands::PRECEDENCE.into_iter().find_map(|owner| match owner {
        Owner::List => lists::claims(name, args, lookup).map(Reading::List),
        Owner::Regression => fit::claims(name, args, lookup).map(Reading::Regression),
        Owner::Series => series(name, args).map(Reading::Series),
        Owner::Cas => family(name).map(Reading::Command),
        _ => None,
    })
}

pub(super) fn is_command_call(name: &str, args: &[Expr], lookup: &dyn Lookup) -> bool {
    match reading(name, args, lookup) {
        Some(Reading::Regression(_) | Reading::Series(_)) => true,
        Some(Reading::Command(_)) => lookup.binding(name).is_none(),
        Some(Reading::List(_)) | None => false,
    }
}

/// `Maks(h)`, `Maks(h(x))` og `Maks(x, 1)`: største og minste verdi av en funksjon, eller
/// funksjonen max og min, er motorens, også i grafikken (D52, #138, #153). Et navn på en funksjon,
/// eller et ledd med et navn som ikke er definert; en liste eller tall er oppsummeringen.
fn extreme_of_function(op: lists::Op, args: &[Expr], lookup: &dyn Lookup) -> bool {
    if !matches!(op, lists::Op::Max | lists::Op::Min) {
        return false;
    }
    if let [Expr::Symbol(s)] = args {
        return matches!(lookup.binding(s), Some(Binding::Function { .. }));
    }
    args.iter()
        .any(|a| !lists::is_list(a, lookup) && a.free_symbols().iter().any(|s| !lookup.defines(s)))
}

/// Må uttrykket regnes ut av den symbolske motoren?
pub fn contains(expr: &Expr, lookup: &dyn Lookup) -> bool {
    // Numeriske kurver regnes ut av grafikken, ikke av motoren.
    if crate::ode::is_call(expr) {
        return false;
    }
    calls_engine(expr, lookup) || expr.children().into_iter().any(|c| contains(c, lookup))
}

/// Er dette uttrykket selv, uten hensyn til deluttrykkene, noe den symbolske motoren regner ut:
/// en kommando (`Løs(...)`), en avledet funksjon (`f'(1)`) eller en matrise?
pub(crate) fn calls_engine(expr: &Expr, lookup: &dyn Lookup) -> bool {
    match expr {
        Expr::Call { name, args } => {
            is_command_call(name, args, lookup)
                || derived_parameter(name, lookup).is_some()
                || matches!(reading(name, args, lookup),
                    Some(Reading::List(op)) if extreme_of_function(op, args, lookup))
        }
        Expr::Symbol(name) => {
            derived_parameter(name, lookup).is_some() || crate::matrices::involves(expr, lookup)
        }
        _ => crate::matrices::involves(expr, lookup),
    }
}

pub(super) fn symbols_in(e: &Expr) -> Vec<String> {
    match e {
        Expr::Symbol(s) => vec![s.clone()],
        Expr::Equation { lhs, .. } => symbols_in(lhs),
        Expr::Assign { name, .. } => vec![name.clone()],
        Expr::List(v) | Expr::Tuple(v) => v.iter().flat_map(symbols_in).collect(),
        _ => Vec::new(),
    }
}

/// Argumentene i den rekkefølgen `command_variables` leser dem: likning, ukjente, betingelser.
/// `Løs(likninger, betingelser; ukjente)` har de ukjente som valg etter semikolonet.
/// `IntegralMellom(f, g; a, b)` som kallet `Integral(f - g; a, b)`, så variabler, funksjonsnavn
/// og definisjonsmengder leses som i `Integral`. `None` med feil antall argumenter; da gir
/// motoren bruksmeldingen for `IntegralMellom`.
pub(super) fn between(name: &str, args: &[Expr]) -> Option<(&'static str, Vec<Expr>)> {
    (family(name) == Some(Family::Between))
        .then(|| cas::integral_between(args))
        .flatten()
        .map(|args| (commands::norwegian(Op::Cas(CasOp::Integral)), args))
}

pub(super) fn command_view(kind: Family, args: &[Expr]) -> std::borrow::Cow<'_, [Expr]> {
    if kind == Family::Between
        && let Some(integral) = cas::integral_between(args)
    {
        return std::borrow::Cow::Owned(integral);
    }
    match Expr::call_groups("", args) {
        (main, Some(options)) if kind == Family::Solve => {
            let unknowns = match options {
                [one] => one.clone(),
                many => Expr::List(many.to_vec()),
            };
            let first = main.iter().take(1).cloned();
            let rest = main.iter().skip(1).cloned();
            std::borrow::Cow::Owned(first.chain([unknowns]).chain(rest).collect())
        }
        _ => std::borrow::Cow::Borrowed(args),
    }
}

/// Variablene eleven har skrevet i kallet (`Deriver(f; x)`, `Integral(f; x, 0, 1)`), eller ingen.
pub(super) fn explicit_variables(kind: Family, args: &[Expr]) -> Vec<String> {
    // `args` er da allerede kallet til `Integral` (se [`command_view`]).
    let kind = if kind == Family::Between { Family::Integral } else { kind };
    let at = |i: usize| args.get(i).map(symbols_in).unwrap_or_default();
    match (kind, args.len()) {
        (Family::Solve | Family::Derivative | Family::Analysis, 2) => at(1),
        // `Løs(likning, x, antakelse)`.
        (Family::Solve, 3..) => at(1),
        (Family::Derivative, 3) => at(1),
        (Family::Integral, 2 | 4) => at(1),
        (Family::StepSum, 5) => at(1),
        (Family::Substitute, 3) if matches!(args[1], Expr::Symbol(_)) => at(1),
        (Family::Substitute, 2..) => args[1..].iter().flat_map(symbols_in).collect(),
        (Family::Limit, 3 | 4) => at(1),
        _ => Vec::new(),
    }
}

/// Den ukjente funksjonen og variabelen i en differensiallikning. Likningen kan være et navn
/// (`LøsODE(d, y(0) = 3)` med `d: y' = 2y`).
pub(super) fn ode_names(args: &[Expr], lookup: &dyn Lookup) -> cas::Result<cas::OdeNames> {
    if let Some((Expr::Symbol(s), rest)) = args.split_first()
        && let Some(Binding::Value(equation @ Expr::Equation { .. })) = lookup.binding(s)
    {
        let mut whole = vec![equation];
        whole.extend_from_slice(rest);
        return cas::ode_names(&whole);
    }
    cas::ode_names(args)
}

/// Variablene kommandoen regner med; de settes ikke inn selv om navnet er definert.
/// Er `name` definert som en verdi uten ukjente? `Løs(a = 5)` med `a := 2` finner `a`, mens
/// `Løs(A = 5)` med `A := π·r^2` finner `r`.
fn is_known_value(name: &str, lookup: &dyn Lookup, depth: u32) -> bool {
    let Some(Binding::Value(value)) = lookup.binding(name) else { return false };
    depth < 6 && value.free_symbols().iter().all(|s| is_known_value(s, lookup, depth + 1))
}

pub(super) fn command_variables(
    kind: Family,
    args: &[Expr],
    lookup: &dyn Lookup,
) -> BTreeSet<String> {
    if kind == Family::Ode {
        return ode_names(args, lookup).map_or_else(
            |_| BTreeSet::new(),
            |n| n.unknowns().into_iter().chain([n.independent]).collect(),
        );
    }
    let explicit = explicit_variables(kind, args);
    if !explicit.is_empty() {
        return explicit.into_iter().collect();
    }
    let kind = if kind == Family::Between { Family::Integral } else { kind };
    if matches!(kind, Family::Rewrite | Family::Substitute) {
        return BTreeSet::new();
    }
    // Uten oppgitt variabel: `x` hvis den står der, ellers det ene navnet som finnes.
    let Some(first) = args.first() else { return BTreeSet::new() };
    let free = first.free_symbols();
    if free.contains("x") {
        return BTreeSet::from(["x".to_owned()]);
    }
    let undefined: Vec<&String> = free
        .iter()
        .filter(|s| lookup.binding(s).is_none() && derived_parameter(s, lookup).is_none())
        .collect();
    match undefined.as_slice() {
        [] if free.len() == 1 && !matches!(first, Expr::Symbol(_)) => {
            free.into_iter().filter(|s| is_known_value(s, lookup, 0)).collect()
        }
        [one] if !matches!(first, Expr::Symbol(_)) => BTreeSet::from([(*one).clone()]),
        _ => BTreeSet::new(),
    }
}
