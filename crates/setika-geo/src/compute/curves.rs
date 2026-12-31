//! Kurver: skjæringspunktene mellom dem og punktene som er bundet til dem.

use std::cell::RefCell;

use crate::conic;
use crate::construction::State;
use crate::geom::{self, Point2};
use crate::graph;
use crate::polyline;
use crate::{GeoValue, Line, ObjectId, ObjectKind};

/// Hvor mange skjæringspunkter to kurvetyper høyst kan ha.
pub(crate) fn intersection_count(a: ObjectKind, b: ObjectKind) -> usize {
    // Et sted er en polylinje med vilkårlig mange stykker; antallet følger verdiene ([`total`]).
    if a == ObjectKind::Locus || b == ObjectKind::Locus {
        return polyline::MAX_INTERSECTIONS;
    }
    // En rett kurve møter et kjeglesnitt i to punkter, to krumme i fire.
    if a == ObjectKind::Conic || b == ObjectKind::Conic {
        return if a.is_straight() || b.is_straight() { 2 } else { 4 };
    }
    let round = |k| matches!(k, ObjectKind::Circle | ObjectKind::Arc);
    if round(a) || round(b) { 2 } else { 1 }
}

type Lines = Vec<Vec<Point2>>;

thread_local! {
    /// Svarene for de siste parene av steder: (første, andre, skjæringene). Hvert nummererte
    /// skjæringspunkt og antallet spør om hele lista, så den huskes mellom spørsmålene.
    /// Nøkkelen er selve punktene (sammenlignet bit for bit), så en endret kurve gir aldri et
    /// gammelt svar og ingenting må ugyldiggjøres for hånd.
    static RECENT: RefCell<Vec<(Lines, Lines, Vec<Point2>)>> = const { RefCell::new(Vec::new()) };
}

/// Hvor mange par av steder som huskes.
const REMEMBERED: usize = 4;

fn same_lines(a: &[Vec<Point2>], b: &[Vec<Point2>]) -> bool {
    a.len() == b.len()
        && a.iter().zip(b).all(|(u, v)| {
            u.len() == v.len()
                && u.iter()
                    .zip(v)
                    .all(|(p, q)| p.x.to_bits() == q.x.to_bits() && p.y.to_bits() == q.y.to_bits())
        })
}

/// Skjæringene mellom to steder, fra det som er husket når kurvene er de samme.
fn remembered(
    a: &[Vec<Point2>],
    b: &[Vec<Point2>],
    compute: impl FnOnce() -> Vec<Point2>,
) -> Vec<Point2> {
    let known = RECENT.with_borrow(|recent| {
        recent.iter().find(|(u, v, _)| same_lines(u, a) && same_lines(v, b)).map(|e| e.2.clone())
    });
    known.unwrap_or_else(|| {
        let all = compute();
        RECENT.with_borrow_mut(|recent| {
            if recent.len() >= REMEMBERED {
                recent.remove(0);
            }
            recent.push((a.to_vec(), b.to_vec(), all.clone()));
        });
        all
    })
}

/// Alle skjæringene mellom to kurver når én av dem er et sted, stigende etter `x` og så `y`.
fn locus_intersections(a: &GeoValue, b: &GeoValue) -> Vec<Point2> {
    match (a, b) {
        (GeoValue::Locus(lines), GeoValue::Locus(others)) => remembered(lines, others, || {
            let mut all = polyline::intersections(lines, b);
            all.truncate(polyline::MAX_INTERSECTIONS);
            all
        }),
        (GeoValue::Locus(lines), other) | (other, GeoValue::Locus(lines)) => {
            let mut all = polyline::intersections(lines, other);
            all.truncate(polyline::MAX_INTERSECTIONS);
            all
        }
        _ => Vec::new(),
    }
}

