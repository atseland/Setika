//! Den eksakte formen til en figur i rommet: tallene den er bygd av, med navnene satt inn, enten
//! figuren har navn, er skrevet rett inn eller er laget av en annen kommando. Punkter, linjer,
//! plan, kuler, sirkler, mangekanter og legemer leses her én gang, og målene, likningene og
//! koordinatene regnes av denne formen.
//!
//! Figuren regner med flyttall. Et svar herfra er bare eksakt når det også stemmer med figuren;
//! det sjekker den som bruker det ([`matches_figure`]).

use super::exact_input::exact_input;
use super::figure_answer::unrounded;
use super::measure::{decimal_form, exact_form, plane_function, sphere_parts};
use super::{from_decimals, rewrite};
use crate::cas::engine::SymbolicCas;
use setika_expr::BinaryOp::{Add, Div, Mul, Pow, Sub};
use setika_expr::commands::{self, MeasureOp, Op, Owner, SpaceOp};
use setika_expr::{EmptyEnv, Expr, Number, eval_f64};
use setika_geo::{Construction, Definition as Built, GeoObject, GeoValue, ObjectKind, SpaceValue};
use std::cell::{Cell, RefCell};
use std::collections::HashMap;

pub(super) type Triple = [Expr; 3];

/// Hvor mange figurer på rad det letes gjennom. Hver figur leses én gang ([`Reader::known`]).
const DEPTH: usize = 32;

/// En figur i rommet, eller et tall.
#[derive(Debug, Clone)]
enum Thing {
    Number(Expr),
    Point(Triple),
    Vector(Triple),
    /// En hel linje.
    Line(Triple, Triple),
    Segment(Triple, Triple),
    /// `n·(x, y, z) = d`.
    Plane(Triple, Expr),
    /// Sentrum og radius.
    Sphere(Triple, Expr),
    Circle {
        center: Triple,
        radius: Expr,
    },
    Polygon(Vec<Triple>),
    Solid(Solid),
}

#[derive(Debug, Clone)]
enum Solid {
    Prism {
        base: Vec<Triple>,
        up: Triple,
    },
    Pyramid {
        base: Vec<Triple>,
        top: Triple,
    },
    /// Et regulært legeme med sidekanten.
    Regular(SpaceOp, Expr),
    Cylinder {
        height: Expr,
        radius: Expr,
    },
    Cone {
        height: Expr,
        radius: Expr,
    },
}

/// Leser figurer. `decimal` blir sann når noe er skrevet med desimaltall; da skrives svaret også
/// med desimaler (D45).
struct Reader<'c> {
    c: &'c Construction,
    decimal: Cell<bool>,
    known: RefCell<HashMap<String, Option<Thing>>>,
}

fn bin(op: setika_expr::BinaryOp, a: &Expr, b: &Expr) -> Expr {
    Expr::binary(op, a.clone(), b.clone())
}

/// `e` regnet ut: et tall uten ukjente.
fn exact(e: &Expr) -> Option<Expr> {
    setika_cas::simplify(e).ok().filter(|e| e.free_symbols().is_empty())
}

fn exact_triple(v: &Triple) -> Option<Triple> {
    let items = v.iter().map(exact).collect::<Option<Vec<_>>>()?;
    items.try_into().ok()
}

fn sum(terms: impl IntoIterator<Item = Expr>) -> Expr {
    terms.into_iter().reduce(|a, b| Expr::binary(Add, a, b)).unwrap_or(Expr::int(0))
}

fn dot(a: &Triple, b: &Triple) -> Expr {
    sum(a.iter().zip(b).map(|(a, b)| bin(Mul, a, b)))
}

fn cross(a: &Triple, b: &Triple) -> Triple {
    [(1, 2), (2, 0), (0, 1)]
        .map(|(i, j)| Expr::binary(Sub, bin(Mul, &a[i], &b[j]), bin(Mul, &a[j], &b[i])))
}

/// `a + k·b`.
fn along(a: &Triple, k: &Expr, b: &Triple) -> Triple {
    [0, 1, 2].map(|i| Expr::binary(Add, a[i].clone(), bin(Mul, k, &b[i])))
}

fn from_to(p: &Triple, q: &Triple) -> Triple {
    [0, 1, 2].map(|i| bin(Sub, &q[i], &p[i]))
}

fn root(e: Expr) -> Expr {
    Expr::call("sqrt", vec![e])
}

fn length(v: &Triple) -> Option<Expr> {
    exact(&root(dot(v, v)))
}

/// Er `e` null? `None` når motoren ikke kan avgjøre det.
fn is_zero(e: &Expr) -> Option<bool> {
    let e = exact(e)?;
    match &e {
        Expr::Number(_) => eval_f64(&e, &EmptyEnv).ok().map(|v| v == 0.0),
        _ => setika_cas::decide(&Expr::equation(e, Expr::int(0))),
    }
}

fn all_zero(v: &Triple) -> Option<bool> {
    for e in v {
        if !is_zero(e)? {
            return Some(false);
        }
    }
    Some(true)
}

/// Arealvektoren til mangekanten: normalen, med arealet som lengde.
fn area_vector(corners: &[Triple]) -> Option<Triple> {
    let next = corners.iter().cycle().skip(1);
    let crosses: Vec<Triple> = corners.iter().zip(next).map(|(p, q)| cross(p, q)).collect();
    let half = [0, 1, 2]
        .map(|i| Expr::binary(Div, sum(crosses.iter().map(|v| v[i].clone())), Expr::int(2)));
    exact_triple(&half)
}

/// Ligger hjørnene i ett plan, avgjort eksakt?
fn flat(corners: &[Triple], normal: &Triple) -> Option<()> {
    let first = corners.first()?;
    corners.iter().all(|p| is_zero(&dot(normal, &from_to(first, p))) == Some(true)).then_some(())
}

fn in_space(items: &[Expr]) -> Option<Triple> {
    match items {
        [x, y] => Some([x.clone(), y.clone(), Expr::int(0)]),
        [x, y, z] => Some([x.clone(), y.clone(), z.clone()]),
        _ => None,
    }
}

