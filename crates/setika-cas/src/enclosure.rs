//! Rekkefølgen på to konstante uttrykk som flyttall ikke kan skille, også med logaritmer og
//! vinkelfunksjoner. Verdiene regnes med så mange siffer som trengs, og med en feilgrense: skiller
//! grensene dem, er rekkefølgen bevist. Gjør de ikke det, avgjør [`complexity`] om de er like.
//!
//! [`Enclosed`] er den samme regningen for tall som bygger på hverandre, som leddene i en følge.

use std::cell::RefCell;
use std::cmp::Ordering;

use num_bigint::BigInt;
use num_integer::Integer;
use num_rational::BigRational;
use num_traits::{One, Signed, ToPrimitive, Zero};

use setika_expr::{Expr, Number, msg};

use crate::budget;
use crate::convert;
use crate::error::{Result, unsupported};
use crate::node::{Cn, Node};

/// Flere biter enn dette regnes ikke ut.
const MAX_BITS: u64 = 4_000;
/// Sikre biter i [`value`].
pub(crate) const RELATIVE: u64 = 1_000;
/// Biter til avrundingen underveis.
const GUARD: u64 = 256;
/// Biter i et [`Enclosed`]. En følge der feilen åttedobles for hvert ledd (`3.9a(1 - a)`), har
/// fortsatt [`DIGITS`] sikre siffer etter 1000 ledd.
const RUNNING: Precision = Precision(6_000);
/// Biter i et tall som regnes ut én gang.
const SINGLE: Precision = Precision(2_000);
/// Gjeldende siffer et [`Enclosed`] skrives med: nok til at regning med tallet etterpå ikke mister
/// de sifrene som vises.
const DIGITS: u32 = 100;
/// Er færre siffer sikre, får tallet ingen verdi.
const FEWEST_DIGITS: u32 = 30;

/// Et tall med bevist feilgrense, til regning der de eksakte tallene blir for lange.
#[derive(Clone)]
pub struct Enclosed {
    ball: Ball,
    precision: Precision,
}

impl Enclosed {
    /// Verdien av `expr`, der hver bokstav er et tall fra den samme regningen. `None` når den ikke
    /// lar seg regne ut.
    pub fn new(expr: &Expr, known: &dyn Fn(&str) -> Option<Enclosed>) -> Option<Enclosed> {
        Enclosed::with(RUNNING, expr, known)
    }

    /// Som [`Enclosed::new`], for et tall det ikke regnes lange rekker videre med.
    pub fn single(expr: &Expr, known: &dyn Fn(&str) -> Option<Enclosed>) -> Option<Enclosed> {
        Enclosed::with(SINGLE, expr, known)
    }

    fn with(
        precision: Precision,
        expr: &Expr,
        known: &dyn Fn(&str) -> Option<Enclosed>,
    ) -> Option<Enclosed> {
        let node = convert::from_expr(expr).ok()?;
        let ball = precision.value(&node, &|name| known(name).map(|k| k.ball))?;
        // Er feilen større enn både 1 og tallet selv, sier tallet ingenting. Regnes det videre med
        // det, dobles lengden for hvert ledd.
        if ball.err.bits() > precision.0.max(ball.mid.bits()) {
            return None;
        }
        Some(Enclosed { ball, precision })
    }

