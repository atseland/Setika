//! Kommandoer med norske og engelske navn.

use setika_expr::commands::{self, CasOp, Op, Owner};
use setika_expr::msg;
use setika_expr::{BinaryOp, EmptyEnv, Expr, Piece, eval_f64, is_builtin_function};

mod counts;
mod run;

pub use counts::counted_names;
pub use run::curve_is_second as tangent_curve_is_second;
use run::run;
pub(crate) use run::{curve_body, implicit_curve, implicit_position, substitution_pairs};

use crate::angle;
use crate::condition::Assumptions;
use crate::decimal;
use crate::error::{CasError, Result, invalid, unsupported};
use crate::matrix::{self, Operation};
use crate::riemann::Rule;
use crate::school::{self, Helper};
use crate::solve::{Domain, Solution};

/// Hvordan svaret skal presenteres.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Mode {
    #[default]
    Exact,
    /// Desimaltall med så mange gjeldende siffer.
    Numeric { digits: u8 },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Command {
    Simplify,
    Expand,
    Factor,
    Parts(CasOp),
    ComplexFactor,
    Solve,
    ComplexSolve,
    Derivative,
    Integral,
    Substitute,
    Roots,
    Extremum,
    LocalMaximum,
    LocalMinimum,
    StationaryInflection,
    Inflection,
    Tangent,
    Limit,
    Numeric,
    PartialFractions,
    Sum,
    Product,
    Factorial,
    Matrix(Operation),
    Identity,
    Taylor,
    School(Helper),
    Ode,
    Asymptote,
    StandardForm,
    StepSum(Rule),
    /// Venstre (`false`) eller høyre (`true`) side av en likning.
    Side(bool),
}

/// Operasjonen i kommandoregisteret ([`setika_expr::commands`]) som den motoren her utfører.
fn command(op: CasOp) -> Command {
    match op {
        CasOp::Ode => Command::Ode,
        CasOp::Simplify => Command::Simplify,
        CasOp::Expand => Command::Expand,
        op @ (CasOp::PolynomialDivision
        | CasOp::RealPart
        | CasOp::ImaginaryPart
        | CasOp::Conjugate
        | CasOp::Argument) => Command::Parts(op),
        CasOp::ComplexFactor => Command::ComplexFactor,
        CasOp::Factor => Command::Factor,
        CasOp::Solve => Command::Solve,
        CasOp::ComplexSolve => Command::ComplexSolve,
        CasOp::Derivative => Command::Derivative,
        CasOp::Integral | CasOp::IntegralBetween => Command::Integral,
        CasOp::Substitute => Command::Substitute,
        CasOp::Roots => Command::Roots,
        CasOp::Extremum => Command::Extremum,
        CasOp::LocalMaximum => Command::LocalMaximum,
        CasOp::LocalMinimum => Command::LocalMinimum,
        CasOp::StationaryInflection => Command::StationaryInflection,
        CasOp::Inflection => Command::Inflection,
        CasOp::Tangent => Command::Tangent,
        CasOp::Limit => Command::Limit,
        CasOp::Numeric => Command::Numeric,
        CasOp::PartialFractions => Command::PartialFractions,
        CasOp::Sum => Command::Sum,
        CasOp::Product => Command::Product,
        CasOp::Factorial => Command::Factorial,
        CasOp::Determinant => Command::Matrix(Operation::Determinant),
        CasOp::Inverse => Command::Matrix(Operation::Inverse),
        CasOp::Transpose => Command::Matrix(Operation::Transpose),
        CasOp::Rank => Command::Matrix(Operation::Rank),
        CasOp::Echelon => Command::Matrix(Operation::Echelon),
        CasOp::Identity => Command::Identity,
        CasOp::Taylor => Command::Taylor,
        CasOp::Percent => Command::School(Helper::Percent),
        CasOp::GrowthFactor => Command::School(Helper::GrowthFactor),
        CasOp::PercentFromFactor => Command::School(Helper::PercentFromFactor),
        CasOp::PercentChange => Command::School(Helper::PercentChange),
        CasOp::ArithmeticTerm => Command::School(Helper::ArithmeticTerm),
        CasOp::ArithmeticSum => Command::School(Helper::ArithmeticSum),
        CasOp::GeometricTerm => Command::School(Helper::GeometricTerm),
        CasOp::GeometricSum => Command::School(Helper::GeometricSum),
        CasOp::FunctionAsymptote => Command::Asymptote,
        CasOp::StandardForm => Command::StandardForm,
        CasOp::LowerSum => Command::StepSum(Rule::Lower),
        CasOp::UpperSum => Command::StepSum(Rule::Upper),
        CasOp::TrapezoidRule => Command::StepSum(Rule::Trapezoid),
        CasOp::LeftSide => Command::Side(false),
        CasOp::RightSide => Command::Side(true),
    }
}

