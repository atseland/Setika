//! En graf som bærer punkter: parameteren er `x`, og punktet er `(x, f(x))`.

use super::source::{Graph, graph, graph_of, within_domain};
use crate::ObjectId;
use crate::construction::{GeoObject, State};
use crate::expression::GeoEnv;
use crate::geom::Point2;
use setika_expr::pieces;

/// Hvor langt innenfor en åpen ende punktet legges, så det ikke havner på selve enden der grafen
/// ikke har noen verdi. Relativt til størrelsen på `x`.
const INSIDE: f64 = 1e-9;

/// Er objektet en funksjon eller en likning som kan leses som en graf `y = f(x)`? Linjer er egne
/// bærere og regnes ikke med her.
pub(crate) fn carries(object: &GeoObject) -> bool {
    object.kind.may_be_graph() && graph_of(object).is_some()
}

/// Punktet på grafen ved `x`, når grafen har en verdi der. Ligger `x` utenfor definisjonsmengden
/// (den har krympet forbi punktet), står punktet i nærmeste ende når den er med, som når det dras
/// dit; `x` beholdes, så punktet går tilbake når mengden blir stor nok igjen (E21 (4)). En åpen ende
/// har ingen verdi, og da har ikke punktet det heller: rekken `Sum(x^k; k, 0, ∞)` divergerer i 1 og
/// -1, og `PunktPå(f, 2)` var ellers et punkt ved asymptoten (#247).
pub(crate) fn point_at(state: &State, id: ObjectId, x: f64) -> Option<Point2> {
    let g = graph(state, id).filter(|_| carries_id(state, id))?;
    // Ett punkt, ikke en kurve: `1/(1/x)` har ingen verdi i 0.
    let env = GeoEnv::strict(state);
    let (x, ..) = nearest(&g, &env, x)?;
    let p = Point2::new(x, g.at(&env, x));
    p.is_finite().then_some(p)
}

fn carries_id(state: &State, id: ObjectId) -> bool {
    state.objects.get(&id).is_some_and(|o| carries(o))
}

/// `x` for punktet på grafen som `target` peker på: loddrett projeksjon, så `x` styrer og
/// pekeren kan stå langt fra grafen. Utenfor definisjonsmengden går punktet til nærmeste ende;
/// der grafen ikke har noen verdi (uten at funksjonen har oppgitt en definisjonsmengde), er det
/// ingen projeksjon, og punktet blir stående. Det gjør det også ved en åpen ende grafen vokser uten
/// grense mot.
pub(crate) fn project(state: &State, id: ObjectId, target: Point2) -> Option<f64> {
    let g = graph(state, id).filter(|_| carries_id(state, id))?;
    let env = GeoEnv::strict(state);
    let x = target.x;
    if !x.is_finite() {
        return None;
    }
    let (at, from, to) = nearest(&g, &env, x)?;
    if g.at(&env, at).is_finite() {
        return Some(at);
    }
    // Bare en åpen ende av definisjonsmengden legges like innenfor; ellers (en pol som `1/x` i 0)
    // har grafen ingen verdi, og punktet blir stående.
    let nudge = INSIDE * at.abs().max(1.0);
    let inside = if at <= from {
        at + nudge
    } else if at >= to {
        at - nudge
    } else {
        return None;
    };
    // Vokser grafen uten grense mot den åpne enden (`1/(1 - x)` mot 1), er det ikke noe punkt der:
    // de siste skrittene mot enden endrer verdien like mye som de forrige.
    let step = |factor: f64| g.at(&env, at + (inside - at) * factor);
    let (near, nearer) = ((step(1e6) - step(1e3)).abs(), (step(1e3) - step(1.0)).abs());
    let unbounded = nearer > 1e-6 * step(1.0).abs().max(1.0) && nearer >= 0.9 * near;
    ((from..=to).contains(&inside) && !unbounded)
        .then_some(inside)
        .filter(|x| g.at(&env, *x).is_finite())
}

/// Den lovlige `x` nærmest `x`, og intervallet den ligger i.
fn nearest(g: &Graph<'_>, env: &GeoEnv<'_>, x: f64) -> Option<(f64, f64, f64)> {
    let mut best: Option<(f64, f64, f64)> = None;
    for (from, to) in allowed(g, env) {
        let at = x.clamp(from, to);
        if best.is_none_or(|(b, ..)| (at - x).abs() < (b - x).abs()) {
            best = Some((at, from, to));
        }
    }
    best
}

/// Fra minste til største `x` et punkt på grafen `id` kan ha: endene av definisjonsmengden, uendelig
/// der den er åpen. `None` når objektet ikke er en graf som bærer punkter.
pub(crate) fn span(state: &State, id: ObjectId) -> Option<(f64, f64)> {
    let g = graph(state, id).filter(|_| carries_id(state, id))?;
    let spans = allowed(&g, &GeoEnv::new(state));
    let from = spans.iter().map(|s| s.0).fold(f64::INFINITY, f64::min);
    let to = spans.iter().map(|s| s.1).fold(f64::NEG_INFINITY, f64::max);
    (from <= to).then_some((from, to))
}

/// Intervallene `x` kan ha: definisjonsmengden, eller hele tallinja uten en.
fn allowed(g: &Graph<'_>, env: &GeoEnv<'_>) -> Vec<(f64, f64)> {
    match g {
        Graph::Body { .. } => {
            within_domain(g, env, f64::NEG_INFINITY, f64::INFINITY).into_iter().collect()
        }
        Graph::Piecewise { var, pieces } => {
            let spans: Vec<(f64, f64)> = pieces
                .iter()
                .filter_map(|piece| pieces::span(piece, var, env))
                .filter(|span| !span.is_empty())
                .map(|span| (span.from, span.to))
                .collect();
            // Biter som ikke kan leses som intervaller, begrenser ingenting.
            if spans.len() == pieces.len() {
                spans
            } else {
                vec![(f64::NEG_INFINITY, f64::INFINITY)]
            }
        }
        Graph::Straight { .. } => vec![(f64::NEG_INFINITY, f64::INFINITY)],
    }
}
