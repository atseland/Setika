//! Punktene en figur må ha med for å vise grafene riktig (A3): nullpunkter, topp- og bunnpunkter,
//! skjæringen med y-aksen, skjæringer mellom grafene og endene av definisjonsmengden. Rammen
//! legges rundt dem i `skolecas-api`; her finnes bare det som krever kunnskap om grafene.

use super::features::{features, intersection_answer, y_intercept};
use super::source::{bounds_of, graph, is_graph, piecewise, value_of, within_domain};
use crate::construction::State;
use crate::expression::GeoEnv;
use crate::geom::Point2;
use crate::search::WHOLE_LINE;
use crate::{Construction, ObjectId};
use skolecas_expr::pieces::{self, Span};

/// Flest grafer som sjekkes mot hverandre; rammen skal være rask også med mange funksjoner.
const MAX_PAIRED: usize = 8;
/// Antall prøver langs en graf som ikke har noen særpunkter.
const SAMPLES: u32 = 48;

/// Punktene en ramme om grafene må romme.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct GraphFrame {
    /// Topp- og bunnpunkter, skjæringer mellom grafene, endene av definisjonsmengden og
    /// utvalget på en graf uten særpunkter: det som alltid skal med.
    pub key: Vec<Point2>,
    /// Nullpunkter og skjæringen med y-aksen. De tas med så lenge de ikke drar rammen langt ut
    /// over det som ellers må med (`(x − 50)² + 7` har y-skjæring 2507), og er eneste holdepunkt
    /// for en graf uten andre (rette linjer).
    pub axes: Vec<Point2>,
}

impl Construction {
    /// Punktene en ramme om grafene `ids` må romme. Uten definisjonsmengde letes det numerisk i
    /// `search` (aldri i elevens utsnitt, så figuren ikke avhenger av hvor eleven har panorert);
    /// har funksjonen en lukket definisjonsmengde, er den søkeområdet. Objekter som ikke er
    /// grafer, hoppes over. En graf uten noen særpunkter gir i stedet et utvalg av punktene på
    /// den, så langt de ligger rimelig nær midten (1/x, e^x).
    pub fn graph_frame(&self, ids: &[ObjectId], search: (f64, f64)) -> GraphFrame {
        let scratch;
        let state = if self.state.view == Some(search) {
            &self.state
        } else {
            let mut copy = self.state.draft();
            copy.view = Some(search);
            scratch = copy;
            &scratch
        };
        let mut frame = GraphFrame::default();
        let graphs: Vec<ObjectId> = ids
            .iter()
            .copied()
            .filter(|id| state.objects.get(id).is_some_and(|o| o.kind.may_be_graph()))
            .filter(|id| graph(state, *id).is_some())
            .collect();
        for id in &graphs {
            let (key, axes) = own_points(state, *id, search);
            frame.key.extend(key);
            frame.axes.extend(axes);
        }
        // Skjæringer mellom funksjoner, og mellom en funksjon og en rett linje.
        let paired: Vec<ObjectId> = ids
            .iter()
            .copied()
            .filter(|id| {
                state.objects.get(id).is_some_and(|o| is_graph(o)) && graph(state, *id).is_some()
            })
            .collect();
        for (i, &a) in paired.iter().enumerate().take(MAX_PAIRED) {
            for &b in paired.iter().skip(i + 1).take(MAX_PAIRED) {
                if graphs.contains(&a) || graphs.contains(&b) {
                    frame.key.extend(
                        intersection_answer(state, a, b, WHOLE_LINE.0, WHOLE_LINE.1).points,
                    );
                }
            }
        }
        for list in [&mut frame.key, &mut frame.axes] {
            list.retain(|p| p.x.is_finite() && p.y.is_finite());
        }
        frame
    }
}

/// Særpunktene til én graf (`key`, `axes`), eller et utvalg av punktene på den når den ikke har
/// noen.
fn own_points(state: &State, id: ObjectId, search: (f64, f64)) -> (Vec<Point2>, Vec<Point2>) {
    let (mut key, mut axes) = (Vec::new(), Vec::new());
    if let Some(found) = features(state, id, Some(search)) {
        axes.extend(found.zeros.iter().map(|x| Point2::new(*x, 0.0)));
        key.extend(found.turning.iter().map(|t| t.at));
    }
    axes.extend(y_intercept(state, id));
    key.extend(domain_ends(state, id));
    let usable = |p: &Point2| p.x.is_finite() && p.y.is_finite();
    key.retain(usable);
    axes.retain(usable);
    if key.is_empty() && axes.is_empty() {
        key.extend(samples(state, id, search));
    }
    (key, axes)
}