/// Hvor mange skjæringspunkter kurvene har akkurat nå; for to steder følger antallet verdiene,
/// ellers er det det høyeste mulige.
pub(crate) fn total(a: &GeoValue, ka: ObjectKind, b: &GeoValue, kb: ObjectKind) -> usize {
    if ka == ObjectKind::Locus || kb == ObjectKind::Locus {
        locus_intersections(a, b).len()
    } else {
        intersection_count(ka, kb)
    }
}

/// Kjeglesnittet eller sirkelen som kjeglesnitt.
fn as_conic(v: &GeoValue) -> Option<crate::Conic> {
    match v {
        GeoValue::Conic(c) => Some(c.clone()),
        GeoValue::Circle { center, radius } => crate::Conic::circle(*center, *radius),
        _ => None,
    }
}

/// Skjæringspunkt nr. `index` der minst én av kurvene er et kjeglesnitt.
fn intersect_conic(a: &GeoValue, b: &GeoValue, index: usize) -> Option<Point2> {
    match (as_conic(a), as_conic(b)) {
        (Some(p), Some(q)) => conic::intersect_all(&p, &q).get(index).copied(),
        (Some(c), None) => conic::linear_conic(b.as_linear()?, &c).get(index).copied().flatten(),
        (None, Some(c)) => conic::linear_conic(a.as_linear()?, &c).get(index).copied().flatten(),
        (None, None) => None,
    }
}

/// Sirkelen en bue ligger på; andre verdier som de er.
fn whole_circle(v: &GeoValue) -> std::borrow::Cow<'_, GeoValue> {
    match v {
        GeoValue::Arc(arc) => {
            std::borrow::Cow::Owned(GeoValue::Circle { center: arc.center, radius: arc.radius })
        }
        other => std::borrow::Cow::Borrowed(other),
    }
}

/// Berører kurvene hverandre i ett punkt? Da finnes bare den første plassen, også når buen eller
/// linjestykket forlenges. Ligger det andre punktet bare utenfor en av dem, finnes begge plassene.
pub(crate) fn touching(state: &State, a: ObjectId, b: ObjectId) -> bool {
    if let Some(found) = exact_crossings(state, [a, b]) {
        return found.len() == 1;
    }
    let extended = |id: ObjectId| {
        let value = &state.objects.get(&id)?.value;
        Some(match value.as_linear() {
            Some(line) => GeoValue::Line(Line::new(line.origin, line.dir)?),
            None => whole_circle(value).into_owned(),
        })
    };
    let (Some(a), Some(b)) = (extended(a), extended(b)) else { return false };
    intersect(&a, &b, 0).is_some() && intersect(&a, &b, 1).is_none()
}

/// Skjæringspunkt nr. `index` mellom to kurver.
pub(crate) fn intersect(a: &GeoValue, b: &GeoValue, index: usize) -> Option<Point2> {
    // Nummeret på et sted er rekkefølgen etter `x`, så `y`; ikke retningen på en linje.
    if matches!(a, GeoValue::Locus(_)) || matches!(b, GeoValue::Locus(_)) {
        return locus_intersections(a, b).get(index).copied();
    }
    if let (GeoValue::Arc(p), GeoValue::Arc(q)) = (a, b)
        && let Some(shared) = shared_on_circle(p, q)
    {
        return shared.unwrap_or_default().get(index).copied();
    }
    // En bue skjærer som sirkelen sin, der punktet ligger på buen.
    if let GeoValue::Arc(arc) = a {
        return intersect(&whole_circle(a), b, index).filter(|p| arc.spans(*p));
    }
    if let GeoValue::Arc(arc) = b {
        return intersect(a, &whole_circle(b), index).filter(|p| arc.spans(*p));
    }
    if matches!(a, GeoValue::Conic(_)) || matches!(b, GeoValue::Conic(_)) {
        return intersect_conic(a, b, index);
    }
    let pick = |solutions: [Option<Point2>; 2]| solutions.get(index).copied().flatten();
    match (a.as_circle(), b.as_circle()) {
        (Some((c1, r1)), Some((c2, r2))) => pick(geom::circle_circle(c1, r1, c2, r2)),
        (Some((c, r)), None) => pick(geom::linear_circle(b.as_linear()?, c, r)),
        (None, Some((c, r))) => pick(geom::linear_circle(a.as_linear()?, c, r)),
        (None, None) if index == 0 => geom::linear_linear(a.as_linear()?, b.as_linear()?),
        _ => None,
    }
}

