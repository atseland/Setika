//! Punktene en figur må ha med for å vise grafene riktig (A3): nullpunkter, topp- og bunnpunkter,
//! skjæringen med y-aksen, skjæringer mellom grafene og endene av definisjonsmengden. Rammen
//! legges rundt dem i `setika-api`; her finnes bare det som krever kunnskap om grafene.

use super::features::{features, intersection_answer, y_intercept};
use super::source::{Graph, body, bounds_of, graph, is_graph, piecewise, value_of, within_domain};
use super::terms::{all_terms, is_sequence};
use super::{curves, reach};
use crate::construction::State;
use crate::expression::{self, GeoEnv};
use crate::geom::Point2;
use crate::polynomial::{GRAPH, degree};
use crate::search::WHOLE_LINE;
use crate::{Construction, GeoObject, GeoValue, ObjectId};
use setika_expr::pieces::{self, Span};
use setika_expr::{Expr, Piece};

/// Flest grafer som sjekkes mot hverandre; rammen skal være rask også med mange funksjoner.
const MAX_PAIRED: usize = 8;
/// Antall prøver langs en graf som ikke har noen særpunkter.
const SAMPLES: u32 = 48;

/// Punktene en ramme om grafene må romme.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct GraphFrame {
    /// Nullpunkter, topp- og bunnpunkter, endene av definisjonsmengden og utvalget på en graf
    /// uten særpunkter: det som alltid skal med.
    pub key: Vec<Point2>,
    /// Skjæringer mellom grafene. To nesten parallelle linjer (`x` og `1,000001x + 1`) skjærer
    /// hverandre langt ute; en ramme rundt det punktet gjør grafene til én strek (E57), så de tas
    /// med bare når de ikke drar rammen langt ut over `key`.
    pub crossings: Vec<Point2>,
    /// Skjæringen med y-aksen. Den tas med så lenge den ikke drar rammen langt ut over resten
    /// (`(x − 50)² + 7` har y-skjæring 2507), og er eneste holdepunkt for en graf uten andre.
    pub y_axis: Vec<Point2>,
    /// Utvalget av punkter på en graf der y-skjæringen er eneste særpunkt (`200·1,05^x`). De viser
    /// formen til grafen og kommer med i rammen, men skal ikke avgjøre hvor langt ut y-skjæringer
    /// til andre grafer får dra den: det er `key` som gjør det.
    pub shape: Vec<Point2>,
}

impl Construction {
    /// Er noen av `ids` en funksjonsgraf som ikke er en rett linje? Bare da har [`Self::graph_frame`]
    /// særpunkter å velge utsnitt etter. `Linje(...)` og en funksjon av grad høyst én i `x`
    /// (`1000x`, `3`) er rette linjer.
    pub fn has_curved_graph(&self, ids: &[ObjectId]) -> bool {
        ids.iter().any(|id| {
            let Some(object) = self.state.objects.get(id).filter(|o| o.kind.may_be_graph()) else {
                return false;
            };
            let straight = |(expr, var): (&Expr, &str)| {
                var == "x" && degree(expr, &GRAPH).is_some_and(|d| d <= 1)
            };
            is_sequence(object)
                || graph(&self.state, *id).is_some_and(|g| !matches!(g, Graph::Straight { .. }))
                    && !body(object).is_some_and(straight)
        })
    }