    /// Tallet som brøk med bare sikre siffer. Regningen er da merket som tilnærmet.
    pub fn number(&self) -> Result<Expr> {
        let Ball { mid, err } = &self.ball;
        let bits = self.precision.0;
        let decimals = |v: &BigInt| v.to_string().trim_start_matches('-').len() as u32;
        let safe = match err.is_zero() {
            true => DIGITS,
            false => decimals(mid).saturating_sub(decimals(err) + 1).min(DIGITS),
        };
        if mid.is_zero() || safe < FEWEST_DIGITS {
            return unsupported(msg!("cas.unreliableDecimal"));
        }
        // Et større tall kan ikke vises på standardform, og nullene bak de sikre sifrene er ikke
        // sifre i tallet.
        if mid.bits() > bits + f64::MAX_EXP as u64 {
            return unsupported(msg!("cas.decimalOutOfRange"));
        }
        budget::mark_approximated();
        // Brøkdelen skrives i titallssystemet, så tallet er `mid/2^P` avrundet til `safe` siffer.
        let whole = decimals(&(mid >> bits));
        let places = i64::from(safe) - i64::from(whole);
        let one: BigInt = BigInt::one() << bits;
        // Et tall under 1 har nuller bak punktumet som ikke teller som siffer.
        let zeros = match (mid.abs() >> bits).is_zero() {
            true => i64::from(decimals(&(&one / mid.abs()))),
            false => 0,
        };
        let scale = BigInt::from(10).pow(u32::try_from((places + zeros).max(0)).unwrap_or(0));
        let doubled: BigInt = mid * &scale * 2 + &one;
        let rounded = doubled.div_floor(&(one * 2));
        Ok(Expr::Number(Number::rational(&BigRational::new(rounded, scale))))
    }
}

/// Rekkefølgen på `a` og `b`, og `None` når den ikke kan avgjøres.
///
/// `Less` og `Greater` er bevist. `Equal` er bevist for brøker og røtter. Med `π`, `e`, logaritmer og
/// vinkelfunksjoner er det antatt: verdiene er like i minst fire ganger så mange biter som tallene
/// i uttrykkene har.
pub(crate) fn compare(a: &Node, b: &Node) -> Option<Ordering> {
    let need = complexity(a)
        .zip(complexity(b))
        .map(|((m, d), (n, e))| (m.saturating_add(n)).saturating_mul(d.saturating_mul(e)));
    let bits = need.unwrap_or(MAX_BITS).min(MAX_BITS);
    let precision = Precision(bits + GUARD);
    let difference = precision.value(a, &|_| None)?.plus(&precision.value(b, &|_| None)?.negated());
    if difference.mid.abs() > difference.err {
        return Some(difference.mid.cmp(&BigInt::zero()));
    }
    let close = difference.err.bits() + 2 < GUARD;
    (close && need.is_some_and(|n| n <= MAX_BITS)).then_some(Ordering::Equal)
}

/// Verdien til et konstant uttrykk, med en relativ feil under `2^-RELATIVE`. Den er null når den ikke
/// kan skilles fra null med dobbelt så mange biter. `None` når verdien ikke lar seg regne ut.
pub(crate) fn value(node: &Node) -> Option<BigRational> {
    for bits in [RELATIVE + 400, 2 * RELATIVE + 400] {
        let ball = Precision(bits).value(node, &|_| None)?;
        if ball.mid.bits() > ball.err.bits() + RELATIVE {
            return Some(BigRational::new(ball.mid, BigInt::one() << bits));
        }
        if bits > 2 * RELATIVE && ball.mid.abs() <= ball.err && ball.err.bits() < GUARD {
            return Some(BigRational::zero());
        }
    }
    None
}

/// Er verdien til et konstant uttrykk bevist ulik null, eller lar den seg ikke regne ut?
pub(crate) fn differs_from_zero(node: &Node) -> bool {
    let ball = Precision(RELATIVE + 400).value(node, &|_| None);
    ball.is_none_or(|b| b.mid.abs() > b.err)
}

/// Fortegnet til et konstant uttrykk, bare når det er bevist: verdien er lenger fra null enn
/// feilgrensen, eller uttrykket har bare brøker og røtter og er mindre enn det kan være uten å være
/// null.
pub(crate) fn sign(node: &Node) -> Option<i8> {
    match compare(node, &Node::Num(BigRational::zero()))? {
        Ordering::Less => Some(-1),
        Ordering::Greater => Some(1),
        Ordering::Equal => (!node.any(&transcendental)).then_some(0),
    }
}

fn transcendental(node: &Node) -> bool {
    match node {
        Node::Const(_) => true,
        Node::Func(name, _) => name != "abs",
        Node::Pow(_, exponent) => exponent.as_num().is_none(),
        _ => false,
    }
}

