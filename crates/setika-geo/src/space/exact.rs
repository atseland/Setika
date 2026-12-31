//! De eksakte tallene i en figur i rommet: tallene den er bygd av, med navnene satt inn, enten
//! figuren har navn, er skrevet rett inn eller er laget av en annen kommando. Punkter, linjer,
//! plan, kuler, sirkler, mangekanter og legemer leses her én gang.
//!
//! Figuren regner med flyttall. Her avgjøres det flyttallene ikke kan: om to plan er parallelle, om
//! planet rører kula, og hvor en kurve treffer en kule med radius `√13`. Svarene i radene og målene
//! leses av de samme tallene.

use std::cell::{Cell, RefCell};
use std::collections::{BTreeSet, HashMap};

use setika_expr::BinaryOp::{Add, Div, Mul, Sub};
use setika_expr::commands::{self, MeasureOp, Op, Owner, SpaceOp};
use setika_expr::{EmptyEnv, Expr, Number, RelOp, eval_f64};

use crate::construction::State;
use crate::expression::{Related, measured};
use crate::symbolic::{self, Binding, Lookup, StateLookup, rewrite};
use crate::{Definition as Built, GeoObject, ObjectKind, angles};

pub type Triple = [Expr; 3];

/// Hvor mange figurer på rad det letes gjennom. Hver figur leses én gang ([`Reader::known`]).
const DEPTH: usize = 32;

/// En figur i rommet, eller et tall.
#[derive(Debug, Clone)]
pub enum Thing {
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
pub enum Solid {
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
pub struct Reader<S> {
    source: S,
    decimal: Cell<bool>,
    known: RefCell<HashMap<String, Option<Thing>>>,
}

/// Der tallene kommer fra. Figuren kjenner det som er skrevet; radene kjenner også de eksakte
/// verdiene av mål og konstruksjoner i planet.
pub trait Source {
    fn find(&self, name: &str) -> Option<&GeoObject>;
    /// `e` regnet ut uten avrunding, og om noe av det er skrevet med desimaltall. `None` når et av
    /// tallene bare er kjent som flyttall.
    fn value(&self, e: &Expr) -> Option<(Expr, bool)>;
    /// Koordinatene til et punkt i planet.
    fn planar(&self, object: &GeoObject) -> Option<Expr>;
}

/// Det som er skrevet i figuren, med navnene satt inn. Mål og konstruksjoner i planet er flyttall
/// her og har ingen eksakt verdi.
pub(crate) struct InFigure<'s>(pub &'s State);

impl Source for InFigure<'_> {
    fn find(&self, name: &str) -> Option<&GeoObject> {
        self.0.by_name(name).ok()
    }

    fn value(&self, e: &Expr) -> Option<(Expr, bool)> {
        let written = written(self.0, e)?;
        let value = worked_out(&written).filter(|e| e.free_symbols().is_empty())?;
        Some((value, setika_cas::has_decimal(&written)))
    }

    fn planar(&self, object: &GeoObject) -> Option<Expr> {
        match &object.definition {
            Built::FreePoint { x, y } => {
                Some(Expr::Tuple(vec![same_number(*x)?, same_number(*y)?]))
            }
            Built::Expression(pair @ Expr::Tuple(_)) => Some(pair.clone()),
            _ => None,
        }
    }
}

/// `v` som tall, når tallet er nøyaktig det samme flyttallet.
fn same_number(v: f64) -> Option<Expr> {
    let n = symbolic::number(v).ok()?;
    let read = eval_f64(&n, &EmptyEnv).ok()?;
    (read.to_bits() == v.to_bits() || read == 0.0 && v == 0.0).then_some(n)
}

/// `e` med navnene satt inn, i radianer. `None` når noe i det bare er kjent som flyttall.
pub(crate) fn written(state: &State, e: &Expr) -> Option<Expr> {
    let lookup = Written { state, measured: Cell::new(false) };
    let e = if state.degrees { angles::radian_form(e) } else { e.clone() };
    let e = symbolic::expand(&e, &lookup).ok()?;
    (!lookup.measured.get()).then_some(e)
}

