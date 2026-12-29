//! Hva et klikk traff: et objekt som finnes, eller et punkt som skal lages.

use super::Click;
use super::slots::Slot;
use crate::compute::{bind_point, intersect, point_on, total};
use crate::graph;
use crate::picks::Picked;
use crate::{Construction, Definition, GeoError, GeoObject, ObjectId, ObjectKind, Point2};

/// Flest skjæringspunkter mellom to grafer ett verktøyvalg lager.
const MAX_CROSSINGS: usize = 50;

#[derive(Debug, Clone, PartialEq)]
pub enum Choice {
    Existing(ObjectId),
    /// Et punkt som opprettes når verktøyet fullføres.
    New(Definition),
}

#[derive(Debug, Clone, PartialEq)]
pub struct Pick {
    pub(crate) choice: Choice,
    pub(crate) kind: ObjectKind,
    pub(crate) position: Point2,
}

impl Picked for Pick {
    fn existing(&self) -> Option<ObjectId> {
        match self.choice {
            Choice::Existing(id) => Some(id),
            Choice::New(_) => None,
        }
    }

    fn alive(&self, c: &Construction) -> bool {
        match &self.choice {
            Choice::Existing(id) => c.get(*id).is_some(),
            Choice::New(def) => def.object_parents().iter().all(|id| c.get(*id).is_some()),
        }
    }

    fn create(&self, c: &mut Construction) -> Result<ObjectId, GeoError> {
        match &self.choice {
            Choice::Existing(id) => Ok(*id),
            Choice::New(def) => c.add(def.clone()),
        }
    }

    fn distance(&self, other: &Self) -> f64 {
        self.position.distance(other.position)
    }
}

/// Kan et nytt punkt bindes til objektet? En likning som ikke er en graf (`x^3 + y^3 = 3x y`)
/// bærer punktet som en implisitt kurve (E21 (2)).
fn carries_points(o: &GeoObject) -> bool {
    o.kind.is_path()
        && (!o.kind.may_be_graph() || graph::carries(o) || o.kind == ObjectKind::Equation)
}

/// Kan objektet skjæres med et annet?
pub(super) fn can_intersect(k: ObjectKind) -> bool {
    k.is_intersectable() || k.may_be_graph()
}

/// Et nytt punkt på stedet: på kurven `on` hvis oppgitt, ellers fritt.
fn new_point(c: &Construction, on: Option<ObjectId>, at: Point2) -> Pick {
    let definition = on
        .and_then(|id| bind_point(&c.state, id, at))
        .unwrap_or(Definition::FreePoint { x: at.x, y: at.y });
    Pick { choice: Choice::New(definition), kind: ObjectKind::Point, position: at }
}

fn existing(c: &Construction, id: ObjectId, at: Point2) -> Option<Pick> {
    let object = c.get(id)?;
    let position = object.value.as_point().unwrap_or(at);
    Some(Pick { choice: Choice::Existing(id), kind: object.kind, position })
}

/// Tolk et klikk med oppgitt mål.
pub(crate) fn resolve_click(c: &Construction, slot: Slot, click: Click) -> Option<Pick> {
    let target = click.target.and_then(|id| c.get(id));
    let wanted = |o: &GeoObject| match slot {
        Slot::Point => o.kind == ObjectKind::Point,
        Slot::Object(f) => f(o.kind),
        Slot::ObjectOrPoint(f) => o.kind == ObjectKind::Point || f(o.kind),
        Slot::Carrier => carries_points(o),
    };
    match (target, slot) {
        (Some(o), _) if wanted(o) => existing(c, o.id, click.position),
        (_, Slot::Object(_) | Slot::Carrier) => None,
        (o, _) => {
            let carrier = o.filter(|o| carries_points(o)).map(|o| o.id);
            Some(new_point(c, carrier, click.position))
        }
    }
}

/// Skjæringspunktene mellom to rette kurver, sirkler eller kjeglesnitt, med punktet hver gir.
pub(super) fn curve_crossings(
    c: &Construction,
    a: ObjectId,
    b: ObjectId,
) -> Vec<(Definition, Point2)> {
    let (Some(first), Some(second)) = (c.get(a), c.get(b)) else { return Vec::new() };
    (0..total(&first.value, first.kind, &second.value, second.kind))
        .filter_map(|index| {
            let p = intersect(&first.value, &second.value, index)?;
            Some((Definition::Intersection { a, b, index }, p))
        })
        .collect()
}

