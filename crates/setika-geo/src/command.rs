//! Kommandoformen av definisjonene: `M = Midtpunkt(A, B)`. Den vises i CAS-radene, kan skrives
//! inn (norske navn med engelske aliaser) og brukes i lagrede filer.

use crate::error::argument_count;
use setika_expr::Message;
use setika_expr::msg;
use std::borrow::Cow;
use std::collections::BTreeMap;

use setika_expr::commands::{self, Command, Op, Owner, Param as P};
use setika_expr::{EmptyEnv, Expr, eval_f64};

use crate::compute::{analyze, intersection_count, meeting, total, touching};
use crate::conic;
use crate::construction::{State, literal, literal_value};
use crate::distributions;
use crate::expression::{self, GeoEnv};
use crate::graph;
use crate::inline::{self, InlineDef};
use crate::search;
use crate::symbolic;
use crate::vectors;
use crate::{Definition, Dimension, GeoError, ObjectId, ObjectKind};

/// Ett argument i en definisjon.
pub(crate) enum Part {
    Object(ObjectId),
    Index(usize),
    Count(u32),
    Number(f64),
    Expr(Expr),
}

/// En konstruksjonsvariant slik kommandoregisteret ([`setika_expr::commands`]) beskriver den.
#[derive(Clone, Copy)]
struct Spec {
    /// Navnet på varianten; brukes i lagrede filer.
    tag: &'static str,
    params: &'static [P],
    row: &'static Command,
}

fn spec(row: &'static Command) -> Option<Spec> {
    match row.op {
        Op::Construction { tag, params } => Some(Spec { tag, params, row }),
        _ => None,
    }
}

/// Variantene i registerets rekkefølge, som avgjør hvilken tolkning som prøves først når flere
/// varianter deler navn.
fn specs() -> impl Iterator<Item = Spec> {
    commands::of(Owner::Construction).filter_map(spec)
}

/// Variantene med dette kommandonavnet.
fn specs_named(name: &str) -> impl Iterator<Item = Spec> {
    commands::named(name).filter_map(spec)
}

fn spec_tagged(tag: &str) -> Option<Spec> {
    specs().find(|s| s.tag == tag)
}

impl Spec {
    /// Skal det stå et objekt på plass nr. `i`?
    fn takes_object(&self, i: usize) -> bool {
        match self.params {
            [P::Objects] => true,
            params => matches!(params.get(i), Some(P::Object)),
        }
    }

    /// Et søk på en graf: registeret gir det et nummer på treffet og et intervall til slutt.
    fn searches_graphs(&self) -> bool {
        self.params.ends_with(&[P::Index, P::Number, P::Number])
    }

    /// Nullpunkt eller ekstremalpunkt skrevet med intervall: den formen er fjernet.
    fn removes_interval(&self, count: usize) -> bool {
        (self.tag == "Root" || crate::Turn::of_tag(self.tag).is_some())
            && count == self.params.len()
    }

    /// Et søk på en graf lagret uten intervall.
    fn without_range(&self, count: usize) -> bool {
        self.searches_graphs() && count + 2 == self.params.len()
    }

    fn fits(&self, count: usize) -> bool {
        match self.params {
            [P::Objects] => count >= 3,
            params => count == params.len(),
        }
    }

    /// Kan nummeret på løsningen være utelatt?
    fn index_omitted(&self, count: usize) -> bool {
        self.params.last() == Some(&P::Index) && count + 1 == self.params.len()
    }
}

/// Er varianten et søk på en graf, der de to siste argumentene er intervallet det søkes i?
pub(crate) fn is_graph_search(tag: &str) -> bool {
    ranged_length(tag).is_some()
}

/// Antall argumenter et grafsøk har når intervallet er med. `None` for andre varianter.
pub(crate) fn ranged_length(tag: &str) -> Option<usize> {
    spec_tagged(tag).filter(Spec::searches_graphs).map(|s| s.params.len())
}

/// Variantnavnene i [`crate::ShapeDef`].
const SHAPE_TAGS: [&str; 14] = [
    "ArcMiddle",
    "Centroid",
    "CentroidPolygon",
    "TriangleMedian",
    "Circumcenter",
    "Incenter",
    "Incircle",
    "Arc",
    "Sector",
    "ArcThrough",
    "SectorThrough",
    "Semicircle",
    "Compass",
    "CompassSegment",
];

/// Kommandonavnet en variant skrives med.
pub(crate) fn written_name(tag: &str) -> Option<&'static str> {
    spec_tagged(tag).map(|s| s.row.name())
}

/// Skal verktøydefinisjonen `tag` ha et objekt på plass nr. `i`?
pub(crate) fn object_slot(tag: &str, i: usize) -> bool {
    specs().any(|s| s.tag == tag && s.takes_object(i))
}

/// Varianter uten kommandoform: frie punkter og uttrykk.
const FREE_POINT: &str = "FreePoint";
pub(crate) const EXPRESSION: &str = "Expression";

/// Er navnet en kommando?
pub(crate) fn is_command(name: &str) -> bool {
    commands::find(Owner::Construction, name).is_some()
}

/// Del opp definisjonen i variantnavn og argumenter.
fn parts(def: &Definition) -> (&'static str, Vec<Part>) {
    use Definition as D;
    use Part::{Count, Expr as E, Index as I, Number as N, Object as O};

    match def {
        D::FreePoint { x, y } => (FREE_POINT, vec![N(*x), N(*y)]),
        D::PointOnObject { object, param } => ("PointOnObject", vec![O(*object), N(*param)]),
        D::PointOnImplicit { object, x, y } => ("PointOnImplicit", vec![O(*object), N(*x), N(*y)]),
        D::Intersection { a, b, index } => ("Intersection", vec![O(*a), O(*b), I(*index)]),
        D::GraphIntersection { a, b, index, from, to } => {
            ("GraphIntersection", ranged(vec![O(*a), O(*b), I(*index)], *from, *to))
        }
        D::Midpoint { a, b } => ("Midpoint", vec![O(*a), O(*b)]),
        D::Center { object } => ("Center", vec![O(*object)]),
        D::PointAtDistance { from, length, angle } => {
            ("PointAtDistance", vec![O(*from), E(length.clone()), N(*angle)])
        }
        D::LineThrough { a, b } => ("LineThrough", vec![O(*a), O(*b)]),
        D::Segment { a, b } => ("Segment", vec![O(*a), O(*b)]),
        D::Ray { start, through } => ("Ray", vec![O(*start), O(*through)]),
        D::Vector { from, to } => ("Vector", vec![O(*from), O(*to)]),
        D::Parallel { line, point } => ("Parallel", vec![O(*line), O(*point)]),
        D::Perpendicular { line, point } => ("Perpendicular", vec![O(*line), O(*point)]),
        D::PerpendicularBisector { a, b } => ("PerpendicularBisector", vec![O(*a), O(*b)]),
        D::SegmentBisector { segment } => ("SegmentBisector", vec![O(*segment)]),
        D::AngleBisector { a, vertex, c } => ("AngleBisector", vec![O(*a), O(*vertex), O(*c)]),
        D::LineBisector { a, b, index } => ("LineBisector", vec![O(*a), O(*b), I(*index)]),
        D::CircleCenterPoint { center, through } => {
            ("CircleCenterPoint", vec![O(*center), O(*through)])
        }
        D::CircleCenterRadius { center, radius } => {
            ("CircleCenterRadius", vec![O(*center), E(radius.clone())])
        }
        D::CircleThreePoints { a, b, c } => ("CircleThreePoints", vec![O(*a), O(*b), O(*c)]),
        D::Polygon { points } => ("Polygon", points.iter().map(|p| O(*p)).collect()),
        D::RegularPolygon { a, b, n } => ("RegularPolygon", vec![O(*a), O(*b), Count(*n)]),
        D::PolygonVertex { polygon, index } => ("PolygonVertex", vec![O(*polygon), I(*index)]),
        D::Tangent { point, circle, index } => ("Tangent", vec![O(*point), O(*circle), I(*index)]),
        D::Reflect { object, mirror } => ("Reflect", vec![O(*object), O(*mirror)]),
        D::Rotate { object, center, angle } => {
            ("Rotate", vec![O(*object), O(*center), E(angle.clone())])
        }
        D::Translate { object, vector } => ("Translate", vec![O(*object), O(*vector)]),
        D::Dilate { object, center, factor } => {
            ("Dilate", vec![O(*object), O(*center), E(factor.clone())])
        }
        D::Distance { a, b } => ("Distance", vec![O(*a), O(*b)]),
        D::Angle { a, vertex, c } => ("Angle", vec![O(*a), O(*vertex), O(*c)]),
        D::Area { object } => ("Area", vec![O(*object)]),
        D::Slope { line } => ("Slope", vec![O(*line)]),
        D::Root { object, index, from, to } => {
            ("Root", ranged(vec![O(*object), I(*index)], *from, *to))
        }
        D::Extremum { object, turn, index, from, to } => {
            (turn.tag(), ranged(vec![O(*object), I(*index)], *from, *to))
        }
        D::YIntercept { object } => ("YIntercept", vec![O(*object)]),
        D::Expression(expr) => (EXPRESSION, vec![E(expr.clone())]),
        D::Conic(def) => conic::parts(def),
        D::Locus { point, driver } => ("Locus", vec![O(*point), O(*driver)]),
        D::Shape(def) => (def.tag(), def.object_parents().into_iter().map(O).collect()),
        // Argumentene står slik de ble skrevet.
        D::Inline(def) => (
            spec_tagged(def.tool()).map_or("", |s| s.tag),
            def.arguments().iter().cloned().map(E).collect(),
        ),
    }
}

/// Argumentene til et søk på en graf. Gjelder det hele tallinja, utelates intervallet.
fn ranged(mut parts: Vec<Part>, from: f64, to: f64) -> Vec<Part> {
    if !search::is_whole(from, to) {
        parts.extend([Part::Number(from), Part::Number(to)]);
    }
    parts
}

