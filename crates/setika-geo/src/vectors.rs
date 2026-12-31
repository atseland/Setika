//! Vektorregning i planet og i rommet: `u + v`, `2u`, `u·v`, `|u|`, `A + u`, `Projeksjon(u, v)`,
//! `Enhetsvektor(u)` og `Vektor((1, 2))`.
//!
//! Et vektoruttrykk **skrives om til komponentuttrykk** med målefunksjonene `x(…)` og `y(…)`:
//! `u·v` blir `x(u) x(v) + y(u) y(v)`, i rommet med `z(…)` i tillegg. Utregningen skjer dermed i den ene felles evaluatoren, og
//! avhengigheter, navnebytte og lagring (av uttrykket slik det er skrevet) følger av seg selv.
//! Et punkt pluss en vektor er et punkt. Vektorer som
//! regnes ut tegnes fra origo.

use setika_expr::Message;
use setika_expr::msg;
use std::borrow::Cow;
use std::collections::BTreeSet;

use setika_cas as cas;
use setika_expr::commands::{self, MeasureOp, Op, Owner, SpaceOp};
use setika_expr::{BinaryOp, Expr, UnaryOp, eval_f64, is_builtin_function};

use crate::command;
use crate::construction::State;
use crate::expression::{self, Checked, GeoEnv};
use crate::space::SpaceValue;
use crate::symbolic::{self, StateLookup};
use crate::{Construction, Dimension, GeoError, GeoValue, ObjectKind, Point2, lists};
use setika_space::Vec3;

use setika_expr::commands::VectorOp as Function;

fn function(name: &str, count: usize) -> Option<Function> {
    let row = commands::find(Owner::Vector, name)?;
    match row.op {
        Op::Vector(function) if row.arity.accepts(count) => Some(function),
        _ => None,
    }
}

/// Står det et punkt eller en vektor med tre koordinater i uttrykket?
fn writes_space_point(expr: &Expr) -> bool {
    expr.coordinates().is_some_and(|c| c.len() == 3)
        || expr.children().into_iter().any(writes_space_point)
}

/// Er `name` `Tangentvektor`, som tar en kurve og parameteren (B27)?
pub(crate) fn is_tangent(name: &str) -> bool {
    commands::find(Owner::Vector, name)
        .is_some_and(|row| matches!(row.op, Op::Vector(Function::Tangent)))
}

/// `Punkt(v)`: punktet `O + v`.
pub(crate) fn is_point_of_vector(name: &str) -> bool {
    commands::find(Owner::Vector, name)
        .is_some_and(|row| matches!(row.op, Op::Vector(Function::Point)))
}

/// Navnet på en vektorfunksjon som gir en vektor ut fra vektorer: `Projeksjon`, `Enhetsvektor`.
pub(crate) fn gives_vector(name: &str) -> bool {
    commands::find(Owner::Vector, name)
        .is_some_and(|row| matches!(row.op, Op::Vector(Function::Projection | Function::Unit)))
}

/// Er dette et kall av en vektorfunksjon i planet? Et objekt med samme navn går foran, og
/// romkommandoene tar vektorene i rommet.
pub(crate) fn is_call(state: &State, name: &str, args: &[Expr]) -> bool {
    function(name, args.len()).is_some()
        && state.by_name(name).is_err()
        && command::reaches(Owner::Vector, state, name, args)
}

/// `Vektor(A, B)` skrevet inne i et regnestykke.
fn is_between(state: &State, name: &str, args: &[Expr]) -> bool {
    commands::named(name).any(|c| c.op == Op::Vector(Function::Position))
        && args.len() == 2
        && command::reaches(Owner::Vector, state, name, args)
        && args.iter().all(|a| pairish(state, a))
}

/// `Kryssprodukt(u, v)` av to vektorer i rommet (D344). I planet er det ingen vektor.
fn is_cross(state: &State, name: &str, args: &[Expr]) -> bool {
    state.dimension == Dimension::Space
        && args.len() == 2
        && commands::named(name).any(|c| c.op == Op::Measure(MeasureOp::Cross))
        && args.iter().all(|a| pairish(state, a))
}