    /// Intervallene funksjonen er definert på etter elevens definisjonsmengde eller delte forskrift.
    /// Tom uten noen av delene, og når grensene ikke er tall.
    pub fn domain_spans(&self, id: ObjectId) -> Vec<Span> {
        let env = GeoEnv::new(&self.state);
        let object = self.state.objects.get(&id);
        object.map_or_else(Vec::new, |o| spans(o, &env).into_iter().map(|(.., s)| s).collect())
    }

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
            let (key, y_axis, shape) = own_points(state, *id, search);
            frame.key.extend(key);
            frame.y_axis.extend(y_axis);
            frame.shape.extend(shape);
        }
        // Leddene i en følge: ett for hvert heltall i søkeområdet, så langt de ligger nær midten.
        let env = GeoEnv::new(state);
        for object in ids.iter().filter_map(|id| state.objects.get(id)).filter(|o| is_sequence(o)) {
            frame.key.extend(near_middle(
                all_terms(object, &env, search, SAMPLES as usize),
                search,
                0.0,
            ));
        }
        // Rette linjer, også loddrette, har ingen punkter selv: et punkt på linja holder den i
        // rammen.
        for id in ids {
            if let Some(GeoValue::Line(line)) = state.objects.get(id).map(|o| &o.value) {
                frame.key.push(line.origin);
            }
        }
        for object in ids.iter().filter_map(|id| state.objects.get(id)) {
            frame.key.extend(curve_points(state, object, &env));
        }
        // Skjæringer mellom funksjoner, og mellom en funksjon og en rett linje (også loddrett).
        let paired: Vec<ObjectId> = ids
            .iter()
            .copied()
            .filter(|id| state.objects.get(id).is_some_and(|o| is_graph(o)))
            .collect();
        for (i, &a) in paired.iter().enumerate().take(MAX_PAIRED) {
            for &b in paired.iter().skip(i + 1).take(MAX_PAIRED) {
                // Grafen først: en loddrett linje kan bare være den andre.
                let (first, second) = if graphs.contains(&a) { (a, b) } else { (b, a) };
                if graphs.contains(&first) {
                    frame.crossings.extend(
                        intersection_answer(state, first, second, WHOLE_LINE.0, WHOLE_LINE.1)
                            .points,
                    );
                }
            }
        }
        for list in [&mut frame.key, &mut frame.crossings, &mut frame.y_axis, &mut frame.shape] {
            list.retain(|p| p.x.is_finite() && p.y.is_finite());
        }
        frame
    }
}

/// Punktene på en vektorfunksjon og en løsningskurve med sluttverdi: de har ingen særpunkter, så
/// rammen må romme kurven selv.
pub(crate) fn curve_points(state: &State, object: &GeoObject, env: &GeoEnv<'_>) -> Vec<Point2> {
    let (GeoValue::Curve { from, to }, Some(expr)) = (&object.value, object.effective_expr())
    else {
        return Vec::new();
    };
    if crate::ode::is_call(expr) {
        let lines = crate::ode::path(state, expr, setika_num::Effort::Coarse);
        return lines.unwrap_or_default().concat();
    }
    let Some(c) = expression::plane_curve(expr) else { return Vec::new() };
    let range = curves::curve_ends(expr, *from, *to);
    let points = reach::frame(&|t| curves::curve_at(&c, env, t), range);
    points.into_iter().map(|[x, y, _]| Point2::new(x, y)).collect()
}

/// Særpunktene til én graf (`key`, `y_axis`), eller et utvalg av punktene på den når den ikke har
/// noen.
fn own_points(
    state: &State,
    id: ObjectId,
    search: (f64, f64),
) -> (Vec<Point2>, Vec<Point2>, Vec<Point2>) {
    let (mut key, mut y_axis, mut shape) = (Vec::new(), Vec::new(), Vec::new());
    if let Some(found) = features(state, id, Some(search)) {
        key.extend(found.zeros.iter().map(|x| Point2::new(*x, 0.0)));
        key.extend(found.turning.iter().map(|t| t.at));
    }
    y_axis.extend(y_intercept(state, id));
    key.extend(domain_ends(state, id));
    let usable = |p: &Point2| p.x.is_finite() && p.y.is_finite();
    key.retain(usable);
    y_axis.retain(usable);
    if key.is_empty() {
        // Uten særpunkter: skjæringen med y-aksen, om den finnes, og et utvalg. Skjæringen alene
        // gir en ramme på fire enheter, der en vekstmodell (`200·1,05^x`) bare er en stri linje.
        // Utvalget måles mot høyden grafen har ved y-aksen. Finnes skjæringen, er den særpunktet
        // og utvalget bare formen; ellers er utvalget det eneste holdepunktet.
        if y_axis.is_empty() {
            key.extend(samples(state, id, search, 0.0));
        } else {
            let scale = y_axis.first().map_or(0.0, |p| p.y.abs());
            key = std::mem::take(&mut y_axis);
            shape = samples(state, id, search, scale);
        }
    }
    (key, y_axis, shape)
}