/// Raden i kommandoregisteret for navnet, uten hensyn til store og små bokstaver.
fn lookup(name: &str) -> Option<(CasOp, &'static commands::Command)> {
    // Innebygde funksjoner med små bokstaver (`nroot(8, 3)`, `sum(...)`) er ikke kommandoer.
    if !name.starts_with(char::is_uppercase) && is_builtin_function(name) {
        return None;
    }
    let row = commands::find_any_case(Owner::Cas, name)?;
    match row.op {
        Op::Cas(op) => Some((op, row)),
        _ => None,
    }
}

/// Er navnet en CAS-kommando?
pub fn is_command(name: &str) -> bool {
    lookup(name).is_some()
}

/// Operasjonen navnet står for, hvis det er en CAS-kommando.
pub fn command_op(name: &str) -> Option<CasOp> {
    lookup(name).map(|(op, _)| op)
}

/// Tar kommandoen `name` en funksjon som første argument og leser variabelen fra parameteren hvis
/// den får en (`Deriver`, `Integral`, `Nullpunkt`, `Grense`, `Asymptote` m.fl.)?
/// `IntegralMellom(f, g; a, b)` som argumentene til `Integral(f - g; a, b)`, med variabelen
/// også når den er oppgitt (`IntegralMellom(f, g; x, a, b)`). Fortegnet beholdes: hvilken graf
/// som ligger øverst, og om svaret er et areal, avgjør eleven (D368). `None` med feil antall
/// argumenter.
pub fn integral_between(args: &[Expr]) -> Option<Vec<Expr>> {
    let [f, g, rest @ ..] = args else { return None };
    // Med tre valg står variabelen først; ellers er det for mange grenser.
    match rest {
        [_, _] | [Expr::Symbol(_), _, _] => {}
        _ => return None,
    }
    let difference = Expr::binary(BinaryOp::Sub, f.clone(), g.clone());
    Some(std::iter::once(difference).chain(rest.iter().cloned()).collect())
}

pub fn takes_function(name: &str) -> bool {
    matches!(
        command_op(name).map(command),
        Some(
            Command::Derivative
                | Command::Integral
                | Command::Roots
                | Command::Extremum
                | Command::LocalMaximum
                | Command::LocalMinimum
                | Command::StationaryInflection
                | Command::Inflection
                | Command::Limit
                | Command::PartialFractions
                | Command::Taylor
                | Command::Asymptote
                | Command::StepSum(_)
        )
    )
}

/// Er navnet en kommando på matriser?
pub fn is_matrix_command(name: &str) -> bool {
    matches!(command_op(name).map(command), Some(Command::Matrix(_) | Command::Identity))
}

/// Regn ut kommandoer som er nøstet inni et argument.
fn resolve(e: &Expr) -> Result<Expr> {
    let go = |e: &Expr| resolve(e);
    let all = |v: &[Expr]| v.iter().map(go).collect::<Result<Vec<_>>>();
    Ok(match e {
        Expr::Call { name, args } if is_command(name) => eval_command(name, args, Mode::Exact)?,
        Expr::Call { name, args } => Expr::call(name.clone(), all(args)?),
        Expr::Unary { op, expr } => Expr::unary(*op, go(expr)?),
        Expr::Binary { op, lhs, rhs } => Expr::binary(*op, go(lhs)?, go(rhs)?),
        Expr::Equation { lhs, rhs } => Expr::equation(go(lhs)?, go(rhs)?),
        Expr::Relation { op, lhs, rhs } => Expr::relation(*op, go(lhs)?, go(rhs)?),
        Expr::List(v) => Expr::List(all(v)?),
        Expr::Tuple(v) => Expr::Tuple(all(v)?),
        Expr::Matrix(rows) => Expr::Matrix(rows.iter().map(|r| all(r)).collect::<Result<_>>()?),
        other => other.clone(),
    })
}