/// Vektorproduktet av to romvektorer.
fn cross(a: Vec<Expr>, b: Vec<Expr>) -> Result<Low, GeoError> {
    let [a1, a2, a3] = a.as_slice() else {
        return Err(invalid(msg!("geo.vectorRequired")));
    };
    let [b1, b2, b3] = b.as_slice() else {
        return Err(invalid(msg!("geo.vectorRequired")));
    };
    let term = |p: &Expr, q: &Expr, r: &Expr, t: &Expr| {
        bin(
            BinaryOp::Sub,
            bin(BinaryOp::Mul, p.clone(), q.clone()),
            bin(BinaryOp::Mul, r.clone(), t.clone()),
        )
    };
    Ok(Low::Tuple(
        vec![term(a2, b3, a3, b2), term(a3, b1, a1, b3), term(a1, b2, a2, b1)],
        Sort::Vector,
    ))
}

/// Står uttrykket for et tallpar: et punkt eller en vektor?
fn pairish(state: &State, expr: &Expr) -> bool {
    match expr {
        Expr::Symbol(s) => state.by_name(s).is_ok_and(|o| sort_of(state, o.kind).is_some()),
        Expr::Tuple(v) => v.len() == width(state),
        Expr::Unary { op: UnaryOp::Neg, expr } => pairish(state, expr),
        Expr::Binary { op, lhs, rhs } => match op {
            BinaryOp::Add | BinaryOp::Sub => pairish(state, lhs) || pairish(state, rhs),
            BinaryOp::Mul => pairish(state, lhs) != pairish(state, rhs),
            BinaryOp::Div => pairish(state, lhs),
            BinaryOp::Cross => {
                state.dimension == Dimension::Space && pairish(state, lhs) && pairish(state, rhs)
            }
            _ => false,
        },
        Expr::Call { name, args } => {
            written_space_vector(state, expr).is_some()
                || is_call(state, name, args)
                || is_cross(state, name, args)
                || is_between(state, name, args)
                || lists::claims(name, args, &StateLookup(state)) == Some(lists::Op::Element)
                    && matches!(
                        lists::static_kind(state, expr),
                        Some(ObjectKind::Point | ObjectKind::Vector)
                    )
        }
        _ => false,
    }
}

/// Er selve noden en vektoroperasjon?
pub(crate) fn is_operation(state: &State, expr: &Expr) -> bool {
    match expr {
        Expr::Unary { op: UnaryOp::Neg, expr } => pairish(state, expr),
        Expr::Binary { op, lhs, rhs } => {
            !matches!(op, BinaryOp::And | BinaryOp::Or)
                && (pairish(state, lhs) || pairish(state, rhs))
        }
        Expr::Call { name, args } => {
            is_call(state, name, args)
                || is_cross(state, name, args)
                || name == "abs" && matches!(args.as_slice(), [a] if pairish(state, a))
        }
        _ => false,
    }
}

/// Inneholder uttrykket en vektoroperasjon? Argumentene til målefunksjoner og listekommandoer er
/// objekter og lister, og regnes ikke om her.
fn involves(state: &State, expr: &Expr) -> bool {
    if is_operation(state, expr) {
        return true;
    }
    match expr {
        Expr::Call { name, args }
            if expression::is_hook(name)
                || lists::claims(name, args, &StateLookup(state)).is_some() =>
        {
            false
        }
        Expr::Assign { .. } => false,
        other => other.children().into_iter().any(|c| involves(state, c)),
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Sort {
    Vector,
    Point,
}

/// Hvor mange koordinater et punkt eller en vektor har: to i planet, tre i rommet.
fn width(state: &State) -> usize {
    if state.dimension == Dimension::Space { 3 } else { 2 }
}

/// Er et objekt av typen et punkt eller en vektor i konstruksjonens dimensjon?
fn sort_of(state: &State, kind: ObjectKind) -> Option<Sort> {
    match (state.dimension, kind) {
        (Dimension::Space, ObjectKind::Point3) | (Dimension::Plane, ObjectKind::Point) => {
            Some(Sort::Point)
        }
        (Dimension::Space, ObjectKind::Vector3) | (Dimension::Plane, ObjectKind::Vector) => {
            Some(Sort::Vector)
        }
        _ => None,
    }
}

/// Komponentene til `[a, b, c]` i rommet. I planet tar [`is_call`] vektoren; i rommet er den en
/// romkommando, men inne i et regnestykke regnes den her.
fn written_space_vector<'a>(state: &State, expr: &'a Expr) -> Option<&'a [Expr]> {
    (state.dimension == Dimension::Space)
        .then(|| expr.vector_items())
        .flatten()
        .filter(|v| v.len() == 3)
}

