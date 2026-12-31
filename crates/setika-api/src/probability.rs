//! Sannsynlighetspanelet: fordelinger med parametre, sannsynligheten for et intervall (begge
//! veier), graf og tabell, og panelets tilstand i dokumentet.
//!
//! Grensesnittet sender tekstene slik de står i feltene og får tilbake alt det skal vise.
//! Feltene kan inneholde uttrykk (`1/3`, `95 %`, navnet på en glider); desimaltegnet er punktum.

mod cas;
mod chart;
mod dto;
mod far_tail;
#[cfg(test)]
mod tests;
mod text;

use crate::errors::Reason;
use crate::wire::{arguments, reply};
pub(crate) use cas::{cas_value, computed_in_answer, exact_in_comparison, fraction_note};
pub use chart::Chart;
pub(crate) use chart::{Region, chart};
pub use dto::{
    Approximation, Bound, BoundKey, Computed, FieldError, Mode, Moments, Outcome, Panel, Parameter,
    Settings, Tab,
};
pub(crate) use dto::{field_error, unread};
pub(crate) use far_tail::{beyond_float_digits, far_tail_shown};
use setika_expr::Message;
use setika_expr::msg;
pub(crate) use text::{
    box_text, probability_exact, probability_text, significant, value_exact, value_text,
};

use serde::Deserialize;
use serde_json::Value;
use setika_geo::Construction;
use setika_num::interval::{
    Bounds, DefaultSpan, Tail, ceil_tolerant as ceil, default_bounds_continuous,
    default_bounds_discrete, discrete_cdf, discrete_upper, floor_tolerant as floor,
    round_to_spread as rounded, solve_continuous, solve_discrete, spread as interval_spread,
};
use setika_num::{
    Binomial, ChiSquared, Continuous, Discrete, DistributionFamily, Exponential, Hypergeometric,
    Normal, Poisson, StudentT, Uniform,
};

use crate::Session;
use crate::cas::rows::field_number;
use crate::format::field_text;
use crate::hypothesis::TestReply;
use crate::hypothesis::TestSettings;

/// Nøkkelen panelet har i konstruksjonen.
pub(crate) const PANEL: &str = "probability";
/// Største tillatte lagrede tilstand.
const MAX_STATE: usize = 300_000;

// Fordelingene.

struct Slot {
    key: &'static str,
    symbol: &'static str,
    default: f64,
    min: f64,
    max: f64,
    step: f64,
}

const fn slot(
    key: &'static str,
    symbol: &'static str,
    default: f64,
    min: f64,
    max: f64,
    step: f64,
) -> Slot {
    Slot { key, symbol, default, min, max, step }
}

struct Family {
    kind: DistributionFamily,
    slots: &'static [Slot],
}

/// Glidere og standardverdier per familie; navn og kommandoer eies av `setika-num`.
const FAMILIES: &[Family] = &[
    Family {
        kind: DistributionFamily::Binomial,
        slots: &[slot("n", "n", 10.0, 1.0, 100.0, 1.0), slot("p", "p", 0.5, 0.0, 1.0, 0.01)],
    },
    Family {
        kind: DistributionFamily::Hypergeometric,
        slots: &[
            slot("population", "N", 50.0, 1.0, 200.0, 1.0),
            slot("successes", "M", 20.0, 0.0, 50.0, 1.0),
            slot("draws", "n", 10.0, 0.0, 50.0, 1.0),
        ],
    },
    Family {
        kind: DistributionFamily::Poisson,
        slots: &[slot("lambda", "λ", 4.0, 0.1, 30.0, 0.1)],
    },
    Family {
        kind: DistributionFamily::Normal,
        slots: &[slot("mu", "μ", 0.0, -10.0, 10.0, 0.1), slot("sigma", "σ", 1.0, 0.1, 10.0, 0.1)],
    },
    Family {
        kind: DistributionFamily::Uniform,
        slots: &[slot("low", "a", 0.0, -10.0, 10.0, 0.1), slot("high", "b", 1.0, -10.0, 10.0, 0.1)],
    },
    Family {
        kind: DistributionFamily::Exponential,
        slots: &[slot("lambda", "λ", 1.0, 0.1, 10.0, 0.1)],
    },
    Family {
        kind: DistributionFamily::StudentT,
        slots: &[slot("df", "df", 10.0, 1.0, 100.0, 1.0)],
    },
    Family {
        kind: DistributionFamily::ChiSquared,
        slots: &[slot("df", "df", 4.0, 1.0, 60.0, 1.0)],
    },
];

