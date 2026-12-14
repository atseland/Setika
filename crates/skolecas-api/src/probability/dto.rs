//! Panelets datatyper: det brukeren har skrevet og valgt (lagres i dokumentet), og alt panelet
//! viser tilbake.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use skolecas_expr::Message;
use skolecas_geo::Construction;

use super::chart;
use crate::ErrorDto;
use crate::hypothesis::TestSettings;

/// Hvilket intervall det spørres om.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Mode {
    /// P(X ≤ b)
    #[default]
    Left,
    /// P(a ≤ X ≤ b)
    Between,
    /// P(X ≥ a)
    Right,
}

/// En av grensene i intervallet.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum BoundKey {
    A,
    B,
}

impl BoundKey {
    pub(super) fn other(self) -> BoundKey {
        match self {
            BoundKey::A => BoundKey::B,
            BoundKey::B => BoundKey::A,
        }
    }
}

impl Mode {
    /// Grensene modusen bruker.
    pub(super) fn bounds(self) -> &'static [BoundKey] {
        match self {
            Mode::Left => &[BoundKey::B],
            Mode::Between => &[BoundKey::A, BoundKey::B],
            Mode::Right => &[BoundKey::A],
        }
    }
}

/// Det brukeren har valgt og skrevet i panelet. Lagres i dokumentet.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Settings {
    pub distribution: String,
    /// Parametrene per fordeling, slik at de huskes når man bytter.
    pub params: BTreeMap<String, BTreeMap<String, String>>,
    pub mode: Mode,
    /// Nedre grense; tom tekst gir en passende standardverdi.
    pub a: String,
    /// Øvre grense.
    pub b: String,
    pub cumulative: bool,
    pub normal_approximation: bool,
    pub test: TestSettings,
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            distribution: "binomial".to_owned(),
            params: BTreeMap::new(),
            mode: Mode::default(),
            a: String::new(),
            b: String::new(),
            cumulative: false,
            normal_approximation: false,
            test: TestSettings::default(),
        }
    }
}

impl Settings {
    pub(super) fn bound(&self, key: BoundKey) -> &str {
        match key {
            BoundKey::A => &self.a,
            BoundKey::B => &self.b,
        }
    }

    pub(super) fn bound_mut(&mut self, key: BoundKey) -> &mut String {
        match key {
            BoundKey::A => &mut self.a,
            BoundKey::B => &mut self.b,
        }
    }
}

/// En feil i ett felt.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct FieldError {
    pub field: String,
    #[serde(flatten)]
    pub error: ErrorDto,
}

pub(crate) fn field_error(field: &str, message: Message) -> FieldError {
    FieldError { field: field.to_owned(), error: message.into() }
}

/// Feilen for et felt som ikke lar seg lese som et tall: forklaringen om desimaltegn når det er
/// et komma som er årsaken, ellers `otherwise`.
pub(crate) fn unread(c: &Construction, field: &str, text: &str, otherwise: Message) -> FieldError {
    let comma = c.parse(text.trim()).err().filter(|e| e.decimal_comma().is_some());
    field_error(field, comma.map_or(otherwise, |e| e.message))
}

/// En parameter slik den vises, med grensene til glideren.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Parameter {
    pub key: &'static str,
    pub symbol: &'static str,
    pub text: String,
    /// `None` når teksten ikke er et tall.
    pub value: Option<f64>,
    pub min: f64,
    pub max: f64,
    pub step: f64,
}

/// En grense i intervallet.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Bound {
    /// `None` når grensen er uendelig.
    pub value: Option<f64>,
    pub text: String,
    /// Ett steg med piltastene.
    pub step: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Moments {
    pub mean: String,
    pub variance: String,
    pub deviation: String,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Approximation {
    pub probability: f64,
    pub text: String,
    pub mean: String,
    pub deviation: String,
    /// Er variansen stor nok (minst 5) til at tilnærmingen er rimelig?
    pub reasonable: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Outcome {
    pub a: Bound,
    pub b: Bound,
    /// F.eks. `P(2 ≤ X ≤ 5)`.
    pub expression: String,
    pub probability: f64,
    pub probability_text: String,
    /// `probability_text` er verdien uten avrunding (grensesnittet skriver `=`, ellers `≈`).
    pub probability_exact: bool,
    pub percent_text: String,
    /// Samme for `percent_text`; prosenten er rundet av til fire siffer og er oftere avrundet.
    pub percent_exact: bool,
    /// Grensene ble regnet ut fra en oppgitt sannsynlighet.
    pub solved: bool,
    /// Sannsynligheten kunne ikke treffes eksakt (diskrete fordelinger).
    pub inexact: bool,
    pub approximation: Option<Approximation>,
    /// Kommandoen som gir samme verdi i algebrafeltet; bare `P(X ≤ b)` har en.
    pub command: Option<String>,
    pub chart: chart::Chart,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Computed {
    pub distribution: &'static str,
    pub discrete: bool,
    pub params: Vec<Parameter>,
    pub moments: Option<Moments>,
    pub error: Option<FieldError>,
    pub result: Option<Outcome>,
}