/// Komponentmålene, `x(…)`, `y(…)` og i rommet `z(…)`.
const AXES: [&str; 3] = ["x", "y", "z"];

enum Low {
    Scalar(Expr),
    /// Komponentene til et punkt eller en vektor, to eller tre.
    Tuple(Vec<Expr>, Sort),
}

fn invalid(message: Message) -> GeoError {
    GeoError::InvalidExpression(message)
}

fn bin(op: BinaryOp, a: Expr, b: Expr) -> Expr {
    Expr::binary(op, a, b)
}

/// Skalarproduktet av to like lange komponentlister.
fn dot_all(a: &[Expr], b: &[Expr]) -> Expr {
    a.iter()
        .zip(b)
        .map(|(x, y)| bin(BinaryOp::Mul, x.clone(), y.clone()))
        .reduce(|sum, term| bin(BinaryOp::Add, sum, term))
        .unwrap_or_else(|| Expr::int(0))
}

fn dot(a: &Expr, b: &Expr, c: &Expr, d: &Expr) -> Expr {
    dot_all(&[a.clone(), b.clone()], &[c.clone(), d.clone()])
}

fn norm(v: &[Expr]) -> Expr {
    Expr::call("sqrt", vec![dot_all(v, v)])
}

fn each(v: Vec<Expr>, f: impl Fn(Expr) -> Expr) -> Vec<Expr> {
    v.into_iter().map(f).collect()
}

fn combine(op: BinaryOp, a: Sort, b: Sort, source: &Expr) -> Result<Sort, GeoError> {
    use Sort::{Point, Vector};
    match (op, a, b) {
        (BinaryOp::Sub, Point, Point) => Err(invalid(cas::point_difference(source))),
        (BinaryOp::Add, Point, Point) | (BinaryOp::Sub, Vector, Point) => {
            Err(invalid(msg!("cas.pointSum")))
        }
        (_, Vector, Vector) => Ok(Vector),
        _ => Ok(Point),
    }
}

fn tuple(state: &State, expr: &Expr) -> Result<Vec<Expr>, GeoError> {
    match lower(state, expr)? {
        Low::Tuple(v, _) => Ok(v),
        Low::Scalar(_) => Err(invalid(msg!("geo.vectorRequired"))),
    }
}

fn number(state: &State, expr: &Expr) -> Result<Expr, GeoError> {
    match lower(state, expr)? {
        Low::Scalar(e) => Ok(e),
        Low::Tuple(..) => Err(invalid(msg!("geo.vectorNotNumber"))),
    }
}

/// Den rette linja, strålen eller linjestykket `expr` står for, i planet.
fn straight<'a>(state: &'a State, expr: &Expr) -> Option<&'a crate::GeoObject> {
    let Expr::Symbol(name) = expr else { return None };
    let object = state.by_name(name).ok()?;
    (state.dimension == Dimension::Plane && object.kind.is_straight()).then_some(object)
}

/// Retningen til en rett linje som tall, slik den står nå. `Projeksjon(u, l)` projiserer på
/// linja; lengden og fortegnet på retningen faller bort i formelen. Linja blir en forelder i
/// [`check`], så projeksjonen regnes på nytt når linja flytter seg.
fn direction(object: &crate::GeoObject) -> Result<Vec<Expr>, GeoError> {
    let undefined = || invalid(msg!("geo.noValueDefined"));
    let d = object.value.as_linear().ok_or_else(undefined)?.dir;
    [d.x, d.y].into_iter().map(|c| symbolic::number(c).map_err(invalid)).collect()
}

/// De rette linjene uttrykket projiserer på (`Projeksjon(u, l)`).
fn projected_on(state: &State, expr: &Expr, into: &mut BTreeSet<crate::ObjectId>) {
    if let Expr::Call { name, args } = expr
        && matches!(function(name, args.len()), Some(Function::Projection))
        && let Some(object) = args.get(1).and_then(|a| straight(state, a))
    {
        into.insert(object.id);
    }
    for child in expr.children() {
        projected_on(state, child, into);
    }
}