/// Punktene på grafen i endene av definisjonsmengden, for funksjoner som har en.
fn domain_ends(state: &State, id: ObjectId) -> Vec<Point2> {
    let Some(object) = state.objects.get(&id) else { return Vec::new() };
    let env = GeoEnv::new(state);
    let mut out = Vec::new();
    if let Some((var, pieces)) = piecewise(object) {
        for piece in pieces {
            let Some(span) = pieces::span(piece, var, &env) else { continue };
            for (x, _) in span.finite_ends() {
                out.push(Point2::new(x, value_of(&piece.value, var, &env, x)));
            }
        }
    } else if let (Some((body, var)), Some(bounds)) =
        (super::source::body(object), bounds_of(object))
    {
        if let Some(span) = Span::of(&bounds, &env) {
            for (x, _) in span.finite_ends() {
                out.push(Point2::new(x, value_of(body, var, &env, x)));
            }
        }
    }
    out
}

/// Et utvalg av punktene på grafen i søkeområdet, uten dem som ligger langt fra midten.
fn samples(state: &State, id: ObjectId, search: (f64, f64)) -> Vec<Point2> {
    let Some(g) = graph(state, id) else { return Vec::new() };
    let env = GeoEnv::new(state);
    let finite = within_domain(&g, &env, WHOLE_LINE.0, WHOLE_LINE.1)
        .filter(|(a, b)| a.is_finite() && b.is_finite());
    let Some((from, to)) = finite.or_else(|| within_domain(&g, &env, search.0, search.1)) else {
        return Vec::new();
    };
    // Like høyt som bredt, så en brå kurve (1/x nær null) ikke drar utsnittet ut.
    let limit = ((to - from) / 2.0).max(1.0);
    (0..=SAMPLES)
        .map(|i| from + (to - from) * f64::from(i) / f64::from(SAMPLES))
        .map(|x| Point2::new(x, g.at(&env, x)))
        .filter(|p| p.y.is_finite() && p.y.abs() <= limit)
        .collect()
}

#[cfg(test)]
mod tests {
    use crate::{Construction, ObjectId};

    /// Alle punktene i rammen, `key` og `axes` sammen.
    fn frame(texts: &[&str]) -> Vec<(f64, f64)> {
        let mut c = Construction::new();
        for text in texts {
            let expr = c.parse(text).expect("tolkes");
            c.input(expr).expect("legges inn");
        }
        let ids: Vec<ObjectId> = c.objects().map(|o| o.id).collect();
        let found = c.graph_frame(&ids, (-10.0, 10.0));
        found.key.iter().chain(&found.axes).map(|p| (p.x, p.y)).collect()
    }

    fn has(points: &[(f64, f64)], x: f64, y: f64) -> bool {
        points.iter().any(|p| (p.0 - x).abs() < 1e-6 && (p.1 - y).abs() < 1e-6)
    }

    #[test]
    fn a_parabola_gives_zeros_vertex_and_y_axis() {
        let p = frame(&["f(x) = x^2 - 4"]);
        assert!(has(&p, 2.0, 0.0) && has(&p, -2.0, 0.0) && has(&p, 0.0, -4.0), "{p:?}");
    }

    #[test]
    fn a_vertex_far_from_the_origin_is_included() {
        let p = frame(&["f(x) = (x - 50)^2 + 7"]);
        assert!(has(&p, 50.0, 7.0), "{p:?}");
    }

    #[test]
    fn two_graphs_give_their_intersections() {
        let p = frame(&["f(x) = x^2", "g(x) = 2x + 8"]);
        assert!(has(&p, -2.0, 4.0) && has(&p, 4.0, 16.0), "{p:?}");
    }

    #[test]
    fn a_closed_domain_gives_its_ends() {
        let p = frame(&["f(x) = x^2 - 4, 0 <= x <= 30"]);
        assert!(has(&p, 0.0, -4.0) && has(&p, 30.0, 896.0), "{p:?}");
    }

    #[test]
    fn sine_is_searched_only_in_the_search_range() {
        let p = frame(&["f(x) = sin(x)"]);
        assert!(!p.is_empty() && p.iter().all(|q| q.0.abs() <= 10.0), "{p:?}");
        assert!(has(&p, 0.0, 0.0) && p.iter().any(|q| (q.1 - 1.0).abs() < 1e-6), "{p:?}");
    }

    #[test]
    fn a_graph_without_special_points_gives_samples_near_the_middle() {
        let p = frame(&["f(x) = 1 / x"]);
        assert!(p.len() > 10 && p.iter().all(|q| q.1.abs() <= 10.0), "{p:?}");
        let p = frame(&["f(x) = e^x"]);
        assert!(has(&p, 0.0, 1.0), "{p:?}");
    }

    #[test]
    fn parallel_lines_give_their_axis_crossings() {
        let p = frame(&["f(x) = 2x + 1", "g(x) = 2x + 5"]);
        assert!(has(&p, 0.0, 1.0) && has(&p, 0.0, 5.0), "{p:?}");
    }
}
