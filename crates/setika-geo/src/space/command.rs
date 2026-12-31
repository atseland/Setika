//! 3D-kommandoene (`Plan(A, B, C)`, `Kule(M, 2)`, `Prisme(poly1, 3)`): typesjekk og utregning.
//! Argumentene er objektnavn, punkter skrevet rett ut (`(1, 2, 3)`) eller tall.

use setika_expr::msg;
use std::collections::BTreeSet;

use setika_expr::commands::{self, Op, Owner, SpaceOp};
use setika_expr::{Expr, Message, eval_f64, eval_number};
use setika_space::{
    Cone, Cylinder, Line3, LineLine, LinePlane, LineSphere, Plane, PlanePlane, PlaneSphere, Point3,
    Polygon3, Polyhedron, Regular, SpaceError, Sphere, Vec3, line_line, line_plane, line_sphere,
    plane_plane, plane_sphere,
};

use super::value::{self, Solid, SpaceValue, Straight};
use crate::construction::State;
use crate::expression::{self, Checked, GeoEnv};
use crate::{Dimension, GeoError, GeoValue, ObjectKind};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Cmd {
    Line,
    Segment,
    Vector,
    Point,
    Midpoint,
    Polygon,
    Normal,
    Plane,
    Sphere,
    Prism,
    Pyramid,
    Platonic(Regular),
    Cylinder,
    Cone,
    Intersect,
}

/// Operasjonen i kommandoregisteret ([`setika_expr::commands`]) som utføres her.
fn command(op: SpaceOp) -> Cmd {
    match op {
        SpaceOp::Line => Cmd::Line,
        SpaceOp::Segment => Cmd::Segment,
        SpaceOp::Vector => Cmd::Vector,
        SpaceOp::Point => Cmd::Point,
        SpaceOp::Midpoint => Cmd::Midpoint,
        SpaceOp::Polygon => Cmd::Polygon,
        SpaceOp::Normal => Cmd::Normal,
        SpaceOp::Intersect => Cmd::Intersect,
        SpaceOp::Plane => Cmd::Plane,
        SpaceOp::Sphere => Cmd::Sphere,
        SpaceOp::Prism => Cmd::Prism,
        SpaceOp::Pyramid => Cmd::Pyramid,
        SpaceOp::Cube => Cmd::Platonic(Regular::Cube),
        SpaceOp::Tetrahedron => Cmd::Platonic(Regular::Tetrahedron),
        SpaceOp::Octahedron => Cmd::Platonic(Regular::Octahedron),
        SpaceOp::Dodecahedron => Cmd::Platonic(Regular::Dodecahedron),
        SpaceOp::Icosahedron => Cmd::Platonic(Regular::Icosahedron),
        SpaceOp::Cylinder => Cmd::Cylinder,
        SpaceOp::Cone => Cmd::Cone,
    }
}

/// 3D-kommandoen med dette navnet.
fn lookup(name: &str) -> Option<Cmd> {
    match commands::find(Owner::Space, name)?.op {
        Op::Space(op) => Some(command(op)),
        _ => None,
    }
}

/// Deles navnet med plangeometrien? Da hører kallet til rommet bare når et av argumentene gjør
/// det.
fn shared(name: &str) -> bool {
    [Owner::Construction, Owner::Vector]
        .into_iter()
        .any(|owner| commands::find(owner, name).is_some())
}

/// Hører argumentet til rommet?
pub(super) fn is_space_argument(state: &State, arg: &Expr) -> bool {
    match arg {
        Expr::Symbol(name) => state.by_name(name).is_ok_and(|o| o.kind.is_space()),
        Expr::Tuple(items) => items.len() == 3,
        // En romkommando inne i en annen.
        Expr::Call { name, args } => find(state, name, args).is_some(),
        _ => false,
    }
}

/// Kommandoen kallet står for, hvis det er en 3D-kommando.
pub(super) fn find(state: &State, name: &str, args: &[Expr]) -> Option<Cmd> {
    let cmd = lookup(name)?;
    // I rommet er alle navn rommet har, romkommandoer, også de planet deler dem med: det finnes
    // ingen plankonstruksjoner å lese dem som.
    let in_space = state.dimension == Dimension::Space
        && commands::find(Owner::Space, name).is_some_and(|row| row.arity.accepts(args.len()));
    (!shared(name)
        || in_space
        || args.iter().any(|a| is_space_argument(state, a))
        // `Vektor(1, 2, 3)` er en vektor i rommet.
        || (cmd == Cmd::Vector
            && args.len() == 3
            && args.iter().all(|a| type_of(state, a) == Ty::Number)))
    .then_some(cmd)
    .filter(|_| !centre_name(name) || matches!(types(state, args)[..], [Ty::Sphere | Ty::Circle]))
}

