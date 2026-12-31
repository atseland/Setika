//! Boksen rundt det som vises i rommet, til «ramme inn alt» når 3D-visningen åpnes.

use setika_space::{Point3, Vec3};

use super::value::{Solid, SpaceValue, lift};
use crate::expression::GeoEnv;
use crate::{Construction, GeoObject, GeoValue, Shape, graph};

/// Minste og største hjørne av boksen rundt punktene.
fn corners(points: &[Point3]) -> Option<(Vec3, Vec3)> {
    let first = *points.first()?;
    Some(points.iter().fold((first, first), |(lo, hi), p| {
        (
            Vec3::new(lo.x.min(p.x), lo.y.min(p.y), lo.z.min(p.z)),
            Vec3::new(hi.x.max(p.x), hi.y.max(p.y), hi.z.max(p.z)),
        )
    }))
}

/// Terningen om `center` med halv side `radius`: rommer en kule eller en sirkel om punktet.
fn around(out: &mut Vec<Point3>, center: Point3, radius: f64) {
    let r = Vec3::new(radius, radius, radius);
    out.push(center - r);
    out.push(center + r);
}

/// Punktene som avgrenser verdien. Linjer og plan har ingen ende og gir bare et punkt de går
/// gjennom (planet ingen); flater regnes ut av boksen og gir ingen, og kurver
/// tas med av [`curve`].
fn anchors(value: &SpaceValue, out: &mut Vec<Point3>) {
    match value {
        SpaceValue::Point(p) => out.push(*p),
        SpaceValue::Vector { start, end } => out.extend([*start, *end]),
        SpaceValue::Line(line) => out.push(line.point),
        SpaceValue::Segment { a, b } => out.extend([*a, *b]),
        SpaceValue::Sphere(s) => around(out, s.center, s.radius),
        SpaceValue::Circle(c) => around(out, c.center, c.radius),
        SpaceValue::Polygon(points) => out.extend(points.iter().copied()),
        SpaceValue::Solid(Solid::Polyhedron(p)) => out.extend(p.vertices.iter().copied()),
        SpaceValue::Solid(Solid::Cylinder(c)) => {
            around(out, c.base, c.radius);
            around(out, c.base + c.axis, c.radius);
        }
        SpaceValue::Solid(Solid::Cone(c)) => {
            around(out, c.base, c.radius);
            out.push(c.base + c.axis);
        }
        SpaceValue::Plane(_) | SpaceValue::Surface | SpaceValue::Curve => {}
    }
}

/// Punktene på en vektorfunksjon i rommet.
fn curve(c: &Construction, object: &GeoObject, out: &mut Vec<Point3>) {
    let env = GeoEnv::new(&c.state);
    let Some(expr) = object.effective_expr() else { return };
    let Some(kind) = super::kind3(&c.state, expr, &env) else { return };
    let Some((components, param, range)) = super::curve3(expr, &kind, &env) else { return };
    let points = graph::reach::frame(&|t| super::curve_at(components, param, &env, t), range);
    out.extend(points.into_iter().map(|[x, y, z]| Vec3::new(x, y, z)));
}

/// Planobjektene ligger i xy-planet (`lift`).
fn flat(shape: &Shape, out: &mut Vec<Point3>) {
    match shape {
        Shape::Point { position } => out.push(lift(*position)),
        Shape::Line { point, .. } => out.push(lift(*point)),
        Shape::Ray { origin, .. } => out.push(lift(*origin)),
        Shape::Segment { from, to } | Shape::Vector { from, to } => {
            out.extend([lift(*from), lift(*to)]);
        }
        Shape::Circle { center, radius } => around(out, lift(*center), *radius),
        Shape::Polygon { points } => out.extend(points.iter().map(|p| lift(*p))),
        _ => {}
    }
}

impl Construction {
    /// Boksen (minste og største hjørne) rundt alt som vises i rommet og har en ende; `None`
    /// uten noe slikt. Linjer og plan teller bare med et punkt de går gjennom.
    pub fn space_extent(&self) -> Option<(Vec3, Vec3)> {
        let mut points = Vec::new();
        for primitive in self.primitives() {
            flat(&primitive.shape, &mut points);
        }
        for object in self.objects().filter(|o| self.is_shown(o.id) && o.value.is_defined()) {
            if let GeoValue::Space(value) = &object.value {
                anchors(value, &mut points);
                if matches!(value, SpaceValue::Curve) {
                    curve(self, object, &mut points);
                }
            }
            let env = GeoEnv::new(&self.state);
            let ground = graph::curve_points(&self.state, object, &env);
            points.extend(ground.into_iter().map(lift));
        }
        points.retain(|p| p.is_finite());
        corners(&points)
    }
}
