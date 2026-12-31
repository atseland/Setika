//! Delene av `Kurve` og `Tekst` og enkle spørsmål om formen til et uttrykk (koordinater, område, lineær likning).

use super::{COORDINATES, is_curve, text_command};

use crate::polynomial;
use setika_expr::commands::TextOp;
use setika_expr::{BinaryOp, Expr, UnaryOp};

/// Delene av `Kurve(x(t), y(t), t, fra, til)`.
pub(crate) struct CurveParts<'a> {
    pub x: &'a Expr,
    pub y: &'a Expr,
    pub param: &'a str,
    pub from: &'a Expr,
    pub to: &'a Expr,
}

pub(crate) fn curve_parts(expr: &Expr) -> Option<CurveParts<'_>> {
    let Expr::Call { name, args } = expr else { return None };
    if !is_curve(name) {
        return None;
    }
    match args.as_slice() {
        [x, y, Expr::Symbol(param), from, to] => Some(CurveParts { x, y, param, from, to }),
        _ => None,
    }
}

/// Lengden på parameterintervallet når definisjonsmengden bare har én grense.
const OPEN_SPAN: i64 = 20;

/// Parameterintervallet definisjonsmengden til en kurvefunksjon gir. En grense som mangler,
/// settes [`OPEN_SPAN`] unna den andre. `Ok(None)` uten definisjonsmengde, `Err` når den ikke
/// kan leses som et intervall.
pub(crate) fn domain_range(domain: Option<&Expr>, param: &str) -> Result<Option<[Expr; 2]>, ()> {
    let Some(domain) = domain else { return Ok(None) };
    let bounds = setika_expr::domain::bounds(domain, param).map_err(|_| ())?;
    let offset = |op, from: &Expr| Expr::binary(op, from.clone(), Expr::int(OPEN_SPAN));
    Ok(match (bounds.lower, bounds.upper) {
        (Some(a), Some(b)) => Some([a.value, b.value]),
        (Some(a), None) => Some([a.value.clone(), offset(BinaryOp::Add, &a.value)]),
        (None, Some(b)) => Some([offset(BinaryOp::Sub, &b.value), b.value]),
        (None, None) => None,
    })
}

/// Er nedre og øvre ende av definisjonsmengden til kurvefunksjonen `expr` åpne (`0 < t`)?
/// `Kurve` har alltid lukkede ender.
pub(crate) fn open_ends(expr: &Expr) -> [bool; 2] {
    let bounds =
        expr.curve_function().and_then(|c| setika_expr::domain::bounds(c.domain?, c.param).ok());
    bounds.map_or([false; 2], |b| [b.lower, b.upper].map(|end| end.is_some_and(|e| !e.closed)))
}

/// Hvilke ender av parameterintervallet eleven ikke har skrevet: begge uten definisjonsmengde, den
/// ene for `t > 0`. `Kurve` har alltid begge.
pub(crate) fn free_ends(expr: &Expr) -> [bool; 2] {
    let Some(curve) = expr.curve_function() else { return [false; 2] };
    let Some(domain) = curve.domain else { return [true; 2] };
    setika_expr::domain::bounds(domain, curve.param)
        .map_or([false; 2], |b| [b.lower.is_none(), b.upper.is_none()])
}

/// En kurve i planet gitt ved en parameter: `Kurve(x(t), y(t), t, fra, til)` eller punkt- og
/// vektorfunksjonen `r(t) := …`.
pub(crate) struct PlaneCurve<'a> {
    pub x: &'a Expr,
    pub y: &'a Expr,
    pub param: &'a str,
    /// Parameterintervallet; `None` når ingen grense er skrevet.
    pub range: Option<[Expr; 2]>,
}

pub(crate) fn plane_curve(expr: &Expr) -> Option<PlaneCurve<'_>> {
    if let Some(c) = curve_parts(expr) {
        let range = Some([c.from.clone(), c.to.clone()]);
        return Some(PlaneCurve { x: c.x, y: c.y, param: c.param, range });
    }
    let function = expr.curve_function()?;
    let [x, y] = function.coordinates else { return None };
    let range = domain_range(function.domain, function.param).ok()?;
    Some(PlaneCurve { x, y, param: function.param, range })
}

/// Delene av `Tekst("…", posisjon)` eller `Tekst("…", posisjon, 1)` for LaTeX.
pub(crate) struct TextParts<'a> {
    pub text: &'a str,
    pub at: &'a Expr,
    pub latex: bool,
}

pub(crate) fn text_parts(expr: &Expr) -> Option<TextParts<'_>> {
    let expr = match expr {
        Expr::Assign { params: None, .. } => expr.assigned_value()?,
        other => other,
    };
    let Expr::Call { name, args } = expr else { return None };
    let command = text_command(name)?;
    let (text, at, flag) = match args.as_slice() {
        [Expr::Text(text), at] => (text, at, None),
        [Expr::Text(text), at, Expr::Number(flag)] => (text, at, Some(flag.to_f64())),
        _ => return None,
    };
    let latex = flag.map_or(command == TextOp::Latex, |f| f != 0.0);
    Some(TextParts { text, at, latex })
}

/// Sammenligning eller en logisk sammensetning av sammenligninger.
fn is_condition(expr: &Expr) -> bool {
    matches!(
        expr,
        Expr::Relation { .. }
            | Expr::Binary { op: BinaryOp::And | BinaryOp::Or, .. }
            | Expr::Unary { op: UnaryOp::Not, .. }
    )
}

pub(crate) fn uses_coordinates(expr: &Expr) -> bool {
    let symbols = expr.free_symbols();
    symbols.contains("x") || symbols.contains("y")
}

/// Brukes en av koordinatene `x`, `y` eller `z`?
pub(crate) fn mentions_coordinate(expr: &Expr) -> bool {
    COORDINATES.iter().any(|c| expr.mentions(c))
}

/// Likning eller ulikhet i `x` og `y`.
pub(crate) fn is_region(expr: &Expr) -> bool {
    matches!(expr, Expr::Equation { .. }) || (is_condition(expr) && uses_coordinates(expr))
}

pub(super) fn coordinate_names() -> Vec<String> {
    vec!["x".to_owned(), "y".to_owned()]
}

/// Likningen `y = g(x)` eller `g(x) = y`: høyresiden `g`.
pub(crate) fn explicit_graph(expr: &Expr) -> Option<&Expr> {
    let Expr::Equation { lhs, rhs } = expr else { return None };
    [(lhs, rhs), (rhs, lhs)].into_iter().find_map(|(side, other)| match &**side {
        Expr::Symbol(s) if s == "y" && !other.free_symbols().contains("y") => Some(&**other),
        _ => None,
    })
}

/// Er likningen en rett linje, uansett hvilke verdier parametrene får?
pub(crate) fn is_linear_equation(expr: &Expr) -> bool {
    let Expr::Equation { lhs, rhs } = expr else { return false };
    polynomial::is_linear(lhs, rhs, &polynomial::LINE)
}
