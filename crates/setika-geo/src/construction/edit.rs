//! Opprette og endre objekter: add, insert, glidere, set_number, redefine, rename, delete og utseende.

use super::state::default_style;
use super::{Construction, GeoObject, State, literal, normalize};
use crate::compute::analyze;
use crate::expression;
use crate::naming::{NameSeries, Series, is_valid_name, name_error};
use crate::{Definition, GeoError, GeoValue, Labeling, ObjectId, ObjectKind, SliderSpec, Style};
use setika_expr::msg;
use setika_expr::{Expr, UnaryOp};
use std::collections::BTreeSet;
use std::sync::Arc;

impl Construction {
    // Opprette og endre.

    /// Legg til et objekt med automatisk navn. Et uttrykk skrevet som tilordning (`r = 2`,
    /// `A = (1, 2)`, `f(t) = t^2`) får navnet fra tilordningen.
    pub fn add(&mut self, definition: Definition) -> Result<ObjectId, GeoError> {
        let name = match &definition {
            Definition::Expression(Expr::Assign { name, .. }) => Some(name.clone()),
            _ => None,
        };
        self.insert(name, definition)
    }

    /// Legg til et objekt med et bestemt navn.
    pub fn add_named(&mut self, name: &str, definition: Definition) -> Result<ObjectId, GeoError> {
        self.insert(Some(name.to_owned()), definition)
    }

    pub(crate) fn insert(
        &mut self,
        name: Option<String>,
        definition: Definition,
    ) -> Result<ObjectId, GeoError> {
        let id = ObjectId(self.next_id + 1);
        self.insert_at(id, name, definition)?;
        Ok(id)
    }

    /// Sett inn med en bestemt id, som må være ledig.
    pub(crate) fn insert_at(
        &mut self,
        id: ObjectId,
        name: Option<String>,
        definition: Definition,
    ) -> Result<(), GeoError> {
        let labeling = self.labeling;
        let reserved = self.reserved.clone();
        self.edit(|state| Self::insert_object(state, id, name, definition, labeling, &reserved))?;
        self.next_id = self.next_id.max(id.0);
        Ok(())
    }

    pub(super) fn insert_object(
        state: &mut State,
        id: ObjectId,
        name: Option<String>,
        definition: Definition,
        labeling: Labeling,
        reserved: &BTreeSet<String>,
    ) -> Result<(), GeoError> {
        let mut definition = normalize(definition);
        if state.objects.contains_key(&id) {
            return Err(GeoError::InvalidDefinition(msg!("geo.idInUse")));
        }
        // Navnesjekk først, slik at en funksjon som viser til sitt eget navn avvises riktig.
        if let Some(name) = &name {
            if !is_valid_name(name) {
                return Err(name_error(name));
            }
            if state.names.contains_key(name) || claims_derivative(state, name, &definition) {
                return Err(GeoError::NameInUse(name.clone()));
            }
        }
        let analysis = analyze(state, &definition)?;
        let function = analysis.kind == ObjectKind::Function;
        if function
            && let Some(primed) = name.as_deref().and_then(|n| primed_in_use(state, reserved, n))
        {
            return Err(GeoError::NameInUse(primed));
        }
        let auto_named = name.is_none();
        let name = name.unwrap_or_else(|| {
            automatic_name(state, &definition, analysis.kind, |n| {
                state.names.contains_key(n)
                    || reserved.contains(n)
                    || (function && primed_in_use(state, reserved, n).is_some())
            })
        });
        set_function_name(definition.expr_mut(), &name);
        let style = new_style(state, id, &definition, analysis.kind, labeling);
        let object = GeoObject {
            id,
            name: name.clone(),
            style,
            definition,
            kind: analysis.kind,
            value: GeoValue::Undefined,
            auxiliary: false,
            slider: None,
            parents: analysis.parents,
            derived: None,
            lost: Vec::new(),
            split: None,
            named: false,
            incomplete: false,
            approximate: false,
            auto_named,
        };
        Arc::make_mut(&mut state.names).insert(name, id);
        state.objects.insert(id, Arc::new(object));
        state.refresh(id);
        Ok(())
    }