/// Skjæringslinjen mellom to plan, med punktet nærmest origo, som i figuren
/// (`setika_space::plane_plane`).
fn two_planes((n, d): (&Triple, &Expr), (m, e): (&Triple, &Expr)) -> Option<(Triple, Triple)> {
    let direction = exact_triple(&cross(n, m))?;
    if all_zero(&direction)? {
        return None;
    }
    let squared = dot(&direction, &direction);
    let (p, q) = (cross(m, &direction), cross(&direction, n));
    let point = [0, 1, 2].map(|i| {
        let top = Expr::binary(Add, bin(Mul, &p[i], d), bin(Mul, &q[i], e));
        Expr::binary(Div, top, squared.clone())
    });
    Some((exact_triple(&point)?, direction))
}

/// Punktet der linjen `p + t·v` møter planet `n·x = d`.
fn line_plane(p: &Triple, v: &Triple, n: &Triple, d: &Expr) -> Option<Triple> {
    let slope = exact(&dot(n, v))?;
    if is_zero(&slope)? {
        return None;
    }
    let t = exact(&Expr::binary(Div, Expr::binary(Sub, d.clone(), dot(n, p)), slope))?;
    exact_triple(&along(p, &t, v))
}

/// Punktet der to linjer møtes, når de ligger i samme plan.
fn two_lines((p, u): (&Triple, &Triple), (q, v): (&Triple, &Triple)) -> Option<Triple> {
    let n = exact_triple(&cross(u, v))?;
    let w = from_to(p, q);
    if all_zero(&n)? || !is_zero(&dot(&w, &n))? {
        return None;
    }
    let t = exact(&Expr::binary(Div, dot(&cross(&w, v), &n), dot(&n, &n)))?;
    exact_triple(&along(p, &t, u))
}

/// Skjæringspunkt nummer `index` mellom linjen `p + t·v` og kula, i retningen linjen går.
fn line_sphere(p: &Triple, v: &Triple, (m, r): (&Triple, &Expr), index: &Expr) -> Option<Triple> {
    let w = from_to(m, p);
    let (a, half_b) = (exact(&dot(v, v))?, exact(&dot(v, &w))?);
    let c = exact(&Expr::binary(Sub, dot(&w, &w), bin(Mul, r, r)))?;
    let quarter = exact(&Expr::binary(Sub, bin(Mul, &half_b, &half_b), bin(Mul, &a, &c)))?;
    let distance = exact(&root(quarter))?;
    // Ligger de to punktene så tett at figuren ikke skiller dem, kan svaret ikke sjekkes mot den.
    let number = |e: &Expr| eval_f64(e, &EmptyEnv).ok();
    let (gap, size) = (number(&distance)?, number(&bin(Div, &half_b, &a))?.abs());
    let step = number(&length(v)?)?;
    let far = p.iter().map(|e| number(e).map(f64::abs)).sum::<Option<f64>>()?;
    if gap != 0.0 && gap / step <= 1e-8 * (1.0 + far + size * step) {
        return None;
    }
    let first = match index {
        Expr::Number(Number::Integer(n)) if n == "1" => true,
        Expr::Number(Number::Integer(n)) if n == "2" => false,
        _ => return None,
    };
    let top = match first {
        true => Expr::binary(Sub, Expr::negate(half_b), distance),
        false => Expr::binary(Sub, distance, half_b),
    };
    exact_triple(&along(p, &exact(&Expr::binary(Div, top, a))?, v))
}

fn operation(name: &str) -> Option<SpaceOp> {
    match commands::find(Owner::Space, name)?.op {
        Op::Space(op) => Some(op),
        _ => None,
    }
}