/// Er sirklene med disse sentrene og radiene den samme? Radiene sammenlignes i forhold til radiusen,
/// og bare avrundingen i koordinatene vokser med avstanden fra origo.
pub(crate) fn same_circle((p, r): (Point2, f64), (q, s): (Point2, f64)) -> bool {
    let far = |o: Point2| o.x.abs().max(o.y.abs());
    let size = 1e-9 * (1.0 + r.abs().max(s.abs()));
    (r - s).abs() <= size && far(p - q) <= size + 16.0 * f64::EPSILON * far(p).max(far(q))
}

/// Det to buer på samme sirkel har felles: endene de deler, etter `x` og så `y`, eller `Some(None)`
/// når de har en hel strekning. `None` når buene ligger på hver sin sirkel.
pub(crate) fn shared_on_circle(
    a: &crate::ArcValue,
    b: &crate::ArcValue,
) -> Option<Option<Vec<Point2>>> {
    const NEAR: f64 = 1e-9;
    if !same_circle((a.center, a.radius), (b.center, b.radius)) {
        return None;
    }
    // Hvor langt inn på den første buen den andre starter.
    let into = |a: &crate::ArcValue, b: &crate::ArcValue| {
        let turn = (b.start - a.start).rem_euclid(std::f64::consts::TAU);
        if turn >= std::f64::consts::TAU - NEAR { 0.0 } else { turn }
    };
    let (ahead, behind) = (into(a, b), into(b, a));
    if ahead < a.sweep - NEAR || behind < b.sweep - NEAR {
        return Some(None);
    }
    let ends = [(ahead <= a.sweep + NEAR, a.at(1.0)), (behind <= b.sweep + NEAR, b.at(1.0))];
    let mut found: Vec<Point2> = ends.into_iter().filter(|(on, _)| *on).map(|(_, p)| p).collect();
    found.sort_by(conic::order);
    Some(Some(found))
}

/// Hvor nær en berøring eller en parallell to kurver må være før skjæringen avgjøres eksakt,
/// relativt til størrelsen på kurvene. Mye større enn toleransene i flyttallsregningen, så den
/// aldri avgjør alene når likningene er kjent.
const DELICATE: f64 = 1e-5;

/// Er det i flyttall usikkert om `a` og `b` møtes, eller hvor? Det er nær en berøring, når to
/// linjer nesten er parallelle, og når en linje nesten er parallell med en asymptote.
fn delicate(a: &GeoValue, b: &GeoValue) -> bool {
    if let (Some((c1, r1)), Some((c2, r2))) = (round(a), round(b)) {
        let d = c1.distance(c2);
        let gap = (d - r1 - r2).abs().min((d - (r1 - r2).abs()).abs());
        return gap <= DELICATE * (r1 + r2);
    }
    match (a.as_linear(), b.as_linear()) {
        (Some(l), Some(m)) => match (l.dir.unit(), m.dir.unit()) {
            (Some(u), Some(v)) => u.cross(v).abs() <= DELICATE,
            _ => false,
        },
        (Some(line), None) | (None, Some(line)) => {
            let curve = if a.as_linear().is_some() { b } else { a };
            match (round(curve), curve) {
                (Some((c, r)), _) => {
                    let d = c.distance(line.at(line.project_unbounded(c)));
                    (d - r).abs() <= DELICATE * r
                }
                (None, GeoValue::Conic(c)) => conic::delicate(line, c, DELICATE),
                _ => false,
            }
        }
        (None, None) => match (as_conic(a), as_conic(b)) {
            (Some(c), Some(d)) => conic::delicate_pair(&c, &d),
            _ => false,
        },
    }
}