/// Bygg definisjonen fra variantnavn og argumenter, i den rekkefølgen [`parts`] gir dem.
fn assemble(tag: &str, parts: Vec<Part>) -> Option<Definition> {
    use Definition as D;

    let mut objects = Vec::new();
    let mut indices = Vec::new();
    let mut counts = Vec::new();
    let mut numbers = Vec::new();
    let mut exprs = Vec::new();
    for part in parts {
        match part {
            Part::Object(v) => objects.push(v),
            Part::Index(v) => indices.push(v),
            Part::Count(v) => counts.push(v),
            Part::Number(v) => numbers.push(v),
            Part::Expr(v) => exprs.push(v),
        }
    }
    let o = |i: usize| objects.get(i).copied();
    let index = || indices.first().copied();
    let n = |i: usize| numbers.get(i).copied();
    // Søk uten valgt intervall.
    let from = || n(0).unwrap_or(search::WHOLE_LINE.0);
    let to = || n(1).unwrap_or(search::WHOLE_LINE.1);
    let e = || exprs.first().cloned();
    Some(match tag {
        FREE_POINT => D::FreePoint { x: n(0)?, y: n(1)? },
        "PointOnObject" => D::PointOnObject { object: o(0)?, param: n(0)? },
        "PointOnImplicit" => D::PointOnImplicit { object: o(0)?, x: n(0)?, y: n(1)? },
        "Intersection" => D::Intersection { a: o(0)?, b: o(1)?, index: index()? },
        "GraphIntersection" => {
            D::GraphIntersection { a: o(0)?, b: o(1)?, index: index()?, from: from(), to: to() }
        }
        "Midpoint" => D::Midpoint { a: o(0)?, b: o(1)? },
        "Center" => D::Center { object: o(0)? },
        "PointAtDistance" => D::PointAtDistance { from: o(0)?, length: e()?, angle: n(0)? },
        "LineThrough" => D::LineThrough { a: o(0)?, b: o(1)? },
        "Segment" => D::Segment { a: o(0)?, b: o(1)? },
        "Ray" => D::Ray { start: o(0)?, through: o(1)? },
        "Vector" => D::Vector { from: o(0)?, to: o(1)? },
        "Parallel" => D::Parallel { line: o(0)?, point: o(1)? },
        "Perpendicular" => D::Perpendicular { line: o(0)?, point: o(1)? },
        "PerpendicularBisector" => D::PerpendicularBisector { a: o(0)?, b: o(1)? },
        "SegmentBisector" => D::SegmentBisector { segment: o(0)? },
        "AngleBisector" => D::AngleBisector { a: o(0)?, vertex: o(1)?, c: o(2)? },
        "LineBisector" => D::LineBisector { a: o(0)?, b: o(1)?, index: index()? },
        "CircleCenterPoint" => D::CircleCenterPoint { center: o(0)?, through: o(1)? },
        "CircleCenterRadius" => D::CircleCenterRadius { center: o(0)?, radius: e()? },
        "CircleThreePoints" => D::CircleThreePoints { a: o(0)?, b: o(1)?, c: o(2)? },
        "Polygon" => D::Polygon { points: objects.clone() },
        "RegularPolygon" => D::RegularPolygon { a: o(0)?, b: o(1)?, n: *counts.first()? },
        "PolygonVertex" => D::PolygonVertex { polygon: o(0)?, index: index()? },
        "Tangent" => D::Tangent { point: o(0)?, circle: o(1)?, index: index()? },
        "Reflect" => D::Reflect { object: o(0)?, mirror: o(1)? },
        "Rotate" => D::Rotate { object: o(0)?, center: o(1)?, angle: e()? },
        "Translate" => D::Translate { object: o(0)?, vector: o(1)? },
        "Dilate" => D::Dilate { object: o(0)?, center: o(1)?, factor: e()? },
        "Distance" => D::Distance { a: o(0)?, b: o(1)? },
        "Angle" => D::Angle { a: o(0)?, vertex: o(1)?, c: o(2)? },
        "Area" => D::Area { object: o(0)? },
        "Slope" => D::Slope { line: o(0)? },
        "Root" => D::Root { object: o(0)?, index: index()?, from: from(), to: to() },
        turn if let Some(turn) = crate::Turn::of_tag(turn) => {
            D::Extremum { object: o(0)?, turn, index: index()?, from: from(), to: to() }
        }
        "YIntercept" => D::YIntercept { object: o(0)? },
        EXPRESSION => D::Expression(e()?),
        "Locus" => D::Locus { point: o(0)?, driver: o(1)? },
        shape if SHAPE_TAGS.contains(&shape) => {
            D::Shape(crate::ShapeDef::assemble(shape, &objects)?)
        }
        other => D::Conic(conic::assemble(other, &objects, index(), e())?),
    })
}

/// Variantnavnet og argumentene som uttrykk, der objekter står med navn.
pub(crate) fn encode(
    state: &State,
    def: &Definition,
) -> Result<(&'static str, Vec<Expr>), GeoError> {
    let (tag, parts) = parts(def);
    let mut args = Vec::with_capacity(parts.len());
    for (i, p) in parts.iter().enumerate() {
        args.push(match p {
            Part::Object(id) => Expr::symbol(state.get(*id)?.name.clone()),
            Part::Index(i) => Expr::int(*i as i64 + 1),
            Part::Count(n) => Expr::int(i64::from(*n)),
            Part::Number(v) if angle_slot(state, tag, &parts, i) => angle_literal(*v)?,
            Part::Number(v) => literal(*v)?,
            Part::Expr(e) => e.clone(),
        });
    }
    Ok((tag, args))
}

fn number(expr: &Expr) -> Result<f64, GeoError> {
    eval_f64(expr, &EmptyEnv)
        .ok()
        .filter(|v| v.is_finite())
        .ok_or(GeoError::InvalidDefinition(msg!("geo.argumentNumber")))
}

/// Som [`number`], men et tall som kan endres (en glider eller et tall fra figuren) på en plass
/// som ikke følger det, gir en feil som sier det (#185): `Skjæring(f, g, n)`,
/// `RegulærMangekant(A, B, n)` og grensene i et søk.
fn fixed_number(state: &State, expr: &Expr) -> Result<f64, GeoError> {
    number(expr).map_err(|e| match changing(state, expr) {
        true => GeoError::InvalidDefinition(msg!("geo.argumentFixed")),
        false => e,
    })
}

/// Er `expr` et tall som henger på objekter i figuren, ikke et fast tall?
fn changing(state: &State, expr: &Expr) -> bool {
    !is_fixed(expr) && eval_f64(expr, &GeoEnv::new(state)).is_ok_and(f64::is_finite)
}

/// Kan argument nr. `i` i varianten `tag` følge et tall som endres? Se
/// [`commands::follows_number`].
pub(crate) fn follows(tag: &str, i: usize) -> bool {
    commands::follows_number(tag, i)
}

/// Står det et tall som endres på en plass som følger det ([`follows`])? Da lagres kommandoen med
/// argumentene slik de er skrevet ([`InlineDef`]).
pub(crate) fn driven(tag: &str, args: &[Expr]) -> bool {
    args.iter().enumerate().any(|(i, a)| follows(tag, i) && !is_fixed(a))
}

/// Er argumentet et fast tall, også en vinkel med `°`?
fn is_fixed(expr: &Expr) -> bool {
    eval_f64(&crate::angles::radian_form(expr), &EmptyEnv).is_ok()
}

/// Argumentene med tallene som endres byttet ut med verdien de har nå, skrevet så de leses likt:
/// en vinkel med `°`, slik [`read_angle`] leser den i begge vinkelenhetene. Et navn i figuren
/// leses som tall i vinkelenheten, slik `Roter(A, O, v)` gjør. Objektargumentene må være navn.
///
/// Med `checking` står et tall som ikke har en verdi nå (`1/a` med a = 0), som 0: kontrollen av
/// definisjonen og foreldrene (ved åpning av en fil) avhenger ikke av verdien, og punktet er
/// udefinert til glideren flyttes (R1).
pub(crate) fn current_values(
    state: &State,
    tag: &str,
    args: &[Expr],
    checking: bool,
) -> Result<Vec<Expr>, GeoError> {
    let env = GeoEnv::new(state);
    let mut out = args.to_vec();
    for i in 0..args.len() {
        if !follows(tag, i) || is_fixed(&args[i]) {
            continue;
        }
        let parts = match args.first() {
            Some(Expr::Symbol(name)) => vec![Part::Object(state.by_name(name)?.id)],
            _ => Vec::new(),
        };
        let angle = angle_slot(state, tag, &parts, i);
        // `GeoEnv` regner i vinkelmålet (`atan(1)` er 45 i grader), så verdien gjøres om til
        // radianer én gang, etter regningen.
        let read = match angle && state.degrees {
            true => eval_f64(&args[i], &env).map(f64::to_radians),
            false => eval_f64(&args[i], &env),
        };
        let Some(value) = read.ok().filter(|v| v.is_finite()) else {
            // Et navn som ikke finnes, gir sin egen feil, så raden kan tilby glider (D364).
            // Andre feil (et punkt der tallet skal stå) er et argument av feil slag.
            match expression::check_numeric(state, &args[i]) {
                Err(e @ GeoError::UnknownName(_)) => return Err(e),
                Ok(_) if checking => {
                    out[i] = literal(0.0)?;
                    continue;
                }
                _ => return Err(GeoError::InvalidDefinition(msg!("geo.argumentNumber"))),
            }
        };
        out[i] = if angle { angle_literal(value)? } else { literal(value)? };
    }
    Ok(out)
}

fn whole(state: &State, expr: &Expr, min: f64) -> Result<f64, GeoError> {
    let v = fixed_number(state, expr)?;
    if v.fract() == 0.0 && v >= min && v <= 1e6 {
        Ok(v)
    } else {
        Err(GeoError::InvalidDefinition(msg!("geo.argumentPositiveInteger")))
    }
}

fn part(state: &State, kind: P, expr: &Expr) -> Result<Part, GeoError> {
    Ok(match kind {
        P::Object | P::Objects => match expr {
            Expr::Symbol(name) => Part::Object(state.by_name(name)?.id),
            _ => return Err(GeoError::InvalidDefinition(msg!("geo.argumentName"))),
        },
        P::Index => Part::Index(whole(state, expr, 1.0)? as usize - 1),
        P::Count => Part::Count(whole(state, expr, 1.0)? as u32),
        P::Number => Part::Number(fixed_number(state, expr)?),
        P::Expr => Part::Expr(expr.clone()),
    })
}

