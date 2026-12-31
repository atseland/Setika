//! Rette kurver: linjer, linjestykker, stråler, vektorer, normaler, halveringslinjer og tangenter.

use setika_expr::msg;

use super::{linear_of, measure, need, need_point, need_points, point_of, value_of};
use crate::construction::State;
use crate::geom::{self, Linear, Point2};
use crate::{GeoError, GeoValue, Line, ObjectId, ObjectKind as K};

fn value(l: Option<Line>) -> Option<GeoValue> {
    l.map(GeoValue::Line)
}

/// Kurvene gjennom eller mellom to punkter: linje, linjestykke, stråle, vektor og midtnormal.
pub(super) fn between_kind(
    state: &State,
    a: ObjectId,
    b: ObjectId,
    kind: K,
) -> Result<K, GeoError> {
    need_points(state, &[a, b])?;
    Ok(kind)
}

pub(super) fn through(state: &State, a: ObjectId, b: ObjectId) -> Option<GeoValue> {
    value(Line::through(point_of(state, a)?, point_of(state, b)?))
}

pub(super) fn segment(state: &State, a: ObjectId, b: ObjectId) -> Option<GeoValue> {
    Some(GeoValue::Segment { start: point_of(state, a)?, end: point_of(state, b)? })
}

pub(super) fn ray(state: &State, start: ObjectId, through: ObjectId) -> Option<GeoValue> {
    let (s, t) = (point_of(state, start)?, point_of(state, through)?);
    if s.coincides(t) {
        return None;
    }
    Some(GeoValue::Ray { origin: s, dir: t - s })
}

pub(super) fn vector(state: &State, from: ObjectId, to: ObjectId) -> Option<GeoValue> {
    Some(GeoValue::Vector { start: point_of(state, from)?, end: point_of(state, to)? })
}

fn bisector(a: Point2, b: Point2) -> Option<Line> {
    if a.coincides(b) {
        return None;
    }
    Line::new(a.midpoint(b), (b - a).perp())
}

pub(super) fn perpendicular_bisector(state: &State, a: ObjectId, b: ObjectId) -> Option<GeoValue> {
    value(bisector(point_of(state, a)?, point_of(state, b)?))
}

pub(super) fn segment_bisector_kind(state: &State, segment: ObjectId) -> Result<K, GeoError> {
    need(state, segment, |k| matches!(k, K::Segment | K::Vector))?;
    Ok(K::Line)
}

pub(super) fn segment_bisector(state: &State, segment: ObjectId) -> Option<GeoValue> {
    let s = linear_of(state, segment)?;
    value(bisector(s.at(0.0), s.at(1.0)))
}

/// Parallellen og normalen gjennom et punkt.
pub(super) fn beside_kind(state: &State, line: ObjectId, point: ObjectId) -> Result<K, GeoError> {
    need(state, line, K::has_direction)?;
    need_point(state, point)?;
    Ok(K::Line)
}

pub(super) fn parallel(state: &State, line: ObjectId, point: ObjectId) -> Option<GeoValue> {
    value(Line::new(point_of(state, point)?, linear_of(state, line)?.dir.unit()?))
}

pub(super) fn perpendicular(state: &State, line: ObjectId, point: ObjectId) -> Option<GeoValue> {
    value(Line::new(point_of(state, point)?, linear_of(state, line)?.dir.unit()?.perp()))
}

pub(super) fn angle_bisector_kind(state: &State, corners: [ObjectId; 3]) -> Result<K, GeoError> {
    need_points(state, &corners)?;
    Ok(K::Line)
}

pub(super) fn angle_bisector(state: &State, [a, vertex, c]: [ObjectId; 3]) -> Option<GeoValue> {
    let v = point_of(state, vertex)?;
    let angle = measure::angle(point_of(state, a)?, v, point_of(state, c)?)?;
    let start = angle.arc?.start;
    value(Line::new(v, Point2::polar(start + angle.radians / 2.0)))
}

pub(super) fn line_bisector_kind(
    state: &State,
    a: ObjectId,
    b: ObjectId,
    index: usize,
) -> Result<K, GeoError> {
    if index > 1 {
        return Err(GeoError::InvalidDefinition(msg!("geo.bisectorNumber")));
    }
    need(state, a, K::has_direction)?;
    need(state, b, K::has_direction)?;
    Ok(K::Line)
}

fn unbounded(l: Linear) -> Linear {
    Linear { min: f64::NEG_INFINITY, max: f64::INFINITY, ..l }
}

pub(super) fn line_bisector(
    state: &State,
    a: ObjectId,
    b: ObjectId,
    index: usize,
) -> Option<GeoValue> {
    let (p, q) = (linear_of(state, a)?, linear_of(state, b)?);
    let (u, v) = (p.dir.unit()?, q.dir.unit()?);
    let meet = geom::linear_linear(unbounded(p), unbounded(q))?;
    let direction = if index == 0 { u + v } else { u - v };
    value(Line::new(meet, direction))
}

pub(super) fn tangent_kind(
    state: &State,
    point: ObjectId,
    curve: ObjectId,
    index: usize,
) -> Result<K, GeoError> {
    if index > 1 {
        return Err(GeoError::InvalidDefinition(msg!("geo.tangentNumber")));
    }
    need_point(state, point)?;
    need(state, curve, |k| matches!(k, K::Circle | K::Conic))?;
    Ok(K::Line)
}

pub(super) fn tangent(
    state: &State,
    point: ObjectId,
    curve: ObjectId,
    index: usize,
) -> Option<GeoValue> {
    let from = point_of(state, point)?;
    let curve = value_of(state, curve)?;
    let nth = |i: usize| match curve {
        GeoValue::Conic(c) => crate::tangent(c, from, i),
        round => {
            let (center, radius) = round.as_circle()?;
            let (touch, dir) = geom::tangent(from, center, radius, i)?;
            Some((touch, Line::new(from, dir)?))
        }
    };
    let mut found: Vec<_> = [0, 1].into_iter().filter_map(nth).collect();
    // Sett fra punktet går det med klokka fra tangent 1 til tangent 2, så numrene ikke bytter mens
    // punktet dras rundt kurven. Motoren har samme rekkefølge (`implicit_tangents_through` i
    // setika-cas), så nummeret gir den samme linjen i raden og i figuren (#251).
    if let [(a, _), (b, _)] = found.as_slice()
        && (*a - from).cross(*b - from) > 0.0
    {
        found.reverse();
    }
    value(found.get(index).map(|(_, line)| *line))
}