/// Punktene på grafen i endene av definisjonsmengden, for funksjoner som har en.
fn domain_ends(state: &State, id: ObjectId) -> Vec<Point2> {
    let Some(object) = state.objects.get(&id) else { return Vec::new() };
    let env = GeoEnv::new(state);
    spans(object, &env)
        .into_iter()
        .flat_map(|(body, var, span)| {
            span.finite_ends().into_iter().map(move |(x, _)| (body, var, x))
        })
        .map(|(body, var, x)| Point2::new(x, value_of(body, var, &env, x)))
        .collect()
}

/// Uttrykket, variabelen og intervallet til hver bit av en funksjon med definisjonsmengde eller delt
/// forskrift.
fn spans<'a>(object: &'a GeoObject, env: &GeoEnv<'_>) -> Vec<(&'a Expr, &'a str, Span)> {
    if let Some((var, pieces)) = piecewise(object) {
        let span = |piece: &'a Piece| Some((&piece.value, var, pieces::span(piece, var, env)?));
        return pieces.iter().filter_map(span).collect();
    }
    let single = || {
        let (body, var) = body(object)?;
        Some((body, var, Span::of(&bounds_of(object)?, env)?))
    };
    single().into_iter().collect()
}

/// Et utvalg av punktene på grafen i søkeområdet, uten dem som ligger langt fra midten. Ligger
/// grafen høyt allerede ved y-aksen (`scale`, f.eks. 200), regnes «nær midten» i forhold til det.
fn samples(state: &State, id: ObjectId, search: (f64, f64), scale: f64) -> Vec<Point2> {
    let Some(g) = graph(state, id) else { return Vec::new() };
    let env = GeoEnv::new(state);
    let finite = within_domain(&g, &env, WHOLE_LINE.0, WHOLE_LINE.1)
        .filter(|(a, b)| a.is_finite() && b.is_finite());
    let Some((from, to)) = finite.or_else(|| within_domain(&g, &env, search.0, search.1)) else {
        return Vec::new();
    };
    let found = (0..=SAMPLES)
        .map(|i| from + (to - from) * f64::from(i) / f64::from(SAMPLES))
        .map(|x| Point2::new(x, g.at(&env, x)))
        .filter(|p| p.y.is_finite())
        .collect();
    near_middle(found, (from, to), scale)
}

/// Punktene uten dem som ligger langt fra midten, sett fra bredden på området og `scale`.
fn near_middle(mut found: Vec<Point2>, (from, to): (f64, f64), scale: f64) -> Vec<Point2> {
    // Like høyt som bredt, så en brå kurve (1/x nær null) ikke drar utsnittet ut.
    let limit = ((to - from) / 2.0).max(1.0).max(2.0 * scale);
    if found.iter().any(|p| p.y.abs() <= limit) {
        found.retain(|p| p.y.abs() <= limit);
    } else {
        // Hele grafen ligger langt unna (1000/x): behold den nærmeste halvdelen.
        found.sort_by(|a, b| a.y.abs().total_cmp(&b.y.abs()));
        found.truncate(found.len().div_ceil(2));
    }
    found
}

#[cfg(test)]
mod tests {
    use crate::{Construction, ObjectId};

