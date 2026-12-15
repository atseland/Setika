//! Fordelingene som kommandoer: `Binomisk(n, p, k, kumulativ)`, `Normal(μ, σ, x)`,
//! `InversNormal(μ, σ, p)` … med norske navn og engelske aliaser.
//!
//! Det fjerde (siste) argumentet er valgfritt. Utelates det, gir diskrete fordelinger
//! punktsannsynligheten P(X = k) og kontinuerlige fordelinger den kumulative P(X ≤ x).

use crate::{
    Binomial, ChiSquared, Continuous, Discrete, Exponential, Hypergeometric, Normal, Poisson,
    StudentT, Uniform,
};

use num_bigint::BigInt;
use num_rational::BigRational;
use num_traits::{One, Signed, ToPrimitive, Zero};
use skolecas_expr::commands::{self, Distribution as Family, Op, Owner};
use skolecas_expr::{Expr, Number};

/// En fordelingskommando.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DistributionCommand {
    family: Family,
    inverse: bool,
}

/// Kommandoen med dette navnet i kommandoregisteret ([`skolecas_expr::commands`]).
pub fn distribution_command(name: &str) -> Option<DistributionCommand> {
    match commands::find(Owner::Distribution, name)?.op {
        Op::Distribution { family, inverse } => Some(DistributionCommand { family, inverse }),
        _ => None,
    }
}

/// Alle kommandonavnene.
pub fn distribution_command_names() -> impl Iterator<Item = &'static str> {
    commands::names(Owner::Distribution)
}

/// Heltallet `x` er (med litt slingringsmonn), eller `None`.
fn whole(x: f64) -> Option<i64> {
    let rounded = x.round();
    ((x - rounded).abs() < 1e-9 && rounded.abs() < 1e15).then_some(rounded as i64)
}

fn count(x: f64) -> Option<u64> {
    whole(x).and_then(|v| u64::try_from(v).ok())
}

/// Største heltall ≤ `x`, der verdier rett under et heltall regnes som heltallet.
fn floor(x: f64) -> i64 {
    // Konverteringen metter, så ±∞ blir ytterpunktene.
    (x + 1e-9).floor() as i64
}

#[expect(clippy::float_cmp, reason = "sannsynligheten nøyaktig 1 er et kanttilfelle")]
fn discrete(d: &impl Discrete, value: f64, cumulative: bool, inverse: bool) -> f64 {
    if inverse {
        return match d.inverse_cdf(value) {
            Some(k) => k as f64,
            None if value == 1.0 => f64::INFINITY,
            None => f64::NAN,
        };
    }
    if value.is_nan() {
        return f64::NAN;
    }
    if cumulative {
        let (min, max) = d.support();
        // Langt ute i halen er svaret kjent, og store `k` skal ikke regnes ut.
        let far = max.map_or_else(|| d.mean() + 50.0 * d.variance().sqrt() + 100.0, |m| m as f64);
        if value >= far {
            1.0
        } else if value < min as f64 - 1e-9 {
            0.0
        } else {
            d.cdf(floor(value))
        }
    } else {
        whole(value).map_or(0.0, |k| d.pmf(k))
    }
}

fn continuous(d: &impl Continuous, value: f64, cumulative: bool, inverse: bool) -> f64 {
    if inverse {
        d.inverse_cdf(value).unwrap_or(f64::NAN)
    } else if value.is_nan() {
        f64::NAN
    } else if cumulative {
        d.cdf(value)
    } else {
        d.pdf(value)
    }
}

impl DistributionCommand {
    /// Fordelingen kommandoen hører til.
    pub fn family(self) -> Family {
        self.family
    }

    /// Passer antallet argumenter?
    pub fn accepts(self, arity: usize) -> bool {
        let base = usize::from(self.family.parameters()) + 1;
        arity == base || (!self.inverse && arity == base + 1)
    }

    /// Plassen (fra 0) til argumentet `kumulativ`, når kommandoen har det.
    pub fn cumulative_position(self) -> Option<usize> {
        (!self.inverse).then(|| usize::from(self.family.parameters()) + 1)
    }

    /// Verdien av kommandoen. Ugyldige parametre gir NaN (udefinert).
    pub fn evaluate(self, args: &[f64]) -> f64 {
        self.try_evaluate(args).unwrap_or(f64::NAN)
    }