/// Er `name` skrevet som sentrum (`Sentrum`, `Center`) og ikke som midtpunkt? I rommet er sentrum
/// bare midtpunktet i en kule eller en sirkel; for en linje eller et linjestykke svarer planet med
/// den vanlige feilen om argumentene (E61 (4)). `Midtpunkt` gjelder alt.
fn centre_name(name: &str) -> bool {
    commands::find(Owner::Construction, name)
        .is_some_and(|row| matches!(row.op, Op::Construction { tag: "Center", .. }))
}

/// Er kallet vektorkommandoen i rommet (`Vektor(1, 2, 3)`, `Vektor(A, B)`)?
pub(super) fn is_vector(state: &State, name: &str, args: &[Expr]) -> bool {
    find(state, name, args) == Some(Cmd::Vector)
}

/// Slaget argument.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Ty {
    Surface,
    Curve,
    Point,
    Vector,
    Straight,
    Plane,
    Sphere,
    Polygon,
    Circle,
    Solid,
    Number,
    Other,
}

fn type_of(state: &State, arg: &Expr) -> Ty {
    use ObjectKind as K;
    match arg {
        Expr::Symbol(name) => match state.by_name(name).map(|o| super::kind_of(o.kind, &o.value)) {
            Ok(K::Point | K::Point3) => Ty::Point,
            Ok(K::Vector | K::Vector3) => Ty::Vector,
            Ok(K::Line | K::Segment | K::Ray | K::Line3 | K::Segment3) => Ty::Straight,
            Ok(K::Surface) => Ty::Surface,
            Ok(K::Curve3) => Ty::Curve,
            Ok(K::Plane) => Ty::Plane,
            Ok(K::Sphere) => Ty::Sphere,
            Ok(K::Polygon | K::Polygon3) => Ty::Polygon,
            Ok(K::Circle | K::Circle3) => Ty::Circle,
            Ok(K::Solid) => Ty::Solid,
            Ok(K::Number | K::Angle) => Ty::Number,
            Ok(_) => Ty::Other,
            // Ukjente navn meldes av talltolkningen.
            Err(_) => Ty::Number,
        },
        Expr::Tuple(items) if (2..=3).contains(&items.len()) => Ty::Point,
        // En skrevet likning er en form i rommet: `x = 1` er et plan.
        Expr::Equation { .. } => match super::shaped_kind(state, arg) {
            // Tallene i likningen avgjør om flaten er en kule.
            Some(ObjectKind::Surface) => {
                match super::evaluate(state, ObjectKind::Surface, arg).map(GeoValue::Space) {
                    Some(value) => ty_of_kind(super::kind_of(ObjectKind::Surface, &value)),
                    None => Ty::Surface,
                }
            }
            Some(kind) => ty_of_kind(kind),
            None => Ty::Number,
        },
        Expr::Call { .. } if let Some((.., kind)) = inner(state, arg) => ty_of_kind(kind),
        // En kurve skrevet rett inn (`Kurve((t, t^2, t), t, 0, 3)`).
        Expr::Call { .. } if super::shaped_kind(state, arg) == Some(K::Curve3) => Ty::Curve,
        // Et regnestykke med punkter og vektorer (`2*v`, `A + v`) er punktet eller vektoren det gir.
        _ => match crate::vectors::check(state, arg) {
            Some(Ok(Checked { kind: K::Point | K::Point3, .. })) => Ty::Point,
            Some(Ok(Checked { kind: K::Vector | K::Vector3, .. })) => Ty::Vector,
            _ => Ty::Number,
        },
    }
}

/// Er argumentet et linjestykke?
fn is_segment(state: &State, arg: &Expr) -> bool {
    use ObjectKind as K;
    let kind = match arg {
        Expr::Symbol(name) => state.by_name(name).ok().map(|o| o.kind),
        _ => inner(state, arg).map(|(.., kind)| kind),
    };
    matches!(kind, Some(K::Segment | K::Segment3))
}

/// Typene av argumentene slik kommandoen leser dem: der den tar en lengde (radien, høyden,
/// sidekanten), står et linjestykke for lengden sin, som i `Sirkel(P, s)` i planet.
fn read_types(state: &State, cmd: Cmd, args: &[Expr]) -> Vec<Ty> {
    let mut tys = types(state, args);
    let takes_length = matches!(
        cmd,
        Cmd::Sphere | Cmd::Prism | Cmd::Pyramid | Cmd::Platonic(_) | Cmd::Cylinder | Cmd::Cone
    );
    if let (true, Some(arg), Some(ty)) = (takes_length, args.last(), tys.last_mut())
        && *ty == Ty::Straight
        && is_segment(state, arg)
    {
        *ty = Ty::Number;
    }
    tys
}

/// Kommandoen et kall inne i en annen romkommando står for, og typen den gir. Der hører også de
/// delte navnene til rommet, så `Plan(A, Linje(B, C))` virker for punkter i planet også.
fn inner<'a>(state: &State, arg: &'a Expr) -> Option<(Cmd, &'a [Expr], ObjectKind)> {
    let Expr::Call { name, args } = arg else { return None };
    let cmd = lookup(name)?;
    let kind = signature(cmd, &read_types(state, cmd, args))?;
    Some((cmd, args, kind))
}