    /// Gi objektet stilen det ville fått om det ble laget nå.
    pub(super) fn dress_as_new(&mut self, id: ObjectId) -> Result<(), GeoError> {
        let object = self.state.get(id)?;
        let style = new_style(&self.state, id, &object.definition, object.kind, self.labeling);
        self.edit(|state| {
            state.get_mut(id)?.style = style;
            Ok(())
        })?;
        self.dress(id, true)
    }

    pub fn add_point(&mut self, x: f64, y: f64) -> Result<ObjectId, GeoError> {
        self.add(Definition::FreePoint { x, y })
    }

    /// Legg til et fritt tall med glider.
    pub fn add_slider(
        &mut self,
        name: Option<&str>,
        value: f64,
        spec: SliderSpec,
    ) -> Result<ObjectId, GeoError> {
        if !spec.is_valid() || !value.is_finite() {
            return Err(GeoError::InvalidDefinition(msg!("geo.sliderBounds")));
        }
        let definition = Definition::Expression(literal(spec.snap(value))?);
        self.begin_group();
        let result = match name {
            Some(name) => self.add_named(name, definition),
            None => self.add(definition),
        }
        .and_then(|id| self.set_slider(id, Some(spec)).map(|()| id));
        match result {
            Ok(id) => {
                self.end_group();
                Ok(id)
            }
            Err(e) => {
                self.cancel_group();
                Err(e)
            }
        }
    }

    /// Endre grensene til en glider uten å runde verdien til steget; ligger den utenfor, flyttes
    /// den til nærmeste grense.
    pub fn set_slider_range(&mut self, id: ObjectId, spec: SliderSpec) -> Result<(), GeoError> {
        if !spec.is_valid() {
            return Err(GeoError::InvalidDefinition(msg!("geo.sliderBounds")));
        }
        self.edit(|state| {
            let current = free_number(state, id)?.value.as_number();
            state.get_mut(id)?.slider = Some(spec);
            match current {
                Some(v) if !(spec.min..=spec.max).contains(&v) => {
                    assign_number(state, id, v.clamp(spec.min, spec.max))
                }
                _ => Ok(()),
            }
        })
    }

    /// Gi et fritt tall en glider, eller fjern den. Verdien tilpasses grensene.
    pub fn set_slider(&mut self, id: ObjectId, spec: Option<SliderSpec>) -> Result<(), GeoError> {
        if spec.is_some_and(|s| !s.is_valid()) {
            return Err(GeoError::InvalidDefinition(msg!("geo.sliderBounds")));
        }
        self.edit(|state| {
            let object = free_number(state, id)?;
            let current = object.value.as_number();
            state.get_mut(id)?.slider = spec;
            match (spec, current) {
                (Some(spec), Some(v)) => assign_number(state, id, spec.snap(v)),
                _ => Ok(()),
            }
        })
    }

    /// Sett verdien til et fritt tall (vinkler i radianer). Glidere holder seg innenfor grensene.
    pub fn set_number(&mut self, id: ObjectId, value: f64) -> Result<(), GeoError> {
        if !value.is_finite() {
            return Err(GeoError::InvalidDefinition(msg!("geo.finite")));
        }
        self.edit(|state| {
            let slider = free_number(state, id)?.slider;
            assign_number(state, id, slider.map_or(value, |s| s.snap(value)))
        })
    }

