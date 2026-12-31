//! Målefunksjonene som kroker (`x(A)`, `Distance(A, B)` …): typesjekk og utregning, og ja/nei-spørsmål.

use crate::compute::measure;
use crate::construction::State;
use crate::{AngleArc, GeoValue, ObjectKind, Vec2};
use setika_expr::Expr;
use setika_expr::commands::{self, Op, Owner};

pub(crate) use setika_expr::commands::MeasureOp as Hook;

/// Er uttrykket et ja/nei-spørsmål (`ErParallell(u, v)`)? Verdien er 1 eller 0.
fn is_predicate(expr: &Expr) -> bool {
    let Expr::Call { name, .. } = expr else { return false };
    matches!(hook(name), Some(Hook::IsParallel | Hook::IsPerpendicular))
}

impl crate::GeoObject {
    /// Er verdien et ja/nei-svar (1 eller 0)?
    pub fn is_predicate(&self) -> bool {
        self.definition.expr().is_some_and(is_predicate)
    }
}

/// Retningen til en vektor, en rett kurve eller et punkt (stedsvektoren).
fn direction(value: &GeoValue) -> Option<Vec2> {
    match value {
        GeoValue::Point(p) => Some(*p),
        GeoValue::Vector { start, end } => Some(*end - *start),
        other => other.as_linear().map(|l| l.dir),
    }
}

/// En linje, stråle eller et linjestykke: en retning uten fram og tilbake.
fn straight(value: &GeoValue) -> bool {
    !matches!(value, GeoValue::Vector { .. }) && value.as_linear().is_some()
}

/// Skalarprodukt og vinkel mellom to retninger.
fn between(hook: Hook, a: Vec2, b: Vec2) -> Option<f64> {
    let (dot, cross) = (a.dot(b), a.x * b.y - a.y * b.x);
    if hook == Hook::Dot {
        return Some(dot);
    }
    let size = a.x.hypot(a.y) * b.x.hypot(b.y);
    if size == 0.0 {
        return None;
    }
    (hook == Hook::Angle).then(|| cross.abs().atan2(dot))
}

/// Er retningene så nær parallelle eller vinkelrette at flyttallene ikke skiller dem? `None` for en
/// nullvektor.
pub(super) fn directed(hook: Hook, a: &GeoValue, b: &GeoValue) -> Option<bool> {
    let (a, b) = (direction(a)?, direction(b)?);
    let size = a.x.hypot(a.y) * b.x.hypot(b.y);
    let off = match hook {
        Hook::IsParallel => a.x * b.y - a.y * b.x,
        _ => a.dot(b),
    };
    (size != 0.0).then(|| off.abs() <= 1e-9 * size)
}

/// Hvor vinkelen `Vinkel(l, m)` mellom to rette linjer tegnes: i skjæringspunktet, over den
/// minste av vinklene, slik verdien er (E34 (2)). `None` for parallelle linjer og andre former.
pub(crate) fn lines_arc(state: &State, expr: &Expr) -> Option<AngleArc> {
    let Expr::Call { name, args } = expr else { return None };
    if hook(name) != Some(Hook::Angle) {
        return None;
    }
    let [Expr::Symbol(a), Expr::Symbol(b)] = args.as_slice() else { return None };
    let value = |n: &str| state.by_name(n).ok().map(|o| &o.value).filter(|v| straight(v));
    let (a, b) = (value(a)?.as_linear()?, value(b)?.as_linear()?);
    let turn = a.dir.cross(b.dir);
    if turn.abs() <= 1e-12 * a.dir.x.hypot(a.dir.y) * b.dir.x.hypot(b.dir.y) {
        return None;
    }
    let vertex = a.origin + a.dir * ((b.origin - a.origin).cross(b.dir) / turn);
    // Fra `a` mot urviseren til `b` (som linje); over 90° er den minste vinkelen fra `b` til `a`.
    let from_a = crate::geom::ccw_angle(a.dir, b.dir) % std::f64::consts::PI;
    let start = if from_a <= std::f64::consts::FRAC_PI_2 { a.dir.angle() } else { b.dir.angle() };
    Some(AngleArc { vertex, start })
}

/// Er kallet `Vinkel` mellom linjestykker eller stråler uten en hel linje eller et plan? Vinkelen er
/// da ikke entydig: den spisse kan være feil hjørne (T4-C-2).
pub(crate) fn is_angle_of_pieces(state: &State, name: &str, args: &[Expr]) -> bool {
    use ObjectKind as K;
    if hook(name) != Some(Hook::Angle) || args.len() != 2 {
        return false;
    }
    let kind = |arg: &Expr| match arg {
        Expr::Symbol(s) => state.by_name(s).ok().map(|o| o.kind),
        _ => crate::inline::argument_value(state, arg).map(|(kind, _)| kind),
    };
    let kinds: Vec<K> = args.iter().filter_map(kind).collect();
    let piece = |k: &K| matches!(k, K::Segment | K::Ray | K::Segment3);
    kinds.len() == 2
        && kinds.iter().any(piece)
        && kinds.iter().all(|k| piece(k) || matches!(k, K::Vector | K::Vector3))
}