/// Bitene `b` og graden `d` til et uttrykk av brøker og røtter: er det ulikt null, er det større enn
/// omtrent `2^(-b·d)`, fordi produktet av de konjugerte er en brøk ulik null. For andre funksjoner
/// finnes ingen slik grense; der teller bitene i argumentet fire ganger (`cos(x)` og `1` skiller seg
/// først i `x²`, `sin(x)` og `x` i `x³`), og en potens teller med hvor liten den kan bli.
fn complexity(node: &Node) -> Option<(u64, u64)> {
    let flat = |node: &Node| complexity(node).map(|(bits, degree)| bits.saturating_mul(degree));
    match node {
        Node::Num(r) => Some((r.numer().bits() + r.denom().bits(), 1)),
        Node::Const(Cn::Pi | Cn::E) => Some((4, 1)),
        Node::Add(parts) | Node::Mul(parts) => {
            parts.iter().try_fold((0u64, 1u64), |(bits, degree), part| {
                let (b, d) = complexity(part)?;
                Some((bits.saturating_add(b).saturating_add(1), degree.saturating_mul(d)))
            })
        }
        Node::Pow(base, exponent) => {
            if let Some(exponent) = exponent.as_num() {
                let (bits, degree) = complexity(base)?;
                let (p, q) = (exponent.numer().abs().to_u64()?, exponent.denom().to_u64()?);
                // En nevner er så liten som de konjugerte lar den være.
                let bits = if exponent.is_negative() { bits.saturating_mul(degree) } else { bits };
                return Some((bits.saturating_mul(p), degree.saturating_mul(q)));
            }
            let size = Precision(GUARD).value(exponent, &|_| None)?.mid.abs() >> GUARD;
            let bits = flat(base)?;
            let shrink = bits.saturating_mul(size.to_u64()?.saturating_add(1));
            Some((flat(exponent)?.saturating_add(bits).saturating_mul(4).max(shrink), 1))
        }
        Node::Func(_, args) => {
            let bits = args.iter().try_fold(0u64, |sum, a| Some(sum.saturating_add(flat(a)?)))?;
            Some((bits.saturating_mul(4), 1))
        }
        Node::Const(_) | Node::Sym(_) | Node::Undefined => None,
    }
}

/// Et tall mellom `mid - err` og `mid + err`, i enheter på `2^-P`.
#[derive(Clone)]
struct Ball {
    mid: BigInt,
    err: BigInt,
}

impl Ball {
    fn plus(&self, other: &Ball) -> Ball {
        Ball { mid: &self.mid + &other.mid, err: &self.err + &other.err }
    }

    fn negated(&self) -> Ball {
        Ball { mid: -&self.mid, err: self.err.clone() }
    }

    fn over(&self, n: u64) -> Ball {
        Ball { mid: &self.mid / n, err: &self.err / n + 2 }
    }

    /// Den største absoluttverdien tallet kan ha.
    fn size(&self) -> BigInt {
        self.mid.abs() + &self.err
    }
}

/// Regning med `P` biter bak komma.
#[derive(Clone, Copy)]
struct Precision(u64);

impl Precision {
    fn one(&self) -> Ball {
        Ball { mid: BigInt::one() << self.0, err: BigInt::zero() }
    }

    fn number(&self, r: &BigRational) -> Ball {
        let scaled: BigInt = r.numer() << self.0;
        let exact = (&scaled % r.denom()).is_zero();
        Ball { mid: scaled / r.denom(), err: BigInt::from(u8::from(!exact)) }
    }

    fn float(&self, v: f64) -> Option<Ball> {
        // Bare et startpunkt, så avrundingen er uten betydning.
        Some(Ball { err: BigInt::zero(), ..self.number(&BigRational::from_float(v)?) })
    }

    fn to_float(self, x: &Ball) -> Option<f64> {
        BigRational::new(x.mid.clone(), BigInt::one() << self.0).to_f64().filter(|v| v.is_finite())
    }

