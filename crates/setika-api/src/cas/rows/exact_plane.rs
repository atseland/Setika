//! Delene av en figur i planet med de eksakte tallene: endene på et linjestykke, to punkter på en
//! linje, sentrum og endene på en bue, og de samme delene etter at figuren er speilet, rotert,
//! forskjøvet eller forstørret. Figuren kan ha navn, stå skrevet i kallet eller være laget av en
//! annen kommando; delene er de samme. Eier flyttingen av punkter; [`super::circle`] eier sirkelen,
//! [`super::figure_exact`] formlene ellers, og den som bruker delene, kontrollerer svaret mot figuren.

use super::circle::{self, Circle};
use super::exact_input::{as_read, defined, exact_input};
use super::figure_answer::unrounded;
use super::figure_exact::{
    Focal, Pair, Parabola, at_distance, bin, circumcenter, close, conic_center, coordinates,
    corners, distance_squared, focal, is_tool, line_call, line_of, line_through, median,
    moved_across, only_one, parabola_of, turn, vector_of,
};
use super::measure::{circle_parts, in_written_form, plane_point};
use crate::cas::engine::SymbolicCas;
use setika_expr::BinaryOp::{Add, Div, Mul, Pow, Sub};
use setika_expr::commands::{self, Op, SpaceOp};
use setika_expr::{Constant, Expr};
use setika_geo::{
    ArcValue, Construction, Definition as Built, GeoObject, GeoValue, ObjectId, ObjectKind, Sliders,
};
use std::cell::Cell;

/// En figur i planet med de eksakte delene sine.
#[derive(Clone)]
pub(super) enum Shape {
    Point(Pair),
    Vector(Pair),
    /// Linjen gjennom to punkter.
    Line(Pair, Pair),
    Segment(Pair, Pair),
    /// Strålen fra det første punktet gjennom det andre.
    Ray(Pair, Pair),
    Circle(Circle),
    Polygon(Vec<Pair>),
    Arc(Arc),
    /// Ellipsen eller hyperbelen med brennpunktene og halvaksen.
    Focal(Focal),
    Parabola(Parabola),
    /// Et annet kjeglesnitt (en sirkel gjennom fem punkter) med sentrum.
    Centered(Pair),
}

/// Buen mot klokka om `center` fra `from` til retningen mot `to`.
#[derive(Clone)]
pub(super) struct Arc {
    pub center: Pair,
    from: Pair,
    to: Pair,
    value: ArcValue,
}

/// Hvor mange figurer på rad som følges (en rotert forskjøvet speiling). Grensen verner stakken.
const DEPTH: u32 = 24;

thread_local! {
    static DEEP: Cell<u32> = const { Cell::new(0) };
}

/// Figuren i et argument: et navn, eller figuren skrevet i kallet. `None` når den ikke har
/// eksakte deler.
pub(super) fn shape(c: &Construction, arg: &Expr) -> Option<Shape> {
    match arg {
        Expr::Tuple(_) => Some(Shape::Point(point(c, arg)?)),
        Expr::Symbol(name) => shape_of(c, c.get(c.find(name)?)?),
        _ if arg.vector_items().is_some() => {
            let v = exact_input(c, arg)?;
            Some(Shape::Vector(coordinates(&Expr::Tuple(v.vector_items()?.to_vec()))?))
        }
        Expr::Binary { .. } | Expr::Unary { .. } => match computed(c, arg)? {
            value @ Expr::Tuple(_) => Some(Shape::Point(coordinates(&value)?)),
            value => {
                Some(Shape::Vector(coordinates(&Expr::Tuple(value.vector_items()?.to_vec()))?))
            }
        },
        // Vinkelen er lagret som flyttall i punktet, så den leses fra kallet.
        Expr::Call { name, args } if is_tool(name, "PointAtDistance") => {
            Some(Shape::Point(coordinates(&at_distance(c, args, &SymbolicCas::default())?)?))
        }
        // Figuren står i kallet: den lages på en kopi og leses som en med navn.
        Expr::Call { .. } | Expr::Equation { .. } => {
            let mut scratch = c.clone();
            let made = scratch.input_with(as_read(c, arg).into_owned(), Sliders::Reject).ok()?;
            shape_of(&scratch, scratch.get(*made.first()?)?)
        }
        _ => None,
    }
}

