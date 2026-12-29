//! Punkt er tupler. Vektorer beholder Vektor-kallet rundt koordinatene når vi
//! regner komponentvis. Dermed kan neste operasjon skille punkt fra vektor.

use setika_expr::commands::{self, MeasureOp, Op, SpaceOp, VectorOp};
use setika_expr::msg;
use setika_expr::{BinaryOp, Expr, Message, UnaryOp, is_builtin_function};

use crate::error::{Result, invalid};

/// Skriv om vektorregning på tupler til komponenter, nedenfra og opp. Uttrykk uten vektorregning
/// er uendret.
pub fn lower(expr: &Expr) -> Result<Expr> {
    lower_with_source(expr, expr)
}

/// Behold navnene i feilhint selv når oppslaget har satt inn koordinater.
pub fn lower_with_source(expr: &Expr, source: &Expr) -> Result<Expr> {
    let source = source.assigned_value().unwrap_or(source);
    let mut originals =
        if std::ptr::eq(expr, source) { Vec::new() } else { source.children() }.into_iter();
    let inner = expr
        .try_map_children(|child| lower_with_source(child, originals.next().unwrap_or(child)))
        .map_err(|e| match e {
            crate::CasError::InvalidInput(m) => {
                crate::CasError::InvalidInput(midpoint_hint(source, m))
            }
            e => e,
        })?;
    node(inner, source)
}

pub fn midpoint_hint(source: &Expr, m: Message) -> Message {
    if m.code == "cas.pointSum"
        && let Expr::Binary { op: BinaryOp::Div, lhs, rhs } = source
        && **rhs == Expr::int(2)
        && let Expr::Binary { op: BinaryOp::Add, lhs, rhs } = lhs.as_ref()
        && let (Expr::Symbol(a), Expr::Symbol(b)) = (lhs.as_ref(), rhs.as_ref())
    {
        return msg!("cas.pointMidpoint", lhs = a, rhs = b);
    }
    m
}

/// Er uttrykket `P(a) - Q(b)` med funksjoner eleven har definert?
fn between_function_values(source: &Expr) -> bool {
    let value_of_own = |e: &Expr| {
        matches!(e, Expr::Call { name, .. }
            if !is_builtin_function(name) && commands::named(name).next().is_none())
    };
    matches!(source, Expr::Binary { op: BinaryOp::Sub, lhs, rhs }
        if value_of_own(lhs) && value_of_own(rhs))
}

pub fn point_difference(source: &Expr) -> Message {
    if let Expr::Binary { op: BinaryOp::Sub, lhs, rhs } = source
        && let (Expr::Symbol(a), Expr::Symbol(b)) = (lhs.as_ref(), rhs.as_ref())
    {
        return msg!("cas.pointDifference", lhs = a, rhs = b);
    }
    msg!("cas.pointDifferenceGeneral")
}

pub fn point_operation(source: &Expr, left: bool) -> Message {
    let point = match source {
        Expr::Unary { expr, .. } => expr.as_ref(),
        Expr::Binary { lhs, rhs, .. } => {
            if left {
                lhs.as_ref()
            } else {
                rhs.as_ref()
            }
        }
        _ => source,
    };
    if let Expr::Symbol(name) = point {
        return msg!("cas.pointProduct", name = name);
    }
    msg!("cas.pointOperation")
}

/// Senk argumentene til en kommando, og skriv en likning mellom vektorer som ett likningssystem
/// når kommandoen skal løse den.
pub(crate) fn prepare(solving: bool, args: &[Expr]) -> Result<Vec<Expr>> {
    let mut out = args.iter().map(lower).collect::<Result<Vec<_>>>()?;
    if solving && let Some(first) = out.first_mut() {
        *first = equations(first)?;
    }
    Ok(out)
}