/// Definisjonskravene i leddene til listeoppsummeringene slik de ble skrevet (`x/x` i
/// `Sum(x/x, x)` krever `x ≠ 0`), som vilkår på de ukjente. Oppsummeringen er regnet ut og
/// forenklet før `Løs` ser den, så uten dette ville `Løs(Sum(x/x, x) = 1; x)` gitt x = 0 (E43).
/// Rekker (`Sum(k^2; k, 1, n)`) og andre kommandoer leses ikke: der er kravene motorens.
fn summary_requirements(written: &Expr, vars: &[String], out: &mut Vec<Expr>) {
    if let Expr::Call { name, args } = written
        && commands::series_arguments(args).is_none()
        && commands::find_any_case(Owner::List, name)
            .is_some_and(|c| matches!(c.op, Op::List(op) if op.summarizes()))
    {
        for item in args {
            for var in vars {
                let mut found = Vec::new();
                crate::constraint::as_written(item, var, &mut found);
                for c in found {
                    if let Ok(relation) = crate::condition::relation(&c)
                        && !out.contains(&relation)
                    {
                        out.push(relation);
                    }
                }
            }
        }
        return;
    }
    if let Expr::Call { name, .. } = written
        && is_command(name)
    {
        return;
    }
    for child in written.children() {
        summary_requirements(child, vars, out);
    }
}

/// `Løs`-argumentene med kravene fra [`summary_requirements`] lagt til likningen som vilkår.
fn with_summary_requirements(mut args: Vec<Expr>, written: Option<&Expr>) -> Vec<Expr> {
    let Some(written) = written else { return args };
    let Some(first) = args.first() else { return args };
    let vars = match args.get(1).and_then(variables) {
        Some(vars) => vars,
        None => match crate::solve::default_variable(&first.free_symbols()) {
            Ok(var) => vec![var],
            Err(_) => return args,
        },
    };
    let mut found = Vec::new();
    summary_requirements(written, &vars, &mut found);
    if found.is_empty() {
        return args;
    }
    let mut items = match args.remove(0) {
        Expr::List(items) => items,
        other => vec![other],
    };
    items.extend(found.into_iter().filter(|c| !items.contains(c)).collect::<Vec<_>>());
    args.insert(0, Expr::List(items));
    args
}

fn symbol(e: &Expr) -> Option<&str> {
    match e {
        Expr::Symbol(s) => Some(s),
        _ => None,
    }
}

fn variables(e: &Expr) -> Option<Vec<String>> {
    match e {
        Expr::Symbol(s) => Some(vec![s.clone()]),
        Expr::List(v) | Expr::Tuple(v) => v.iter().map(|x| symbol(x).map(str::to_owned)).collect(),
        _ => None,
    }
}

/// Uttrykket som er funksjonen, og variabelen den har som parameter.
fn function(e: &Expr) -> Result<(Expr, Option<String>)> {
    match e {
        Expr::Assign { name, params: Some(p), pieces } if p.len() == 1 => {
            match Piece::only(name, pieces) {
                Ok(piece) => Ok((piece.value.clone(), Some(p[0].clone()))),
                Err(message) => unsupported(message),
            }
        }
        Expr::Equation { lhs, .. } => Ok((
            crate::function::body(e)?.clone(),
            crate::function::function_head(lhs).map(str::to_owned),
        )),
        other => Ok((crate::function::body(other)?.clone(), None)),
    }
}

/// Funksjonen `body` med definisjonsmengden `source` ga den, om den har en. Kommandoene som skal
/// holde seg innenfor mengden (nullpunkter, topp- og bunnpunkter, tangent), får denne formen.
fn keep_domain(source: &Expr, body: Expr) -> Expr {
    match source {
        Expr::Assign { name, params: Some(params), pieces } => match pieces.as_slice() {
            [Piece { condition: Some(domain), .. }] => Expr::Assign {
                name: name.clone(),
                params: Some(params.clone()),
                pieces: vec![Piece::new(body, Some(domain.clone()))],
            },
            _ => body,
        },
        _ => body,
    }
}

fn variable_of(f: &Expr, hint: Option<String>) -> Result<String> {
    match hint {
        Some(v) => Ok(v),
        None => crate::solve::default_variable(&f.free_symbols()),
    }
}