impl Reader<'_> {
    fn new(c: &Construction) -> Reader<'_> {
        Reader { c, decimal: Cell::new(false), known: RefCell::default() }
    }

    /// Et tall eller et regnestykke med tall, punkter og vektorer, regnet ut av motoren.
    fn calculated(&self, e: &Expr) -> Option<Thing> {
        let written = exact_input(self.c, e)?;
        let value = unrounded(&written, &SymbolicCas::default())?;
        let thing = match &value {
            Expr::Tuple(items) => Thing::Point(in_space(items)?),
            other => match other.vector_items() {
                Some(items) => Thing::Vector(in_space(items)?),
                None => {
                    eval_f64(other, &EmptyEnv).ok().filter(|v| v.is_finite())?;
                    Thing::Number(value)
                }
            },
        };
        self.decimal.set(self.decimal.get() || setika_cas::has_decimal(&written));
        Some(thing)
    }

    fn thing(&self, e: &Expr, depth: usize) -> Option<Thing> {
        let depth = depth.checked_sub(1)?;
        match e {
            Expr::Symbol(name) => {
                if let Some(known) = self.known.borrow().get(name) {
                    return known.clone();
                }
                let object = self.c.find(name).and_then(|id| self.c.get(id))?;
                let found = self.object(object, depth);
                self.known.borrow_mut().insert(name.clone(), found.clone());
                found
            }
            Expr::Tuple(items) => {
                let items = items.iter().map(|e| self.number(e, depth)).collect::<Option<Vec<_>>>();
                Some(Thing::Point(in_space(&items?)?))
            }
            Expr::Equation { .. } => self.equation(e),
            Expr::Call { name, args } => match operation(name) {
                Some(op) => self.command(op, args, depth),
                None => self.calculated(e),
            },
            _ => self.calculated(e),
        }
    }

    fn object(&self, object: &GeoObject, depth: usize) -> Option<Thing> {
        if !object.value.is_defined() {
            return None;
        }
        match object.kind {
            ObjectKind::Number | ObjectKind::Angle => {
                self.calculated(&Expr::symbol(object.name.clone()))
            }
            kind if kind.is_space() => {
                let Built::Expression(definition) = &object.definition else { return None };
                self.thing(definition.assigned_value().unwrap_or(definition), depth)
            }
            // Figurene fra planet ligger i xy-planet.
            ObjectKind::Vector => self.calculated(&Expr::symbol(object.name.clone())),
            _ => match exact_form(self.c, object.id)? {
                point @ Expr::Tuple(_) => self.thing(&point, depth),
                _ => None,
            },
        }
    }

    /// Tallene i likningen, med navnene satt inn; `x`, `y` og `z` står.
    fn numbers_in(&self, equation: &Expr) -> Option<Expr> {
        let failed = Cell::new(false);
        let form = rewrite(equation, &|node| match node {
            Expr::Symbol(s) if !["x", "y", "z"].contains(&s.as_str()) => {
                let value = match self.calculated(node) {
                    Some(Thing::Number(n)) => Some(n),
                    _ => None,
                };
                failed.set(failed.get() || value.is_none());
                value
            }
            _ => None,
        });
        (!failed.get()).then_some(form)
    }

    /// Et plan eller en kule gitt ved likningen sin.
    fn equation(&self, e: &Expr) -> Option<Thing> {
        let form = self.numbers_in(e)?;
        let axis = |s: &str| ["x", "y", "z"].contains(&s);
        let thing = if let Some((f, normal)) = plane_function(&form) {
            let at_origin = rewrite(&f, &|node| match node {
                Expr::Symbol(s) => axis(s).then(|| Expr::int(0)),
                _ => None,
            });
            let normal = exact_triple(&normal.try_into().ok()?)?;
            if all_zero(&normal)? {
                return None;
            }
            Thing::Plane(normal, exact(&Expr::negate(at_origin))?)
        } else {
            let (center, radius) = sphere_parts(&form)?;
            let Expr::Tuple(center) = center else { return None };
            Thing::Sphere(exact_triple(&in_space(&center)?)?, exact(&radius)?)
        };
        self.decimal.set(self.decimal.get() || setika_cas::has_decimal(&form));
        Some(thing)
    }

    /// Et tall. Et linjestykke står for lengden sin.
    fn number(&self, e: &Expr, depth: usize) -> Option<Expr> {
        match self.thing(e, depth)? {
            Thing::Number(n) => Some(n),
            Thing::Segment(p, q) => length(&from_to(&p, &q)),
            _ => None,
        }
    }

    fn command(&self, op: SpaceOp, args: &[Expr], depth: usize) -> Option<Thing> {
        use Thing as T;
        let things = args.iter().map(|a| self.thing(a, depth)).collect::<Option<Vec<Thing>>>()?;
        let number = |t: &Thing| match t {
            T::Number(n) => Some(n.clone()),
            T::Segment(p, q) => length(&from_to(p, q)),
            _ => None,
        };
        let points = |list: &[Thing]| {
            let point = |t: &Thing| match t {
                T::Point(p) => Some(p.clone()),
                _ => None,
            };
            list.iter().map(point).collect::<Option<Vec<Triple>>>()
        };
        let centre = |p: &Triple, q: &Triple| {
            exact_triple(
                &[0, 1, 2].map(|i| Expr::binary(Div, bin(Add, &p[i], &q[i]), Expr::int(2))),
            )
        };
        Some(match (op, things.as_slice()) {
            (SpaceOp::Line, [T::Point(p), T::Point(q)]) => {
                T::Line(p.clone(), exact_triple(&from_to(p, q))?)
            }
            (SpaceOp::Line, [T::Point(p), T::Vector(v) | T::Line(_, v)]) => {
                T::Line(p.clone(), v.clone())
            }
            (SpaceOp::Line, [T::Point(p), T::Segment(a, b)]) => {
                T::Line(p.clone(), exact_triple(&from_to(a, b))?)
            }
            (SpaceOp::Segment, [T::Point(p), T::Point(q)]) => T::Segment(p.clone(), q.clone()),
            (SpaceOp::Vector, [T::Point(p)]) => T::Vector(p.clone()),
            (SpaceOp::Vector, [T::Point(p), T::Point(q)]) => {
                T::Vector(exact_triple(&from_to(p, q))?)
            }
            (SpaceOp::Vector, [T::Number(x), T::Number(y), T::Number(z)]) => {
                T::Vector([x.clone(), y.clone(), z.clone()])
            }
            (SpaceOp::Point, [T::Point(p) | T::Vector(p)]) => T::Point(p.clone()),
            (SpaceOp::Midpoint, [T::Point(p), T::Point(q)] | [T::Segment(p, q)]) => {
                T::Point(centre(p, q)?)
            }
            (SpaceOp::Midpoint, [T::Sphere(m, _) | T::Circle { center: m, .. }]) => {
                T::Point(m.clone())
            }
            (SpaceOp::Polygon, corners) => T::Polygon(points(corners)?),
            (SpaceOp::Normal, [T::Point(p), T::Plane(n, _)] | [T::Plane(n, _), T::Point(p)]) => {
                T::Line(p.clone(), n.clone())
            }
            (SpaceOp::Plane, [plane @ T::Plane(..)]) => plane.clone(),
            (SpaceOp::Plane, [T::Point(p), rest @ ..]) => {
                let normal = match rest {
                    [T::Point(q), T::Point(r)] => cross(&from_to(p, q), &from_to(p, r)),
                    [T::Vector(n) | T::Plane(n, _)] => n.clone(),
                    [T::Line(q, v)] => cross(&from_to(p, q), v),
                    [T::Segment(q, r)] => cross(&from_to(p, q), &from_to(p, r)),
                    _ => return None,
                };
                let normal = exact_triple(&normal)?;
                if all_zero(&normal)? {
                    return None;
                }
                let d = exact(&dot(&normal, p))?;
                T::Plane(normal, d)
            }
            (SpaceOp::Sphere, [T::Point(m), T::Point(p)]) => {
                T::Sphere(m.clone(), length(&from_to(m, p))?)
            }
            (SpaceOp::Sphere, [T::Point(m), r]) => T::Sphere(m.clone(), number(r)?),
            (SpaceOp::Prism | SpaceOp::Pyramid, [base @ .., last]) => {
                let base = match base {
                    [T::Polygon(corners)] => corners.clone(),
                    corners => points(corners)?,
                };
                T::Solid(upright(base, last, op == SpaceOp::Pyramid, &number)?)
            }
            (
                SpaceOp::Cube
                | SpaceOp::Tetrahedron
                | SpaceOp::Octahedron
                | SpaceOp::Dodecahedron
                | SpaceOp::Icosahedron,
                [T::Point(p), rest @ ..],
            ) => T::Solid(Solid::Regular(
                op,
                match rest {
                    [T::Point(q)] | [T::Point(q), T::Point(_)] => length(&from_to(p, q))?,
                    [side] => number(side)?,
                    _ => return None,
                },
            )),
            (SpaceOp::Cylinder | SpaceOp::Cone, args) => {
                let (height, radius) = match args {
                    [T::Point(p), T::Point(q), r] => (length(&from_to(p, q))?, number(r)?),
                    [T::Circle { radius, .. }, h] => (number(h)?, radius.clone()),
                    _ => return None,
                };
                // En høyde med minustegn peker nedover; legemet er like høyt.
                let height = exact(&Expr::call("abs", vec![height]))?;
                T::Solid(match op {
                    SpaceOp::Cylinder => Solid::Cylinder { height, radius },
                    _ => Solid::Cone { height, radius },
                })
            }
            (SpaceOp::Intersect, crossed) => intersection(crossed)?,
            _ => return None,
        })
    }
}

