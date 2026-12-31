//! Fordelingene som kommandoer: `Binomisk(n, p, k, kumulativ)`, `Normal(μ, σ, x)`,
//! `InversNormal(μ, σ, p)` … med norske navn og engelske aliaser.
//!
//! Det fjerde (siste) argumentet er valgfritt. Utelates det, gir diskrete fordelinger
//! punktsannsynligheten P(X = k) og kontinuerlige fordelinger den kumulative P(X ≤ x).

use crate::{
    Binomial, ChiSquared, Continuous, Discrete, Exponential, Hypergeometric, Normal, Poisson,
    StudentT, Uniform,
};

use crate::tails::{Part, ln_probability};

use num_bigint::BigInt;
use num_rational::BigRational;
use num_traits::pow::Pow;
use num_traits::{One, Signed, ToPrimitive, Zero};
use setika_expr::commands::{self, Distribution as Family, Op, Owner};
use setika_expr::{Expr, Message, Number, msg};

/// En fordelingskommando.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DistributionCommand {
    family: Family,
    inverse: bool,
}

/// Kommandoen med dette navnet i kommandoregisteret ([`setika_expr::commands`]).
pub fn distribution_command(name: &str) -> Option<DistributionCommand> {
    match commands::find(Owner::Distribution, name)?.op {
        Op::Distribution { family, inverse } => Some(DistributionCommand { family, inverse }),
        _ => None,
    }
}

/// Verdiene argumentet `kumulativ` kan skrives med, utover tall.
pub const CUMULATIVE_FLAGS: [(&str, f64); 4] =
    [("sann", 1.0), ("usann", 0.0), ("true", 1.0), ("false", 0.0)];

/// Verdien av `sann`, `usann`, `true` og `false`.
pub fn cumulative_flag(name: &str) -> Option<f64> {
    CUMULATIVE_FLAGS.iter().find(|(n, _)| *n == name).map(|(_, v)| *v)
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

/// Hva en fordelingskommando skal gi for verdien sin.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Ask {
    /// P(X = k) eller tettheten.
    Point,
    /// P(X ≤ x).
    Cumulative,
    /// P(X > x), regnet fra halen.
    Upper,
    /// Den inverse kumulative.
    Inverse,
}

#[expect(clippy::float_cmp, reason = "sannsynligheten nøyaktig 1 er et kanttilfelle")]
fn discrete(d: &impl Discrete, value: f64, ask: Ask) -> f64 {
    if ask == Ask::Inverse {
        return match d.inverse_cdf(value) {
            Some(k) => k as f64,
            None if value == 1.0 => f64::INFINITY,
            None => f64::NAN,
        };
    }
    if value.is_nan() {
        return f64::NAN;
    }
    if ask == Ask::Point {
        return whole(value).map_or(0.0, |k| d.pmf(k));
    }
    let upper = ask == Ask::Upper;
    let (min, max) = d.support();
    // Langt ute i halen er svaret kjent, og store `k` skal ikke regnes ut.
    let far = max.map_or_else(|| d.mean() + 50.0 * d.variance().sqrt() + 100.0, |m| m as f64);
    if value >= far {
        if upper { 0.0 } else { 1.0 }
    } else if value < min as f64 - 1e-9 {
        if upper { 1.0 } else { 0.0 }
    } else if upper {
        d.sf(floor(value))
    } else {
        d.cdf(floor(value))
    }
}

