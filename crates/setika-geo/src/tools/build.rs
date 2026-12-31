//! Det valgene blir til.

use setika_expr::Expr;
use setika_expr::commands::{self, CasOp, MeasureOp, Op, TextOp, VectorOp};
use setika_expr::msg;

use super::Tool;
use super::resolve::{Choice, Pick, curve_crossings};
use crate::command::{Kind as GraphKind, not_crossable, trim_solutions};
use crate::compute::{bind_point, project_on, total};
use crate::construction::literal;
use crate::picks::Picks;
use crate::{
    Construction, Definition, GeoError, ObjectId, ObjectKind, Point2, ShapeDef, SliderSpec,
};

/// Opprett det `tool` lager av valgene. `at` er der det siste klikket var.
pub(super) fn build(
    c: &mut Construction,
    tool: Tool,
    picks: &Picks<Pick>,
    value: Option<&Expr>,
    at: Point2,
) -> Result<Vec<ObjectId>, GeoError> {
    use Definition as D;
    use Tool as T;

    // En tekst på et nytt sted lager ikke noe punkt.
    if tool == T::Text {
        return text(c, picks.first(), value);
    }

    let mut created = Vec::new();
    let ids = picks.create(c, &mut created)?;
    let kinds: Vec<ObjectKind> = picks.iter().map(|p| p.kind).collect();
    let required = || value.cloned().ok_or(GeoError::InvalidDefinition(msg!("tool.needsValue")));
    // Verktøy der rekkefølgen på punkt og annet objekt er valgfri.
    let point_last = |ids: &[ObjectId]| {
        if kinds.first() == Some(&ObjectKind::Point) { (ids[1], ids[0]) } else { (ids[0], ids[1]) }
    };

    let definitions: Vec<Definition> = match (tool, ids.as_slice()) {
        (T::Point | T::Move, _) => Vec::new(),
        (T::Slider, _) => {
            created.push(slider(c, value, at)?);
            Vec::new()
        }
        (T::PointOnObject, [carrier]) => vec![point_on(c, *carrier, at)?],
        (T::Intersect, [a, b]) => intersection_points(c, [*a, *b], &kinds)?,
        (T::Midpoint, [object]) => vec![D::Center { object: *object }],
        (T::Midpoint, [a, b]) => vec![D::Midpoint { a: *a, b: *b }],
        (T::Line, [a, b]) => vec![D::LineThrough { a: *a, b: *b }],
        (T::Segment, [a, b]) => vec![D::Segment { a: *a, b: *b }],
        (T::SegmentFixedLength, [from]) => {
            let length = required()?;
            let end = c.add(D::PointAtDistance { from: *from, length, angle: 0.0 })?;
            created.push(end);
            vec![D::Segment { a: *from, b: end }]
        }
        (T::Ray, [a, b]) => vec![D::Ray { start: *a, through: *b }],
        (T::Vector, [a, b]) => vec![D::Vector { from: *a, to: *b }],
        (T::Parallel, [_, _]) => {
            let (line, point) = point_last(&ids);
            vec![D::Parallel { line, point }]
        }
        (T::Perpendicular, [_, _]) => {
            let (line, point) = point_last(&ids);
            vec![D::Perpendicular { line, point }]
        }
        (T::PerpBisector, [segment]) => vec![D::SegmentBisector { segment: *segment }],
        (T::PerpBisector, [a, b]) => vec![D::PerpendicularBisector { a: *a, b: *b }],
        (T::AngleBisector, [a, v, b]) => vec![D::AngleBisector { a: *a, vertex: *v, c: *b }],
        (T::AngleBisector, [a, b]) => {
            (0..2).map(|index| D::LineBisector { a: *a, b: *b, index }).collect()
        }
        // D344: fra Graf gir ett klikk på grafen et punkt der og tangenten i punktet.
        (T::GraphTangent, [graph]) => {
            let point = point_on(c, *graph, at)?;
            let point = c.add(point)?;
            created.push(point);
            created.extend(graph_tangent(c, point, *graph)?);
            return Ok(created);
        }
        // D344: vektorverktøyene skriver kommandoen eleven ville skrevet, så raden og verktøyet
        // gir det samme.
        (T::UnitVector, [u]) => return command(c, created, Op::Vector(VectorOp::Unit), &[*u]),
        (T::Projection, [u, onto]) => {
            return command(c, created, Op::Vector(VectorOp::Projection), &[*u, *onto]);
        }
        (T::PointVector, [object]) => {
            let point = c.get(*object).is_some_and(|o| o.kind == ObjectKind::Point);
            let op = if point { VectorOp::Position } else { VectorOp::Point };
            return command(c, created, Op::Vector(op), &[*object]);
        }
        (T::Tangents | T::GraphTangent, [_, _]) => {
            let (circle, point) = point_last(&ids);
            if c.get(circle).is_some_and(|o| o.kind.may_be_graph()) {
                created.extend(graph_tangent(c, point, circle)?);
                return Ok(created);
            }
            // Fra et punkt på et kjeglesnitt går det bare én tangent.
            let count = crate::conic::tangent_count(&c.state, point, circle);
            (0..count).map(|index| D::Tangent { point, circle, index }).collect()
        }
        (T::Ellipse, [f1, f2, p]) => {
            vec![D::Conic(crate::ConicDef::EllipsePoint { f1: *f1, f2: *f2, point: *p })]
        }
        (T::Hyperbola, [f1, f2, p]) => {
            vec![D::Conic(crate::ConicDef::HyperbolaPoint { f1: *f1, f2: *f2, point: *p })]
        }
        (T::Parabola, [_, _]) => {
            let (directrix, focus) = point_last(&ids);
            vec![D::Conic(crate::ConicDef::Parabola { focus, directrix })]
        }
        (T::ConicFivePoints, ids) => {
            let points =
                ids.try_into().map_err(|_| GeoError::InvalidDefinition(msg!("tool.needsPicks")))?;
            vec![D::Conic(crate::ConicDef::FivePoints { points })]
        }
        (T::Locus, [point, driver]) => vec![D::Locus { point: *point, driver: *driver }],
        (T::Centroid, [polygon]) => {
            vec![D::Shape(ShapeDef::CentroidPolygon { polygon: *polygon })]
        }
        (T::Centroid, [a, b, p]) => {
            vec![D::Shape(ShapeDef::Centroid { points: [*a, *b, *p] })]
        }
        (T::Median, [a, b, p]) => vec![D::Shape(ShapeDef::Median { points: [*a, *b, *p] })],
        (T::Circumcenter, [a, b, p]) => {
            vec![D::Shape(ShapeDef::Circumcenter { points: [*a, *b, *p] })]
        }
        (T::Incenter, [a, b, p]) => {
            vec![D::Shape(ShapeDef::Incenter { points: [*a, *b, *p] })]
        }
        (T::Incircle, [a, b, p]) => {
            vec![D::Shape(ShapeDef::Incircle { points: [*a, *b, *p] })]
        }
        (T::Arc, [a, b, p]) => vec![D::Shape(ShapeDef::Arc { points: [*a, *b, *p] })],
        (T::Sector, [a, b, p]) => vec![D::Shape(ShapeDef::Sector { points: [*a, *b, *p] })],
        (T::ArcThrough, [a, b, p]) => {
            vec![D::Shape(ShapeDef::ArcThrough { points: [*a, *b, *p] })]
        }
        (T::SectorThrough, [a, b, p]) => {
            vec![D::Shape(ShapeDef::SectorThrough { points: [*a, *b, *p] })]
        }
        (T::Semicircle, [a, b]) => {
            vec![D::Shape(ShapeDef::Semicircle { points: [*a, *b] })]
        }
        (T::Compass, [segment, center]) => {
            vec![D::Shape(ShapeDef::CompassSegment { segment: *segment, center: *center })]
        }
        (T::Compass, [a, b, m]) => {
            vec![D::Shape(ShapeDef::Compass { points: [*a, *b, *m] })]
        }
        // Sidene og hjørnene lages som for en skrevet mangekant (`add_with_companions`).
        (T::Polygon, _) => vec![D::Polygon { points: ids.clone() }],
        (T::RegularPolygon, [a, b]) => {
            vec![D::RegularPolygon { a: *a, b: *b, n: corner_count(c, &required()?)? }]
        }
        (T::CircleCenterPoint, [center, through]) => {
            vec![D::CircleCenterPoint { center: *center, through: *through }]
        }
        (T::CircleCenterRadius, [center]) => {
            vec![D::CircleCenterRadius { center: *center, radius: required()? }]
        }
        (T::Circle3Points, [a, b, p]) => vec![D::CircleThreePoints { a: *a, b: *b, c: *p }],
        (T::Angle, [a, v, b]) => vec![D::Angle { a: *a, vertex: *v, c: *b }],
        (T::Angle, [a, b]) => {
            created.extend(lines_angle(c, *a, *b)?);
            Vec::new()
        }
        (T::Distance, [a, b]) => vec![D::Distance { a: *a, b: *b }],
        (T::Area, [object]) => vec![D::Area { object: *object }],
        (T::Slope, [line]) => vec![D::Slope { line: *line }],
        (T::Reflect, [object, mirror]) => {
            vec![D::Reflect { object: *object, mirror: *mirror }]
        }
        (T::Rotate, [object, center]) => {
            vec![D::Rotate { object: *object, center: *center, angle: required()? }]
        }
        (T::Translate, [object, vector]) => {
            vec![D::Translate { object: *object, vector: *vector }]
        }
        (T::Dilate, [object, center]) => {
            vec![D::Dilate { object: *object, center: *center, factor: required()? }]
        }
        _ => return Err(GeoError::InvalidDefinition(msg!("tool.needsPicks"))),
    };
    for definition in definitions {
        created.extend(c.add_with_companions(None, definition)?);
    }
    Ok(created)
}

