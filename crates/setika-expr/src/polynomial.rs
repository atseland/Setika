//! Polynomer i inntil tre variabler, ganget ut ledd for ledd fra oppbygningen til et uttrykk, med
//! flyttallskoeffisienter. Dette er den ene utregningen bak gjenkjenningen av plan i 3D og bak
//! linjer, kjeglesnitt og polynomsøk i geometrien.

use std::collections::BTreeMap;

use num_rational::BigRational;
use num_traits::{ToPrimitive, Zero};

use crate::{BinaryOp, Env, Expr, Number, UnaryOp, eval_f64};

/// Så liten del av summen av leddene kan være ren avrunding.
const NOISE: f64 = 1e-14;

/// Flest variabler et polynom kan ha.
const VARIABLES: usize = 3;

/// Eksponentene i et ledd, en per variabel.
pub type Powers = [u32; VARIABLES];

/// Regningen en koeffisient trenger for å ganges ut.
trait Coefficient: Clone {
    fn number(v: i64) -> Self;
    fn add(self, other: Self) -> Self;
    fn negate(self) -> Self;
    fn multiply(&self, other: &Self) -> Self;
    fn divide(self, divisor: &Self) -> Self;
}

/// Koeffisienten i flyttall, og størrelsen på det den er summen av.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Measured {
    value: f64,
    size: f64,
}

impl Measured {
    fn new(value: f64) -> Self {
        Measured { value, size: value.abs() }
    }

    /// Kan hele koeffisienten være avrunding?
    fn drowned(&self) -> bool {
        self.size > 0.0 && self.value.abs() <= NOISE * self.size
    }
}

impl Coefficient for Measured {
    fn number(v: i64) -> Self {
        Measured::new(v as f64)
    }

    fn add(self, other: Self) -> Self {
        Measured { value: self.value + other.value, size: self.size + other.size }
    }

    fn negate(self) -> Self {
        // `0 − v`, så null ikke blir −0.
        Measured { value: 0.0 - self.value, ..self }
    }

    fn multiply(&self, other: &Self) -> Self {
        Measured { value: self.value * other.value, size: self.size * other.size }
    }

    fn divide(self, divisor: &Self) -> Self {
        Measured { value: self.value / divisor.value, size: self.size / divisor.size }
    }
}

/// Koeffisienten som eksakt brøk; `None` når den ikke kan regnes slik (`sqrt(2)`, `π`), eller
/// tallene blir for store.
type Exact = Option<BigRational>;

/// Flest biter i teller og nevner. Uten en grense vokser nøstede potenser til appen låser seg.
const MAX_BITS: u64 = 20_000;

fn bits(r: &BigRational) -> u64 {
    r.numer().bits().max(r.denom().bits())
}

fn bounded(r: BigRational) -> Exact {
    (bits(&r) <= MAX_BITS).then_some(r)
}

impl Coefficient for Exact {
    fn number(v: i64) -> Self {
        Some(BigRational::from_integer(v.into()))
    }

    fn add(self, other: Self) -> Self {
        bounded(self? + other?)
    }

    fn negate(self) -> Self {
        Some(-self?)
    }

    fn multiply(&self, other: &Self) -> Self {
        bounded(self.as_ref()? * other.as_ref()?)
    }

    fn divide(self, divisor: &Self) -> Self {
        let divisor = divisor.as_ref().filter(|d| !d.is_zero())?;
        bounded(self? / divisor)
    }
}

/// Leddene mens uttrykket ganges ut. Ledd som opphever hverandre, blir stående.
#[derive(Debug, Clone)]
struct Terms<C>(BTreeMap<Powers, C>);

fn total(powers: &Powers) -> u32 {
    powers.iter().sum()
}

impl<C: Coefficient> Terms<C> {
    fn constant(v: C) -> Self {
        Terms(BTreeMap::from([([0; VARIABLES], v)]))
    }

    /// Variabel nummer `i`.
    fn variable(i: usize) -> Self {
        let mut powers = [0; VARIABLES];
        powers[i] = 1;
        Terms(BTreeMap::from([(powers, C::number(1))]))
    }

    fn degree(&self) -> u32 {
        self.0.keys().map(total).max().unwrap_or(0)
    }