fn ty_of_kind(kind: ObjectKind) -> Ty {
    use ObjectKind as K;
    match kind {
        K::Point3 => Ty::Point,
        K::Vector3 => Ty::Vector,
        K::Line3 | K::Segment3 => Ty::Straight,
        K::Surface => Ty::Surface,
        K::Plane => Ty::Plane,
        K::Sphere => Ty::Sphere,
        K::Polygon3 => Ty::Polygon,
        K::Circle3 => Ty::Circle,
        K::Solid => Ty::Solid,
        _ => Ty::Other,
    }
}

/// Typen og foreldrene til et nøstet kall, brukt av målefunksjonene. `None` når uttrykket ikke er
/// en romkommando.
pub(super) fn check_nested(state: &State, arg: &Expr) -> Option<Result<Checked, GeoError>> {
    let Expr::Call { name, args } = arg else { return None };
    find(state, name, args).map(|cmd| check(state, cmd, args))
}

/// Verdien av et nøstet kall.
pub(super) fn evaluate_nested(state: &State, arg: &Expr) -> Option<(ObjectKind, GeoValue)> {
    let (cmd, args, kind) = inner(state, arg)?;
    let value = evaluate(state, cmd, args).map_or(GeoValue::Undefined, GeoValue::Space);
    Some((kind, value))
}

fn types(state: &State, args: &[Expr]) -> Vec<Ty> {
    args.iter().map(|a| type_of(state, a)).collect()
}

/// Typen kommandoen gir for disse argumentene.
fn signature(cmd: Cmd, tys: &[Ty]) -> Option<ObjectKind> {
    use ObjectKind as K;
    use Ty as T;
    let points = |t: &[Ty]| t.iter().all(|t| *t == T::Point);
    Some(match (cmd, tys) {
        (Cmd::Line, [T::Point, T::Point | T::Vector | T::Straight]) => K::Line3,
        (Cmd::Point, [T::Point | T::Vector]) => K::Point3,
        (Cmd::Segment, [T::Point, T::Point]) => K::Segment3,
        (Cmd::Vector, [T::Point] | [T::Point, T::Point]) => K::Vector3,
        (Cmd::Vector, [T::Number, T::Number, T::Number]) => K::Vector3,
        (Cmd::Midpoint, [T::Point, T::Point] | [T::Straight | T::Sphere | T::Circle]) => K::Point3,
        (Cmd::Polygon, t) if t.len() >= 3 && points(t) => K::Polygon3,
        (Cmd::Normal, [T::Point, T::Plane] | [T::Plane, T::Point]) => K::Line3,
        (Cmd::Plane, [T::Point, T::Point, T::Point] | [T::Plane]) => K::Plane,
        (Cmd::Plane, [T::Point, T::Vector | T::Straight | T::Plane]) => K::Plane,
        (Cmd::Sphere, [T::Point, T::Point | T::Number]) => K::Sphere,
        (Cmd::Prism | Cmd::Pyramid, [T::Polygon, T::Point | T::Number]) => K::Solid,
        (Cmd::Prism | Cmd::Pyramid, [base @ .., T::Point | T::Number])
            if base.len() >= 3 && points(base) =>
        {
            K::Solid
        }
        (Cmd::Platonic(_), [T::Point, T::Point | T::Number] | [T::Point, T::Point, T::Point]) => {
            K::Solid
        }
        (Cmd::Cylinder | Cmd::Cone, [T::Point, T::Point, T::Number] | [T::Circle, T::Number]) => {
            K::Solid
        }
        (Cmd::Intersect, [T::Straight, T::Straight]) => K::Point3,
        (Cmd::Intersect, [T::Straight, T::Plane] | [T::Plane, T::Straight]) => K::Point3,
        (
            Cmd::Intersect,
            [T::Curve, T::Plane | T::Surface | T::Curve]
            | [T::Plane | T::Surface, T::Curve]
            | [T::Curve, T::Plane | T::Surface | T::Curve, T::Number]
            | [T::Plane | T::Surface, T::Curve, T::Number],
        ) => K::Point3,
        (Cmd::Intersect, [T::Plane, T::Plane]) => K::Line3,
        (Cmd::Intersect, [T::Plane, T::Plane, T::Plane]) => K::Point3,
        (Cmd::Intersect, [T::Plane, T::Sphere] | [T::Sphere, T::Plane]) => K::Circle3,
        (Cmd::Intersect, [T::Straight, T::Sphere, T::Number]) => K::Point3,
        (Cmd::Intersect, [T::Sphere, T::Straight, T::Number]) => K::Point3,
        _ => return None,
    })
}

pub(super) fn curve_intersection(state: &State, args: &[Expr]) -> bool {
    matches!(
        types(state, args).as_slice(),
        [Ty::Curve, Ty::Plane | Ty::Surface | Ty::Curve] | [Ty::Plane | Ty::Surface, Ty::Curve]
    )
}

