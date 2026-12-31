//! Sannsynligheter som er mindre enn det minste flyttallet: logaritmen av dem. `P(X ≤ −40)` i
//! standardnormalfordelingen er `4·10⁻³⁵⁰`, ikke 0, og `P(X ≤ 40)` er mindre enn 1 (#271).

use setika_expr::commands::Distribution as Family;

use crate::special::{ln_choose, ln_gamma};

/// Hvilken sannsynlighet det spørres om.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Part {
    /// P(X = x), eller tettheten i x.
    Point,
    /// P(X ≤ x).
    Lower,
    /// P(X > x).
    Upper,
}

/// Største antall ledd i en hale. Leddene avtar raskt der flyttallet er 0.
const TERMS: u64 = 1_000_000;

/// Den naturlige logaritmen av sannsynligheten når den er større enn 0. `None` når den er nøyaktig 0
/// (verdien er utenfor det fordelingen kan gi), og for fordelinger der flyttallet alltid holder.
/// Gjelder bare langt ute i halen.
pub(crate) fn ln_probability(
    family: Family,
    parameters: &[f64],
    x: f64,
    part: Part,
) -> Option<f64> {
    match (family, parameters) {
        (Family::Binomial, &[n, p]) => {
            if p <= 0.0 || p >= 1.0 {
                return None;
            }
            let n = n.round();
            let ln =
                move |k: f64| ln_choose(n as u64, k as u64) + k * p.ln() + (n - k) * (-p).ln_1p();
            discrete(&ln, (0.0, n), x, part)
        }
        (Family::Hypergeometric, &[population, successes, draws]) => {
            let [population, successes, draws] = [population, successes, draws].map(f64::round);
            let ln = move |k: f64| {
                ln_choose(successes as u64, k as u64)
                    + ln_choose((population - successes) as u64, (draws - k) as u64)
                    - ln_choose(population as u64, draws as u64)
            };
            let least = (draws + successes - population).max(0.0);
            discrete(&ln, (least, draws.min(successes)), x, part)
        }
        (Family::Poisson, &[lambda]) => {
            if lambda <= 0.0 {
                return None;
            }
            let ln = move |k: f64| k * lambda.ln() - lambda - ln_gamma(k + 1.0);
            discrete(&ln, (0.0, f64::INFINITY), x, part)
        }
        (Family::Normal, &[mu, sigma]) => {
            let ln = |z: f64| -0.5 * z * z - 0.5 * (2.0 * std::f64::consts::PI).ln();
            symmetric(&ln, (x - mu) / sigma, sigma.ln(), part)
        }
        (Family::StudentT, &[df]) => {
            let half = f64::midpoint(df, 1.0);
            let front =
                ln_gamma(half) - ln_gamma(0.5 * df) - 0.5 * (df * std::f64::consts::PI).ln();
            symmetric(&|t: f64| front - half * (t * t / df).ln_1p(), x, 0.0, part)
        }
        (Family::Exponential, &[lambda]) => positive(&|x: f64| lambda.ln() - lambda * x, x, part),
        (Family::ChiSquared, &[df]) => {
            let half = 0.5 * df;
            let front = half * std::f64::consts::LN_2 + ln_gamma(half);
            positive(&|x: f64| (half - 1.0) * x.ln() - 0.5 * x - front, x, part)
        }
        _ => None,
    }
}

/// Fordeling over hele tall i `support`, summert fra `x` og utover.
fn discrete(ln: &dyn Fn(f64) -> f64, support: (f64, f64), x: f64, part: Part) -> Option<f64> {
    let (least, most) = support;
    let whole = (x + 1e-9).floor();
    let (start, step) = match part {
        Part::Point => {
            let inside = (x - x.round()).abs() < 1e-9 && x.round() >= least && x.round() <= most;
            return inside.then(|| ln(x.round()));
        }
        Part::Lower => (whole.min(most), -1.0),
        Part::Upper => ((whole + 1.0).max(least), 1.0),
    };
    if start < least || start > most || !start.is_finite() {
        return None;
    }
    let first = ln(start);
    let mut sum = 1.0;
    let mut k = start;
    for _ in 0..TERMS {
        k += step;
        if k < least || k > most {
            break;
        }
        let term = (ln(k) - first).exp();
        sum += term;
        if term < sum * f64::EPSILON {
            break;
        }
    }
    Some(first + sum.ln())
}

/// Fordeling symmetrisk om 0, med tettheten delt på skalaen `exp(ln_scale)`.
fn symmetric(ln: &dyn Fn(f64) -> f64, z: f64, ln_scale: f64, part: Part) -> Option<f64> {
    match part {
        Part::Point => Some(ln(z) - ln_scale),
        // Bare halen er liten; den andre siden er over en halv.
        Part::Lower if z >= 0.0 => None,
        Part::Upper if z <= 0.0 => None,
        _ => Some(tail(ln, z.abs(), 1.0)),
    }
}

/// Fordeling over positive tall.
fn positive(ln: &dyn Fn(f64) -> f64, x: f64, part: Part) -> Option<f64> {
    match part {
        _ if x < 0.0 => None,
        Part::Point => Some(ln(x)).filter(|v| *v < f64::INFINITY && x > 0.0),
        _ if x <= 0.0 => None,
        Part::Lower => Some(tail(ln, x, -1.0)),
        Part::Upper => Some(tail(ln, x, 1.0)),
    }
}

/// Integralet av tettheten fra `x > 0` og utover (`direction` 1) eller innover mot 0 (−1). Med
/// `x·exp(±w)` som variabel er logaritmen av integranden konkav for alle fordelingene her, og den
/// avtar minst som `exp(−s)` når `w` måles i den første avtakingen.
fn tail(ln: &dyn Fn(f64) -> f64, x: f64, direction: f64) -> f64 {
    const STEPS: u32 = 24_000;
    const REACH: f64 = 60.0;
    let start = ln(x);
    if !start.is_finite() {
        return f64::NEG_INFINITY;
    }
    let g = |w: f64| ln(x * (direction * w).exp()) - start + direction * w;
    let small = 1e-7;
    let scale = small / (-g(small)).max(f64::MIN_POSITIVE);
    let h = REACH / f64::from(STEPS);
    let sum: f64 = (0..=STEPS)
        .map(|i| {
            let weight = match i {
                0 | STEPS => 1.0,
                i if i % 2 == 1 => 4.0,
                _ => 2.0,
            };
            weight * g(scale * h * f64::from(i)).exp()
        })
        .sum();
    start + x.ln() + scale.ln() + (sum * h / 3.0).ln()
}