/// Punktet eller vektoren regnestykket `e` gir (`A + v`, `2v`), regnet av motoren fra de eksakte
/// navnene i det.
pub(super) fn computed(c: &Construction, e: &Expr) -> Option<Expr> {
    let form = exact_input(c, e)?;
    in_written_form(&form, unrounded(&form, &SymbolicCas::default())?)
}

/// Figuren `object` med de eksakte delene.
pub(super) fn shape_of(c: &Construction, object: &GeoObject) -> Option<Shape> {
    struct Leave;
    impl Drop for Leave {
        fn drop(&mut self) {
            DEEP.set(DEEP.get() - 1);
        }
    }
    if DEEP.get() >= DEPTH {
        return None;
    }
    DEEP.set(DEEP.get() + 1);
    let _leave = Leave;
    if moves(&object.definition) {
        return moved(c, object);
    }
    let id = object.id;
    match (object.kind, &object.value) {
        (ObjectKind::Point, _) => Some(Shape::Point(point(c, &Expr::symbol(object.name.clone()))?)),
        (ObjectKind::Vector, _) => Some(Shape::Vector(vector_of(c, id)?)),
        (ObjectKind::Line, _) => on_line(line_of(c, id)?),
        (ObjectKind::Segment, _) => {
            let (p, q) = ends(c, object, "Segment")?;
            Some(Shape::Segment(p, q))
        }
        (ObjectKind::Ray, _) => {
            let (p, q) = ends(c, object, "Ray")?;
            Some(Shape::Ray(p, q))
        }
        (ObjectKind::Circle, _) => {
            let circle = circle::of_object(c, object).or_else(|| {
                let name = Expr::symbol(object.name.clone());
                Circle::of_parts(circle_parts(c, &name, "")?)
            })?;
            circle.with_values(c).map(Shape::Circle)
        }
        (ObjectKind::Polygon, _) => {
            Some(Shape::Polygon(corners(c, id)?.iter().map(coordinates).collect::<Option<_>>()?))
        }
        (ObjectKind::Arc | ObjectKind::Sector, GeoValue::Arc(value)) => {
            arc(c, object, *value).map(Shape::Arc)
        }
        (ObjectKind::Conic, _) => {
            let centered = || Some(Shape::Centered(coordinates(&conic_center(c, id)?)?));
            focal(c, id)
                .map(Shape::Focal)
                .or_else(|| parabola_of(c, id).map(Shape::Parabola))
                .or_else(centered)
        }
        _ => None,
    }
}

/// Linjen `a·x + b·y = k` gjennom fotpunktet fra origo og et punkt til i retningen `(-b, a)`.
fn on_line([a, b, k]: [Expr; 3]) -> Option<Shape> {
    let square = |e: &Expr| bin(Pow, e.clone(), Expr::int(2));
    let t = bin(Div, k, bin(Add, square(&a), square(&b)));
    let foot = (bin(Mul, t.clone(), a.clone()), bin(Mul, t, b.clone()));
    let next = (bin(Sub, foot.0.clone(), b), bin(Add, foot.1.clone(), a));
    Some(Shape::Line(simple(foot)?, simple(next)?))
}

/// Er figuren en annen figur som er flyttet?
pub(super) fn moves(definition: &Built) -> bool {
    match definition {
        Built::Reflect { .. } | Built::Rotate { .. } | Built::Translate { .. } => true,
        Built::Dilate { .. } => true,
        Built::Inline(def) => {
            matches!(def.tool(), "Reflect" | "Rotate" | "Translate" | "Dilate")
        }
        _ => false,
    }
}

/// Kommandoen som laget figuren, med figurene den bygger på som navn: `Roter(c, P, 90°)`.
fn made_by(c: &Construction, object: &GeoObject) -> Option<(String, Vec<Expr>)> {
    let definition = c.definition_expr(object.id).ok()?;
    match defined(c, definition.assigned_value().unwrap_or(&definition)) {
        Expr::Call { name, args } => Some((name, args)),
        _ => None,
    }
}

/// Figuren med delene flyttet slik kommandoen flytter dem.
fn moved(c: &Construction, object: &GeoObject) -> Option<Shape> {
    let (name, args) = made_by(c, object)?;
    let motion = Motion::read(c, &name, args.get(1..)?)?;
    let from = shape(c, args.first()?)?;
    // En vinkel uten eksakt cosinus gir en likning full av `cos(2)`: figuren står med ≈. Et rotert
    // punkt viser koordinatene likevel.
    if let Motion::Turn(_, (cos, sin)) = &motion
        && !matches!(from, Shape::Point(_))
        && [cos, sin].into_iter().any(turned)
    {
        return None;
    }
    motion.apply(from, &object.value)
}

