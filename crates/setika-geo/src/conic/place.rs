//! Hvor et punkt ligger i forhold til en sirkel eller et kjeglesnitt, og tangentene derfra. Når
//! flyttallene ikke skiller punktet fra kurven, avgjør tallene slik de er skrevet, med samme regel som
//! raden bruker (`setika_cas::position`, #280).

use super::solve::{linear_conic, polar, proper};
use super::value_at;
use crate::construction::State;
use crate::expression::measured;
use crate::geom::{self, Point2, Vec2};
use crate::graph::{exact_equation, given_point, replace_symbol, replace_y};
use crate::space::exact::is_positive;
use crate::value::Line;
use crate::{GeoValue, ObjectId};
use setika_cas::Position;
use setika_expr::{EmptyEnv, Expr, eval_f64};
use std::collections::BTreeSet;

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Place {
    On,
    /// Det går ingen tangent gjennom punktet.
    Inside,
    /// To tangenter. Ligger punktet så nær kurven at flyttallene ikke skiller dem, er likningen til
    /// kurven og verdien den har i punktet, med.
    Outside(Option<Beside>),
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Beside {
    q: [f64; 6],
    off: f64,
}

/// Plassen til punktet, eller `None` når kurven ikke er en sirkel eller et egentlig kjeglesnitt.
pub(crate) fn place(state: &State, point: ObjectId, curve: ObjectId) -> Option<Place> {
    let p = state.objects.get(&point)?.value.as_point()?;
    Some(match seen(&state.objects.get(&curve)?.value, p)? {
        Place::On => written(state, point, curve).unwrap_or(Place::On),
        clear => clear,
    })
}

/// Plassen flyttallene viser. `On` er like ved kurven.
pub(super) fn seen(curve: &GeoValue, p: Point2) -> Option<Place> {
    let (apart, inside) = match curve {
        GeoValue::Conic(c) if proper(c) => {
            (c.distance(p)?, beside(c.q, value_at(&c.q, p)) == Place::Inside)
        }
        GeoValue::Conic(_) => return None,
        round => {
            let (center, radius) = round.as_circle().filter(|(_, radius)| *radius > 0.0)?;
            let d = (p - center).norm();
            ((d - radius).abs(), d < radius)
        }
    };
    Some(match apart <= setika_cas::ROUNDED * (1.0 + p.norm()) {
        true => Place::On,
        false if inside => Place::Inside,
        false => Place::Outside(None),
    })
}

/// Plassen til et punkt like ved kurven, avgjort av tallene. `None` når de ikke er kjent.
fn written(state: &State, point: ObjectId, curve: ObjectId) -> Option<Place> {
    let known = |id| !measured(state, id, &mut BTreeSet::new());
    let [x, y] = known(point).then(|| given_point(state, point))??;
    let equation = known(curve).then(|| exact_equation(state, curve))??;
    let at = |x: &Expr, y: &Expr| {
        crate::space::exact::worked_out(&replace_y(&replace_symbol(&equation, "x", x), y))
    };
    let off = at(&x, &y)?;
    let decimals = setika_cas::has_decimal(&x) || setika_cas::has_decimal(&y);
    if setika_cas::position(&off, decimals, true) != Position::Beside {
        return Some(Place::On);
    }
    let number = |e: &Expr| eval_f64(e, &EmptyEnv).ok().filter(|v| v.is_finite());
    let mut q = [0.0; 6];
    for (value, e) in q.iter_mut().zip(crate::construction::coefficients(&equation)?) {
        *value = number(&e)?;
    }
    // Fortegnet er eksakt; størrelsen kan være avrundet.
    let size = number(&off)?.abs().max(f64::MIN_POSITIVE);
    Some(beside(q, if is_positive(&off)? { size } else { -size }))
}

/// Inni eller utenfor kjeglesnittet `q`, som har verdien `off` i punktet: fortegnet til `off` ganger
/// determinanten til kjeglesnittet er det samme på hele utsiden, også mellom greinene til en hyperbel.
fn beside(q: [f64; 6], off: f64) -> Place {
    let [a, b, c, d, e, f] = q;
    let det = a * (c * f - e * e / 4.0) - b / 2.0 * (b / 2.0 * f - e * d / 4.0)
        + d / 2.0 * (b * e / 4.0 - c * d / 2.0);
    match off * det < 0.0 {
        true => Place::Outside(Some(Beside { q, off })),
        false => Place::Inside,
    }
}

impl Beside {
    /// Berøringspunktene og tangentene fra `p`. Med `F` som likningen, `g` som halve gradienten i `p`
    /// og `Q` som andregradsleddene er en retning `v` en tangent når `(g·v)² = F(p)·Q(v)`. Med
    /// `v = t + s·n`, der `n` er langs `g` og `t` på tvers, er det en andregradslikning i `s`.
    fn tangents(self, p: Point2) -> Option<[(Point2, Line); 2]> {
        let [a, b, c, d, e, _] = self.q;
        let g = Vec2::new(a * p.x + b / 2.0 * p.y + d / 2.0, b / 2.0 * p.x + c * p.y + e / 2.0);
        let n = g.unit()?;
        let t = n.perp();
        let pair =
            |u: Vec2, v: Vec2| a * u.x * v.x + b / 2.0 * (u.x * v.y + u.y * v.x) + c * u.y * v.y;
        let (square, half) = (g.dot(g) - self.off * pair(n, n), self.off * pair(t, n));
        let root = (half * half + square * self.off * pair(t, t)).max(0.0).sqrt();
        let one = |s: f64| {
            let v = t + n * s;
            let touch = p + v * (-g.dot(v) / pair(v, v));
            Some((touch, Line::new(p, v)?))
        };
        Some([one((half + root) / square)?, one((half - root) / square)?])
    }
}

/// Berøringspunktene og tangentene til `curve` fra `p`, som ligger på `place`.
pub(crate) fn tangents(curve: &GeoValue, p: Point2, place: Place) -> Option<Vec<(Point2, Line)>> {
    let toward = match place {
        Place::Inside => return None,
        Place::Outside(Some(near)) => return near.tangents(p).map(Vec::from),
        Place::On | Place::Outside(None) => place,
    };
    if let Some((center, radius)) = curve.as_circle() {
        if toward == Place::On {
            return Some(vec![(p, Line::new(p, (p - center).perp())?)]);
        }
        let one = |sign| {
            let (touch, dir) = geom::tangent(p, center, radius, sign)?;
            Some((touch, Line::new(p, dir)?))
        };
        return Some([1.0, -1.0].into_iter().filter_map(one).collect());
    }
    let GeoValue::Conic(conic) = curve else { return None };
    let polar = polar(conic, p)?;
    if toward == Place::On {
        return Some(vec![(p, Line::new(p, polar.dir)?)]);
    }
    // Berøringspunktene ligger langs polarlinjen; én berøring alene kan ikke forekomme utenfor
    // kurven, bortsett fra fra et punkt på en asymptote.
    let touches = linear_conic(polar.linear(), conic).into_iter().flatten();
    Some(touches.filter_map(|touch| Some((touch, Line::through(p, touch)?))).collect())
}