    /// Gi objektet en ny definisjon. Avhengige objekter beholdes og regnes ut på nytt.
    pub fn redefine(&mut self, id: ObjectId, definition: Definition) -> Result<(), GeoError> {
        let mut definition = normalize(definition);
        let labeling = self.labeling;
        self.edit(|state| {
            let old = state.get(id)?;
            let (old_kind, name) = (old.kind, old.name.clone());
            let old_default = labeling.apply(old.kind, default_style(old.kind, &old.definition));
            let analysis = analyze(state, &definition)?;
            let downstream = state.closure(&[id]);
            if analysis.parents.iter().any(|p| downstream.contains(p)) {
                return Err(GeoError::Cycle);
            }
            set_function_name(definition.expr_mut(), &name);
            let object = state.get_mut(id)?;
            let new_default =
                labeling.apply(analysis.kind, default_style(analysis.kind, &definition));
            if object.style == old_default {
                let visible = object.style.visible;
                object.style = Style { visible, ..new_default };
            } else if analysis.kind != old_kind {
                // Egne valg beholdes; fyll og etikett følger den nye typen.
                object.style.fill_opacity = new_default.fill_opacity;
            }
            object.definition = definition;
            object.kind = analysis.kind;
            object.parents = analysis.parents;
            if object.kind != ObjectKind::Number && object.kind != ObjectKind::Angle
                || !object.parents.is_empty()
            {
                object.slider = None;
            }
            // Avhengige objekter må fortsatt være gyldige, og kan arve en ny type.
            for dependent in state.ordered(&downstream) {
                if dependent != id {
                    state.reanalyze(dependent)?;
                }
            }
            state.recompute(&[id]);
            Ok(())
        })
    }

    /// Gi nytt navn. Uttrykk og formler i regnearket som viser til objektet, oppdateres. Den deriverte `f'` følger med når
    /// `f` får nytt navn (D335), og alt er ett angresteg; ved feil er ingenting endret.
    pub fn rename(&mut self, id: ObjectId, new: &str) -> Result<(), GeoError> {
        self.transaction(|c| {
            let object = c.state.get(id)?;
            let old = object.name.clone();
            // `q'` er alltid den deriverte av funksjonen `q`: har et annet objekt navnet, kan ikke
            // funksjonen hete `q`. Sjekkes før noe får nytt navn.
            if object.kind == ObjectKind::Function
                && old != new
                && let Some(primed) = primed_in_use(&c.state, &c.reserved, new)
            {
                return Err(GeoError::NameInUse(primed));
            }
            c.rename_one(id, new)?;
            c.rename_derivatives(id, &old, new)
        })
    }

    /// Gi objektet et nytt navn motoren har valgt (D363, E104): som [`Self::rename`], men navnet
    /// er fortsatt automatisk og kan vike igjen, og en likning uten navn står fortsatt uten.
    pub fn rename_automatic(&mut self, id: ObjectId, new: &str) -> Result<(), GeoError> {
        self.transaction(|c| {
            let named = c.state.get(id)?.named;
            c.rename(id, new)?;
            c.edit(|state| {
                let object = state.get_mut(id)?;
                object.auto_named = true;
                object.named = named;
                Ok(())
            })
        })
    }

    /// Navnet objektet ville fått om det ble laget nå, uten navn: det første etter slaget som
    /// `taken` ikke har, og `A'` for bildet av `A`. Navnet objektet har, er ledig om `taken` sier
    /// det. `taken` må være sann for bare endelig mange navn; skal navnet velges blant noen
    /// bestemte, brukes [`Self::earliest_name`].
    pub fn automatic_name(
        &self,
        id: ObjectId,
        taken: impl Fn(&str) -> bool,
    ) -> Result<String, GeoError> {
        let object = self.state.get(id)?;
        let taken = |n: &str| taken(n) || self.derivative_blocks(object, n);
        Ok(image_name(&self.state, &object.definition, taken)
            .unwrap_or_else(|| self.series(object).first_free(taken)))
    }

    /// Rekken objektet får automatisk navn fra.
    pub fn name_series(&self, id: ObjectId) -> Result<NameSeries, GeoError> {
        let object = self.state.get(id)?;
        let image = image_name(&self.state, &object.definition, |_| false);
        Ok(NameSeries { image, series: self.series(object) })
    }