/// Uten løsningsnummer får hvert treff en egen definisjon.
pub(super) fn solution_count(state: &State, name: &str, args: &[Expr]) -> Option<i64> {
    if find(state, name, args) != Some(Cmd::Intersect) {
        return None;
    }
    match types(state, args).as_slice() {
        [Ty::Straight, Ty::Sphere] | [Ty::Sphere, Ty::Straight] => Some(2),
        [Ty::Curve, Ty::Plane | Ty::Surface | Ty::Curve] | [Ty::Plane | Ty::Surface, Ty::Curve] => {
            let hits = curve_hits(&arguments(state, args)).unwrap_or_default();
            Some(hits.len().max(1) as i64)
        }
        _ => None,
    }
}

// Newton i normaliserte parameterintervaller. For to kurver brukes minste kvadrater.
// Avvis rangtap langs sammenfallende kurver og sjekk alltid avstanden i rommet.
fn param_hits(
    a: &dyn Fn(f64) -> Vec3,
    t: [f64; 2],
    u: [f64; 2],
    v: Option<[f64; 2]>,
    b: &dyn Fn(f64, f64) -> Vec3,
    keep: &dyn Fn(f64, f64) -> bool,
) -> Vec<Point3> {
    let val = |[l, h]: [f64; 2], r: f64| l + (h - l) * r;
    let point = |r: f64| a(val(t, r));
    let residual = |[x, y, z]: [f64; 3]| point(x) - b(val(u, y), v.map_or(0., |r| val(r, z)));
    let mut hits = Vec::<(f64, Point3)>::new();
    let m = if v.is_some() { 6 } else { 14 };
    let seed = |i: i32| f64::from(i) / f64::from(m);
    for i in 0..=m {
        for j in 0..=m {
            for k in 0..=if v.is_some() { m } else { 0 } {
                let mut r = [seed(i), seed(j), seed(k)];
                for _ in 0..32 {
                    let f = residual(r);
                    if !f.length().is_finite() {
                        break;
                    }
                    let diff = |idx: usize| {
                        let mut l = r;
                        let mut h = r;
                        let step = 1e-5;
                        if r[idx] < step || r[idx] > 1. - step {
                            let d = if r[idx] < step { step } else { -step };
                            l[idx] += d;
                            h[idx] += 2. * d;
                            let first = residual(l) - f;
                            let tangent = first * 4. - (residual(h) - f);
                            if tangent.length() < 1e-6 * first.length() {
                                return Vec3::new(0., 0., 0.);
                            }
                            return tangent / (2. * d);
                        }
                        l[idx] -= step;
                        h[idx] += step;
                        (residual(h) - residual(l)) / (2. * step)
                    };
                    let (x, y) = (diff(0), diff(1));
                    let z = if v.is_some() { diff(2) } else { x.cross(y) };
                    let det = x.dot(y.cross(z));
                    if !det.is_finite() || det.abs() <= 1e-7 * x.length() * y.length() * z.length()
                    {
                        break;
                    }
                    let delta = [
                        f.dot(y.cross(z)) / det,
                        f.dot(z.cross(x)) / det,
                        if v.is_some() { f.dot(x.cross(y)) / det } else { 0. },
                    ];
                    if f.length() < 1e-8 && delta.iter().all(|d| d.abs() < 1e-9) {
                        let p = point(r[0]);
                        if keep(val(t, r[0]), val(u, r[1]))
                            && !hits.iter().any(|(_, q)| q.distance(p) < 1e-7)
                        {
                            hits.push((r[0], p));
                        }
                        break;
                    }
                    let next = std::array::from_fn(|d| (r[d] - delta[d]).clamp(0., 1.));
                    if next.map(f64::to_bits) == r.map(f64::to_bits) {
                        break;
                    }
                    r = next;
                }
            }
        }
    }
    hits.sort_by(|a, b| a.0.total_cmp(&b.0));
    hits.into_iter().map(|(_, p)| p).collect()
}

