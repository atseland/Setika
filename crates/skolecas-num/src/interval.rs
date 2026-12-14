//! Intervaller og kvantiler for sannsynlighetspanelet: haler for diskrete fordelinger med en
//! vilkårlig reell grense, grensene som gir en ønsket sannsynlighet, og standardgrenser.
//!
//! Diskrete grenser regnes som heltall, men verdier innenfor [`TOLERANCE`] av et heltall regnes som
//! heltallet, så `2,9999999999` er 3.

use crate::dist::{Continuous, Discrete};

/// Slingringsmonn når en reell grense skal regnes som et heltall.
const TOLERANCE: f64 = 1e-9;
/// Relativt slingringsmonn når P(X ≥ a) sammenliknes med ønsket sannsynlighet.
const UPPER_TOLERANCE: f64 = 1e-10;

/// Hvilket intervall det spørres om.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tail {
    /// P(X ≤ b).
    Lower,
    /// P(a ≤ X ≤ b).
    Between,
    /// P(X ≥ a).
    Upper,
}

/// Grensene `(a, b)` som gir en sannsynlighet; `None` for en grense modusen ikke bruker.
pub type Bounds = (Option<f64>, Option<f64>);

/// Hvor standardgrensene til en kontinuerlig fordeling ligger.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DefaultSpan {
    /// Ett standardavvik på hver side av middelverdien.
    MeanSd,
    /// Fra −1 til 1.
    Unit,
    /// Nedre og øvre kvartil.
    Quartiles,
}

/// Største heltall ≤ `x`, der verdier rett ved et heltall regnes som heltallet.
pub fn floor_tolerant(x: f64) -> f64 {
    (x + TOLERANCE).floor()
}

/// Minste heltall ≥ `x`, der verdier rett ved et heltall regnes som heltallet.
pub fn ceil_tolerant(x: f64) -> f64 {
    (x - TOLERANCE).ceil()
}

/// P(X ≤ x) for en diskret fordeling og en vilkårlig reell grense.
pub fn discrete_cdf(d: &dyn Discrete, x: f64) -> f64 {
    let (min, max) = d.support();
    // Langt ute i halen er svaret kjent, og så store tall skal ikke regnes ut.
    let far = max.map_or_else(|| d.mean() + 50.0 * d.variance().sqrt() + 100.0, |m| m as f64);
    if x >= far {
        1.0
    } else if x < min as f64 - TOLERANCE {
        0.0
    } else {
        d.cdf(floor_tolerant(x) as i64)
    }
}

/// P(X ≥ x) for en diskret fordeling og en vilkårlig reell grense.
pub fn discrete_upper(d: &dyn Discrete, x: f64) -> f64 {
    let (min, max) = d.support();
    if x <= min as f64 + TOLERANCE {
        return 1.0;
    }
    if max.is_some_and(|m| x > m as f64 + TOLERANCE) || x == f64::INFINITY {
        return 0.0;
    }
    d.sf(ceil_tolerant(x) as i64 - 1)
}

/// Største `a` med P(X ≥ a) ≥ p.
pub fn upper_bound(d: &dyn Discrete, p: f64) -> Option<i64> {
    let k = d.inverse_cdf(1.0 - p)?;
    let above = discrete_upper(d, (k + 1) as f64);
    Some(if above >= p * (1.0 - UPPER_TOLERANCE) { k + 1 } else { k })
}

/// Grensene som gir sannsynligheten `p` for en diskret fordeling: minst `p`, så nær som mulig.
/// Tosidig deles resten likt på de to halene.
pub fn solve_discrete(d: &dyn Discrete, tail: Tail, p: f64) -> Option<Bounds> {
    let share = (1.0 - p) / 2.0;
    let up = |p| upper_bound(d, p).map(|v| v as f64);
    let down = |p| d.inverse_cdf(p).map(|v| v as f64);
    Some(match tail {
        Tail::Lower => (None, Some(down(p)?)),
        Tail::Upper => (Some(up(p)?), None),
        Tail::Between => (Some(up(1.0 - share)?), Some(down(1.0 - share)?)),
    })
}

/// Grensene som gir sannsynligheten `p` for en kontinuerlig fordeling. Tosidig deles resten
/// likt på de to halene.
pub fn solve_continuous(d: &dyn Continuous, tail: Tail, p: f64) -> Option<Bounds> {
    let share = (1.0 - p) / 2.0;
    let q = |p| d.inverse_cdf(p).filter(|v| v.is_finite());
    Some(match tail {
        Tail::Lower => (None, Some(q(p)?)),
        Tail::Upper => (Some(q(1.0 - p)?), None),
        Tail::Between => (Some(q(share)?), Some(q(1.0 - share)?)),
    })
}

/// Bredden på en fordeling (standardavviket, eller 1 når det ikke finnes), til å velge antall
/// desimaler på grensene.
pub fn spread(variance: f64) -> f64 {
    let sd = variance.sqrt();
    if sd.is_finite() && sd > 0.0 { sd } else { 1.0 }
}

/// Avrund til `digits` desimaler regnet i forhold til bredden: en normalfordeling med stor μ og
/// liten σ trenger like mange desimaler som standardfordelingen.
pub fn round_to_spread(value: f64, spread: f64, digits: i32) -> f64 {
    let decimals = digits - spread.log10().floor() as i32;
    let unit = 10f64.powi(decimals.abs());
    let result =
        if decimals >= 0 { (value * unit).round() / unit } else { (value / unit).round() * unit };
    if result.is_finite() { result } else { value }
}

/// Standardgrensene til en diskret fordeling: omtrent ett standardavvik på hver side av midten.
pub fn default_bounds_discrete(d: &dyn Discrete) -> (f64, f64) {
    let (min, max) = d.support();
    let (mean, sd) = (d.mean(), d.variance().sqrt());
    let clamp = |x: f64| x.max(min as f64).min(max.map_or(f64::MAX, |m| m as f64));
    (clamp((mean - sd).round()), clamp((mean + sd).round()))
}

/// Standardgrensene til en kontinuerlig fordeling, avrundet i forhold til bredden.
pub fn default_bounds_continuous(d: &dyn Continuous, span: DefaultSpan) -> (f64, f64) {
    let quantile = |p| d.inverse_cdf(p).unwrap_or(0.0);
    let (low, high) = match span {
        DefaultSpan::MeanSd => {
            let (mean, sd) = (d.mean(), d.variance().sqrt());
            (mean - sd, mean + sd)
        }
        DefaultSpan::Unit => (-1.0, 1.0),
        DefaultSpan::Quartiles => (quantile(0.25), quantile(0.75)),
    };
    let width = spread(d.variance());
    (round_to_spread(low, width, 2), round_to_spread(high, width, 2))
}