/// `e` med navnene satt inn, også dem som bare er kjent som flyttall. Vinklene er som skrevet.
pub(super) fn floats(state: &State, e: &Expr) -> Expr {
    symbolic::written_out(e, &StateLookup(state))
}

/// `e` forenklet. `None` når motoren rundet av underveis.
pub(crate) fn worked_out(e: &Expr) -> Option<Expr> {
    let (approximation, caveat) = (setika_cas::approximation(), setika_cas::caveat());
    setika_cas::clear_approximation();
    let value = setika_cas::simplify(e).ok();
    let exact = !setika_cas::was_approximated() && !setika_cas::caveat().searched;
    setika_cas::set_approximation(approximation);
    setika_cas::set_caveat(caveat);
    value.filter(|_| exact)
}

/// Punktet eller vektoren i planet når det er laget av andre figurer (`Vektor(A, B)`, et midtpunkt)
/// og tallene er kjent eksakt.
fn made(state: &State, object: &GeoObject) -> Option<Expr> {
    if object.kind.is_space() || measured(state, object.id, &mut BTreeSet::new()) {
        return None;
    }
    let items = crate::graph::exact_direction(state, object.id)?.to_vec();
    Some(match object.kind {
        ObjectKind::Vector => Expr::vector(items),
        _ => Expr::Tuple(items),
    })
}

/// Definisjonene i figuren. `measured` blir sann når et navn eller et mål bare er et flyttall.
struct Written<'s> {
    state: &'s State,
    measured: Cell<bool>,
}

impl Lookup for Written<'_> {
    fn binding(&self, name: &str) -> Option<Binding> {
        use ObjectKind as K;
        let binding = StateLookup(self.state).binding(name);
        let Ok(object) = self.state.by_name(name) else { return binding };
        let exact = match object.kind {
            K::Number | K::Angle => object.effective_expr().is_some(),
            K::Point | K::Vector | K::Point3 | K::Vector3 => {
                let items = InFigure(self.state)
                    .planar(object)
                    .or_else(|| object.definition.expr().cloned())
                    .map(|e| e.assigned_value().cloned().unwrap_or(e))
                    .filter(|e| e.coordinates().is_some());
                if let Some(e) = items {
                    let e = if self.state.degrees { angles::radian_form(&e) } else { e };
                    return Some(Binding::Value(e));
                }
                if let Some(e) = made(self.state, object) {
                    return Some(Binding::Value(e));
                }
                false
            }
            K::Segment | K::Segment3 | K::Arc | K::Locus => false,
            _ => true,
        };
        self.measured.set(self.measured.get() || !exact);
        binding
    }

    fn hook(&self, name: &str, args: &[Expr]) -> Option<Expr> {
        let value = StateLookup(self.state).hook(name, args)?;
        self.measured.set(true);
        Some(value)
    }

    fn defines(&self, name: &str) -> bool {
        StateLookup(self.state).defines(name)
    }

    fn is_list(&self, name: &str) -> bool {
        StateLookup(self.state).is_list(name)
    }

    fn is_matrix(&self, name: &str) -> bool {
        StateLookup(self.state).is_matrix(name)
    }

    fn definition(&self, name: &str) -> Option<Expr> {
        StateLookup(self.state).definition(name)
    }
}

pub fn bin(op: setika_expr::BinaryOp, a: &Expr, b: &Expr) -> Expr {
    Expr::binary(op, a.clone(), b.clone())
}

/// `e` regnet ut: et tall uten ukjente.
pub fn exact(e: &Expr) -> Option<Expr> {
    setika_cas::simplify(e).ok().filter(|e| e.free_symbols().is_empty())
}

pub fn exact_triple(v: &Triple) -> Option<Triple> {
    let items = v.iter().map(exact).collect::<Option<Vec<_>>>()?;
    items.try_into().ok()
}

pub fn sum(terms: impl IntoIterator<Item = Expr>) -> Expr {
    terms.into_iter().reduce(|a, b| Expr::binary(Add, a, b)).unwrap_or(Expr::int(0))
}

pub fn dot(a: &Triple, b: &Triple) -> Expr {
    sum(a.iter().zip(b).map(|(a, b)| bin(Mul, a, b)))
}

