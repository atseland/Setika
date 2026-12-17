//! Aksene i 2D-grafikken følger det som er synlig (E80). En sending til grafikken (diagram fra
//! regnearket, regresjon, datasett) som kommer alene, setter aksenavn og målestokk og husker
//! hvilket objekt som gjorde det (`GraphicsView::axes_from`). Prinsippet er stedfortrederens
//! (kjoring/logg.md 02:15), og lagringen i fila PLs valg 2026-12-17:
//! - Er objektet ikke synlig lenger (skjult eller slettet), går aksene tilbake til x/y og 1:1, og
//!   grensesnittet tilpasser utsnittet. Det skjer i samme angresteg som endringen.
//! - Kommer en sirkel eller mangekant til mens målestokken er strukket av sendingen, låses 1:1.
//! - Figuren til en deloppgave der objektet ikke er med, tegnes med x/y og 1:1.
//! - Endrer eleven aksenavn eller målestokk selv, sender grensesnittet valgene uten feltet
//!   (`applySettings` i `ui/src/state/prefs.ts`), så elevens valg står.

use std::collections::BTreeSet;

use setika_doc::GraphicsView;
use setika_geo::{Construction, ObjectId};

use crate::render::view_fit::{drawable, has_form};
use crate::{Session, SurfaceKind};

/// Visningen uten det sendingen satte: aksene heter x og y og har samme målestokk.
fn plain(view: &GraphicsView) -> GraphicsView {
    GraphicsView {
        x_label: String::new(),
        y_label: String::new(),
        lock_ratio: true,
        ratio: 1.0,
        axes_from: None,
        ..view.clone()
    }
}

/// Objektet `name` når det kan tegnes og vises.
fn shown(c: &Construction, name: &str) -> Option<ObjectId> {
    c.find(name).filter(|id| drawable(c, *id))
}

impl Session {
    /// Etter en endring på planet: stemmer aksene fortsatt med objektet som satte dem? Gjør ingenting
    /// uten en sending som satte dem.
    pub(crate) fn follow_axes_origin(&mut self) {
        let Some(name) = self.frame.views.graphics.axes_from.clone() else {
            return;
        };
        let c = self.construction_of(SurfaceKind::Plane);
        let mut settings = self.settings();
        let view = &mut settings.graphics;
        match shown(c, &name) {
            None => *view = plain(view),
            Some(origin) if !view.lock_ratio => {
                // Sendingen og det den bygger på, er ikke elevens former (histogrammet er søyler).
                let own: BTreeSet<ObjectId> = c.lineage(&[origin]).into_iter().collect();
                let others: BTreeSet<ObjectId> = c
                    .objects()
                    .map(|o| o.id)
                    .filter(|id| !own.contains(id) && drawable(c, *id))
                    .collect();
                if !has_form(c, &others) {
                    return;
                }
                view.lock_ratio = true;
                view.ratio = 1.0;
            }
            Some(_) => return,
        }
        self.set_views_with_last_step(settings);
    }

    /// Visningen figuren med objektene `ids` tegnes med: uten sendingens aksenavn og målestokk når
    /// objektet som satte dem, ikke er med i figuren (en annen deloppgave).
    pub(crate) fn figure_view(&self, ids: &BTreeSet<ObjectId>) -> GraphicsView {
        let view = &self.frame.views.graphics;
        let c = self.construction_of(SurfaceKind::Plane);
        match &view.axes_from {
            Some(name) if !c.find(name).is_some_and(|id| ids.contains(&id)) => plain(view),
            _ => view.clone(),
        }
    }
}