/// Uttrykket skrevet med komponenter.
fn lower(state: &State, expr: &Expr) -> Result<Low, GeoError> {
    let components = |sort| {
        let axes = AXES[..width(state)].iter();
        Low::Tuple(axes.map(|axis| Expr::call(*axis, vec![expr.clone()])).collect(), sort)
    };
    let numbers = |v: &[Expr]| v.iter().map(|e| number(state, e)).collect::<Result<Vec<_>, _>>();
    if let Some(v) = written_space_vector(state, expr) {
        return Ok(Low::Tuple(numbers(v)?, Sort::Vector));
    }
    Ok(match expr {
        Expr::Symbol(s) => match state.by_name(s).ok().and_then(|o| sort_of(state, o.kind)) {
            Some(sort) => components(sort),
            None => Low::Scalar(expr.clone()),
        },
        Expr::Tuple(v) if v.len() == width(state) => Low::Tuple(numbers(v)?, Sort::Point),
        Expr::Unary { op, expr: inner } => match lower(state, inner)? {
            Low::Scalar(e) => Low::Scalar(Expr::unary(*op, e)),
            Low::Tuple(_, Sort::Point) if *op == UnaryOp::Neg => {
                return Err(invalid(cas::point_operation(expr, true)));
            }
            Low::Tuple(v, sort) if *op == UnaryOp::Neg => Low::Tuple(each(v, Expr::negate), sort),
            Low::Tuple(..) => return Err(invalid(msg!("geo.notWithVector"))),
        },
        Expr::Binary { op, lhs, rhs } => match (
            *op,
            lower(state, lhs).map_err(|e| match e {
                GeoError::InvalidExpression(m) => invalid(cas::midpoint_hint(expr, m)),
                e => e,
            })?,
            lower(state, rhs)?,
        ) {
            (op, Low::Scalar(a), Low::Scalar(b)) => Low::Scalar(bin(op, a, b)),
            (op @ (BinaryOp::Add | BinaryOp::Sub), Low::Tuple(a, s), Low::Tuple(b, t)) => {
                let sum = a.into_iter().zip(b).map(|(a, b)| bin(op, a, b)).collect();
                Low::Tuple(sum, combine(op, s, t, expr)?)
            }
            (BinaryOp::Add | BinaryOp::Sub, ..) => {
                return Err(invalid(msg!("geo.scalarPlusVector")));
            }
            (BinaryOp::Mul | BinaryOp::Div | BinaryOp::Pow, Low::Tuple(_, Sort::Point), _) => {
                return Err(invalid(cas::point_operation(expr, true)));
            }
            (BinaryOp::Mul, _, Low::Tuple(_, Sort::Point)) => {
                return Err(invalid(cas::point_operation(expr, false)));
            }
            (BinaryOp::Mul, Low::Tuple(a, _), Low::Tuple(b, _)) => Low::Scalar(dot_all(&a, &b)),
            (BinaryOp::Mul, Low::Scalar(k), Low::Tuple(v, s)) => {
                Low::Tuple(each(v, |x| bin(BinaryOp::Mul, k.clone(), x)), s)
            }
            (op @ (BinaryOp::Mul | BinaryOp::Div), Low::Tuple(v, s), Low::Scalar(k)) => {
                Low::Tuple(each(v, |x| bin(op, x, k.clone())), s)
            }
            (BinaryOp::Pow, Low::Tuple(v, _), Low::Scalar(k)) if k == Expr::int(2) => {
                Low::Scalar(dot_all(&v, &v))
            }
            // `Kryssprodukt(u, v)` er tolket som `u × v`.
            (BinaryOp::Cross, Low::Tuple(a, _), Low::Tuple(b, _))
                if state.dimension == Dimension::Space =>
            {
                cross(a, b)?
            }
            _ => return Err(invalid(msg!("geo.notWithVector"))),
        },
        Expr::Call { name, args } if name == "abs" && args.len() == 1 => {
            Low::Scalar(match lower(state, &args[0])? {
                Low::Scalar(e) => Expr::call("abs", vec![e]),
                Low::Tuple(v, _) => norm(&v),
            })
        }
        Expr::Call { name, args } if is_call(state, name, args) => {
            let v = tuple(state, &args[0])?;
            match function(name, args.len()) {
                Some(Function::Projection) => {
                    let onto = match straight(state, &args[1]) {
                        Some(object) => direction(object)?,
                        None => tuple(state, &args[1])?,
                    };
                    let k = bin(BinaryOp::Div, dot_all(&v, &onto), dot_all(&onto, &onto));
                    Low::Tuple(each(onto, |c| bin(BinaryOp::Mul, k.clone(), c)), Sort::Vector)
                }
                Some(Function::Unit) => {
                    let length = norm(&v);
                    Low::Tuple(each(v, |c| bin(BinaryOp::Div, c, length.clone())), Sort::Vector)
                }
                Some(Function::Point) => Low::Tuple(v, Sort::Point),
                // Kurven er ikke et objekt i figuren; kallet skrives om før det kommer hit.
                Some(Function::Tangent) => return Err(invalid(msg!("cas.tangentCurve"))),
                _ => Low::Tuple(v, Sort::Vector),
            }
        }
        Expr::Call { name, args } if is_cross(state, name, args) => {
            cross(tuple(state, &args[0])?, tuple(state, &args[1])?)?
        }
        Expr::Call { name, args } if is_between(state, name, args) => {
            let (a, b) = (tuple(state, &args[0])?, tuple(state, &args[1])?);
            Low::Tuple(b.into_iter().zip(a).map(|(b, a)| bin(BinaryOp::Sub, b, a)).collect(), {
                Sort::Vector
            })
        }
        Expr::Call { .. } if pairish(state, expr) => components(Sort::Point),
        Expr::Call { name, args }
            if !expression::is_hook(name)
                && lists::claims(name, args, &StateLookup(state)).is_none() =>
        {
            let args = args.iter().map(|a| number(state, a)).collect::<Result<_, _>>()?;
            Low::Scalar(Expr::call(name.clone(), args))
        }
        Expr::Relation { op, lhs, rhs } => {
            Low::Scalar(Expr::relation(*op, number(state, lhs)?, number(state, rhs)?))
        }
        other => Low::Scalar(other.clone()),
    })
}