/// Variabelen eleven skrev etter funksjonen. Står den ikke i funksjonen (`Ekstremalpunkt(f, a)`
/// med `f(x) := x^3 - 3x`), ville svaret vært det for en konstant funksjon (`{}`, som ser ut som
/// «ingen punkter»), så raden får en feil som sier hvilken variabel funksjonen har. Det gjelder
/// alltid for en funksjon med navn; for et uttrykk uten navn bare med `in_expression` (punkter og
/// asymptoter), siden derivert og integral av en konstant er riktige svar (`Integral(5; x)`). En
/// annen bokstav som står i funksjonen er lov (`Deriver(g(s); x)` med `g(s) := 5x^2 + s^3`, N2)
/// (forslag fra sporet `rest2`, etter PLs krav 2026-12-17).
fn own_variable(f: &Expr, hint: Option<&str>, name: &str, in_expression: bool) -> Result<String> {
    let symbols = f.free_symbols();
    if symbols.contains(name) || hint == Some(name) || (hint.is_none() && !in_expression) {
        return Ok(name.to_owned());
    }
    let variable = match hint {
        Some(own) => own.to_owned(),
        None if symbols.is_empty() => return Ok(name.to_owned()),
        None => {
            let first = symbols.iter().next().cloned().unwrap_or_default();
            crate::solve::default_variable(&symbols).unwrap_or(first)
        }
    };
    invalid(msg!("cas.foreignVariable", name = name, variable = variable))
}

fn real(e: &Expr) -> Result<f64> {
    match eval_f64(e, &EmptyEnv) {
        Ok(v) if !v.is_nan() => Ok(v),
        _ => invalid(msg!("cas.expectedNumber")),
    }
}

fn whole(e: &Expr, max: f64) -> Option<u32> {
    let v = eval_f64(e, &EmptyEnv).ok()?;
    (v.fract() == 0.0 && v >= 0.0 && v <= max).then_some(v as u32)
}

/// Største orden `Deriver` tar imot.
const MAX_ORDER: u32 = 20;

fn derivative_order(e: &Expr, wrong: impl Fn() -> CasError) -> Result<u32> {
    match whole(e, f64::from(u32::MAX)) {
        Some(k) if k <= MAX_ORDER => Ok(k),
        Some(_) => unsupported(msg!("cas.derivativeOrder", max = MAX_ORDER)),
        None => Err(wrong()),
    }
}

fn solutions(list: Vec<Solution>) -> Expr {
    if list.iter().any(|s| matches!(s, Solution::Values { exact: false, .. })) {
        crate::budget::mark_approximated();
    }
    // Er alt i svaret funnet ved søk? Da kan `Løs` sjekke det mot det numeriske søket.
    run::set_only_searched(
        !list.is_empty() && list.iter().all(|s| matches!(s, Solution::Values { exact: false, .. })),
    );
    Expr::List(list.iter().map(Solution::to_expr).collect())
}

/// En betingelse på de ukjente: en ulikhet, eller ulikheter slått sammen med `og`.
fn is_condition(e: &Expr) -> bool {
    match e {
        Expr::Relation { .. } => true,
        Expr::Binary { op: BinaryOp::And, lhs, rhs } => is_condition(lhs) && is_condition(rhs),
        Expr::List(items) => !items.is_empty() && items.iter().all(is_condition),
        _ => false,
    }
}