pub fn cross(a: &Triple, b: &Triple) -> Triple {
    [(1, 2), (2, 0), (0, 1)]
        .map(|(i, j)| Expr::binary(Sub, bin(Mul, &a[i], &b[j]), bin(Mul, &a[j], &b[i])))
}

/// `a + k·b`.
pub fn along(a: &Triple, k: &Expr, b: &Triple) -> Triple {
    [0, 1, 2].map(|i| Expr::binary(Add, a[i].clone(), bin(Mul, k, &b[i])))
}

pub fn from_to(p: &Triple, q: &Triple) -> Triple {
    [0, 1, 2].map(|i| bin(Sub, &q[i], &p[i]))
}

pub fn root(e: Expr) -> Expr {
    Expr::call("sqrt", vec![e])
}

pub fn length(v: &Triple) -> Option<Expr> {
    exact(&root(dot(v, v)))
}

/// Er `e` null? `None` når motoren ikke kan avgjøre det.
pub fn is_zero(e: &Expr) -> Option<bool> {
    let e = exact(e)?;
    match &e {
        Expr::Number(_) => eval_f64(&e, &EmptyEnv).ok().map(|v| v == 0.0),
        _ => setika_cas::decide(&Expr::equation(e, Expr::int(0))),
    }
}

/// Er `e` større enn null? `None` når motoren ikke kan avgjøre det.
pub fn is_positive(e: &Expr) -> Option<bool> {
    setika_cas::decide(&Expr::relation(RelOp::Gt, e.clone(), Expr::int(0)))
        .or_else(|| eval_f64(e, &EmptyEnv).ok().map(|v| v > 0.0))
}

pub fn all_zero(v: &Triple) -> Option<bool> {
    for e in v {
        if !is_zero(e)? {
            return Some(false);
        }
    }
    Some(true)
}

/// Arealvektoren til mangekanten: normalen, med arealet som lengde.
pub fn area_vector(corners: &[Triple]) -> Option<Triple> {
    let next = corners.iter().cycle().skip(1);
    let crosses: Vec<Triple> = corners.iter().zip(next).map(|(p, q)| cross(p, q)).collect();
    let half = [0, 1, 2]
        .map(|i| Expr::binary(Div, sum(crosses.iter().map(|v| v[i].clone())), Expr::int(2)));
    exact_triple(&half)
}

