//! Periodiske løsninger og vinkler: «x = 30° + k·360° (k ∈ ℤ)».
//!
//! Løsningene beholdes som vanlige uttrykk, så de kan leses tilbake og regnes videre med. To
//! merker i [`condition::WHEN`] sier hvordan de skal vises: `Heltall(k)` at `k` er et vilkårlig
//! helt tall, og `Grader()` at tallene er vinkler målt i grader.

use std::collections::BTreeSet;

use setika_expr::{BinaryOp, Expr, Piece, UnaryOp, to_latex, to_text};

use crate::calculus;
use crate::condition::WHEN;
use crate::convert;
use crate::error::Result;
use crate::funcs::{self, TRIG};
use crate::node::{self, Node};
use crate::placeholder;
use crate::simplify::{expand, simplify};
use crate::solve::{self, Solution};

/// Merket for en heltallsparameter.
pub(crate) const INTEGER: &str = "Heltall";
/// Merket for vinkler i grader.
pub(crate) const DEGREES: &str = "Grader";

pub(crate) const PERIODIC_NAMES: [&str; 8] = ["k", "n", "m", "j", "h", "p", "q", "r"];
const INVERSE: [&str; 5] = ["asin", "acos", "atan", "acot", "atan2"];

/// Merk løsningene med en heltallsparameter, og kall den `k` når navnet er ledig.
pub(crate) fn mark_periodic(solutions: &mut [Solution], question: &Expr, vars: &[String]) {
    let mut known: BTreeSet<String> = question.free_symbols();
    known.extend(vars.iter().cloned());
    let Some(name) = PERIODIC_NAMES.iter().find(|n| !known.contains(**n)) else { return };
    for s in solutions {
        let Solution::Values { values, conditions, .. } = s else { continue };
        let new: BTreeSet<String> = values
            .iter()
            .flat_map(|(_, e)| e.free_symbols())
            .filter(|s| !known.contains(s))
            .collect();
        let mut new = new.into_iter();
        let (Some(old), None) = (new.next(), new.next()) else { continue };
        if !solve::PARAMETER_NAMES.contains(&old.as_str()) && !old.starts_with("n_") {
            continue;
        }
        for (_, e) in values.iter_mut() {
            let named = convert::rename(e, &old, &Expr::symbol(*name));
            *e = offset_and_period(&named, name).unwrap_or(named);
        }
        for c in conditions.iter_mut() {
            *c = convert::rename(c, &old, &Expr::symbol(*name));
        }
        conditions.push(Expr::call(INTEGER, vec![Expr::symbol(*name)]));
    }
}

/// En periodisk verdi på felles brøkstrek delt i startverdien og perioden: `(12πk + 6·asin(1/3))/π`
/// er `6·asin(1/3)/π + 12k`. Uten det kan verken perioden eller et desimalsvar leses. `None` når
/// verdien alt er delt, eller ikke er lineær i `k`.
fn offset_and_period(value: &Expr, k: &str) -> Option<Expr> {
    if !value.free_symbols().contains(k) || periodic_parts(value, k).is_some() {
        return None;
    }
    let whole = convert::from_expr(value).ok()?;
    let period = simplify(&calculus::differentiate(&whole, k).ok()?).ok()?;
    let offset = expand(&simplify(&whole.subs(k, &node::n(0))).ok()?).ok()?;
    if period.depends_on(k) || period.is_zero() || offset == Node::Undefined {
        return None;
    }
    let step = Expr::binary(BinaryOp::Mul, convert::to_expr(&period).ok()?, Expr::symbol(k));
    Some(match offset.is_zero() {
        true => step,
        false => Expr::binary(BinaryOp::Add, convert::to_expr(&offset).ok()?, step),
    })
}

/// Et svar med periodiske løsninger der hver verdi står som startverdi og periode, som i [`Løs`].
/// En forenkling av svaret (`$1`, gradformen) setter dem gjerne på felles brøkstrek igjen.
///
/// [`Løs`]: mark_periodic
pub fn with_periods_apart(answer: &Expr) -> Expr {
    let split = |e: &Expr, k: &str| Ok(offset_and_period(e, k).unwrap_or_else(|| e.clone()));
    match periodic_values(answer, &split) {
        Some(Ok(apart)) => apart,
        _ if matches!(answer, Expr::List(_)) => answer.map_children(with_periods_apart),
        _ => answer.clone(),
    }
}