/// `Løs(likninger, betingelser; ukjente)` som `Løs`, `KLøs` og `NLøs` regner med: likningene
/// (ett uttrykk, eller en liste når det er flere), de ukjente om de er valgt, og så betingelsene.
/// De gamle formene med variabelen eller et intervall som kommaledd er en feil, og meldingen
/// viser riktig form for elevens egne ledd (`command` er navnet slik det ble skrevet, og `typed`
/// er leddene slik de ble skrevet, før kjente funksjoner ble satt inn).
fn solve_arguments(
    command: &str,
    args: &[Expr],
    typed: &[Expr],
    wrong: &dyn Fn() -> CasError,
) -> Result<Vec<Expr>> {
    // Brukt feil: «Bruk: Løs(likning; variabel)», og raden skrevet riktig når alle leddene kan tas
    // med; et likningssett nevnes når eleven ga flere likninger.
    let sets = commands::solve_equation_count(typed) > 1;
    let misuse = || match commands::solve_form(command, typed) {
        Some(example) if sets => CasError::Unsupported(msg!(
            "cas.usageSolveSystem",
            command = command,
            example = example
        )),
        Some(example) => {
            CasError::Unsupported(msg!("cas.usageSolve", command = command, example = example))
        }
        None if sets => CasError::Unsupported(msg!("cas.usageSolveSystemPlain", command = command)),
        None => wrong(),
    };
    let (main, options) = Expr::call_groups("", args);
    let Some((first, rest)) = main.split_first() else { return Err(wrong()) };
    let unknowns = match options {
        None => None,
        Some([]) => return Err(misuse()),
        Some(vars) => {
            if vars.iter().any(|v| symbol(v).is_none()) {
                return Err(misuse());
            }
            Some(match vars {
                [only] => only.clone(),
                many => Expr::List(many.to_vec()),
            })
        }
    };
    let mut equations = vec![first.clone()];
    let mut conditions = Vec::new();
    // En startverdi er bare det andre av nøyaktig to likninger: `Løs(x^2 = 4, y = x, x = 2)` er et system.
    let only_equation = rest.iter().filter(|e| !is_condition(e)).count() == 1;
    for (at, e) in rest.iter().enumerate() {
        if is_condition(e) {
            conditions.push(e.clone());
        } else if variables(e).is_some() {
            return Err(CasError::Unsupported(match commands::solve_form(command, typed) {
                Some(example) => msg!("cas.solveUnknowns", example = example),
                None => msg!("cas.solveUnknownsPlain"),
            }));
        } else if unknowns.is_none() && only_equation && is_start_value(first, e) {
            // `NLøs(f(x) = 0, x = 2)`: en startverdi som i andre programmer er en likning til i
            // et system, og ville gitt `{}` uten melding (E33, forslag fra implementereren).
            let without: Vec<Expr> = typed
                .iter()
                .enumerate()
                .filter(|(i, _)| *i != at + 1)
                .map(|(_, a)| a.clone())
                .collect();
            let start = commands::argument_text(e);
            return Err(CasError::Unsupported(match commands::solve_form(command, &without) {
                Some(example) => {
                    // Formen for et søkeområde, uten tall eleven ikke har gitt.
                    let var = first.free_symbols().into_iter().next().unwrap_or_default();
                    let (lo, hi) = if var == "a" || var == "b" { ("p", "q") } else { ("a", "b") };
                    let range = format!(
                        "{command}({}, {lo} <= {var} <= {hi})",
                        commands::argument_text(&typed[0])
                    );
                    msg!(
                        "cas.solveStart",
                        command = command,
                        start = start,
                        example = example,
                        range = range
                    )
                }
                None => msg!("cas.solveStartPlain", command = command, start = start),
            }));
        } else if e.free_symbols().is_empty() || matches!(e, Expr::Interval { .. }) {
            return Err(CasError::Unsupported(msg!("cas.solveInterval")));
        } else {
            equations.push(e.clone());
        }
    }
    // Er det første en ulikhet, hører de andre ulikhetene til systemet (`Løs(6/x <= 2, x > 0; x)`
    // som `Løs({6/x <= 2, x > 0}; x)`); fortegnsantakelser gjelder bare likninger (N5).
    if is_condition(first) && !conditions.is_empty() {
        equations.append(&mut conditions);
    }
    // En likning med en ulikhet om et uttrykk i den ukjente (`Løs(sin(v) = 1/2, cos(v) > 0, 0 <= v
    // < 360; v)`) er vilkår på løsningene. Ulikhet mot et tall (`v > 0`) er en grense eller antakelse.
    if let Some(unknown) = unknowns.as_ref().and_then(symbol)
        && !is_condition(first)
    {
        let (about, other): (Vec<Expr>, Vec<Expr>) = conditions.drain(..).partition(|c| {
            matches!(c, Expr::Relation { lhs, rhs, .. }
                if (!matches!(&**lhs, Expr::Symbol(_)) && lhs.free_symbols().contains(unknown))
                    || (!matches!(&**rhs, Expr::Symbol(_)) && rhs.free_symbols().contains(unknown)))
        });
        equations.extend(about);
        conditions = other;
    }
    // Flere ukjente: ulikheter om de ukjente er vilkår på løsningene (`Løs(x*y = 6, x + y = 5, x > 0;
    // x, y)`), ikke antakelser om fortegn.
    if let Some(Expr::List(vars)) = &unknowns
        && equations.len() >= 2
    {
        let names: Vec<String> = vars.iter().filter_map(|v| symbol(v).map(str::to_owned)).collect();
        let (about, other): (Vec<Expr>, Vec<Expr>) =
            conditions.drain(..).partition(|c| c.free_symbols().iter().all(|s| names.contains(s)));
        equations.extend(about);
        conditions = other;
    }
    let mut out = vec![match equations.len() {
        1 => equations.remove(0),
        _ => Expr::List(equations),
    }];
    out.extend(unknowns);
    out.extend(conditions);
    Ok(out)
}

/// Er `e` en startverdi `x = 2` til likningen `first`, der `x` er den eneste ukjente i den?
fn is_start_value(first: &Expr, e: &Expr) -> bool {
    let Expr::Equation { lhs, rhs } = e else { return false };
    let Expr::Symbol(var) = &**lhs else { return false };
    matches!(first, Expr::Equation { .. })
        && rhs.free_symbols().is_empty()
        && first.free_symbols().len() == 1
        && first.free_symbols().contains(var)
}