pub(crate) enum Model {
    Discrete(Box<dyn Discrete>),
    Continuous { family: &'static str, d: Box<dyn Continuous> },
}

fn whole(value: f64, max: f64) -> Option<u64> {
    (value.fract() == 0.0 && value >= 0.0 && value <= max).then_some(value as u64)
}

/// Lag fordelingen, eller si hvilken parameter som er ugyldig.
pub(crate) fn model(family: &'static str, v: &[f64]) -> Result<Model, FieldError> {
    let discrete = |d: Box<dyn Discrete>| Ok(Model::Discrete(d));
    let continuous = |d: Box<dyn Continuous>| Ok(Model::Continuous { family, d });
    let positive = |key: &str, symbol: &str, x: f64| {
        if x > 0.0 && x <= 1e9 {
            Ok(x)
        } else {
            Err(field_error(key, msg!("prob.positiveLimit", symbol = symbol)))
        }
    };
    let moderate = |key: &str, symbol: &str, x: f64| {
        if x.abs() <= 1e12 {
            Ok(x)
        } else {
            Err(field_error(key, msg!("prob.finite", symbol = symbol)))
        }
    };
    match (family, v) {
        ("binomial", &[n, p]) => {
            let n = whole(n, 1e9).ok_or_else(|| field_error("n", msg!("prob.n")))?;
            let d = Binomial::new(n, p).ok_or_else(|| field_error("p", msg!("prob.p")))?;
            discrete(Box::new(d))
        }
        ("hypergeometric", &[population, successes, draws]) => {
            let size = whole(population, 100_000.0)
                .filter(|n| *n > 0)
                .ok_or_else(|| field_error("population", msg!("prob.population")))?;
            let part = |key: &str, symbol: &str, x: f64| {
                whole(x, population)
                    .ok_or_else(|| field_error(key, msg!("prob.part", symbol = symbol)))
            };
            let successes = part("successes", "M", successes)?;
            let draws = part("draws", "n", draws)?;
            let d = Hypergeometric::new(size, successes, draws)
                .ok_or_else(|| field_error("population", msg!("prob.parameters")))?;
            discrete(Box::new(d))
        }
        ("poisson", &[lambda]) => {
            let d = Poisson::new(positive("lambda", "λ", lambda)?);
            discrete(Box::new(d.ok_or_else(|| field_error("lambda", msg!("prob.lambda")))?))
        }
        ("normal", &[mu, sigma]) => {
            let mu = moderate("mu", "μ", mu)?;
            let sigma = if sigma > 0.0 && sigma <= 1e12 {
                sigma
            } else {
                return Err(field_error("sigma", msg!("prob.sigmaPositive")));
            };
            let d = Normal::new(mu, sigma);
            continuous(Box::new(d.ok_or_else(|| field_error("sigma", msg!("prob.sigma")))?))
        }
        ("uniform", &[low, high]) => {
            let (low, high) = (moderate("low", "a", low)?, moderate("high", "b", high)?);
            let d =
                Uniform::new(low, high).ok_or_else(|| field_error("high", msg!("prob.aBelowB")))?;
            continuous(Box::new(d))
        }
        ("exponential", &[lambda]) => {
            let d = Exponential::new(positive("lambda", "λ", lambda)?);
            continuous(Box::new(d.ok_or_else(|| field_error("lambda", msg!("prob.lambda")))?))
        }
        ("studentT", &[df]) => {
            let d = StudentT::new(positive("df", "df", df)?);
            continuous(Box::new(d.ok_or_else(|| field_error("df", msg!("prob.df")))?))
        }
        ("chiSquared", &[df]) => {
            let d = ChiSquared::new(positive("df", "df", df)?);
            continuous(Box::new(d.ok_or_else(|| field_error("df", msg!("prob.df")))?))
        }
        _ => Err(field_error("distribution", msg!("prob.unknownDistribution"))),
    }
}

/// Utvid gliderens område så verdien får plass.
fn slider_range(slot: &Slot, value: f64) -> (f64, f64) {
    let round_up = |x: f64| {
        let unit = 10f64.powf(x.abs().max(1.0).log10().floor());
        (x.abs() / unit).ceil() * unit
    };
    let (mut min, mut max) = (slot.min, slot.max);
    if value.is_finite() && value > max {
        max = round_up(value * 1.5);
    }
    if value.is_finite() && value < min {
        min = if value < 0.0 { -round_up(value * 1.5) } else { 0.0 };
    }
    (min, max)
}

fn parameters(
    c: &Construction,
    family: &Family,
    settings: &Settings,
) -> (Vec<Parameter>, Option<FieldError>) {
    let written = settings.params.get(family.kind.id());
    let mut error = None;
    let mut out: Vec<Parameter> = family
        .slots
        .iter()
        .map(|slot| {
            let text = written
                .and_then(|w| w.get(slot.key))
                .filter(|t| !t.trim().is_empty())
                .cloned()
                .unwrap_or_else(|| field_text(slot.default));
            let value = field_number(c, &text).filter(|v| v.is_finite());
            if value.is_none() && error.is_none() {
                let otherwise = msg!("prob.numberFor", label = slot.symbol);
                error = Some(unread(c, slot.key, &text, otherwise));
            }
            let (min, max) = slider_range(slot, value.unwrap_or(slot.default));
            Parameter { key: slot.key, symbol: slot.symbol, text, value, min, max, step: slot.step }
        })
        .collect();
    // M og n kan ikke være større enn populasjonen.
    if family.kind == DistributionFamily::Hypergeometric
        && let Some(population) = out[0].value.filter(|n| *n >= 1.0)
    {
        for p in &mut out[1..] {
            p.max = population;
        }
    }
    (out, error)
}

fn moments(model: &Model) -> Moments {
    let (mean, variance) = match model {
        Model::Discrete(d) => (d.mean(), d.variance()),
        Model::Continuous { d, .. } => (d.mean(), d.variance()),
    };
    let text = |v: f64| if v.is_nan() { "–".to_owned() } else { box_text(v) };
    Moments { mean: text(mean), variance: text(variance), deviation: text(variance.sqrt()) }
}

// Intervallet.

/// Grensene som gir sannsynligheten `p` (matten ligger i `setika_num::interval`).
fn solve(model: &Model, mode: Mode, p: f64) -> Option<Bounds> {
    let tail = match mode {
        Mode::Left => Tail::Lower,
        Mode::Right => Tail::Upper,
        Mode::Between => Tail::Between,
    };
    match model {
        Model::Discrete(d) => solve_discrete(d.as_ref(), tail, p),
        Model::Continuous { d, .. } => solve_continuous(d.as_ref(), tail, p),
    }
}

/// Bredden på fordelingen, til å velge antall desimaler på grensene.
fn spread(model: &Model) -> f64 {
    interval_spread(match model {
        Model::Discrete(d) => d.variance(),
        Model::Continuous { d, .. } => d.variance(),
    })
}

/// Standardgrensene: omtrent ett standardavvik på hver side av midten.
fn default_bounds(model: &Model) -> (f64, f64) {
    match model {
        Model::Discrete(d) => default_bounds_discrete(d.as_ref()),
        Model::Continuous { family, d } => {
            let span = match *family {
                "normal" => DefaultSpan::MeanSd,
                "studentT" => DefaultSpan::Unit,
                _ => DefaultSpan::Quartiles,
            };
            default_bounds_continuous(d.as_ref(), span)
        }
    }
}

/// Ett steg med piltastene.
fn bound_step(model: &Model) -> f64 {
    match model {
        Model::Discrete(_) => 1.0,
        Model::Continuous { .. } => 10f64.powf((spread(model) / 10.0).log10().floor()),
    }
}

struct Interval {
    mode: Mode,
    /// Nedre grense slik den regnes med (`-∞` når den ikke brukes).
    low: f64,
    high: f64,
}

fn interval(
    c: &Construction,
    model: &Model,
    settings: &Settings,
    solved: Option<(Option<f64>, Option<f64>)>,
) -> Result<(Bound, Bound, Interval), FieldError> {
    let discrete = matches!(model, Model::Discrete(_));
    let step = bound_step(model);
    let defaults = default_bounds(model);
    let read = |key: BoundKey, field: &str, solved: Option<f64>, default: f64| {
        if let Some(value) = solved {
            return Ok(value);
        }
        let text = settings.bound(key);
        if text.trim().is_empty() {
            return Ok(default);
        }
        match field_number(c, text) {
            Some(value) => Ok(value),
            // Feltet vises ikke, så det kan ikke sperre svaret.
            None if !settings.mode.bounds().contains(&key) => Ok(default),
            None => Err(unread(c, field, text, msg!("prob.number"))),
        }
    };
    let a = read(BoundKey::A, "a", solved.and_then(|s| s.0), defaults.0)?;
    let b = read(BoundKey::B, "b", solved.and_then(|s| s.1), defaults.1)?;
    let mode = settings.mode;
    if mode == Mode::Between && a > b {
        return Err(field_error("b", msg!("prob.bounds")));
    }
    // Diskrete fordelinger tar bare heltall: avrund inn mot intervallet.
    let (a, b) = if discrete { (ceil(a), floor(b)) } else { (a, b) };
    let bound = |v: f64| Bound { value: v.is_finite().then_some(v), text: field_text(v), step };
    let (low, high) = match mode {
        Mode::Left => (f64::NEG_INFINITY, b),
        Mode::Between => (a, b),
        Mode::Right => (a, f64::INFINITY),
    };
    Ok((bound(a), bound(b), Interval { mode, low, high }))
}

/// Sannsynligheten for at verdien ligger i `[low, high]` (grensene kan være uendelige).
pub(crate) fn region_probability(model: &Model, low: f64, high: f64) -> f64 {
    let mode = match (low.is_finite(), high.is_finite()) {
        (false, _) => Mode::Left,
        (true, false) => Mode::Right,
        (true, true) => Mode::Between,
    };
    if !low.is_finite() && !high.is_finite() {
        return 1.0;
    }
    probability(model, &Interval { mode, low, high })
}

fn probability(model: &Model, i: &Interval) -> f64 {
    let p = match model {
        Model::Discrete(d) => match i.mode {
            Mode::Left => discrete_cdf(d.as_ref(), i.high),
            Mode::Right => discrete_upper(d.as_ref(), i.low),
            Mode::Between if i.low > i.high => 0.0,
            Mode::Between => {
                let below = discrete_cdf(d.as_ref(), i.low - 1.0);
                if below > 0.5 {
                    discrete_upper(d.as_ref(), i.low) - discrete_upper(d.as_ref(), i.high + 1.0)
                } else {
                    discrete_cdf(d.as_ref(), i.high) - below
                }
            }
        },
        Model::Continuous { d, .. } => match i.mode {
            Mode::Left => d.cdf(i.high),
            Mode::Right => d.sf(i.low),
            Mode::Between => d.between(i.low, i.high),
        },
    };
    p.clamp(0.0, 1.0)
}

fn expression(mode: Mode, a: &Bound, b: &Bound) -> String {
    match mode {
        Mode::Left => format!("P(X ≤ {})", b.text),
        Mode::Between => format!("P({} ≤ X ≤ {})", a.text, b.text),
        Mode::Right => format!("P(X ≥ {})", a.text),
    }
}

/// Normaltilnærmingen med heltallskorreksjon.
fn approximation(d: &dyn Discrete, i: &Interval) -> Option<Approximation> {
    let (mean, variance) = (d.mean(), d.variance());
    let normal = Normal::new(mean, variance.sqrt())?;
    let (low, high) = (i.low - 0.5, i.high + 0.5);
    let p = match i.mode {
        Mode::Left => normal.cdf(high),
        Mode::Right => normal.sf(low),
        Mode::Between => normal.between(low, high),
    };
    Some(Approximation {
        probability: p,
        text: box_text(p),
        mean: box_text(mean),
        deviation: box_text(variance.sqrt()),
        reasonable: variance >= 5.0,
    })
}

fn family(id: &str) -> &'static Family {
    FAMILIES.iter().find(|f| f.kind.id() == id).unwrap_or(&FAMILIES[0])
}