    fn put(&mut self, powers: Powers, v: C) {
        let sum = match self.0.remove(&powers) {
            Some(before) => before.add(v),
            None => v,
        };
        self.0.insert(powers, sum);
    }

    fn add(mut self, other: Self) -> Self {
        for (powers, v) in other.0 {
            self.put(powers, v);
        }
        self
    }

    fn map(self, f: impl Fn(C) -> C) -> Self {
        Terms(self.0.into_iter().map(|(powers, v)| (powers, f(v))).collect())
    }

    fn multiply(&self, other: &Self, max: u32) -> Option<Self> {
        if self.degree() + other.degree() > max {
            return None;
        }
        let mut out = Terms(BTreeMap::new());
        for (a, v) in &self.0 {
            for (b, w) in &other.0 {
                out.put(std::array::from_fn(|i| a[i] + b[i]), v.multiply(w));
            }
        }
        Some(out)
    }
}

/// Et polynom: hvert ledd med koeffisienten og størrelsen på det den er summen av, så
/// avrundingsrester (`0.1 + 0.2 - 0.3`) kan skilles fra små koeffisienter. Ledd som opphever
/// hverandre, blir stående med koeffisienten null. En koeffisient som forsvinner i leddene den er
/// summen av, er regnet i eksakte brøker når tallene er skrevet slik, og er da ikke avrunding:
/// `200000000000001 − 200000000000000` er 1 (#178).
#[derive(Debug, Clone)]
pub struct Polynomial(Terms<Measured>);

impl Polynomial {
    /// Høyeste samlede grad blant leddene, også dem som har opphevet hverandre.
    pub fn degree(&self) -> u32 {
        self.0.degree()
    }

    /// Koeffisienten foran leddet, slik den ble summert.
    pub fn sum(&self, powers: Powers) -> f64 {
        self.0.0.get(&powers).map_or(0.0, |c| c.value)
    }

    /// Summen av absoluttverdiene til det koeffisienten er summen av.
    pub fn size(&self, powers: Powers) -> f64 {
        self.0.0.get(&powers).map_or(0.0, |c| c.size)
    }

    /// Koeffisienten foran leddet, der rene avrundingsrester er null.
    pub fn coefficient(&self, powers: Powers) -> f64 {
        self.0.0.get(&powers).map_or(0.0, |c| if c.drowned() { 0.0 } else { c.value })
    }

    /// Forsvinner en koeffisient i leddene den er summen av, uten at brøkene kunne avgjøre om den
    /// er null (`(10^15 + sqrt(2)) x − 10^15 x`)?
    pub fn undecided(&self) -> bool {
        self.0.0.values().any(Measured::drowned)
    }

    /// Leddene med en koeffisient som er mer enn avrunding.
    pub fn terms(&self) -> impl Iterator<Item = (Powers, f64)> {
        self.0.0.keys().map(|p| (*p, self.coefficient(*p))).filter(|(_, v)| *v != 0.0)
    }
}

/// Nevner uttrykket en av variablene?
pub fn mentions(expr: &Expr, variables: &[&str]) -> bool {
    let symbols = expr.free_symbols();
    variables.iter().any(|v| symbols.contains(*v))
}

/// Hvordan et uttrykk ganges ut.
pub struct Expansion<'a> {
    /// Variablene, høyst tre, i rekkefølgen eksponentene i [`Powers`] står.
    pub variables: &'a [&'a str],
    /// Verdiene til alt annet.
    pub env: &'a dyn Env,
    /// Høyeste grad noe ledd kan få.
    pub max_degree: u32,
    /// Hvilke deluttrykk som regnes ut under ett, uten å ganges ut.
    pub constant: &'a dyn Fn(&Expr) -> bool,
}