fn curve_hits(a: &Args<'_>) -> Option<Vec<Point3>> {
    let i = usize::from(type_of(a.state, &a.args[0]) != Ty::Curve);
    let expr = match &a.args[i] {
        Expr::Symbol(name) => a.state.by_name(name).ok()?.effective_expr()?,
        written => written,
    };
    let env = GeoEnv::new(a.state);
    let Kind3::ParametricCurve { components, param, range } = super::kind3(a.state, expr, &env)?
    else {
        return None;
    };
    let (lo, hi) = match range {
        Some([lo, hi]) => (eval_f64(&lo, &env).ok()?, eval_f64(&hi, &env).ok()?),
        None => setika_space::Quality::default().curve_range,
    };
    if !(lo.is_finite() && hi.is_finite() && lo < hi) {
        return None;
    }
    // Et treff på en åpen grense er utenfor definisjonsmengden.
    let inside = |s: f64, [l, h]: [f64; 2], [low, high]: [bool; 2]| {
        let edge = 1e-7 * (h - l);
        !(low && s - l < edge || high && h - s < edge)
    };
    let open = expression::open_ends(expr);
    let at = |t| {
        let bound = BindVar { name: &param, value: t, parent: &env };
        let [x, y, z] = components.each_ref().map(|c| eval_f64(c, &bound).unwrap_or(f64::NAN));
        Vec3::new(x, y, z)
    };
    use setika_expr::BindVar;
    use setika_space::Kind3;
    let other = &a.args[1 - i];
    let distance: Box<dyn Fn(f64) -> f64 + '_> = if let Some(plane) = a.plane(1 - i) {
        Box::new(move |t| plane.signed_distance(at(t)))
    } else {
        let rhs = match other {
            Expr::Symbol(n) => a.state.by_name(n).ok()?.effective_expr()?,
            _ => other,
        };
        let interval = |[l, h]: [Expr; 2]| {
            let l = eval_f64(&l, &env).ok()?;
            let h = eval_f64(&h, &env).ok()?;
            (l.is_finite() && h.is_finite() && l < h).then_some([l, h])
        };
        let parent = &env;
        match super::kind3(a.state, rhs, parent)? {
            Kind3::FunctionSurface { z, vars } => Box::new(move |t| {
                let p = at(t);
                let x = BindVar { name: &vars[0], value: p.x, parent };
                let y = BindVar { name: &vars[1], value: p.y, parent: &x };
                p.z - eval_f64(&z, &y).unwrap_or(f64::NAN)
            }),
            Kind3::ImplicitSurface(f) => Box::new(move |t| {
                let p = at(t);
                let x = BindVar { name: "x", value: p.x, parent };
                let y = BindVar { name: "y", value: p.y, parent: &x };
                let z = BindVar { name: "z", value: p.z, parent: &y };
                eval_f64(&f, &z).unwrap_or(f64::NAN)
            }),
            Kind3::ParametricCurve { components: c, param: s, range: Some(r) } => {
                let other = interval(r)?;
                let other_open = expression::open_ends(rhs);
                return Some(param_hits(
                    &at,
                    [lo, hi],
                    other,
                    None,
                    &|u, _| {
                        let bind = BindVar { name: &s, value: u, parent };
                        Vec3::from(c.each_ref().map(|e| eval_f64(e, &bind).unwrap_or(f64::NAN)))
                    },
                    &|t, u| inside(t, [lo, hi], open) && inside(u, other, other_open),
                ));
            }
            Kind3::ParametricSurface { components: c, params, ranges: Some([r, s]) } => {
                return Some(param_hits(
                    &at,
                    [lo, hi],
                    interval(r)?,
                    Some(interval(s)?),
                    &|u, v| {
                        let first = BindVar { name: &params[0], value: u, parent };
                        let second = BindVar { name: &params[1], value: v, parent: &first };
                        Vec3::from(c.each_ref().map(|e| eval_f64(e, &second).unwrap_or(f64::NAN)))
                    },
                    &|t, _| inside(t, [lo, hi], open),
                ));
            }
            _ => return None,
        }
    };
    // Varier avstanden mellom prøvene så en periodisk kurve ikke alltid treffes i samme fase.
    if (0..=16).all(|k| distance(lo + (hi - lo) * (f64::from(k) / 16.0).powf(1.5)).abs() < 1e-12) {
        return None;
    }
    let roots = setika_num::roots_in_checked(&distance, lo, hi, &|_| false);
    let mut hits = Vec::new();
    for t in roots.points {
        let p = at(t);
        if distance(t).abs() < 1e-7
            && inside(t, [lo, hi], open)
            && !hits.iter().any(|q: &Point3| q.distance(p) < 1e-8)
        {
            hits.push(p);
        }
    }
    Some(hits)
}

pub(super) fn check(state: &State, cmd: Cmd, args: &[Expr]) -> Result<Checked, GeoError> {
    let tys = types(state, args);
    // `Plan(x^2 + y^2 + z^2 = 4)`: en likning som ikke er av første grad, er ikke et plan (E61 (9b)).
    if let (Cmd::Plane, [Expr::Equation { .. }], [ty]) = (cmd, args, tys.as_slice())
        && *ty != Ty::Plane
    {
        return Err(GeoError::InvalidDefinition(msg!("space.planeEquation")));
    }
    let mut parents = BTreeSet::new();
    for (arg, ty) in args.iter().zip(&tys) {
        // Det indre kallet sjekkes for seg, og foreldrene hans blir våre. Det samme gjelder en
        // skrevet likning, som leses i rommet.
        if let Some(nested) = match arg {
            Expr::Call { name, args } => inner(state, arg)
                .map(|(cmd, args, _)| check(state, cmd, args))
                .or_else(|| find(state, name, args).map(|cmd| check(state, cmd, args)))
                .or_else(|| (*ty == Ty::Curve).then(|| super::check(state, arg))?)
                .or_else(|| crate::vectors::check(state, arg)),
            Expr::Equation { .. } => super::check(state, arg),
            Expr::Symbol(_) | Expr::Tuple(_) => None,
            _ => crate::vectors::check(state, arg),
        } {
            parents.extend(nested?.parents);
            continue;
        }
        match (arg, ty) {
            (Expr::Symbol(name), Ty::Other) => {
                let object = state.by_name(name)?;
                return Err(GeoError::WrongType { name: name.clone(), found: object.kind });
            }
            (Expr::Symbol(name), ty) if *ty != Ty::Number => {
                parents.insert(state.by_name(name)?.id);
            }
            (Expr::Tuple(items), _) => {
                for item in items {
                    expression::walk(state, item, &[], &mut parents)?;
                }
            }
            (other, _) => expression::walk(state, other, &[], &mut parents)?,
        }
    }
    let kind = signature(cmd, &read_types(state, cmd, args)).ok_or_else(|| {
        GeoError::InvalidDefinition(match (cmd, tys.as_slice()) {
            (Cmd::Intersect, [Ty::Sphere, Ty::Sphere]) => two_spheres(&arguments(state, args)),
            _ => msg!("space.commandMismatch"),
        })
    })?;
    Ok(Checked { kind, parents: parents.into_iter().collect() })
}

