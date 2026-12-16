//! `Asymptote(f)`: de loddrette, vannrette og skrå asymptotene til en funksjon, eksakt.
//!
//! Loddrette asymptoter leses av kandidatene funksjonen er skrevet med: nullpunktene til
//! nevnere, til grunntall med negativ eksponent og til argumentet i `ln` og `log`. Hver kandidat
//! kontrolleres med de ensidige grensene (grensemotoren), så en forkortet faktor (`(x² − 1)/(x − 1)`
//! i `x = 1`) ikke gir en asymptote. Vannrette og skrå asymptoter leses av grensene mot ±∞;
//! skrå er `y = m·x + b` med `m = lim f/x` og `b = lim (f − m·x)`.
//!
//! En oppgitt definisjonsmengde gjelder: bare siden av en kandidat som ligger i mengden
//! undersøkes, og ±∞ bare når mengden går dit.

use setika_expr::domain::{self, Bound};
use setika_expr::{BinaryOp, Constant, EmptyEnv, Expr, UnaryOp, eval_f64, msg};

use crate::analysis::domain::given_domain;
use crate::error::{CasError, Result, invalid, unsupported};

/// Funksjoner som er uendelig mange ganger uendelig store: asymptotene deres er en familie, og
/// den bygges ikke her. Et svar uten dem ville vært galt, så kallet gir en feil.
const PERIODIC_POLES: [&str; 4] = ["tan", "cot", "sec", "csc"];

pub(crate) fn asymptotes(f: &Expr, var: &str) -> Result<Expr> {
    match find(f, var) {
        // Et ukjent tall (`a` i `(2x + a)/(x - 3)`) kan ikke prøves som kandidat for en loddrett
        // asymptote og gir en utregningsfeil; da peker meldingen på `Grense(f(x); ∞)`, som klarer
        // parametre. Funksjoner der utregningen lykkes (`a + 1/(x^2 + 1)`) svarer som før.
        Err(CasError::Eval(_)) => {
            let body = crate::function::body(f)?;
            match body.free_symbols().iter().find(|s| *s != var) {
                Some(unknown) => unsupported(msg!("cas.asymptoteParameters", name = unknown)),
                None => find(f, var),
            }
        }
        other => other,
    }
}

fn find(f: &Expr, var: &str) -> Result<Expr> {
    let body = crate::function::body(f)?;
    let (low, high) = given_ends(f, var)?;
    // Uendelig mange poler (`tan`) har ingen liste; en avgrenset definisjonsmengde har bare de i den.
    let range = low.zip(high);
    if has_periodic_poles(body, var) && range.is_none() {
        return unsupported(msg!("cas.asymptotePeriodic"));
    }
    let mut vertical = Vec::new();
    for candidate in candidates(body, var, range)? {
        let at = number(&candidate)?;
        let inside = low.is_none_or(|l| at >= l) && high.is_none_or(|h| at <= h);
        let right = inside && high.is_none_or(|h| at < h);
        let left = inside && low.is_none_or(|l| at > l);
        let sides = [(right, true), (left, false)];
        let mut infinite = false;
        for (wanted, above) in sides {
            if wanted && side_is_infinite(body, var, &candidate, above)? {
                infinite = true;
            }
        }
        if infinite && !vertical.iter().any(|(v, _): &(f64, Expr)| (v - at).abs() <= 1e-12) {
            vertical.push((at, candidate));
        }
    }
    vertical.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut out: Vec<Expr> =
        vertical.into_iter().map(|(_, c)| Expr::equation(Expr::symbol(var), c)).collect();
    let infinity = || Expr::Constant(Constant::Infinity);
    let mut lines: Vec<Expr> = Vec::new();
    let ends = [(low.is_none(), Expr::negate(infinity())), (high.is_none(), infinity())];
    for (open, point) in ends {
        if let Some(line) = open.then(|| line_towards(body, var, &point)).transpose()?.flatten()
            && !lines.iter().any(|l| crate::same_value(l, &line))
        {
            lines.push(line);
        }
    }
    out.extend(lines.into_iter().map(|l| Expr::equation(Expr::symbol("y"), l)));
    Ok(Expr::List(out))
}

/// Endene av den oppgitte definisjonsmengden som tall. `None` på en side som ikke har noen ende.
fn given_ends(f: &Expr, var: &str) -> Result<(Option<f64>, Option<f64>)> {
    let Some(given) = given_domain(f) else { return Ok((None, None)) };
    let Ok(bounds) = domain::bounds(given, var) else {
        return unsupported(msg!("cas.asymptoteDomain"));
    };
    let value = |b: Option<Bound>| b.map(|b| number(&b.value)).transpose();
    Ok((value(bounds.lower)?, value(bounds.upper)?))
}

fn number(e: &Expr) -> Result<f64> {
    match eval_f64(e, &EmptyEnv) {
        Ok(v) if v.is_finite() => Ok(v),
        _ => invalid(msg!("cas.expectedNumber")),
    }
}

fn is_infinite(e: &Expr) -> bool {
    match e {
        Expr::Constant(Constant::Infinity) => true,
        Expr::Unary { op: UnaryOp::Neg, expr } => is_infinite(expr),
        _ => false,
    }
}

fn mentions_call(e: &Expr, var: &str, names: &[&str]) -> bool {
    match e {
        Expr::Call { name, .. } if names.contains(&name.as_str()) && e.mentions(var) => true,
        other => other.children().into_iter().any(|c| mentions_call(c, var, names)),
    }
}