impl Expansion<'_> {
    /// Verdien av et konstant deluttrykk; `None` når den ikke er et endelig tall.
    fn value(&self, expr: &Expr) -> Option<f64> {
        eval_f64(expr, self.env).ok().filter(|v| v.is_finite())
    }

    /// `expr` som polynom. `None` når det ikke er et polynom ut fra oppbygningen: et kall eller en
    /// annen funksjon av en variabel, en variabel i en nevner eller eksponent, eller for høy grad.
    pub fn polynomial(&self, expr: &Expr) -> Option<Polynomial> {
        let mut found = self.expand(expr, &|e| self.value(e).map(Measured::new))?;
        // Bare når flyttallene ikke avgjør det: brøkene koster mer.
        if found.0.values().any(Measured::drowned)
            && let Some(exact) = self.expand(expr, &|e| Some(self.exact(e)))
        {
            for (powers, c) in found.0.iter_mut().filter(|(_, c)| c.drowned()) {
                let known = exact.0.get(powers).and_then(|v| v.as_ref()?.to_f64());
                if let Some(v) = known.filter(|v| v.is_finite()) {
                    *c = Measured::new(v);
                }
            }
        }
        Some(Polynomial(found))
    }

    /// Verdien av et konstant deluttrykk som eksakt brøk: tall slik de er skrevet, og de fire
    /// regneartene. Et navn har bare flyttallet sitt, så det teller når det er et helt tall eller
    /// har så få sifre at det ikke er avrundet.
    fn exact(&self, expr: &Expr) -> Exact {
        let go = |e: &Expr| self.exact(e);
        match expr {
            Expr::Number(n) => n.to_rational().and_then(bounded),
            Expr::Symbol(s) => {
                let v = self.env.var(s)?;
                let whole = v.fract() == 0.0 && v.abs() < 9_007_199_254_740_992.0;
                (whole || few_digits(v)).then(|| Number::decimal(v)?.to_rational())?
            }
            Expr::Unary { op: UnaryOp::Neg, expr } => go(expr).negate(),
            Expr::Unary { op: UnaryOp::Percent, expr } => go(expr).divide(&Exact::number(100)),
            Expr::Binary { op, lhs, rhs } => match op {
                BinaryOp::Add => go(lhs).add(go(rhs)),
                BinaryOp::Sub => go(lhs).add(go(rhs).negate()),
                BinaryOp::Mul => go(lhs).multiply(&go(rhs)),
                BinaryOp::Div => go(lhs).divide(&go(rhs)),
                BinaryOp::Pow => {
                    let (base, n) = (go(lhs)?, go(rhs).filter(BigRational::is_integer)?);
                    let n = n.to_i32().filter(|n| n.unsigned_abs() <= MAX_EXPONENT)?;
                    let fits = bits(&base).saturating_mul(n.unsigned_abs().into()) <= MAX_BITS;
                    (fits && (n >= 0 || !base.is_zero())).then(|| base.pow(n))
                }
                _ => None,
            },
            _ => None,
        }
    }

    /// Uttrykket ganget ut, med koeffisienter der `value` gir verdien av et konstant deluttrykk.
    fn expand<C: Coefficient>(
        &self,
        expr: &Expr,
        value: &dyn Fn(&Expr) -> Option<C>,
    ) -> Option<Terms<C>> {
        if (self.constant)(expr) {
            return value(expr).map(Terms::constant);
        }
        let go = |e: &Expr| self.expand(e, value);
        match expr {
            Expr::Symbol(s) => {
                self.variables.iter().take(VARIABLES).position(|v| v == s).map(Terms::variable)
            }
            Expr::Unary { op: UnaryOp::Neg, expr } => Some(go(expr)?.map(C::negate)),
            // `%` og `°` ganger med en fast faktor.
            Expr::Unary { op: op @ (UnaryOp::Percent | UnaryOp::Degree), expr } => {
                let one = Expr::Unary { op: *op, expr: Box::new(Expr::int(1)) };
                go(expr)?.multiply(&Terms::constant(value(&one)?), self.max_degree)
            }
            Expr::Binary { op, lhs, rhs } => match op {
                BinaryOp::Add => Some(go(lhs)?.add(go(rhs)?)),
                BinaryOp::Sub => Some(go(lhs)?.add(go(rhs)?.map(C::negate))),
                BinaryOp::Mul => go(lhs)?.multiply(&go(rhs)?, self.max_degree),
                BinaryOp::Div if (self.constant)(rhs) => {
                    self.value(rhs).filter(|v| *v != 0.0)?;
                    let divisor = value(rhs)?;
                    Some(go(lhs)?.map(|c| c.divide(&divisor)))
                }
                BinaryOp::Pow if (self.constant)(rhs) => {
                    let n = self.value(rhs)?;
                    if n.fract() != 0.0 || !(0.0..=f64::from(self.max_degree)).contains(&n) {
                        return None;
                    }
                    let base = go(lhs)?;
                    (0..n as u32).try_fold(Terms::constant(C::number(1)), |out, _| {
                        out.multiply(&base, self.max_degree)
                    })
                }
                _ => None,
            },
            _ => None,
        }
    }
}