/// Én periodisk løsning (`Når(x = v, k ∈ ℤ)`) med `each` brukt på hver verdi som avhenger av `k`,
/// også i et punkt. `None` når uttrykket ikke er en periodisk løsning.
fn periodic_values(
    solution: &Expr,
    each: &dyn Fn(&Expr, &str) -> Result<Expr>,
) -> Option<Result<Expr>> {
    fn inside(e: &Expr, k: &str, each: &dyn Fn(&Expr, &str) -> Result<Expr>) -> Result<Expr> {
        match e {
            Expr::Equation { lhs, rhs } => {
                Ok(Expr::equation((**lhs).clone(), inside(rhs, k, each)?))
            }
            Expr::Tuple(_) => e.try_map_children(|c| inside(c, k, each)),
            _ => each(e, k),
        }
    }
    let Expr::Call { name, args } = solution else { return None };
    let (base, conditions) = args.split_first().filter(|_| name == WHEN)?;
    let k = parameter(conditions)?;
    Some(inside(base, k, each).map(|base| {
        let args = std::iter::once(base).chain(conditions.iter().cloned()).collect();
        Expr::call(name.clone(), args)
    }))
}

/// En periodisk løsning skrevet med desimaler: startverdien og perioden regnes ut hver for seg med
/// `decimal`, som to hele verdier. Avrundet ledd for ledd ble perioden `π/15` til `0.067·π`.
/// `None` når uttrykket ikke er en periodisk løsning.
pub(crate) fn periodic_decimal(
    solution: &Expr,
    decimal: &dyn Fn(&Expr) -> Result<Expr>,
) -> Option<Result<Expr>> {
    periodic_values(solution, &|e, k| {
        let Some((offsets, period)) = periodic_parts(e, k) else { return decimal(e) };
        let step = Expr::binary(BinaryOp::Mul, decimal(&period)?, Expr::symbol(k));
        Ok(match signed_sum(&offsets) {
            Some(offset) => Expr::binary(BinaryOp::Add, decimal(&offset)?, step),
            None => step,
        })
    })
}

/// Leddene fra [`signed_terms`] satt sammen igjen. `None` uten ledd.
pub(crate) fn signed_sum<'a>(terms: impl IntoIterator<Item = &'a (bool, Expr)>) -> Option<Expr> {
    terms.into_iter().fold(None, |sum, (negative, term)| {
        Some(match (sum, negative) {
            (None, false) => term.clone(),
            (None, true) => Expr::negate(term.clone()),
            (Some(s), false) => Expr::binary(BinaryOp::Add, s, term.clone()),
            (Some(s), true) => Expr::binary(BinaryOp::Sub, s, term.clone()),
        })
    })
}

/// Sier betingelsen at en parameter er et heltall (`k ∈ ℤ`)?
pub fn is_integer_mark(e: &Expr) -> bool {
    matches!(e, Expr::Call { name, .. } if name == INTEGER)
}

/// Er betingelsen et merke og ikke en ulikhet?
pub(crate) fn is_marker(e: &Expr) -> bool {
    matches!(e, Expr::Call { name, .. } if name == INTEGER || name == DEGREES)
}

pub(crate) fn parameter(conditions: &[Expr]) -> Option<&str> {
    conditions.iter().find_map(|c| match c {
        Expr::Call { name, args } if name == INTEGER => match args.as_slice() {
            [Expr::Symbol(s)] => Some(s.as_str()),
            _ => None,
        },
        _ => None,
    })
}

fn has_call(e: &Expr, names: &[&str]) -> bool {
    matches!(e, Expr::Call { name, .. } if names.contains(&name.as_str()))
        || e.children().into_iter().any(|c| has_call(c, names))
}

// Gradmodus.

fn without_degrees(e: &Expr) -> Expr {
    match e {
        Expr::Unary { op: UnaryOp::Degree, expr } => without_degrees(expr),
        other => other.map_children(without_degrees),
    }
}