    /// `None` når produktet er så stort at regningen ikke lenger er verdt det.
    fn times(&self, a: &Ball, b: &Ball) -> Option<Ball> {
        let mid: BigInt = (&a.mid * &b.mid) >> self.0;
        let err: BigInt = (a.mid.abs() * &b.err + b.mid.abs() * &a.err + &a.err * &b.err) >> self.0;
        (mid.bits() <= self.0 + 4 * MAX_BITS).then(|| Ball { mid, err: err + 2 })
    }

    fn reciprocal(&self, x: &Ball) -> Option<Ball> {
        let least = x.mid.abs() - &x.err;
        if !least.is_positive() {
            return None;
        }
        let one: BigInt = BigInt::one() << (2 * self.0);
        let err: BigInt = (&x.err * &one) / (x.mid.abs() * least);
        Some(Ball { mid: one / &x.mid, err: err + 2 })
    }

    fn root(&self, x: &Ball, q: u32) -> Option<Ball> {
        if q == 1 {
            return Some(x.clone());
        }
        let (low, high) = (&x.mid - &x.err, &x.mid + &x.err);
        if high.is_negative() {
            return if q % 2 == 1 { self.root(&x.negated(), q).map(|r| r.negated()) } else { None };
        }
        if low.is_negative() {
            return None;
        }
        let of = |v: BigInt| (v << (self.0 * u64::from(q - 1))).nth_root(q);
        let (low, high) = (of(low), of(high) + 1);
        Some(Ball { err: &high - &low, mid: low })
    }

    fn power(&self, base: &Ball, mut p: u64) -> Option<Ball> {
        let (mut square, mut power) = (base.clone(), self.one());
        while p > 0 {
            if p & 1 == 1 {
                power = self.times(&power, &square)?;
            }
            p >>= 1;
            if p > 0 {
                square = self.times(&square, &square)?;
            }
        }
        Some(power)
    }

    /// `x` delt på `2^k` slik at det er under `2^-8`, og `k`.
    fn halved(&self, x: &Ball) -> Option<(Ball, u64)> {
        let k = (x.size().bits() + 8).saturating_sub(self.0);
        (k <= 80).then(|| (Ball { mid: &x.mid >> k, err: (&x.err >> k) + 2 }, k))
    }

    /// Summen av `first·s^n·x^(2n)/((a+1)(a+2)…)` der `a` øker med 2 og `s` er fortegnet: rekkene
    /// til sinus og cosinus.
    fn alternating(&self, first: Ball, square: &Ball, mut a: u64) -> Option<Ball> {
        let (mut sum, mut term) = (first.clone(), first);
        while term.mid.abs() > term.err {
            term = self.times(&term, square)?.over((a + 1) * (a + 2)).negated();
            sum = sum.plus(&term);
            a += 2;
        }
        // Resten er mindre enn det siste leddet.
        sum.err += term.size();
        Some(sum)
    }

    fn sin_cos(&self, x: &Ball) -> Option<(Ball, Ball)> {
        let (small, k) = self.halved(x)?;
        let square = self.times(&small, &small)?;
        let mut sin = self.alternating(small, &square, 1)?;
        let mut cos = self.alternating(self.one(), &square, 0)?;
        for _ in 0..k {
            let (both, square) = (self.times(&sin, &cos)?, self.times(&sin, &sin)?);
            sin = both.plus(&both);
            cos = self.one().plus(&square.plus(&square).negated());
        }
        Some((sin, cos))
    }

    fn exp(&self, x: &Ball) -> Option<Ball> {
        let (small, k) = self.halved(x)?;
        let (mut sum, mut term, mut n) = (self.one(), self.one(), 0);
        while term.mid.abs() > term.err {
            n += 1;
            term = self.times(&term, &small)?.over(n);
            sum = sum.plus(&term);
        }
        sum.err += term.size();
        (0..k).try_fold(sum, |e, _| self.times(&e, &e))
    }

