//! Målinger i rommet: `Avstand`, `Vinkel`, `Volum`, `Overflate` og de andre målefunksjonene brukt
//! på 3D-objekter.

use setika_expr::Expr;
use setika_expr::commands::{self, Op};
use setika_space::{
    Plane, Point3, Sphere, Vec3, angle_between, angle_line_line, angle_line_plane,
    angle_plane_plane, distance_line_line, distance_plane_plane, distance_point_plane,
};

use super::command::is_space_argument;
use super::value::{self, SpaceValue, Straight};
use crate::construction::State;
use crate::expression::Hook;
use crate::{GeoValue, ObjectKind};

fn is_point(k: ObjectKind) -> bool {
    matches!(k, ObjectKind::Point | ObjectKind::Point3)
}

fn is_straight(k: ObjectKind) -> bool {
    k.is_straight() || matches!(k, ObjectKind::Line3 | ObjectKind::Segment3)
}

/// Gjelder målingen rommet?
pub(crate) fn involves_space(hook: Hook, kinds: &[ObjectKind]) -> bool {
    matches!(hook, Hook::Volume | Hook::SurfaceArea) || kinds.iter().any(|k| k.is_space())
}

/// Kan målingen brukes på objekter av disse typene?
pub(crate) fn accepts(hook: Hook, kinds: &[ObjectKind]) -> bool {
    use ObjectKind as K;
    match (hook, kinds) {
        (Hook::X | Hook::Y | Hook::Z, [k]) => matches!(k, K::Point3 | K::Vector3),
        // En kule måles mot punkter, linjer, plan og andre kuler (E61 (1)).
        (Hook::Distance, [K::Sphere, b]) | (Hook::Distance, [b, K::Sphere]) => {
            is_point(*b) || is_straight(*b) || matches!(b, K::Plane | K::Sphere)
        }
        (Hook::Distance, [a, b]) => {
            let ok = |k: K| is_point(k) || is_straight(k) || k == K::Plane;
            ok(*a) && ok(*b)
        }
        (Hook::Angle, [a, b, c]) => [a, b, c].iter().all(|k| is_point(**k)),
        (Hook::Angle, [a, b]) => {
            let ok = |k: K| matches!(k, K::Vector | K::Vector3 | K::Plane) || is_straight(k);
            // Som i planet (T4-C-2, E38 (18)): to linjestykker eller stråler fra samme hjørne kan
            // stå med en stump vinkel mellom seg, og den spisse ville sett riktig ut. Uten en hel
            // linje eller et plan avvises de; vinkelen i hjørnet er `Vinkel(B, A, C)`.
            let whole = |k: K| matches!(k, K::Line | K::Line3 | K::Plane);
            let piece = |k: K| is_straight(k) && !whole(k);
            ok(*a) && ok(*b) && (!(piece(*a) || piece(*b)) || whole(*a) || whole(*b))
        }
        // To retninger, der planet har retningen til normalen sin.
        (Hook::IsParallel | Hook::IsPerpendicular, [a, b]) => [a, b]
            .iter()
            .all(|k| matches!(k, K::Vector | K::Vector3 | K::Plane) || is_straight(**k)),
        (Hook::Area | Hook::Perimeter, [k]) => matches!(k, K::Polygon3 | K::Circle3),
        (Hook::Radius, [k]) => matches!(k, K::Sphere | K::Circle3),
        (Hook::Length, [k]) => matches!(k, K::Segment3 | K::Vector3),
        (Hook::Volume | Hook::SurfaceArea, [k]) => matches!(k, K::Solid | K::Sphere),
        _ => false,
    }
}

/// Er kallet en vinkel mellom objekter i rommet? Slike tall vises som vinkler.
pub(super) fn is_angle(state: &State, name: &str, args: &[Expr]) -> bool {
    commands::named(name).any(|c| c.op == Op::Measure(Hook::Angle))
        && args.iter().any(|a| is_space_argument(state, a))
}

/// Et av de tre objektene avstander og vinkler måles mellom.
enum Thing {
    Point(Point3),
    Vector(Vec3),
    Straight(Straight),
    Plane(Plane),
}

fn thing(v: &GeoValue) -> Option<Thing> {
    value::point(v)
        .map(Thing::Point)
        .or_else(|| value::vector(v).map(Thing::Vector))
        .or_else(|| value::straight(v).map(Thing::Straight))
        .or_else(|| value::plane(v).map(Thing::Plane))
}

/// Avstanden fra punktet til den delen av linjen `s` dekker (linje, stråle eller linjestykke).
fn point_straight(p: Point3, s: &Straight) -> f64 {
    let t = s.line.parameter_of(p).clamp(s.min, s.max);
    p.distance(s.line.at(t))
}