    /// Et nytt ledig navn for objektet, også utenom navnene i `extra`. Som [`Self::free_name`], men
    /// i objektets egen rekke: `trekant2` for en trekant og `a_1` for siden `a` i den.
    pub fn next_name(&self, id: ObjectId, extra: &BTreeSet<String>) -> Result<String, GeoError> {
        self.automatic_name(id, |n| self.name_taken(n) || extra.contains(n))
    }

    /// Det av `names` objektet ville valgt om det ble laget nå, uten navn: det som kommer først i
    /// rekken for slaget, og `A'` foran alle for bildet av `A`. `None` når ingen av dem er i rekken.
    pub fn earliest_name<'n>(
        &self,
        id: ObjectId,
        names: impl IntoIterator<Item = &'n str>,
    ) -> Result<Option<&'n str>, GeoError> {
        let object = self.state.get(id)?;
        let NameSeries { image, series } = self.name_series(id)?;
        Ok(names
            .into_iter()
            .filter_map(|n| match image.as_deref() == Some(n) {
                true => Some((None, n)),
                false => Some((Some(series.place(n)?), n)),
            })
            .filter(|(_, n)| !self.derivative_blocks(object, n))
            .min()
            .map(|(_, n)| n))
    }

    /// Heter noe `n'`, kan ikke en funksjon hete `n`: `n'` er alltid den deriverte (D335).
    fn derivative_blocks(&self, object: &GeoObject, n: &str) -> bool {
        object.kind == ObjectKind::Function
            && primed_in_use(&self.state, &self.reserved, n).is_some()
    }

    /// Rekken objektet får automatisk navn fra. Siden i en trekant har sin egen, etter hjørnet
    /// overfor.
    fn series(&self, object: &GeoObject) -> Series {
        self.side_series(object).unwrap_or_else(|| series(&object.definition, object.kind))
    }

    /// Rekken for `object` når det er siden trekanten laget: det første linjestykket mellom to
    /// hjørner etter den siste mangekanten før det som har dem som nabohjørner. `None` for andre
    /// objekter, og når hjørnet overfor ikke gir en bokstav.
    fn side_series(&self, object: &GeoObject) -> Option<Series> {
        let Definition::Segment { a, b } = &object.definition else { return None };
        let ends = |p: &ObjectId, q: &ObjectId| (p, q) == (a, b) || (p, q) == (b, a);
        let mut corners: Option<&[ObjectId]> = None;
        for (_, o) in self.state.objects.iter().take_while(|(id, _)| **id < object.id) {
            match &o.definition {
                Definition::Polygon { points } => {
                    let next = |i: usize| &points[(i + 1) % points.len()];
                    if (0..points.len()).any(|i| ends(&points[i], next(i))) {
                        corners = Some(points);
                    }
                }
                // Et linjestykke til mellom de samme hjørnene har eleven laget selv.
                Definition::Segment { a, b } if ends(a, b) => corners = None,
                _ => {}
            }
        }
        let [p, q, r] = corners? else { return None };
        let opposite = [p, q, r].into_iter().find(|c| *c != a && *c != b)?;
        Series::of_side(&self.get(*opposite)?.name)
    }

    /// Eleven har skrevet navnet objektet har (`A := (3, 3)` i raden som viste `(1, 2)` som `A`):
    /// det viker ikke lenger (D363).
    pub fn mark_written(&mut self, id: ObjectId) -> Result<(), GeoError> {
        if !self.state.get(id)?.auto_named {
            return Ok(());
        }
        self.edit(|state| {
            state.get_mut(id)?.auto_named = false;
            Ok(())
        })
    }

    /// Navnet objektet har, er motorens og kan vike (D363): motoren skrev det selv inn i raden
    /// (punktet fra et klikk på en kurve, `A := Punkt(r(a))`), eller raden eleven skrev det i,
    /// nevner det ikke lenger (`A := (3, 3)` skrevet om til `(3, 3)`). En likning står da uten
    /// navnet foran.
    pub fn mark_automatic(&mut self, id: ObjectId) -> Result<(), GeoError> {
        let object = self.state.get(id)?;
        if object.auto_named && !object.named {
            return Ok(());
        }
        self.edit(|state| {
            let object = state.get_mut(id)?;
            object.auto_named = true;
            object.named = false;
            Ok(())
        })
    }

    fn rename_one(&mut self, id: ObjectId, new: &str) -> Result<(), GeoError> {
        // Navnet en skjult radglider har (`a_r1`), ser ikke eleven: objektet får det, og glideren et
        // nytt skjult navn, med definisjonene som bruker den (E51).
        if self.state.names_row_slider(new)
            && let Ok(slider) = self.state.by_name(new).map(|o| o.id)
            && slider != id
        {
            let base = new
                .rsplit_once("_r")
                .filter(|(_, n)| n.parse::<u32>().is_ok())
                .map_or(new, |(base, _)| base);
            let fresh = (1..)
                .map(|n| format!("{base}_r{n}"))
                .find(|candidate| !self.name_taken(candidate))
                .unwrap_or_default();
            self.rename(slider, &fresh)?;
        }
        self.edit(|state| {
            let old = state.get(id)?.name.clone();
            if old == new {
                return Ok(());
            }
            if !is_valid_name(new) {
                return Err(name_error(new));
            }
            if state.names.contains_key(new)
                || claims_derivative(state, new, &state.get(id)?.definition)
            {
                return Err(GeoError::NameInUse(new.to_owned()));
            }
            let dependents: Vec<ObjectId> =
                state.objects.values().filter(|o| o.parents.contains(&id)).map(|o| o.id).collect();
            for d in &dependents {
                if let Some(expr) = state.get_mut(*d)?.definition.expr_mut() {
                    expression::rename_references(expr, &old, new, &[])?;
                }
            }
            // Vilkår og farger er ikke avhengigheter, så alle objekter må ses gjennom.
            for object in state.objects.values_mut() {
                let look = &object.style.look;
                if look.condition.is_none() && look.color_rule.is_none() {
                    continue;
                }
                for expr in Arc::make_mut(object).style.look.expressions_mut() {
                    expression::rename_references(expr, &old, new, &[])?;
                }
            }
            let names = Arc::make_mut(&mut state.names);
            names.remove(&old);
            names.insert(new.to_owned(), id);
            let object = state.get_mut(id)?;
            object.name = new.to_owned();
            // Et valgt navn vises også for likninger, og det viker ikke (D363).
            object.named = true;
            object.auto_named = false;
            set_function_name(object.definition.expr_mut(), new);
            for d in dependents {
                state.reanalyze(d)?;
            }
            crate::sheet::rename_in_formulas(state, &old, new);
            Ok(())
        })
    }

    /// Den deriverte `f'` (og `f''`) følger navnet når `f` får nytt navn (D335): `q'` og `q''`,
    /// så navnet fortsatt sier hva objektet er. [`Self::rename`] har alt sjekket at navnene er
    /// ledige.
    fn rename_derivatives(&mut self, id: ObjectId, old: &str, new: &str) -> Result<(), GeoError> {
        if old == new {
            return Ok(());
        }
        for order in 1..=3 {
            let primes = "'".repeat(order);
            let renamed = format!("{new}{primes}");
            let derived = self
                .state
                .by_name(&format!("{old}{primes}"))
                .ok()
                .filter(|o| o.parents.contains(&id) && is_derivative(&renamed, &o.definition));
            if let Some(derived) = derived.map(|o| o.id) {
                self.rename_one(derived, &renamed)?;
            }
        }
        Ok(())
    }

    /// Bytt `old` med `new` i et uttrykk utenfor konstruksjonen (en CAS-rad), slik `rename` gjør i
    /// definisjonene: `f'` følger `f`, og bundne variabler (`a` i `g(a) := a^2`) røres ikke.
    pub fn rename_in(expr: &mut Expr, old: &str, new: &str) -> Result<(), GeoError> {
        expression::rename_references(expr, old, new, &[])
    }

    /// Slett objektet og alt som avhenger av det. Returnerer det som ble fjernet.
    pub fn delete(&mut self, id: ObjectId) -> Result<Vec<ObjectId>, GeoError> {
        self.delete_many(&[id])
    }

    pub fn delete_many(&mut self, ids: &[ObjectId]) -> Result<Vec<ObjectId>, GeoError> {
        self.edit(|state| {
            for id in ids {
                state.get(*id)?;
            }
            Ok(state.remove(ids))
        })
    }

    pub fn set_style(&mut self, id: ObjectId, style: Style) -> Result<(), GeoError> {
        self.edit(|state| {
            state.get_mut(id)?.style = style;
            Ok(())
        })
    }

    /// Navnet er valgt av brukeren, så en likning skrives `k: …`.
    /// Står objektet `id` alt definert med `expr`, så å redigere det med `expr`
    /// ([`Self::edit_input`]) ikke ville endret noe? Definisjonen skrevet som uttrykk er lik, og
    /// [`Self::mark_named`] har ingenting å gjøre. Lar den som holder mange objekter i takt med
    /// tekst (CAS-radene), hoppe over dem som ikke er endret, uten å redefinere: det går gjennom
    /// hele konstruksjonen.
    pub fn defined_as(&self, id: ObjectId, expr: &Expr) -> bool {
        let Ok(object) = self.state.get(id) else { return false };
        let region =
            matches!(&object.definition, Definition::Expression(e) if expression::is_region(e));
        let named = object.named || !region || !matches!(expr, Expr::Assign { params: None, .. });
        named && self.state.definition_expr(id).is_ok_and(|now| now == *expr)
    }

    pub(crate) fn mark_named(&mut self, id: ObjectId) -> Result<(), GeoError> {
        let object = self.state.get(id)?;
        let equation =
            matches!(&object.definition, Definition::Expression(e) if expression::is_region(e));
        if object.named || !equation {
            return Ok(());
        }
        self.edit(|state| {
            state.get_mut(id)?.named = true;
            Ok(())
        })
    }

    pub fn set_visible(&mut self, id: ObjectId, visible: bool) -> Result<(), GeoError> {
        self.edit(|state| {
            state.get_mut(id)?.style.visible = visible;
            Ok(())
        })
    }
}