    fn try_evaluate(self, args: &[f64]) -> Option<f64> {
        if !self.accepts(args.len()) {
            return None;
        }
        let (parameters, rest) = args.split_at(usize::from(self.family.parameters()));
        let value = rest[0];
        let cumulative = match rest.get(1) {
            Some(flag) if flag.is_nan() => return None,
            Some(flag) => *flag != 0.0,
            None => !self.family.discrete(),
        };
        let inverse = self.inverse;
        // `Hypergeometric::cdf` summerer ledd for ledd; store populasjoner tar for lang tid.
        const MAX_POPULATION: u64 = 1_000_000;
        Some(match (self.family, parameters) {
            (Family::Binomial, &[n, p]) => {
                discrete(&Binomial::new(count(n)?, p)?, value, cumulative, inverse)
            }
            (Family::Hypergeometric, &[population, successes, draws]) => {
                let population = count(population).filter(|n| *n <= MAX_POPULATION)?;
                let d = Hypergeometric::new(population, count(successes)?, count(draws)?)?;
                discrete(&d, value, cumulative, inverse)
            }
            (Family::Poisson, &[lambda]) => {
                discrete(&Poisson::new(lambda)?, value, cumulative, inverse)
            }
            (Family::Normal, &[mu, sigma]) => {
                continuous(&Normal::new(mu, sigma)?, value, cumulative, inverse)
            }
            (Family::Uniform, &[a, b]) => {
                continuous(&Uniform::new(a, b)?, value, cumulative, inverse)
            }
            (Family::Exponential, &[lambda]) => {
                continuous(&Exponential::new(lambda)?, value, cumulative, inverse)
            }
            (Family::StudentT, &[df]) => {
                continuous(&StudentT::new(df)?, value, cumulative, inverse)
            }
            (Family::ChiSquared, &[df]) => {
                continuous(&ChiSquared::new(df)?, value, cumulative, inverse)
            }
            _ => return None,
        })
    }
}

/// Et heltall eller en brøk av hele tall (`3`, `1/6`, `-2/5`) som tall; desimaltall gir `None`.
fn exact_number(e: &Expr) -> Option<BigRational> {
    use skolecas_expr::{BinaryOp, UnaryOp};
    match e {
        Expr::Number(n @ (Number::Integer(_) | Number::Rational { .. })) => n.to_rational(),
        Expr::Unary { op: UnaryOp::Neg, expr } => exact_number(expr).map(|v| -v),
        Expr::Binary { op: BinaryOp::Div, lhs, rhs } => {
            let (a, b) = (exact_number(lhs)?, exact_number(rhs)?);
            (!b.is_zero()).then(|| a / b)
        }
        _ => None,
    }
}

/// Binomialkoeffisienten `C(n, k)`.
fn choose(n: u64, k: u64) -> BigInt {
    let k = k.min(n - k.min(n));
    (0..k).fold(BigInt::one(), |acc, i| acc * (n - i) / (i + 1))
}

/// Største populasjon og antall trekk eksakt regning tar på seg.
const EXACT_LIMIT: u64 = 2000;

/// Størst anslag på størrelsen av leddene når en kumulativ sum regnes eksakt; over det gis svaret
/// som desimaltall (en sum på 2000 ledd med store brøker tar sekunder).
const EXACT_WORK: u64 = 1200;

/// Lengste nevner et svar kan ha og stå som brøk (`15/128`); lengre brøker står som desimaltall.
pub const EXACT_DENOMINATOR: u64 = 1000;

impl DistributionCommand {
    /// Svaret som brøk når argumentene er tall (hele tall og brøker, `sann` og `usann`) og brøken
    /// er kort nok til å lese: nevneren er høyst [`EXACT_DENOMINATOR`]. Ellers `None`, og svaret
    /// er desimaltallet. `1/2` blir `1/2`; et desimaltall blant argumentene gir aldri en brøk.
    pub fn exact(self, args: &[Expr]) -> Option<Expr> {
        let numbers = args
            .iter()
            .map(|a| match a {
                Expr::Symbol(s) if matches!(s.as_str(), "true" | "sann") => {
                    Some(BigRational::one())
                }
                Expr::Symbol(s) if matches!(s.as_str(), "false" | "usann") => {
                    Some(BigRational::zero())
                }
                other => exact_number(other),
            })
            .collect::<Option<Vec<_>>>()?;
        let value = self.evaluate_exact(&numbers)?;
        (*value.denom() <= BigInt::from(EXACT_DENOMINATOR))
            .then(|| Expr::Number(Number::rational(&value)))
    }