/// Sentrum og radius for en sirkel, også skrevet som likning (`x² + y² = 1`).
fn round(v: &GeoValue) -> Option<(Point2, f64)> {
    match v {
        GeoValue::Conic(c) => match c.shape {
            crate::ConicShape::Ellipse { center, a, b, .. } if (a - b).abs() <= 1e-9 * a => {
                Some((center, a))
            }
            _ => None,
        },
        other => other.as_circle(),
    }
}

/// Skjæringspunktene mellom to kurver regnet fra likningene slik de er skrevet, på plassene fra
/// [`intersect`], når flyttallene ikke kan avgjøre dem ([`delicate`], #7, #219). `None` når
/// flyttallene holder, eller en av kurvene ikke har en eksakt likning.
pub(crate) fn exact_crossings(state: &State, [a, b]: [ObjectId; 2]) -> Option<Vec<Option<Point2>>> {
    let (first, second) = (&state.objects.get(&a)?.value, &state.objects.get(&b)?.value);
    if let (GeoValue::Arc(p), GeoValue::Arc(q)) = (first, second)
        && shared_on_circle(p, q).is_some()
    {
        return None;
    }
    let (va, vb) = (whole_circle(first), whole_circle(second));
    let (va, vb) = (va.as_ref(), vb.as_ref());
    if !delicate(va, vb) {
        return None;
    }
    let (ea, eb) = (graph::exact_equation(state, a)?, graph::exact_equation(state, b)?);
    let mut points: Vec<Point2> = setika_cas::exact_crossings([&ea, &eb])?
        .into_iter()
        .map(|(x, y)| Point2::new(x, y))
        .filter(|p| p.is_finite())
        .collect();
    let circle = |v: &GeoValue| matches!(v, GeoValue::Circle { .. });
    let lines: Vec<geom::Linear> = [va, vb].into_iter().filter_map(GeoValue::as_linear).collect();
    if let Some(line) = lines.first() {
        points.sort_by(|p, q| line.project_unbounded(*p).total_cmp(&line.project_unbounded(*q)));
    } else if let (true, Some((c1, _)), Some((c2, _))) =
        (circle(va) && circle(vb), va.as_circle(), vb.as_circle())
    {
        points.sort_by(|p, q| {
            let left = |p: &Point2| (c2 - c1).cross(*p - c1);
            left(q).total_cmp(&left(p))
        });
    } else {
        // Ordnet fra samme origo som i [`conic::intersect_all`], ellers kan to punkter med nesten
        // samme `x` bytte plass når kurvene dras inn mot en berøring (#219).
        let origin = match (as_conic(va), as_conic(vb)) {
            (Some(p), Some(q)) => conic::shared_origin(&p, &q),
            _ => Point2::new(0.0, 0.0),
        };
        // Punktene selv flyttes ikke: tett ved origo forsvinner de i flyttingen, og blir ett.
        points
            .sort_by(|p, q| conic::order(&(*p - origin), &(*q - origin)).then(conic::order(p, q)));
    }
    let inside = |p: &Point2| {
        lines.iter().all(|l| l.contains_param(l.project_unbounded(*p)))
            && [first, second].iter().all(|v| match v {
                GeoValue::Arc(arc) => arc.spans(*p),
                _ => true,
            })
    };
    Some(points.into_iter().map(|p| Some(p).filter(inside)).collect())
}

/// Punktet med gitt parameter på en bærer.
pub(crate) fn point_at(carrier: &GeoValue, param: f64) -> Option<Point2> {
    match carrier {
        GeoValue::Circle { center, radius } => Some(*center + Point2::polar(param) * *radius),
        GeoValue::Arc(a) => Some(a.at(param.clamp(0.0, 1.0))),
        GeoValue::Polygon(points) => geom::polygon_at(points, param),
        GeoValue::Conic(c) => c.point_at(param),
        GeoValue::Locus(lines) => polyline::at(lines, param),
        other => {
            let l = other.as_linear()?;
            Some(l.at(param.clamp(l.min, l.max)))
        }
    }
}