pub(crate) fn free_number(state: &State, id: ObjectId) -> Result<&GeoObject, GeoError> {
    let o = state.get(id)?;
    let number = matches!(o.kind, ObjectKind::Number | ObjectKind::Angle);
    let written = matches!(o.definition, Definition::Expression(_)) && o.derived.is_none();
    if number && o.parents.is_empty() && written { Ok(o) } else { Err(GeoError::NotFreeNumber) }
}

pub(crate) fn assign_number(state: &mut State, id: ObjectId, value: f64) -> Result<(), GeoError> {
    let expr = if state.get(id)?.kind == ObjectKind::Angle {
        Expr::unary(UnaryOp::Degree, literal(value.to_degrees())?)
    } else {
        literal(value)?
    };
    let object = state.get_mut(id)?;
    // Behold skrivemåten når verdien ikke endres.
    let unchanged = object.value.as_number() == Some(value);
    if !unchanged {
        object.definition = Definition::Expression(expr);
        state.recompute(&[id]);
    }
    Ok(())
}

/// Er `definition` den deriverte som navnet `name` (`f'`, `f''`) sier? (D335)
fn is_derivative(name: &str, definition: &Definition) -> bool {
    let value = definition.expr().map(|e| e.assigned_value().unwrap_or(e));
    value.and_then(crate::symbolic::derivative_form).is_some_and(|(derived, _)| derived == name)
}

