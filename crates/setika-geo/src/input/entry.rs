//! Inntasting: `input`, klassifisering av uttrykket og kommandoer som lager objekter.

use super::{
    Intent, MAX_SUGGESTED, Parsed, Sliders, Suggestion, no_points, no_such_solution, solution_name,
    undefined_unless_created,
};
use crate::command::{self, Kind as GraphKind};
use crate::compute;
use crate::construction::literal_value;
use crate::expression;
use crate::graph;
use crate::naming::typed_number_name;
use crate::search::WHOLE_LINE;
use crate::symbolic;
use crate::{Construction, Dash, Definition, GeoError, ObjectId, ObjectKind, Turn};
use setika_expr::Expr;
use setika_expr::msg;

impl Construction {
    /// Utfør en inntasting der navn som ikke er definert avvises ([`Sliders::Reject`]).
    pub fn input(&mut self, expr: Expr) -> Result<Vec<ObjectId>, GeoError> {
        self.input_with(expr, Sliders::Reject)
    }

    /// Utfør en inntasting og gi id-ene til objektene den laget eller endret; det første er
    /// hovedobjektet. En ny definisjon av et navn erstatter den gamle. Navn som ikke er definert,
    /// blir glidere eller avvises, etter `sliders`. Alt blir ett angresteg.
    ///
    /// Å avvise er å gjøre det samme som å lage gliderne og så rulle alt tilbake: navnene i feilen
    /// er nøyaktig dem inntastingen ellers ville laget glidere av, og en feil som ellers ville
    /// kommet, kommer fortsatt først.
    pub fn input_with(&mut self, expr: Expr, sliders: Sliders) -> Result<Vec<ObjectId>, GeoError> {
        let expr = crate::paths::histogram_input(&self.state, expr)?;
        self.transaction(|c| {
            let mut made = Vec::new();
            let created = c.input_inner(expr, &mut made)?;
            undefined_unless_created(sliders, made)?;
            Ok(created)
        })
    }

    fn input_inner(
        &mut self,
        expr: Expr,
        made: &mut Vec<String>,
    ) -> Result<Vec<ObjectId>, GeoError> {
        // `Farge`, `Vis`, `Skjul` og `SettVerdi`.
        if let Some(changed) = self.input_action(&expr) {
            return changed;
        }
        if let Some(created) = self.input_command(&expr, made)? {
            return Ok(created);
        }
        self.input_value(expr, made)
    }

    fn input_value(
        &mut self,
        expr: Expr,
        made: &mut Vec<String>,
    ) -> Result<Vec<ObjectId>, GeoError> {
        let chosen = matches!(&expr, Expr::Assign { params: None, .. });
        let Parsed { name, expr } = self.shape(expr, None)?;
        if let Some(id) = name.as_deref().and_then(|n| self.find(n)) {
            // Konstruerte objekter har ofte skjult navn; en inntasting skal ikke ta over et
            // av dem uten at brukeren redigerer det.
            let typed = self.get(id).is_some_and(|o| {
                matches!(o.definition, Definition::Expression(_) | Definition::FreePoint { .. })
            });
            if !typed {
                return Err(GeoError::NameInUse(name.unwrap_or_default()));
            }
            let mut changed = vec![id];
            changed.extend(self.replace(id, expr, made)?);
            if chosen {
                self.mark_named(id)?;
            }
            self.require_result(id)?;
            return Ok(changed);
        }
        // Id-en settes av før gliderne, så hovedobjektet står først i lista.
        let id = ObjectId(self.next_id + 1);
        self.next_id = id.0;
        let slider_ids = self.add_missing_sliders(&expr, name.as_deref())?;
        made.extend(self.names_of(&slider_ids));
        // En løsning uten navn heter `L`.
        let solution = symbolic::is_solution(&expr);
        let definition = Definition::Expression(expr);
        let name = match name {
            Some(name) => Some(name),
            None if solution => {
                let taken = self.taken_names();
                Some(solution_name(|n| taken.contains(n)))
            }
            None if compute::analyze(&self.state, &definition)?.kind == ObjectKind::Number => {
                let taken = self.taken_names();
                Some(typed_number_name(|n| taken.contains(n)))
            }
            None => None,
        };
        self.insert_at(id, name, definition)?;
        if chosen {
            self.mark_named(id)?;
        }
        self.dress(id, true)?;
        self.require_result(id)?;
        Ok([id].into_iter().chain(slider_ids).collect())
    }

    fn names_of(&self, ids: &[ObjectId]) -> Vec<String> {
        ids.iter().filter_map(|id| self.get(*id)).map(|o| o.name.clone()).collect()
    }