/// Hvorfor `Skjæring` av to kuler ikke gir noe: de faller sammen, de møtes ikke, eller de møtes i en
/// sirkel, som kommandoen ikke lager (#248).
fn two_spheres(a: &Args<'_>) -> Message {
    let (Some(p), Some(q)) = (a.sphere(0), a.sphere(1)) else {
        return msg!("space.twoSpheres");
    };
    let between = p.center.distance(q.center);
    let near = 1e-9 * (1.0 + p.radius.max(q.radius));
    if between <= near && (p.radius - q.radius).abs() <= near {
        msg!("row.coincide")
    } else if between > p.radius + q.radius + near || between + near < (p.radius - q.radius).abs() {
        msg!("row.noCrossing")
    } else {
        msg!("space.twoSpheres")
    }
}

/// Oppslag av argumentverdier.
struct Args<'a> {
    state: &'a State,
    args: &'a [Expr],
    /// Verdiene av argumentene som selv er kommandoer.
    nested: Vec<Option<GeoValue>>,
}

impl Args<'_> {
    fn object(&self, i: usize) -> Option<&GeoValue> {
        match self.args.get(i)? {
            Expr::Symbol(name) => self.state.by_name(name).ok().map(|o| &o.value),
            _ => self.nested.get(i)?.as_ref(),
        }
    }

    fn point(&self, i: usize) -> Option<Point3> {
        match self.args.get(i)? {
            Expr::Tuple(items) => value::eval_triple(items, &GeoEnv::new(self.state)),
            _ => value::point(self.object(i)?),
        }
    }

    fn points(&self, to: usize) -> Option<Vec<Point3>> {
        (0..to).map(|i| self.point(i)).collect()
    }

    /// Tallet, eller lengden når argumentet er et linjestykke.
    fn number(&self, i: usize) -> Option<f64> {
        if let Some(Straight { line, min, max }) = self.object(i).and_then(value::straight) {
            let length = line.at(max).distance(line.at(min));
            return length.is_finite().then_some(length);
        }
        eval_number(self.args.get(i)?, &GeoEnv::new(self.state)).ok().filter(|v| v.is_finite())
    }

    fn straight(&self, i: usize) -> Option<Straight> {
        value::straight(self.object(i)?)
    }

    fn plane(&self, i: usize) -> Option<Plane> {
        value::plane(self.object(i)?)
    }

    fn sphere(&self, i: usize) -> Option<Sphere> {
        value::sphere(self.object(i)?)
    }
}

/// Normalen til grunnflaten, valgt så en positiv høyde går oppover.
fn upward(normal: Vec3) -> Vec3 {
    if normal.z < 0.0 { -normal } else { normal }
}

fn prism_or_pyramid(a: &Args<'_>, tys: &[Ty], pyramid: bool) -> Option<Polyhedron> {
    let last = tys.len() - 1;
    let base = if tys[0] == Ty::Polygon { value::polygon(a.object(0)?)? } else { a.points(last)? };
    // Uten en grunnflate med areal har legemet ikke noe volum.
    if super::corners::corner_fault(&base).is_some() {
        return None;
    }
    let built: Result<Polyhedron, SpaceError> = if tys[last] == Ty::Number {
        let height = a.number(last)?;
        let normal = upward(Polygon3::new(base.clone()).ok()?.plane().ok()?.unit_normal());
        if pyramid {
            let sum = base.iter().fold(Vec3::ZERO, |acc, &p| acc + p);
            Polyhedron::pyramid(&base, sum / base.len() as f64 + normal * height)
        } else {
            Polyhedron::prism(&base, normal * height)
        }
    } else {
        let top = a.point(last)?;
        if pyramid {
            Polyhedron::pyramid(&base, top)
        } else {
            Polyhedron::prism(&base, top - *base.first()?)
        }
    };
    built.ok()
}