fn values(params: &[Parameter]) -> Vec<f64> {
    params.iter().filter_map(|p| p.value).collect()
}

/// Kommandoen som gir sannsynligheten i en CAS-rad, med parametrene slik de står i feltene:
/// `Binomisk(10, 0.5, 3, sann)` for `P(X ≤ 3)`, `1 - Binomisk(10, 0.5, 2, sann)` for `P(X ≥ 3)`.
/// `None` når en grense er uendelig.
fn command(family: &Family, params: &[Parameter], i: &Interval) -> Option<String> {
    let args: Vec<&str> = params.iter().map(|p| p.text.as_str()).collect();
    let cdf =
        |x: f64| format!("{}({}, {}, sann)", family.kind.command(), args.join(", "), field_text(x));
    // P(X ≥ a) = 1 − P(X ≤ a − 1) for heltall; kontinuerlig er P(X = a) = 0.
    let below = |a: f64| if family.kind.discrete() { a - 1.0 } else { a };
    let finite = |v: f64| v.is_finite().then_some(v);
    match i.mode {
        Mode::Left => Some(cdf(finite(i.high)?)),
        Mode::Right => Some(format!("1 - {}", cdf(below(finite(i.low)?)))),
        Mode::Between => Some(format!("{} - {}", cdf(finite(i.high)?), cdf(below(finite(i.low)?)))),
    }
}