/// Står `var` bare inne i trigonometriske funksjoner, med argumenter `a·var + b` der `a` er et
/// brøktall? Da er den ukjente selv en vinkel.
fn only_angle(e: &Expr, var: &str) -> bool {
    match e {
        Expr::Symbol(s) => s != var,
        Expr::Call { name, args } if funcs::is_trig(name) && args.len() == 1 => {
            let argument = without_degrees(&args[0]);
            if !argument.free_symbols().contains(var) {
                return true;
            }
            convert::from_expr(&argument)
                .and_then(|n| calculus::differentiate(&n, var))
                .and_then(|d| simplify(&d))
                .is_ok_and(|d| d.as_num().is_some())
        }
        other => other.children().into_iter().all(|c| only_angle(c, var)),
    }
}

/// Verdien slik den leses i gradmodus. Motoren regner med radianer, så en vinkel i grader som
/// inneholder `asin(c)` står som `180·asin(c)/π`; i gradmodus er det `asin(c)`. Og `sin(π/9)` er
/// `sin(20)`.
fn degree_value(e: &Expr) -> Option<Expr> {
    if !has_call(e, &TRIG) && !has_call(e, &INVERSE) {
        return Some(e.clone());
    }
    convert::to_expr(&degree_node(&convert::from_expr(e).ok()?)?).ok()
}

fn degree_node(n: &Node) -> Option<Node> {
    let mut found: Vec<Node> = Vec::new();
    collect_angle_functions(n, &mut found);
    let held = |i| node::sym(&placeholder::inverse(i));
    let mut bare = n.clone();
    for (i, f) in found.iter().enumerate() {
        let value = match f {
            Node::Func(name, _) if INVERSE.contains(&name.as_str()) => {
                node::mul(vec![node::ratio(1, 180), node::pi(), held(i)])
            }
            _ => held(i),
        };
        bare = bare.replace(f, &value);
    }
    let mut read = simplify(&bare).ok()?;
    for (i, f) in found.iter().enumerate() {
        read = read.replace(&held(i), &degree_function(f)?);
    }
    Some(read)
}

/// `asin(c)` og `sin(v)` slik de leses i gradmodus: argumentet til `sin` er en vinkel.
fn degree_function(f: &Node) -> Option<Node> {
    let Node::Func(name, args) = f else { return None };
    let angle = TRIG.contains(&name.as_str());
    let args = args
        .iter()
        .map(|a| match angle {
            true => degree_node(&node::mul(vec![
                a.clone(),
                node::ratio(180, 1),
                node::pow(node::pi(), node::ratio(-1, 1)),
            ])),
            false => degree_node(a),
        })
        .collect::<Option<Vec<_>>>()?;
    Some(Node::Func(name.clone(), args))
}

/// De ytterste vinkelfunksjonene i `n`.
fn collect_angle_functions(n: &Node, out: &mut Vec<Node>) {
    if let Node::Func(name, _) = n
        && (INVERSE.contains(&name.as_str()) || TRIG.contains(&name.as_str()))
    {
        if !out.contains(n) {
            out.push(n.clone());
        }
        return;
    }
    for c in n.children() {
        collect_angle_functions(c, out);
    }
}

/// Én løsning merket som vinkel i grader, eller `None` når den ikke er det.
fn degree_item(item: &Expr, angle: bool) -> Option<Expr> {
    let (base, conditions): (&Expr, Vec<Expr>) = match item {
        Expr::Call { name, args } if name == WHEN => (args.first()?, args[1..].to_vec()),
        other => (other, Vec::new()),
    };
    let periodic = parameter(&conditions);
    let base = match base {
        Expr::Equation { lhs, rhs } => {
            let value = degree_value(rhs)?;
            let value = periodic.and_then(|k| offset_and_period(&value, k)).unwrap_or(value);
            let marked = match periodic {
                // Perioden må være et brøktall; ellers er ikke den ukjente et gradtall.
                Some(k) => {
                    let (_, period) = periodic_parts(&value, k)?;
                    value.free_symbols().len() == 1
                        && convert::from_expr(&period).ok()?.as_num().is_some()
                }
                None => angle && value.free_symbols().is_empty(),
            };
            if !marked {
                return None;
            }
            Expr::equation((**lhs).clone(), value)
        }
        Expr::Relation { op, lhs, rhs } if angle => {
            Expr::relation(*op, degree_value(lhs)?, degree_value(rhs)?)
        }
        Expr::Binary { op: BinaryOp::And, lhs, rhs } if angle => {
            let side = |e: &Expr| match e {
                Expr::Relation { op, lhs, rhs } => {
                    Some(Expr::relation(*op, degree_value(lhs)?, degree_value(rhs)?))
                }
                _ => None,
            };
            Expr::binary(BinaryOp::And, side(lhs)?, side(rhs)?)
        }
        _ => return None,
    };
    let mut args = vec![base];
    args.extend(conditions);
    args.push(Expr::call(DEGREES, Vec::new()));
    Some(Expr::call(WHEN, args))
}

