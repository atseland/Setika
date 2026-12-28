//! Punkter: frie, bundne til en bærer, skjæringer, midtpunkter og punkter på gitt avstand.

use setika_expr::msg;

use super::{curves, finite, need, need_point, need_points, point_of, value_of};
use crate::construction::{GeoObject, State};
use crate::geom::Point2;
use crate::graph;
use crate::{GeoError, GeoValue, ObjectId, ObjectKind as K};

pub(super) fn free_kind(x: f64, y: f64) -> Result<K, GeoError> {
    finite(&[x, y])?;
    Ok(K::Point)
}

pub(super) fn free(x: f64, y: f64) -> Option<GeoValue> {
    Some(GeoValue::Point(Point2::new(x, y)))
}

pub(super) fn on_object_kind(state: &State, carrier: ObjectId, param: f64) -> Result<K, GeoError> {
    finite(&[param])?;
    let found = need(state, carrier, K::is_path)?;
    // En funksjon eller likning bærer bare punkter når den er en graf `y = f(x)`.
    if found.may_be_graph() && !graph::carries(state.get(carrier)?) {
        return Err(GeoError::WrongType { name: state.get(carrier)?.name.clone(), found });
    }
    Ok(K::Point)
}

pub(super) fn on_object(state: &State, carrier: ObjectId, param: f64) -> Option<GeoValue> {
    Some(GeoValue::Point(curves::point_on(state, carrier, param)?))
}

pub(super) fn on_implicit_kind(
    state: &State,
    carrier: ObjectId,
    x: f64,
    y: f64,
) -> Result<K, GeoError> {
    finite(&[x, y])?;
    need(state, carrier, |k| k == K::Equation)?;
    Ok(K::Point)
}

pub(super) fn on_implicit(state: &State, carrier: ObjectId, x: f64, y: f64) -> Option<GeoValue> {
    Some(GeoValue::Point(graph::implicit_point(state, carrier, Point2::new(x, y))?))
}

pub(super) fn intersection_kind(
    state: &State,
    a: ObjectId,
    b: ObjectId,
    index: usize,
) -> Result<K, GeoError> {
    // Med en graf på den ene siden er det den andre feilen gjelder.
    for id in [a, b] {
        if !graph::meets_graphs(state.get(id)?) {
            need(state, id, K::is_intersectable)?;
        }
    }
    let ka = need(state, a, K::is_intersectable)?;
    let kb = need(state, b, K::is_intersectable)?;
    if index >= curves::intersection_count(ka, kb) {
        return Err(GeoError::InvalidDefinition(msg!("geo.intersectionNumber")));
    }
    Ok(K::Point)
}

pub(super) fn intersection(
    state: &State,
    a: ObjectId,
    b: ObjectId,
    index: usize,
) -> Option<GeoValue> {
    let point = curves::intersect(value_of(state, a)?, value_of(state, b)?, index)?;
    Some(GeoValue::Point(refined(state, [a, b], point).unwrap_or(point)))
}

/// Møtes en linje og et kjeglesnitt i en svært spiss vinkel (nær asymptoten til en hyperbel), er
/// punktet dårlig betinget, og flyttallene er feil i tredje desimal (#7). Da regnes det på nytt fra
/// likningene slik de er skrevet. `None` når flyttallene holder, eller likningene ikke er skrevet.
fn refined(state: &State, [a, b]: [ObjectId; 2], p: Point2) -> Option<Point2> {
    let (conic, line) = match (value_of(state, a)?, value_of(state, b)?) {
        (GeoValue::Conic(c), other) | (other, GeoValue::Conic(c)) => (c, other.as_linear()?),
        _ => return None,
    };
    let normal = crate::conic::gradient(&conic.q, p);
    if normal.dot(line.dir).abs() > 1e-3 * normal.norm() * line.dir.norm() {
        return None;
    }
    let lookup = crate::symbolic::StateLookup(state);
    let equation = |id| {
        let curve = state.get(id).ok()?;
        let written = curve
            .effective_expr()
            .and_then(|e| graph::zero_side(&crate::symbolic::expand(e, &lookup).ok()?));
        written.or_else(|| graph::exact_conic_equation(state, curve))
    };
    let (x, y) = setika_cas::refine_crossing([&equation(a)?, &equation(b)?], (p.x, p.y))?;
    let (moved, scale) = ((x - p.x).hypot(y - p.y), 1.0 + p.norm());
    (1e-12 * scale..=1e-3 * scale).contains(&moved).then(|| Point2::new(x, y))
}

pub(super) fn midpoint_kind(state: &State, a: ObjectId, b: ObjectId) -> Result<K, GeoError> {
    need_points(state, &[a, b])?;
    Ok(K::Point)
}

pub(super) fn midpoint(state: &State, a: ObjectId, b: ObjectId) -> Option<GeoValue> {
    Some(GeoValue::Point(point_of(state, a)?.midpoint(point_of(state, b)?)))
}

pub(super) fn center_kind(state: &State, object: ObjectId) -> Result<K, GeoError> {
    need(state, object, |k| matches!(k, K::Segment | K::Circle | K::Conic | K::Arc | K::Sector))?;
    Ok(K::Point)
}

pub(super) fn center(state: &State, object: ObjectId) -> Option<GeoValue> {
    Some(GeoValue::Point(match value_of(state, object)? {
        GeoValue::Circle { center, .. } => *center,
        GeoValue::Segment { start, end } => start.midpoint(*end),
        GeoValue::Arc(a) => a.center,
        GeoValue::Conic(c) => c.center()?,
        _ => return None,
    }))
}

pub(super) fn at_distance_kind(state: &State, from: ObjectId, angle: f64) -> Result<K, GeoError> {
    finite(&[angle])?;
    need_point(state, from)?;
    Ok(K::Point)
}

/// Punktet i avstanden uttrykket til `object` gir, i retningen `angle` fra `from`.
pub(super) fn at_distance(
    state: &State,
    object: &GeoObject,
    from: ObjectId,
    angle: f64,
) -> Option<GeoValue> {
    let length = super::number_of(state, object)?;
    Some(GeoValue::Point(point_of(state, from)? + Point2::polar(angle) * length))
}