/// Ligger hjørnene i ett plan, avgjort eksakt?
pub fn flat(corners: &[Triple], normal: &Triple) -> Option<()> {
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

/// En fjerdedel av diskriminanten i andregradslikningen for hvor linjen `p + t·v` møter kula:
/// negativ når de ikke møtes, 0 når linjen er en tangent.
fn under_the_root(p: &Triple, v: &Triple, (m, r): (&Triple, &Expr)) -> Option<Expr> {
    let w = from_to(m, p);
    let half_b = exact(&dot(v, &w))?;
    let c = Expr::binary(Sub, dot(&w, &w), bin(Mul, r, r));
    exact(&Expr::binary(Sub, bin(Mul, &half_b, &half_b), Expr::binary(Mul, dot(v, v), c)))
}

/// Skjæringspunkt nummer `index` mellom linjen `p + t·v` og kula, i retningen linjen går.
fn line_sphere(p: &Triple, v: &Triple, (m, r): (&Triple, &Expr), index: &Expr) -> Option<Triple> {
    let w = from_to(m, p);
    let (a, half_b) = (exact(&dot(v, v))?, exact(&dot(v, &w))?);
    let distance = exact(&root(under_the_root(p, v, (m, r))?))?;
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

impl<S: Source> Reader<S> {
    pub fn new(source: S) -> Self {
        Reader { source, decimal: Cell::new(false), known: RefCell::default() }
    }

    /// Er noe av det som er lest, skrevet med desimaltall?
    pub fn has_decimal(&self) -> bool {
        self.decimal.get()
    }

    /// Figuren eller tallet `e` står for.
    pub fn read(&self, e: &Expr) -> Option<Thing> {
        self.thing(e, DEPTH)
    }

    pub fn read_object(&self, object: &GeoObject) -> Option<Thing> {
        self.object(object, DEPTH)
    }

    /// Et tall eller et regnestykke med tall, punkter og vektorer, regnet ut av motoren.
    fn calculated(&self, e: &Expr) -> Option<Thing> {
        let (value, decimal) = self.source.value(e)?;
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
        self.decimal.set(self.decimal.get() || decimal);
        Some(thing)
    }

    fn thing(&self, e: &Expr, depth: usize) -> Option<Thing> {
        let depth = depth.checked_sub(1)?;
        match e {
            Expr::Symbol(name) => {
                if let Some(known) = self.known.borrow().get(name) {
                    return known.clone();
                }
                let object = self.source.find(name)?;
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
            _ => match self.source.planar(object)? {
                point @ Expr::Tuple(_) => self.thing(&point, depth),
                _ => None,
            },
        }
    }

    /// Tallene i likningen, med navnene satt inn; `x`, `y` og `z` står.
    pub fn numbers_in(&self, equation: &Expr) -> Option<Expr> {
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
            let crossing = || two_lines((&p, &u), (&q, &v));
            crossing().or_else(|| shared_end(a, b)).map(T::Point)
        }
        _ => None,
    }
}

/// Enden to linjestykker på samme linje har felles; figuren har avgjort at de ikke har mer.
fn shared_end(a: &Thing, b: &Thing) -> Option<Triple> {
    let (Thing::Segment(p, q), Thing::Segment(r, s)) = (a, b) else { return None };
    let same = |a: &&Triple, b: &Triple| all_zero(&from_to(a, b)) == Some(true);
    [p, q].into_iter().find(|end| same(end, r) || same(end, s)).cloned()
}

/// Hva to eller tre figurer har felles.
#[derive(Debug, PartialEq)]
pub enum Common {
    Point,
    TwoPoints,
    Line,
    Circle,
    /// Ingenting, eller et helt plan.
    Other,
}

/// Hva figurene har felles, avgjort av motoren. `None` for andre figurer og når den ikke kan
/// avgjøre det. For linjestykker, der endene også teller, gjelder figuren.
pub fn common(crossed: &[Thing]) -> Option<Common> {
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
                false if is_positive(&rest)? => Common::Circle,
                false => Common::Other,
            })
        }
        [T::Plane(n, _), T::Line(_, v)] | [T::Line(_, v), T::Plane(n, _)] => plane_line(n, v),
        [T::Sphere(m, r), T::Line(p, v), ..] | [T::Line(p, v), T::Sphere(m, r), ..] => {
            let rest = under_the_root(p, v, (m, r))?;
            Some(match is_zero(&rest)? {
                true => Common::Point,
                false if is_positive(&rest)? => Common::TwoPoints,
                false => Common::Other,
            })
        }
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

/// Er figurene den samme, eller ligger linjen eller linjestykket i planet? `Unknown` når de møtes likevel, så tett at
/// figuren ikke fant det. `None` når motoren ikke kan avgjøre det.
pub(super) fn coincide(a: &Thing, b: &Thing) -> Option<Related> {
    use Thing as T;
    let zero = |e: Expr| is_zero(&e).map(Related::from);
    let whole = |t: &Thing| match t {
        T::Segment(p, q) => exact_triple(&from_to(p, q)).map(|v| T::Line(p.clone(), v)),
        other => Some(other.clone()),
    };
    let (a, b) = (&whole(a)?, &whole(b)?);
    match (a, b) {
        (T::Plane(n, d), T::Plane(m, e)) => match all_zero(&cross(n, m))? {
            true => {
                all_zero(&[0, 1, 2].map(|i| bin(Sub, &bin(Mul, &n[i], e), &bin(Mul, &m[i], d))))
                    .map(Related::from)
            }
            false => Some(Related::Unknown),
        },
        (T::Plane(n, d), T::Line(p, v)) | (T::Line(p, v), T::Plane(n, d)) => {
            match is_zero(&dot(n, v))? {
                true => zero(bin(Sub, &dot(n, p), d)),
                false => Some(Related::Unknown),
            }
        }
        (T::Line(p, u), T::Line(q, v)) => match all_zero(&cross(u, v))? {
            true => all_zero(&cross(u, &from_to(p, q))).map(Related::from),
            false if two_lines((p, u), (q, v)).is_some() => Some(Related::Unknown),
            false => Some(Related::No),
        },
        (T::Sphere(m, r), T::Sphere(n, s)) => match all_zero(&from_to(m, n))? {
            true => zero(bin(Sub, r, s)),
            false => Some(Related::Unknown),
        },
        _ => None,
    }
}