/// Punktet på `carrier` nærmest `at`. En implisitt kurve som ikke bærer et punkt, binder det
/// (`bind_point`); en graf uten verdi ved klikket gir ingen `x` å binde punktet til.
fn point_on(c: &Construction, carrier: ObjectId, at: Point2) -> Result<Definition, GeoError> {
    let none = || GeoError::InvalidDefinition(msg!("geo.noValueDefined"));
    let object = c.get(carrier).ok_or(GeoError::UnknownObject(carrier))?;
    if object.kind == ObjectKind::Equation && !crate::graph::carries(object) {
        return bind_point(&c.state, carrier, at).ok_or_else(none);
    }
    let projected = project_on(&c.state, carrier, at);
    let param = if object.kind.may_be_graph() {
        projected.ok_or_else(none)?
    } else {
        projected.unwrap_or(0.0)
    };
    Ok(Definition::PointOnObject { object: carrier, param })
}

/// Tangenten til grafen `graph` i punktet `point`: kommandoen `Tangent(punkt, graf)`, så linjen
/// følger både punktet og funksjonen. Ligger punktet utenfor grafen, blir hver tangent gjennom det
/// en egen linje (`Tangent(punkt, graf, n)`, E21 (3)).
fn graph_tangent(
    c: &mut Construction,
    point: ObjectId,
    graph: ObjectId,
) -> Result<Vec<ObjectId>, GeoError> {
    let name = |id: ObjectId| c.get(id).map(|o| Expr::symbol(o.name.clone()));
    let args = vec![
        name(point).ok_or(GeoError::UnknownObject(point))?,
        name(graph).ok_or(GeoError::UnknownObject(graph))?,
    ];
    c.input(Expr::call(commands::norwegian(Op::Cas(CasOp::Tangent)), args))
}