fn is_assumption(e: &Expr) -> bool {
    matches!(e, Expr::Relation { .. } | Expr::List(_) | Expr::Binary { op: BinaryOp::And, .. })
}

/// En konstant med indeks foran en parentes, som i `K0 (1 + r/100)^n`, leses av tolken som et
/// kall. Når argumentet er en sum, differanse eller brøk uten den ukjente, er det ment som et
/// produkt. Med den ukjente i argumentet gjelder det bare startverdier (indeks 0) foran en potens
/// med bokstaver i eksponenten, altså vekstformelen løst for vekstfaktoren.
fn implicit_products(e: &Expr, var: &str) -> Expr {
    let constant = |e: &Expr, growth: bool| match e {
        Expr::Call { name, args } => {
            let mut chars = name.chars();
            let letter = chars.next().is_some_and(char::is_alphabetic);
            let index = chars.as_str();
            let index = index.strip_prefix('_').unwrap_or(index);
            let numbered = !index.is_empty() && index.chars().all(|c| c.is_ascii_digit());
            match args.as_slice() {
                [a @ Expr::Binary { op: BinaryOp::Add | BinaryOp::Sub | BinaryOp::Div, .. }]
                    if letter
                        && numbered
                        && !is_builtin_function(name)
                        && (!a.free_symbols().contains(var) || (growth && index == "0")) =>
                {
                    Some((Expr::symbol(name.clone()), a.clone()))
                }
                _ => None,
            }
        }
        _ => None,
    };
    let go = |e: &Expr| implicit_products(e, var);
    match e {
        Expr::Binary { op: BinaryOp::Pow, lhs, rhs } => {
            let exponent = rhs.free_symbols();
            match constant(lhs, !exponent.is_empty() && !exponent.contains(var)) {
                Some((name, a)) => {
                    Expr::binary(BinaryOp::Mul, name, Expr::binary(BinaryOp::Pow, a, go(rhs)))
                }
                None => Expr::binary(BinaryOp::Pow, go(lhs), go(rhs)),
            }
        }
        Expr::Binary { op, lhs, rhs } => Expr::binary(*op, go(lhs), go(rhs)),
        Expr::Unary { op, expr } => Expr::unary(*op, go(expr)),
        Expr::Equation { lhs, rhs } => Expr::equation(go(lhs), go(rhs)),
        Expr::Assign { name, params: None, pieces } => {
            Expr::equation(Expr::symbol(name.clone()), go(&pieces[0].value))
        }
        other => match constant(other, false) {
            Some((name, a)) => Expr::binary(BinaryOp::Mul, name, a),
            None => other.clone(),
        },
    }
}

/// Utfør kommandoen `name` med argumentene `args`.
pub fn eval_command(name: &str, args: &[Expr], mode: Mode) -> Result<Expr> {
    eval_counting(name, args, mode, None)
}

/// Som [`eval_command`] for argumenter som allerede er regnet ut, med første argument slik det
/// var skrevet (`written`). Der leses antall ledd i rekker før `Sum(…)` ble en lukket form, så
/// `Løs(Sum(2k; k, 1, n) = 110)` bare gir hele `n` (L2-C-1).
pub fn eval_command_written(name: &str, args: &[Expr], mode: Mode, written: &Expr) -> Result<Expr> {
    eval_counting(name, args, mode, Some(written))
}