fn arguments(state: &State, spec: &Spec, args: &[Expr]) -> Result<Vec<Part>, GeoError> {
    let variadic = spec.params == [P::Objects];
    if !spec.fits(args.len()) && !spec.without_range(args.len()) {
        return Err(GeoError::InvalidDefinition(msg!("geo.commandArity")));
    }
    let mut parts = Vec::with_capacity(args.len());
    for (i, a) in args.iter().enumerate() {
        let found = if angle_slot(state, spec.tag, &parts, i) {
            Part::Number(read_angle(state.degrees, a)?)
        } else {
            part(state, if variadic { P::Objects } else { spec.params[i] }, a)?
        };
        parts.push(found);
    }
    Ok(parts)
}

/// Er argument nr. `i` i varianten `tag` en vinkel? `parts` er argumentene foran. `PunktPå` har en
/// vinkel bare på en bærer med vinkelparameter ([`angle_parameter`]); `PunktIAvstand` har alltid
/// retningen som vinkel (E114).
fn angle_slot(state: &State, tag: &str, parts: &[Part], i: usize) -> bool {
    match (tag, parts.first()) {
        ("PointAtDistance", _) => i == 2,
        ("PointOnObject", Some(Part::Object(carrier))) => {
            i == 1 && angle_parameter(state, *carrier)
        }
        _ => false,
    }
}

/// Går parameteren til et punkt på `carrier` rundt som en vinkel (sirkel, ellipse, hyperbel, to
/// linjer fra et kjeglesnitt)? Linjer, linjestykker, grafer, parabler, buer, mangekanter og
/// geometriske steder har en parameter som ikke er en vinkel. Avgjøres av verdien, slik
/// [`crate::compute::point_on`] gjør.
pub(crate) fn angle_parameter(state: &State, carrier: ObjectId) -> bool {
    let Ok(object) = state.get(carrier) else { return false };
    if object.kind.may_be_graph() && graph::carries(object) {
        return false;
    }
    match &object.value {
        crate::GeoValue::Circle { .. } => true,
        crate::GeoValue::Conic(c) => !matches!(c.shape, conic::ConicShape::Parabola { .. }),
        // En sirkel uten verdi (radius 0 eller ukjent) er fortsatt en sirkel.
        _ => object.kind == ObjectKind::Circle,
    }
}

/// En skrevet vinkel i radianer. Et tall uten enhet følger vinkelenheten, slik `sin(30)` gjør;
/// `30°` er alltid grader (E114).
pub(crate) fn read_angle(degrees: bool, expr: &Expr) -> Result<f64, GeoError> {
    if degrees {
        // Gradformen leser `°` som tallet selv og en arcusfunksjon i grader.
        Ok(number(&crate::angles::radian_form(expr))?.to_radians())
    } else {
        number(expr)
    }
}

/// En vinkel `radians` skrevet med eksplisitt enhet, i begge modusene, så et senere bytte av
/// vinkelenhet ikke flytter punktet (E114). Parseren har bare `°` som vinkelenhet.
pub(crate) fn angle_literal(radians: f64) -> Result<Expr, GeoError> {
    let exact = radians.to_degrees();
    // Omregningen gir støy i siste siffer (`29.999999999999996` for 30°).
    let tidy = (exact * 1e9).round() / 1e9;
    let shown = if (tidy - exact).abs() <= 1e-12 * exact.abs().max(1.0) { tidy } else { exact };
    let value = literal(shown + 0.0)?;
    Ok(match value {
        Expr::Unary { op: setika_expr::UnaryOp::Neg, expr } => {
            Expr::negate(Expr::unary(setika_expr::UnaryOp::Degree, *expr))
        }
        other => Expr::unary(setika_expr::UnaryOp::Degree, other),
    })
}

/// Har uttrykket en vinkelenhet (`°`) et sted?
fn has_degree(expr: &Expr) -> bool {
    matches!(expr, Expr::Unary { op: setika_expr::UnaryOp::Degree, .. })
        || expr.children().into_iter().any(has_degree)
}

/// Plassen og verdien (radianer) til vinkelen i en definisjon fra `PunktPå` på en bærer med
/// vinkelparameter eller fra `PunktIAvstand`, også med objekter skrevet rett inn.
fn angle_of(state: &State, def: &Definition) -> Option<(&'static str, usize, f64)> {
    match def {
        Definition::PointOnObject { object, param } if angle_parameter(state, *object) => {
            Some(("PointOnObject", 1, *param))
        }
        Definition::PointAtDistance { angle, .. } => Some(("PointAtDistance", 2, *angle)),
        Definition::Inline(inline) => {
            let (scratch, plain) = inline::plain(state, inline)?;
            angle_of(&scratch, &plain)
        }
        _ => None,
    }
}

/// Definisjonen `def` med vinkelen lest på nytt i vinkelenheten `degrees` fra kommandoen `call`
/// den står med i raden. `state` har ennå den gamle enheten. Bare en vinkel skrevet uten enhet
/// følger enheten (som `sin(30)`), og bare når raden står for punktet: den skrevne vinkelen lest i
/// den gamle enheten er den punktet har. `None` ellers (E114).
///
/// Svaret er `None` når raden ikke står for punktet, ellers `Some` med den nye definisjonen, eller
/// `Some(None)` når raden står for punktet, men vinkelen har enhet og blir stående.
fn reread_angle(
    state: &State,
    def: &Definition,
    call: &Expr,
    degrees: bool,
) -> Option<Option<Definition>> {
    let Expr::Call { name, args } = call else { return None };
    let (tag, slot, current) = angle_of(state, def)?;
    if tag_of(name)? != tag {
        return None;
    }
    let written = args.get(slot).filter(|_| args.len() == slot + 1)?;
    let before = read_angle(state.degrees, written).ok()?;
    if (before - current).abs() > 1e-9 * current.abs().max(1.0) {
        return None;
    }
    if has_degree(written) {
        return Some(None);
    }
    let read = read_angle(degrees, written).ok()?;
    let mut def = def.clone();
    match &mut def {
        Definition::PointOnObject { param, .. } => *param = read,
        Definition::PointAtDistance { angle, .. } => *angle = read,
        // Den skrevne vinkelen uten enhet leses i enheten konstruksjonen har.
        Definition::Inline(inline) => *inline = inline.with_argument(slot, written.clone()),
        _ => return None,
    }
    Some(Some(def))
}

impl crate::Construction {
    /// Parameteren til punktet `id` på et objekt (også på en kurve skrevet rett inn) slik den
    /// regnes: en vinkel i radianer, ellers tallet. Retningen i `PunktIAvstand` er også en
    /// parameter (E117). `None` for andre objekter.
    pub fn point_parameter(&self, id: ObjectId) -> Option<f64> {
        match &self.state.get(id).ok()?.definition {
            Definition::PointOnObject { param, .. } => Some(*param),
            Definition::PointAtDistance { angle, .. } => Some(*angle),
            Definition::Inline(def) => inline::parameter(&self.state, def),
            _ => None,
        }
    }

    /// `x`-verdien til punktet `id` på en graf slik raden skrev den (`PunktPå(f, 1/3)`): punktet har
    /// den bare som flyttall. `None` når raden ikke har den, eller når punktet er dratt.
    pub fn written_graph_parameter(&self, id: ObjectId) -> Option<Expr> {
        let object = self.state.get(id).ok()?;
        let Definition::PointOnObject { object: graph, param } = &object.definition else {
            return None;
        };
        if self.state.get(*graph).ok()?.kind != ObjectKind::Function {
            return None;
        }
        let at = ("PointOnObject", 1, *param);
        written_parameter_of(&self.state, object, at, &|e| number(e).ok())
    }

    /// Den skrevne parameteren `written` til punktet `id` på et objekt, lest slik tolkningen
    /// leser den ([`Self::point_parameter`] har samme enhet): `30` er 30° i gradmodus på en
    /// bærer med vinkelparameter (E114).
    pub fn read_point_parameter(&self, id: ObjectId, written: &Expr) -> Option<f64> {
        let angle = match &self.state.get(id).ok()?.definition {
            Definition::PointOnObject { object, .. } => angle_parameter(&self.state, *object),
            Definition::PointAtDistance { .. } => true,
            Definition::Inline(def) => inline::angle_parameter(&self.state, def),
            _ => false,
        };
        if angle { read_angle(self.state.degrees, written) } else { number(written) }.ok()
    }

    /// Meldingen når kommandoen `name(args)` skrevet inne i en annen har flere løsninger
    /// (`Stigning(Tangent(P, c))` med to tangenter), ellers `None`.
    pub fn nested_ambiguity(&self, name: &str, args: &[Expr]) -> Option<Message> {
        let error = nested(&mut self.state.draft(), name, args).err()?;
        if has_several(&error) {
            return Some(error.message());
        }
        // `Tangent(Q, f)` til en graf er flere linjer uten å være én definisjon med et nummer.
        let mut trial = self.clone();
        let call = Expr::call(name, args.to_vec());
        let made = trial.input_with(call, crate::Sliders::Reject).ok()?;
        let kinds: Vec<_> = made.iter().filter_map(|id| Some(trial.get(*id)?.kind)).collect();
        (kinds.len() > 1 && kinds.iter().all(|k| *k == kinds[0])).then(|| {
            GeoError::InvalidExpression(msg!("geo.nestedAmbiguous", name = name)).message()
        })
    }

    /// Definisjonen slik eleven ser den i Egenskaper, protokollen og opplesningen: som
    /// [`Self::definition_expr`], men med vinkelen i `PunktPå` og `PunktIAvstand` slik raden som
    /// står for punktet skrev den (`PunktPå(c, 0.5)`, ikke `PunktPå(c, 28.64788975654116°)`), når
    /// den gir nøyaktig vinkelen punktet har (E118). Fila og radene bruker
    /// [`Self::definition_expr`], som alltid skriver enheten (E114).
    pub fn shown_definition_expr(&self, id: ObjectId) -> Result<Expr, GeoError> {
        let mut expr = self.definition_expr(id)?;
        if let Some((slot, written)) = written_angle_of(&self.state, id)
            && let Expr::Assign { pieces, .. } = &mut expr
            && let [piece] = pieces.as_mut_slice()
            && let Expr::Call { args, .. } = &mut piece.value
            && args.len() == slot + 1
        {
            args[slot] = written;
        }
        Ok(expr)
    }
}