/// Største eksponent en konstant regnes eksakt med; tallene vokser med den.
const MAX_EXPONENT: u32 = 1000;

/// Har tallet så få gjeldende sifre (høyst 12) at det er skrevet slik, og ikke avrundet?
fn few_digits(v: f64) -> bool {
    let text = format!("{v:e}");
    let mantissa = text.split('e').next().unwrap_or_default();
    v.is_finite() && mantissa.chars().filter(char::is_ascii_digit).count() <= 12
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{EmptyEnv, parse};

    fn expand(text: &str, max_degree: u32) -> Option<Polynomial> {
        let variables = ["x", "y", "z"];
        let constant = |e: &Expr| !mentions(e, &variables);
        Expansion { variables: &variables, env: &EmptyEnv, max_degree, constant: &constant }
            .polynomial(&parse(text).unwrap())
    }

    #[test]
    fn terms_are_multiplied_out_and_cancel() {
        let p = expand("(x + 2 y)^2 - x^2 - 4 y^2 + z/4 - 1", 12).unwrap();
        let terms: Vec<_> = p.terms().collect();
        assert_eq!(terms, [([0, 0, 0], -1.0), ([0, 0, 1], 0.25), ([1, 1, 0], 4.0)]);
        let noise = expand("0.1 x + 0.2 x - 0.3 x", 12).unwrap();
        assert_eq!(noise.coefficient([1, 0, 0]), 0.0);
        assert_eq!(expand("10^(-14) x", 12).unwrap().coefficient([1, 0, 0]), 1e-14);
    }

    /// #178: en differanse av tall med mange sifre er det den er, ikke avrunding.
    #[test]
    fn a_small_difference_of_long_numbers_is_exact() {
        for (text, expected) in [
            ("200000000000001 x - 200000000000000 x", 1.0),
            ("100000000000000001 x - 100000000000000000 x", 1.0),
            ("200000000000001.5 x - 200000000000000 x", 1.5),
            ("0.1234567890123456 x - 0.1234567890123455 x", 1e-16),
            ("(10^17 + 1) x - 10^17 x", 1.0),
            ("pi y + 200000000000001 x - 200000000000000 x", 1.0),
            ("0.1 x + 0.2 x - 0.3 x", 0.0),
            ("x/3 + x/3 + x/3 - x", 0.0),
            // Røtter kan ikke regnes som brøk: resten er avrunding som før.
            ("sqrt(2) x - sqrt(8)/2 x + 0 x", 0.0),
        ] {
            let p = expand(text, 12).unwrap();
            assert_eq!(p.coefficient([1, 0, 0]), expected, "{text}");
        }
    }

    /// #219: nøstede potenser har en grense, så regningen aldri låser appen. Da er det flyttallene
    /// som står, og koeffisienten som forsvinner, er ikke avgjort.
    #[test]
    fn nested_powers_do_not_grow_without_bound() {
        for text in [
            "x - x + (((1.000000000001^1000)^1000)^1000) y",
            "x - x + ((1.000000000001^1000)^1000) y",
            "x - x + (((1.0001^1000 * 1.0001^1000) * 1.0001^1000)^100) y",
        ] {
            let started = std::time::Instant::now();
            let p = expand(text, 12).unwrap();
            assert!(started.elapsed().as_secs() < 2, "{text}");
            assert_eq!(p.coefficient([1, 0, 0]), 0.0, "{text}");
        }
        assert!(expand("(10^15 + sqrt(2)) x - 10^15 x", 12).unwrap().undecided());
        assert!(!expand("(10^15 + 1) x - 10^15 x", 12).unwrap().undecided());
    }

    #[test]
    fn what_is_not_a_polynomial() {
        for text in ["sin(x)", "1/x", "x/(y - y)", "2^x", "x^(-1)", "x^0.5", "x!", "x^13", "x/0"] {
            assert!(expand(text, 12).is_none(), "{text}");
        }
        assert!(expand("x^6 y^6", 12).is_some() && expand("x^7 y^6", 12).is_none());
        assert!(expand("x^1000000000", 12).is_none());
    }
}