fn eval_counting(name: &str, args: &[Expr], mode: Mode, written: Option<&Expr>) -> Result<Expr> {
    let Some((op, row)) = lookup(name) else {
        return Err(CasError::UnknownCommand(name.to_owned()));
    };
    let between;
    let args = if op == CasOp::IntegralBetween {
        between = integral_between(args).ok_or_else(|| CasError::Arguments {
            command: name.to_owned(),
            name: row.name(),
            parameters: row.parameters(),
            main: row.main_parameters(),
        })?;
        between.as_slice()
    } else {
        args
    };
    // `Sum(k^2; k, 1, 10)`: motoren regner med leddet, variabelen og grensene som flate argumenter.
    let flat;
    let args = match commands::series_arguments(args) {
        Some(found) if matches!(command(op), Command::Sum | Command::Product) => {
            flat = found;
            flat.as_slice()
        }
        _ => args,
    };
    let normalized;
    let args = if matches!(command(op), Command::Solve | Command::ComplexSolve) {
        let wrong = || CasError::Arguments {
            command: name.to_owned(),
            name: row.name(),
            parameters: row.parameters(),
            main: row.main_parameters(),
        };
        // `Løs(f(x) = 0, x = 2)`: meldingene viser raden slik den ble skrevet, med `f(x)` og ikke
        // forskriften til `f`.
        let typed: Vec<Expr> = match written {
            Some(w) if !args.is_empty() => {
                std::iter::once(w.clone()).chain(args[1..].iter().cloned()).collect()
            }
            _ => args.to_vec(),
        };
        normalized =
            with_summary_requirements(solve_arguments(name, args, &typed, &wrong)?, written);
        normalized.as_slice()
    } else {
        args
    };
    // `Løs(Sum(2k; k, 1, n) = 110)`: antallet ledd må leses før rekken regnes ut (L2-C-1).
    // Leddnummeret i en følge har kravet i mengden sin, og det tas ut der.
    let mut counted = Vec::new();
    let indexed;
    let args = if command(op) == Command::Solve {
        counts::counted(&args[0], &mut counted);
        if let Some(written) = written {
            counts::counted(written, &mut counted);
        }
        // Bare et krav om hele tall (`Løs(floor(n) >= n)`): det er ingen likning igjen å løse.
        let Some(problem) = counts::without_requirements(&args[0], &mut counted) else {
            return unsupported(msg!("cas.cannotSolve"));
        };
        indexed = [vec![problem], counts::split(&args[1..], &mut counted)].concat();
        indexed.as_slice()
    } else {
        args
    };
    let inputs: Vec<&Expr> = args.iter().collect();
    let run = || {
        crate::budget::run(&inputs, || {
            if command(op) == Command::Derivative
                && let Some(result) = run::fundamental_theorem(args)
            {
                return match mode {
                    Mode::Exact => result,
                    Mode::Numeric { digits } => decimal::approximate(&result?, digits),
                };
            }
            let mut args = args.iter().map(resolve).collect::<Result<Vec<_>>>()?;
            let (count, given) =
                counts::of_unknowns(counted, || match args.get(1).and_then(variables) {
                    Some(vars) => vars,
                    None => crate::solve::chosen_unknowns(counts::problem(&args[0])),
                });
            // Et integral med vilkår (`x^2/2 når x ≥ 0`) inni en derivasjon: vilkårene følger svaret.
            let mut limits = Vec::new();
            if let (Command::Derivative, Some(body)) = (command(op), args.first_mut())
                && !matches!(body, Expr::Assign { .. } | Expr::Equation { .. } | Expr::List(_))
            {
                (*body, limits) = crate::split_conditions(body);
            }
            // Likningen slik den står, til kontrollen av røttene i `NLøs`.
            let equation = count.as_ref().map(|_| counts::problem(&args[0]).clone());
            // `2·(−3)^(n−1) = −54`: et negativt grunntall er bare definert for hele eksponenter, så
            // med et antall som ukjent leses likningen som `n − 1 = 3` (E35, forslag fra implementereren).
            if let Some((vars, counts)) = &count
                && let [var] = vars.as_slice()
                && let Some(odd) = counts::negative_base(counts::problem(&args[0]), var, counts)?
            {
                args[0] = counts::with_problem(&args[0], odd);
            }
            // Søkebetingelsene (`0 ≤ n ≤ 1`), som en eksakt kandidat i `NLøs` ikke må bryte.
            let conditions: Vec<Expr> = args
                .iter()
                .skip(1)
                .filter(|a| is_condition(a))
                .flat_map(|a| match a {
                    Expr::List(items) => items.clone(),
                    other => vec![other.clone()],
                })
                .collect();
            // Med antakelser (`n > 0`) godtar løseren bare én likning, så grensene i en likning
            // sjekkes etterpå i stedet (runde 2: L2-G-4). En ulikhet trenger grensen i oppgaven.
            let assumed = matches!(equation, Some(Expr::Equation { .. }))
                && args.iter().skip(1).any(is_condition);
            if let Some((_, counts)) = &count
                && match &args[0] {
                    Expr::List(items) => items.iter().all(is_condition),
                    _ => true,
                }
                && !assumed
            {
                args[0] = counts::bounded(&args[0], counts);
            }
            let solving = matches!(command(op), Command::Solve | Command::ComplexSolve);
            let args = crate::vector::prepare(solving, &args)?;
            let wrong = || CasError::Arguments {
                command: name.to_owned(),
                name: row.name(),
                parameters: row.parameters(),
                main: row.main_parameters(),
            };
            run::clear_numeric_used();
            let result = run(command(op), &args, mode, &wrong)?;
            let result = match (&count, &equation) {
                (Some((vars, counts)), Some(equation)) if run::numeric_used() => {
                    counts::whole_numeric(result, vars, counts, equation, &conditions)?
                }
                (Some((vars, counts)), _) => counts::whole(result, vars, counts)?,
                (None, _) => result,
            };
            let result = crate::with_conditions(result, given);
            let result = crate::with_conditions(result, limits);
            match mode {
                Mode::Exact => Ok(result),
                Mode::Numeric { digits } => decimal::approximate(&result, digits),
            }
        })
    };
    crate::constraint::command_scope(name, Some(args), run)
}

