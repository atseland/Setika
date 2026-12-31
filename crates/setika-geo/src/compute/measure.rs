//! Målinger: funksjonene egne objekter og målefunksjoner i uttrykk deler, og definisjonene som
//! er målinger.

use std::f64::consts::{PI, TAU};

use super::{need, need_point, need_points, point_of, value_of};
use crate::construction::State;
use crate::geom::{self, Point2};
use crate::{AngleArc, AngleValue, GeoError, GeoValue, ObjectId, ObjectKind as K};

pub fn distance(a: &GeoValue, b: &GeoValue) -> Option<f64> {
    match (a, b) {
        (GeoValue::Point(p), other) => other.distance_to(*p),
        (other, GeoValue::Point(p)) => other.distance_to(*p),
        _ => None,
    }
}

pub fn angle(a: Point2, vertex: Point2, c: Point2) -> Option<AngleValue> {
    if a.coincides(vertex) || c.coincides(vertex) {
        return None;
    }
    // Vinkelen ved `vertex` er den minste av de to mellom beina: 0° til 180°. Buen tegnes på den
    // samme, så den starter på det beinet som ligger først mot urviseren.
    let ccw = geom::ccw_angle(a - vertex, c - vertex);
    let (radians, from) = if ccw <= PI { (ccw, a) } else { (TAU - ccw, c) };
    Some(AngleValue { radians, arc: Some(AngleArc { vertex, start: (from - vertex).angle() }) })
}

pub fn area(v: &GeoValue) -> Option<f64> {
    match v {
        // En mangekant som krysser seg selv har ikke noe entydig areal (L3-G-4).
        GeoValue::Polygon(p) => geom::polygon_area(p),
        GeoValue::Circle { radius, .. } => Some(PI * radius * radius),
        GeoValue::Arc(a) if a.sector => Some(a.area()),
        GeoValue::Conic(c) => c.area(),
        _ => None,
    }
}

pub fn perimeter(v: &GeoValue) -> Option<f64> {
    match v {
        GeoValue::Polygon(p) => Some(geom::perimeter(p)),
        GeoValue::Circle { radius, .. } => Some(TAU * radius),
        GeoValue::Arc(a) => Some(a.perimeter()),
        GeoValue::Conic(c) => c.radius().map(|r| TAU * r),
        _ => None,
    }
}

pub fn length(v: &GeoValue) -> Option<f64> {
    match v {
        GeoValue::Segment { start, end } | GeoValue::Vector { start, end } => {
            Some(start.distance(*end))
        }
        GeoValue::Arc(a) => Some(a.length()),
        _ => None,
    }
}

/// `None` for loddrette linjer.
pub fn slope(v: &GeoValue) -> Option<f64> {
    let d = v.as_linear()?.dir.unit()?;
    (d.x.abs() > geom::EPS * 1e-3).then(|| d.y / d.x)
}

/// Figurene avstanden fra et punkt kan måles til. For en mangekant og en bue er den til det som er
/// tegnet, som for en sirkel.
fn drawn(k: K) -> bool {
    k.is_straight() || matches!(k, K::Circle | K::Conic | K::Polygon | K::Arc | K::Sector)
}

/// Om avstanden mellom figurer av de to slagene finnes: et punkt og et punkt, eller et punkt og
/// noe tegnet (E64 (6)).
pub(crate) fn has_distance(a: K, b: K) -> bool {
    let other = |k: K| k == K::Point || drawn(k);
    (a == K::Point && other(b)) || (b == K::Point && other(a))
}

pub(super) fn distance_kind(state: &State, a: ObjectId, b: ObjectId) -> Result<K, GeoError> {
    let (ka, kb) = (state.get(a)?.kind, state.get(b)?.kind);
    if ka == K::Point {
        need(state, b, |k| k == K::Point || drawn(k))?;
    } else {
        need(state, a, drawn)?;
        need_point(state, b)?;
    }
    debug_assert!(ka == K::Point || kb == K::Point);
    Ok(K::Number)
}