/// Navnet og kommandoen i en rad som `A := PunktPå(c, 30)` eller `A = PunktPå(c, 30)`.
fn named_call(expr: &Expr) -> Option<(&str, &Expr)> {
    match expr {
        Expr::Assign { name, params, pieces } if params.is_none() && pieces.len() == 1 => {
            Some((name.as_str(), &pieces[0].value))
        }
        Expr::Equation { lhs, rhs } => match &**lhs {
            Expr::Symbol(name) => Some((name.as_str(), &**rhs)),
            _ => None,
        },
        _ => None,
    }
}

/// Plassen og vinkelen slik raden som står for punktet `id` skrev den, når den lest i
/// vinkelenheten gir nøyaktig vinkelen punktet har (E118). Raden som står for punktet, er den
/// samme som i [`follow_angle_unit`]: den første med navnet der vinkelen gir punktet, eller en rad
/// uten navn med nøyaktig definisjonen når ingen rad har navnet. En kurve skrevet rett inn
/// beholder vinkelen slik den ble skrevet fra før ([`written_angle`]).
fn written_angle_of(state: &State, id: ObjectId) -> Option<(usize, Expr)> {
    let object = state.get(id).ok()?;
    if matches!(object.definition, Definition::Inline(_)) {
        return None;
    }
    let (tag, slot, current) = angle_of(state, &object.definition)?;
    let read = |e: &Expr| read_angle(state.degrees, e).ok();
    Some((slot, written_parameter_of(state, object, (tag, slot, current), &read)?))
}

/// Parameteren til punktet `object` slik raden som står for det, skrev den, når den lest med `read`
/// er nøyaktig parameteren punktet har. `tag` og `slot` er konstruksjonen og plassen til den.
fn written_parameter_of(
    state: &State,
    object: &crate::GeoObject,
    (tag, slot, current): (&str, usize, f64),
    read: &dyn Fn(&Expr) -> Option<f64>,
) -> Option<Expr> {
    let written = |call: &Expr| -> Option<Expr> {
        let Expr::Call { name, args } = call else { return None };
        if tag_of(name)? != tag || args.len() != slot + 1 {
            return None;
        }
        ((read(&args[slot])? - current).abs() <= 1e-12 * current.abs().max(1.0))
            .then(|| args[slot].clone())
    };
    // Bare rader som kan være den som står for punktet, tolkes: navnet står først i en rad med
    // navn, og en rad uten navn har ikke `=`. Visningen bygges på nytt hver gang radene endres.
    let rows = |keep: fn(&str, &str) -> bool| {
        state
            .rows
            .iter()
            .filter(move |r| keep(r.input.trim_start(), &object.name))
            .filter_map(|r| setika_expr::parse(&r.input).ok())
    };
    let mut named = false;
    for expr in rows(|input, name| input.starts_with(name)) {
        if let Some((name, call)) = named_call(&expr)
            && name == object.name
        {
            named = true;
            if let Some(found) = written(call) {
                return Some(found);
            }
        } else if matches!(&expr, Expr::Assign { name, .. } if *name == object.name) {
            named = true;
        }
    }
    if named {
        return None;
    }
    rows(|input, _| !input.contains('=')).find_map(|call| {
        let Expr::Call { name, args } = &call else { return None };
        let found = written(&call)?;
        interpret(state, name, args).ok()?.contains(&object.definition).then_some(found)
    })
}

/// Les vinklene uten enhet i radene på nytt før et bytte til vinkelenheten `degrees`: radene
/// står for punktene de definerer (E114). Raden som står for et punkt, er den første med navnet
/// der vinkelen gir punktet; en avvist omdefinering lenger ned (R-a) styrer det ikke. En rad uten
/// navn (`PunktPå(c, 30)`) står for punktene uten radnavn som har nøyaktig den definisjonen raden
/// gir nå.
pub(crate) fn follow_angle_unit(state: &mut State, degrees: bool) {
    let rows = state.rows.clone();
    let parsed: Vec<Expr> = rows.iter().filter_map(|r| setika_expr::parse(&r.input).ok()).collect();
    let named: std::collections::BTreeSet<&str> = parsed
        .iter()
        .filter_map(|e| match e {
            Expr::Assign { name, .. } => Some(name.as_str()),
            Expr::Equation { lhs, .. } => match &**lhs {
                Expr::Symbol(name) => Some(name.as_str()),
                _ => None,
            },
            _ => None,
        })
        .collect();
    let mut changes = Vec::new();
    for call in &parsed {
        let Expr::Call { name, args } = call else { continue };
        if !matches!(tag_of(name), Some("PointOnObject" | "PointAtDistance")) {
            continue;
        }
        let Ok(found) = interpret(state, name, args) else { continue };
        for object in state.objects.values() {
            if named.contains(object.name.as_str()) || !found.contains(&object.definition) {
                continue;
            }
            if let Some(Some(def)) = reread_angle(state, &object.definition, call, degrees) {
                changes.push((object.id, def));
            }
        }
    }
    for (id, def) in changes {
        if let Ok(object) = state.get_mut(id) {
            object.definition = def;
        }
    }
    let mut owned = std::collections::BTreeSet::new();
    for expr in &parsed {
        let Some((name, call)) = named_call(expr) else { continue };
        if owned.contains(name) {
            continue;
        }
        let Ok(object) = state.by_name(name) else { continue };
        let id = object.id;
        let Some(reread) = reread_angle(state, &object.definition, call, degrees) else {
            continue;
        };
        owned.insert(name.to_string());
        if let Some(def) = reread
            && let Ok(object) = state.get_mut(id)
        {
            object.definition = def;
        }
    }
}

/// Definisjonen med et gitt variantnavn og argumenter, slik den er lagret.
pub(crate) fn decode(state: &State, tag: &str, args: &[Expr]) -> Result<Definition, GeoError> {
    const UNKNOWN: GeoError = GeoError::InvalidDefinition(msg!("geo.unknownTool"));
    let parts = match tag {
        FREE_POINT => {
            args.iter().map(|a| part(state, P::Number, a)).collect::<Result<Vec<_>, _>>()?
        }
        _ => {
            let spec = &spec_tagged(tag).ok_or(UNKNOWN)?;
            // Et argument som ikke er et navn, der det skal stå et objekt.
            // Eller et tall som endres, på en plass som følger det (#185).
            if args
                .iter()
                .enumerate()
                .any(|(i, a)| spec.takes_object(i) && !matches!(a, Expr::Symbol(_)))
                || driven(tag, args)
            {
                return Ok(Definition::Inline(InlineDef::new(tag, args.to_vec())));
            }
            arguments(state, spec, args)?
        }
    };
    assemble(tag, parts).ok_or(UNKNOWN)
}

/// Kommandouttrykket for en definisjon, `None` for frie punkter og uttrykk.
pub(crate) fn describe(state: &State, def: &Definition) -> Option<Expr> {
    let (tag, args) = encode(state, def).ok()?;
    if tag == "Segment"
        && let [start, Expr::Call { name, args: end }] = args.as_slice()
        && tag_of(name) == Some("PointAtDistance")
        && let [base, length, angle] = end.as_slice()
        && start == base
        && (*angle == Expr::int(0)
            || *angle == Expr::unary(setika_expr::UnaryOp::Degree, Expr::int(0)))
    {
        return Some(Expr::call(written_name("FixedSegment")?, vec![base.clone(), length.clone()]));
    }
    let spec = spec_tagged(tag)?;
    Some(Expr::call(spec.row.name(), args))
}

/// Tolk en skrevet kommando. Utelates løsningsnummeret, fås alle løsningene.
pub(crate) fn interpret(
    state: &State,
    name: &str,
    args: &[Expr],
) -> Result<Vec<Definition>, GeoError> {
    let mut scratch = Cow::Borrowed(state);
    // Skrivemåten til de midlertidige objektene, etter navn i kladden.
    let mut written = BTreeMap::new();
    let found = resolve(&mut scratch, name, args, &mut written)?;
    found
        .into_iter()
        .map(|definition| {
            let definition = rewritten(&scratch, definition, &written, name, args)?;
            // Foreldre og ringer sjekkes mot den ekte tilstanden.
            if matches!(definition, Definition::Inline(_)) {
                analyze(state, &definition)?;
            }
            Ok(definition)
        })
        .collect()
}

/// Definisjonen med de skrevne argumentene satt inn igjen for de midlertidige objektene.
/// `name(original)` er kommandoen slik eleven skrev den.
fn rewritten(
    scratch: &State,
    definition: Definition,
    written: &BTreeMap<String, Expr>,
    name: &str,
    original: &[Expr],
) -> Result<Definition, GeoError> {
    if !definition.object_parents().into_iter().any(inline::is_temporary) {
        return Ok(definition);
    }
    let (tag, args) = encode(scratch, &definition)?;
    let args = written_angle(tag, args, name, original);
    let mut used = false;
    let args: Vec<Expr> = args
        .into_iter()
        .map(|a| match &a {
            Expr::Symbol(name) => match written.get(name) {
                Some(original) => {
                    used = true;
                    original.clone()
                }
                None => a,
            },
            _ => a,
        })
        .collect();
    // Midlertidige objekter fra et ytre nivå står igjen med navnet sitt.
    Ok(if used { Definition::Inline(InlineDef::new(tag, args)) } else { definition })
}

/// `PunktPå(c, a)` på en implisitt kurve `c` (en likning som ikke er en graf): punktet med
/// `x = a` og `y` nærmest 0 blir ankeret (E21 (2), forslag fra sporet `vektor`).
fn on_implicit(state: &State, name: &str, args: &[Expr]) -> Result<Option<Definition>, GeoError> {
    let [Expr::Symbol(carrier), x] = args else { return Ok(None) };
    if tag_of(name) != Some("PointOnObject") {
        return Ok(None);
    }
    let Ok(object) = state.by_name(carrier) else { return Ok(None) };
    if object.kind != ObjectKind::Equation || graph::carries(object) {
        return Ok(None);
    }
    let x = fixed_number(state, x)?;
    let id = object.id;
    // Søket kan bomme, og en tom liste fra CAS kan også være en feil, så meldingen sier «fant
    // ikke», ikke at punktet mangler (E110).
    let p = graph::implicit_point_at_x(state, id, x)
        .ok_or_else(|| GeoError::InvalidDefinition(msg!("geo.implicitPointNotFound")))?;
    let definition = Definition::PointOnImplicit { object: id, x: p.x, y: p.y };
    analyze(state, &definition)?;
    Ok(Some(definition))
}