    /// `y + g(r(y))` fra startpunktet `at`, der `|g(r) - r| <= r²`: Newtons metode med feilgrense.
    fn polish(&self, at: f64, step: impl Fn(&Ball) -> Option<Ball>) -> Option<Ball> {
        let mut y = self.float(at)?;
        for _ in 0..12 {
            let r = step(&y)?;
            if r.size().bits() >= self.0 {
                return None;
            }
            let rest: BigInt = (r.size() * r.size()) >> self.0;
            y = y.plus(&r);
            if rest <= &r.err + BigInt::one() {
                y.err += rest + 1;
                return Some(y);
            }
            y.err = BigInt::zero();
        }
        None
    }

    fn ln(&self, x: &Ball) -> Option<Ball> {
        if x.mid <= x.err {
            return None;
        }
        self.polish(self.to_float(x)?.ln(), |y| {
            let ratio = self.times(x, &self.exp(&y.negated())?)?;
            Some(ratio.plus(&self.one().negated()))
        })
    }

    fn logarithm(&self, base: &Ball, x: &Ball) -> Option<Ball> {
        self.times(&self.ln(x)?, &self.reciprocal(&self.ln(base)?)?)
    }

    fn atan(&self, t: &Ball) -> Option<Ball> {
        self.polish(self.to_float(t)?.atan(), |y| {
            let (sin, cos) = self.sin_cos(y)?;
            let above = self.times(t, &cos)?.plus(&sin.negated());
            self.times(&above, &self.reciprocal(&cos.plus(&self.times(t, &sin)?))?)
        })
    }

    /// π huskes for presisjonen den sist ble regnet med: en sum av `sin(kπ/200)` trenger den i hvert
    /// ledd.
    fn pi(&self) -> Option<Ball> {
        thread_local! {
            static PI: RefCell<Option<(u64, Ball)>> = const { RefCell::new(None) };
        }
        if let Some((_, pi)) = PI.with_borrow(|p| p.clone().filter(|(bits, _)| *bits == self.0)) {
            return Some(pi);
        }
        let quarter = self.atan(&self.one())?;
        let half = quarter.plus(&quarter);
        let pi = half.plus(&half);
        PI.set(Some((self.0, pi.clone())));
        Some(pi)
    }

    fn asin(&self, t: &Ball) -> Option<Ball> {
        let rest = self.one().plus(&self.times(t, t)?.negated());
        let below = self.one().plus(&self.root(&rest, 2)?);
        let half = self.atan(&self.times(t, &self.reciprocal(&below)?)?)?;
        Some(half.plus(&half))
    }

    /// `known` er verdien til en bokstav.
    fn value(&self, node: &Node, known: &dyn Fn(&str) -> Option<Ball>) -> Option<Ball> {
        let of = |node: &Node| self.value(node, known);
        match node {
            Node::Num(r) => Some(self.number(r)),
            Node::Const(Cn::Pi) => self.pi(),
            Node::Const(Cn::E) => self.exp(&self.one()),
            Node::Add(terms) => terms
                .iter()
                .try_fold(self.number(&BigRational::zero()), |s, t| Some(s.plus(&of(t)?))),
            Node::Mul(factors) => {
                factors.iter().try_fold(self.one(), |p, f| self.times(&p, &of(f)?))
            }
            Node::Pow(base, exponent) => {
                let base = of(base)?;
                let Some(x) = exponent.as_num() else {
                    return self.exp(&self.times(&of(exponent)?, &self.ln(&base)?)?);
                };
                let base = if x.is_negative() { self.reciprocal(&base)? } else { base };
                let q = x.denom().to_u32().filter(|q| *q <= 64)?;
                self.power(&self.root(&base, q)?, x.numer().abs().to_u64()?)
            }
            Node::Func(name, args) => {
                let args = args.iter().map(of).collect::<Option<Vec<_>>>()?;
                match args.as_slice() {
                    [x] => self.function(name, x),
                    [base, x] if name == "log" => self.logarithm(base, x),
                    _ => None,
                }
            }
            Node::Sym(name) => known(name),
            Node::Const(_) | Node::Undefined => None,
        }
    }

