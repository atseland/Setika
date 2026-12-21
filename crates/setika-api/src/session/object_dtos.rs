//! Objektene slik grensesnittet får dem (`ObjectDto`), husket mellom hentingene. Under draing
//! endres bare noen få av tusenvis av objekter; de andre gis med samme `Arc` som sist, så
//! `ui_snapshot` slipper å bygge, kode og sammenligne dem på nytt (E10).
//!
//! Et objekt bygges på nytt når det selv eller noe det bygger på (`parents`, i flere ledd) er
//! endret, leser celler i regnearket eller leter i søkeutsnittet og utsnittet er et annet; når
//! fargen regnes ut (fargeregelen leser objekter som ikke er foreldre); og når det venter på et
//! symbolsk svar eller ventet sist. Et punkt med vinkel (`PunktPå`, `PunktIAvstand`) bygges på nytt
//! når radene er endret, siden det viser vinkelen slik raden skrev den (E118). Alle bygges på
//! nytt når et objekt er kommet til eller borte (et navn kan bety noe annet), og når valgene
//! visningen skrives etter er andre ([`Key`]). Debug-bygg sammenligner hvert husket objekt
//! med et nybygget ([`same_as_built`]), så e2e og testene fanger det som ikke er dekket.

use std::collections::HashMap;
use std::sync::Arc;

use setika_doc::{AngleUnit, AnswerForm, Language, Rounding};
use setika_geo::{Construction, GeoObject, ObjectId, TextRow};

use crate::ObjectDto;
use crate::cas::engine::SymbolicCas;
use crate::cas::rows::{Display, changed_since, reads_cells, with_descendants};

/// Det alle objektene skrives etter.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Key {
    pub generation: u64,
    pub frame: u64,
    pub degrees: bool,
    pub rounding: Rounding,
    pub answer_form: AnswerForm,
    pub angle_unit: AngleUnit,
    pub language: Language,
}

/// Objektene fra sist: hvordan de så ut, og DTO-en hver av dem ga.
#[derive(Default)]
pub(crate) struct ObjectDtos {
    key: Option<(Key, Display)>,
    seen: HashMap<ObjectId, GeoObject>,
    built: HashMap<ObjectId, Arc<ObjectDto>>,
    /// Søkeutsnittet ([`Construction::search_view`]) sist.
    view: Option<(f64, f64)>,
    /// Radene sist ([`Construction::rows`]).
    rows: Vec<TextRow>,
    /// Ganger et objekt er bygget på nytt i siste henting; testene ser at det huskede brukes.
    #[cfg(test)]
    pub rebuilt: usize,
}

impl ObjectDtos {
    /// Objektene som vises (alle utenom gliderne en rad eier), i konstruksjonens rekkefølge.
    pub(crate) fn get(
        &mut self,
        key: Key,
        c: &Construction,
        cas: &SymbolicCas,
        display: &Display,
    ) -> Vec<Arc<ObjectDto>> {
        let changed = changed_since(&mut self.seen, c);
        if self.key.as_ref().is_none_or(|(k, d)| *k != key || d != display) || changed.is_none() {
            self.built.clear();
            self.key = Some((key, display.clone()));
        }
        let mut changed = changed.unwrap_or_default();
        // Et nytt søkeutsnitt kan gi et annet søkt intervall (`searched`) med samme verdi.
        let new_view = std::mem::replace(&mut self.view, c.search_view()) != self.view;
        let new_rows = self.rows.as_slice() != c.rows();
        if new_rows {
            self.rows = c.rows().to_vec();
        }
        // Det som leser noe utenom foreldrene (celler, søkeutsnittet), kan vise noe annet uten å
        // være endret, og da også det som bygger på det (D1, som `Reuse::new`). Fargeregelen gir
        // bare objektet selv en annen farge, og ventestatusen følger foreldrene (`is_pending`).
        let before = changed.len();
        changed.extend(
            c.objects().filter(|o| reads_cells(o) || (new_view && searches(o))).map(|o| o.id),
        );
        if changed.len() > before {
            with_descendants(c, &mut changed);
        }
        #[cfg(test)]
        {
            self.rebuilt = 0;
        }
        let mut built = HashMap::with_capacity(self.built.len());
        let mut out = Vec::new();
        for o in c.objects() {
            if display.hides(&o.name) {
                continue;
            }
            let fresh = changed.contains(&o.id)
                || c.is_pending(o.id)
                // Fargeregelen leser objekter som ikke står blant foreldrene.
                || o.style.look.color_rule.is_some()
                // Vinkelen står som raden skrev den (E118).
                || (new_rows && writes_angle(o));
            let dto = match self.built.remove(&o.id) {
                // Ventestatusen står i konstruksjonens bokføring, ikke i objektet: et svar som kom
                // med samme verdi, endrer ikke objektet, men det venter ikke lenger (D2).
                Some(dto) if !fresh && !dto.pending => {
                    #[cfg(debug_assertions)]
                    same_as_built(c, o, cas, display, &dto);
                    dto
                }
                _ => {
                    #[cfg(test)]
                    {
                        self.rebuilt += 1;
                    }
                    Arc::new(crate::object::dto_with(c, o, cas, display))
                }
            };
            built.insert(o.id, Arc::clone(&dto));
            out.push(dto);
        }
        self.built = built;
        out
    }
}

/// Det huskede objektet er det samme som et nybygget (bare i debug-bygg).
#[cfg(debug_assertions)]
fn same_as_built(
    c: &Construction,
    o: &GeoObject,
    cas: &SymbolicCas,
    display: &Display,
    dto: &ObjectDto,
) {
    // Som JSON: et tall som ikke er definert (NaN), er ikke lik seg selv.
    let json = |d: &ObjectDto| serde_json::to_string(d).unwrap_or_default();
    let fresh = crate::object::dto_with(c, o, cas, display);
    assert_eq!(json(dto), json(&fresh), "husket objekt {} er ikke det samme som nybygget", o.name);
}

/// Kan definisjonen vise en vinkel slik raden skrev den ([`Construction::shown_definition_expr`])?
fn writes_angle(o: &GeoObject) -> bool {
    use setika_geo::Definition as Built;
    matches!(o.definition, Built::PointOnObject { .. } | Built::PointAtDistance { .. })
}

/// Kan objektet lete i søkeutsnittet? Bare punkter på grafer (som `uses_view` i setika-geo, uten
/// å se på intervallet) og innebygde definisjoner gjør det.
fn searches(o: &GeoObject) -> bool {
    use setika_geo::Definition as Built;
    matches!(
        o.definition,
        Built::Root { .. }
            | Built::Extremum { .. }
            | Built::GraphIntersection { .. }
            | Built::Inline(_)
    )
}