/// Tolkningene av kommandoen i kladden: skrevne argumenter blir midlertidige objekter der, og
/// definisjonene viser til dem med id.
fn resolve(
    scratch: &mut Cow<'_, State>,
    name: &str,
    args: &[Expr],
    written: &mut BTreeMap<String, Expr>,
) -> Result<Vec<Definition>, GeoError> {
    if tag_of(name) == Some("FixedSegment")
        && let [from, length] = args
    {
        let end = Expr::call(
            written_name("PointAtDistance")
                .ok_or(GeoError::InvalidDefinition(msg!("geo.unknownTool")))?,
            // Retningen er vannrett i begge vinkelenhetene, skrevet slik verktøyet skriver den.
            vec![from.clone(), length.clone(), angle_literal(0.0)?],
        );
        return resolve(
            scratch,
            written_name("Segment").ok_or(GeoError::InvalidDefinition(msg!("geo.unknownTool")))?,
            &[from.clone(), end],
            written,
        );
    }
    if let Some(found) = on_implicit(scratch, name, args)? {
        return Ok(vec![found]);
    }
    // Hvert skrevet argument lages én gang, uansett hvor mange varianter som prøves.
    let mut made: Vec<Option<Result<String, GeoError>>> = vec![None; args.len()];
    let mut failed_argument = None;
    let mut problem = None;
    for spec in specs_named(name) {
        if spec.removes_interval(args.len()) {
            return Err(GeoError::InvalidDefinition(msg!("cas.intervalRemoved")));
        }
        let optional = spec.index_omitted(args.len());
        if !optional && !spec.fits(args.len()) {
            continue;
        }
        let mut bound = args.to_vec();
        let mut usable = true;
        for (i, slot) in bound.iter_mut().enumerate() {
            if !spec.takes_object(i) || matches!(slot, Expr::Symbol(_)) {
                continue;
            }
            let result = made[i].get_or_insert_with(|| {
                inline::materialize(scratch.to_mut(), &args[i]).map(|(temporary, canonical)| {
                    written.insert(temporary.clone(), canonical);
                    temporary
                })
            });
            match result {
                Ok(temporary) => *slot = Expr::Symbol(temporary.clone()),
                Err(e) => {
                    failed_argument = Some(e.clone());
                    usable = false;
                }
            }
        }
        if !usable {
            continue;
        }
        let state: &State = scratch;
        // Et tall som endres: definisjonen beholder uttrykket (`following` under) og regnes ut
        // på nytt hver gang, så her kontrolleres bare formen. Et tall uten verdi nå (`1/a` med
        // a = 0, også nøstet i en annen kommando ved åpning av en fil) står som 0 i kontrollen
        // og vises aldri (K1).
        let follow = driven(spec.tag, &bound);
        let bound = match follow {
            true => match current_values(state, spec.tag, &bound, true) {
                Ok(values) => values,
                Err(e) => {
                    problem.get_or_insert(e);
                    continue;
                }
            },
            false => bound,
        };
        if spec.tag == "PolygonVertex"
            && let Some(count) = corner_count(state, &bound)
            && let Some(index) = bound.get(1).and_then(literal_value).filter(|n| *n > count as f64)
        {
            let found = msg!("geo.noSuchCorner", index = index as usize, count = count);
            return Err(GeoError::InvalidDefinition(found));
        }
        let attempts: Vec<Vec<Expr>> = if optional {
            // Noen egenskaper og skjæringer har inntil fire løsninger.
            (1..=attempt_limit(state, spec.tag, &bound) as i64)
                .map(|i| bound.iter().cloned().chain([Expr::int(i)]).collect())
                .collect()
        } else {
            vec![bound]
        };
        let mut found = Vec::new();
        for args in attempts {
            let attempt = arguments(state, &spec, &args)
                .and_then(|p| {
                    assemble(spec.tag, p)
                        .ok_or(GeoError::InvalidDefinition(msg!("geo.missingArguments")))
                })
                .and_then(|def| analyze(state, &def).map(|_| def));
            match attempt {
                Ok(def) => found.push(def),
                // En feil om typen sier mer enn at et løsningsnummer er for stort.
                Err(e) => {
                    if problem.is_none() || !matches!(e, GeoError::InvalidDefinition(_)) {
                        problem = Some(e);
                    }
                }
            }
        }
        if !found.is_empty() {
            // To rette kurver har bare ett skjæringspunkt.
            if optional
                && spec.tag == "Intersection"
                && let Definition::Intersection { a, b, .. } = found[0]
            {
                found.truncate(intersection_count(state.get(a)?.kind, state.get(b)?.kind));
            }
            if optional {
                trim_solutions(state, &mut found)?;
            }
            if follow {
                return found.iter().map(|def| following(state, def, args, written)).collect();
            }
            return Ok(found);
        }
    }
    // `Normal` med bare tall er nok ment som fordelingen.
    if commands::find(Owner::Distribution, name).is_some()
        && args.iter().all(|a| distributions::is_numeric(scratch, a))
    {
        return Err(GeoError::InvalidDefinition(msg!("geo.normalHint")));
    }
    if failed_argument.is_none()
        && problem.is_none()
        && let Some(e) = unfit_curve(scratch, name, args, written)
    {
        problem = Some(e);
    }
    Err(match (failed_argument, problem) {
        (Some(e), _) => e,
        (None, Some(e)) => {
            let bound: Vec<Expr> = args
                .iter()
                .enumerate()
                .map(|(i, arg)| match made.get(i) {
                    Some(Some(Ok(temporary))) => Expr::symbol(temporary.clone()),
                    _ => arg.clone(),
                })
                .collect();
            explain(scratch, name, &bound, e, written)
        }
        (None, None) if expression::is_angle_of_pieces(scratch, name, args) => {
            GeoError::InvalidExpression(msg!("geo.angleOfPieces", name = name))
        }
        // Også når likningen til kjeglesnittet er en graf for motoren (`x^2 = y`).
        (None, None)
            if specs_named(name).any(|s| s.tag == "LocalMaximum")
                && matches!(args, [Expr::Symbol(s)] if scratch.by_name(s).is_ok_and(|o| {
                    matches!(o.kind, ObjectKind::Conic | ObjectKind::Circle)
                })) =>
        {
            GeoError::Symbolic(msg!("cas.conicAxisPoint"))
        }
        (None, None) => GeoError::Arguments {
            command: name.to_owned(),
            expected: expected(name),
            found: argument_count(args.len()),
        },
    })
}

/// Definisjonen `def` med tallene som endres skrevet slik eleven skrev dem i `original`, og de
/// skrevne objektene satt inn igjen for de midlertidige: punktet følger tallet (#185).
fn following(
    scratch: &State,
    def: &Definition,
    original: &[Expr],
    written: &BTreeMap<String, Expr>,
) -> Result<Definition, GeoError> {
    let (tag, args) = encode(scratch, def)?;
    let args = args
        .into_iter()
        .enumerate()
        .map(|(i, a)| match (&a, original.get(i)) {
            (_, Some(o)) if follows(tag, i) && !is_fixed(o) => o.clone(),
            (Expr::Symbol(name), _) => written.get(name).cloned().unwrap_or(a),
            _ => a,
        })
        .collect();
    Ok(Definition::Inline(InlineDef::new(tag, args)))
}

/// `GrafSkjæring(f, 2)` og `GrafSkjæring(f, 1, 2)` har et antall skjæringer kan ha, men en av
/// kurvene møter ingen graf.
fn unfit_curve(
    scratch: &mut Cow<'_, State>,
    name: &str,
    args: &[Expr],
    written: &mut BTreeMap<String, Expr>,
) -> Option<GeoError> {
    if !intersects(name) || !matches!(args.len(), 2 | 3) {
        return None;
    }
    args[..2].iter().find_map(|arg| {
        let known = match arg {
            Expr::Symbol(s) => s.clone(),
            _ => {
                let (temporary, canonical) = inline::materialize(scratch.to_mut(), arg).ok()?;
                written.insert(temporary.clone(), canonical);
                temporary
            }
        };
        let object = scratch.by_name(&known).ok()?;
        (!graph::meets_graphs(object))
            .then(|| GeoError::WrongType { name: object.name.clone(), found: object.kind })
    })
}

/// Si hva kommandoen venter når et argument har feil type.
fn explain(
    state: &State,
    name: &str,
    bound: &[Expr],
    error: GeoError,
    written: &BTreeMap<String, Expr>,
) -> GeoError {
    // To kurver der ingen gir `y` for hver `x`: det er ikke et galt argument, men et søk appen ikke
    // har (#239).
    let object = |arg: &Expr| match arg {
        Expr::Symbol(s) => state.by_name(s).ok(),
        _ => None,
    };
    let curve = |o: &crate::GeoObject| graph::meets_graphs(o) || graph::is_implicit(o);
    let mut error = error;
    if intersects(name)
        && matches!(&error, GeoError::WrongType { name, .. }
            if state.by_name(name).is_ok_and(graph::is_implicit))
        && let [a, b, ..] = bound
        && let (Some(a), Some(b)) = (object(a), object(b))
    {
        if a.id == b.id {
            return GeoError::InvalidDefinition(msg!("geo.sameGraphs"));
        }
        // Er det den andre som ikke kan skjæres (et punkt), er det den meldingen gjelder.
        match [a, b].into_iter().find(|o| !curve(o)) {
            Some(o) => error = GeoError::WrongType { name: o.name.clone(), found: o.kind },
            None => return GeoError::InvalidDefinition(msg!("geo.implicitCrossing")),
        }
    }
    let found = match &error {
        // En følge er løsrevne punkter: der en graf ville passet, sier meldingen hvorfor den ikke gjør det.
        GeoError::WrongType { name: object, .. }
            if takes_graph(name) && state.by_name(object).is_ok_and(graph::is_sequence) =>
        {
            return GeoError::InvalidDefinition(msg!("sequence.needsFunction", command = name));
        }
        // Skjæringen med en vektorfunksjon i planet finnes bare for parameteren.
        GeoError::WrongType { found: ObjectKind::Curve, .. } if intersects(name) => {
            return GeoError::Symbolic(msg!("geo.curveIntersection"));
        }
        GeoError::WrongType { name: object, found } => {
            if written.contains_key(object) || state.by_name(object).is_err() {
                found.description()
            } else {
                msg!("found.named", name = object, kind = found.description())
            }
        }
        GeoError::InvalidDefinition(_) | GeoError::InvalidExpression(_) => return error,
        _ => return error,
    };
    GeoError::Arguments { command: name.to_owned(), expected: expected(name), found }
}