/// Parameteren til punktet på bæreren nærmest `p`.
pub(crate) fn project(carrier: &GeoValue, p: Point2) -> Option<f64> {
    match carrier {
        GeoValue::Circle { center, .. } => Some((p - *center).angle()),
        GeoValue::Arc(a) => Some(a.project(p)),
        GeoValue::Polygon(points) => Some(geom::polygon_project(points, p)),
        GeoValue::Conic(c) => c.project(p),
        GeoValue::Locus(lines) => polyline::project(lines, p),
        other => other.as_linear().map(|l| l.project(p)),
    }
}

/// [`point_at`] for bæreren `carrier`; for en graf er parameteren `x`.
pub(crate) fn point_on(state: &State, carrier: ObjectId, param: f64) -> Option<Point2> {
    let object = state.objects.get(&carrier)?;
    if object.kind.may_be_graph() {
        return graph::point_at(state, carrier, param);
    }
    point_at(&object.value, param)
}

/// Et punkt bundet til `carrier` der `p` treffer: på en implisitt kurve (en likning som ikke er en
/// graf) med ankeret på kurven, ellers med parameteren fra [`project_on`].
pub(crate) fn bind_point(state: &State, carrier: ObjectId, p: Point2) -> Option<crate::Definition> {
    let object = state.objects.get(&carrier)?;
    if object.kind == ObjectKind::Equation && !graph::carries(object) {
        let on = graph::implicit_point(state, carrier, p)?;
        return Some(crate::Definition::PointOnImplicit { object: carrier, x: on.x, y: on.y });
    }
    Some(crate::Definition::PointOnObject {
        object: carrier,
        param: project_on(state, carrier, p)?,
    })
}

/// [`project`] for bæreren `carrier`; for en graf er svaret `x`.
pub(crate) fn project_on(state: &State, carrier: ObjectId, p: Point2) -> Option<f64> {
    let object = state.objects.get(&carrier)?;
    if object.kind.may_be_graph() {
        return graph::project(state, carrier, p);
    }
    project(&object.value, p)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Instant;

    /// `f` samplet i 5000 punkter fra 0 til 250.
    fn sampled(f: fn(f64) -> f64) -> GeoValue {
        let line =
            (0..5000).map(|k| Point2::new(f64::from(k) * 0.05, f(f64::from(k) * 0.05))).collect();
        GeoValue::Locus(vec![line])
    }

    #[test]
    fn many_numbered_crossings_of_two_dense_polylines_stay_fast() {
        let (sin, cos) = (sampled(f64::sin), sampled(f64::cos));
        let start = Instant::now();
        let found: Vec<Point2> =
            (0..polyline::MAX_INTERSECTIONS).filter_map(|n| intersect(&sin, &cos, n)).collect();
        let time = start.elapsed();
        eprintln!("{} skjæringer nummerert på {time:?}", found.len());
        // sin t = cos t ved t = π/4 + nπ; 250 / π gir 80 treff, men høyst 50 får nummer.
        assert_eq!(found.len(), polyline::MAX_INTERSECTIONS);
        for (n, p) in found.iter().enumerate() {
            let want = std::f64::consts::FRAC_PI_4 + n as f64 * std::f64::consts::PI;
            assert!((p.x - want).abs() < 0.01, "{n}: {p:?} mot {want}");
        }
        assert!(intersect(&sin, &cos, polyline::MAX_INTERSECTIONS).is_none());
        // Parene byttet om gir de samme punktene.
        let (u, v) = (intersect(&cos, &sin, 7).unwrap(), intersect(&sin, &cos, 7).unwrap());
        assert!(u.coincides(v));
        assert!(time.as_millis() < 200, "{time:?}");
    }
}
