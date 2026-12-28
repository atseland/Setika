//! Rekkefølgen på to konstante uttrykk som flyttall ikke kan skille, også med logaritmer og
//! vinkelfunksjoner. Verdiene regnes med så mange siffer som trengs, og med en feilgrense: skiller
//! grensene dem, er rekkefølgen bevist. Gjør de ikke det, avgjør [`complexity`] om de er like.

use std::cmp::Ordering;

use num_bigint::BigInt;
use num_rational::BigRational;
use num_traits::{One, Signed, ToPrimitive, Zero};

use crate::node::{Cn, Node};

/// Flere biter enn dette regnes ikke ut.
const MAX_BITS: u64 = 4_000;
/// Biter til avrundingen underveis.
const GUARD: u64 = 256;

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
    let difference = precision.value(a)?.plus(&precision.value(b)?.negated());
    if difference.mid.abs() > difference.err {
        return Some(difference.mid.cmp(&BigInt::zero()));
    }
    let close = difference.err.bits() + 2 < GUARD;
    (close && need.is_some_and(|n| n <= MAX_BITS)).then_some(Ordering::Equal)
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
                Some((bits.saturating_add(b + 1), degree.saturating_mul(d)))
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
            let size = Precision(GUARD).value(exponent)?.mid.abs() >> GUARD;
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

    fn to_float(&self, x: &Ball) -> Option<f64> {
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

    fn pi(&self) -> Option<Ball> {
        let quarter = self.atan(&self.one())?;
        let half = quarter.plus(&quarter);
        Some(half.plus(&half))
    }

    fn asin(&self, t: &Ball) -> Option<Ball> {
        let rest = self.one().plus(&self.times(t, t)?.negated());
        let below = self.one().plus(&self.root(&rest, 2)?);
        let half = self.atan(&self.times(t, &self.reciprocal(&below)?)?)?;
        Some(half.plus(&half))
    }

    fn value(&self, node: &Node) -> Option<Ball> {
        match node {
            Node::Num(r) => Some(self.number(r)),
            Node::Const(Cn::Pi) => self.pi(),
            Node::Const(Cn::E) => self.exp(&self.one()),
            Node::Add(terms) => terms
                .iter()
                .try_fold(self.number(&BigRational::zero()), |s, t| Some(s.plus(&self.value(t)?))),
            Node::Mul(factors) => {
                factors.iter().try_fold(self.one(), |p, f| self.times(&p, &self.value(f)?))
            }
            Node::Pow(base, exponent) => {
                let base = self.value(base)?;
                let Some(x) = exponent.as_num() else {
                    return self.exp(&self.times(&self.value(exponent)?, &self.ln(&base)?)?);
                };
                let base = if x.is_negative() { self.reciprocal(&base)? } else { base };
                let q = x.denom().to_u32().filter(|q| *q <= 64)?;
                self.power(&self.root(&base, q)?, x.numer().abs().to_u64()?)
            }
            Node::Func(name, args) => {
                let args = args.iter().map(|a| self.value(a)).collect::<Option<Vec<_>>>()?;
                match args.as_slice() {
                    [x] => self.function(name, x),
                    [base, x] if name == "log" => self.logarithm(base, x),
                    _ => None,
                }
            }
            Node::Const(_) | Node::Sym(_) | Node::Undefined => None,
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
            let (a, b) = (low.value(&node).expect(text), high.value(&node).expect(text));
            let off = (&a.mid << 600u32) - &b.mid;
            assert!(off.abs() <= (&a.err << 600u32) + &b.err, "{text}");
            assert!(a.err.bits() < 200, "{text}: {}", a.err.bits());
            let float =
                setika_expr::eval_f64(&setika_expr::parse(text).unwrap(), &setika_expr::EmptyEnv);
            let (v, w) = (high.to_float(&b).unwrap(), float.unwrap());
            assert!((v - w).abs() <= 1e-9 * w.abs().max(1e-300), "{text}: {v} {w}");
        }
    }
}