/// Tar kommandoen en graf?
fn takes_graph(name: &str) -> bool {
    specs_named(name).any(|s| {
        matches!(
            s.tag,
            "PointOnObject"
                | "Intersection"
                | "GraphIntersection"
                | "Root"
                | "Extremum"
                | "LocalMaximum"
                | "LocalMinimum"
                | "StationaryInflection"
                | "Inflection"
                | "YIntercept"
        )
    })
}

/// Det kommandoen tar, slik det står i feilmeldingene.
fn expected(name: &str) -> Message {
    let first = specs_named(name).next().map_or("", |s| s.tag);
    match first {
        "PointOnObject" => msg!("expect.pointOnObject"),
        "Intersection" => msg!("expect.intersection"),
        "GraphIntersection" => msg!("expect.graphIntersection"),
        "Midpoint" => msg!("expect.midpoint"),
        "Center" => msg!("expect.center"),
        "PointAtDistance" => msg!("expect.pointAtDistance"),
        "LineThrough" | "Segment" | "Ray" | "Vector" => msg!("expect.twoPoints"),
        "Parallel" | "Perpendicular" => msg!("expect.lineAndPoint"),
        "PerpendicularBisector" => msg!("expect.twoPointsOrSegment"),
        "AngleBisector" => msg!("expect.angleBisector"),
        "CircleCenterPoint" => msg!("expect.circle"),
        "Polygon" => msg!("expect.polygon"),
        "RegularPolygon" => msg!("expect.regularPolygon"),
        "PolygonVertex" => msg!("expect.polygonVertex"),
        "Tangent" => msg!("expect.tangent"),
        "Reflect" => msg!("expect.reflect"),
        "Rotate" => msg!("expect.rotate"),
        "Translate" => msg!("expect.translate"),
        "Dilate" => msg!("expect.dilate"),
        "Distance" => msg!("expect.distance"),
        "Angle" => msg!("expect.angle"),
        "Area" => msg!("expect.area"),
        "Slope" => msg!("expect.slope"),
        "Root"
        | "Extremum"
        | "LocalMaximum"
        | "LocalMinimum"
        | "StationaryInflection"
        | "Inflection"
        | "YIntercept" => msg!("expect.graph"),
        "EllipsePoint" => msg!("expect.focal"),
        "HyperbolaPoint" => msg!("expect.focal"),
        "ParabolaFocus" => msg!("expect.parabola"),
        "ConicFivePoints" => msg!("expect.fivePoints"),
        "ConicPolar" => msg!("expect.polar"),
        "Locus" => msg!("expect.locus"),
        "CircleThreePoints" | "Centroid" | "TriangleMedian" | "Circumcenter" | "Incenter"
        | "Incircle" | "ArcThrough" | "SectorThrough" => msg!("expect.threePoints"),
        "Arc" | "Sector" => msg!("expect.arc"),
        "Semicircle" => msg!("expect.twoPoints"),
        "CompassSegment" => msg!("expect.compass"),
        _ => msg!("expect.conic"),
    }
}

/// Tolkes kallet av konstruksjonen her?
pub(crate) fn takes(state: &State, name: &str, args: &[Expr]) -> bool {
    is_command(name) && reaches(Owner::Construction, state, name, args)
}

/// Når kallet fram til `owner`? Noen navn deles av flere eiere; de som står foran i
/// [`commands::PRECEDENCE`], får kallet når de kjenner det igjen på argumentene. Alle valg mellom
/// delte navn går gjennom her.
pub(crate) fn reaches(owner: Owner, state: &State, name: &str, args: &[Expr]) -> bool {
    !commands::ahead_of(owner, name).any(|ahead| claims(ahead, state, name, args))
}

/// Kjenner `owner` kallet som sitt?
fn claims(owner: Owner, state: &State, name: &str, args: &[Expr]) -> bool {
    match owner {
        // Handlingene utføres før kallet tolkes.
        Owner::Action => true,
        Owner::Space => crate::space::claims(state, name, args),
        Owner::Distribution => distributions::claims(state, name, args),
        Owner::Vector => vectors::is_call(state, name, args),
        // Listekommandoene deler ikke navn med konstruksjonen.
        Owner::List => true,
        // Står etter konstruksjonen og spørres derfor aldri.
        Owner::Cas
        | Owner::Construction
        | Owner::Surface
        | Owner::Curve
        | Owner::NumericOde
        | Owner::Text
        | Owner::Measure
        | Owner::Path
        | Owner::Series
        | Owner::Regression
        | Owner::Sheet
        | Owner::View => false,
    }
}

/// Kan kallet også leses som et vanlig uttrykk (en målefunksjon eller en CAS-kommando)?
/// Argumentene `encoded` til varianten `tag` med vinkelen slik eleven skrev den i `name(original)`:
/// `encode` skriver vinkelen med `°`, men en vinkel uten enhet skal følge vinkelenheten og en
/// vinkel med enhet skal beholde den (E114).
fn written_angle(tag: &str, mut encoded: Vec<Expr>, name: &str, original: &[Expr]) -> Vec<Expr> {
    let slot = match tag {
        "PointOnObject" => 1,
        "PointAtDistance" => 2,
        _ => return encoded,
    };
    if tag_of(name) == Some(tag) && original.len() == slot + 1 && encoded.len() == slot + 1 {
        encoded[slot] = original[slot].clone();
    }
    encoded
}

pub(crate) fn also_expression(state: &State, name: &str, args: &[Expr]) -> bool {
    expression::is_hook(name) || symbolic::takes_over(state, name, args)
}

/// Er `error` at kommandoen skrevet inne i en annen har flere løsninger?
pub(crate) fn has_several(error: &GeoError) -> bool {
    matches!(error, GeoError::InvalidExpression(m) if m.code == "geo.nestedAmbiguous")
}

/// En kommando skrevet inne i en annen, tolket i kladden: den ene definisjonen den står for, og
/// skrivemåten med alle argumentene, også løsningsnummeret.
pub(crate) fn nested(
    scratch: &mut State,
    name: &str,
    args: &[Expr],
) -> Result<(Definition, Expr), GeoError> {
    let mut written = BTreeMap::new();
    let mut working = Cow::Owned(std::mem::take(scratch));
    let found = nested_definitions(&mut working, name, args, &mut written);
    *scratch = working.into_owned();
    let mut found = found?;
    let several = || GeoError::InvalidExpression(msg!("geo.nestedAmbiguous", name = name));
    if found.len() != 1 {
        return Err(several());
    }
    let definition = found.remove(0);
    let (tag, encoded) = encode(scratch, &definition)?;
    let encoded = written_angle(tag, encoded, name, args)
        .into_iter()
        .map(|a| match &a {
            Expr::Symbol(s) => written.get(s).cloned().unwrap_or(a),
            _ => a,
        })
        .collect();
    let spec = spec_tagged(tag).ok_or_else(several)?;
    Ok((definition, Expr::call(spec.row.name(), encoded)))
}

fn nested_definitions(
    scratch: &mut Cow<'_, State>,
    name: &str,
    args: &[Expr],
    written: &mut BTreeMap<String, Expr>,
) -> Result<Vec<Definition>, GeoError> {
    let args = &*with_written_graphs(scratch, name, args).into_owned();
    if let Some(found) = numbered_search(scratch, name, args, written) {
        return Ok(vec![found]);
    }
    if let Some(found) = graph_search(scratch, name, args, written) {
        return found;
    }
    resolve(scratch, name, args, written)
}

/// `Skjæring(f, y = 2)` og lignende der minst én av kurvene er en graf: ett punkt per løsning i
/// kladden. `None` når kallet ikke er en slik grafkommando.
fn graph_search(
    scratch: &mut Cow<'_, State>,
    name: &str,
    args: &[Expr],
    written: &mut BTreeMap<String, Expr>,
) -> Option<Result<Vec<Definition>, GeoError>> {
    let intersection = intersects(name) && args.len() == 2;
    let simple = args.iter().all(|a| matches!(a, Expr::Symbol(_)));
    // Nullpunkter og ekstremalpunkter av et skrevet uttrykk hører til CAS.
    if !simple && !intersection {
        return None;
    }
    let (kind, ids) = graph_arguments(scratch, name, args, written)?;
    let found = graph::definitions(scratch, kind, &ids, search::WHOLE_LINE.0, search::WHOLE_LINE.1);
    if found.is_empty() {
        let missing = crate::input::nothing_in_range(scratch, kind, &ids);
        return Some(Err(missing.unwrap_or(GeoError::InvalidDefinition(msg!("geo.noPoints")))));
    }
    Some(Ok(found))
}

/// Objektene en grafkommando virker på; skrevne uttrykk blir midlertidige objekter i kladden,
/// som bare beholdes når kallet er en grafkommando.
fn graph_arguments(
    scratch: &mut Cow<'_, State>,
    name: &str,
    args: &[Expr],
    written: &mut BTreeMap<String, Expr>,
) -> Option<(Kind, Vec<ObjectId>)> {
    let mut bound = args.to_vec();
    let mut made = BTreeMap::new();
    let mut working = None;
    if !args.iter().all(|a| matches!(a, Expr::Symbol(_))) {
        let mut copy = (**scratch).clone();
        for slot in &mut bound {
            if matches!(slot, Expr::Symbol(_)) {
                continue;
            }
            // Feilen meldes av den vanlige tolkningen.
            let (temporary, canonical) = inline::materialize(&mut copy, slot).ok()?;
            made.insert(temporary.clone(), canonical);
            *slot = Expr::Symbol(temporary);
        }
        working = Some(copy);
    }
    let found = graph_command(working.as_ref().unwrap_or(scratch), name, &bound)?;
    if let Some(copy) = working {
        *scratch = Cow::Owned(copy);
    }
    written.append(&mut made);
    Some(found)
}