/// Definisjonene av skjæringspunktene mellom to objekter, med punktet hver gir. Grafer søkes i
/// `view`.
fn intersections_between(
    c: &Construction,
    a: ObjectId,
    b: ObjectId,
    view: (f64, f64),
) -> Vec<(Definition, Point2)> {
    let (Some(first), Some(second)) = (c.get(a), c.get(b)) else { return Vec::new() };
    if first.kind.is_intersectable() && second.kind.is_intersectable() {
        return curve_crossings(c, a, b);
    }
    // Grafen må stå først.
    let (a, b) = if first.kind.may_be_graph() { (a, b) } else { (b, a) };
    if !c.get(a).is_some_and(graph::is_graph) {
        return Vec::new();
    }
    let (from, to) = view;
    graph::intersections(&c.state, a, b, from, to)
        .into_iter()
        .take(MAX_CROSSINGS)
        .enumerate()
        .map(|(index, p)| (Definition::GraphIntersection { a, b, index, from, to }, p))
        .collect()
}

/// To kurver blant treffene som skjærer hverandre ved `at`, som definisjon av skjæringspunktet.
pub(super) fn intersection_near(
    c: &Construction,
    hits: &[ObjectId],
    at: Point2,
    tolerance: f64,
    view: (f64, f64),
) -> Option<(Definition, Point2)> {
    let curves: Vec<_> = hits
        .iter()
        .filter_map(|id| c.get(*id))
        .filter(|o| can_intersect(o.kind))
        .map(|o| o.id)
        .collect();
    let mut best: Option<(f64, Definition, Point2)> = None;
    for (i, a) in curves.iter().enumerate() {
        for b in &curves[i + 1..] {
            for (definition, p) in intersections_between(c, *a, *b, view) {
                let d = p.distance(at);
                if d <= tolerance && best.as_ref().is_none_or(|(bd, ..)| d < *bd) {
                    best = Some((d, definition, p));
                }
            }
        }
    }
    best.map(|(_, def, p)| (def, p))
}

/// Tolk et klikk i verdenskoordinater ved hjelp av treffsøk.
pub(crate) fn resolve_world(
    c: &Construction,
    slot: Slot,
    at: Point2,
    tolerance: f64,
    view: (f64, f64),
) -> Option<Pick> {
    let hits = c.hit_test(at.x, at.y, tolerance);
    let first_matching =
        |f: &dyn Fn(&GeoObject) -> bool| hits.iter().copied().find(|id| c.get(*id).is_some_and(f));
    if let Slot::Object(f) = slot {
        return existing(c, first_matching(&|o| f(o.kind))?, at);
    }
    if let Slot::Carrier = slot {
        return existing(c, first_matching(&carries_points)?, at);
    }
    if let Some(p) = first_matching(&|o| o.kind == ObjectKind::Point) {
        return existing(c, p, at);
    }
    if let Slot::ObjectOrPoint(f) = slot
        && let Some(id) = first_matching(&|o| f(o.kind))
    {
        return existing(c, id, at);
    }
    // Bare treff på selve streken binder et nytt punkt; inne i en mangekant blir det fritt.
    let on_stroke: Vec<ObjectId> = hits
        .iter()
        .copied()
        .filter(|id| c.distance_to(*id, at, tolerance).is_some_and(|d| d <= tolerance))
        .collect();
    if let Some((definition, position)) = intersection_near(c, &on_stroke, at, tolerance, view) {
        return Some(Pick { choice: Choice::New(definition), kind: ObjectKind::Point, position });
    }
    let carrier = on_stroke.into_iter().find(|id| c.get(*id).is_some_and(carries_points));
    // Et klikk treffer grafen der den er nærmest; punktet lages der, ikke ved pekerens `x`.
    let anchor = carrier
        .and_then(|id| graph::nearest_x(&c.state, id, at, tolerance))
        .map_or(at, |x| Point2::new(x, at.y));
    let mut pick = new_point(c, carrier, anchor);
    match &pick.choice {
        Choice::New(Definition::PointOnObject { object, param }) => {
            if let Some(p) = point_on(&c.state, *object, *param) {
                pick.position = p;
            }
        }
        Choice::New(Definition::PointOnImplicit { x, y, .. }) => {
            pick.position = Point2::new(*x, *y);
        }
        _ => {}
    }
    Some(pick)
}