fn platonic(a: &Args<'_>, tys: &[Ty], kind: Regular) -> Option<Polyhedron> {
    let first = a.point(0)?;
    if tys.get(1) == Some(&Ty::Number) {
        return Polyhedron::regular(kind, first, a.number(1)?).ok();
    }
    let second = a.point(1)?;
    let toward = match tys.len() {
        3 => a.point(2)?,
        // Sideflaten legges vannrett og figuren går oppover; en loddrett kant får flaten mot x.
        _ => {
            let side = Vec3::Z.cross(second - first);
            first + side.normalized().unwrap_or(Vec3::X)
        }
    };
    Polyhedron::regular_on_edge(kind, first, second, toward).ok()
}

fn arguments<'a>(state: &'a State, args: &'a [Expr]) -> Args<'a> {
    let nested = args
        .iter()
        .map(|a| match a {
            Expr::Equation { .. } => {
                let kind = super::shaped_kind(state, a)?;
                super::evaluate(state, kind, a).map(GeoValue::Space)
            }
            Expr::Symbol(_) | Expr::Tuple(_) => None,
            _ => match inner(state, a) {
                Some((cmd, args, _)) => evaluate(state, cmd, args).map(GeoValue::Space),
                None => crate::vectors::value(state, a),
            },
        })
        .collect();
    Args { state, args, nested }
}

fn intersect(a: &Args<'_>, tys: &[Ty]) -> Option<SpaceValue> {
    use Ty as T;
    match tys {
        [T::Curve, T::Plane | T::Surface | T::Curve] | [T::Plane | T::Surface, T::Curve] => {
            curve_hits(a)?.first().copied().map(SpaceValue::Point)
        }
        [T::Curve, T::Plane | T::Surface | T::Curve, T::Number]
        | [T::Plane | T::Surface, T::Curve, T::Number] => {
            let index = a.number(2)?;
            if index.fract() != 0.0 || index < 1.0 {
                return None;
            }
            curve_hits(a)?.get(index as usize - 1).copied().map(SpaceValue::Point)
        }
        [T::Straight, T::Straight] => {
            let (p, q) = (a.straight(0)?, a.straight(1)?);
            match line_line(&p.line, &q.line) {
                LineLine::Intersect(x) if p.contains(x) && q.contains(x) => {
                    Some(SpaceValue::Point(x))
                }
                _ => None,
            }
        }
        [T::Straight, T::Plane] | [T::Plane, T::Straight] => {
            let (l, p) = if tys[0] == T::Straight { (0, 1) } else { (1, 0) };
            let straight = a.straight(l)?;
            match line_plane(&straight.line, &a.plane(p)?) {
                LinePlane::Point { point, .. } if straight.contains(point) => {
                    Some(SpaceValue::Point(point))
                }
                _ => None,
            }
        }
        [T::Plane, T::Plane] => match plane_plane(&a.plane(0)?, &a.plane(1)?) {
            PlanePlane::Line(line) => Some(SpaceValue::Line(line)),
            _ => None,
        },
        [T::Plane, T::Plane, T::Plane] => {
            // To av planene som ikke er parallelle, og det tredje.
            let planes = [a.plane(0)?, a.plane(1)?, a.plane(2)?];
            let (line, third) =
                [(0, 1, 2), (0, 2, 1), (1, 2, 0)].into_iter().find_map(|(i, j, k)| {
                    match plane_plane(&planes[i], &planes[j]) {
                        PlanePlane::Line(line) => Some((line, &planes[k])),
                        _ => None,
                    }
                })?;
            match line_plane(&line, third) {
                LinePlane::Point { point, .. } => Some(SpaceValue::Point(point)),
                // Planene har en hel linje felles.
                LinePlane::Contained => Some(SpaceValue::Line(line)),
                LinePlane::Parallel => None,
            }
        }
        [T::Plane, T::Sphere] | [T::Sphere, T::Plane] => {
            let (p, s) = if tys[0] == T::Plane { (0, 1) } else { (1, 0) };
            match plane_sphere(&a.plane(p)?, &a.sphere(s)?) {
                PlaneSphere::Circle(c) => Some(SpaceValue::Circle(c)),
                // Et tangentplan har ett punkt felles med kula.
                PlaneSphere::Tangent(point) => Some(SpaceValue::Point(point)),
                PlaneSphere::Miss => None,
            }
        }
        [T::Straight, T::Sphere, T::Number] | [T::Sphere, T::Straight, T::Number] => {
            let (l, s) = if tys[0] == T::Straight { (0, 1) } else { (1, 0) };
            let straight = a.straight(l)?;
            let index = a.number(2)?;
            let hit = match (line_sphere(&straight.line, &a.sphere(s)?), index) {
                (LineSphere::Tangent(p), 1.0) => p,
                (LineSphere::Two(p, _), 1.0) => p,
                (LineSphere::Two(_, q), 2.0) => q,
                _ => return None,
            };
            straight.contains(hit).then_some(SpaceValue::Point(hit))
        }
        _ => None,
    }
}