/// Hvordan kommandoen flytter et punkt.
enum Motion {
    /// Speiling om et punkt.
    Through(Pair),
    /// Speiling om linjen `a·x + b·y = k`.
    Across([Expr; 3]),
    /// Rotasjon om et punkt, med `cos` og `sin` av vinkelen.
    Turn(Pair, (Expr, Expr)),
    By(Pair),
    /// Forstørring om et punkt.
    Scale(Pair, Expr),
}

impl Motion {
    fn read(c: &Construction, name: &str, args: &[Expr]) -> Option<Motion> {
        let as_point = |e: &Expr| match shape(c, e)? {
            Shape::Point(p) => Some(p),
            _ => None,
        };
        match args {
            [mirror] if is_tool(name, "Reflect") => match shape(c, mirror)? {
                Shape::Point(p) => Some(Motion::Through(p)),
                Shape::Line(p, q) | Shape::Segment(p, q) | Shape::Ray(p, q) => {
                    let line = line_call(tuple(p), tuple(q));
                    let Expr::Call { args, .. } = &line else { return None };
                    Some(Motion::Across(line_through(&args[0], &args[1])?))
                }
                _ => None,
            },
            [by] if is_tool(name, "Translate") => match shape(c, by)? {
                Shape::Vector(v) => Some(Motion::By(v)),
                _ => None,
            },
            [center, angle] if is_tool(name, "Rotate") => {
                Some(Motion::Turn(as_point(center)?, turn(c, angle, &SymbolicCas::default())?))
            }
            [center, factor] if is_tool(name, "Dilate") => {
                Some(Motion::Scale(as_point(center)?, exact_input(c, factor)?))
            }
            _ => None,
        }
    }

    fn point(&self, (px, py): Pair) -> Option<Pair> {
        let moved = match self {
            Motion::Through((mx, my)) => {
                let twice = |m: &Expr, p| bin(Sub, bin(Mul, Expr::int(2), m.clone()), p);
                (twice(mx, px), twice(my, py))
            }
            Motion::Across(line) => moved_across((px, py), line.clone()),
            Motion::Turn((mx, my), (cos, sin)) => {
                let (dx, dy) = (bin(Sub, px, mx.clone()), bin(Sub, py, my.clone()));
                let times = |a: &Expr, b: &Expr| bin(Mul, a.clone(), b.clone());
                let x = bin(Sub, times(cos, &dx), times(sin, &dy));
                let y = bin(Add, times(sin, &dx), times(cos, &dy));
                (bin(Add, mx.clone(), x), bin(Add, my.clone(), y))
            }
            Motion::By((vx, vy)) => (bin(Add, px, vx.clone()), bin(Add, py, vy.clone())),
            Motion::Scale((mx, my), k) => {
                let scale =
                    |p, m: &Expr| bin(Add, m.clone(), bin(Mul, k.clone(), bin(Sub, p, m.clone())));
                (scale(px, mx), scale(py, my))
            }
        };
        simple(moved)
    }

    /// Vektoren følger endene sine: en forskyvning endrer den ikke.
    fn vector(&self, v: Pair) -> Option<Pair> {
        let zero = self.point((Expr::int(0), Expr::int(0)))?;
        let end = self.point(v)?;
        simple((bin(Sub, end.0, zero.0), bin(Sub, end.1, zero.1)))
    }

    /// Hvor mange ganger så lang en lengde blir, når den endres.
    fn scale(&self) -> Option<Expr> {
        match self {
            Motion::Scale(_, k) => Some(Expr::call("abs", vec![k.clone()])),
            _ => None,
        }
    }

