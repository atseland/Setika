//! Poster fra sannsynlighetspanelet i besvarelsen (B20, brukerens valg O3 2026-12-14): «Sett inn i
//! besvarelsen» legger utregningen panelet viser, til nederst i CAS-loggen i 2D, som en egen rad.
//! Raden følger ●/○, deloppgavene, sletting og angring som andre CAS-rader. Den lagrer fordelingen,
//! parametrene og hendelsen; svaret regnes ut på nytt hver gang raden vises
//! (`rows::post_row`), så det mellomlagrede svaret i filen er ikke fasit.

use serde::{Deserialize, Serialize};
use setika_expr::{Expr, msg};
use setika_geo::Construction;
use std::collections::BTreeMap;

use super::{MAX_STATE, Mode, Settings, compute, family, field_text, full_number};
use crate::ErrorDto;

/// Én post: det som skal til for å regne svaret ut igjen. Grensene står slik eleven skrev dem
/// (E38 (25)); en tom grense (panelets standardverdi) er skrevet ut.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct Post {
    pub distribution: String,
    /// Parametrene slik de står i feltene (`20`, `0.3`, eller navnet på en glider).
    pub params: BTreeMap<String, String>,
    pub mode: Mode,
    /// Nedre grense; tom for `P(X ≤ b)`.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub a: String,
    /// Øvre grense; tom for `P(X ≥ a)`.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub b: String,
    /// Felt fra en nyere underversjon, som skrives tilbake uendret.
    #[serde(flatten)]
    pub unknown: setika_doc::UnknownFields,
}

impl Post {
    /// Posten for det panelet viser med `settings`. Feiler når panelet ikke har et svar.
    pub(crate) fn from_panel(c: &Construction, settings: &Settings) -> Result<Post, ErrorDto> {
        let computed = compute(c, settings, None);
        let Some(outcome) = computed.result else {
            return Err(computed.error.map_or_else(|| msg!("prob.number").into(), |e| e.error));
        };
        let params = computed.params.iter().map(|p| (p.key.to_owned(), p.text.clone())).collect();
        // Grensen slik den er skrevet (en glider, `2.2`), så posten regnes som panelet. En tom
        // grense er panelets standardverdi og skrives ut.
        let written = |text: &str, shown: String| match text.trim() {
            "" => shown,
            t => t.to_owned(),
        };
        let (a, b) = match settings.mode {
            Mode::Left => (String::new(), written(&settings.b, outcome.b.text)),
            Mode::Right => (written(&settings.a, outcome.a.text), String::new()),
            Mode::Between => {
                (written(&settings.a, outcome.a.text), written(&settings.b, outcome.b.text))
            }
        };
        let post = Post {
            distribution: computed.distribution.to_owned(),
            params,
            mode: settings.mode,
            a,
            b,
            unknown: setika_doc::UnknownFields::new(),
        };
        let size = serde_json::to_string(&post).map_or(usize::MAX, |t| t.len());
        if size > MAX_STATE {
            return Err(msg!("prob.tooLargeSettings").into());
        }
        Ok(post)
    }

    /// Panelets innstillinger med denne fordelingen, parametrene og hendelsen.
    fn settings(&self) -> Settings {
        let mut params = BTreeMap::new();
        params.insert(self.distribution.clone(), self.params.clone());
        Settings {
            distribution: self.distribution.clone(),
            params,
            mode: self.mode,
            a: self.a.clone(),
            b: self.b.clone(),
            ..Settings::default()
        }
    }

    /// Posten skrevet ut: `Binomisk(20, 0.3): P(X ≥ 8)`. Kommandonavnet er det samme som i CAS.
    pub(crate) fn text(&self) -> String {
        let family = family(&self.distribution);
        let params: Vec<String> = family
            .slots
            .iter()
            .map(|slot| {
                self.params
                    .get(slot.key)
                    .filter(|t| !t.trim().is_empty())
                    .cloned()
                    .unwrap_or_else(|| field_text(slot.default))
            })
            .collect();
        let event = match self.mode {
            Mode::Left => format!("P(X ≤ {})", self.b),
            Mode::Between => format!("P({} ≤ X ≤ {})", self.a, self.b),
            Mode::Right => format!("P(X ≥ {})", self.a),
        };
        format!("{}({}): {event}", family.kind.command(), params.join(", "))
    }

    /// Sannsynligheten, regnet ut mot objektene nå, som tall med alle sifrene.
    pub(crate) fn value(&self, c: &Construction) -> Result<Expr, ErrorDto> {
        let computed = compute(c, &self.settings(), None);
        match (computed.result, computed.error) {
            (Some(outcome), _) => {
                full_number(outcome.probability).ok_or_else(|| msg!("prob.number").into())
            }
            (None, Some(e)) => Err(e.error),
            (None, None) => Err(msg!("prob.number").into()),
        }
    }
}
