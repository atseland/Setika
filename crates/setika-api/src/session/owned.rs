//! Hvert objekt har en rad i CAS-loggen. Dette er det ene stedet regelen håndheves: en handling
//! som kan lage objekter, går gjennom [`Session::with_rows`], og det den lager som ingen rad eier,
//! får en figurrad i samme angresteg.

use std::collections::{BTreeMap, BTreeSet};

use setika_expr::Expr;
use setika_geo::spreadsheet::Relocation;
use setika_geo::{Construction, GeoError, ObjectId};

use super::Session;
use crate::storage::document;

/// Kommandoene utenfor CAS som lager objekter: Python, regnearket og tabellen. Klikkverktøyene i CAS og CAS-radene selv går
/// gjennom samme steg fra `session/`. Diagrammene og regresjonen fra regnearket kaller
/// [`Session::with_rows`] selv, fordi målestokken skal inn i angresteget etter radene.
pub(crate) const MAKES_OBJECTS: [&str; 3] =
    ["python_to_graphics", "sheet_make_list", "table_manual_set"];

/// Det som fantes før handlingen.
pub(crate) struct Before {
    ids: BTreeSet<ObjectId>,
    /// Definisjonen til hvert objekt en rad viser, og radens tekst.
    definitions: BTreeMap<ObjectId, (Expr, String)>,
}

impl Session {
    /// Start en handling som kan lage objekter: ett angresteg, og nye objekter får ikke navn som
    /// en CAS-rad alt gir en verdi.
    pub(crate) fn begin_rows(&mut self) -> Before {
        let mut before = self.begin_row_write();
        let rows = document::rows(&self.surface.construction);
        before.definitions = crate::cas::rows::shown_definitions(&self.surface.construction, &rows);
        before
    }

    /// Som [`Self::begin_rows`] for en handling der eleven skriver eller viser en CAS-rad (også med
    /// «Lag glider»): radene er kilden, så
    /// ingen rad skrives om etter objektet sitt (`follow_definitions`). Et objekt som har fått en
    /// annen definisjon fordi en rad over er skrevet om, følger raden, ikke omvendt (#44).
    pub(crate) fn begin_row_write(&mut self) -> Before {
        self.end_gesture();
        self.surface.construction.begin_group();
        let rows = document::rows(&self.surface.construction);
        self.surface.construction.reserve_names(crate::cas::rows::defined_names(&rows));
        Before {
            ids: self.surface.construction.objects().map(|o| o.id).collect(),
            definitions: BTreeMap::new(),
        }
    }

    /// Avslutt handlingen: nye objekter ingen rad eier, får en rad, og rader som viser et objekt
    /// som har fått ny definisjon, skrives om.
    pub(crate) fn end_rows(&mut self, before: Before) {
        self.surface.construction.reserve_names(Default::default());
        let made: Vec<ObjectId> = self
            .surface
            .construction
            .objects()
            .map(|o| o.id)
            .filter(|id| !before.ids.contains(id))
            .collect();
        let rows = document::rows(&self.surface.construction);
        // Endrer bare radene, så det kan ikke feile på objektene.
        let _ = self.change_rows(rows, |c, rows| {
            crate::cas::rows::follow_definitions(c, rows, &before.definitions);
            crate::cas::rows::give_rows(c, rows, &made);
            Ok(())
        });
        self.settle_refusals();
        self.surface.construction.end_group();
    }

    /// Gjør `act` som én handling der alt den lager, får en rad.
    pub(crate) fn with_rows<T>(&mut self, act: impl FnOnce(&mut Self) -> T) -> T {
        let before = self.begin_rows();
        let out = act(self);
        self.end_rows(before);
        out
    }

    /// Gjør `act`, som flytter celler i regnearket, som ett angresteg der CAS-radene som viser til
    /// cellene, følger med ([`crate::cas::rows::relocate_rows`]). `act` gir flyttingen, eller
    /// `None` når det som viser til cellene, skal stå.
    pub(crate) fn with_moved_cells(
        &mut self,
        act: impl FnOnce(&mut Construction) -> Result<Option<Relocation>, GeoError>,
    ) -> Result<(), GeoError> {
        self.with_rows(|s| {
            let Some(to) = act(&mut s.surface.construction)? else { return Ok(()) };
            let rows = document::rows(&s.surface.construction);
            s.change_rows(rows, |c, rows| {
                crate::cas::rows::relocate_rows(c, rows, to);
                Ok(())
            })
        })
    }

    /// [`Self::with_rows`] for en handling som skriver en CAS-rad ([`Self::begin_row_write`]).
    pub(crate) fn with_row_write<T>(&mut self, act: impl FnOnce(&mut Self) -> T) -> T {
        let before = self.begin_row_write();
        let out = act(self);
        self.end_rows(before);
        out
    }
}
