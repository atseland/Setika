//! Den eksakte formen til en linje i rommet: punktet og retningen svaret viser,
//! `(1/3, 0, 0) + t·[-1/3, 1/7, 1]`. Figuren har dem som flyttall. `None` når noe linjen bygger på,
//! ikke har en eksakt form; da står flyttallene med svarrundingen og ≈.

use super::exact_input::exact_input;
use super::measure::{in_written_form, plane_exact_value, plane_function, space_form};
use crate::cas::engine::SymbolicCas;
use setika_expr::BinaryOp::{Add, Div, Mul, Sub};
use setika_expr::commands::{self, Op, SpaceOp};
use setika_expr::{EmptyEnv, Expr, eval_f64};
use setika_geo::{Construction, Definition as Built, GeoObject, GeoValue, ObjectKind, SpaceValue};

type Triple = [Expr; 3];

/// Linjer kan ha retningen fra en annen linje (`Linje(P, l)`); lenger tilbake enn dette letes det
/// ikke.
const DEPTH: usize = 8;

/// Punktet og retningen til linjen `object`, eksakt og lik tallene i figuren.
pub(crate) fn exact_space_line(
    c: &Construction,
    object: &GeoObject,
    cas: &SymbolicCas,
) -> Option<(Expr, Expr)> {
    let GeoValue::Space(SpaceValue::Line(line)) = &object.value else { return None };
    let (point, direction) = parts(c, object, cas, DEPTH)?;
    // Et desimaltall ett sted gir desimaler i hele svaret (D45).
    let form = exact_input(c, &Expr::Tuple(point.into_iter().chain(direction).collect()))?;
    let Expr::Tuple(mut items) = in_written_form(&form, cas.simplify(&form)?)? else { return None };
    let mut direction: Triple = items.split_off(3).try_into().ok()?;
    let in_figure = [line.dir.x, line.dir.y, line.dir.z];
    // Figuren forkorter en retning med hele tall (`[9, -9, 0]` er `[1, -1, 0]`).
    if !same(&direction, in_figure) && in_figure.iter().all(|v| v.fract() == 0.0) {
        let short = in_figure.map(|v| Expr::int(v as i64));
        if !parallel(&direction, &short, cas) {
            return None;
        }
        direction = short;
    }
    (same(&items, [line.point.x, line.point.y, line.point.z]) && same(&direction, in_figure))
        .then(|| (Expr::Tuple(items), Expr::vector(direction.to_vec())))
}

fn parts(
    c: &Construction,
    object: &GeoObject,
    cas: &SymbolicCas,
    depth: usize,
) -> Option<(Triple, Triple)> {
    let depth = depth.checked_sub(1)?;
    let Built::Expression(definition) = &object.definition else { return None };
    let Expr::Call { name, args } = definition.assigned_value().unwrap_or(definition) else {
        return None;
    };
    let [a, b] = args.as_slice() else { return None };
    let is = |op: SpaceOp| commands::named(name).any(|r| r.op == Op::Space(op));
    let tagged = |tag: &str| {
        commands::named(name).any(|r| matches!(r.op, Op::Construction { tag: t, .. } if t == tag))
    };
    if is(SpaceOp::Line) || tagged("LineThrough") {
        let p = point(c, a, cas)?;
        let direction = if let Some(q) = point(c, b, cas) {
            from_to(&p, &q)
        } else if let Some(other) = named(c, b).filter(|o| o.kind == ObjectKind::Line3) {
            parts(c, other, cas, depth)?.1
        } else {
            vector(c, b)?
        };
        return Some((p, direction));
    }
    if is(SpaceOp::Intersect) || tagged("Intersection") {
        return crossing(&plane(c, a)?, &plane(c, b)?);
    }
    // `Normal(P, plan)` og `Vinkelrett(P, plan)`, i begge rekkefølger.
    if is(SpaceOp::Normal) || tagged("Perpendicular") {
        return match point(c, a, cas) {
            Some(p) => Some((p, plane(c, b)?.0)),
            None => Some((point(c, b, cas)?, plane(c, a)?.0)),
        };
    }
    None
}

fn named<'c>(c: &'c Construction, e: &Expr) -> Option<&'c GeoObject> {
    let Expr::Symbol(name) = e else { return None };
    c.get(c.find(name)?)
}

fn point(c: &Construction, e: &Expr, cas: &SymbolicCas) -> Option<Triple> {
    let form = match space_form(c, e, 8) {
        Some(form @ Expr::Tuple(_)) => form,
        _ => plane_exact_value(c, named(c, e)?, cas)?,
    };
    let Expr::Tuple(items) = form else { return None };
    in_space(items)
}

fn vector(c: &Construction, e: &Expr) -> Option<Triple> {
    in_space(super::measure::vector_between(space_form(c, e, 8)?).vector_items()?.to_vec())
}

/// Et punkt eller en vektor i planet ligger i xy-planet.
fn in_space(mut items: Vec<Expr>) -> Option<Triple> {
    if items.len() == 2 {
        items.push(Expr::int(0));
    }
    items.try_into().ok()
}

/// Normalen `n` og tallet `d` i `n·(x, y, z) = d`.
fn plane(c: &Construction, e: &Expr) -> Option<(Triple, Expr)> {
    let (f, normal) = plane_function(&space_form(c, e, 8)?)?;
    let at_origin = super::rewrite(&f, &|node| match node {
        Expr::Symbol(s) => ["x", "y", "z"].contains(&s.as_str()).then(|| Expr::int(0)),
        _ => None,
    });
    Some((normal.try_into().ok()?, Expr::binary(Sub, Expr::int(0), at_origin)))
}

/// Skjæringslinjen mellom to plan, med punktet nærmest origo, som figuren
/// (`setika_space::plane_plane`).
fn crossing((n, d): &(Triple, Expr), (m, e): &(Triple, Expr)) -> Option<(Triple, Triple)> {
    let direction = cross(n, m);
    let length = direction
        .iter()
        .map(|v| Expr::binary(Mul, v.clone(), v.clone()))
        .reduce(|a, b| Expr::binary(Add, a, b))?;
    let (p, q) = (cross(m, &direction), cross(&direction, n));
    let point = [0, 1, 2].map(|i| {
        let sum = Expr::binary(
            Add,
            Expr::binary(Mul, p[i].clone(), d.clone()),
            Expr::binary(Mul, q[i].clone(), e.clone()),
        );
        Expr::binary(Div, sum, length.clone())
    });
    Some((point, direction))
}

fn cross(a: &Triple, b: &Triple) -> Triple {
    [(1, 2), (2, 0), (0, 1)].map(|(i, j)| {
        Expr::binary(
            Sub,
            Expr::binary(Mul, a[i].clone(), b[j].clone()),
            Expr::binary(Mul, a[j].clone(), b[i].clone()),
        )
    })
}

fn from_to(p: &Triple, q: &Triple) -> Triple {
    [0, 1, 2].map(|i| Expr::binary(Sub, q[i].clone(), p[i].clone()))
}

fn parallel(a: &Triple, b: &Triple, cas: &SymbolicCas) -> bool {
    cross(a, b).iter().all(|v| cas.simplify(v).is_some_and(|v| v == Expr::int(0)))
}

/// Er de eksakte tallene tallene i figuren?
fn same(exact: &[Expr], figure: [f64; 3]) -> bool {
    exact
        .iter()
        .zip(figure)
        .all(|(e, x)| eval_f64(e, &EmptyEnv).is_ok_and(|v| (v - x).abs() <= 1e-9 * (1.0 + x.abs())))
}