/// Møtes ikke kulene, avgjort av motoren?
pub(super) fn spheres_apart((m, r): (&Triple, &Expr), (n, s): (&Triple, &Expr)) -> Option<bool> {
    let between = from_to(m, n);
    let away = dot(&between, &between);
    let (sum, gap) = (bin(Add, r, s), bin(Sub, r, s));
    let outside = exact(&bin(Sub, &away, &bin(Mul, &sum, &sum)))?;
    let inside = exact(&bin(Sub, &bin(Mul, &gap, &gap), &away))?;
    Some(is_positive(&outside)? || is_positive(&inside)?)
}

/// Kvadratet av radien i snittet mellom et plan og en kule. Negativt når de ikke møtes.
fn left_of_radius((n, d): (&Triple, &Expr), (m, r): (&Triple, &Expr)) -> Option<Expr> {
    let over = Expr::binary(Sub, dot(n, m), d.clone());
    let away = Expr::binary(Div, bin(Mul, &over, &over), dot(n, n));
    exact(&Expr::binary(Sub, bin(Mul, r, r), away))
}

/// `Kule(M, r)` skrevet rett inn.
pub fn written_sphere(arg: &Expr) -> bool {
    matches!(arg, Expr::Call { name, .. }
        if commands::named(name).any(|r| r.op == Op::Space(SpaceOp::Sphere)))
}

/// Planet skrevet som likning eller `Plan(likning)`: venstre side minus høyre, og normalen. `None`
/// når det ikke er et plan.
pub fn plane_function(plane: &Expr) -> Option<(Expr, Vec<Expr>)> {
    let equation = match plane {
        Expr::Call { name, args }
            if commands::named(name).any(|r| r.op == Op::Space(SpaceOp::Plane)) =>
        {
            match args.as_slice() {
                [e] => e,
                _ => return None,
            }
        }
        e => e,
    };
    let Expr::Equation { lhs, rhs } = equation else { return None };
    let f = Expr::binary(Sub, (**lhs).clone(), (**rhs).clone());
    let normal = ["x", "y", "z"]
        .iter()
        .map(|v| setika_cas::derivative(&f, v, 1).ok().filter(|n| n.free_symbols().is_empty()))
        .collect::<Option<_>>()?;
    Some((f, normal))
}

/// Sentrum og radius til en kule i rommet, skrevet som `Kule(M, r)` eller som likning i `x`, `y`
/// og `z`.
pub fn sphere_parts(form: &Expr) -> Option<(Expr, Expr)> {
    let sphere = written_sphere(form)
        || matches!(form, Expr::Equation { .. } if form.free_symbols().iter().any(|n| n == "z"));
    if !sphere {
        return None;
    }
    let center = commands::of(Owner::Construction)
        .find(|r| matches!(r.op, Op::Construction { tag: "Center", .. }))?;
    let radius = commands::norwegian(Op::Measure(MeasureOp::Radius));
    let one = std::slice::from_ref(form);
    Some((
        setika_cas::space_measure(center.name(), one).ok().flatten()?,
        setika_cas::space_measure(radius, one).ok().flatten()?,
    ))
}

/// Sier de eksakte tallene noe annet enn figuren om hva de to eller tre objektene har felles? Figuren
/// kan ta to plan som nesten er parallelle, for parallelle. `false` når de eksakte tallene ikke er
/// kjent.
pub(super) fn contradicts(state: &State, crossed: &[Expr], figure: &Common) -> bool {
    let reader = Reader::new(InFigure(state));
    let crossed = crossed.iter().map(|a| reader.read(a)).collect::<Option<Vec<_>>>();
    crossed.and_then(|crossed| common(&crossed)).is_some_and(|exact| exact != *figure)
}
