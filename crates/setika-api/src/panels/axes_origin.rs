//! Aksene i 2D-grafikken følger det som er synlig (E80). En sending til grafikken (diagram fra
//! regnearket, regresjon, datasett) som kommer alene, setter aksenavn og målestokk og husker
//! hvilke objekter som gjorde det (`GraphicsView::axes_from`: alle seriene i et linjediagram). Prinsippet er stedfortrederens
//! (kjoring/2026-12-16/logg.md 02:15), og lagringen i fila PLs valg 2026-12-17:
//! - Er ingen av objektene synlige lenger (skjult eller slettet), går aksene tilbake til x/y og
//!   1:1, og grensesnittet tilpasser utsnittet. Det skjer i samme angresteg som endringen.
//! - Får et av objektene nytt navn, følger opphavet med i samme angresteg ([`AxesOrigin`]).
//! - Kommer en sirkel eller mangekant til mens målestokken er strukket av sendingen, låses 1:1.
//! - Figuren til en deloppgave der ingen av objektene er med, tegnes med x/y og 1:1.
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
        axes_from: Vec::new(),
        ..view.clone()
    }
}

/// Objektene i opphavet som kan tegnes og vises.
fn shown(c: &Construction, names: &[String]) -> Vec<ObjectId> {
    names.iter().filter_map(|name| c.find(name)).filter(|id| drawable(c, *id)).collect()
}

/// Opphavet slik det var før en kommando: navnene og objektene de hørte til. Etter kommandoen
/// avslører et objekt med et annet navn at det er gitt nytt navn (objektinnstillingene, en
/// redigert definisjon), og opphavet følger med.
pub(crate) struct AxesOrigin(Vec<(String, ObjectId)>);

impl Session {
    /// Opphavet til aksene nå, til [`Session::follow_axes_origin`] etter kommandoen.
    pub(crate) fn axes_origin(&self) -> AxesOrigin {
        let c = self.construction_of(SurfaceKind::Plane);
        let names = &self.frame.views.graphics.axes_from;
        AxesOrigin(names.iter().filter_map(|n| Some((n.clone(), c.find(n)?))).collect())
    }

    /// Etter en endring på planet: stemmer aksene fortsatt med objektene som satte dem? Gjør
    /// ingenting uten en sending som satte dem. `before` er opphavet før endringen.
    pub(crate) fn follow_axes_origin(&mut self, before: &AxesOrigin) {
        if self.frame.views.graphics.axes_from.is_empty() {
            return;
        }
        let c = self.construction_of(SurfaceKind::Plane);
        let mut settings = self.settings();
        let view = &mut settings.graphics;
        let mut changed = false;
        for (old, id) in &before.0 {
            if let Some(object) = c.get(*id)
                && object.name != *old
                && !object.name.is_empty()
                && let Some(slot) = view.axes_from.iter_mut().find(|n| *n == old)
            {
                slot.clone_from(&object.name);
                changed = true;
            }
        }
        let origin = shown(c, &view.axes_from);
        if origin.is_empty() {
            *view = plain(view);
            changed = true;
        } else if !view.lock_ratio {
            // Sendingen og det den bygger på, er ikke elevens former (histogrammet er søyler).
            let own: BTreeSet<ObjectId> = c.lineage(&origin).into_iter().collect();
            let others: BTreeSet<ObjectId> = c
                .objects()
                .map(|o| o.id)
                .filter(|id| !own.contains(id) && drawable(c, *id))
                .collect();
            if has_form(c, &others) {
                view.lock_ratio = true;
                view.ratio = 1.0;
                changed = true;
            }
        }
        if changed {
            self.set_views_with_last_step(settings);
        }
    }

    /// Visningen figuren med objektene `ids` tegnes med: uten sendingens aksenavn og målestokk når
    /// ingen av objektene som satte dem, er med i figuren (en annen deloppgave).
    pub(crate) fn figure_view(&self, ids: &BTreeSet<ObjectId>) -> GraphicsView {
        let view = &self.frame.views.graphics;
        let c = self.construction_of(SurfaceKind::Plane);
        let included =
            view.axes_from.iter().any(|name| c.find(name).is_some_and(|id| ids.contains(&id)));
        if view.axes_from.is_empty() || included { view.clone() } else { plain(view) }
    }
}
