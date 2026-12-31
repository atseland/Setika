//! Punktene på grafer: nullpunkter, ekstremalpunkter, skjæring med y-aksen og med andre kurver.

use setika_expr::msg;

use super::need;
use crate::construction::State;
use crate::graph;
use crate::{GeoError, GeoValue, ObjectId, ObjectKind as K};

fn need_graph(state: &State, id: ObjectId) -> Result<(), GeoError> {
    let o = state.get(id)?;
    if graph::is_graph(o) {
        Ok(())
    } else {
        Err(GeoError::WrongType { name: o.name.clone(), found: o.kind })
    }
}

/// Hele tallinja, eller et valgt, endelig intervall.
fn interval(from: f64, to: f64) -> Result<(), GeoError> {
    if crate::search::is_whole(from, to) || from.is_finite() && to.is_finite() && from < to {
        Ok(())
    } else {
        Err(GeoError::InvalidDefinition(msg!("geo.intervalOrder")))
    }
}

pub(super) fn searched_kind(
    state: &State,
    object: ObjectId,
    from: f64,
    to: f64,
) -> Result<K, GeoError> {
    need_graph(state, object)?;
    interval(from, to)?;
    Ok(K::Point)
}

pub(super) fn y_intercept_kind(state: &State, object: ObjectId) -> Result<K, GeoError> {
    need_graph(state, object)?;
    Ok(K::Point)
}

pub(super) fn intersection_kind(
    state: &State,
    a: ObjectId,
    b: ObjectId,
    from: f64,
    to: f64,
) -> Result<K, GeoError> {
    let (first, second) = (state.get(a)?, state.get(b)?);
    if !graph::is_implicit(second) || !graph::can_meet(first, second) {
        need_graph(state, a)?;
        if !graph::is_graph(second) {
            need(state, b, K::is_intersectable)?;
        }
    }
    interval(from, to)?;
    Ok(K::Point)
}

pub(super) fn root(
    state: &State,
    object: ObjectId,
    index: usize,
    from: f64,
    to: f64,
) -> Option<GeoValue> {
    Some(GeoValue::Point(*graph::root_points(state, object, from, to).get(index)?))
}

pub(super) fn extremum(
    state: &State,
    object: ObjectId,
    turn: crate::Turn,
    index: usize,
    from: f64,
    to: f64,
) -> Option<GeoValue> {
    Some(GeoValue::Point(*graph::extremum_points(state, object, turn, from, to).get(index)?))
}

pub(super) fn y_intercept(state: &State, object: ObjectId) -> Option<GeoValue> {
    Some(GeoValue::Point(graph::y_intercept(state, object)?))
}

pub(super) fn intersection(
    state: &State,
    [a, b]: [ObjectId; 2],
    index: usize,
    from: f64,
    to: f64,
) -> Option<GeoValue> {
    Some(GeoValue::Point(*graph::intersections(state, a, b, from, to).get(index)?))
}
