//! Grafegenskaper og forslag: nullpunkt, ekstremalpunkt og skjæringer som forslag og å legge dem til.

use super::{MAX_SUGGESTED, Suggestion};
use crate::command::Kind as GraphKind;
use crate::compute;
use crate::graph::{self, GraphFeatures};
use crate::search::WHOLE_LINE;
use crate::{Construction, Definition, GeoError, ObjectId};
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
                (Suggestion::Extrema, _) => (GraphKind::Extrema, vec![id]),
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
            Suggestion::Extrema => graph::extremum_points(&self.state, id, from, to).len(),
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
            if suggestion != Suggestion::Intersections {
                return c.graph_points(id, None, suggestion, (from, to), true);
            }
            let mut created = Vec::new();
            for other in c.other_graphs(id) {
                created.extend(c.graph_points(id, Some(other), suggestion, (from, to), true)?);
            }
            Ok(created)
        })
    }

    /// Punktene grafkommandoen `suggestion` finner; to punkter på samme sted blir ett. `others`:
    /// et forslag lager heller ikke et punkt som finnes fra før. En skrevet kommando lager alle
    /// sine; ellers sto `Skjæring(f, g)` etter `GrafSkjæring(f, g)` uten punkter og ble lest som
    /// «skjærer ikke» (E157).
    pub(super) fn graph_points(
        &mut self,
        a: ObjectId,
        b: Option<ObjectId>,
        suggestion: Suggestion,
        (from, to): (f64, f64),
        others: bool,
    ) -> Result<Vec<ObjectId>, GeoError> {
        let state = &self.state;
        let found = match (suggestion, b) {
            (Suggestion::Roots, _) => graph::root_points(state, a, from, to),
            (Suggestion::Extrema, _) => graph::extremum_points(state, a, from, to),
            (Suggestion::YIntercept, _) => graph::y_intercept(state, a).into_iter().collect(),
            (Suggestion::Intersections, Some(b)) => graph::intersections(state, a, b, from, to),
            (Suggestion::Intersections, None) => Vec::new(),
        };
        let mut created = Vec::new();
        for (index, point) in found.into_iter().take(MAX_SUGGESTED).enumerate() {
            let definition = match (suggestion, b) {
                (Suggestion::Roots, _) => Definition::Root { object: a, index, from, to },
                (Suggestion::Extrema, _) => Definition::Extremum { object: a, index, from, to },
                (Suggestion::YIntercept, _) => Definition::YIntercept { object: a },
                (Suggestion::Intersections, Some(b)) => {
                    Definition::GraphIntersection { a, b, index, from, to }
                }
                (Suggestion::Intersections, None) => continue,
            };
            compute::analyze(&self.state, &definition)?;
            let kind = graph::graph_point(&definition);
            let exists = self.objects().any(|o| {
                (others || created.contains(&o.id))
                    && graph::graph_point(&o.definition) == kind
                    && o.definition.object_parents() == definition.object_parents()
                    && o.value.as_point().is_some_and(|p| p.distance(point) < 1e-7)
            });
            if !exists {
                created.push(self.insert(None, definition)?);
            }
        }
        Ok(created)
    }
}