/// Navnet `f'` (eller `f''`, `f'''`) som et annet objekt enn den deriverte, eller en CAS-rad, alt
/// har: da kan ingen funksjon hete `f`, for `f'` er alltid den deriverte av funksjonen `f` (D335).
pub(crate) fn primed_in_use(
    state: &State,
    reserved: &BTreeSet<String>,
    name: &str,
) -> Option<String> {
    (1..=3).map(|n| format!("{name}{}", "'".repeat(n))).find(|primed| match state.by_name(primed) {
        Ok(o) => !is_derivative(primed, &o.definition),
        Err(_) => reserved.contains(primed),
    })
}

/// Tar et objekt navnet `f'` uten å være den deriverte av funksjonen `f`? `f'` er alltid den
/// deriverte når `f` er en funksjon (D335); `A'` for et punkt og `y'` uten noen `y` er vanlige
/// navn.
pub(crate) fn claims_derivative(state: &State, name: &str, definition: &Definition) -> bool {
    let base = name.trim_end_matches('\'');
    base.len() < name.len()
        && state.by_name(base).is_ok_and(|o| o.kind == ObjectKind::Function)
        && !is_derivative(name, definition)
}

fn set_function_name(expr: Option<&mut Expr>, new: &str) {
    if let Some(Expr::Assign { name, .. }) = expr {
        *name = new.to_owned();
    }
}

