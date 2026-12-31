//! Grafegenskapene (`GraphFeatures`, `Turning`), skjæring mellom grafer og når motoren trengs.

use super::answer::{Answer, shared};
use super::intersect::find_intersections;
use super::roots::{extrema, roots};
use super::source::{Graph, graph, is_implicit};
use crate::construction::State;
use crate::expression::GeoEnv;
use crate::geom::Point2;
use crate::search;
use crate::{Definition, ObjectId};
use setika_cas::PointKind;
use setika_expr::{BinaryOp, Expr};

/// Et topp- eller bunnpunkt.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Turning {
    pub at: Point2,
    pub maximum: bool,
}

/// Det motoren vet om grafen over hele tallinja, til beskrivelser og skjermleser.
#[derive(Debug, Clone, PartialEq)]
pub struct GraphFeatures {
    /// Nullpunktenes `x`, stigende.
    pub zeros: Vec<f64>,
    pub turning: Vec<Turning>,
    /// Det numeriske søket etter nullpunkter så alle løsningene.
    pub zeros_complete: bool,
    /// Det samme for topp- og bunnpunktene.
    pub turning_complete: bool,
    /// Noe er funnet numerisk.
    pub approximate: bool,
}

/// Nullpunkter og topp- og bunnpunkter for en graf; `None` når objektet ikke er en funksjon.
pub(crate) fn features(
    state: &State,
    id: ObjectId,
    view: Option<(f64, f64)>,
) -> Option<GraphFeatures> {
    // Skjermleseren beskriver utsnittet den får, ikke det som sist ble satt på konstruksjonen.
    let scratch;
    let state = if state.view == view {
        state
    } else {
        let mut copy = state.draft();
        copy.view = view;
        scratch = copy;
        &scratch
    };
    graph(state, id)?;
    let (from, to) = search::WHOLE_LINE;
    let zeros = roots(state, id, from, to);
    let turning = extrema(state, id, from, to);
    Some(GraphFeatures {
        zeros: zeros.points.iter().map(|p| p.x).collect(),
        turning: turning
            .points
            .iter()
            .zip(&turning.kinds)
            .filter_map(|(at, kind)| {
                Some(Turning { at: *at, maximum: matches!((*kind)?, PointKind::Maximum) })
            })
            .collect(),
        zeros_complete: !zeros.incomplete,
        turning_complete: !turning.incomplete,
        approximate: zeros.approximate || turning.approximate,
    })
}

/// Skjæringen med y-aksen.
pub(crate) fn y_intercept(state: &State, id: ObjectId) -> Option<Point2> {
    let y = graph(state, id)?.at(&GeoEnv::new(state), 0.0);
    y.is_finite().then(|| Point2::new(0.0, y))
}

/// Skjæringspunktene mellom grafen `a` og `b` (graf, rett kurve eller sirkel) i `[from, to]`,
/// sortert etter `x`.
pub(crate) fn intersections(
    state: &State,
    a: ObjectId,
    b: ObjectId,
    from: f64,
    to: f64,
) -> Vec<Point2> {
    intersection_answer(state, a, b, from, to).points
}

pub(crate) fn intersection_answer(
    state: &State,
    a: ObjectId,
    b: ObjectId,
    from: f64,
    to: f64,
) -> Answer {
    // Søket følger grafen, ikke linjen, så rekkefølgen i kallet ikke betyr noe (#277). En loddrett
    // linje har heller ingen `y` for hver `x`. Det avgjøres av verdiene nå, for en linje kan bli
    // loddrett når den dras.
    let straight = |id| state.objects.get(&id).is_some_and(|o| o.value.as_linear().is_some());
    let follows = |id| graph(state, id).is_some();
    let (a, b) = match follows(b) && (!follows(a) || straight(a) && !straight(b)) {
        true => (b, a),
        false => (a, b),
    };
    shared(&state.notes, (2, a, Some(b), from.to_bits(), to.to_bits()), || {
        find_intersections(state, a, b, from, to)
    })
}

/// `slope·x + intercept`.
pub(super) fn straight(slope: f64, intercept: f64) -> Option<Expr> {
    let number = |v| crate::construction::literal(v).ok();
    let term = Expr::binary(BinaryOp::Mul, number(slope)?, Expr::symbol("x"));
    Some(Expr::binary(BinaryOp::Add, term, number(intercept)?))
}

/// Er definisjonen et søk over hele tallinja på en graf? Da spørres den symbolske motoren hver
/// gang verdiene endres.
pub(crate) fn needs_engine(state: &State, def: &Definition) -> bool {
    let costly = |id: ObjectId| {
        matches!(graph(state, id), Some(Graph::Body { .. } | Graph::Piecewise { .. }))
    };
    match *def {
        Definition::Root { object, from, to, .. }
        | Definition::Extremum { object, from, to, .. } => {
            search::is_whole(from, to) && costly(object)
        }
        Definition::GraphIntersection { a, b, from, to, .. } => {
            let implicit = |id| state.objects.get(&id).is_some_and(|o| is_implicit(o));
            search::is_whole(from, to) && (costly(a) || costly(b) || implicit(b))
        }
        _ => false,
    }
}

/// Leter definisjonen i utsnittet av grafen når den ikke kan svare for hele tallinja? Det er
/// søk uten valgt intervall, også de skrevet med argumenter rett inn.
pub(crate) fn uses_view(def: &Definition) -> bool {
    match def {
        Definition::Root { from, to, .. }
        | Definition::Extremum { from, to, .. }
        | Definition::GraphIntersection { from, to, .. } => search::is_whole(*from, *to),
        Definition::Inline(d) => d.searches_interval() && d.interval_arguments() == 0,
        _ => false,
    }
}

/// Intervallet det er søkt numerisk i, når en definisjon uten valgt intervall bare kunne søkes
/// numerisk.
pub(crate) fn limited_search(state: &State, def: &Definition) -> Option<(f64, f64)> {
    let (from, to) = search::WHOLE_LINE;
    match *def {
        Definition::Root { object, from: f, to: t, .. } if search::is_whole(f, t) => {
            roots(state, object, from, to).searched
        }
        Definition::Extremum { object, turn, from: f, to: t, .. } if search::is_whole(f, t) => {
            super::roots::turning(state, object, turn, from, to).searched
        }
        Definition::GraphIntersection { a, b, from: f, to: t, .. } if search::is_whole(f, t) => {
            intersection_answer(state, a, b, from, to).searched
        }
        _ => None,
    }
}