/// Komponentene i et regnestykke med vektorer.
pub(crate) fn computed(state: &State, expr: &Expr) -> Option<Vec<Expr>> {
    match lower(state, expr).ok()? {
        Low::Tuple(items, Sort::Vector) => Some(items),
        _ => None,
    }
}

/// Skal hele definisjonen tolkes som vektorregning?
fn claims(state: &State, expr: &Expr) -> bool {
    match expr {
        Expr::Symbol(_) => pairish(state, expr),
        Expr::Unary { .. } | Expr::Binary { .. } | Expr::Call { .. } => involves(state, expr),
        _ => false,
    }
}

/// Typesjekk et regnestykke med vektorer. `None` når uttrykket ikke har noen.
pub(crate) fn check(state: &State, expr: &Expr) -> Option<Result<Checked, GeoError>> {
    if !claims(state, expr) {
        return None;
    }
    let check = || {
        let mut parents = BTreeSet::new();
        projected_on(state, expr, &mut parents);
        let kind = match lower(state, expr)? {
            Low::Scalar(e) => {
                expression::walk(state, &e, &[], &mut parents)?;
                ObjectKind::Number
            }
            Low::Tuple(v, sort) => {
                for c in &v {
                    expression::walk(state, c, &[], &mut parents)?;
                }
                match (sort, v.len()) {
                    (Sort::Vector, 3) => ObjectKind::Vector3,
                    (Sort::Point, 3) => ObjectKind::Point3,
                    (Sort::Vector, _) => ObjectKind::Vector,
                    (Sort::Point, _) => ObjectKind::Point,
                }
            }
        };
        Ok(Checked { kind, parents: parents.into_iter().collect() })
    };
    Some(check())
}

/// Verdien når regnestykket gir et punkt eller en vektor; `None` ellers.
pub(crate) fn value(state: &State, expr: &Expr) -> Option<GeoValue> {
    if !claims(state, expr) {
        return None;
    }
    let Ok(Low::Tuple(v, sort)) = lower(state, expr) else { return None };
    let env = GeoEnv::new(state);
    let eval = |e: &Expr| eval_f64(e, &env).unwrap_or(f64::NAN);
    if let [x, y, z] = v.as_slice() {
        let p = Vec3::new(eval(x), eval(y), eval(z));
        if !(p.x.is_finite() && p.y.is_finite() && p.z.is_finite()) {
            return Some(GeoValue::Undefined);
        }
        return Some(GeoValue::Space(if sort == Sort::Vector {
            SpaceValue::Vector { start: Vec3::new(0.0, 0.0, 0.0), end: p }
        } else {
            SpaceValue::Point(p)
        }));
    }
    let [x, y] = v.as_slice() else { return None };
    let p = Point2::new(eval(x), eval(y));
    Some(
        if sort == Sort::Vector {
            GeoValue::Vector { start: Point2::new(0.0, 0.0), end: p }
        } else {
            GeoValue::Point(p)
        }
        .finite(),
    )
}