fn continuous(d: &impl Continuous, value: f64, ask: Ask) -> f64 {
    if ask == Ask::Inverse {
        d.inverse_cdf(value).unwrap_or(f64::NAN)
    } else if value.is_nan() {
        f64::NAN
    } else {
        match ask {
            Ask::Cumulative => d.cdf(value),
            Ask::Upper => d.sf(value),
            _ => d.pdf(value),
        }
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

    /// Verdien av kommandoen. Ugyldige parametre gir NaN (udefinert). Binomisk og
    /// hypergeometrisk regnes eksakt når det går ([`Self::exact_f64`]), så svaret er flyttallet
    /// nærmest den eksakte verdien, og det som bygger på det i grafikken og regnearket, blir
    /// riktig: `floor(1/Binomisk(3, 0.5, 3, usann))` gir 8, ikke 7 (E38 (19), R9). Verdien
    /// avrundes aldri.
    pub fn evaluate(self, args: &[f64]) -> f64 {
        self.exact_f64(args).unwrap_or_else(|| self.try_evaluate(args).unwrap_or(f64::NAN))
    }

    /// Binomisk eller hypergeometrisk regnet eksakt og gjort om til flyttall til slutt, når hvert
    /// argument er et rasjonalt tall med liten nevner ([`small_rational`]: `0.3` er `3/10`, og
    /// flyttallet for `1/6` er `1/6`) og arbeidet er innenfor samme grense som i CAS
    /// ([`EXACT_WORK`]), også for en enkelt sannsynlighet. Ellers `None`, og flyttallsutregningen
    /// gjelder.
    fn exact_f64(self, args: &[f64]) -> Option<f64> {
        self.exact_rational(args)?.to_f64()
    }

    /// Den eksakte verdien bak [`Self::exact_f64`].
    fn exact_rational(self, args: &[f64]) -> Option<BigRational> {
        if self.inverse
            || !self.accepts(args.len())
            || !matches!(self.family, Family::Binomial | Family::Hypergeometric)
        {
            return None;
        }
        let exact: Vec<BigRational> =
            args.iter().map(|x| small_rational(*x)).collect::<Option<_>>()?;
        let size = |x: &BigRational| x.to_integer().to_u64();
        let work = match (self.family, &exact[..usize::from(self.family.parameters())]) {
            (Family::Binomial, [n, p]) => size(n)?.checked_mul(p.denom().bits())?,
            (_, [population, ..]) => size(population)?.checked_mul(2)?,
            _ => return None,
        };
        if work > EXACT_WORK {
            return None;
        }
        self.evaluate_exact(&exact)
    }

    /// P(X > x) for et kumulativt kall med argumentene `args`, regnet fra halen og ikke som
    /// `1 − P(X ≤ x)`, så en liten sannsynlighet ikke blir 0: `1 - Binomisk(60, 0.5, 59, sann)`
    /// er 2⁻⁶⁰. Binomisk og hypergeometrisk regnes eksakt når [`Self::evaluate`] gjør det.
    /// `None` når kallet ikke er kumulativt eller argumentene er ugyldige.
    #[expect(clippy::float_cmp, reason = "kumulativ er nøyaktig 0 eller 1")]
    pub fn upper(self, args: &[f64]) -> Option<f64> {
        if self.inverse || !self.accepts(args.len()) {
            return None;
        }
        let parameters = usize::from(self.family.parameters());
        let cumulative = match args.get(parameters + 1) {
            Some(flag) => *flag == 1.0,
            None => !self.family.discrete(),
        };
        if !cumulative {
            return None;
        }
        if let Some(exact) = self.exact_rational(args) {
            return (BigRational::one() - exact).to_f64();
        }
        let p = self.compute(args, Ask::Upper)?;
        (!p.is_nan()).then_some(p)
    }

    /// Avstanden fra 0 eller 1 som titallslogaritme, når den er for liten til at flyttallet har
    /// alle sifrene og er rundet mot 0 eller 1 (`P(X ≤ −40)`, `P(X ≤ 40)`). Det første svaret er sant når verdien
    /// ligger rett under 1. `None` når flyttallet holder, og når sannsynligheten er nøyaktig 0 eller 1.
    pub fn beyond_float(self, args: &[f64]) -> Option<(bool, f64)> {
        /// Under dette mister flyttallet sifre.
        const LEAST: f64 = 1e-300;
        let ask = self.ask(args).filter(|ask| *ask != Ask::Inverse)?;
        let value = self.evaluate(args);
        let near_one = ask == Ask::Cumulative && self.upper(args).is_some_and(|u| u < LEAST);
        if value.is_nan() || value >= LEAST && !near_one {
            return None;
        }
        let part = match ask {
            _ if near_one => Part::Upper,
            Ask::Cumulative => Part::Lower,
            _ => Part::Point,
        };
        let (parameters, rest) = args.split_at(usize::from(self.family.parameters()));
        let ln = ln_probability(self.family, parameters, rest[0], part)?;
        (!ln.is_nan()).then_some((near_one, ln / std::f64::consts::LN_10))
    }

    fn try_evaluate(self, args: &[f64]) -> Option<f64> {
        self.compute(args, self.ask(args)?)
    }

    /// Det kallet med argumentene `args` spør om.
    #[expect(clippy::float_cmp, reason = "kumulativ er nøyaktig 0 eller 1")]
    fn ask(self, args: &[f64]) -> Option<Ask> {
        if !self.accepts(args.len()) {
            return None;
        }
        let rest = &args[usize::from(self.family.parameters())..];
        // `kumulativ` er sann (1) eller usann (0). Et annet tall er ikke et valg, og skal ikke leses
        // som sann (E24: `Binomisk(10, 0.3, 3, 4)` er ikke P(X ≤ 3)).
        let cumulative = match rest.get(1) {
            Some(flag) if *flag == 1.0 => true,
            Some(flag) if *flag == 0.0 => false,
            Some(_) => return None,
            None => !self.family.discrete(),
        };
        Some(if self.inverse {
            Ask::Inverse
        } else if cumulative {
            Ask::Cumulative
        } else {
            Ask::Point
        })
    }

    /// Fordelingen med parametrene i `args`, spurt om verdien på plassen etter dem.
    fn compute(self, args: &[f64], ask: Ask) -> Option<f64> {
        let (parameters, rest) = args.split_at(usize::from(self.family.parameters()));
        let value = rest[0];
        // `Hypergeometric::cdf` summerer ledd for ledd; store populasjoner tar for lang tid.
        const MAX_POPULATION: u64 = 1_000_000;
        Some(match (self.family, parameters) {
            (Family::Binomial, &[n, p]) => discrete(&Binomial::new(count(n)?, p)?, value, ask),
            (Family::Hypergeometric, &[population, successes, draws]) => {
                let population = count(population).filter(|n| *n <= MAX_POPULATION)?;
                let d = Hypergeometric::new(population, count(successes)?, count(draws)?)?;
                discrete(&d, value, ask)
            }
            (Family::Poisson, &[lambda]) => discrete(&Poisson::new(lambda)?, value, ask),
            (Family::Normal, &[mu, sigma]) => continuous(&Normal::new(mu, sigma)?, value, ask),
            (Family::Uniform, &[a, b]) => continuous(&Uniform::new(a, b)?, value, ask),
            (Family::Exponential, &[lambda]) => continuous(&Exponential::new(lambda)?, value, ask),
            (Family::StudentT, &[df]) => continuous(&StudentT::new(df)?, value, ask),
            (Family::ChiSquared, &[df]) => continuous(&ChiSquared::new(df)?, value, ask),
            _ => return None,
        })
    }
}

/// Største nevner [`small_rational`] leter etter.
const SMALL_DENOMINATOR: i64 = 1_000_000;

/// Brøken med nevner høyst [`SMALL_DENOMINATOR`] som har `x` som sitt nærmeste flyttall
/// (`0.3` gir `3/10`, flyttallet for `1/6` gir `1/6`), funnet med kjedebrøk. `None` for negative
/// tall og tall uten en slik brøk.
fn small_rational(x: f64) -> Option<BigRational> {
    if !x.is_finite() || x < 0.0 || x > 1e15 {
        return None;
    }
    let (mut h, mut k) = ((0i64, 1i64), (1i64, 0i64));
    let mut y = x;
    for _ in 0..64 {
        let a = y.floor();
        #[expect(clippy::cast_possible_truncation, reason = "a ≤ 1e15 eller 1/brøkdel")]
        let a_int = a as i64;
        let next_h = a_int.checked_mul(h.1)?.checked_add(h.0)?;
        let next_k = a_int.checked_mul(k.1)?.checked_add(k.0)?;
        if next_k > SMALL_DENOMINATOR {
            return None;
        }
        h = (h.1, next_h);
        k = (k.1, next_k);
        #[expect(clippy::cast_precision_loss, reason = "begge er under 2^53")]
        #[expect(clippy::float_cmp, reason = "flyttallet til brøken skal være nøyaktig x")]
        if next_h as f64 / next_k as f64 == x {
            return Some(BigRational::new(BigInt::from(next_h), BigInt::from(next_k)));
        }
        let fraction = y - a;
        if fraction <= 0.0 {
            return None;
        }
        y = 1.0 / fraction;
    }
    None
}

/// Tallet et argument er skrevet som (`4`, `-1`, `0.5`, `3/2`), eller `None` for alt annet.
fn written_number(e: &Expr) -> Option<f64> {
    use setika_expr::{BinaryOp, UnaryOp};
    match e {
        Expr::Number(n) => Some(n.to_f64()),
        Expr::Unary { op: UnaryOp::Neg, expr } => written_number(expr).map(|v| -v),
        Expr::Binary { op: BinaryOp::Div, lhs, rhs } => {
            Some(written_number(lhs)? / written_number(rhs)?)
        }
        _ => None,
    }
}

impl DistributionCommand {
    /// Feilen når `kumulativ` er skrevet som et tall (`Binomisk(10, 0.3, 3, 4)`): argumentet er
    /// sann eller usann, og et tall der gir ellers et svar som ser riktig ut, men er et annet enn
    /// eleven mente (E24). Med to hele tall i en diskret fordeling, eller to tall i en kontinuerlig,
    /// viser meldingen hvordan P(a ≤ X ≤ b) skrives med tallene eleven brukte. `name` er navnet
    /// slik det ble skrevet.
    pub fn flag_error(self, name: &str, args: &[Expr]) -> Option<Message> {
        if !self.accepts(args.len()) {
            return None;
        }
        let position = self.cumulative_position()?;
        let flag = written_number(args.get(position)?)?;
        let value = written_number(&args[position - 1]);
        let parameters = &args[..position - 1];
        let call = |at: Expr, truth: bool| {
            let mut args = parameters.to_vec();
            args.push(at);
            if truth {
                args.push(Expr::symbol("sann"));
            }
            Expr::call(name, args)
        };
        // 0 og 1 er sann og usann skrevet som tall: meldingen sier hvordan de skrives, i stedet
        // for å gjette på et intervall (PLs valg, R6). Kallet avvises fortsatt.
        let truth = match flag.to_bits() {
            b if b == 1f64.to_bits() => Some("sann"),
            b if b == 0f64.to_bits() => Some("usann"),
            _ => None,
        };
        if let Some(truth) = truth {
            let mut fixed = args.to_vec();
            fixed[position] = Expr::symbol(truth);
            return Some(msg!(
                "dist.flagTruth",
                name = name,
                flag = setika_expr::to_text(&args[position]),
                example = setika_expr::to_text(&Expr::call(name, fixed))
            ));
        }
        let minus = |a, b| Expr::binary(setika_expr::BinaryOp::Sub, a, b);
        let example = match value.filter(|v| v.is_finite() && flag.is_finite()) {
            // P(a ≤ X ≤ b) = P(X ≤ b) − P(X ≤ a − 1) når X bare tar hele verdier.
            Some(v) if self.family.discrete() => {
                whole(v).zip(whole(flag)).map(|(a, b)| (a.min(b), a.max(b))).map(|(low, high)| {
                    let top = call(Expr::int(high), true);
                    let example =
                        if low <= 0 { top } else { minus(top, call(Expr::int(low - 1), true)) };
                    (low.to_string(), high.to_string(), example)
                })
            }
            // P(a ≤ X ≤ b) = P(X ≤ b) − P(X ≤ a); tre argumenter gir den kumulative.
            Some(v) => {
                let (low, high) = if v <= flag {
                    (&args[position - 1], &args[position])
                } else {
                    (&args[position], &args[position - 1])
                };
                let example = minus(call(high.clone(), false), call(low.clone(), false));
                Some((setika_expr::to_text(low), setika_expr::to_text(high), example))
            }
            None => None,
        };
        Some(match example {
            Some((from, to, example)) => msg!(
                "dist.flagInterval",
                name = name,
                from = from,
                to = to,
                example = setika_expr::to_text(&example)
            ),
            None => msg!("dist.flagNumber", name = name),
        })
    }
}

impl DistributionCommand {
    /// Merknaden når punktsannsynligheten i en diskret fordeling spørres om for en verdi som ikke er
    /// et heltall (`Binomisk(10, 0.3, 2.5)`): svaret 0 er riktig, for X tar bare hele verdier, men
    /// det kan se ut som en feil (R8). `None` for kumulative kall og hele verdier. `name` er
    /// navnet slik det ble skrevet.
    pub fn fraction_note(self, name: &str, args: &[Expr]) -> Option<Message> {
        if !self.family.discrete() || !self.accepts(args.len()) {
            return None;
        }
        let position = self.cumulative_position()?;
        let point = match args.get(position) {
            None => true,
            Some(Expr::Symbol(s)) => matches!(s.as_str(), "usann" | "false"),
            // Et tall der `kumulativ` står, har sin egen feil ([`Self::flag_error`]).
            Some(_) => false,
        };
        let at = &args[position - 1];
        let value = written_number(at).filter(|v| v.is_finite())?;
        (point && whole(value).is_none())
            .then(|| msg!("dist.notWhole", name = name, value = setika_expr::display_text(at)))
    }
}

/// Argumentene som eksakte tall, med `sann` og `usann` som 1 og 0.
fn rationals(args: &[Expr], decimals: bool) -> Option<Vec<BigRational>> {
    args.iter()
        .map(|a| match a {
            Expr::Symbol(s) if matches!(s.as_str(), "true" | "sann") => Some(BigRational::one()),
            Expr::Symbol(s) if matches!(s.as_str(), "false" | "usann") => Some(BigRational::zero()),
            other => exact_number(other, decimals),
        })
        .collect()
}

/// Et heltall eller en brøk av hele tall (`3`, `1/6`, `-2/5`) som tall; desimaltall gir `None`.
/// Med `decimals` leses også desimaltall eksakt (`0.3` er `3/10`).
fn exact_number(e: &Expr, decimals: bool) -> Option<BigRational> {
    use setika_expr::{BinaryOp, UnaryOp};
    match e {
        Expr::Number(n @ (Number::Integer(_) | Number::Rational { .. })) => n.to_rational(),
        Expr::Number(n @ Number::Decimal { .. }) if decimals => n.to_rational(),
        Expr::Unary { op: UnaryOp::Neg, expr } => exact_number(expr, decimals).map(|v| -v),
        Expr::Binary { op: BinaryOp::Div, lhs, rhs } => {
            let (a, b) = (exact_number(lhs, decimals)?, exact_number(rhs, decimals)?);
            (!b.is_zero()).then(|| a / b)
        }
        _ => None,
    }
}

/// De 15 første sifrene i et eksakt tall mellom −1 og 1, også når det er mindre enn det minste
/// flyttallet: fortegnet (sant når det er negativt), sifrene som helt tall og antall desimaler de
/// står med. `None` for 0, tall utenfor og uttrykk som ikke er en brøk.
pub fn leading_digits(number: &Expr) -> Option<(bool, u64, usize)> {
    let value = exact_number(number, true)?;
    let size = value.abs();
    if size.is_zero() || size >= BigRational::one() {
        return None;
    }
    // Biter i nevneren utover telleren gir antall nuller, på en desimal nær.
    let bits = size.denom().bits() - size.numer().bits();
    let places = usize::try_from(bits * 30_103 / 100_000).ok()? + 15;
    let scale = Pow::pow(BigInt::from(10), places);
    let digits = (size * BigRational::from_integer(scale)).round().to_integer().to_u64()?;
    Some((value.is_negative(), digits, places))
}

/// Binomialkoeffisienten `C(n, k)`.
fn choose(n: u64, k: u64) -> BigInt {
    let k = k.min(n - k.min(n));
    (0..k).fold(BigInt::one(), |acc, i| acc * (n - i) / (i + 1))
}

/// P(X ≤ top) for X binomisk med `n` forsøk og sannsynlighet `p`, eksakt. Med `p = a/d` er hvert
/// ledd `C(n, k)·a^k·(d − a)^(n−k)/d^n`: tellerne summeres som hele tall og oppdateres ledd for
/// ledd, og det deles én gang. Ledd for ledd som brøker tok sekunder for n i hundretallet (KR12).
fn binomial_cdf(n: u64, p: &BigRational, top: u64) -> BigRational {
    let (a, d) = (p.numer().clone(), p.denom().clone());
    let b = &d - &a;
    // b^(n−k) for k = 0..=top, bakfra: b^(n−top), …, b^n.
    let mut tail = vec![Pow::pow(&b, n - top)];
    for _ in 0..top {
        let next = tail.last().map_or_else(BigInt::one, |x| x * &b);
        tail.push(next);
    }
    let (mut ways, mut a_power, mut sum) = (BigInt::one(), BigInt::one(), BigInt::zero());
    for k in 0..=top {
        sum += &ways * &a_power * &tail[usize::try_from(top - k).unwrap_or(0)];
        ways = ways * (n - k) / (k + 1);
        a_power *= &a;
    }
    BigRational::new(sum, Pow::pow(&d, n))
}

/// P(X ≤ top) for X hypergeometrisk (populasjon `population`, `successes` suksesser, `draws`
/// trekk), eksakt, summert fra `floor`, det minste mulige antallet suksesser. Hvert ledd er
/// `C(K, k)·C(N − K, n − k)/C(N, n)`: tellerne er hele tall som følger av hverandre,
/// `C(K, k + 1)·C(N − K, n − k − 1) = C(K, k)·C(N − K, n − k)·(K − k)(n − k)/((k + 1)(N − K − n + k + 1))`,
/// så de summeres som hele tall og det deles én gang. Ledd for ledd som brøker tok rundt 5 ms per
/// celle for N = 600 (#42). Krever `floor ≤ top` innenfor støtten.
fn hypergeometric_cdf(
    population: u64,
    successes: u64,
    draws: u64,
    floor: u64,
    top: u64,
) -> BigRational {
    let failures = population - successes;
    let mut ways = choose(successes, floor) * choose(failures, draws - floor);
    let mut sum = BigInt::zero();
    for k in floor..=top {
        sum += &ways;
        if k < top {
            // Divisjonen går opp: resultatet er antall måter for k + 1.
            ways = ways * (successes - k) * (draws - k) / ((k + 1) * (failures + k + 1 - draws));
        }
    }
    BigRational::new(sum, choose(population, draws))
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
        let value = self.evaluate_exact(&rationals(args, false)?)?;
        (*value.denom() <= BigInt::from(EXACT_DENOMINATOR))
            .then(|| Expr::Number(Number::rational(&value)))
    }

    /// Svaret regnet eksakt og så avrundet én gang til desimaltall, når argumentene er tall
    /// (også desimaltall, `0.5` er `1/2`). Da gir `Binomisk(3, 0.5, 3)` nøyaktig `0.125`, ikke
    /// `0.12500000000000003` fra logaritmene i flyttallsutregningen (E38 (19)). `None` der
    /// [`Self::exact`] heller ikke kan regne eksakt (andre fordelinger, for store summer).
    pub fn exact_decimal(self, args: &[Expr]) -> Option<f64> {
        self.evaluate_exact(&rationals(args, true)?)?.to_f64()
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
                if p.is_negative() || *p > BigRational::one() {
                    return None;
                }
                let (a, d) = (p.numer().clone(), p.denom().clone());
                let b = &d - &a;
                Box::new(move |k| {
                    let ways = choose(n, k) * Pow::pow(&a, k) * Pow::pow(&b, n - k);
                    BigRational::new(ways, Pow::pow(&d, n))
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
            match (self.family, &args[..parameters]) {
                (Family::Binomial, [n, p]) => Some(binomial_cdf(whole(n)?, p, top)),
                (_, [population, successes, draws]) => Some(hypergeometric_cdf(
                    whole(population)?,
                    whole(successes)?,
                    whole(draws)?,
                    floor,
                    top,
                )),
                _ => None,
            }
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

    /// En sannsynlighet flyttallet runder til 0 eller 1, har likevel en størrelse; der den er nøyaktig
    /// 0 eller 1, har den ikke (#271). Tallene er regnet med 30 siffer utenfra.
    #[test]
    fn probabilities_beyond_the_smallest_float() {
        let beyond =
            |name: &str, args: &[f64]| distribution_command(name).expect(name).beyond_float(args);
        for (name, args, near_one, log) in [
            ("Normal", vec![0.0, 1.0, -40.0], false, -349.437_006_459_345_8),
            ("Normal", vec![0.0, 1.0, 40.0], true, -349.437_006_459_345_8),
            ("Normal", vec![10.0, 2.0, 90.0, 0.0], false, -347.834_675_456_780_5 - 2f64.log10()),
            ("Eksponential", vec![2.0, 500.0], true, -434.294_481_903_251_8),
            ("Kjikvadrat", vec![3.0, 2000.0], true, -432.741_809_859_319_7),
            ("Kjikvadrat", vec![300.0, 0.5], false, -353.173_746_111_972_8),
            ("StudentT", vec![1000.0, -60.0], false, -333.225_006_996_545),
            ("Poisson", vec![3.0, 1000.0, 1.0], true, -2_094.308_283_541_539),
            ("Poisson", vec![1000.0, 5.0, 1.0], false, -421.371_488_418_973_3),
            ("Binomisk", vec![5000.0, 1.0 / 6.0, 3.0, 1.0], false, -387.683_338_053_693),
        ] {
            let (one, found) = beyond(name, &args).unwrap_or_else(|| panic!("{name} {args:?}"));
            assert_eq!(one, near_one, "{name} {args:?}");
            assert!((found - log).abs() < 1e-8, "{name} {args:?}: {found}");
        }
        // Så langt ute at også logaritmen flyter over.
        assert_eq!(beyond("Normal", &[0.0, 1.0, 1e200]), Some((true, f64::NEG_INFINITY)));
        for (name, args) in [
            ("Binomisk", vec![10.0, 0.5, 10.0, 1.0]),
            ("Binomisk", vec![10.0, 0.5, 11.0]),
            ("Binomisk", vec![10.0, 0.0, 0.0, 1.0]),
            ("Poisson", vec![3.0, -1.0, 1.0]),
            ("Poisson", vec![3.0, 2.5]),
            ("Eksponential", vec![2.0, -1.0]),
            ("Eksponential", vec![2.0, 0.0]),
            ("Uniform", vec![0.0, 1.0, 2.0]),
            ("Hypergeometrisk", vec![6.0, 3.0, 2.0, 2.0, 1.0]),
            ("Normal", vec![0.0, 1.0, 5.0]),
            ("InversNormal", vec![0.0, 1.0, 0.0]),
            ("Normal", vec![0.0, -1.0, 40.0]),
        ] {
            assert_eq!(beyond(name, &args), None, "{name} {args:?}");
        }
    }

    /// Logaritmen er den samme som flyttallets der begge finnes.
    #[test]
    fn the_logarithm_agrees_with_the_float() {
        use setika_expr::commands::Distribution as Family;
        for (family, parameters, x, value) in [
            (Family::Normal, vec![1.0, 2.0], -30.0, run("Normal", &[1.0, 2.0, -30.0])),
            (Family::StudentT, vec![5.0], -400.0, run("StudentT", &[5.0, -400.0])),
            (Family::ChiSquared, vec![40.0], 1.0, run("Kjikvadrat", &[40.0, 1.0])),
            (Family::Poisson, vec![200.0], 60.0, run("Poisson", &[200.0, 60.0, 1.0])),
        ] {
            let ln = ln_probability(family, &parameters, x, Part::Lower).unwrap();
            assert!((ln - value.ln()).abs() < 1e-9, "{family:?}: {ln} {}", value.ln());
        }
    }

    /// R1: P(X > x) regnes fra halen, ikke som 1 − P(X ≤ x).
    #[test]
    fn the_upper_tail_does_not_vanish() {
        let upper = |name: &str, args: &[f64]| distribution_command(name).expect(name).upper(args);
        assert_eq!(upper("Binomisk", &[60.0, 0.5, 59.0, 1.0]), Some(0.5f64.powi(60)));
        let poisson = upper("Poisson", &[2.0, 29.0, 1.0]).unwrap();
        assert!(poisson > 0.0 && poisson < 1e-15, "{poisson}");
        let normal = upper("Normal", &[0.0, 1.0, 10.0]).unwrap();
        assert!((normal / 7.619_853_024_160_527e-24 - 1.0).abs() < 1e-9, "{normal}");
        // Bare kumulative kall har en hale.
        assert_eq!(upper("Binomisk", &[10.0, 0.5, 3.0, 0.0]), None);
        assert_eq!(upper("Binomisk", &[10.0, 0.5, 3.0]), None);
        assert_eq!(upper("InversNormal", &[0.0, 1.0, 0.5]), None);
    }

    /// Den kumulative binomiske regnes eksakt uten å bygge hvert ledd som brøk: den er lik summen
    /// av punktsannsynlighetene, og `n = 320` tar ikke sekunder (KR12).
    #[test]
    fn a_cumulative_binomial_is_exact_and_quick() {
        let rational =
            |a: i64, b: i64| Expr::Number(Number::rational(&BigRational::new(a.into(), b.into())));
        let int = |a: i64| rational(a, 1);
        let binomial = distribution_command("Binomisk").unwrap();
        for (n, p, top) in [(10, (1, 2), 3), (7, (2, 7), 0), (12, (5, 6), 11), (30, (3, 10), 17)] {
            let p = rational(p.0, p.1);
            let cumulative = binomial
                .evaluate_exact(&rationals(&[int(n), p.clone(), int(top), int(1)], false).unwrap());
            let sum = (0..=top)
                .map(|k| {
                    binomial
                        .evaluate_exact(&rationals(&[int(n), p.clone(), int(k)], false).unwrap())
                        .unwrap()
                })
                .fold(BigRational::zero(), |a, b| a + b);
            assert_eq!(cumulative, Some(sum), "{n} {top}");
        }
        let started = std::time::Instant::now();
        let big = binomial.evaluate_exact(
            &rationals(&[int(320), rational(3, 4), int(235), int(1)], false).unwrap(),
        );
        assert!(big.is_some());
        assert!(started.elapsed().as_millis() < 200, "{:?}", started.elapsed());
    }

    /// Den kumulative hypergeometriske er summen av punktsannsynlighetene, eksakt, for alle
    /// (N, K, n, x) med N ≤ 12 (også x under og over støtten, n = 0, K = 0 og K = N) og noen få
    /// nær N = 600 med lange tall, og en kolonne med 600 celler og N = 600 tar ikke sekunder (#42).
    #[test]
    fn a_cumulative_hypergeometric_is_the_sum_of_its_terms() {
        let hyper = distribution_command("Hypergeometrisk").unwrap();
        let int = |a: i64| BigRational::from_integer(a.into());
        let at = |args: [i64; 4], cumulative: bool| {
            let mut all: Vec<BigRational> = args.iter().map(|a| int(*a)).collect();
            all.push(int(i64::from(cumulative)));
            hyper.evaluate_exact(&all)
        };
        let check = |args: [i64; 4]| {
            let [population, successes, draws, x] = args;
            let sum = (0..=x)
                .map(|k| at([population, successes, draws, k], false).unwrap())
                .fold(BigRational::zero(), |a, b| a + b);
            assert_eq!(at(args, true), Some(sum), "{args:?}");
        };
        let mut cases = 0;
        for population in 0..=12 {
            for successes in 0..=population {
                for draws in 0..=population {
                    for x in -1..=population + 1 {
                        check([population, successes, draws, x]);
                        cases += 1;
                    }
                }
            }
        }
        assert!(cases > 3000, "{cases}");
        for args in [[600, 300, 300, 3], [600, 597, 300, 298], [599, 7, 590, 4], [600, 1, 600, 0]] {
            check(args);
        }
        // En hel kolonne: 1,6 s før (native, optimalisert), 11 ms etter og 70 ms i et testbygg.
        let started = std::time::Instant::now();
        for x in 0..600 {
            assert!(at([600, 300, 300, x], true).is_some());
        }
        assert!(started.elapsed().as_millis() < 1000, "{:?}", started.elapsed());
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

    /// E24: `kumulativ` er 0 eller 1 (sann eller usann). Et annet tall er ikke sann.
    #[test]
    fn a_flag_other_than_zero_or_one_is_undefined() {
        assert!(run("Binomisk", &[10.0, 0.3, 3.0, 4.0]).is_nan());
        assert!(run("Hypergeometrisk", &[20.0, 5.0, 4.0, 1.0, 3.0]).is_nan());
        assert!(run("Normal", &[0.0, 1.0, 1.0, 2.0]).is_nan());
        assert!(run("Poisson", &[2.0, 1.0, -1.0]).is_nan());
        assert!(run("Binomisk", &[10.0, 0.3, 3.0, 1.0]).is_finite());
    }

    /// E38 (19), R9: binomisk og hypergeometrisk regnes eksakt når det går, og avrundes aldri.
    #[test]
    fn exact_probabilities_give_the_nearest_float() {
        assert_eq!((1.0 / run("Binomisk", &[2.0, 1.0 / 6.0, 2.0])).floor(), 36.0);
        assert_eq!((1.0 / run("Binomisk", &[3.0, 0.5, 3.0, 0.0])).floor(), 8.0);
        assert_eq!(run("Binomisk", &[3.0, 0.5, 3.0, 0.0]).to_bits(), 0.125f64.to_bits());
        // Halen nær 1 beholder sifrene: 1 − P(X ≤ 19) er 0.25^20.
        let tail = 1.0 - run("Binomisk", &[20.0, 0.25, 19.0, 1.0]);
        assert_eq!(tail.to_bits(), 0.25f64.powi(20).to_bits());
        // Utenfor grensen, eller med en lang nevner, er svaret flyttallsutregningen som før.
        for args in
            [[2000.0, 0.3, 600.0, 1.0], [10.0, 0.123_456_789_1, 3.0, 0.0], [10.0, 0.3, 2.5, 0.0]]
        {
            let command = distribution_command("Binomisk").unwrap();
            let float = command.try_evaluate(&args).unwrap();
            assert_eq!(command.evaluate(&args).to_bits(), float.to_bits(), "{args:?}");
        }
        assert_eq!(small_rational(1.0 / 6.0), Some(BigRational::new(1.into(), 6.into())));
        assert_eq!(small_rational(0.3), Some(BigRational::new(3.into(), 10.into())));
    }

    /// R8: P(X = 2.5) = 0 er riktig, men svaret får en merknad om hvorfor.
    #[test]
    fn a_point_probability_at_a_fraction_has_a_note() {
        // Appens parser leser `sann` og `usann` som navn; her settes de inn direkte.
        let note = |text: &str, flag: Option<&str>| {
            let Expr::Call { name, mut args } = setika_expr::parse(text).expect(text) else {
                panic!("{text}")
            };
            args.extend(flag.map(Expr::symbol));
            distribution_command(&name)?.fraction_note(&name, &args).map(|m| m.code)
        };
        let noted = Some("dist.notWhole");
        assert_eq!(note("Binomisk(10, 0.3, 2.5)", None).as_deref(), noted);
        assert_eq!(note("Poisson(2, 5/2)", Some("usann")).as_deref(), noted);
        assert_eq!(note("Binomial(10, 0.3, 2.5)", Some("false")).as_deref(), noted);
        assert_eq!(run("Binomisk", &[10.0, 0.3, 2.5]), 0.0);
        assert_eq!(note("Binomisk(10, 0.3, 2)", None), None);
        assert_eq!(note("Binomisk(10, 0.3, 2.5)", Some("sann")), None);
        assert_eq!(note("Normal(0, 1, 2.5)", None), None);
    }

    fn flag_message(text: &str) -> Option<String> {
        let Expr::Call { name, args } = setika_expr::parse(text).expect(text) else {
            panic!("{text}")
        };
        let message = distribution_command(&name)?.flag_error(&name, &args)?;
        Some(format!("{} {:?}", message.code, message.params))
    }

    /// E24: et tall der `kumulativ` skal stå, gir en melding, med P(a ≤ X ≤ b) skrevet med
    /// tallene eleven brukte når det går.
    #[test]
    fn a_number_as_the_flag_explains_the_interval() {
        let binomial = flag_message("Binomisk(10, 0.3, 3, 4)").unwrap();
        assert!(binomial.starts_with("dist.flagInterval"), "{binomial}");
        assert!(
            binomial.contains("Binomisk(10, 0.3, 4, sann) - Binomisk(10, 0.3, 2, sann)"),
            "{binomial}"
        );
        // Fra 0 er det bare den kumulative.
        let from_zero = flag_message("Binomial(10, 0.3, 0, 2)").unwrap();
        assert!(from_zero.contains("\"Binomial(10, 0.3, 2, sann)\""), "{from_zero}");
        // Grensene i omvendt rekkefølge.
        let reversed = flag_message("Poisson(2, 5, 3)").unwrap();
        assert!(reversed.contains("Poisson(2, 5, sann) - Poisson(2, 2, sann)"), "{reversed}");
        let hyper = flag_message("Hypergeometrisk(20, 5, 4, 1, 3)").unwrap();
        assert!(hyper.contains("Hypergeometrisk(20, 5, 4, 3, sann)"), "{hyper}");
        let normal = flag_message("Normal(0, 1, 1, 2)").unwrap();
        assert!(normal.contains("Normal(0, 1, 2) - Normal(0, 1, 1)"), "{normal}");
        // `1` og `0` er heller ikke sann og usann, men meldingen sier hvordan de skrives (R6).
        let one = flag_message("Binomisk(10, 0.3, 3, 1)").unwrap();
        assert!(one.starts_with("dist.flagTruth"), "{one}");
        assert!(one.contains("\"Binomisk(10, 0.3, 3, sann)\""), "{one}");
        let zero = flag_message("Binomisk(10, 0.3, 3, 0)").unwrap();
        assert!(zero.contains("\"Binomisk(10, 0.3, 3, usann)\""), "{zero}");
        let normal = flag_message("Normal(0, 1, 2, 1)").unwrap();
        assert!(normal.contains("\"Normal(0, 1, 2, sann)\""), "{normal}");
        // Ikke hele tall i en diskret fordeling: bare forklaringen.
        assert!(flag_message("Binomisk(10, 0.3, 2.5, 4)").unwrap().starts_with("dist.flagNumber"));
        for fine in [
            "Binomisk(10, 0.3, 3, sann)",
            "Binomisk(10, 0.3, 3, false)",
            "Binomisk(10, 0.3, 3)",
            "Normal(0, 1, 2)",
        ] {
            assert_eq!(flag_message(fine), None, "{fine}");
        }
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