/// Prismet eller pyramiden over grunnflaten `base`, der `last` er toppen eller høyden.
fn upright(
    base: Vec<Triple>,
    last: &Thing,
    pyramid: bool,
    number: &dyn Fn(&Thing) -> Option<Expr>,
) -> Option<Solid> {
    let normal = area_vector(&base)?;
    flat(&base, &normal)?;
    let first = base.first()?;
    if let Thing::Point(top) = last {
        return Some(match pyramid {
            true => Solid::Pyramid { top: top.clone(), base },
            false => Solid::Prism { up: exact_triple(&from_to(first, top))?, base },
        });
    }
    // Høyden står vinkelrett på grunnflaten, i en pyramide over gjennomsnittet av hjørnene.
    let k = exact(&Expr::binary(Div, number(last)?, length(&normal)?))?;
    let up = exact_triple(&normal.map(|n| bin(Mul, &k, &n)))?;
    if !pyramid {
        return Some(Solid::Prism { base, up });
    }
    let count = Expr::int(base.len() as i64);
    let mean = [0, 1, 2].map(|i| bin(Div, &sum(base.iter().map(|p| p[i].clone())), &count));
    Some(Solid::Pyramid { top: exact_triple(&along(&mean, &Expr::int(1), &up))?, base })
}

fn intersection(crossed: &[Thing]) -> Option<Thing> {
    use Thing as T;
    // Et linjestykke møter det andre der linjen gjør det; figuren har avgjort at punktet er med.
    let line = |t: &Thing| match t {
        T::Line(p, v) => Some((p.clone(), v.clone())),
        T::Segment(p, q) => Some((p.clone(), exact_triple(&from_to(p, q))?)),
        _ => None,
    };
    match crossed {
        [T::Plane(n, d), T::Plane(m, e)] => {
            let (p, v) = two_planes((n, d), (m, e))?;
            Some(T::Line(p, v))
        }
        [T::Plane(n, d), T::Plane(m, e), T::Plane(k, f)] => {
            // Som i figuren: to som ikke er parallelle, og det tredje.
            let planes = [(n, d), (m, e), (k, f)];
            let ((p, v), (k, f)) = [(0, 1, 2), (0, 2, 1), (1, 2, 0)]
                .into_iter()
                .find_map(|(i, j, k)| Some((two_planes(planes[i], planes[j])?, planes[k])))?;
            match line_plane(&p, &v, k, f) {
                Some(point) => Some(T::Point(point)),
                None => {
                    is_zero(&Expr::binary(Sub, dot(k, &p), f.clone()))?.then_some(T::Line(p, v))
                }
            }
        }
        [T::Plane(n, d), T::Sphere(m, r)] | [T::Sphere(m, r), T::Plane(n, d)] => {
            let squared = exact(&dot(n, n))?;
            let over = exact(&Expr::binary(Sub, dot(n, m), d.clone()))?;
            let t = exact(&Expr::negate(bin(Div, &over, &squared)))?;
            let center = exact_triple(&along(m, &t, n))?;
            let rest = left_of_radius((n, d), (m, r))?;
            Some(match is_zero(&rest)? {
                true => T::Point(center),
                false => T::Circle { center, radius: exact(&root(rest))? },
            })
        }
        [T::Plane(n, d), other] | [other, T::Plane(n, d)] => {
            let (p, v) = line(other)?;
            line_plane(&p, &v, n, d).map(T::Point)
        }
        [T::Sphere(m, r), other, T::Number(i)] | [other, T::Sphere(m, r), T::Number(i)] => {
            let (p, v) = line(other)?;
            line_sphere(&p, &v, (m, r), i).map(T::Point)
        }
        [a, b] => {
            let ((p, u), (q, v)) = (line(a)?, line(b)?);
            two_lines((&p, &u), (&q, &v)).map(T::Point)
        }
        _ => None,
    }
}

impl Solid {
    fn volume(&self) -> Option<Expr> {
        let pi = || Expr::Constant(setika_expr::Constant::Pi);
        let third = |e: Expr| Expr::binary(Div, e, Expr::int(3));
        let round = |h: &Expr, r: &Expr| Expr::binary(Mul, pi(), bin(Mul, &bin(Mul, r, r), h));
        let volume = match self {
            Solid::Prism { base, up } => {
                Expr::call("abs", vec![exact(&dot(&area_vector(base)?, up))?])
            }
            Solid::Pyramid { base, top } => {
                let up = from_to(base.first()?, top);
                third(Expr::call("abs", vec![exact(&dot(&area_vector(base)?, &up))?]))
            }
            Solid::Regular(op, side) => {
                Expr::binary(Mul, regular(*op)?.0, Expr::binary(Pow, side.clone(), Expr::int(3)))
            }
            Solid::Cylinder { height, radius } => round(height, radius),
            Solid::Cone { height, radius } => third(round(height, radius)),
        };
        exact(&volume)
    }