/// Bruk `f` på hver koordinat når uttrykket (eller funksjonsdefinisjonen) er et punkt eller en
/// vektor. `vector` sier hva svaret blir.
pub(crate) fn componentwise(
    parts: Option<&[Expr]>,
    vector: bool,
    f: &dyn Fn(&Expr) -> Result<Expr>,
) -> Option<Result<Expr>> {
    let wrap = if vector { Expr::vector } else { Expr::Tuple };
    parts.map(|p| p.iter().map(f).collect::<Result<_>>().map(wrap))
}

/// `u = v` mellom tupler av samme lengde er én likning per komponent.
fn equations(expr: &Expr) -> Result<Expr> {
    Ok(match expr {
        Expr::Equation { lhs, rhs } => match (operand(lhs), operand(rhs)) {
            (Some(a), Some(b)) => {
                same_length(a, b)?;
                Expr::List(
                    a.iter().zip(b).map(|(x, y)| Expr::equation(x.clone(), y.clone())).collect(),
                )
            }
            _ => expr.clone(),
        },
        Expr::List(items) => {
            let mut out = Vec::with_capacity(items.len());
            for item in items {
                match equations(item)? {
                    Expr::List(parts) if matches!(item, Expr::Equation { .. }) => out.extend(parts),
                    other => out.push(other),
                }
            }
            Expr::List(out)
        }
        other => other.clone(),
    })
}

fn same_length(a: &[Expr], b: &[Expr]) -> Result<()> {
    if a.len() == b.len() { Ok(()) } else { invalid(msg!("cas.vectorDimension")) }
}

/// Et tall, i motsetning til en tuppel, liste, matrise eller likning.
fn is_scalar(e: &Expr) -> bool {
    !matches!(
        e,
        Expr::Tuple(_)
            | Expr::List(_)
            | Expr::Matrix(_)
            | Expr::Text(_)
            | Expr::Equation { .. }
            | Expr::Relation { .. }
            | Expr::Interval { .. }
            | Expr::Assign { .. }
    )
}

pub(crate) fn bin(op: BinaryOp, a: &Expr, b: &Expr) -> Expr {
    Expr::binary(op, a.clone(), b.clone())
}

/// Summen av leddene som et balansert tre.
fn sum(terms: Vec<Expr>) -> Expr {
    let mut terms = terms;
    while terms.len() > 1 {
        let mut next = Vec::with_capacity(terms.len().div_ceil(2));
        let mut rest = terms.into_iter();
        while let Some(a) = rest.next() {
            next.push(match rest.next() {
                Some(b) => Expr::binary(BinaryOp::Add, a, b),
                None => a,
            });
        }
        terms = next;
    }
    terms.pop().unwrap_or_else(|| Expr::int(0))
}

pub(crate) fn dot(a: &[Expr], b: &[Expr]) -> Expr {
    sum(a.iter().zip(b).map(|(x, y)| bin(BinaryOp::Mul, x, y)).collect())
}

pub(crate) fn norm(v: &[Expr]) -> Expr {
    Expr::call("sqrt", vec![dot(v, v)])
}

pub(crate) fn difference(a: &[Expr], b: &[Expr]) -> Vec<Expr> {
    a.iter().zip(b).map(|(x, y)| bin(BinaryOp::Sub, x, y)).collect()
}

/// `a × b` i rommet.
pub(crate) fn cross(a: &[Expr], b: &[Expr]) -> Vec<Expr> {
    let term = |i: usize, j: usize| {
        bin(BinaryOp::Sub, &bin(BinaryOp::Mul, &a[i], &b[j]), &bin(BinaryOp::Mul, &a[j], &b[i]))
    };
    vec![term(1, 2), term(2, 0), term(0, 1)]
}