/// `Nullpunkt(f, 2)` inne i en annen kommando, slik den skrives tilbake: den ene løsningen med
/// nummeret, også når den ikke finnes akkurat nå.
fn numbered_search(
    scratch: &mut Cow<'_, State>,
    name: &str,
    args: &[Expr],
    written: &mut BTreeMap<String, Expr>,
) -> Option<Definition> {
    let [rest @ .., number] = args else { return None };
    let index = literal_value(number).filter(|v| v.fract() == 0.0 && *v >= 1.0)? as usize;
    // Med skrevne uttrykk hører bare skjæringer til geometrien.
    let simple = rest.iter().all(|a| matches!(a, Expr::Symbol(_)));
    if !(simple || (intersects(name) && rest.len() == 2)) {
        return None;
    }
    let (kind, ids) = graph_arguments(scratch, name, rest, written)?;
    graph::definition(scratch, kind, &ids, index - 1, search::WHOLE_LINE)
}

/// Punktene en grafkommando med skrevne argumenter lager. `None` for andre kall.
pub(crate) fn inline_graph_command(
    state: &State,
    name: &str,
    args: &[Expr],
) -> Option<Result<Vec<Definition>, GeoError>> {
    if args.iter().all(|a| matches!(a, Expr::Symbol(_))) {
        return None;
    }
    let mut scratch = Cow::Borrowed(state);
    let mut written = BTreeMap::new();
    let found = graph_search(&mut scratch, name, args, &mut written)?;
    Some(found.and_then(|found| {
        found.into_iter().map(|d| rewritten(&scratch, d, &written, name, args)).collect()
    }))
}

/// Hvor mange løsningsnumre som prøves når nummeret er utelatt. Et sted kan skjæres mange ganger.
fn attempt_limit(state: &State, tag: &str, args: &[Expr]) -> usize {
    let is_locus = |e: &Expr| match e {
        Expr::Symbol(name) => {
            state.objects.values().any(|o| &o.name == name && o.kind == ObjectKind::Locus)
        }
        _ => false,
    };
    if tag == "Intersection" && args.iter().any(is_locus) {
        crate::polyline::MAX_INTERSECTIONS
    } else if tag == "PolygonVertex" {
        corner_count(state, args).unwrap_or(1)
    } else {
        conic::index_limit(tag)
    }
}

/// Antallet hjørner i mangekanten `Hjørne(T)` og `Hjørne(T, n)` spør om. `None` når den ikke er
/// definert nå, eller argumentet ikke er en mangekant.
fn corner_count(state: &State, args: &[Expr]) -> Option<usize> {
    let Some(Expr::Symbol(name)) = args.first() else { return None };
    state.by_name(name).ok()?.value.as_polygon().map(<[_]>::len)
}

/// Behold så mange løsninger som finnes akkurat nå: brennpunkter og toppunkter etter undertypen,
/// skjæringer mellom to krumme kurver, og én tangent når punktet ligger på kjeglesnittet.
pub(crate) fn trim_solutions(state: &State, found: &mut Vec<Definition>) -> Result<(), GeoError> {
    match found.first() {
        Some(Definition::Conic(def)) => {
            if let Some(count) = conic::solution_count(state, def) {
                if count == 0 {
                    return Err(GeoError::InvalidDefinition(msg!("geo.noSolutionsNow")));
                }
                found.truncate(count);
            }
        }
        Some(&Definition::Intersection { a, b, .. }) => {
            let (first, second) = (state.get(a)?, state.get(b)?);
            if first.kind == ObjectKind::Locus || second.kind == ObjectKind::Locus {
                let count = total(&first.value, first.kind, &second.value, second.kind);
                if count == 0 {
                    return Err(GeoError::InvalidDefinition(msg!("geo.noSolutionsNow")));
                }
                found.truncate(count);
            } else if intersection_count(first.kind, second.kind) == 2 {
                // En berøring er ett punkt. Ligger bare det siste på buen eller linjestykket, står
                // det først, så det får navnet eleven skrev, eller det første ledige (D382).
                match [0, 1].map(|i| meeting(state, a, b, i).is_some()) {
                    [true, false] if touching(state, a, b) => found.truncate(1),
                    [false, true] => found.swap(0, 1),
                    _ => {}
                }
            } else if intersection_count(first.kind, second.kind) == 4 {
                // Punktene på buen kan ha hvilke numre som helst av de fire: de står først.
                let missing = |d: &Definition| match d {
                    Definition::Intersection { index, .. } => {
                        meeting(state, a, b, *index).is_none()
                    }
                    _ => true,
                };
                let count = found.iter().filter(|d| !missing(d)).count();
                found.sort_by_key(missing);
                found.truncate(if count == 0 { 2 } else { count });
            }
        }
        Some(&Definition::Tangent { point, circle, .. }) => {
            found.truncate(conic::tangent_count(state, point, circle));
        }
        _ => {}
    }
    Ok(())
}

/// Er dette et kall som skjærer grafer: `Skjæring(f, g)` uten nummer og intervall?
pub(crate) fn graph_command(
    state: &State,
    name: &str,
    args: &[Expr],
) -> Option<(Kind, Vec<ObjectId>)> {
    let kind = match tag_of(name)? {
        "Intersection" | "GraphIntersection" if args.len() == 2 => Kind::Intersections,
        "Root" if args.len() == 1 => Kind::Roots,
        tag if args.len() == 1
            && let Some(turn) = crate::Turn::of_tag(tag) =>
        {
            Kind::Extrema(turn)
        }
        _ => return None,
    };
    let ids = args
        .iter()
        .map(|a| match a {
            Expr::Symbol(s) => state.by_name(s).ok().map(|o| o.id),
            _ => None,
        })
        .collect::<Option<Vec<_>>>()?;
    let objects: Vec<_> = ids.iter().filter_map(|id| state.get(*id).ok()).collect();
    let sampled = objects.iter().any(|o| o.kind.may_be_graph());
    // Et tall eller et punkt møter ingen graf: da er kallet galt, ikke søket uten treff.
    let meets = match objects[..] {
        [a, b] => graph::can_meet(a, b),
        _ => objects.iter().all(|o| graph::is_graph(o)),
    };
    (sampled && meets).then_some((kind, ids))
}

/// Feilen raden `Skjæring(a, b)` gir når et av objektene ikke kan skjæres (`x³ + y³ = 1`). Da er det
/// ikke søkt, så «skjærer ikke hverandre» ville vært galt.
pub(crate) fn not_crossable(state: &State, ids: [ObjectId; 2]) -> Option<GeoError> {
    let name = spec_tagged("Intersection")?.row.name();
    let args: Vec<_> = ids
        .iter()
        .filter_map(|id| state.get(*id).ok().map(|o| Expr::symbol(o.name.clone())))
        .collect();
    if graph_command(state, name, &args).is_some() {
        return None;
    }
    interpret(state, name, &args).err()
}

/// Argumentene til en kommando som tar en graf, der `x` alene og et tall står for grafen sin:
/// `Skjæring(f, x)` er `Skjæring(f, y = x)`, og `SkjæringYAkse(4)` er `SkjæringYAkse(y = 4)`.
/// Den deriverte som navn er grafen til `f'(x)` i alle konstruksjonene (D335).
/// `number` sier om et argument er et tall, og `derivative` om navnet er en derivert som ikke er
/// tegnet som et eget objekt. `None` når ingenting skrives om.
pub fn written_graphs(
    name: &str,
    args: &[Expr],
    number: impl Fn(&Expr) -> bool,
    derivative: impl Fn(&str) -> bool,
) -> Option<Vec<Expr>> {
    let graphs = match tag_of(name)? {
        "Intersection" | "GraphIntersection" => 2,
        "YIntercept" => 1,
        _ => 0,
    };
    let written = |(i, arg): (usize, &Expr)| match arg {
        Expr::Symbol(s) if s.ends_with('\'') && derivative(s) => {
            Some(Expr::call(s.clone(), vec![Expr::symbol("x")]))
        }
        _ if i < graphs && (*arg == Expr::symbol("x") || number(arg)) => {
            Some(Expr::equation(Expr::symbol("y"), arg.clone()))
        }
        _ => None,
    };
    let new: Vec<_> = args.iter().enumerate().map(written).collect();
    let changed = new.iter().any(Option::is_some);
    let all = new.into_iter().zip(args).map(|(new, arg)| new.unwrap_or_else(|| arg.clone()));
    changed.then(|| all.collect())
}

/// [`written_graphs`] med tallene i figuren.
pub(crate) fn with_written_graphs<'a>(
    state: &State,
    name: &str,
    args: &'a [Expr],
) -> Cow<'a, [Expr]> {
    // I rommet er `y = x` et plan, ikke en graf.
    if state.dimension == Dimension::Space {
        return Cow::Borrowed(args);
    }
    let number = |arg: &Expr| match arg {
        Expr::Symbol(s) => state.by_name(s).is_ok_and(|o| o.kind == ObjectKind::Number),
        Expr::Tuple(_) | Expr::List(_) | Expr::Text(_) | Expr::Equation { .. } => false,
        _ => {
            !crate::lists::uses_x(arg)
                && !matches!(arg, Expr::Call { name, args } if takes(state, name, args))
                && eval_f64(arg, &GeoEnv::new(state)).is_ok()
        }
    };
    let derivative = |s: &str| {
        let is_function = |n: &str| state.by_name(n).is_ok_and(|o| o.kind == ObjectKind::Function);
        state.by_name(s).is_err() && is_function(s.trim_end_matches('\''))
    };
    written_graphs(name, args, number, derivative).map_or(Cow::Borrowed(args), Cow::Owned)
}

/// Er det en skjæringskommando? `GrafSkjæring` er formen skjæringer med grafer vises og lagres
/// med, så den tar de samme skrevne argumentene som `Skjæring`.
fn intersects(name: &str) -> bool {
    matches!(tag_of(name), Some("Intersection" | "GraphIntersection"))
}

/// Varianten kommandonavnet først og fremst står for.
fn tag_of(name: &str) -> Option<&'static str> {
    specs_named(name).next().map(|s| s.tag)
}