    fn surface(&self) -> Option<Expr> {
        let pi = Expr::Constant(setika_expr::Constant::Pi);
        let sides = |base: &[Triple]| {
            base.iter().cloned().zip(base.iter().cycle().skip(1).cloned()).collect::<Vec<_>>()
        };
        let surface = match self {
            Solid::Prism { base, up } => {
                let mut faces = vec![bin(Mul, &Expr::int(2), &length(&area_vector(base)?)?)];
                for (p, q) in sides(base) {
                    faces.push(length(&cross(&from_to(&p, &q), up))?);
                }
                sum(faces)
            }
            Solid::Pyramid { base, top } => {
                let mut faces = vec![length(&area_vector(base)?)?];
                for (p, q) in sides(base) {
                    faces.push(length(&area_vector(&[p, q, top.clone()])?)?);
                }
                sum(faces)
            }
            Solid::Regular(op, side) => bin(Mul, &regular(*op)?.1, &bin(Mul, side, side)),
            Solid::Cylinder { height, radius } => {
                let around = bin(Mul, radius, &bin(Add, radius, height));
                Expr::binary(Mul, bin(Mul, &Expr::int(2), &pi), around)
            }
            Solid::Cone { height, radius } => {
                let slant =
                    root(Expr::binary(Add, bin(Mul, radius, radius), bin(Mul, height, height)));
                let around = Expr::binary(Mul, radius.clone(), bin(Add, radius, &slant));
                Expr::binary(Mul, pi, around)
            }
        };
        exact(&surface)
    }
}

/// Volumet og overflaten til et regulært legeme med sidekant 1.
fn regular(op: SpaceOp) -> Option<(Expr, Expr)> {
    let int = Expr::int;
    let of = |n: i64| root(int(n));
    let times = |k: i64, e: Expr| Expr::binary(Mul, int(k), e);
    let over = |e: Expr, k: i64| Expr::binary(Div, e, int(k));
    let plus = |k: i64, e: Expr| Expr::binary(Add, int(k), e);
    Some(match op {
        SpaceOp::Cube => (int(1), int(6)),
        SpaceOp::Tetrahedron => (over(of(2), 12), of(3)),
        SpaceOp::Octahedron => (over(of(2), 3), times(2, of(3))),
        SpaceOp::Dodecahedron => {
            (over(plus(15, times(7, of(5))), 4), times(3, root(plus(25, times(10, of(5))))))
        }
        SpaceOp::Icosahedron => (over(times(5, plus(3, of(5))), 12), times(5, of(3))),
        _ => return None,
    })
}

fn vector(v: &Triple) -> Expr {
    Expr::vector(v.to_vec())
}

fn tuple(v: &Triple) -> Expr {
    Expr::Tuple(v.to_vec())
}

/// Summen av leddene `k·e`, med pluss og minus som i en likning skrevet for hånd.
fn terms(items: impl IntoIterator<Item = (Expr, Expr)>) -> Option<Expr> {
    let one = Expr::int(1);
    let mut out: Option<Expr> = None;
    for (k, e) in items {
        if is_zero(&k)? {
            continue;
        }
        let negative = eval_f64(&k, &EmptyEnv).ok()? < 0.0;
        let size = if negative { exact(&Expr::negate(k))? } else { k };
        let term = if size == one { e } else { Expr::binary(Mul, size, e) };
        out = Some(match (out, negative) {
            (None, false) => term,
            (None, true) => Expr::negate(term),
            (Some(sum), false) => Expr::binary(Add, sum, term),
            (Some(sum), true) => Expr::binary(Sub, sum, term),
        });
    }
    out
}

/// Planet `n·(x, y, z) = d` som likning. Brøkene ganges bort og felles faktorer forkortes, så
/// `x/2 + y/3 + z = 1` står som `3x + 2y + 6z = 6`.
fn plane_equation(n: &Triple, d: &Expr) -> Option<Expr> {
    let all = [&n[0], &n[1], &n[2], d];
    let whole = all.iter().map(|e| ratio(e)).collect::<Option<Vec<(i128, i128)>>>();
    let scaled = whole.and_then(|parts| {
        let mut common = 1i128;
        for (_, den) in &parts {
            common = (common / gcd(common, *den)).checked_mul(*den)?;
        }
        let up = parts
            .iter()
            .map(|(num, den)| num.checked_mul(common / den))
            .collect::<Option<Vec<i128>>>()?;
        let shared = up.iter().fold(0, |a, b| gcd(a, *b)).max(1);
        Some(up.into_iter().map(|v| integer(v / shared)).collect::<Vec<Expr>>())
    });
    let [a, b, c, d] =
        scaled.unwrap_or_else(|| all.into_iter().cloned().collect()).try_into().ok()?;
    let left = terms([(a, Expr::symbol("x")), (b, Expr::symbol("y")), (c, Expr::symbol("z"))])?;
    Some(Expr::equation(left, d))
}

fn integer(v: i128) -> Expr {
    let size = Expr::Number(Number::Integer(v.unsigned_abs().to_string()));
    if v < 0 { Expr::negate(size) } else { size }
}

fn gcd(a: i128, b: i128) -> i128 {
    let (mut a, mut b) = (a.abs(), b.abs());
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a
}

/// Teller og nevner når `e` er et helt tall eller en brøk.
fn ratio(e: &Expr) -> Option<(i128, i128)> {
    match e {
        Expr::Number(Number::Integer(n)) => Some((n.parse().ok()?, 1)),
        Expr::Number(Number::Rational { num, den }) => Some((num.parse().ok()?, den.parse().ok()?)),
        Expr::Unary { op: setika_expr::UnaryOp::Neg, expr } => {
            ratio(expr).map(|(num, den)| (-num, den))
        }
        Expr::Binary { op: Div, lhs, rhs } => match (ratio(lhs)?, ratio(rhs)?) {
            ((num, 1), (den, 1)) if den != 0 => Some((num * den.signum(), den.abs())),
            _ => None,
        },
        _ => None,
    }
}