    /// Redefiner `id` med et uttrykk; gir id-ene til nye glidere.
    pub(super) fn replace(
        &mut self,
        id: ObjectId,
        expr: Expr,
        made: &mut Vec<String>,
    ) -> Result<Vec<ObjectId>, GeoError> {
        let name = self.state.get(id)?.name.clone();
        let sliders = self.add_missing_sliders(&expr, Some(&name))?;
        made.extend(self.names_of(&sliders));
        let was = self.state.get(id)?.kind;
        self.redefine(id, Definition::Expression(expr))?;
        self.dress(id, false)?;
        // En strek som ble gitt automatisk følger ikke med til en ulikhet: randen får da den
        // strekfamilien ulikheten selv tilsier.
        if was != ObjectKind::Inequality && self.state.get(id)?.kind == ObjectKind::Inequality {
            self.edit(|state| {
                state.get_mut(id)?.style.look.dash = Dash::Auto;
                Ok(())
            })?;
        }
        Ok(sliders)
    }

    /// Hva uttrykket er som definisjon. Inntasting og redigering leser det likt.
    pub(super) fn classify(&self, expr: &Expr) -> Result<Intent, GeoError> {
        // Det som hører til det andre rommet, nektes først, med navnet (`A = (2, 1)`) og alt: en
        // plankommando i rommet blir ellers lest som en konstruksjonskommando, og et tallpar til
        // et fritt punkt, uten at uttrykket sjekkes.
        crate::space::gate_row(&self.state, expr)?;
        let value = match expr {
            Expr::Assign { params: None, pieces, .. } => &pieces[0].value,
            other => other,
        };
        let Expr::Call { name: call, args } = value else { return Ok(Intent::Value) };
        if crate::actions::is_action(call) {
            return Ok(Intent::Action);
        }
        // `Normal(μ, σ, x)` er en fordeling, `Vektor(P)` en stedsvektor og `Median` statistikk
        // (trekantens median heter `Medianlinje`); romkommandoer er vanlige uttrykk.
        if !command::takes(&self.state, call, args) {
            let parts = crate::space::split(&self.state, expr)
                .or_else(|| symbolic::numbered_tangents(&self.state, expr));
            return Ok(parts.map_or(Intent::Value, Intent::Split));
        }
        let args = &*command::with_written_graphs(&self.state, call, args);
        if let Some((kind, ids)) = command::graph_command(&self.state, call, args) {
            return Ok(Intent::Graph(kind, ids));
        }
        // `Skjæring(f, y = 2)`.
        let found = match command::inline_graph_command(&self.state, call, args) {
            Some(found) => found,
            None => command::interpret(&self.state, call, args),
        };
        match found {
            Ok(definitions) => Ok(Intent::Commands(definitions)),
            Err(_) if let Some(solution) = self.numbered_graph_solution(call, args) => {
                solution.map(|found| Intent::Commands(vec![found]))
            }
            // `Avstand(A, B)` og lignende er også funksjoner i uttrykk.
            Err(e) if expression::is_hook(call) => match expression::check(&self.state, value) {
                Ok(_) => Ok(Intent::Value),
                Err(_) => Err(e),
            },
            // En ellipse har ingen asymptoter; motoren ville svart at den venter en funksjon.
            Err(GeoError::InvalidDefinition(m)) if m.is("geo.noSolutionsNow") => {
                Err(GeoError::InvalidDefinition(m))
            }
            // `Asymptote(hyperbel, 3)`: nummeret er galt, ikke kjeglesnittet (#248).
            Err(GeoError::InvalidDefinition(m))
                if m.is("geo.invalidIndex")
                    || (m.is("geo.argumentPositiveInteger")
                        && self.is_numbered_on_conic(call, args)) =>
            {
                Err(GeoError::InvalidDefinition(m))
            }
            Err(_) if symbolic::takes_over(&self.state, call, args) => {
                Ok(symbolic::numbered_tangents(&self.state, expr)
                    .map_or(Intent::Value, Intent::Split))
            }
            Err(e) => Err(e),
        }
    }

    /// Er kallet en egenskap ved et kjeglesnitt med et nummer sist (`Asymptote(k, 0)`), så feilen ligger
    /// i nummeret? Uten nummeret er kallet gyldig, eller kjeglesnittet har ingen slike.
    fn is_numbered_on_conic(&self, call: &str, args: &[Expr]) -> bool {
        args.len() == 2
            && setika_expr::commands::named(call).any(|r| {
                matches!(r.op, setika_expr::commands::Op::Construction { tag, .. }
                    if tag.starts_with("Conic"))
            })
            && match command::interpret(&self.state, call, &args[..1]) {
                Ok(_) => true,
                Err(GeoError::InvalidDefinition(m)) => m.is("geo.noSolutionsNow"),
                Err(_) => false,
            }
    }