/// Flytt en grense ett piltaststeg, klemt mot den andre grensen. Begge grensene modusen bruker
/// skrives ned, så den andre ikke følger standardverdien videre. `None` når det ikke finnes noe
/// tall å gå ut fra.
fn nudge(c: &Construction, settings: &Settings, key: BoundKey, up: bool) -> Option<Settings> {
    let family = family(&settings.distribution);
    let (params, error) = parameters(c, family, settings);
    if error.is_some() {
        return None;
    }
    let model = model(family.kind.id(), &values(&params)).ok()?;
    let defaults = default_bounds(&model);
    // Standardgrensen slik den vises: diskrete fordelinger runder inn mot intervallet.
    let default = |key: BoundKey| {
        let (value, inward): (f64, fn(f64) -> f64) = match key {
            BoundKey::A => (defaults.0, ceil),
            BoundKey::B => (defaults.1, floor),
        };
        if family.kind.discrete() { inward(value) } else { value }
    };
    let read = |key: BoundKey| {
        let text = settings.bound(key);
        let value = match text.trim() {
            "" => Some(default(key)),
            _ => field_number(c, text),
        };
        value.filter(|v| v.is_finite())
    };
    let step = bound_step(&model);
    let decimals = ((-step.log10()).ceil() + 2.0).clamp(0.0, 12.0) as usize;
    let moved = read(key)? + if up { step } else { -step };
    let mut value: f64 = format!("{moved:.decimals$}").parse().ok()?;
    if settings.mode == Mode::Between {
        value = match (key, read(key.other())) {
            (BoundKey::A, Some(limit)) => value.min(limit),
            (BoundKey::B, Some(limit)) => value.max(limit),
            (_, None) => value,
        };
    }
    let mut next = settings.clone();
    for &used in settings.mode.bounds() {
        if settings.bound(used).is_empty() {
            *next.bound_mut(used) = field_text(default(used));
        }
    }
    // `+ 0.0` gjør -0 til 0.
    *next.bound_mut(key) = field_text(value + 0.0);
    Some(next)
}