/// Kula på formen `(x - a)^2 + (y - b)^2 + (z - c)^2 = r^2`, som sirkelen i planet.
fn sphere_equation(center: &Triple, radius: &Expr) -> Option<Expr> {
    let square = |(name, at): (&str, &Expr)| {
        let axis = Expr::symbol(name);
        let inner = if is_zero(at)? {
            axis
        } else if eval_f64(at, &EmptyEnv).ok()? < 0.0 {
            Expr::binary(Add, axis, exact(&Expr::negate(at.clone()))?)
        } else {
            Expr::binary(Sub, axis, at.clone())
        };
        Some(Expr::binary(Pow, inner, Expr::int(2)))
    };
    let squares =
        ["x", "y", "z"].into_iter().zip(center).map(square).collect::<Option<Vec<_>>>()?;
    Some(Expr::equation(sum(squares), exact(&bin(Mul, radius, radius))?))
}

/// Figuren som et uttrykk målene i motoren kjenner. `None` for linjestykker, sirkler og legemer.
fn canonical(thing: &Thing) -> Option<Expr> {
    let call = |op: SpaceOp, args| Expr::call(commands::norwegian(Op::Space(op)), args);
    Some(match thing {
        Thing::Number(n) => n.clone(),
        Thing::Point(p) => tuple(p),
        Thing::Vector(v) => vector(v),
        Thing::Line(p, v) => call(SpaceOp::Line, vec![tuple(p), vector(v)]),
        Thing::Plane(n, d) => plane_equation(n, d)?,
        Thing::Sphere(m, r) => call(SpaceOp::Sphere, vec![tuple(m), r.clone()]),
        Thing::Polygon(corners) => {
            flat(corners, &area_vector(corners)?)?;
            call(SpaceOp::Polygon, corners.iter().map(tuple).collect())
        }
        Thing::Segment(..) | Thing::Circle { .. } | Thing::Solid(_) => return None,
    })
}

/// Argumentet `arg` til et mål som uttrykk, regnet ut til tall ([`canonical`]).
pub(super) fn space_shape(c: &Construction, arg: &Expr) -> Option<Expr> {
    canonical(&Reader::new(c).thing(arg, DEPTH)?)
}

/// Målet `op` av figuren `arg` i rommet, for målene motoren ikke har selv: volum og overflate av
/// legemer og kuler, og lengde, radius, areal og omkrets. `None` for andre figurer.
pub(super) fn space_size(c: &Construction, op: MeasureOp, arg: &Expr) -> Option<Expr> {
    let pi = || Expr::Constant(setika_expr::Constant::Pi);
    let times = |k: Expr, e: Expr| Expr::binary(Mul, k, e);
    let power = |r: &Expr, n: i64| Expr::binary(Pow, r.clone(), Expr::int(n));
    let size = match (op, Reader::new(c).thing(arg, DEPTH)?) {
        (MeasureOp::Volume, Thing::Solid(s)) => s.volume()?,
        (MeasureOp::SurfaceArea, Thing::Solid(s)) => s.surface()?,
        (MeasureOp::Volume, Thing::Sphere(_, r)) => {
            times(Expr::binary(Div, times(Expr::int(4), pi()), Expr::int(3)), power(&r, 3))
        }
        (MeasureOp::SurfaceArea, Thing::Sphere(_, r)) => {
            times(times(Expr::int(4), pi()), power(&r, 2))
        }
        (MeasureOp::Length, Thing::Segment(p, q)) => length(&from_to(&p, &q))?,
        (MeasureOp::Length, Thing::Vector(v)) => length(&v)?,
        (MeasureOp::Radius, Thing::Sphere(_, r) | Thing::Circle { radius: r, .. }) => r,
        (MeasureOp::Area, Thing::Circle { radius, .. }) => times(pi(), power(&radius, 2)),
        (MeasureOp::Perimeter, Thing::Circle { radius, .. }) => {
            times(times(Expr::int(2), pi()), radius)
        }
        _ => return None,
    };
    exact(&size)
}

/// Avstanden mellom et punkt og et linjestykke: til endepunktet når normalen treffer utenfor.
pub(super) fn point_to_segment(c: &Construction, a: &Expr, b: &Expr) -> Option<Expr> {
    let reader = Reader::new(c);
    let ((Thing::Point(p), Thing::Segment(q, r)) | (Thing::Segment(q, r), Thing::Point(p))) =
        (reader.thing(a, DEPTH)?, reader.thing(b, DEPTH)?)
    else {
        return None;
    };
    let v = exact_triple(&from_to(&q, &r))?;
    if all_zero(&v)? {
        return None;
    }
    let t = exact(&Expr::binary(Div, dot(&from_to(&q, &p), &v), dot(&v, &v)))?;
    let below = |e: Expr| {
        let relation = Expr::relation(setika_expr::RelOp::Lt, e, Expr::int(0));
        setika_cas::decide(&relation)
    };
    let nearest = if below(t.clone())? {
        q
    } else if below(Expr::binary(Sub, Expr::int(1), t.clone()))? {
        r
    } else {
        exact_triple(&along(&q, &t, &v))?
    };
    length(&from_to(&nearest, &p))
}