/// Verdien av en 3D-kommando, `None` når den er udefinert for disse verdiene.
pub(super) fn evaluate(state: &State, cmd: Cmd, args: &[Expr]) -> Option<SpaceValue> {
    use Ty as T;
    let tys = read_types(state, cmd, args);
    signature(cmd, &tys)?;
    let a = arguments(state, args);
    Some(match cmd {
        Cmd::Line => {
            let p = a.point(0)?;
            let line = match tys[1] {
                T::Point => Line3::through(p, a.point(1)?),
                T::Vector => Line3::new(p, value::vector(a.object(1)?)?),
                _ => Line3::new(p, a.straight(1)?.line.dir),
            };
            SpaceValue::Line(line.ok()?)
        }
        Cmd::Segment => {
            let (p, q) = (a.point(0)?, a.point(1)?);
            SpaceValue::Segment { a: p, b: q }
        }
        // `Punkt(v)` er `O + v`; et punkt er seg selv.
        Cmd::Point if tys.first() == Some(&Ty::Vector) => {
            SpaceValue::Point(value::vector(a.object(0)?)?)
        }
        Cmd::Point => SpaceValue::Point(a.point(0)?),
        Cmd::Vector if tys.len() == 1 => SpaceValue::Vector { start: Vec3::ZERO, end: a.point(0)? },
        Cmd::Vector if tys.len() == 3 => SpaceValue::Vector {
            start: Vec3::ZERO,
            end: Vec3::from([a.number(0)?, a.number(1)?, a.number(2)?]),
        },
        Cmd::Vector => SpaceValue::Vector { start: a.point(0)?, end: a.point(1)? },
        Cmd::Midpoint if tys == [T::Sphere] => SpaceValue::Point(a.sphere(0)?.center),
        Cmd::Midpoint if tys == [T::Circle] => {
            SpaceValue::Point(value::circle(a.object(0)?)?.center)
        }
        Cmd::Midpoint if tys.len() == 1 => {
            let s = a.straight(0)?;
            (s.min.is_finite() && s.max.is_finite()).then_some(())?;
            SpaceValue::Point(s.line.at(f64::midpoint(s.min, s.max)))
        }
        Cmd::Midpoint => SpaceValue::Point(a.point(0)?.midpoint(a.point(1)?)),
        Cmd::Polygon => SpaceValue::Polygon(Polygon3::new(a.points(tys.len())?).ok()?.vertices),
        Cmd::Normal => {
            let (p, plane) = if tys[0] == T::Point { (0, 1) } else { (1, 0) };
            SpaceValue::Line(Line3::new(a.point(p)?, a.plane(plane)?.normal).ok()?)
        }
        // `Plan(3x - 2y + 6z = 5)`: planet likningen står for.
        Cmd::Plane if tys.len() == 1 => SpaceValue::Plane(a.plane(0)?),
        Cmd::Plane => {
            let p = a.point(0)?;
            let plane = match tys.get(1)? {
                T::Point => Plane::through_points(p, a.point(1)?, a.point(2)?),
                T::Vector => Plane::point_normal(p, value::vector(a.object(1)?)?),
                T::Straight => {
                    let line = a.straight(1)?.line;
                    Plane::through_points(p, line.point, line.at(1.0))
                }
                _ => Plane::point_normal(p, a.plane(1)?.normal),
            };
            SpaceValue::Plane(plane.ok()?)
        }
        Cmd::Sphere => {
            let center = a.point(0)?;
            let radius = match tys[1] {
                T::Point => center.distance(a.point(1)?),
                _ => a.number(1)?,
            };
            SpaceValue::Sphere(Sphere::new(center, radius).ok()?)
        }
        Cmd::Prism | Cmd::Pyramid => {
            let solid = prism_or_pyramid(&a, &tys, cmd == Cmd::Pyramid)?;
            SpaceValue::Solid(Solid::Polyhedron(solid))
        }
        Cmd::Platonic(kind) => SpaceValue::Solid(Solid::Polyhedron(platonic(&a, &tys, kind)?)),
        Cmd::Cylinder | Cmd::Cone => {
            let (base, axis, radius) = if tys[0] == T::Circle {
                let c = value::circle(a.object(0)?)?;
                (c.center, upward(c.normal) * a.number(1)?, c.radius)
            } else {
                let base = a.point(0)?;
                (base, a.point(1)? - base, a.number(2)?)
            };
            SpaceValue::Solid(if cmd == Cmd::Cylinder {
                Solid::Cylinder(Cylinder::new(base, axis, radius).ok()?)
            } else {
                Solid::Cone(Cone::new(base, axis, radius).ok()?)
            })
        }
        Cmd::Intersect => intersect(&a, &tys)?,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// E61 (4): `Sentrum` og `Center` er sentrum (bare kule og sirkel i rommet), `Midtpunkt` og
    /// `Midpoint` midtpunkt av alt. Registeret gir `Sentrum` til rommet først når cas sin del er
    /// flettet; regelen avhenger bare av navnet.
    #[test]
    fn centre_is_told_from_midpoint_by_name() {
        assert!(centre_name("Sentrum") && centre_name("Center"));
        assert!(!centre_name("Midtpunkt") && !centre_name("Midpoint"));
    }
}