/// Arealet av en mangekant gitt ved hjørnene (plan eller i rommet): halve lengden av
/// vektorarealet `Σ pᵢ × pᵢ₊₁`.
fn polygon_area(points: &[&[Expr]]) -> Expr {
    let dimension = points[0].len();
    let lift = |p: &[Expr]| -> Vec<Expr> {
        let mut v = p.to_vec();
        v.resize(3, Expr::int(0));
        v
    };
    let mut total: Vec<Vec<Expr>> = vec![Vec::new(); 3];
    for (i, p) in points.iter().enumerate() {
        let q = points[(i + 1) % points.len()];
        for (k, c) in cross(&lift(p), &lift(q)).into_iter().enumerate() {
            total[k].push(c);
        }
    }
    let vector: Vec<Expr> = total.into_iter().map(sum).collect();
    // I planet er bare den siste komponenten med.
    let length =
        if dimension == 2 { Expr::call("abs", vec![vector[2].clone()]) } else { norm(&vector) };
    bin(BinaryOp::Div, &length, &Expr::int(2))
}

fn tuple(e: &Expr) -> Option<&[Expr]> {
    match e {
        Expr::Tuple(v) if v.len() >= 2 => Some(v),
        _ => None,
    }
}

/// Komponentene til et ledd i vektorregning: en tuppel, eller `Vektor((3, 4))`, vektoren fra
/// origo (T2-C-4). Står den alene, beholdes skrivemåten `Vektor(…)`.
fn operand(e: &Expr) -> Option<&[Expr]> {
    match e {
        Expr::Call { name, args } if is_op(name, Op::Vector(VectorOp::Position)) => {
            match args.as_slice() {
                [v] => tuple(v),
                _ => None,
            }
        }
        other => tuple(other),
    }
}

fn node(e: Expr, source: &Expr) -> Result<Expr> {
    let lowered = match &e {
        Expr::Unary { op: UnaryOp::Neg, expr } if matches!(**expr, Expr::List(_)) => {
            let Expr::List(items) = expr.as_ref() else { return Ok(e) };
            let negated: Result<Vec<Expr>> =
                items.iter().map(|x| node(Expr::negate(x.clone()), x)).collect();
            Some(Expr::List(negated?))
        }
        Expr::Unary { op: UnaryOp::Neg, expr } => {
            if tuple(expr).is_some() {
                return invalid(point_operation(source, true));
            }
            expr.vector_items().map(|v| Expr::vector(v.iter().cloned().map(Expr::negate).collect()))
        }
        Expr::Binary { op, lhs, rhs } => match listwise(*op, lhs, rhs)? {
            Some(list) => Some(list),
            None => binary(*op, lhs, rhs, source)?,
        },
        // `gcd` og `lcm` av en liste er av tallene i den, som `min` og `max`: ledd for ledd ville de
        // gitt lista tilbake.
        Expr::Call { name, args }
            if matches!(name.as_str(), "gcd" | "lcm")
                && matches!(args.as_slice(), [Expr::List(items)] if !items.is_empty()) =>
        {
            let [Expr::List(items)] = args.as_slice() else { return Ok(e) };
            Some(Expr::call(name.clone(), items.clone()))
        }
        // En innebygd funksjon av en liste regnes ledd for ledd, som regning med lister:
        // `ln({1, 2})` er `{ln(1), ln(2)}` (E63 (6)).
        Expr::Call { name, args }
            if is_builtin_function(name) && matches!(args.as_slice(), [Expr::List(_)]) =>
        {
            let [Expr::List(items)] = args.as_slice() else { return Ok(e) };
            let each: Result<Vec<Expr>> =
                items.iter().map(|x| node(Expr::call(name.clone(), vec![x.clone()]), x)).collect();
            Some(Expr::List(each?))
        }
        Expr::Call { name, args } => call(name, args)?,
        _ => None,
    };
    Ok(lowered.unwrap_or(e))
}