/// Regn ut alt panelet viser. `target` er en sannsynlighet grensene skal løses ut fra.
fn compute(c: &Construction, settings: &Settings, target: Option<&str>) -> Computed {
    let family = family(&settings.distribution);
    let (params, error) = parameters(c, family, settings);
    let mut computed = Computed {
        distribution: family.kind.id(),
        discrete: family.kind.discrete(),
        params,
        moments: None,
        error,
        result: None,
    };
    if computed.error.is_some() {
        return computed;
    }
    let model = match model(family.kind.id(), &values(&computed.params)) {
        Ok(model) => model,
        Err(e) => {
            computed.error = Some(e);
            return computed;
        }
    };
    computed.moments = Some(moments(&model));

    let mut wanted = None;
    let mut solved = None;
    if let Some(text) = target {
        match field_number(c, text).filter(|p| *p > 0.0 && *p < 1.0) {
            Some(p) => {
                solved = solve(&model, settings.mode, p);
                wanted = solved.is_some().then_some(p);
                if solved.is_none() {
                    computed.error = Some(field_error("probability", msg!("prob.noBound")));
                }
            }
            None => {
                computed.error =
                    Some(unread(c, "probability", text, msg!("prob.probabilityRange")));
            }
        }
    }
    // En løst grense skrives avrundet; sannsynligheten regnes ut fra det som vises.
    let solved = solved.map(|(a, b)| {
        let (discrete, width) = (computed.discrete, spread(&model));
        let shown = |v: f64| if discrete { v } else { rounded(v, width, 6) };
        (a.map(shown), b.map(shown))
    });
    match interval(c, &model, settings, solved) {
        Ok((a, b, i)) => {
            let p = probability(&model, &i);
            let approximation = match &model {
                Model::Discrete(d) if settings.normal_approximation => {
                    approximation(d.as_ref(), &i)
                }
                _ => None,
            };
            let expression = expression(i.mode, &a, &b);
            let sign = if probability_exact(p) { "=" } else { "≈" };
            let region = Region {
                low: i.low,
                high: i.high,
                label: format!("{expression} {sign} {}", probability_text(p)),
            };
            computed.result = Some(Outcome {
                command: command(family, &computed.params, &i),
                chart: chart(&model, &[region], settings.normal_approximation),
                expression,
                a,
                b,
                probability: p,
                probability_text: probability_text(p),
                probability_exact: probability_exact(p),
                solved: wanted.is_some(),
                inexact: wanted.is_some_and(|w| (w - p).abs() > 1e-6),
                approximation,
            });
        }
        Err(e) => computed.error = Some(e),
    }
    computed
}

