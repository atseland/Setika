//! Objektene en CAS-rad venter med. Er raden skrevet om til noe som ikke gir objektet (et navn
//! mangler), finnes det ikke for noe annet: det tas ut av figuren, så verken navneoppslag, tolkning,
//! tegning eller objektlister ser den gamle verdien (D366), og navnet er ledig. Id, stil og navn
//! huskes, og objektet kommer tilbake med dem når raden gir det igjen
//! ([`Construction::edit_input`]). Ligger i tilstanden, så angre og gjør om tar det med.

use super::{Construction, GeoObject, State};
use crate::{Definition, GeoError, GeoValue, ObjectId, Record};
use setika_expr::Expr;
use std::collections::BTreeSet;
use std::sync::Arc;

impl Construction {
    /// Ta objektene i `group` (løsningene av ett kall, hovedobjektet først) ut av figuren til raden
    /// som eier dem, gir dem igjen. Alt som bygger på dem, slettes.
    pub fn rest(&mut self, group: &[ObjectId]) -> Result<(), GeoError> {
        let Some(&first) = group.first() else { return Ok(()) };
        self.edit(|state| {
            let kept: Vec<GeoObject> =
                group.iter().map(|id| state.get(*id).cloned()).collect::<Result<_, _>>()?;
            state.remove(group);
            state.resting.insert(first, kept.into());
            Ok(())
        })
    }

    /// Som [`Self::rest`], men objektene står: en annen rad tar dem over med det som bygger på dem.
    /// Raden som eide dem, venter med en kopi, som har stilen og en egen id. Gir id-en raden venter
    /// med.
    pub fn rest_copy(&mut self, group: &[ObjectId]) -> Result<Option<ObjectId>, GeoError> {
        let mut kept: Vec<GeoObject> =
            group.iter().map(|id| self.state.get(*id).cloned()).collect::<Result<_, _>>()?;
        for object in &mut kept {
            self.next_id += 1;
            object.id = ObjectId(self.next_id);
        }
        let Some(first) = kept.first().map(|o| o.id) else { return Ok(None) };
        self.edit(|state| {
            state.resting.insert(first, kept.into());
            Ok(())
        })?;
        Ok(Some(first))
    }

    /// Raden som nå gir objektet `id`, er en annen enn før: det får stilen raden venter med
    /// (`waiting`), ellers den et nytt objekt får. Om det er vist, endres ikke.
    pub fn restyle(&mut self, id: ObjectId, waiting: Option<ObjectId>) -> Result<(), GeoError> {
        let kept = waiting.and_then(|w| self.resting(w)?.first()).map(|o| o.style.clone());
        self.transaction(|c| {
            let visible = c.state.get(id)?.style.visible;
            match kept {
                Some(style) => c.edit(|state| {
                    state.get_mut(id)?.style = style;
                    Ok(())
                })?,
                None => c.dress_as_new(id)?,
            }
            c.set_visible(id, visible)
        })
    }

    /// Objektene en rad venter med under id-en `id`: hovedobjektet og de andre løsningene.
    pub fn resting(&self, id: ObjectId) -> Option<&[GeoObject]> {
        self.state.resting.get(&id).map(|group| &**group)
    }

    pub fn is_resting(&self, id: ObjectId) -> bool {
        self.state.resting.contains_key(&id)
    }

    /// Glem objektene ingen av `owners` venter med lenger (raden er slettet eller gir noe annet).
    pub fn retain_resting(&mut self, owners: &BTreeSet<ObjectId>) {
        if self.state.resting.keys().all(|id| owners.contains(id)) {
            return;
        }
        // Rører ingen objekter i figuren, så endringen kan ikke avvises.
        let _ = self.edit(|state| {
            state.resting.retain(|id, _| owners.contains(id));
            Ok(())
        });
    }