/// Det en grafkommando uten intervall skal finne.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Kind {
    Intersections,
    Roots,
    /// Punktene av en type (D382).
    Extrema(crate::Turn),
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Turn;

    /// Søkene på grafer leses av parametrene i registeret.
    #[test]
    fn graph_searches_are_read_from_the_registry() {
        let found: Vec<&str> = specs().map(|s| s.tag).filter(|t| is_graph_search(t)).collect();
        assert_eq!(
            found,
            [
                "GraphIntersection",
                "Root",
                "Extremum",
                "LocalMaximum",
                "LocalMinimum",
                "StationaryInflection",
                "Inflection"
            ]
        );
        assert_eq!(ranged_length("Root"), Some(4));
        assert_eq!(ranged_length("GraphIntersection"), Some(5));
        assert_eq!(ranged_length("Midpoint"), None);
    }

    /// Variantnavnene serde kjenner for enumen `T`: `deserialize_enum` får hele listen.
    fn variants<T: serde::de::DeserializeOwned>() -> &'static [&'static str] {
        use serde::de::{Error as _, Visitor, value::Error};
        struct Probe<'a>(&'a mut &'static [&'static str]);
        impl<'de> serde::Deserializer<'de> for Probe<'_> {
            type Error = Error;
            fn deserialize_any<V: Visitor<'de>>(self, _: V) -> Result<V::Value, Error> {
                Err(Error::custom("ikke en enum"))
            }
            fn deserialize_enum<V: Visitor<'de>>(
                self,
                _: &'static str,
                variants: &'static [&'static str],
                _: V,
            ) -> Result<V::Value, Error> {
                *self.0 = variants;
                Err(Error::custom("fant variantene"))
            }
            serde::forward_to_deserialize_any! {
                bool i8 i16 i32 i64 i128 u8 u16 u32 u64 u128 f32 f64 char str string bytes
                byte_buf option unit unit_struct newtype_struct seq tuple tuple_struct map struct
                identifier ignored_any
            }
        }
        let mut found: &'static [&'static str] = &[];
        let _ = T::deserialize(Probe(&mut found));
        assert!(!found.is_empty(), "{} er ikke en enum", std::any::type_name::<T>());
        found
    }

    /// Variantnavnet i `Debug`-teksten: `Conic(Focus { .. })` er `Conic`, med `inner` `Focus`.
    fn variant_of(debug: &str) -> &str {
        debug.split(|c: char| !c.is_alphanumeric() && c != '_').next().unwrap_or("")
    }

    /// Én definisjon av hver variant i `Definition`, `ConicDef` og `ShapeDef`, med objektene `o`.
    fn samples(o: &[ObjectId]) -> Vec<Definition> {
        use crate::{ConicDef as C, ShapeDef as S};
        use Definition as D;
        let (a, b, c, d, e, f) = (o[0], o[1], o[2], o[3], o[4], o[5]);
        let three = [a, b, c];
        let x = || Expr::int(3);
        let mut all = vec![
            D::FreePoint { x: 1.5, y: -2.0 },
            D::PointOnObject { object: a, param: 0.25 },
            D::PointOnImplicit { object: a, x: 0.5, y: 2.0 },
            D::Intersection { a, b, index: 1 },
            D::GraphIntersection { a, b, index: 0, from: -1.0, to: 2.0 },
            D::GraphIntersection {
                a,
                b,
                index: 0,
                from: search::WHOLE_LINE.0,
                to: search::WHOLE_LINE.1,
            },
            D::Midpoint { a, b },
            D::Center { object: a },
            D::PointAtDistance { from: a, length: x(), angle: 0.0 },
            D::LineThrough { a, b },
            D::Segment { a, b },
            D::Ray { start: a, through: b },
            D::Vector { from: a, to: b },
            D::Parallel { line: a, point: b },
            D::Perpendicular { line: a, point: b },
            D::PerpendicularBisector { a, b },
            D::SegmentBisector { segment: a },
            D::AngleBisector { a, vertex: b, c },
            D::LineBisector { a, b, index: 1 },
            D::CircleCenterPoint { center: a, through: b },
            D::CircleCenterRadius { center: a, radius: x() },
            D::CircleThreePoints { a, b, c },
            D::Polygon { points: vec![a, b, c, d] },
            D::RegularPolygon { a, b, n: 5 },
            D::PolygonVertex { polygon: a, index: 2 },
            D::Tangent { point: a, circle: b, index: 1 },
            D::Reflect { object: a, mirror: b },
            D::Rotate { object: a, center: b, angle: x() },
            D::Translate { object: a, vector: b },
            D::Dilate { object: a, center: b, factor: x() },
            D::Distance { a, b },
            D::Angle { a, vertex: b, c },
            D::Area { object: a },
            D::Slope { line: a },
            D::Root { object: a, index: 1, from: -1.0, to: 2.0 },
            D::Root { object: a, index: 0, from: search::WHOLE_LINE.0, to: search::WHOLE_LINE.1 },
            D::Extremum { object: a, turn: Turn::Extremum, index: 0, from: -1.0, to: 2.0 },
            D::Extremum { object: a, turn: Turn::Maximum, index: 1, from: -1.0, to: 2.0 },
            D::Extremum {
                object: a,
                turn: Turn::Minimum,
                index: 0,
                from: search::WHOLE_LINE.0,
                to: search::WHOLE_LINE.1,
            },
            D::Extremum { object: a, turn: Turn::Terrace, index: 0, from: -1.0, to: 2.0 },
            D::Extremum { object: a, turn: Turn::Inflection, index: 2, from: -1.0, to: 2.0 },
            D::YIntercept { object: a },
            D::Expression(Expr::int(7)),
            D::Locus { point: a, driver: b },
            // En kommando med et skrevet argument der det skal stå et objekt.
            D::Inline(InlineDef::new("Midpoint", vec![Expr::int(1), Expr::symbol("B")])),
        ];
        all.extend(
            [
                C::EllipsePoint { f1: a, f2: b, point: c },
                C::EllipseRadius { f1: a, f2: b, a: x() },
                C::HyperbolaPoint { f1: a, f2: b, point: c },
                C::HyperbolaRadius { f1: a, f2: b, a: x() },
                C::Parabola { focus: a, directrix: b },
                C::FivePoints { points: [a, b, c, d, e] },
                C::Focus { conic: a, index: 1 },
                C::Vertex { conic: a, index: 3 },
                C::Asymptote { conic: a, index: 1 },
                C::Directrix { conic: a, index: 1 },
                C::Axis { conic: a, index: 1 },
                C::Eccentricity { conic: a },
                C::Polar { point: a, conic: b },
            ]
            .map(D::Conic),
        );
        all.extend(
            [
                S::Centroid { points: three },
                S::CentroidPolygon { polygon: a },
                S::ArcMiddle { arc: a },
                S::Median { points: three },
                S::Circumcenter { points: three },
                S::Incenter { points: three },
                S::Incircle { points: three },
                S::Arc { points: three },
                S::Sector { points: three },
                S::ArcThrough { points: three },
                S::SectorThrough { points: three },
                S::Semicircle { points: [a, b] },
                S::Compass { points: [d, e, f] },
                S::CompassSegment { segment: a, center: b },
            ]
            .map(D::Shape),
        );
        all
    }

    /// Hver variant av `Definition` (og av `ConicDef` og `ShapeDef` inni) kommer tilbake som den
    /// var gjennom `parts` og `assemble`, og gjennom `encode` og `decode` slik den lagres. Et
    /// variantnavn som ikke stemmer mellom `parts` og `assemble` (eller mangler i `SHAPE_TAGS`),
    /// feller testen her i stedet for å gi en fil som ikke kan leses. `object_parents`, `expr` og
    /// `expr_mut` sier det samme som delene. Listen over varianter leses av serde, så en ny variant
    /// uten eksempel feller testen.
    #[test]
    fn every_definition_survives_its_tag_and_parts() {
        let mut construction = crate::Construction::new();
        let names = ["A", "B", "C", "D", "E", "F"];
        for (i, name) in names.iter().enumerate() {
            let point = construction.parse(&format!("{name} = ({i}, 1)")).unwrap();
            construction.input(point).unwrap();
        }
        let state = &construction.state;
        let ids: Vec<ObjectId> = names.iter().map(|n| state.by_name(n).unwrap().id).collect();
        let all = samples(&ids);

        // Hver variant har et eksempel.
        let debug: Vec<String> = all.iter().map(|d| format!("{d:?}")).collect();
        let outer: Vec<&str> = debug.iter().map(|d| variant_of(d)).collect();
        let inner = |wrapper: &str| -> Vec<&str> {
            debug
                .iter()
                .filter_map(|d| d.strip_prefix(wrapper)?.strip_prefix('('))
                .map(variant_of)
                .collect()
        };
        for (name, wanted, found) in [
            ("Definition", variants::<Definition>(), outer.clone()),
            ("ConicDef", variants::<crate::ConicDef>(), inner("Conic")),
            ("ShapeDef", variants::<crate::ShapeDef>(), inner("Shape")),
        ] {
            let missing: Vec<_> = wanted.iter().filter(|v| !found.contains(v)).collect();
            assert!(missing.is_empty(), "{name} uten eksempel i testen: {missing:?}");
        }

        for def in &all {
            let (tag, parts) = parts(def);
            let objects: Vec<ObjectId> = parts
                .iter()
                .filter_map(|p| match p {
                    Part::Object(id) => Some(*id),
                    _ => None,
                })
                .collect();
            let exprs: Vec<&Expr> = parts
                .iter()
                .filter_map(|p| match p {
                    Part::Expr(e) => Some(e),
                    _ => None,
                })
                .collect();
            assert_eq!(def.object_parents(), objects, "object_parents for {def:?}");
            let mut changed = def.clone();
            assert_eq!(changed.expr_mut().map(|e| e.clone()), def.expr().cloned(), "{def:?}");
            if let Definition::Inline(inline) = def {
                // Delene er argumentene som skrevet, og `assemble` gjelder ikke; det som lagres
                // (`encode`), må likevel gi samme definisjon tilbake gjennom `decode`.
                assert_eq!(def.expr(), Some(&inline.args));
                let (written, args) = encode(state, def).unwrap();
                assert_eq!(written, tag);
                assert_eq!(
                    decode(state, tag, &args).as_ref(),
                    Ok(def),
                    "encode og decode for {def:?}"
                );
                continue;
            }
            assert_eq!(def.expr(), exprs.first().copied(), "expr for {def:?}");
            assert_eq!(assemble(tag, parts).as_ref(), Some(def), "parts og assemble for {tag}");
            // Et uttrykk lagres som definisjonsteksten, ikke med variantnavn og argumenter.
            if tag == EXPRESSION {
                continue;
            }
            let (written, args) = encode(state, def).unwrap();
            assert_eq!(written, tag);
            assert_eq!(decode(state, tag, &args).as_ref(), Ok(def), "encode og decode for {tag}");
        }
    }
}
