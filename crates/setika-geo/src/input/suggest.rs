//! Grafegenskaper og forslag: nullpunkt, ekstremalpunkt og skjæringer som forslag og å legge dem til.

use super::{MAX_SUGGESTED, Suggestion};
use crate::command::Kind as GraphKind;
use crate::compute;
use crate::graph::{self, GraphFeatures};
use crate::search::WHOLE_LINE;
use crate::{Construction, Definition, GeoError, ObjectId, Point2, Turn};
use setika_expr::msg;

impl Construction {
    /// Nullpunktene og topp- og bunnpunktene til grafen `id` over hele tallinja: det samme svaret
    /// som `Nullpunkt(f)` og `Ekstremalpunkt(f)` gir. Kan ikke svaret gis for hele tallinja og har
    /// funksjonen ingen definisjonsmengde, letes det i `view`. `None` når objektet ikke er en graf.
    pub fn graph_features(&self, id: ObjectId, view: Option<(f64, f64)>) -> Option<GraphFeatures> {
        graph::features(&self.state, id, view)
    }

    /// Intervallet det er søkt numerisk i for å finne dette punktet på en graf, når det kan
    /// finnes flere utenfor. `None` når alle løsninger er med, eller intervallet er valgt.
    pub fn search_limit(&self, id: ObjectId) -> Option<(f64, f64)> {
        match &self.state.objects.get(&id)?.definition {
            Definition::Inline(def) => crate::inline::limited_search(&self.state, def),
            definition => graph::limited_search(&self.state, definition),
        }
    }

    /// Intervallet et forslag på grafen `id` ville søkt numerisk i, som [`Self::search_limit`].
    pub fn suggestion_limit(&self, id: ObjectId, suggestion: Suggestion) -> Option<(f64, f64)> {
        let limit = |b: Option<ObjectId>| {
            let (kind, ids) = match (suggestion, b) {
                (Suggestion::Roots, _) => (GraphKind::Roots, vec![id]),
                (Suggestion::Extrema, _) => (GraphKind::Extrema(Turn::Extremum), vec![id]),
                (Suggestion::Intersections, Some(b)) => (GraphKind::Intersections, vec![id, b]),
                _ => return None,
            };
            let definition = graph::definition(&self.state, kind, &ids, 0, WHOLE_LINE)?;
            graph::limited_search(&self.state, &definition)
        };
        match suggestion {
            Suggestion::Intersections => {
                self.other_graphs(id).into_iter().find_map(|b| limit(Some(b)))
            }
            _ => limit(None),
        }
    }

    /// Hvor mange punkter forslaget finner, og om det numeriske søket meldte at det kan mangle noen.
    pub fn suggestion_count_checked(&self, id: ObjectId, suggestion: Suggestion) -> (usize, bool) {
        let (count, flags) = self.state.notes.watching(|| self.count_solutions(id, suggestion));
        (count, flags.incomplete)
    }

    fn count_solutions(&self, id: ObjectId, suggestion: Suggestion) -> usize {
        let (from, to) = WHOLE_LINE;
        match suggestion {
            Suggestion::Roots => graph::root_points(&self.state, id, from, to).len(),
            Suggestion::Extrema => {
                graph::extremum_points(&self.state, id, Turn::Extremum, from, to).len()
            }
            Suggestion::YIntercept => usize::from(graph::y_intercept(&self.state, id).is_some()),
            Suggestion::Intersections => self
                .other_graphs(id)
                .into_iter()
                .map(|b| graph::intersections(&self.state, id, b, from, to).len())
                .sum(),
        }
    }

    /// De andre synlige grafene et forslag om skjæringer gjelder.
    fn other_graphs(&self, id: ObjectId) -> Vec<ObjectId> {
        self.objects()
            .filter(|o| {
                o.id != id
                    && self.is_shown(o.id)
                    && matches!(o.definition, Definition::Expression(_))
                    && graph::is_graph(o)
            })
            .map(|o| o.id)
            .collect()
    }

    /// Forslagene som passer for objektet.
    pub fn suggestions(&self, id: ObjectId) -> Vec<Suggestion> {
        let own = |o: &crate::GeoObject| {
            matches!(o.definition, Definition::Expression(_)) && graph::is_graph(o)
        };
        if !self.get(id).is_some_and(own) {
            return Vec::new();
        }
        let mut out = vec![Suggestion::Roots, Suggestion::Extrema, Suggestion::YIntercept];
        if self.objects().any(|o| o.id != id && self.is_shown(o.id) && own(o)) {
            out.push(Suggestion::Intersections);
        }
        out
    }