    fn apply(&self, shape: Shape, figure: &GeoValue) -> Option<Shape> {
        let both = |p, q| Some((self.point(p)?, self.point(q)?));
        Some(match shape {
            Shape::Point(p) => Shape::Point(self.point(p)?),
            Shape::Vector(v) => Shape::Vector(self.vector(v)?),
            Shape::Line(p, q) => both(p, q).map(|(p, q)| Shape::Line(p, q))?,
            Shape::Segment(p, q) => both(p, q).map(|(p, q)| Shape::Segment(p, q))?,
            Shape::Ray(p, q) => both(p, q).map(|(p, q)| Shape::Ray(p, q))?,
            Shape::Polygon(corners) => {
                Shape::Polygon(corners.into_iter().map(|p| self.point(p)).collect::<Option<_>>()?)
            }
            Shape::Circle(circle) => {
                let center = tuple(self.point(coordinates(&circle.center)?)?);
                Shape::Circle(circle.moved(center, self.scale())?)
            }
            Shape::Focal(focal) => {
                let a = match self.scale() {
                    Some(k) => bin(Mul, focal.a, k),
                    None => focal.a,
                };
                let (f1, f2) = both(focal.f1, focal.f2)?;
                Shape::Focal(Focal { f1, f2, a, ellipse: focal.ellipse })
            }
            Shape::Parabola(parabola) => {
                let Shape::Line(p, q) = on_line(parabola.directrix)? else { return None };
                let (p, q) = both(p, q)?;
                let directrix = line_through(&tuple(p), &tuple(q))?;
                Shape::Parabola(Parabola { focus: self.point(parabola.focus)?, directrix })
            }
            Shape::Centered(p) => Shape::Centered(self.point(p)?),
            Shape::Arc(arc) => {
                let GeoValue::Arc(value) = figure else { return None };
                // Enden på buen flyttes, ikke punktet som bare gir retningen til den.
                let end = arc.end()?;
                let ends = [self.point(arc.from)?, self.point(end)?];
                Shape::Arc(Arc::within(self.point(arc.center)?, ends, *value)?)
            }
        })
    }
}

/// Punktet med de eksakte koordinatene, med gliderne satt inn.
fn point(c: &Construction, e: &Expr) -> Option<Pair> {
    let form = plane_point(c, e)?;
    coordinates(&exact_input(c, &form)?)
}

/// Punktene et linjestykke eller en stråle er laget av.
fn ends(c: &Construction, object: &GeoObject, tag: &str) -> Option<(Pair, Pair)> {
    let (name, args) = made_by(c, object)?;
    let point = |i: usize| match shape(c, args.get(i)?)? {
        Shape::Point(p) => Some(p),
        _ => None,
    };
    if is_tool(&name, "TriangleMedian") {
        let points = [point(0)?, point(1)?, point(2)?].map(tuple);
        let (p, q) = median(&points)?;
        return Some((coordinates(&p)?, simple(coordinates(&q)?)?));
    }
    // `LinjestykkeMedLengde(A, 3)`: enden ligger vannrett ut fra `A`.
    if tag == "Segment" && is_tool(&name, "FixedSegment") {
        let (x, y) = point(0)?;
        let length = exact_input(c, args.get(1)?)?;
        return Some(((x.clone(), y.clone()), simple((bin(Add, x, length), y))?));
    }
    (is_tool(&name, tag) && args.len() == 2).then_some(())?;
    Some((point(0)?, point(1)?))
}

/// Buen eller sektoren `object`: om et punkt, gjennom tre punkter, eller over en diameter.
fn arc(c: &Construction, object: &GeoObject, value: ArcValue) -> Option<Arc> {
    let (name, args) = made_by(c, object)?;
    let points = args
        .iter()
        .map(|a| match shape(c, a)? {
            Shape::Point(p) => Some(p),
            _ => None,
        })
        .collect::<Option<Vec<_>>>()?;
    let tool = |tags: [&str; 2]| tags.iter().any(|tag| is_tool(&name, tag));
    match points.as_slice() {
        [a, b] if is_tool(&name, "Semicircle") => {
            let half = |p: &Expr, q: &Expr| bin(Div, bin(Add, p.clone(), q.clone()), Expr::int(2));
            let center = simple((half(&a.0, &b.0), half(&a.1, &b.1)))?;
            Arc::within(center, [a.clone(), b.clone()], value)
        }
        [center, from, to] if tool(["Arc", "Sector"]) => {
            Some(Arc { center: center.clone(), from: from.clone(), to: to.clone(), value })
        }
        [a, b, d] if tool(["ArcThrough", "SectorThrough"]) => {
            let three = [a, b, d].map(|p| tuple(p.clone()));
            let center = simple(coordinates(&circumcenter(&three)?)?)?;
            Arc::within(center, [a.clone(), d.clone()], value)
        }
        _ => None,
    }
}