/// Regning med lister er elementvis: `{1, 2, 3}*10`, `{1, 2} + 5`, `{1, 2}*{3, 4}` og `{1, 2}^2`.
/// Et tall mot en liste gjentas for hvert element; to lister må ha like mange elementer.
fn listwise(op: BinaryOp, lhs: &Expr, rhs: &Expr) -> Result<Option<Expr>> {
    if !matches!(op, BinaryOp::Add | BinaryOp::Sub | BinaryOp::Mul | BinaryOp::Div | BinaryOp::Pow)
    {
        return Ok(None);
    }
    let pair = |x: &Expr, y: &Expr| node(bin(op, x, y), x);
    let items: Vec<Result<Expr>> = match (lhs, rhs) {
        (Expr::List(a), Expr::List(b)) => {
            if a.len() != b.len() {
                return invalid(msg!("cas.listLength"));
            }
            a.iter().zip(b).map(|(x, y)| pair(x, y)).collect()
        }
        (Expr::List(a), other) if is_scalar(other) => a.iter().map(|x| pair(x, other)).collect(),
        (other, Expr::List(b)) if is_scalar(other) => b.iter().map(|y| pair(other, y)).collect(),
        _ => return Ok(None),
    };
    Ok(Some(Expr::List(items.into_iter().collect::<Result<_>>()?)))
}

fn binary(op: BinaryOp, lhs: &Expr, rhs: &Expr, source: &Expr) -> Result<Option<Expr>> {
    if op == BinaryOp::Mul
        && crate::matrix::involves(lhs)
        && let Expr::Call { name, args } = rhs
        && args.len() == 3
        && is_op(name, Op::Space(SpaceOp::Vector))
        && args.iter().all(is_scalar)
    {
        return Ok(Some(bin(op, lhs, &Expr::vector(args.clone()))));
    }
    let left = tuple(lhs).is_some();
    let right = tuple(rhs).is_some();
    if left
        && right
        && op == BinaryOp::Sub
        && let Some((a, b)) = tuple(lhs).zip(tuple(rhs))
    {
        // `P(3) - P(1)` mellom to funksjonsverdier er forflytningen, en vektor (B27). Skrevne og
        // navngitte punkter får fortsatt beskjed om å bruke `Vektor`.
        if !between_function_values(source) {
            return invalid(point_difference(source));
        }
        same_length(a, b)?;
        return Ok(Some(Expr::vector(difference(a, b))));
    }
    if ((left || right) && op == BinaryOp::Mul && !crate::matrix::involves(lhs))
        || (left && matches!(op, BinaryOp::Div | BinaryOp::Pow))
    {
        return invalid(point_operation(source, left));
    }
    if (left && right && op == BinaryOp::Add)
        || (right && op == BinaryOp::Sub && lhs.vector_items().is_some())
    {
        return invalid(msg!("cas.pointSum"));
    }
    // `[1, 2] + 1`. Med et punkt (`P + 1`) står feilen om punktet, og et ukjent navn
    // (`[1, 2] + t`) er ikke kjent som et tall.
    let vector_and_number = |v: &Expr, n: &Expr| {
        v.vector_items().is_some()
            && n.vector_items().is_none()
            && is_scalar(n)
            && n.free_symbols().is_empty()
    };
    if matches!(op, BinaryOp::Add | BinaryOp::Sub)
        && (vector_and_number(lhs, rhs) || vector_and_number(rhs, lhs))
    {
        return invalid(msg!("geo.scalarPlusVector"));
    }
    Ok(match (op, operand(lhs), operand(rhs)) {
        // `×` er bare vektorproduktet av to romvektorer (brukerens valg 2026-12-07): ikke gange,
        // ikke skalarprodukt og ikke definert i planet.
        (BinaryOp::Cross, Some(a), Some(b)) if a.len() == 3 && b.len() == 3 => {
            Some(Expr::vector(cross(a, b)))
        }
        (BinaryOp::Cross, ..) => return invalid(msg!("cas.crossProduct")),
        (BinaryOp::Add | BinaryOp::Sub, Some(a), Some(b)) => {
            same_length(a, b)?;
            let items = a.iter().zip(b).map(|(x, y)| bin(op, x, y)).collect();
            Some(if left || right { Expr::Tuple(items) } else { Expr::vector(items) })
        }
        (BinaryOp::Mul, Some(a), Some(b)) => {
            same_length(a, b)?;
            Some(dot(a, b))
        }
        (BinaryOp::Mul, Some(a), None) if is_scalar(rhs) => {
            Some(Expr::vector(a.iter().map(|x| bin(op, x, rhs)).collect()))
        }
        (BinaryOp::Mul, None, Some(b)) if is_scalar(lhs) && !crate::matrix::involves(lhs) => {
            Some(Expr::vector(b.iter().map(|y| bin(op, lhs, y)).collect()))
        }
        (BinaryOp::Div, Some(a), None) if is_scalar(rhs) => {
            Some(Expr::vector(a.iter().map(|x| bin(op, x, rhs)).collect()))
        }
        // `v²` er `v · v`.
        (BinaryOp::Pow, Some(a), None) if *rhs == Expr::int(2) => Some(dot(a, a)),
        _ => None,
    })
}

