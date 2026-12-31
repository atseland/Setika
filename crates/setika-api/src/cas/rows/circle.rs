//! Sirkelen slik den er laget: sentrum og radius som uttrykk motoren regner eksakt med. Raden som
//! viser likningen, `Areal`, `Avstand`, `Sentrum` og `Skjæring` leser alle sirkelen her, så de kan
//! ikke ha hver sin eksakte form. Eier ikke utregningen eller visningen.

use super::exact_plane;
use super::figure_answer::written;
use super::figure_exact::{circumcenter, close, distance_squared};
use super::measure::{only_written_numbers, plane_point};
use setika_expr::commands::{self, Op};
use setika_expr::{BinaryOp, Expr};
use setika_geo::{
    Construction, Definition as Built, GeoObject, GeoValue, ObjectId, ObjectKind, ShapeDef,
};

/// Sentrum (et tallpar) og radius. Koordinatene og radien kan ha navn eleven har skrevet
/// (glidere).
#[derive(Clone)]
pub(crate) struct Circle {
    pub center: Expr,
    radius: Radius,
}

#[derive(Clone)]
enum Radius {
    Length(Expr),
    /// Avstanden til dette punktet (et tallpar).
    Through(Expr),
    Squared(Expr),
}

impl Circle {
    /// Kvadratet av radien.
    pub(crate) fn radius_squared(&self) -> Option<Expr> {
        match &self.radius {
            Radius::Length(r) => Some(Expr::binary(BinaryOp::Pow, r.clone(), Expr::int(2))),
            Radius::Through(p) => distance_squared(&self.center, p),
            Radius::Squared(r) => Some(r.clone()),
        }
    }

    /// Radien; `distance` er navnet på kommandoen som måler avstand.
    pub(super) fn radius(&self, distance: &str) -> Expr {
        match &self.radius {
            Radius::Length(r) => r.clone(),
            Radius::Through(p) => Expr::call(distance, vec![self.center.clone(), p.clone()]),
            Radius::Squared(r) => Expr::call("sqrt", vec![r.clone()]),
        }
    }

    /// Likningen `(x - a)^2 + (y - b)^2 = r^2`.
    pub(super) fn equation(&self) -> Option<Expr> {
        let Expr::Tuple(center) = &self.center else { return None };
        let square = |name: &str, at: &Expr| {
            let away = Expr::binary(BinaryOp::Sub, Expr::symbol(name), at.clone());
            Expr::binary(BinaryOp::Pow, away, Expr::int(2))
        };
        let left =
            Expr::binary(BinaryOp::Add, square("x", center.first()?), square("y", center.get(1)?));
        Some(Expr::equation(left, setika_cas::simplify(&self.radius_squared()?).ok()?))
    }

    /// Sirkelen med sentrum og lengden av radien.
    pub(super) fn of_parts((center, radius): (Expr, Expr)) -> Option<Circle> {
        matches!(center, Expr::Tuple(_))
            .then_some(Circle { center, radius: Radius::Length(radius) })
    }

    /// Sirkelen med sentrum og radius som tall: gliderne står med verdien sin.
    pub(super) fn with_values(self, c: &Construction) -> Option<Circle> {
        let value = |e: &Expr| super::exact_input::exact_input(c, e);
        Some(Circle {
            center: value(&self.center)?,
            radius: match &self.radius {
                Radius::Length(r) => Radius::Length(value(r)?),
                Radius::Through(p) => Radius::Through(value(p)?),
                Radius::Squared(r) => Radius::Squared(value(r)?),
            },
        })
    }

    /// Sirkelen flyttet til `center`, med radien `scale` ganger så lang.
    pub(super) fn moved(&self, center: Expr, scale: Option<Expr>) -> Option<Circle> {
        let times = |a: Expr, b: Expr| Expr::binary(BinaryOp::Mul, a, b);
        let radius = match (&self.radius, scale) {
            (Radius::Length(r), None) => Radius::Length(r.clone()),
            (Radius::Length(r), Some(k)) => Radius::Length(times(r.clone(), k)),
            (_, None) => Radius::Squared(self.radius_squared()?),
            (_, Some(k)) => Radius::Squared(times(
                self.radius_squared()?,
                Expr::binary(BinaryOp::Pow, k, Expr::int(2)),
            )),
        };
        Some(Circle { center, radius })
    }
}