pub(super) fn hook(name: &str) -> Option<Hook> {
    match commands::find(Owner::Measure, name)?.op {
        Op::Measure(hook) => Some(hook),
        _ => None,
    }
}

pub(crate) fn is_hook(name: &str) -> bool {
    hook(name).is_some() || crate::paths::is_value_command(name)
}

/// Typesjekken og utregningen av en målefunksjon.
pub(super) trait Measurement {
    fn accepts(self, kinds: &[ObjectKind]) -> bool;
    fn apply(self, values: &[&GeoValue]) -> Option<f64>;
}

impl Measurement for Hook {
    fn accepts(self, kinds: &[ObjectKind]) -> bool {
        use ObjectKind as K;
        if crate::space::involves_space(self, kinds) {
            return crate::space::accepts(self, kinds);
        }
        match (self, kinds) {
            (Hook::X | Hook::Y | Hook::Z, [k]) => matches!(k, K::Point | K::Vector),
            (Hook::Distance, [a, b]) => measure::has_distance(*a, *b),
            (Hook::Angle, [a, b, c]) => [a, b, c].iter().all(|k| **k == K::Point),
            // Vinkelen mellom to linjer (L3-C-7), eller mellom en linje og noe annet med retning.
            // Et punkt står for posisjonsvektoren sin, og hører bare sammen med punkter og vektorer.
            (Hook::Angle, [a, b]) if *a == K::Line || *b == K::Line => {
                [a, b].iter().all(|k| k.has_direction())
            }
            // Linjestykker og stråler uten en linje: den minste vinkelen kan være feil hjørne
            // (T4-C-2), så de avvises som før L3-C-7.
            (Hook::Angle, [a, b]) if a.is_straight() || b.is_straight() => false,
            (Hook::Angle, [a, b]) => [a, b].iter().all(|k| matches!(k, K::Point | K::Vector)),
            (Hook::Dot, [a, b]) => [a, b].iter().all(|k| matches!(k, K::Point | K::Vector)),
            (Hook::IsParallel | Hook::IsPerpendicular, [a, b]) => {
                [a, b].iter().all(|k| k.has_direction() || **k == K::Point)
            }
            // Omkretsen gjelder bare en sirkel skrevet som likning; for en ellipse finnes ingen verdi.
            (Hook::Area | Hook::Radius | Hook::Perimeter, [K::Conic]) => true,
            (Hook::Area | Hook::Perimeter | Hook::Radius, [K::Sector]) => true,
            (Hook::Length | Hook::Perimeter | Hook::Radius, [K::Arc]) => true,
            (Hook::Area | Hook::Perimeter, [k]) => matches!(k, K::Polygon | K::Circle),
            (Hook::Slope, [k]) => k.has_direction(),
            (Hook::Length, [k]) => matches!(k, K::Segment | K::Vector),
            (Hook::Radius, [k]) => *k == K::Circle,
            _ => false,
        }
    }

    fn apply(self, v: &[&GeoValue]) -> Option<f64> {
        let space = matches!(self, Hook::Volume | Hook::SurfaceArea)
            || v.iter().any(|v| matches!(v, GeoValue::Space(_)));
        if space {
            return crate::space::apply(self, v);
        }
        match (self, v) {
            (Hook::Z, [GeoValue::Point(_) | GeoValue::Vector { .. }]) => Some(0.0),
            (Hook::X, [GeoValue::Point(p)]) => Some(p.x),
            (Hook::Y, [GeoValue::Point(p)]) => Some(p.y),
            (Hook::X, [GeoValue::Vector { start, end }]) => Some(end.x - start.x),
            (Hook::Y, [GeoValue::Vector { start, end }]) => Some(end.y - start.y),
            (Hook::Distance, [a, b]) => measure::distance(a, b),
            (Hook::Angle, [a, b]) if straight(a) || straight(b) => {
                // En linje har ingen retning fram eller tilbake, så vinkelen er den minste av de
                // to, slik som i rommet: 0° til 90°. `accepts` slipper bare gjennom par med en
                // linje i.
                let angle = between(self, direction(a)?, direction(b)?)?;
                Some(angle.min(std::f64::consts::PI - angle))
            }
            (Hook::Angle | Hook::Dot, [a, b]) => between(self, direction(a)?, direction(b)?),
            (Hook::Angle, [a, b, c]) => {
                measure::angle(a.as_point()?, b.as_point()?, c.as_point()?).map(|a| a.radians)
            }
            (Hook::Area, [a]) => measure::area(a),
            (Hook::Perimeter, [a]) => measure::perimeter(a),
            (Hook::Slope, [a]) => measure::slope(a),
            (Hook::Length, [a]) => measure::length(a),
            (Hook::Radius, [GeoValue::Conic(c)]) => c.radius(),
            (Hook::Radius, [GeoValue::Arc(a)]) => Some(a.radius),
            (Hook::Radius, [a]) => a.as_circle().map(|c| c.1),
            _ => None,
        }
    }
}