fn is_op(name: &str, op: Op) -> bool {
    commands::named(name).any(|c| c.op == op)
}

fn call(name: &str, args: &[Expr]) -> Result<Option<Expr>> {
    // `Vektor(1, 2, 3)`: komponentene står i kallet, som `Vektor((1, 2, 3))` (#8 (d)).
    if is_op(name, Op::Space(SpaceOp::Vector)) && args.len() == 3 && args.iter().all(is_scalar) {
        return Ok(Some(Expr::vector(args.to_vec())));
    }
    let tuples: Option<Vec<&[Expr]>> = args.iter().map(operand).collect();
    // Linjer, plan og kuler skrevet rett ut, og punkter og vektorer blant dem.
    if tuples.is_none()
        && let Some(exact) = crate::space_exact::command(name, args)?
    {
        return Ok(Some(exact));
    }
    let (is_abs, is) = (name == "abs", |op| is_op(name, op));
    Ok(match (tuples.as_deref(), args) {
        (Some([v]), _) if is_abs || is(Op::Measure(MeasureOp::Length)) => Some(norm(v)),
        (Some([a, b]), _) if is(Op::Measure(MeasureOp::Dot)) => {
            same_length(a, b)?;
            Some(dot(a, b))
        }
        (Some([a, b]), _) if is(Op::Measure(MeasureOp::Distance)) => {
            same_length(a, b)?;
            Some(norm(&difference(a, b)))
        }
        // `Punkt(r(3))`: punktet `O + r(3)` (B27).
        (Some([v]), _) if is(Op::Vector(VectorOp::Point)) => Some(Expr::Tuple(v.to_vec())),
        // `Vektor(A, B)`: fra A til B.
        (Some([a, b]), _) if is(Op::Vector(VectorOp::Position)) => {
            same_length(a, b)?;
            Some(Expr::vector(difference(b, a)))
        }
        (Some([v]), _) if is(Op::Vector(VectorOp::Unit)) => {
            let length = norm(v);
            Some(Expr::vector(v.iter().map(|x| bin(BinaryOp::Div, x, &length)).collect()))
        }
        (Some([a, b]), _) if is(Op::Vector(VectorOp::Projection)) => {
            same_length(a, b)?;
            let k = bin(BinaryOp::Div, &dot(a, b), &dot(b, b));
            Some(Expr::vector(b.iter().map(|y| bin(BinaryOp::Mul, &k, y)).collect()))
        }
        // Vinkelen mellom to romvektorer i `[0, π]`; vinkler i planet regner geometrien.
        (Some([a, b]), _) if is(Op::Measure(MeasureOp::Angle)) && a.len() == 3 && b.len() == 3 => {
            let across = norm(&cross(a, b));
            Some(Expr::call("atan2", vec![across, dot(a, b)]))
        }
        // `Areal(Mangekant(A, B, C, …))`.
        (None, [Expr::Call { name: inner, args: corners }])
            if is(Op::Measure(MeasureOp::Area)) && is_op(inner, Op::Space(SpaceOp::Polygon)) =>
        {
            let points: Option<Vec<&[Expr]>> = corners.iter().map(tuple).collect();
            match points {
                Some(p)
                    if p.len() >= 3 && p.iter().all(|q| q.len() == p[0].len() && q.len() <= 3) =>
                {
                    Some(polygon_area(&p))
                }
                _ => None,
            }
        }
        _ => None,
    })
}