/// Sirkelen `object` er laget som. `None` når den ikke er laget av en av kommandoene
/// ([`of_call`]), eller noe den bygger på, ikke har eksakt form.
pub(crate) fn of_object(c: &Construction, object: &GeoObject) -> Option<Circle> {
    if exact_plane::moves(&object.definition) {
        return match exact_plane::shape_of(c, object)? {
            exact_plane::Shape::Circle(circle) => fits(c, &circle, object).then_some(circle),
            _ => None,
        };
    }
    let named = |ids: &[ObjectId]| {
        ids.iter()
            .map(|id| Some(Expr::symbol(c.get(*id)?.name.clone())))
            .collect::<Option<Vec<_>>>()
    };
    let (tag, args) = match &object.definition {
        Built::CircleCenterPoint { center, through } => {
            ("CircleCenterPoint", named(&[*center, *through])?)
        }
        Built::CircleCenterRadius { center, radius } => {
            let mut args = named(&[*center])?;
            args.push(radius.clone());
            ("CircleCenterRadius", args)
        }
        Built::CircleThreePoints { a, b, c: third } => {
            ("CircleThreePoints", named(&[*a, *b, *third])?)
        }
        Built::Shape(ShapeDef::Compass { points }) => ("Compass", named(points)?),
        Built::Shape(ShapeDef::CompassSegment { segment, center }) => {
            ("CompassSegment", named(&[*segment, *center])?)
        }
        Built::Inline(def) => {
            let Some(Expr::List(args)) = object.definition.expr() else { return None };
            (def.tool(), args.clone())
        }
        _ => return None,
    };
    let circle = made_by(c, tag, &args)?;
    // En formel (tre punkter, passer) gjelder bare når den stemmer med figuren.
    let formula = matches!(circle.radius, Radius::Squared(_));
    (!formula || fits(c, &circle, object)).then_some(circle)
}

/// Er `circle` sirkelen i figuren?
fn fits(c: &Construction, circle: &Circle, object: &GeoObject) -> bool {
    let GeoValue::Circle { center, radius } = &object.value else { return false };
    let Expr::Tuple(m) = &circle.center else { return false };
    let Some(squared) = circle.radius_squared() else { return false };
    close(c, &m[0], center.x) && close(c, &m[1], center.y) && close(c, &squared, radius * radius)
}

/// Sirkelen skrevet rett inn i et kall: `Sirkel(M, r)`, `Sirkel(M, P)`, `Sirkel(A, B, C)` eller
/// `Passer(A, B, M)`.
pub(crate) fn of_call(c: &Construction, name: &str, args: &[Expr]) -> Option<Circle> {
    commands::named(name).find_map(|r| match r.op {
        Op::Construction { tag, .. } => made_by(c, tag, args),
        _ => None,
    })
}

pub(crate) fn made_by(c: &Construction, tag: &str, args: &[Expr]) -> Option<Circle> {
    match (tag, args) {
        ("CircleCenterPoint", [center, through]) => {
            Some(Circle { center: point(c, center)?, radius: Radius::Through(point(c, through)?) })
        }
        ("CircleCenterRadius", [center, radius]) if !is_point(c, radius) => {
            Some(Circle { center: point(c, center)?, radius: Radius::Length(radius.clone()) })
        }
        ("CircleThreePoints", points @ [_, _, _]) => {
            let points = whole_points(c, points)?;
            let center = circumcenter(&points)?;
            let squared = distance_squared(&center, &points[0])?;
            Some(Circle { center, radius: Radius::Squared(squared) })
        }
        ("Compass", points @ [_, _, _]) => {
            let points = whole_points(c, points)?;
            let squared = distance_squared(&points[0], &points[1])?;
            Some(Circle { center: points[2].clone(), radius: Radius::Squared(squared) })
        }
        ("CompassSegment", [Expr::Symbol(segment), center]) => {
            let Built::Segment { a, b } = &c.get(c.find(segment)?)?.definition else {
                return None;
            };
            let end = |id: &ObjectId| Some(Expr::symbol(c.get(*id)?.name.clone()));
            made_by(c, "Compass", &[end(a)?, end(b)?, center.clone()])
        }
        _ => None,
    }
}

fn is_point(c: &Construction, e: &Expr) -> bool {
    match e {
        Expr::Tuple(_) => true,
        Expr::Symbol(name) => {
            c.find(name).and_then(|id| c.get(id)).is_some_and(|o| o.kind == ObjectKind::Point)
        }
        Expr::Binary { .. } | Expr::Unary { .. } => plane_point(c, e).is_some(),
        _ => false,
    }
}

/// Punktet som tallpar. Et fritt punkt står med koordinatene slik de vises (`1.23`), ikke som
/// brøker.
fn point(c: &Construction, e: &Expr) -> Option<Expr> {
    if let Expr::Symbol(name) = e
        && let Built::FreePoint { x, y } = &c.get(c.find(name)?)?.definition
    {
        return Some(Expr::Tuple(vec![written(*x)?, written(*y)?]));
    }
    plane_point(c, e)
}

/// Punktene med tall. Et desimaltall kan gi et avrundet svar der raden ikke viser det, så da står
/// tallene i figuren.
fn whole_points(c: &Construction, args: &[Expr]) -> Option<Vec<Expr>> {
    let points = args.iter().map(|a| plane_point(c, a)).collect::<Option<Vec<_>>>()?;
    points.iter().all(|p| only_written_numbers(p) && !setika_cas::has_decimal(p)).then_some(points)
}