/// Kommandoen `op` med objektene som argumenter, lagt til det `created` alt har.
fn command(
    c: &mut Construction,
    mut created: Vec<ObjectId>,
    op: Op,
    objects: &[ObjectId],
) -> Result<Vec<ObjectId>, GeoError> {
    let args = objects
        .iter()
        .map(|id| {
            c.get(*id).map(|o| Expr::symbol(o.name.clone())).ok_or(GeoError::UnknownObject(*id))
        })
        .collect::<Result<Vec<_>, _>>()?;
    created.extend(c.input(Expr::call(commands::norwegian(op), args))?);
    Ok(created)
}

/// Vinkelen mellom to linjer: kommandoen `Vinkel(l, m)`, slik eleven ville skrevet den, så
/// verktøyet og raden gir det samme (E34 (2)).
fn lines_angle(c: &mut Construction, a: ObjectId, b: ObjectId) -> Result<Vec<ObjectId>, GeoError> {
    let name = |id: ObjectId| c.get(id).map(|o| Expr::symbol(o.name.clone()));
    let args = vec![
        name(a).ok_or(GeoError::UnknownObject(a))?,
        name(b).ok_or(GeoError::UnknownObject(b))?,
    ];
    c.input(Expr::call(commands::norwegian(Op::Measure(MeasureOp::Angle)), args))
}