/// Svaret på en likning i gradmodus, merket så det vises med gradtegn. `question` er kommandoen
/// slik den ble stilt, `answer` motorens svar på radianform. `None` når svaret ikke er vinkler;
/// da skal det behandles som andre svar.
pub fn degree_solutions(question: &Expr, answer: &Expr) -> Option<Expr> {
    let question = question.assigned_value().unwrap_or(question);
    let Expr::Call { name, args } = question else { return None };
    if !matches!(name.to_lowercase().as_str(), "løs" | "los" | "solve" | "nløs" | "nlos" | "nsolve")
    {
        return None;
    }
    let (main, options) = Expr::call_groups("", args);
    let first = main.first()?;
    let var = match options {
        Some([Expr::Symbol(s)]) => s.clone(),
        _ => solve::default_variable(&first.free_symbols()).ok()?,
    };
    // `Løs({sin(x) = 1/2, 0 <= x <= 180}; x)`: grensene i lista sier ikke om x er en vinkel;
    // likningene gjør det (L2-G-4).
    let equations: Vec<&Expr> = match first {
        Expr::List(items) => items
            .iter()
            .filter(|i| {
                !matches!(i, Expr::Relation { .. } | Expr::Binary { op: BinaryOp::And, .. })
            })
            .collect(),
        other => vec![other],
    };
    let angle = !equations.is_empty()
        && equations.iter().all(|e| has_call(e, &TRIG) && only_angle(e, &var));
    let list = |v: &Expr| match v {
        Expr::List(items) if !items.is_empty() => {
            items.iter().map(|i| degree_item(i, angle)).collect::<Option<_>>().map(Expr::List)
        }
        _ => None,
    };
    match answer {
        Expr::Assign { name, params, pieces } => Some(Expr::Assign {
            name: name.clone(),
            params: params.clone(),
            pieces: pieces
                .iter()
                .map(|p| Some(Piece::new(list(&p.value)?, p.condition.clone())))
                .collect::<Option<_>>()?,
        }),
        other => list(other),
    }
}

/// Løsningen i en gren fra [`degree_solutions`] (`x = asin(2/3)` i `Når(x = asin(2/3), Grader())`)
/// når gradmerket er den eneste betingelsen.
pub fn degree_marked(e: &Expr) -> Option<&Expr> {
    match e {
        Expr::Call { name, args } if name == WHEN => match args.as_slice() {
            [value, Expr::Call { name, args }] if name == DEGREES && args.is_empty() => Some(value),
            _ => None,
        },
        _ => None,
    }
}

/// Et tallsvar i gradmodus merket som vinkel, så det vises med gradtegn: `30°` (E146, D360).
/// Ledd med `asin` o.l. er alt vinkler og står uten gradtegn, som i løsningene.
pub fn degree_mark(value: Expr) -> Expr {
    Expr::call(WHEN, vec![value, Expr::call(DEGREES, Vec::new())])
}

// Visning.

/// Leddene i en sum med fortegn.
pub fn signed_terms(e: &Expr) -> Vec<(bool, Expr)> {
    fn walk(e: &Expr, negative: bool, out: &mut Vec<(bool, Expr)>) {
        match e {
            Expr::Binary { op: BinaryOp::Add, lhs, rhs } => {
                walk(lhs, negative, out);
                walk(rhs, negative, out);
            }
            Expr::Binary { op: BinaryOp::Sub, lhs, rhs } => {
                walk(lhs, negative, out);
                walk(rhs, !negative, out);
            }
            Expr::Unary { op: UnaryOp::Neg, expr } => walk(expr, !negative, out),
            other => out.push((negative, other.clone())),
        }
    }
    let mut out = Vec::new();
    walk(e, false, &mut out);
    out
}

