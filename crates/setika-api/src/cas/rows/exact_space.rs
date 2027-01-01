//! Den eksakte formen til en figur i rommet: tallene den er bygd av, med navnene satt inn, enten
//! figuren har navn, er skrevet rett inn eller er laget av en annen kommando. Punkter, linjer,
//! plan, kuler, sirkler, mangekanter og legemer leses her én gang, og målene, likningene og
//! koordinatene regnes av denne formen.
//!
//! Figuren regner med flyttall. Et svar herfra er bare eksakt når det også stemmer med figuren;
//! det sjekker den som bruker det ([`matches_figure`]).

use super::exact_input::{as_read, defined, exact_input};
use super::figure_answer::unrounded;
use super::measure::{decimal_form, exact_form};
use super::{from_decimals, rewrite};
use crate::cas::engine::SymbolicCas;
use setika_expr::BinaryOp::{Add, Div, Mul, Pow, Sub};
use setika_expr::commands::{self, MeasureOp, Op, SpaceOp};
use setika_expr::{EmptyEnv, Expr, Number, eval_f64};
use setika_geo::exact_space::{
    self, Solid, Source, Thing, Triple, all_zero, along, area_vector, bin, cross, dot, exact,
    exact_triple, flat, from_to, is_zero, length, root, sum,
};
use setika_geo::{Construction, Direction, GeoObject, GeoValue, SpaceValue};

/// Tallene i figuren, med mål og konstruksjoner i planet regnet eksakt. Leseren får uttrykkene slik
/// de er skrevet, og tallene den gir, er i motorens form.
struct Rows<'c>(&'c Construction);

impl Source for Rows<'_> {
    fn find(&self, name: &str) -> Option<&GeoObject> {
        self.0.find(name).and_then(|id| self.0.get(id))
    }

    fn value(&self, e: &Expr) -> Option<(Expr, bool)> {
        let written = exact_input(self.0, &defined(self.0, e))?;
        let value = unrounded(&written, &SymbolicCas::default())?;
        Some((value, setika_cas::has_decimal(&written)))
    }

    fn planar(&self, object: &GeoObject) -> Option<Expr> {
        Some(as_read(self.0, &exact_form(self.0, object.id)?).into_owned())
    }
}

type Reader<'c> = exact_space::Reader<Rows<'c>>;

fn reader(c: &Construction) -> Reader<'_> {
    exact_space::Reader::new(Rows(c))
}

/// Volumet av legemet.
fn volume(solid: &Solid) -> Option<Expr> {
    let pi = || Expr::Constant(setika_expr::Constant::Pi);
    let third = |e: Expr| Expr::binary(Div, e, Expr::int(3));
    let round = |h: &Expr, r: &Expr| Expr::binary(Mul, pi(), bin(Mul, &bin(Mul, r, r), h));
    let volume = match solid {
        Solid::Prism { base, up } => Expr::call("abs", vec![exact(&dot(&area_vector(base)?, up))?]),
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

/// Overflaten av legemet.
fn surface(solid: &Solid) -> Option<Expr> {
    let pi = Expr::Constant(setika_expr::Constant::Pi);
    let sides = |base: &[Triple]| {
        base.iter().cloned().zip(base.iter().cycle().skip(1).cloned()).collect::<Vec<_>>()
    };
    let surface = match solid {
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
            let slant = root(Expr::binary(Add, bin(Mul, radius, radius), bin(Mul, height, height)));
            let around = Expr::binary(Mul, radius.clone(), bin(Add, radius, &slant));
            Expr::binary(Mul, pi, around)
        }
    };
    exact(&surface)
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
    canonical(&reader(c).read(&as_read(c, arg))?)
}

/// Målet `op` av figuren `arg` i rommet, for målene motoren ikke har selv: volum og overflate av
/// legemer og kuler, og lengde, radius, areal og omkrets. `None` for andre figurer.
pub(super) fn space_size(c: &Construction, op: MeasureOp, arg: &Expr) -> Option<Expr> {
    let pi = || Expr::Constant(setika_expr::Constant::Pi);
    let times = |k: Expr, e: Expr| Expr::binary(Mul, k, e);
    let power = |r: &Expr, n: i64| Expr::binary(Pow, r.clone(), Expr::int(n));
    let size = match (op, reader(c).read(&as_read(c, arg))?) {
        (MeasureOp::Volume, Thing::Solid(s)) => volume(&s)?,
        (MeasureOp::SurfaceArea, Thing::Solid(s)) => surface(&s)?,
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
    let reader = reader(c);
    let ((Thing::Point(p), Thing::Segment(q, r)) | (Thing::Segment(q, r), Thing::Point(p))) =
        (reader.read(&as_read(c, a))?, reader.read(&as_read(c, b))?)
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

/// Er de eksakte tallene tallene i figuren?
pub(super) fn matches_figure(exact: &[Expr], figure: &[f64]) -> bool {
    exact.len() == figure.len()
        && exact.iter().zip(figure).all(|(e, x)| {
            eval_f64(e, &EmptyEnv).is_ok_and(|v| (v - x).abs() <= 1e-9 * (1.0 + x.abs()))
        })
}

/// Tallene `items` slik svaret viser dem: med desimaler når noe er skrevet med desimaltall (D45),
/// og `None` når desimalene er avrundet.
fn shown_form(decimal: bool, exact: Expr) -> Option<Expr> {
    match decimal {
        true => decimal_form(exact).map(|e| from_decimals(&e)),
        false => Some(exact),
    }
}

fn read<'c>(c: &'c Construction, object: &GeoObject) -> Option<(Reader<'c>, Thing)> {
    let reader = reader(c);
    let thing = reader.read_object(object)?;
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
    let (thing, decimal) = match c.exact_curve_crossing(object.id) {
        Some((items, decimal)) => (Thing::Point(items), decimal),
        None => {
            let (reader, thing) = read(c, object)?;
            (thing, reader.has_decimal())
        }
    };
    let (Thing::Point(items) | Thing::Vector(items)) = &thing else { return None };
    if !matches_figure(items, &[figure.x, figure.y, figure.z]) {
        return None;
    }
    shown_form(decimal, canonical(&thing)?)
}

/// Tallet `e`, slik det står i en definisjon i figuren, regnet ut uten avrunding.
pub(super) fn exact_number(c: &Construction, e: &Expr) -> Option<Expr> {
    Rows(c).value(e).map(|(value, _)| value)
}

/// Retningen til figuren `arg` med alle sifrene som er skrevet, og om den er normalen til et plan. Et
/// punkt i figuren står for stedsvektoren sin.
pub(super) fn exact_direction(c: &Construction, arg: &Expr) -> Option<Direction> {
    let id = match arg {
        Expr::Symbol(name) => Some(c.find(name)?),
        _ => None,
    };
    let in_plane = id.and_then(|id| super::figure_exact::plane_direction(c, id));
    let found = match in_plane {
        Some((x, y)) => ([x, y, Expr::int(0)], false),
        None => match reader(c).read(&as_read(c, arg))? {
            Thing::Point(p) if id.is_some() => (p, false),
            thing => setika_geo::direction_of(thing)?,
        },
    };
    c.has_direction(arg, &found).then_some(found)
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
    Some((
        shown_form(reader.has_decimal(), tuple(&point))?,
        shown_form(reader.has_decimal(), vector(&direction))?,
    ))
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
    Some((
        shown_form(reader.has_decimal(), tuple(&center))?,
        shown_form(reader.has_decimal(), radius)?,
    ))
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
    same.then_some((equation, reader.has_decimal()))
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
    let equation = reader(c).numbers_in(object.definition.expr()?)?;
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