fn has_periodic_poles(e: &Expr, var: &str) -> bool {
    mentions_call(e, var, &PERIODIC_POLES)
}

/// Stedene funksjonen kan ha en loddrett asymptote: nullpunktene til nevnere, til grunntall med
/// negativ eksponent og til argumentet i logaritmer, uten de som er like.
fn candidates(body: &Expr, var: &str, range: Option<(f64, f64)>) -> Result<Vec<Expr>> {
    let mut parts = Vec::new();
    singular_parts(body, var, &mut parts);
    let mut found: Vec<Expr> = Vec::new();
    for part in parts {
        let equations = match crate::roots(&part, var, range) {
            Ok(found) => found,
            // Ingen nullpunkter i det oppgitte intervallet: ingen kandidater fra denne delen.
            Err(CasError::Unsupported(m)) if m.code == "cas.noSolutionInInterval" => continue,
            Err(e) => return Err(e),
        };
        for equation in equations {
            let Expr::Equation { rhs, .. } = equation else { continue };
            let new = match number(&rhs) {
                Ok(v) => !found.iter().any(|f| number(f).is_ok_and(|w| (v - w).abs() <= 1e-12)),
                Err(_) => false,
            };
            if new {
                found.push(*rhs);
            }
        }
    }
    Ok(found)
}

/// Deluttrykkene som er null der funksjonen kan bli uendelig stor.
fn singular_parts(e: &Expr, var: &str, out: &mut Vec<Expr>) {
    let negative = |e: &Expr| match e {
        Expr::Number(n) => n.is_negative(),
        Expr::Unary { op: UnaryOp::Neg, .. } => true,
        _ => false,
    };
    match e {
        Expr::Binary { op: BinaryOp::Div, rhs, .. } if rhs.mentions(var) => {
            out.push((**rhs).clone());
        }
        Expr::Binary { op: BinaryOp::Pow, lhs, rhs } if negative(rhs) && lhs.mentions(var) => {
            out.push((**lhs).clone());
        }
        // `(1 + 1/x)^x` går mot ∞ der grunntallet går mot 0 og eksponenten er negativ (x → −1⁻).
        Expr::Binary { op: BinaryOp::Pow, lhs, rhs } if lhs.mentions(var) && rhs.mentions(var) => {
            out.push((**lhs).clone());
        }
        // Polene til `tan` og `sec` er nullpunktene til `cos`; til `cot` og `csc` til `sin`.
        Expr::Call { name, args } if PERIODIC_POLES.contains(&name.as_str()) => {
            let base = if matches!(name.as_str(), "tan" | "sec") { "cos" } else { "sin" };
            if let Some(argument) = args.first().filter(|a| a.mentions(var)) {
                out.push(Expr::call(base, vec![argument.clone()]));
            }
        }
        Expr::Call { name, args } if matches!(name.as_str(), "ln" | "lg" | "log") => {
            if let Some(argument) = args.last().filter(|a| a.mentions(var)) {
                out.push(argument.clone());
            }
        }
        _ => {}
    }
    for child in e.children() {
        singular_parts(child, var, out);
    }
}

/// Er grensen fra den ene siden mot `point` uendelig? En side funksjonen ikke er definert på,
/// og en grense som ikke finnes (svingninger), er ikke en asymptote.
fn side_is_infinite(body: &Expr, var: &str, point: &Expr, above: bool) -> Result<bool> {
    match crate::limit_side(body, var, point, Some(above)) {
        Ok(value) => Ok(is_infinite(&value)),
        Err(e) if outside_domain(&e) => Ok(false),
        Err(e) => Err(e),
    }
}

/// Grensemotoren sier at funksjonen ikke finnes der (`ln(x)` mot −∞), eller at grensen ikke finnes.
fn outside_domain(error: &CasError) -> bool {
    match error {
        CasError::Undefined | CasError::NoLimit => true,
        CasError::Unsupported(m) => m.code == "cas.limitNoDomain",
        _ => false,
    }
}

/// Høyresiden `y = …` av den vannrette eller skrå asymptoten mot `point` (±∞), om det finnes en.
fn line_towards(body: &Expr, var: &str, point: &Expr) -> Result<Option<Expr>> {
    let limit = |e: &Expr| match crate::limit_side(e, var, point, None) {
        Ok(v) => Ok(Some(v)),
        Err(e) if outside_domain(&e) => Ok(None),
        Err(e) => Err(e),
    };
    let Some(level) = limit(body)? else { return Ok(None) };
    if !is_infinite(&level) {
        return Ok(Some(level));
    }
    let x = Expr::symbol(var);
    let Some(slope) = limit(&Expr::binary(BinaryOp::Div, body.clone(), x.clone()))? else {
        return Ok(None);
    };
    if is_infinite(&slope) || slope == Expr::int(0) {
        return Ok(None);
    }
    let rest = Expr::binary(
        BinaryOp::Sub,
        body.clone(),
        Expr::binary(BinaryOp::Mul, slope.clone(), x.clone()),
    );
    let Some(offset) = limit(&rest)? else { return Ok(None) };
    if is_infinite(&offset) {
        return Ok(None);
    }
    let line = Expr::binary(BinaryOp::Add, Expr::binary(BinaryOp::Mul, slope, x), offset);
    crate::simplify(&line).map(Some)
}