/// Minste avstand fra den delen av linjen `s` dekker til planet. Er stykket på begge sider av
/// planet eller berører det, er avstanden 0.
fn straight_plane(s: &Straight, plane: &Plane) -> f64 {
    // Den signerte avstanden er lineær i parameteren: f(t) = f0 + k·t.
    let f0 = plane.signed_distance(s.line.point);
    let k = plane.normal.dot(s.line.dir) / plane.normal.length();
    if k.abs() <= 1e-12 * s.line.dir.length() {
        return f0.abs();
    }
    // Nullpunktet t0 ligger i intervallet: stykket treffer planet. Ellers er nærmeste punkt
    // endepunktet nærmest t0 (alltid endelig, siden t0 er det).
    let t0 = -f0 / k;
    if (s.min..=s.max).contains(&t0) {
        return 0.0;
    }
    let t = t0.clamp(s.min, s.max);
    (f0 + k * t).abs()
}

/// Minste avstand mellom de delene av to linjer `s` og `r` dekker.
///
/// Avstanden som funksjon av de to parameterne er konveks, så minimum ligger enten der de to
/// linjenes nærmeste punkter ligger innenfor begge intervallene, eller på kanten: da er ett av
/// endepunktene det ene punktet.
fn straight_straight(s: &Straight, r: &Straight) -> f64 {
    let mut best = f64::INFINITY;
    if !setika_space::parallel(s.line.dir, r.line.dir) {
        let n = s.line.dir.cross(r.line.dir);
        let w = r.line.point - s.line.point;
        let a = w.cross(r.line.dir).dot(n) / n.length_squared();
        let b = w.cross(s.line.dir).dot(n) / n.length_squared();
        if (s.min..=s.max).contains(&a) && (r.min..=r.max).contains(&b) {
            best = s.line.at(a).distance(r.line.at(b));
        }
    }
    for (from, to) in [(s, r), (r, s)] {
        for t in [from.min, from.max] {
            if t.is_finite() {
                best = best.min(point_straight(from.line.at(t), to));
            }
        }
    }
    if best.is_finite() { best } else { distance_line_line(&s.line, &r.line) }
}

/// Avstanden fra kuleflaten til et punkt, et plan eller en annen kuleflate: 0 når de møtes.
fn sphere_distance(s: &Sphere, other: &GeoValue) -> Option<f64> {
    if let Some(t) = value::sphere(other) {
        let d = s.center.distance(t.center);
        // Utenfor hverandre, eller den ene inni den andre.
        return Some(
            (d - s.radius - t.radius)
                .max(s.radius.max(t.radius) - s.radius.min(t.radius) - d)
                .max(0.0),
        );
    }
    Some(match thing(other)? {
        Thing::Point(p) => (p.distance(s.center) - s.radius).abs(),
        Thing::Plane(e) => (distance_point_plane(s.center, &e) - s.radius).max(0.0),
        // Avstanden fra sentrum varierer mellom den korteste og den lengste over den delen av
        // linjen som er med; ligger radien mellom dem, møter linjen kuleflaten.
        Thing::Straight(l) => {
            let near = point_straight(s.center, &l);
            let far =
                [l.min, l.max]
                    .iter()
                    .map(|t| {
                        if t.is_finite() { s.center.distance(l.line.at(*t)) } else { f64::INFINITY }
                    })
                    .fold(0.0, f64::max);
            (near - s.radius).max(s.radius - far).max(0.0)
        }
        _ => return None,
    })
}

/// Linjer, stråler og linjestykker måles med den delen de faktisk dekker (L3-G-1).
fn distance(a: &GeoValue, b: &GeoValue) -> Option<f64> {
    use Thing as T;
    if let Some(s) = value::sphere(a) {
        return sphere_distance(&s, b);
    }
    if let Some(s) = value::sphere(b) {
        return sphere_distance(&s, a);
    }
    Some(match (thing(a)?, thing(b)?) {
        (T::Point(p), T::Point(q)) => p.distance(q),
        (T::Point(p), T::Straight(s)) | (T::Straight(s), T::Point(p)) => point_straight(p, &s),
        (T::Point(p), T::Plane(e)) | (T::Plane(e), T::Point(p)) => distance_point_plane(p, &e),
        (T::Straight(s), T::Straight(r)) => straight_straight(&s, &r),
        (T::Straight(s), T::Plane(e)) | (T::Plane(e), T::Straight(s)) => straight_plane(&s, &e),
        (T::Plane(e), T::Plane(f)) => distance_plane_plane(&e, &f),
        _ => return None,
    })
}