// Økten.

impl Session {
    /// Panelets tilstand i dokumentet: fanene, én per deloppgave (D346), og fanen som vises.
    pub fn probability_panel(&self) -> Panel {
        self.construction()
            .panel_state(PANEL)
            .and_then(|text| serde_json::from_str::<Panel>(text).ok())
            .filter(|panel| panel.check().is_ok())
            .unwrap_or_default()
    }

    /// Lagre tilstanden i dokumentet, som ett angresteg. `false` når ingenting endret seg.
    pub fn set_probability_panel(&mut self, panel: &Panel) -> Result<bool, Message> {
        panel.check()?;
        let text = serde_json::to_string(panel).map_err(Reason::reason)?;
        if text.len() > MAX_STATE {
            return Err(msg!("prob.tooLargeSettings"));
        }
        if *panel == self.probability_panel() {
            return Ok(false);
        }
        self.panel_construction().set_panel_state(PANEL, text);
        Ok(true)
    }

    /// Alt panelet viser for disse innstillingene. Endrer ingenting.
    pub fn probability(&self, settings: &Settings, target: Option<&str>) -> Computed {
        let _format = self.format_scope();
        compute(self.construction(), settings, target)
    }

    /// Innstillingene med en grense flyttet ett steg opp eller ned. Endrer ingenting.
    pub fn probability_nudge(
        &self,
        settings: &Settings,
        key: BoundKey,
        up: bool,
    ) -> Option<Settings> {
        nudge(self.construction(), settings, key, up)
    }
}

#[derive(Deserialize)]
struct Compute {
    settings: Settings,
    #[serde(default)]
    target: Option<String>,
}

#[derive(Deserialize)]
struct Nudge {
    settings: Settings,
    bound: BoundKey,
    up: bool,
}

#[derive(Deserialize)]
struct Save {
    panel: Panel,
}

#[derive(Deserialize)]
struct Run {
    test: TestSettings,
}

/// Er kommandoen en av modulens?
/// Panelets kommandoer, se [`crate::rpc`].
pub(crate) fn rpc(session: &mut Session, command: &str, args: Value) -> Result<Value, Message> {
    match command {
        "probability_settings" => reply::<Panel>(session.probability_panel()),
        "probability_save" => {
            let a: Save = arguments(args)?;
            reply::<bool>(session.set_probability_panel(&a.panel)?)
        }
        "probability_compute" => {
            let a: Compute = arguments(args)?;
            reply::<Computed>(session.probability(&a.settings, a.target.as_deref()))
        }
        "probability_nudge" => {
            let a: Nudge = arguments(args)?;
            reply::<Option<Settings>>(session.probability_nudge(&a.settings, a.bound, a.up))
        }
        "probability_test" => {
            let a: Run = arguments(args)?;
            reply::<TestReply>(session.hypothesis_test(&a.test))
        }
        other => Err(msg!("rpc.unknownCommand", name = other)),
    }
}