/// Sier de eksakte tallene noe annet enn figuren om hva objektene i skjæringen `object` har felles?
/// Figuren regner med flyttall og kan ta to plan som nesten er parallelle, for parallelle. `false`
/// når de eksakte tallene ikke er kjent.
pub(super) fn contradicts(c: &Construction, object: &GeoObject) -> bool {
    let Built::Expression(definition) = &object.definition else { return false };
    let Expr::Call { name, args } = definition.assigned_value().unwrap_or(definition) else {
        return false;
    };
    if operation(name) != Some(SpaceOp::Intersect) {
        return false;
    }
    let reader = Reader::new(c);
    let crossed = args.iter().map(|a| reader.thing(a, DEPTH)).collect::<Option<Vec<_>>>();
    let Some(kind) = crossed.and_then(|crossed| common(&crossed)) else { return false };
    let figure = match &object.value {
        GeoValue::Space(SpaceValue::Point(_)) => Common::Point,
        GeoValue::Space(SpaceValue::Line(_)) => Common::Line,
        GeoValue::Space(SpaceValue::Circle(_)) => Common::Circle,
        _ => Common::Other,
    };
    kind != figure
}

/// Hva to eller tre figurer har felles.
#[derive(PartialEq)]
enum Common {
    Point,
    Line,
    Circle,
    /// Ingenting, eller et helt plan.
    Other,
}

/// Hva figurene har felles, avgjort av motoren. `None` for andre figurer og når den ikke kan
/// avgjøre det. For linjestykker, der endene også teller, gjelder figuren.
fn common(crossed: &[Thing]) -> Option<Common> {
    use Thing as T;
    let plane_line = |n: &Triple, v: &Triple| match is_zero(&dot(n, v))? {
        true => Some(Common::Other),
        false => Some(Common::Point),
    };
    match crossed {
        [T::Plane(n, _), T::Plane(m, _)] => Some(match all_zero(&cross(n, m))? {
            true => Common::Other,
            false => Common::Line,
        }),
        [T::Plane(n, d), T::Plane(m, e), T::Plane(k, f)] => {
            if !is_zero(&dot(&cross(n, m), k))? {
                return Some(Common::Point);
            }
            let planes = [(n, d), (m, e), (k, f)];
            let found = [(0, 1, 2), (0, 2, 1), (1, 2, 0)].into_iter().find_map(|(i, j, k)| {
                let (n, m) = (planes[i].0, planes[j].0);
                (all_zero(&cross(n, m)) == Some(false)).then_some((i, j, k))
            });
            let Some((i, j, k)) = found else { return Some(Common::Other) };
            let (p, _) = two_planes(planes[i], planes[j])?;
            let (normal, level) = planes[k];
            Some(match is_zero(&bin(Sub, &dot(normal, &p), level))? {
                true => Common::Line,
                false => Common::Other,
            })
        }
        [T::Plane(n, d), T::Sphere(m, r)] | [T::Sphere(m, r), T::Plane(n, d)] => {
            let rest = left_of_radius((n, d), (m, r))?;
            Some(match is_zero(&rest)? {
                true => Common::Point,
                false if eval_f64(&rest, &EmptyEnv).ok()? > 0.0 => Common::Circle,
                false => Common::Other,
            })
        }
        [T::Plane(n, _), T::Line(_, v)] | [T::Line(_, v), T::Plane(n, _)] => plane_line(n, v),
        [T::Line(p, u), T::Line(q, v)] => {
            let n = exact_triple(&cross(u, v))?;
            Some(match all_zero(&n)? || !is_zero(&dot(&from_to(p, q), &n))? {
                true => Common::Other,
                false => Common::Point,
            })
        }
        _ => None,
    }
}

/// Kvadratet av radien i snittet mellom et plan og en kule. Negativt når de ikke møtes.
fn left_of_radius((n, d): (&Triple, &Expr), (m, r): (&Triple, &Expr)) -> Option<Expr> {
    let over = Expr::binary(Sub, dot(n, m), d.clone());
    let away = Expr::binary(Div, bin(Mul, &over, &over), dot(n, n));
    exact(&Expr::binary(Sub, bin(Mul, r, r), away))
}

/// Er de eksakte tallene tallene i figuren?
pub(super) fn matches_figure(exact: &[Expr], figure: &[f64]) -> bool {
    exact.len() == figure.len()
        && exact.iter().zip(figure).all(|(e, x)| {
            eval_f64(e, &EmptyEnv).is_ok_and(|v| (v - x).abs() <= 1e-9 * (1.0 + x.abs()))
        })
}

/// Tallene `items` slik svaret viser dem: med desimaler når noe er skrevet med desimaltall (D45),
/// og `None` når desimalene er avrundet.
fn shown_form(reader: &Reader<'_>, exact: Expr) -> Option<Expr> {
    match reader.decimal.get() {
        true => decimal_form(exact).map(|e| from_decimals(&e)),
        false => Some(exact),
    }
}

fn read<'c>(c: &'c Construction, object: &GeoObject) -> Option<(Reader<'c>, Thing)> {
    let reader = Reader::new(c);
    let thing = reader.object(object, DEPTH)?;
    Some((reader, thing))
}

/// Koordinatene til punktet eller vektoren `object` i rommet.
pub(super) fn exact_coordinates(c: &Construction, object: &GeoObject) -> Option<Expr> {
    let figure = match &object.value {
        GeoValue::Space(SpaceValue::Point(p)) => *p,
        GeoValue::Space(SpaceValue::Vector { start, end }) => *end - *start,
        _ => return None,
    };
    // Skrevne koordinater står hver for seg: ett desimaltall gir ikke desimaler i de andre.
    if object.definition.expr().is_some_and(|e| e.coordinates().is_some()) {
        return None;
    }
    let (reader, thing) = read(c, object)?;
    let (Thing::Point(items) | Thing::Vector(items)) = &thing else { return None };
    if !matches_figure(items, &[figure.x, figure.y, figure.z]) {
        return None;
    }
    shown_form(&reader, canonical(&thing)?)
}