fn angle(values: &[&GeoValue]) -> Option<f64> {
    use Thing as T;
    match values {
        [a, v, c] => {
            let v = value::point(v)?;
            angle_between(value::point(a)? - v, value::point(c)? - v)
        }
        [a, b] => Some(match (thing(a)?, thing(b)?) {
            (T::Vector(u), T::Vector(v)) => angle_between(u, v)?,
            (T::Straight(s), T::Straight(r)) => angle_line_line(&s.line, &r.line),
            (T::Straight(s), T::Plane(e)) | (T::Plane(e), T::Straight(s)) => {
                angle_line_plane(&s.line, &e)
            }
            (T::Plane(e), T::Plane(f)) => angle_plane_plane(&e, &f),
            (T::Vector(u), T::Plane(e)) | (T::Plane(e), T::Vector(u)) => {
                angle_line_plane(&setika_space::Line3::new(e.anchor(), u).ok()?, &e)
            }
            (T::Vector(u), T::Straight(s)) | (T::Straight(s), T::Vector(u)) => {
                angle_line_line(&setika_space::Line3::new(s.line.point, u).ok()?, &s.line)
            }
            _ => return None,
        }),
        _ => None,
    }
}

/// Er de to så nær parallelle (`ErParallell`) eller vinkelrette (`ErVinkelrett`) at flyttallene ikke
/// skiller dem? Et plan regnes med normalen: et plan og en linje er parallelle når normalen står
/// vinkelrett på linjen. `None` for en nullvektor.
pub(crate) fn directed(hook: Hook, a: &GeoValue, b: &GeoValue) -> Option<bool> {
    // Retningen, og om den er en normal.
    let direction = |v: &GeoValue| {
        Some(match thing(v)? {
            Thing::Vector(u) => (u, false),
            Thing::Straight(s) => (s.line.dir, false),
            Thing::Plane(e) => (e.normal, true),
            Thing::Point(_) => return None,
        })
    };
    let ((u, first), (v, second)) = (direction(a)?, direction(b)?);
    let size = u.length() * v.length();
    if size == 0.0 {
        return None;
    }
    // Samme toleranse som i planet.
    Some(match (hook == Hook::IsParallel) == (first == second) {
        true => u.cross(v).length() <= 1e-9 * size,
        false => u.dot(v).abs() <= 1e-9 * size,
    })
}

/// Utfør en måling [`accepts`] har godtatt.
pub(crate) fn apply(hook: Hook, values: &[&GeoValue]) -> Option<f64> {
    use SpaceValue as S;
    let space = |v: &GeoValue| match v {
        GeoValue::Space(s) => Some(s.clone()),
        _ => None,
    };
    let one = || space(values.first()?);
    match hook {
        Hook::Distance => distance(values.first()?, values.get(1)?),
        Hook::Angle => angle(values),
        Hook::X | Hook::Y | Hook::Z => {
            let v = values.first()?;
            let p = value::vector(v).or_else(|| value::point(v))?;
            Some(match hook {
                Hook::X => p.x,
                Hook::Y => p.y,
                _ => p.z,
            })
        }
        Hook::Volume => match one()? {
            S::Solid(s) => Some(s.volume()),
            S::Sphere(s) => Some(s.volume()),
            _ => None,
        },
        Hook::SurfaceArea => match one()? {
            S::Solid(s) => Some(s.surface_area()),
            S::Sphere(s) => Some(s.area()),
            _ => None,
        },
        Hook::Area => match one()? {
            S::Circle(c) => Some(c.area()),
            S::Polygon(p) => super::corners::space_polygon_area(&p),
            _ => None,
        },
        Hook::Perimeter => match one()? {
            S::Circle(c) => Some(c.circumference()),
            S::Polygon(p) => setika_space::Polygon3::new(p).ok().map(|p| p.perimeter()),
            _ => None,
        },
        Hook::Radius => match one()? {
            S::Sphere(s) => Some(s.radius),
            S::Circle(c) => Some(c.radius),
            _ => None,
        },
        Hook::Length => match one()? {
            S::Segment { a, b } => Some(a.distance(b)),
            S::Vector { start, end } => Some(start.distance(end)),
            _ => None,
        },
        Hook::Slope => None,
        // Avgjøres med tallene slik de er skrevet, før flyttallene måles (`expression/directed.rs`).
        Hook::IsParallel | Hook::IsPerpendicular => None,
        // Vektorregningen gjelder planet.
        Hook::Dot | Hook::Cross => None,
    }
}