/// `c` når `e` er `c·k` (`None` inni: faktoren er 1).
fn coefficient(e: &Expr, k: &str) -> Option<Option<Expr>> {
    let free = |x: &Expr| !x.free_symbols().contains(k);
    match e {
        Expr::Symbol(s) if s == k => Some(None),
        Expr::Binary { op: BinaryOp::Mul, lhs, rhs } if free(lhs) => {
            Some(Some(match coefficient(rhs, k)? {
                None => (**lhs).clone(),
                Some(c) => Expr::binary(BinaryOp::Mul, (**lhs).clone(), c),
            }))
        }
        Expr::Binary { op: BinaryOp::Mul, lhs, rhs } if free(rhs) => {
            Some(Some(match coefficient(lhs, k)? {
                None => (**rhs).clone(),
                Some(c) => Expr::binary(BinaryOp::Mul, c, (**rhs).clone()),
            }))
        }
        Expr::Binary { op: BinaryOp::Div, lhs, rhs } if free(rhs) => {
            let c = coefficient(lhs, k)?.unwrap_or_else(|| Expr::int(1));
            Some(Some(Expr::binary(BinaryOp::Div, c, (**rhs).clone())))
        }
        _ => None,
    }
}

/// Deler en periodisk verdi i leddene uten parameteren og perioden (positiv skrivemåte; `k`
/// løper over alle hele tall, så fortegnet har ingen betydning).
pub fn periodic_parts(value: &Expr, k: &str) -> Option<(Vec<(bool, Expr)>, Expr)> {
    let mut offsets = Vec::new();
    let mut period = None;
    for (negative, term) in signed_terms(value) {
        if term.free_symbols().contains(k) {
            if period.is_some() {
                return None;
            }
            let mut c = coefficient(&term, k)?.unwrap_or_else(|| Expr::int(1));
            while let Expr::Unary { op: UnaryOp::Neg, expr } = c {
                c = *expr;
            }
            period = Some(c);
        } else {
            offsets.push((negative, term));
        }
    }
    Some((offsets, period?))
}

fn atom(e: &Expr) -> bool {
    matches!(e, Expr::Number(_) | Expr::Symbol(_) | Expr::Constant(_) | Expr::Call { .. })
}

fn plain(e: &Expr, latex: bool) -> String {
    if latex { to_latex(e) } else { to_text(e) }
}

/// Et ledd som vinkel. Et ledd med `asin` o.l. er allerede en vinkel og får ikke gradtegn.
fn angle_term(e: &Expr, degrees: bool, latex: bool) -> String {
    let written = plain(e, latex);
    let wrapped = || match (atom(e), latex) {
        (true, _) => written.clone(),
        (false, true) => setika_expr::fenced("(", ")", &written),
        (false, false) => format!("({written})"),
    };
    if !degrees || has_call(e, &INVERSE) {
        return match e {
            Expr::Binary { op: BinaryOp::Add | BinaryOp::Sub, .. } => wrapped(),
            _ => written,
        };
    }
    let inner = if atom(e) { written.clone() } else { wrapped() };
    if latex { format!(r"{inner}^{{\circ}}") } else { format!("{inner}°") }
}

fn sum(terms: &[(bool, Expr)], degrees: bool, latex: bool) -> String {
    let mut out = String::new();
    for (i, (negative, t)) in terms.iter().enumerate() {
        match (i, negative) {
            (0, true) => out.push('-'),
            (0, false) => {}
            (_, true) => out.push_str(" - "),
            (_, false) => out.push_str(" + "),
        }
        out.push_str(&angle_term(t, degrees, latex));
    }
    out
}