impl Construction {
    /// Koordinatene til en kurve i `param` skrevet som regnestykke, `(1, 2) + t*[3, 1]` (B27): i
    /// planet skrevet ut i komponenter, så kurven følger punktene og vektorene den nevner, og i
    /// rommet regnet ut av den symbolske motoren når den bare nevner tall. `None` når uttrykket
    /// ikke gir et punkt eller en vektor.
    pub fn curve_coordinates(&self, value: &Expr, param: &str) -> Option<Expr> {
        let state = &self.state;
        let object = |name: &str| {
            state
                .by_name(name)
                .is_ok_and(|o| matches!(o.kind, ObjectKind::Point | ObjectKind::Vector))
        };
        if value.coordinates().is_some() || object(param) {
            return None;
        }
        // Nevner uttrykket punkter eller vektorer i figuren, skrives det ut i komponenter, i
        // planet og i rommet (E88), så kurven følger dem.
        let names_object = value.free_symbols().iter().any(|n| {
            n != param && state.by_name(n).is_ok_and(|o| sort_of(state, o.kind).is_some())
        });
        if self.dimension() == Dimension::Space && !names_object {
            // Bare et uttrykk med et skrevet punkt eller en vektor i rommet regnes ut: motoren
            // skal ikke regne om hver funksjon av én variabel hver gang radene leses. Rommet har
            // ingen komponentform, så nevner uttrykket annet enn tall og funksjoner (et punkt, en
            // vektor), regnes det ikke ut.
            if !writes_space_point(value)
                || value.free_symbols().iter().filter(|n| *n != param).any(|n| {
                    state.by_name(n).is_ok_and(|o| {
                        !matches!(
                            o.kind,
                            ObjectKind::Number | ObjectKind::Angle | ObjectKind::Function
                        )
                    })
                })
            {
                return None;
            }
            let lookup = symbolic::FunctionsOnly { state, param };
            let worked = symbolic::evaluate(value, &lookup).ok()?;
            return worked.coordinates().filter(|c| c.len() == 3).is_some().then_some(worked);
        }
        if !claims(state, value) {
            return None;
        }
        Some(match lower(state, value).ok()? {
            Low::Tuple(v, Sort::Point) => Expr::Tuple(v),
            Low::Tuple(v, Sort::Vector) => Expr::vector(v),
            Low::Scalar(_) => return None,
        })
    }
}

/// Et tallutttrykk klart for evaluatoren: vektorregningen skrevet ut i komponenter.
pub(crate) fn scalar<'a>(state: &State, expr: &'a Expr) -> Cow<'a, Expr> {
    if involves(state, expr)
        && let Ok(Low::Scalar(e)) = lower(state, expr)
    {
        return Cow::Owned(e);
    }
    Cow::Borrowed(expr)
}

/// Typesjekk en vektoroperasjon der det skal stå et tall; gir det omskrevne uttrykket.
pub(crate) fn as_number(state: &State, expr: &Expr) -> Option<Result<Expr, GeoError>> {
    is_operation(state, expr).then(|| number(state, expr))
}

impl Construction {
    /// Tallutttrykket med vektorregningen skrevet ut i komponenter, for den eksakte visningen.
    pub fn scalar_form<'a>(&self, expr: &'a Expr) -> Cow<'a, Expr> {
        scalar(&self.state, expr)
    }
}