pub(super) fn distance_value(state: &State, a: ObjectId, b: ObjectId) -> Option<GeoValue> {
    Some(GeoValue::Number(distance(value_of(state, a)?, value_of(state, b)?)?))
}

pub(super) fn angle_kind(state: &State, corners: [ObjectId; 3]) -> Result<K, GeoError> {
    need_points(state, &corners)?;
    Ok(K::Angle)
}

pub(super) fn angle_value(state: &State, [a, vertex, c]: [ObjectId; 3]) -> Option<GeoValue> {
    let (a, vertex, c) = (point_of(state, a)?, point_of(state, vertex)?, point_of(state, c)?);
    Some(GeoValue::Angle(angle(a, vertex, c)?))
}

pub(super) fn area_kind(state: &State, object: ObjectId) -> Result<K, GeoError> {
    need(state, object, |k| matches!(k, K::Polygon | K::Circle | K::Conic | K::Sector))?;
    Ok(K::Number)
}

pub(super) fn area_value(state: &State, object: ObjectId) -> Option<GeoValue> {
    Some(GeoValue::Number(area(value_of(state, object)?)?))
}

pub(super) fn slope_kind(state: &State, line: ObjectId) -> Result<K, GeoError> {
    need(state, line, K::has_direction)?;
    Ok(K::Number)
}

pub(super) fn slope_value(state: &State, line: ObjectId) -> Option<GeoValue> {
    Some(GeoValue::Number(slope(value_of(state, line)?)?))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f64::consts::FRAC_PI_2;

    fn p(x: f64, y: f64) -> Point2 {
        Point2::new(x, y)
    }

    /// Vinkelen ved midtpunktet er alltid 0° til 180°, uansett rekkefølgen på beina, og buen
    /// tegnes på den minste vinkelen.
    #[test]
    fn the_angle_at_the_vertex_is_the_smaller_one_and_the_arc_follows() {
        let o = p(0.0, 0.0);
        let right = angle(p(1.0, 0.0), o, p(0.0, 1.0)).unwrap();
        assert!((right.radians - FRAC_PI_2).abs() < 1e-12);
        assert!(right.arc.unwrap().start.abs() < 1e-12);
        // Samme bein i motsatt rekkefølge: tidligere 270°, nå 90°, med buen fra det andre beinet.
        let swapped = angle(p(0.0, 1.0), o, p(1.0, 0.0)).unwrap();
        assert!((swapped.radians - FRAC_PI_2).abs() < 1e-12);
        assert!(swapped.arc.unwrap().start.abs() < 1e-12);
        let wide = angle(p(1.0, 0.0), o, p(-1.0, -1.0)).unwrap();
        assert!((wide.radians - 0.75 * PI).abs() < 1e-12);
        let wide_back = angle(p(-1.0, -1.0), o, p(1.0, 0.0)).unwrap();
        assert!((wide_back.radians - 0.75 * PI).abs() < 1e-12);
        let straight = angle(p(1.0, 0.0), o, p(-2.0, 0.0)).unwrap();
        assert!((straight.radians - PI).abs() < 1e-12);
        assert!(angle(p(1.0, 0.0), o, p(3.0, 0.0)).unwrap().radians.abs() < 1e-12);
        // Buen dekker vinkelen: start + sweep ender på det andre beinet.
        for (a, c) in [(p(1.0, 0.0), p(-1.0, -1.0)), (p(-1.0, -1.0), p(1.0, 0.0))] {
            let found = angle(a, o, c).unwrap();
            let start = found.arc.unwrap().start;
            let end = start + found.radians;
            let (da, dc) = ((a - o).angle(), (c - o).angle());
            let reaches = |t: f64| (t - end).rem_euclid(TAU).min((end - t).rem_euclid(TAU)) < 1e-9;
            assert!(reaches(da) || reaches(dc));
        }
    }
}