    /// `Nullpunkt(f, 2)` og `Skjæring(f, g, 1)`: den ene løsningen med nummeret. `None` for andre
    /// kall.
    fn numbered_graph_solution(
        &self,
        call: &str,
        args: &[Expr],
    ) -> Option<Result<Definition, GeoError>> {
        let [rest @ .., number] = args else { return None };
        let index = literal_value(number).filter(|v| v.fract() == 0.0 && *v >= 1.0)? as usize;
        // `GrafSkjæring(x^2, x + 2, 1)`.
        if let Some(found) = command::inline_graph_command(&self.state, call, rest) {
            return Some(match found {
                Ok(mut found) if index <= found.len() => Ok(found.swap_remove(index - 1)),
                // Søket er ikke avgjort, som uten nummer over.
                Ok(found) if found.is_empty() => {
                    Err(GeoError::InvalidDefinition(msg!("geo.noPointsInSearch")))
                }
                Ok(found) => Err(no_such_solution(index, found.len())),
                Err(e) => Err(e),
            });
        }
        let (kind, ids) = command::graph_command(&self.state, call, rest)?;
        let (from, to) = WHOLE_LINE;
        let mut found = graph::definitions(&self.state, kind, &ids, from, to);
        Some(match index <= found.len() {
            true => Ok(found.swap_remove(index - 1)),
            false if found.is_empty() => {
                Err(self.nothing_in_range(kind, &ids).unwrap_or_else(no_points))
            }
            false => Err(no_such_solution(index, found.len())),
        })
    }

    /// Lag objektene en kommando gir. Et skrevet navn går til det første; finnes det fra før,
    /// får det kommandoens ene løsning.
    fn input_definitions(
        &mut self,
        name: Option<String>,
        definitions: Vec<Definition>,
    ) -> Result<Vec<ObjectId>, GeoError> {
        if let Some(id) = name.as_deref().and_then(|n| self.find(n)) {
            let [definition] = definitions.as_slice() else {
                return Err(GeoError::NameInUse(name.unwrap_or_default()));
            };
            self.redefine(id, definition.clone())?;
            return Ok(vec![id]);
        }
        let mut created = Vec::new();
        for (i, definition) in definitions.into_iter().enumerate() {
            let name = name.clone().filter(|_| i == 0);
            created.extend(self.add_with_companions(name, definition)?);
        }
        Ok(created)
    }

    /// Kommandoer på øverste nivå (`M = Midtpunkt(A, B)`). `None` for andre uttrykk.
    fn input_command(
        &mut self,
        expr: &Expr,
        made: &mut Vec<String>,
    ) -> Result<Option<Vec<ObjectId>>, GeoError> {
        let name = match expr {
            Expr::Assign { name, params: None, .. } => Some(name.clone()),
            _ => None,
        };
        let intent = self.classify(expr)?;
        let created = match intent {
            // Handlingene er utført før.
            Intent::Value | Intent::Action => return Ok(None),
            Intent::Graph(kind, ids) if name.is_none() => self.graph_command(kind, &ids)?,
            // Et skrevet navn skal brukes, også når punktet finnes fra før.
            Intent::Graph(kind, ids) => {
                let found = self.graph_solutions(kind, &ids)?;
                if found.is_empty() {
                    return Err(no_points());
                }
                self.input_definitions(name, found)?
            }
            Intent::Commands(definitions) => self.input_definitions(name, definitions)?,
            Intent::Split(parts) => {
                let mut created = Vec::new();
                for part in parts {
                    created.extend(self.input_value(part, made)?);
                }
                created
            }
        };
        Ok(Some(created))
    }

    /// Alle løsningene av en grafkommando uten nummer og intervall (`A := Skjæring(f, g)`), også når
    /// den skrives om eller lages med verktøyet. Tom når det er vist at ingen finnes; kunne grafen
    /// bare søkes numerisk, er det en feil.
    pub(crate) fn graph_solutions(
        &self,
        kind: GraphKind,
        ids: &[ObjectId],
    ) -> Result<Vec<Definition>, GeoError> {
        self.reject_same_graphs(kind, ids)?;
        let (from, to) = WHOLE_LINE;
        let mut found = graph::definitions(&self.state, kind, ids, from, to);
        found.truncate(MAX_SUGGESTED);
        if found.is_empty()
            && let Some(e) = self.nothing_in_range(kind, ids)
        {
            return Err(e);
        }
        Ok(found)
    }