/// En glider på stedet, med verdien som startverdi.
fn slider(c: &mut Construction, value: Option<&Expr>, at: Point2) -> Result<ObjectId, GeoError> {
    let initial = match value {
        Some(e) => c.eval(e)?,
        None => 1.0,
    };
    let spec = SliderSpec { position: Some(at), ..SliderSpec::default() };
    c.add_slider(None, initial, spec)
}

/// Skjæringspunktene mellom to objekter, som `A := Skjæring(a, b)` for hånd. Rette kurver og
/// sirkler gir alle punktene som kan finnes; med kjeglesnitt og grafer lages bare de som finnes,
/// også utenfor utsnittet.
fn intersection_points(
    c: &Construction,
    [a, b]: [ObjectId; 2],
    kinds: &[ObjectKind],
) -> Result<Vec<Definition>, GeoError> {
    let found: Vec<Definition> = if !kinds.iter().all(|k| k.is_intersectable()) {
        if let Some(error) = not_crossable(&c.state, [a, b]) {
            return Err(error);
        }
        c.graph_solutions(GraphKind::Intersections, &[a, b]).map_err(GeoError::of_crossing)?
    } else if kinds.contains(&ObjectKind::Conic) {
        curve_crossings(c, a, b).into_iter().map(|(definition, _)| definition).collect()
    } else {
        let (first, second) = (c.get(a), c.get(b));
        let count = first.zip(second).map_or(0, |(f, s)| total(&f.value, f.kind, &s.value, s.kind));
        let mut found: Vec<_> =
            (0..count).map(|index| Definition::Intersection { a, b, index }).collect();
        // Raden `A := Skjæring(a, b)` har løsningene i den samme rekkefølgen.
        trim_solutions(&c.state, &mut found)?;
        return Ok(found);
    };
    if found.is_empty() {
        return Err(GeoError::InvalidDefinition(msg!("row.noCrossing")));
    }
    Ok(found)
}

/// Mangekanten og sidene som ikke er tegnet fra før.
fn corner_count(c: &Construction, value: &Expr) -> Result<u32, GeoError> {
    let n = c.eval(value)?;
    if n.fract() != 0.0 || !(3.0..=360.0).contains(&n) {
        return Err(GeoError::InvalidDefinition(msg!("tool.cornerCount")));
    }
    Ok(n as u32)
}

/// Teksten i punktet som er valgt, eller på stedet det ble klikket.
fn text(
    c: &mut Construction,
    pick: Option<&Pick>,
    value: Option<&Expr>,
) -> Result<Vec<ObjectId>, GeoError> {
    let missing = GeoError::InvalidDefinition(msg!("tool.needsValue"));
    let (Some(pick), Some(text @ Expr::Text(written))) = (pick, value) else {
        return Err(missing);
    };
    if written.trim().is_empty() {
        return Err(GeoError::InvalidDefinition(msg!("tool.emptyText")));
    }
    let at = match &pick.choice {
        Choice::Existing(id) => {
            Expr::symbol(c.get(*id).ok_or(GeoError::UnknownObject(*id))?.name.clone())
        }
        Choice::New(_) => {
            let round = |v: f64| (v * 100.0).round() / 100.0;
            Expr::Tuple(vec![literal(round(pick.position.x))?, literal(round(pick.position.y))?])
        }
    };
    c.input(Expr::call(commands::norwegian(Op::Text(TextOp::Plain)), vec![text.clone(), at]))
}