    /// Det eksakte svaret for binomisk og hypergeometrisk fordeling når alle argumentene er
    /// rasjonale tall (`Binomisk(10, 1/2, 3)` er `15/128`); `None` for andre fordelinger, for
    /// parametre fordelingen avviser, og når `k` ikke er et helt tall. Siste argument er
    /// `kumulativ` (0 eller 1) når det er med.
    fn evaluate_exact(self, args: &[BigRational]) -> Option<BigRational> {
        if !self.accepts(args.len()) || self.inverse {
            return None;
        }
        let parameters = usize::from(self.family.parameters());
        let whole = |x: &BigRational| {
            x.is_integer().then(|| x.to_integer().to_u64()).flatten().filter(|n| *n <= EXACT_LIMIT)
        };
        let value = args[parameters].is_integer().then(|| args[parameters].to_integer())?;
        let cumulative = match args.get(parameters + 1) {
            Some(flag) if flag.is_zero() => false,
            Some(flag) if flag.is_one() => true,
            Some(_) => return None,
            None => false,
        };
        let pmf: Box<dyn Fn(u64) -> BigRational> = match (self.family, &args[..parameters]) {
            (Family::Binomial, [n, p]) => {
                let n = whole(n)?;
                let q = BigRational::one() - p;
                if p.is_negative() || q.is_negative() {
                    return None;
                }
                let p = p.clone();
                Box::new(move |k| {
                    let power =
                        |x: &BigRational, e: u64| (0..e).fold(BigRational::one(), |a, _| a * x);
                    BigRational::from_integer(choose(n, k)) * power(&p, k) * power(&q, n - k)
                })
            }
            (Family::Hypergeometric, [population, successes, draws]) => {
                let (population, successes, draws) =
                    (whole(population)?, whole(successes)?, whole(draws)?);
                if successes > population || draws > population {
                    return None;
                }
                Box::new(move |k| {
                    let ways = choose(successes, k) * choose(population - successes, draws - k);
                    BigRational::new(ways, choose(population, draws))
                })
            }
            _ => return None,
        };
        // Anslag for størrelsen på leddene i en sum: sifrene i nevneren ganger antall forsøk, eller
        // i antall måter å trekke på.
        let (n_max, floor, work) = match (self.family, &args[..parameters]) {
            (Family::Binomial, [n, p]) => (whole(n)?, 0, whole(n)? * p.denom().bits()),
            (_, [population, successes, draws]) => {
                let (population, successes, draws) =
                    (whole(population)?, whole(successes)?, whole(draws)?);
                (draws.min(successes), draws.saturating_sub(population - successes), population * 2)
            }
            _ => return None,
        };
        let inside = |k: &BigInt| k.to_u64().filter(|k| (floor..=n_max).contains(k));
        if cumulative {
            // Hele støtten summerer til 1, og under den til 0: ingen regning.
            if value.is_negative() || value.to_u64().is_some_and(|v| v < floor) {
                return Some(BigRational::zero());
            }
            let top = value.to_u64().map_or(n_max, |v| v.min(n_max));
            if top == n_max {
                return Some(BigRational::one());
            }
            if work > EXACT_WORK {
                return None;
            }
            Some((floor..=top).map(&pmf).fold(BigRational::zero(), |a, b| a + b))
        } else {
            Some(inside(&value).map_or_else(BigRational::zero, &pmf))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(name: &str, args: &[f64]) -> f64 {
        distribution_command(name).expect(name).evaluate(args)
    }

    #[test]
    fn point_and_cumulative_values() {
        assert!((run("Binomisk", &[10.0, 0.5, 3.0]) - 120.0 / 1024.0).abs() < 1e-14);
        assert!((run("Binomial", &[10.0, 0.5, 3.0, 1.0]) - 0.171875).abs() < 1e-14);
        assert!((run("Binomial", &[10.0, 0.5, 3.0, 0.0]) - 120.0 / 1024.0).abs() < 1e-14);
        assert_eq!(run("Binomial", &[10.0, 0.5, 2.5]), 0.0);
        assert!((run("Normal", &[0.0, 1.0, 1.96]) - 0.975_002_104_851_779_5).abs() < 1e-14);
        assert!((run("Normal", &[0.0, 1.0, 0.0, 0.0]) - 0.398_942_280_401_432_7).abs() < 1e-14);
        assert!((run("InversNormal", &[0.0, 1.0, 0.975]) - 1.959_963_984_540_054).abs() < 1e-11);
        assert_eq!(run("InversBinomisk", &[10.0, 0.5, 0.5]), 5.0);
        assert_eq!(run("Poisson", &[3.0, 1e18, 1.0]), 1.0);
        assert_eq!(run("InversPoisson", &[3.0, 1.0]), f64::INFINITY);
        assert!((run("InversT", &[10.0, 0.975]) - 2.228_138_851_986_27).abs() < 1e-9);
    }

    /// Antallet argumenter i kommandoregisteret er det motoren godtar.
    #[test]
    fn the_command_table_tells_the_accepted_arity() {
        for row in commands::of(Owner::Distribution) {
            let command = distribution_command(row.name()).unwrap();
            for count in 0..10 {
                assert_eq!(command.accepts(count), row.arity.accepts(count), "{}", row.name());
            }
        }
    }

    #[test]
    fn invalid_input_is_undefined() {
        assert!(run("Binomial", &[10.5, 0.5, 3.0]).is_nan());
        assert!(run("Binomial", &[10.0, 1.5, 3.0]).is_nan());
        assert!(run("Normal", &[0.0, -1.0, 3.0]).is_nan());
        assert!(run("InversNormal", &[0.0, 1.0, 2.0]).is_nan());
        assert!(run("Normal", &[0.0, 1.0]).is_nan());
        assert!(distribution_command("Midtpunkt").is_none());
    }

    #[test]
    fn arities() {
        let normal = distribution_command("Normal").unwrap();
        assert!(!normal.accepts(2) && normal.accepts(3) && normal.accepts(4));
        let inverse = distribution_command("InversNormal").unwrap();
        assert!(inverse.accepts(3) && !inverse.accepts(4));
        assert!(distribution_command_names().all(|n| distribution_command(n).is_some()));
    }
}