/// Står argumentet for en vektor eller et punkt som regnes ut uten konstruksjonen: et tallpar,
/// en vektor skrevet `[a, b]`, eller et kall av en brukerfunksjon (`r(3)`)? Navn på objekter og
/// romkommandoer regnes ikke med: dem måler geometrien.
fn written_vector(arg: &Expr) -> bool {
    written_shape(arg)
        || match arg {
            Expr::Tuple(v) => matches!(v.len(), 2 | 3),
            Expr::Call { name, .. } => {
                arg.vector_items().is_some_and(|v| matches!(v.len(), 2 | 3))
                    || (commands::named(name).next().is_none() && !is_builtin_function(name))
            }
            // Et regnestykke av slike (`P(1, 2) - P(0, 0)`, `2*[1, 2]`) regnes også uten figuren
            // (E61 (6)); ellers ble vinkelen ikke omregnet i gradmodus.
            Expr::Unary { op: UnaryOp::Neg, expr } => written_vector(expr),
            Expr::Binary { op: BinaryOp::Add | BinaryOp::Sub, lhs, rhs } => {
                written_vector(lhs) && written_vector(rhs)
            }
            Expr::Binary { op: BinaryOp::Mul, lhs, rhs } => {
                (written_vector(lhs) && plain_number(rhs))
                    || (plain_number(lhs) && written_vector(rhs))
            }
            Expr::Binary { op: BinaryOp::Div, lhs, rhs } => {
                written_vector(lhs) && plain_number(rhs)
            }
            _ => false,
        }
}

/// Et tall uten navn i (`2`, `sqrt(3)/2`).
fn plain_number(expr: &Expr) -> bool {
    expr.free_symbols().is_empty() && !written_vector(expr)
}

/// En linje eller et plan i rommet skrevet rett ut: en likning, eller `Linje`/`Plan` av tall.
/// Vinkelen mellom dem regner CAS-motoren eksakt, i radianer.
fn written_shape(arg: &Expr) -> bool {
    match arg {
        Expr::Equation { .. } => true,
        Expr::Call { name, args } => {
            let is = |op| commands::named(name).any(|c| c.op == Op::Space(op));
            (is(SpaceOp::Line) || is(SpaceOp::Plane))
                && (args.iter().all(|a| components(a).is_some_and(|v| v.len() == 3))
                    || matches!(args.as_slice(), [Expr::Equation { .. }]))
        }
        _ => false,
    }
}

/// Står argumentet for en vektor eller et punkt som regnes ut uten konstruksjonen (se
/// [`is_literal_angle`])?
pub(crate) fn is_written_argument(arg: &Expr) -> bool {
    written_vector(arg)
}

/// Er dette `Vinkel` av tallpar eller vektorer skrevet rett ut (`(1, 0)`, `[1, 0]`, `r(3)`)? Den
/// regner den symbolske motoren eksakt, i radianer, så i gradmodus regnes den om som de andre
/// funksjonene som gir en vinkel.
pub(crate) fn is_literal_angle(name: &str, args: &[Expr]) -> bool {
    is_angle_command(name, args.len()) && args.iter().all(written_vector)
}

/// Er navnet `Vinkel` med to eller tre argumenter?
pub(crate) fn is_angle_command(name: &str, count: usize) -> bool {
    commands::named(name).any(|c| c.op == Op::Measure(MeasureOp::Angle)) && matches!(count, 2 | 3)
}

/// Står uttrykket for en vektor eller et punkt skrevet med tall (`(1, 2, 3)`, `[1, 2]`)?
pub(crate) fn is_written_vector(expr: &Expr) -> bool {
    components(expr).is_some_and(|v| matches!(v.len(), 2 | 3))
}

/// Komponentene til en vektor eller et punkt, også regnet ut av et regnestykke av slike
/// (`(1, 2) - (0, 0)`, `2*[1, 2]`), komponent for komponent.
fn reduced(arg: &Expr) -> Option<Vec<Expr>> {
    let each = |a: Vec<Expr>, b: Vec<Expr>, op: BinaryOp| {
        (a.len() == b.len())
            .then(|| a.into_iter().zip(b).map(|(x, y)| bin(op, x, y)).collect::<Vec<_>>())
    };
    let scaled =
        |v: Vec<Expr>, k: &Expr, op| v.into_iter().map(|x| bin(op, x, k.clone())).collect();
    match arg {
        Expr::Unary { op: UnaryOp::Neg, expr } => {
            Some(reduced(expr)?.into_iter().map(|x| Expr::unary(UnaryOp::Neg, x)).collect())
        }
        Expr::Binary { op: op @ (BinaryOp::Add | BinaryOp::Sub), lhs, rhs } => {
            each(reduced(lhs)?, reduced(rhs)?, *op)
        }
        Expr::Binary { op: BinaryOp::Mul, lhs, rhs } => match (reduced(lhs), reduced(rhs)) {
            (Some(v), None) => Some(scaled(v, rhs, BinaryOp::Mul)),
            (None, Some(v)) => Some(scaled(v, lhs, BinaryOp::Mul)),
            _ => None,
        },
        Expr::Binary { op: BinaryOp::Div, lhs, rhs } if reduced(rhs).is_none() => {
            Some(scaled(reduced(lhs)?, rhs, BinaryOp::Div))
        }
        other => components(other).map(<[Expr]>::to_vec),
    }
}