    fn function(&self, name: &str, x: &Ball) -> Option<Ball> {
        match name {
            "sin" => Some(self.sin_cos(x)?.0),
            "cos" => Some(self.sin_cos(x)?.1),
            "tan" => {
                let (sin, cos) = self.sin_cos(x)?;
                self.times(&sin, &self.reciprocal(&cos)?)
            }
            "ln" => self.ln(x),
            "lg" => self.logarithm(&self.number(&BigRational::from_integer(10.into())), x),
            "asin" => self.asin(x),
            "acos" => Some(self.pi()?.over(2).plus(&self.asin(x)?.negated())),
            "atan" => self.atan(x),
            "abs" => Some(Ball { mid: x.mid.abs(), err: x.err.clone() }),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::convert;

    fn node(text: &str) -> Node {
        convert::from_expr(&setika_expr::parse(text).unwrap()).unwrap()
    }

    /// Verdien ligger innenfor feilgrensen, og grensen er liten: med flere siffer flytter den seg
    /// ikke ut av den.
    #[test]
    fn the_error_bound_holds() {
        for text in [
            "pi",
            "e",
            "sqrt(2)",
            "ln(7)",
            "lg(3)",
            "sin(1)",
            "cos(100)",
            "tan(3/2)",
            "sin(10^15)",
            "asin(3/10)",
            "acos(-9/10)",
            "atan(50)",
            "e^(-20)",
            "2^sqrt(2)",
            "ln(1/10^30)",
            "abs(sin(4))",
            "(1+1/10^6)^(10^6)",
            "7^(1/3)",
            "e^(pi*sqrt(163))",
        ] {
            let node = node(text);
            let (low, high) = (Precision(300), Precision(900));
            let (a, b) = (
                low.value(&node, &|_| None).expect(text),
                high.value(&node, &|_| None).expect(text),
            );
            let off = (&a.mid << 600u32) - &b.mid;
            assert!(off.abs() <= (&a.err << 600u32) + &b.err, "{text}");
            assert!(a.err.bits() < 200, "{text}: {}", a.err.bits());
            let float =
                setika_expr::eval_f64(&setika_expr::parse(text).unwrap(), &setika_expr::EmptyEnv);
            let (v, w) = (high.to_float(&b).unwrap(), float.unwrap());
            assert!((v - w).abs() <= 1e-9 * w.abs().max(1e-300), "{text}: {v} {w}");
        }
    }

    /// Alle sifrene i tallet er riktige, også når feilen vokser for hvert ledd.
    #[test]
    fn a_running_number_shows_only_safe_digits() {
        let start = setika_expr::parse("3/10").unwrap();
        let step = setika_expr::parse("39/10*u*(1 - u)").unwrap();
        let mut exact = BigRational::new(3.into(), 10.into());
        let mut running = Enclosed::new(&start, &|_| None).unwrap();
        for _ in 0..12 {
            running = Enclosed::new(&step, &|_| Some(running.clone())).unwrap();
            exact = BigRational::new(39.into(), 10.into()) * &exact * (BigRational::one() - &exact);
        }
        let Ok(Expr::Number(shown)) = running.number() else { panic!("ingen verdi") };
        let off = (shown.to_rational().unwrap() - &exact).abs();
        assert!(off < exact * BigRational::new(1.into(), BigInt::from(10).pow(DIGITS - 2)));
        // Etter nok ledd er ingen siffer sikre.
        for _ in 0..4_000 {
            match Enclosed::new(&step, &|_| Some(running.clone())) {
                Some(next) => running = next,
                None => return,
            }
        }
        assert!(running.number().is_err());
    }

    /// Biter og grad kan bli større enn 64 biter (potensene i en logistisk regresjon med ti
    /// siffer). Da stopper de på det største tallet, som er mer enn noen grense tåler.
    #[test]
    fn a_huge_complexity_saturates() {
        let power = Node::Pow(
            Box::new(node("2/7")),
            Box::new(Node::Num(BigRational::from_integer(u64::MAX.into()))),
        );
        assert_eq!(complexity(&Node::Add(vec![power, node("1")])), Some((u64::MAX, 1)));
    }
}
