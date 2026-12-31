//! Punkter: frie, bundne til en bærer, skjæringer, midtpunkter og punkter på gitt avstand.

use setika_expr::msg;

use super::{curves, finite, need, need_point, need_points, point_of, value_of};
use crate::alongside::Shared;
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

pub(crate) fn intersection(
    state: &State,
    a: ObjectId,
    b: ObjectId,
    index: usize,
) -> Option<GeoValue> {
    let (va, vb) = (value_of(state, a)?, value_of(state, b)?);
    match crate::construction::shared(state, state.get(a).ok()?, state.get(b).ok()?) {
        Some(Shared::Nothing | Shared::Stretch | Shared::Unknown) => return None,
        Some(Shared::Point(end)) => {
            let point = (index == 0).then(|| Point2::new(end.at[0], end.at[1]))?;
            return Some(GeoValue::Point(point));
        }
        None => {}
    }
    let float = curves::intersect(va, vb, index);
    let point = match curves::exact_crossings(state, [a, b]) {
        // Er flyttallet riktig, står det: en vanlig skjæring er den samme som før. Ligger et annet
        // møtepunkt like nær, er det ikke riktig: `y = 1 - 1/10^40` møter enhetssirkelen i to
        // punkter som begge er `(0, 1)` i flyttall (#219).
        Some(exact) => match (exact.get(index).copied().flatten(), float) {
            (Some(p), Some(f)) if p.distance(f) <= 1e-12 * (1.0 + p.norm()) => {
                let others = exact.iter().enumerate().filter(|(i, _)| *i != index);
                let clear = |q: Point2| p.distance(f) <= 1e-3 * p.distance(q);
                if others.filter_map(|(_, q)| *q).all(clear) { f } else { p }
            }
            (p, _) => p?,
        },
        None => float?,
    };
    crate::construction::meets_curve(state, [a, b], point).then_some(GeoValue::Point(point))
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
