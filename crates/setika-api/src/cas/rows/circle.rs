//! Sirkelen slik den er laget: sentrum og radius som uttrykk motoren regner eksakt med. Raden som
//! viser likningen, `Areal`, `Avstand`, `Sentrum` og `Skjæring` leser alle sirkelen her, så de kan
//! ikke ha hver sin eksakte form. Eier ikke utregningen eller visningen.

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
pub(crate) struct Circle {
    pub center: Expr,
    radius: Radius,
}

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
}

/// Sirkelen `object` er laget som. `None` når den ikke er laget av en av kommandoene
/// ([`of_call`]), eller noe den bygger på, ikke har eksakt form.
pub(crate) fn of_object(c: &Construction, object: &GeoObject) -> Option<Circle> {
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
    if let Radius::Squared(squared) = &circle.radius {
        let GeoValue::Circle { center, radius } = &object.value else { return None };
        let Expr::Tuple(m) = &circle.center else { return None };
        let fits = close(c, &m[0], center.x)
            && close(c, &m[1], center.y)
            && close(c, squared, radius * radius);
        fits.then_some(())?;
    }
    Some(circle)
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