/// Tallparet bak et argument som er regnet ut: et punkt eller en vektor skrevet `[a, b]`.
fn components(arg: &Expr) -> Option<&[Expr]> {
    match arg {
        Expr::Tuple(v) => Some(v),
        other => other.vector_items(),
    }
}

/// I rommet er vinkelen uorientert. Bruk skalarproduktet og lengdene.
fn space_angle(args: &[Expr]) -> Option<Expr> {
    let tuples = args
        .iter()
        .map(|a| match a {
            Expr::Tuple(v) if v.len() == 3 => Some(v.as_slice()),
            _ => None,
        })
        .collect::<Option<Vec<_>>>()?;
    let delta = |a: &[Expr], b: &[Expr]| {
        a.iter().zip(b).map(|(x, y)| bin(BinaryOp::Sub, x.clone(), y.clone())).collect::<Vec<_>>()
    };
    let (u, v) = match tuples.as_slice() {
        [a, b] => (a.to_vec(), b.to_vec()),
        [a, b, c] => (delta(a, b), delta(c, b)),
        _ => return None,
    };
    let product = |a: &[Expr], b: &[Expr]| {
        bin(
            BinaryOp::Add,
            dot(&a[0], &a[1], &b[0], &b[1]),
            bin(BinaryOp::Mul, a[2].clone(), b[2].clone()),
        )
    };
    let length = Expr::call("sqrt", vec![bin(BinaryOp::Mul, product(&u, &u), product(&v, &v))]);
    Some(Expr::call("acos", vec![bin(BinaryOp::Div, product(&u, &v), length)]))
}

/// Vinkelen mellom to vektorer, eller for tre punkter vinkelen ved det midterste, alltid i
/// `[0, π]`, slik geometrien og rommet måler dem. `None` når uttrykket ikke er tall.
pub(crate) fn literal_angle(args: &[Expr]) -> Option<Expr> {
    let args: Vec<Expr> =
        args.iter().map(|a| reduced(a).map(Expr::Tuple)).collect::<Option<_>>()?;
    if let Some(Expr::Tuple(v)) = args.first()
        && v.len() == 3
    {
        return space_angle(&args);
    }
    let pairs: Vec<(&Expr, &Expr)> = args
        .iter()
        .map(|a| match a {
            Expr::Tuple(v) if v.len() == 2 => Some((&v[0], &v[1])),
            _ => None,
        })
        .collect::<Option<_>>()?;
    let from = |vertex: (&Expr, &Expr), p: (&Expr, &Expr)| {
        let difference = |a: &Expr, b: &Expr| bin(BinaryOp::Sub, a.clone(), b.clone());
        (difference(p.0, vertex.0), difference(p.1, vertex.1))
    };
    let ((a, b), (c, d)) = match pairs.as_slice() {
        [u, v] => ((u.0.clone(), u.1.clone()), (v.0.clone(), v.1.clone())),
        [first, vertex, last] => (from(*vertex, *first), from(*vertex, *last)),
        _ => return None,
    };
    let vanishes =
        |x: &Expr, y: &Expr| cas::simplify(&dot(x, y, x, y)).is_ok_and(|n| n == Expr::int(0));
    if vanishes(&a, &b) || vanishes(&c, &d) {
        // Nullvektoren har ingen retning.
        return Some(bin(BinaryOp::Div, Expr::int(0), Expr::int(0)));
    }
    let along = dot(&a, &b, &c, &d);
    let across = bin(BinaryOp::Sub, bin(BinaryOp::Mul, a, d), bin(BinaryOp::Mul, b, c));
    let atan2 = |y: Expr| Expr::call("atan2", vec![y, along.clone()]);
    Some(atan2(Expr::call("abs", vec![across])))
}