    /// Sett objektet `id` inn i figuren igjen, rett før det får den nye definisjonen `expr`; med
    /// `all` også de andre løsningene. Navnet er det gamle når det er ledig, ellers neste ledige.
    /// Skriver ikke `expr` navnet, er det motorens (D363). Gir id-ene, tomt når objektet ikke
    /// venter.
    pub(crate) fn wake(
        &mut self,
        id: ObjectId,
        expr: &Expr,
        all: bool,
    ) -> Result<Vec<ObjectId>, GeoError> {
        let Some(group) = self.state.resting.get(&id).cloned() else { return Ok(Vec::new()) };
        let written = matches!(expr, Expr::Assign { .. });
        let count = if all { group.len() } else { 1 };
        for (at, kept) in group.iter().take(count).enumerate() {
            let own = at == 0 && written;
            let free = !self.state.names.contains_key(&kept.name)
                && (own || !self.reserved.contains(&kept.name));
            let name = match free {
                true => kept.name.clone(),
                false => self.free_name(kept.kind, &BTreeSet::new()),
            };
            self.edit(|state| {
                state.resting.remove(&id);
                Arc::make_mut(&mut state.names).insert(name.clone(), kept.id);
                let object = GeoObject {
                    name,
                    // Det den gamle definisjonen bygde på, kan være borte; den nye kommer straks.
                    parents: Vec::new(),
                    value: GeoValue::Undefined,
                    derived: None,
                    lost: Vec::new(),
                    split: None,
                    named: own,
                    auto_named: kept.auto_named || !own,
                    ..kept.clone()
                };
                state.objects.insert(kept.id, Arc::new(object));
                Ok(())
            })?;
        }
        Ok(group.iter().take(count).map(|o| o.id).collect())
    }

    /// Objektene raden venter med under `id`, på lagringsform. Definisjonen er ikke med: den
    /// gjelder ikke lenger.
    pub fn resting_records(&self, id: ObjectId) -> Vec<Record> {
        let group = self.resting(id).unwrap_or_default();
        group
            .iter()
            .map(|o| Record {
                order: 0,
                name: o.name.clone(),
                kind: o.kind,
                definition: String::new(),
                tool: String::new(),
                args: Vec::new(),
                style: o.style.clone(),
                auxiliary: false,
                slider: None,
                auto_named: o.auto_named,
                side: false,
                hidden_with_sides: o.hidden_with_sides,
            })
            .collect()
    }

    /// Les inn igjen det [`Self::resting_records`] ga. Gir id-en raden venter med.
    pub fn import_resting(&mut self, records: &[Record]) -> Option<ObjectId> {
        let group: Vec<GeoObject> = records
            .iter()
            .map(|r| {
                self.next_id += 1;
                GeoObject {
                    id: ObjectId(self.next_id),
                    name: r.name.clone(),
                    definition: Definition::Expression(Expr::int(0)),
                    kind: r.kind,
                    value: GeoValue::Undefined,
                    style: r.style.clone(),
                    auxiliary: false,
                    slider: None,
                    parents: Vec::new(),
                    derived: None,
                    lost: Vec::new(),
                    split: None,
                    named: false,
                    incomplete: false,
                    approximate: false,
                    auto_named: r.auto_named,
                    side: false,
                    hidden_with_sides: r.hidden_with_sides,
                }
            })
            .collect();
        let first = group.first()?.id;
        self.state.resting.insert(first, group.into());
        Some(first)
    }
}

impl State {
    /// Fjern `ids` og alt som bygger på dem. Gir det som gikk, med foreldre foran barn.
    pub(super) fn remove(&mut self, ids: &[ObjectId]) -> Vec<ObjectId> {
        let doomed = self.ordered(&self.closure(ids));
        for id in &doomed {
            if let Some(o) = self.objects.remove(id) {
                Arc::make_mut(&mut self.names).remove(&o.name);
                self.deferred.pending.remove(id);
                self.loci.remove(id);
            }
        }
        doomed
    }
}