/// Punktet og retningen til linjen `object` i rommet, slik svaret viser dem.
pub(crate) fn exact_space_line(c: &Construction, object: &GeoObject) -> Option<(Expr, Expr)> {
    let GeoValue::Space(SpaceValue::Line(line)) = &object.value else { return None };
    let (reader, thing) = read(c, object)?;
    let Thing::Line(point, mut direction) = thing else { return None };
    let in_figure = [line.dir.x, line.dir.y, line.dir.z];
    // Figuren forkorter en retning med hele tall (`[9, -9, 0]` er `[1, -1, 0]`).
    if !matches_figure(&direction, &in_figure)
        && in_figure.iter().all(|v| v.fract() == 0.0 && v.abs() < 1e15)
    {
        let short = in_figure.map(|v| Expr::int(v as i64));
        if !all_zero(&cross(&direction, &short))? {
            return None;
        }
        direction = short;
    }
    let same = matches_figure(&point, &[line.point.x, line.point.y, line.point.z])
        && matches_figure(&direction, &in_figure);
    if !same {
        return None;
    }
    Some((shown_form(&reader, tuple(&point))?, shown_form(&reader, vector(&direction))?))
}

/// Sentrum og radius til sirkelen `object` i rommet.
pub(crate) fn exact_space_circle(c: &Construction, object: &GeoObject) -> Option<(Expr, Expr)> {
    let GeoValue::Space(SpaceValue::Circle(target)) = &object.value else { return None };
    let (reader, thing) = read(c, object)?;
    let Thing::Circle { center, radius, .. } = thing else { return None };
    let at = [target.center.x, target.center.y, target.center.z];
    let same = matches_figure(&center, &at)
        && matches_figure(std::slice::from_ref(&radius), &[target.radius]);
    if !same {
        return None;
    }
    Some((shown_form(&reader, tuple(&center))?, shown_form(&reader, radius)?))
}

/// Likningen til planet eller kula `object`, og om noe av den er skrevet med desimaltall.
pub(crate) fn exact_equation(c: &Construction, object: &GeoObject) -> Option<(Expr, bool)> {
    let GeoValue::Space(value) = &object.value else { return None };
    let (reader, thing) = read(c, object)?;
    let (equation, same) = match (thing, value) {
        (Thing::Plane(n, d), SpaceValue::Plane(plane)) => {
            // Samme plan når tallene er like opp til en felles faktor.
            let values = |e: &Expr| eval_f64(e, &EmptyEnv).ok();
            let exact = [&n[0], &n[1], &n[2], &d].map(values);
            let figure = [plane.normal.x, plane.normal.y, plane.normal.z, plane.d];
            let largest = (0..3).max_by(|&i, &j| figure[i].abs().total_cmp(&figure[j].abs()))?;
            let k = figure[largest] / exact[largest]?;
            let same = exact.iter().zip(figure).all(|(e, f)| {
                e.is_some_and(|e| (e * k - f).abs() <= 1e-9 * (figure[largest].abs() + f.abs()))
            });
            let (n, d) = match k < 0.0 {
                true => (exact_triple(&n.map(Expr::negate))?, self::exact(&Expr::negate(d))?),
                false => (n, d),
            };
            (plane_equation(&n, &d)?, same)
        }
        (Thing::Sphere(m, r), SpaceValue::Sphere(sphere)) => {
            let at = [sphere.center.x, sphere.center.y, sphere.center.z];
            let same = matches_figure(&m, &at)
                && matches_figure(std::slice::from_ref(&r), &[sphere.radius]);
            (sphere_equation(&m, &r)?, same)
        }
        _ => return None,
    };
    same.then_some((equation, reader.decimal.get()))
}

/// En kulelikning figuren ikke tegner som kule: uten løsninger (`x^2 + y^2 + z^2 = -1`), eller et
/// punkt (`x^2 + y^2 + z^2 + 2x = -1`), med likningen på standardform.
pub(super) enum Degenerate {
    Empty,
    Point(Expr),
}

pub(super) fn degenerate_sphere(c: &Construction, object: &GeoObject) -> Option<Degenerate> {
    if !matches!(object.value, GeoValue::Space(SpaceValue::Surface)) {
        return None;
    }
    let equation = Reader::new(c).numbers_in(object.definition.expr()?)?;
    let (center, squared) = center_and_squared_radius(&equation)?;
    match eval_f64(&squared, &EmptyEnv).ok()? {
        v if v < 0.0 => Some(Degenerate::Empty),
        _ if is_zero(&squared)? && !setika_cas::has_decimal(&equation) => {
            Some(Degenerate::Point(sphere_equation(&center, &Expr::int(0))?))
        }
        _ => None,
    }
}

/// Sentrum og `r²` når likningen er `(x - a)² + (y - b)² + (z - c)² = r²` ganget ut, også når den er negativ.
fn center_and_squared_radius(equation: &Expr) -> Option<(Triple, Expr)> {
    const AXES: [&str; 3] = ["x", "y", "z"];
    let Expr::Equation { lhs, rhs } = equation else { return None };
    let f = Expr::binary(Sub, (**lhs).clone(), (**rhs).clone());
    let derived = |e: &Expr, axis| setika_cas::derivative(e, axis, 1).ok();
    let at = |e: &Expr, point: &[Expr; 3]| {
        exact(&rewrite(e, &|node| match node {
            Expr::Symbol(s) => AXES.iter().position(|a| a == s).map(|i| point[i].clone()),
            _ => None,
        }))
    };
    let origin = [Expr::int(0), Expr::int(0), Expr::int(0)];
    let slopes = [derived(&f, "x")?, derived(&f, "y")?, derived(&f, "z")?];
    // Alle de andre ordens leddene er like, og ingen er blandet.
    let twice = exact(&derived(&slopes[0], "x")?)?;
    for (i, slope) in slopes.iter().enumerate() {
        for (j, axis) in AXES.into_iter().enumerate() {
            let second = exact(&derived(slope, axis)?)?;
            let expected = if i == j { twice.clone() } else { Expr::int(0) };
            is_zero(&bin(Sub, &second, &expected))?.then_some(())?;
        }
    }
    if !twice.free_symbols().is_empty() || is_zero(&twice)? {
        return None;
    }
    let along = |i: usize| exact(&Expr::negate(bin(Div, &at(&slopes[i], &origin)?, &twice)));
    let center = [along(0)?, along(1)?, along(2)?];
    let squared = exact(&bin(Div, &bin(Mul, &Expr::int(-2), &at(&f, &center)?), &twice))?;
    Some((center, squared))
}