/// Perioden i radianer skrevet kort: `2π`, `π/2`.
fn period(e: &Expr, degrees: bool, latex: bool) -> String {
    if !degrees
        && let Some(r) = convert::from_expr(e)
            .ok()
            .and_then(|n| simplify(&n).ok())
            .and_then(|n| node::pi_multiple(&n))
    {
        let one = num_bigint::BigInt::from(1);
        let top = if *r.numer() == one { String::new() } else { r.numer().to_string() };
        let pi = if latex { format!(r"{top}\pi") } else { format!("{top}π") };
        return match (*r.denom() == one, latex) {
            (true, _) => pi,
            (false, true) => format!(r"\frac{{{pi}}}{{{}}}", r.denom()),
            (false, false) => format!("{pi}/{}", r.denom()),
        };
    }
    angle_term(e, degrees, latex)
}

fn value(e: &Expr, k: Option<&str>, degrees: bool, latex: bool) -> String {
    // Et punkt `(π/2 + k·2π, 1)`: hver koordinat skrives for seg.
    if let Expr::Tuple(items) = e
        && k.is_some()
    {
        let parts: Vec<String> = items.iter().map(|i| value(i, k, degrees, latex)).collect();
        return if latex {
            setika_expr::fenced("(", ")", &parts.join(", "))
        } else {
            format!("({})", parts.join(", "))
        };
    }
    if let Some(k) = k
        && let Some((offsets, p)) = periodic_parts(e, k)
    {
        let times = if latex { r" \cdot " } else { "·" };
        // Perioden 1 (`sin(πx) = 0` gir `x = k`) skrives uten `·1`.
        let step = if p == Expr::int(1) && !degrees {
            k.to_owned()
        } else {
            format!("{k}{times}{}", period(&p, degrees, latex))
        };
        return if offsets.is_empty() {
            step
        } else {
            format!("{} + {step}", sum(&offsets, degrees, latex))
        };
    }
    if degrees { sum(&signed_terms(e), true, latex) } else { plain(e, latex) }
}

fn relation_symbol(op: setika_expr::RelOp, latex: bool) -> &'static str {
    let (text, tex) = crate::condition::symbol_for(op);
    if latex { tex } else { text }
}

fn line(base: &Expr, k: Option<&str>, degrees: bool, latex: bool) -> String {
    let side = |e: &Expr| match e {
        Expr::Symbol(_) => plain(e, latex),
        other => value(other, k, degrees, latex),
    };
    match base {
        Expr::Equation { lhs, rhs } => {
            format!("{} = {}", plain(lhs, latex), value(rhs, k, degrees, latex))
        }
        Expr::Relation { op, lhs, rhs } => {
            format!("{} {} {}", side(lhs), relation_symbol(*op, latex), side(rhs))
        }
        Expr::Binary { op: BinaryOp::And, lhs, rhs } => match (&**lhs, &**rhs) {
            (
                Expr::Relation { op: a, lhs: low, rhs: x },
                Expr::Relation { op: b, lhs: y, rhs: high },
            ) if x == y => format!(
                "{} {} {} {} {}",
                side(low),
                relation_symbol(*a, latex),
                side(x),
                relation_symbol(*b, latex),
                side(high)
            ),
            _ => plain(base, latex),
        },
        Expr::List(items) => {
            let items: Vec<String> = items.iter().map(|i| line(i, k, degrees, latex)).collect();
            if latex {
                setika_expr::fenced(r"\{", r"\}", &items.join(", "))
            } else {
                format!("{{{}}}", items.join(", "))
            }
        }
        other => value(other, k, degrees, latex),
    }
}

/// Visningen av en merket løsning uten heltallsmerket til slutt: teksten og parameteren.
pub(crate) fn marked<'a>(
    base: &'a Expr,
    conditions: &'a [Expr],
    latex: bool,
) -> (String, Option<&'a str>) {
    let k = parameter(conditions);
    let degrees =
        conditions.iter().any(|c| matches!(c, Expr::Call { name, .. } if name == DEGREES));
    (line(base, k, degrees, latex), k)
}

/// «(k ∈ ℤ)» etter svaret, med grenser på `k` i samme parentes: «(k ∈ ℤ, k ≥ 0)».
pub(crate) fn integer_note(k: &str, limits: &[String], latex: bool) -> String {
    let more: String = limits.iter().map(|l| format!(", {l}")).collect();
    if latex {
        format!(
            r" \quad {}",
            setika_expr::fenced("(", ")", &format!(r"{k} \in \mathbb{{Z}}{more}"))
        )
    } else {
        format!(" ({k} ∈ ℤ{more})")
    }
}