fn image_name(state: &State, def: &Definition, taken: impl Fn(&str) -> bool) -> Option<String> {
    let source = match def {
        Definition::PolygonVertex { polygon, index } => {
            // Hjørnet i bildet av en mangekant får navnet til det tilsvarende hjørnet med merke.
            let object = image_source(state, &state.get(*polygon).ok()?.definition)?;
            let Definition::Polygon { points } = &state.get(object).ok()?.definition else {
                return None;
            };
            state.get(*points.get(*index)?).ok()?
        }
        other => state.get(image_source(state, other)?).ok()?,
    };
    let name = format!("{}'", source.name);
    (is_valid_name(&name) && !taken(&name)).then_some(name)
}

/// Stilen objektet `id` får når det lages. Punktene får farge etter tur, etter dem som er laget før.
fn new_style(
    state: &State,
    id: ObjectId,
    definition: &Definition,
    kind: ObjectKind,
    labeling: Labeling,
) -> Style {
    let mut style = labeling.apply(kind, default_style(kind, definition));
    if matches!(kind, ObjectKind::Point | ObjectKind::Point3) {
        let index = state.objects.values().filter(|o| o.kind == kind && o.id < id).count();
        let palette = crate::style::PALETTE;
        style.color = palette[index % palette.len()].to_owned();
    }
    style
}

/// Rekken et objekt med denne definisjonen får automatisk navn fra.
fn series(definition: &Definition, kind: ObjectKind) -> Series {
    match definition {
        Definition::Polygon { points } => Series::of_polygon(points.len()),
        Definition::Expression(expr) if kind == ObjectKind::Locus => Series::of_locus(expr),
        _ => Series::of_kind(kind),
    }
}

/// Navnet motoren gir et nytt objekt uten navn: det første etter slaget som `taken` ikke har. Bildet
/// av `A` under en avbildning heter `A'` når det er ledig.
fn automatic_name(
    state: &State,
    definition: &Definition,
    kind: ObjectKind,
    taken: impl Fn(&str) -> bool,
) -> String {
    image_name(state, definition, &taken)
        .unwrap_or_else(|| series(definition, kind).first_free(taken))
}

/// Som [`transformed_source`], også når avbildningen har skrevne argumenter, `Speil(A, y = x)`.
pub(crate) fn image_source(state: &State, def: &Definition) -> Option<ObjectId> {
    let Definition::Inline(inline) = def else { return transformed_source(def) };
    if !matches!(inline.tool(), "Reflect" | "Rotate" | "Translate" | "Dilate") {
        return None;
    }
    match inline.arguments().first()? {
        Expr::Symbol(name) => state.by_name(name).ok().map(|o| o.id),
        _ => None,
    }
}

/// Objektet en avbildning lager et bilde av.
pub(crate) fn transformed_source(def: &Definition) -> Option<ObjectId> {
    match def {
        Definition::Reflect { object, .. }
        | Definition::Rotate { object, .. }
        | Definition::Translate { object, .. }
        | Definition::Dilate { object, .. } => Some(*object),
        _ => None,
    }
}