    /// Lag punktene et forslag gir for grafen `id` i `[from, to]` ([`WHOLE_LINE`] gir det samme
    /// som den tilsvarende kommandoen), som ett angresteg. Punktene
    /// følger med når grafen endres. Punkter som finnes fra før, lages ikke på nytt.
    pub fn apply_suggestion(
        &mut self,
        id: ObjectId,
        suggestion: Suggestion,
        from: f64,
        to: f64,
    ) -> Result<Vec<ObjectId>, GeoError> {
        if !self.suggestions(id).contains(&suggestion) {
            return Err(GeoError::InvalidDefinition(msg!("geo.suggestionMismatch")));
        }
        self.transaction(|c| {
            let search = (suggestion, Turn::Extremum);
            if suggestion != Suggestion::Intersections {
                return c.graph_points(id, None, search, from, to);
            }
            let mut created = Vec::new();
            for other in c.other_graphs(id) {
                created.extend(c.graph_points(id, Some(other), search, from, to)?);
            }
            Ok(created)
        })
    }

    pub(super) fn graph_points(
        &mut self,
        a: ObjectId,
        b: Option<ObjectId>,
        search: (Suggestion, Turn),
        from: f64,
        to: f64,
    ) -> Result<Vec<ObjectId>, GeoError> {
        let mut created = Vec::new();
        for (definition, existing) in self.graph_found(a, b, search, from, to)? {
            if existing.is_none() {
                created.push(self.insert(None, definition)?);
            }
        }
        Ok(created)
    }

    /// Punktene grafkommandoen `suggestion` finner (for ekstremalpunkter de av typen `turn`),
    /// hvert med punktet som finnes fra før på samme sted (samme slags punkt på de samme grafene),
    /// om det gjør det. To løsninger på samme sted (et tangeringspunkt det numeriske søket har
    /// funnet fra hver side) blir ett punkt. Eksakte løsninger er ulike uansett hvor tett de
    /// ligger, og da svarer hvert punkt til høyst én av dem (#209).
    pub(super) fn graph_found(
        &self,
        a: ObjectId,
        b: Option<ObjectId>,
        (suggestion, turn): (Suggestion, Turn),
        from: f64,
        to: f64,
    ) -> Result<Vec<(Definition, Option<ObjectId>)>, GeoError> {
        let state = &self.state;
        let answer = match (suggestion, b) {
            (Suggestion::Roots, _) => graph::roots(state, a, from, to),
            (Suggestion::Extrema, _) => graph::turning(state, a, turn, from, to),
            (Suggestion::YIntercept, _) => {
                graph::Answer::of(graph::y_intercept(state, a).into_iter().collect())
            }
            (Suggestion::Intersections, Some(b)) => {
                graph::intersection_answer(state, a, b, from, to)
            }
            (Suggestion::Intersections, None) => graph::Answer::default(),
        };
        let found = answer.points;
        let same_place = |p: Point2, q: Point2| p.distance(q) < 1e-7;
        // Er en annen av de eksakte løsningene nærmere `at` enn `point` er?
        let other_is_closer = |at: Point2, point: Point2| {
            !answer.approximate && found.iter().any(|p| p.distance(at) < point.distance(at))
        };
        let mut placed: Vec<Point2> = Vec::new();
        let mut out = Vec::new();
        for (index, point) in found.iter().copied().take(MAX_SUGGESTED).enumerate() {
            let definition = match (suggestion, b) {
                (Suggestion::Roots, _) => Definition::Root { object: a, index, from, to },
                (Suggestion::Extrema, _) => {
                    Definition::Extremum { object: a, turn, index, from, to }
                }
                (Suggestion::YIntercept, _) => Definition::YIntercept { object: a },
                (Suggestion::Intersections, Some(b)) => {
                    Definition::GraphIntersection { a, b, index, from, to }
                }
                (Suggestion::Intersections, None) => continue,
            };
            compute::analyze(&self.state, &definition)?;
            let kind = graph::graph_point(&definition);
            let existing = self
                .objects()
                .find(|o| {
                    graph::graph_point(&o.definition) == kind
                        && o.definition.object_parents() == definition.object_parents()
                        && o.value
                            .as_point()
                            .is_some_and(|p| same_place(p, point) && !other_is_closer(p, point))
                })
                .map(|o| o.id);
            if existing.is_none() {
                let twin = |p: &Point2| match answer.approximate {
                    true => same_place(*p, point),
                    false => *p == point,
                };
                if placed.iter().any(twin) {
                    continue;
                }
                placed.push(point);
            }
            out.push((definition, existing));
        }
        Ok(out)
    }
}