impl Arc {
    /// Buen med endene i den rekkefølgen figuren har dem.
    fn within(center: Pair, [a, b]: [Pair; 2], value: ArcValue) -> Option<Arc> {
        let start = value.at(0.0);
        let near = |p: &Pair| Some((number(&p.0)? - start.x).hypot(number(&p.1)? - start.y));
        let (from, to) = if near(&a)? <= near(&b)? { (a, b) } else { (b, a) };
        Some(Arc { center, from, to, value })
    }

    /// Punktet buen slutter i: på strålen fra sentrum gjennom `to`, i radiens avstand.
    fn end(&self) -> Option<Pair> {
        let (dx, dy) = self.arm(&self.to);
        let away = distance_squared(&tuple(self.center.clone()), &tuple(self.to.clone()))?;
        let scale = bin(Div, self.radius()?, Expr::call("sqrt", vec![away]));
        let at = |m: &Expr, d| bin(Add, m.clone(), bin(Mul, scale.clone(), d));
        simple((at(&self.center.0, dx), at(&self.center.1, dy)))
    }

    fn arm(&self, end: &Pair) -> Pair {
        (
            bin(Sub, end.0.clone(), self.center.0.clone()),
            bin(Sub, end.1.clone(), self.center.1.clone()),
        )
    }

    /// Vinkelen buen spenner over, i radianer: 0 til 2π. Bare en brøkdel av π: `atan(3)` ville gitt et
    /// annet tall i en rad med grader.
    fn sweep(&self) -> Option<Expr> {
        let turn = Expr::call("atan2", vec![self.cross(), self.dot()]);
        let turn = setika_cas::simplify(&turn).ok().filter(|t| !calls(t))?;
        // `atan2` går fra -π til π; en bue over en halv sirkel er en hel omdreining lenger.
        let short = number(&turn)?;
        let sweep = match (self.value.sweep - short).abs() > std::f64::consts::PI {
            true => bin(Add, turn, bin(Mul, Expr::int(2), Expr::Constant(Constant::Pi))),
            false => turn,
        };
        setika_cas::simplify(&sweep).ok()
    }

    /// Kryssproduktet av armene: null når endene ligger på linje med sentrum.
    fn cross(&self) -> Expr {
        let ((ux, uy), (vx, vy)) = (self.arm(&self.from), self.arm(&self.to));
        bin(Sub, bin(Mul, ux, vy), bin(Mul, uy, vx))
    }

    fn dot(&self) -> Expr {
        let ((ux, uy), (vx, vy)) = (self.arm(&self.from), self.arm(&self.to));
        bin(Add, bin(Mul, ux, vx), bin(Mul, uy, vy))
    }

    /// Er buen nøyaktig en halv sirkel? De eksakte tallene avgjør, ikke figuren, der en bue som er
    /// nesten halv, ser lik ut. `None` når motoren ikke kan avgjøre det.
    fn is_half(&self) -> Option<bool> {
        let aligned = setika_cas::decide(&Expr::equation(self.cross(), Expr::int(0)))?;
        Some(aligned && number(&self.dot())? < 0.0)
    }

    pub(super) fn radius(&self) -> Option<Expr> {
        let squared = distance_squared(&tuple(self.center.clone()), &tuple(self.from.clone()))?;
        Some(Expr::call("sqrt", vec![squared]))
    }

    pub(super) fn length(&self) -> Option<Expr> {
        Some(bin(Mul, self.radius()?, self.sweep()?))
    }

    /// Omkretsen: buen, og radiene når det er en sektor.
    pub(super) fn perimeter(&self) -> Option<Expr> {
        let length = self.length()?;
        Some(match self.value.sector {
            true => bin(Add, length, bin(Mul, Expr::int(2), self.radius()?)),
            false => length,
        })
    }

    pub(super) fn area(&self) -> Option<Expr> {
        let squared = bin(Pow, self.radius()?, Expr::int(2));
        Some(bin(Div, bin(Mul, squared, self.sweep()?), Expr::int(2)))
    }