    /// Like grafer sies fra om før det søkes: et numerisk søk kan finne «skjæringer» i
    /// avrundingsstøyen (L3-C-3). Prøvepunktene alene avgjør ikke (`x` og `x + 10^-15·x` er like i
    /// alle), så hele grafen må være bevist lik, med samme definisjonsmengde (runde 1 og 2,
    /// [`graph::coincide`]).
    fn reject_same_graphs(&self, kind: GraphKind, ids: &[ObjectId]) -> Result<(), GeoError> {
        match (kind, ids) {
            (GraphKind::Intersections, &[a, b])
                if self.same_graph(a, b) && graph::coincide(&self.state, a, b) =>
            {
                Err(GeoError::InvalidDefinition(msg!("geo.sameGraphs")))
            }
            _ => Ok(()),
        }
    }

    fn graph_command(
        &mut self,
        kind: GraphKind,
        ids: &[ObjectId],
    ) -> Result<Vec<ObjectId>, GeoError> {
        self.reject_same_graphs(kind, ids)?;
        let (from, to) = WHOLE_LINE;
        let created = match self.graph_search(kind, ids) {
            Some((a, b, search)) => self.graph_points(a, b, search, from, to)?,
            None => Vec::new(),
        };
        if created.is_empty() {
            return Err(self.nothing_in_range(kind, ids).unwrap_or_else(no_points));
        }
        Ok(created)
    }

    /// Grafen, den andre grafen og forslaget grafkommandoen søker med, med typen ekstremalpunkt.
    fn graph_search(
        &self,
        kind: GraphKind,
        ids: &[ObjectId],
    ) -> Option<(ObjectId, Option<ObjectId>, (Suggestion, Turn))> {
        match (kind, ids) {
            (GraphKind::Roots, [f]) => Some((*f, None, (Suggestion::Roots, Turn::Extremum))),
            (GraphKind::Extrema(turn), [f]) => Some((*f, None, (Suggestion::Extrema, turn))),
            (GraphKind::Intersections, [a, b]) => {
                let (a, b) = graph::graph_first(&self.state, *a, *b);
                Some((a, Some(b), (Suggestion::Intersections, Turn::Extremum)))
            }
            _ => None,
        }
    }

    /// Punktene en grafkommando uten navn (`Skjæring(f, g)`, `Nullpunkt(f)`) gir, når alle finnes
    /// fra før: da lager kommandoen ingen nye, og en CAS-rad viser de som finnes (E157). Tom ellers.
    pub fn existing_graph_points(&self, expr: &Expr) -> Vec<ObjectId> {
        let Ok(Intent::Graph(kind, ids)) = self.classify(expr) else { return Vec::new() };
        let Some((a, b, search)) = self.graph_search(kind, &ids) else { return Vec::new() };
        let (from, to) = WHOLE_LINE;
        let Ok(found) = self.graph_found(a, b, search, from, to) else { return Vec::new() };
        let Some(mut existing) =
            found.into_iter().map(|(_, existing)| existing).collect::<Option<Vec<_>>>()
        else {
            return Vec::new();
        };
        // Et tangeringspunkt kan være funnet to ganger.
        let mut seen = Vec::new();
        existing.retain(|id| {
            !seen.contains(id) && {
                seen.push(*id);
                true
            }
        });
        existing
    }

    /// Faller to grafer sammen? Sant når de har samme verdi (innenfor avrundingsfeil) i minst fem
    /// av seksten ujevnt plasserte prøvepunkter der begge er definert.
    fn same_graph(&self, a: ObjectId, b: ObjectId) -> bool {
        let both = [a, b].iter().all(|id| self.get(*id).is_some_and(graph::is_graph));
        if !both {
            return false;
        }
        let mut compared = 0;
        for k in 0..16 {
            let x = -9.37 + 1.213 * f64::from(k);
            let (Some(fa), Some(fb)) = (self.eval_function(a, &[x]), self.eval_function(b, &[x]))
            else {
                return false;
            };
            if !fa.is_finite() || !fb.is_finite() {
                continue;
            }
            // Bare avrundingsstøy (noen få ulp), så `x^2 + 10^13` og `x^2 + 10^13 + 1` ikke regnes
            // som like, mens `(x + 1)^2` og `x^2 + 2x + 1` gjør det.
            if (fa - fb).abs() > 64.0 * f64::EPSILON * (1.0 + fa.abs().max(fb.abs())) {
                return false;
            }
            compared += 1;
        }
        compared >= 5
    }

    /// Feilen å melde når grafen bare kunne søkes numerisk; `None` når alle løsninger er prøvd.
    pub(super) fn nothing_in_range(&self, kind: GraphKind, ids: &[ObjectId]) -> Option<GeoError> {
        super::nothing_in_range(&self.state, kind, ids)
    }
}