    /// Alle punktene i rammen samlet.
    fn frame(texts: &[&str]) -> Vec<(f64, f64)> {
        let mut c = Construction::new();
        for text in texts {
            let expr = c.parse(text).expect("tolkes");
            c.input(expr).expect("legges inn");
        }
        let ids: Vec<ObjectId> = c.objects().map(|o| o.id).collect();
        let found = c.graph_frame(&ids, (-10.0, 10.0));
        found
            .key
            .iter()
            .chain(&found.crossings)
            .chain(&found.y_axis)
            .chain(&found.shape)
            .map(|p| (p.x, p.y))
            .collect()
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

    /// Et søk som ble huskt for elevens utsnitt, gir ikke figuren et annet svar, og punktet på
    /// grafen følger fortsatt utsnittet.
    #[test]
    fn the_frame_ignores_the_search_the_view_has_cached() {
        let mut c = Construction::new();
        c.set_search_view(Some((500.0, 510.0)));
        for text in ["f(x) = sin(x)", "N = Nullpunkt(f)"] {
            let expr = c.parse(text).expect("tolkes");
            c.input(expr).expect("legges inn");
        }
        let f = c.find("f").expect("f");
        let far = |c: &Construction| -> Vec<f64> {
            let n = c.find("N").expect("N");
            c.get(n).and_then(|o| o.value.as_point()).map(|p| vec![p.x]).unwrap_or_default()
        };
        let before = far(&c);
        let found = c.graph_frame(&[f], (-10.0, 10.0));
        assert!(found.key.iter().all(|p| p.x.abs() <= 10.0), "{found:?}");
        assert!(found.key.iter().any(|p| (p.x - std::f64::consts::PI).abs() < 1e-9), "{found:?}");
        // Å spørre om rammen rører ikke punktet eleven har.
        assert_eq!(far(&c), before);
    }

    /// T2-C-11: en vekstmodell har bare y-skjæringen som særpunkt, men rammen skal vise at grafen
    /// vokser eller faller, ikke en stri linje i en boks på fire enheter.
    #[test]
    fn a_growth_model_gives_samples_beyond_the_y_axis() {
        let p = frame(&["f(x) = 200 * 1.05^x"]);
        assert!(has(&p, 0.0, 200.0), "{p:?}");
        let (lo, hi) = (
            p.iter().map(|q| q.0).fold(f64::MAX, f64::min),
            p.iter().map(|q| q.0).fold(f64::MIN, f64::max),
        );
        assert!(hi - lo > 15.0, "{p:?}");
        let p = frame(&["K(t) = 12000 * 0.85^t"]);
        assert!(p.iter().any(|q| q.0 > 5.0) && has(&p, 0.0, 12000.0), "{p:?}");
    }

    /// W15 F1: utvalget på en graf med bare y-skjæring som særpunkt er form, ikke særpunkter, så
    /// det kan ikke øke hvor langt ut y-skjæringer til andre grafer får dra rammen.
    #[test]
    fn samples_of_a_graph_with_only_a_y_intercept_are_not_key_points() {
        for text in ["g(x) = 1.1", "g(x) = 1.01^x"] {
            let mut c = Construction::new();
            let expr = c.parse(text).expect("tolkes");
            c.input(expr).expect("legges inn");
            let ids: Vec<ObjectId> = c.objects().map(|o| o.id).collect();
            let found = c.graph_frame(&ids, (-10.0, 10.0));
            assert_eq!(found.key.len(), 1, "{text}: {found:?}");
            assert!(found.shape.len() > 10, "{text}: {found:?}");
        }
    }

    #[test]
    fn a_constant_keeps_a_point_on_its_graph() {
        let p = frame(&["f(x) = 50"]);
        assert!(has(&p, 0.0, 50.0), "{p:?}");
    }

    #[test]
    fn vertical_lines_have_a_point_and_meet_graphs() {
        let p = frame(&["x = 20"]);
        assert!(p.iter().any(|q| (q.0 - 20.0).abs() < 1e-9), "{p:?}");
        let p = frame(&["f(x) = x", "x = 20"]);
        assert!(has(&p, 20.0, 20.0), "{p:?}");
    }

    #[test]
    fn a_graph_far_from_the_middle_still_gives_points() {
        let p = frame(&["f(x) = 1000 / x"]);
        assert!(!p.is_empty() && p.iter().all(|q| q.1.abs() >= 100.0), "{p:?}");
    }

    #[test]
    fn parallel_lines_give_their_axis_crossings() {
        let p = frame(&["f(x) = 2x + 1", "g(x) = 2x + 5"]);
        assert!(has(&p, 0.0, 1.0) && has(&p, 0.0, 5.0), "{p:?}");
    }
}