    /// Punktet midt på buen: sentrum og radien ut i retningen midt mellom endene.
    fn middle(&self) -> Option<Expr> {
        let radius = self.radius()?;
        let (u, v) = (self.arm(&self.from), self.arm(&self.to));
        let norm = |d: &Pair| {
            let square = |e: &Expr| bin(Pow, e.clone(), Expr::int(2));
            Expr::call("sqrt", vec![bin(Add, square(&d.0), square(&d.1))])
        };
        // Endene hver sin vei fra sentrum: midten er en kvart omdreining fra den første.
        let sweep = self.value.sweep;
        let direction = if self.is_half()? {
            (Expr::negate(u.1), u.0)
        } else {
            let (lu, lv) = (norm(&u), norm(&v));
            let unit = |a: Expr, l: &Expr| bin(Div, a, l.clone());
            let sum = (
                bin(Add, unit(u.0, &lu), unit(v.0, &lv)),
                bin(Add, unit(u.1, &lu), unit(v.1, &lv)),
            );
            match sweep > std::f64::consts::PI {
                true => (Expr::negate(sum.0), Expr::negate(sum.1)),
                false => sum,
            }
        };
        let direction = simple(direction)?;
        let length = norm(&direction);
        (number(&length)? > 0.0).then_some(())?;
        let at = |m: &Expr, d: &Expr| {
            bin(Add, m.clone(), bin(Div, bin(Mul, radius.clone(), d.clone()), length.clone()))
        };
        // En rot i en rot (`sqrt(1/10 + (1 + sqrt(10))^2)`) er ingen form å lese: punktet står med ≈.
        if nested_root(&length) {
            return None;
        }
        let middle = simple((at(&self.center.0, &direction.0), at(&self.center.1, &direction.1)))?;
        let figure = self.value.at(0.5);
        let fits =
            |e: &Expr, v: f64| number(e).is_some_and(|n| (n - v).abs() <= 1e-9 * (1.0 + v.abs()));
        (fits(&middle.0, figure.x) && fits(&middle.1, figure.y)).then(|| tuple(middle))
    }
}

fn number(e: &Expr) -> Option<f64> {
    setika_expr::eval_f64(e, &setika_expr::EmptyEnv).ok()
}

/// Står det en rot under rottegnet i `e`, også etter at uttrykket er forenklet?
fn nested_root(e: &Expr) -> bool {
    fn root(e: &Expr) -> bool {
        matches!(e, Expr::Call { name, .. } if name == "sqrt") || e.children().into_iter().any(root)
    }
    let nested = |e: &Expr| {
        fn any(e: &Expr) -> bool {
            matches!(e, Expr::Call { name, args } if name == "sqrt" && args.iter().any(root))
                || e.children().into_iter().any(any)
        }
        any(e)
    };
    setika_cas::simplify(e).map_or(true, |e| nested(&e))
}

pub(super) fn tuple((x, y): Pair) -> Expr {
    Expr::Tuple(vec![x, y])
}

/// Koordinatene regnet ut, så en figur som er flyttet mange ganger, ikke vokser. Desimaltall
/// følger med (D45).
fn simple(p: Pair) -> Option<Pair> {
    let cas = SymbolicCas::default();
    let one = |e: Expr| {
        let value = cas.simplify(&e)?;
        Some(match setika_cas::has_decimal(&e) && !setika_cas::has_decimal(&value) {
            true => super::origin::from_decimals(&value),
            false => value,
        })
    };
    Some((one(p.0)?, one(p.1)?))
}

/// Sentrum i en sirkel, en bue og et kjeglesnitt, og midtpunktet på et linjestykke.
pub(super) fn center(shape: Shape) -> Option<Expr> {
    let half = |a: Expr, b: Expr| bin(Div, bin(Add, a, b), Expr::int(2));
    match shape {
        Shape::Circle(circle) => Some(circle.center),
        Shape::Arc(arc) => Some(tuple(arc.center)),
        Shape::Focal(Focal { f1: p, f2: q, .. }) | Shape::Segment(p, q) => {
            Some(tuple((half(p.0, q.0), half(p.1, q.1))))
        }
        Shape::Centered(p) => Some(tuple(p)),
        _ => None,
    }
}

/// Punktet midt på en bue.
pub(super) fn arc_middle(shape: Shape) -> Option<Expr> {
    match shape {
        Shape::Arc(arc) => arc.middle(),
        _ => None,
    }
}