/// Uttrykket, variabelen og grensene i et integral, eller i en grense når `limit` er sann.
pub(crate) fn over_variable(args: &[Expr], limit: bool) -> Option<(Expr, String, &[Expr])> {
    let (first, rest) = args.split_first()?;
    let (f, hint) = function(first).ok()?;
    let rest = match rest {
        [rest @ .., Expr::Text(_)] => rest,
        rest => rest,
    };
    let (var, bounds) = match (rest, limit) {
        ([v, bounds @ ..], true) if !bounds.is_empty() => (symbol(v)?.to_owned(), bounds),
        ([v], false) => (symbol(v)?.to_owned(), &[][..]),
        ([v, bounds @ ..], false) if bounds.len() == 2 => (symbol(v)?.to_owned(), bounds),
        _ => (variable_of(&f, hint).ok()?, rest),
    };
    Some((f, var, bounds))
}

/// Hvor `eval_graph` leter: hele tallinja, et valgt intervall, eller et utsnitt (der funksjonen
/// mangler definisjonsmengde og svaret ikke kan gis analytisk).
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Where {
    Whole,
    Range(f64, f64),
    View(f64, f64),
}

/// `Nullpunkt(f)`, `Ekstremalpunkt(f)`, `Terrassepunkt(f)` eller `Vendepunkt(f)` (også med
/// variabel) som tall til grafen: det samme svaret som kommandoen gir, men sammen med om det er
/// tilnærmet og om søket så alt ([`crate::graph_points`]). Intervallet og utsnittet er ikke argumenter til kommandoen.
pub fn eval_graph(name: &str, args: &[Expr], at: Where) -> Result<crate::GraphPoints> {
    let Some((op, row)) = lookup(name) else {
        return Err(CasError::UnknownCommand(name.to_owned()));
    };
    let wanted = match command(op) {
        Command::Roots => crate::Wanted::Roots,
        Command::Extremum => crate::Wanted::Extrema,
        Command::StationaryInflection => crate::Wanted::Terraces,
        Command::Inflection => crate::Wanted::Inflections,
        _ => return Err(CasError::UnknownCommand(name.to_owned())),
    };
    let wrong = || CasError::Arguments {
        command: name.to_owned(),
        name: row.name(),
        parameters: row.parameters(),
        main: row.main_parameters(),
    };
    let args = args.iter().map(resolve).collect::<Result<Vec<_>>>()?;
    let Some((first, rest)) = args.split_first() else { return Err(wrong()) };
    let (f, hint) = function(first)?;
    let var = match rest {
        [] => variable_of(&f, hint)?,
        [v] => own_variable(&f, hint.as_deref(), symbol(v).ok_or_else(wrong)?, true)?,
        [_, _] => return invalid(msg!("cas.intervalRemoved")),
        _ => return Err(wrong()),
    };
    let f = keep_domain(first, f);
    Ok(match at {
        Where::Whole => crate::graph_points(wanted, &f, &var, None),
        Where::Range(a, b) if a < b && a.is_finite() && b.is_finite() => {
            crate::graph_points(wanted, &f, &var, Some((a, b)))
        }
        Where::View(a, b) if a < b && a.is_finite() && b.is_finite() => {
            crate::graph_points_in(wanted, &f, &var, (a, b))
        }
        Where::Range(..) | Where::View(..) => return invalid(msg!("cas.invalidInterval")),
    })
}

/// Alle bladene i en kjede av `og`/`eller`.
pub(crate) fn leaves<'a>(e: &'a Expr, op: BinaryOp, out: &mut Vec<&'a Expr>) {
    match e {
        Expr::Binary { op: o, lhs, rhs } if *o == op => {
            leaves(lhs, op, out);
            leaves(rhs, op, out);
        }
        other => out.push(other),
    }
}

/// De registrerte skrivemåtene av kommandonavnene. Alle godtas uansett store og små bokstaver.
pub fn command_names() -> impl Iterator<Item = &'static str> {
    commands::names(Owner::Cas)
}