/// Figuren som uttrykk motoren regner med: punktet, vektoren, linjen eller mangekanten.
pub(super) fn value_form(shape: Shape) -> Option<Expr> {
    match shape {
        Shape::Point(p) => Some(tuple(p)),
        Shape::Vector((x, y)) => Some(Expr::vector(vec![x, y])),
        Shape::Line(p, q) => Some(line_call(tuple(p), tuple(q))),
        Shape::Polygon(corners) => {
            let polygon = commands::norwegian(Op::Space(SpaceOp::Polygon));
            Some(Expr::call(polygon, corners.into_iter().map(tuple).collect()))
        }
        _ => None,
    }
}

/// Tallet raden viser for et linjestykke og en bue (lengden) og en sektor (arealet), når det stemmer
/// med figuren.
pub(super) fn length(c: &Construction, id: ObjectId) -> Option<Expr> {
    let object = c.get(id)?;
    let (length, figure) = match (shape_of(c, object)?, &object.value) {
        (Shape::Segment(p, q), GeoValue::Segment { start, end }) => {
            let squared = distance_squared(&tuple(p), &tuple(q))?;
            (Expr::call("sqrt", vec![squared]), start.distance(*end))
        }
        (Shape::Arc(arc), GeoValue::Arc(value)) if value.sector => (arc.area()?, value.area()),
        (Shape::Arc(arc), GeoValue::Arc(value)) => (arc.length()?, value.length()),
        _ => return None,
    };
    close(c, &length, figure).then_some(length)
}

fn calls(e: &Expr) -> bool {
    matches!(e, Expr::Call { .. }) || e.children().into_iter().any(calls)
}

/// Står det en cosinus eller sinus igjen i `e`?
fn turned(e: &Expr) -> bool {
    matches!(e, Expr::Call { name, .. } if name == "cos" || name == "sin")
        || e.children().into_iter().any(turned)
}

/// Avstanden fra `p` til figuren slik den er tegnet: randen av en mangekant og en sirkel, og bare
/// den delen av linjen et linjestykke, en stråle eller en bue har. Det nærmeste punktet er en ende
/// eller fotpunktet på en del; hvilket det er, avgjør avstanden `figure` i figuren. `None` når to
/// ulike avstander ligger for tett til å skille.
pub(super) fn distance(c: &Construction, p: &Pair, shape: &Shape, figure: f64) -> Option<Expr> {
    let to = |q: &Pair| {
        let squared = distance_squared(&tuple(p.clone()), &tuple(q.clone()))?;
        Some(Expr::call("sqrt", vec![squared]))
    };
    let to_line = |a: &Pair, b: &Pair| {
        let [u, v, k] = line_through(&tuple(a.clone()), &tuple(b.clone()))?;
        let square = |e: &Expr| bin(Pow, e.clone(), Expr::int(2));
        let along = bin(Add, bin(Mul, u.clone(), p.0.clone()), bin(Mul, v.clone(), p.1.clone()));
        let level = Expr::call("abs", vec![bin(Sub, along, k)]);
        Some(bin(Div, level, Expr::call("sqrt", vec![bin(Add, square(&u), square(&v))])))
    };
    let to_circle =
        |center: &Pair, radius: Expr| Some(Expr::call("abs", vec![bin(Sub, to(center)?, radius)]));
    let found = match shape {
        Shape::Point(q) => vec![to(q)],
        Shape::Line(a, b) => vec![to_line(a, b)],
        Shape::Segment(a, b) => vec![to_line(a, b), to(a), to(b)],
        Shape::Ray(a, b) => vec![to_line(a, b), to(a)],
        Shape::Circle(circle) => {
            let radius = Expr::call("sqrt", vec![circle.radius_squared()?]);
            vec![to_circle(&coordinates(&circle.center)?, radius)]
        }
        Shape::Polygon(corners) => {
            let next = corners.iter().cycle().skip(1);
            let edges = corners.iter().zip(next);
            edges.flat_map(|(a, b)| [to_line(a, b), to(a)]).collect()
        }
        Shape::Arc(arc) => {
            let mut found =
                vec![to_circle(&arc.center, arc.radius()?), to(&arc.from), to(&arc.end()?)];
            if arc.value.sector {
                found.push(to_line(&arc.center, &arc.from));
                found.push(to_line(&arc.center, &arc.to));
                found.push(to(&arc.center));
            }
            found
        }
        _ => return None,
    };
    let fits = found.into_iter().flatten().filter(|e| close(c, e, figure));
    only_one(fits)
}
