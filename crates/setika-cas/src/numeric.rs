//! Numeriske metoder. All flyttallsevaluering går gjennom [`setika_expr::eval_f64`].

use std::cell::Cell;

use setika_expr::msg;
use setika_expr::{Env, EvalError, Expr, eval_f64};

use num_bigint::{BigInt, BigUint};
use num_integer::Integer;
use num_rational::BigRational;
use num_traits::{One, Signed, ToPrimitive, Zero};
use setika_num::quadrature::{self, Refusal};
use setika_num::search::{self, horner};
pub(crate) use setika_num::search::{MAX_ROOTS, changes_far_out, complex_roots, same_root};

use crate::convert;
use crate::error::{CasError, Result, unsupported};
use crate::funcs;
use crate::node::{self, Cn, Node};
use crate::placeholder;
use crate::precise;

/// Verdien til et konstant uttrykk, også når den er uendelig eller udefinert (NaN).
pub(crate) fn raw_value(node: &Node) -> Option<f64> {
    eval_f64(&convert::to_expr(node).ok()?, &Constants).ok()
}

/// Miljøet for konstante uttrykk: ingen variabler, men fordelingskommandoene regnes ut.
struct Constants;

impl Env for Constants {
    fn var(&self, _name: &str) -> Option<f64> {
        None
    }
    fn call_expr(&self, name: &str, args: &[Expr]) -> Option<std::result::Result<f64, EvalError>> {
        distribution(name, args, self)
    }
}

/// Et kall av en fordelingskommando (`Normalfordeling(50, 4, x, sann)`) regnet ut i `env`, med
/// `sann` og `usann` på plassen til `kumulativ`. `None` når kallet ikke er en fordeling.
fn distribution(
    name: &str,
    args: &[Expr],
    env: &dyn Env,
) -> Option<std::result::Result<f64, EvalError>> {
    let command = setika_num::distribution_command(name).filter(|c| c.accepts(args.len()))?;
    let flag = command.cumulative_position();
    let values = args.iter().enumerate().map(|(i, arg)| match arg {
        Expr::Symbol(word) if Some(i) == flag => {
            setika_num::cumulative_flag(word).ok_or_else(|| EvalError::UnknownSymbol(word.clone()))
        }
        _ => eval_f64(arg, env),
    });
    Some(values.collect::<std::result::Result<Vec<_>, _>>().map(|v| command.evaluate(&v)))
}

/// Verdien til et konstant uttrykk, når den er endelig og til å stole på.
pub(crate) fn value(node: &Node) -> Option<f64> {
    match reliable(node) {
        Value::Good(v) => Some(v).filter(|v| v.is_finite()),
        // Fortegn og størrelse kan fortsatt brukes grovt når leddene nuller ut hverandre.
        Value::Cancelled(v) => Some(v).filter(|v| v.is_finite()),
        Value::Failed => None,
    }
}

pub(crate) enum Value {
    Good(f64),
    /// Leddene nuller nesten ut hverandre, og høyere presisjon er ikke tilgjengelig.
    Cancelled(f64),
    Failed,
}

/// Størst mulig tap av siffer i en sum inne i uttrykket: `min |sum| / max |ledd|`.
fn cancellation(node: &Node) -> f64 {
    let mut worst = node.children().iter().map(|c| cancellation(c)).fold(1.0, f64::min);
    if let Node::Add(terms) = node
        && !node.has_symbols()
        && let Some(sum) = raw_value(node)
    {
        let largest = terms.iter().filter_map(raw_value).map(f64::abs).fold(0.0, f64::max);
        if largest > 0.0 && largest.is_finite() {
            worst = worst.min(sum.abs() / largest);
        }
    }
    worst
}

/// Største argument en periodisk funksjon kan få når det ikke er et eksakt flyttall. Feilen i
/// argumentet er omtrent `|x|·10^-16`, og den slår rett ut i funksjonsverdien.
const MAX_INEXACT_ANGLE: f64 = 1e6;

/// Har uttrykket en periodisk funksjon av et så stort tall at flyttallsverdien er meningsløs?
pub(crate) fn lost_period(node: &Node) -> bool {
    node.any(&|n| {
        let Node::Func(name, args) = n else { return false };
        let [a] = args.as_slice() else { return false };
        if !funcs::is_trig(name) || a.has_symbols() {
            return false;
        }
        let Some(v) = raw_value(a) else { return false };
        // Et tall som er nøyaktig et flyttall, reduseres riktig uansett størrelse.
        v.abs() > MAX_INEXACT_ANGLE
            && a.as_num().is_none_or(|r| BigRational::from_float(v).as_ref() != Some(r))
    })
}

/// Er tallet nærmere 0 enn det minste flyttallet (`e^(-1000)`)? En sum eller en funksjon som blir 0
/// (`ln(1 + 10^-20)`), har mistet sifrene i stedet.
pub(crate) fn underflows(node: &Node) -> bool {
    let zero = |n: &Node| raw_value(n) == Some(0.0);
    zero(node)
        && !lost_period(node)
        && !node.any(&|n| matches!(n, Node::Add(_) | Node::Func(..)) && zero(n))
}

/// Nuller leddene i en sum i uttrykket nesten ut hverandre, så summen kan være 0?
pub(crate) fn cancels(node: &Node) -> bool {
    cancellation(node) < 1e-3
}

pub(crate) fn reliable(node: &Node) -> Value {
    if crate::budget::charge(node.size() as u64 / 8) || lost_period(node) {
        return Value::Failed;
    }
    let Some(v) = raw_value(node) else { return Value::Failed };
    let loss = cancellation(node);
    let degenerate = v == 0.0 || !v.is_finite() || v.abs() < f64::MIN_POSITIVE;
    if loss >= 1e-3 && !degenerate {
        return Value::Good(v);
    }
    if let Some(exact) = precise::evaluate(node) {
        return match ToPrimitive::to_f64(&exact) {
            // En verdi som ikke er null, men blir 0 eller ∞, kan ikke skrives som flyttall.
            Some(w) if w.is_finite() && (w != 0.0 || exact.is_zero()) => Value::Good(w),
            _ => Value::Failed,
        };
    }
    // Små tap i flere ledd etter hverandre ganges sammen, så verdien kan være bare avrunding.
    let noise = || error_bound(node).is_some_and(|(_, error)| v.abs() <= error);
    if loss < 1e-11 || noise() { Value::Cancelled(v) } else { Value::Good(v) }
}

/// Graden til leddet `c·var^k`, når det er et.
fn power_term(t: &Node, var: &str) -> Option<(BigRational, usize)> {
    let (c, rest) = node::split_coeff(t);
    let k = match &rest {
        r if r.is_one() => 0,
        Node::Sym(s) if s == var => 1,
        Node::Pow(b, e) if matches!(&**b, Node::Sym(s) if s == var) => {
            e.as_num().filter(|r| r.is_integer())?.numer().to_usize().filter(|k| *k <= 200)?
        }
        _ => return None,
    };
    Some((c, k))
}

fn is_power_term(t: &Node, var: &str) -> bool {
    power_term(t, var).is_some()
}

/// Et polynom med brøkkoeffisienter, regnet ut slik at utslokning ikke ødelegger verdien.
struct Polynomial {
    /// Koeffisientene ganget med fellesnevneren `denominator`.
    integer: Vec<BigInt>,
    denominator: BigInt,
    float: Vec<f64>,
    /// Siste eksakte utregning, `(x, verdi)`: samme polynom står ofte flere steder i uttrykket.
    last: Cell<Option<(u64, f64)>>,
}

impl Polynomial {
    /// `node` som sum av ledd `c·var^k`, med minst grad 2.
    fn new(node: &Node, var: &str) -> Option<Polynomial> {
        let Node::Add(terms) = node else { return None };
        let mut exact: Vec<BigRational> = Vec::new();
        for t in terms {
            let (c, k) = power_term(t, var)?;
            if exact.len() <= k {
                exact.resize(k + 1, BigRational::zero());
            }
            exact[k] += c;
        }
        if exact.len() < 3 {
            return None;
        }
        Polynomial::from_coefficients(&exact)
    }

    /// Fra koeffisientene, fra grad 0.
    fn from_coefficients(exact: &[BigRational]) -> Option<Polynomial> {
        let float = exact.iter().map(ToPrimitive::to_f64).collect::<Option<Vec<_>>>()?;
        let denominator = exact.iter().fold(BigInt::one(), |acc, c| acc.lcm(c.denom()));
        let integer = exact.iter().map(|c| c.numer() * (&denominator / c.denom())).collect();
        Some(Polynomial { integer, denominator, float, last: Cell::new(None) })
    }

    fn at(&self, x: f64) -> f64 {
        let value = horner(&self.float, x);
        if !value.is_finite() {
            return value;
        }
        let size = self.float.iter().rev().fold(0.0, |acc, c| acc * x.abs() + c.abs());
        let noise = size * f64::EPSILON * self.float.len() as f64 * 2.0;
        // Minst ti riktige sifre i flyttall; ellers regnes det eksakt.
        if value.abs() >= noise * 1e10 || !x.is_finite() {
            return value;
        }
        if let Some((at, exact)) = self.last.get()
            && at == x.to_bits()
        {
            return exact;
        }
        if crate::budget::charge(self.integer.len() as u64 * 2) {
            return f64::NAN;
        }
        let exact = self.exact_at(x);
        self.last.set(Some((x.to_bits(), exact)));
        exact
    }

    /// Verdien i det endelige flyttallet `x`, korrekt avrundet. `x` er `p/2^s`, så alt regnes i
    /// heltall; brøkregning ville forkortet i hvert steg.
    fn exact_at(&self, x: f64) -> f64 {
        let (mantissa, exponent, sign) = num_traits::Float::integer_decode(x);
        let mut p = BigInt::from(mantissa) * i32::from(sign);
        let mut e = i64::from(exponent);
        let zeros = i64::from(mantissa.trailing_zeros().min(63));
        if mantissa != 0 {
            p >>= zeros;
            e += zeros;
        } else {
            e = 0;
        }
        if e > 0 {
            p <<= e;
        }
        let s = (-e).max(0);
        // Σ c_k p^k 2^(s(n−k)), som deles på `denominator · 2^(sn)`.
        let mut sum = BigInt::zero();
        let mut shift = 0;
        for c in self.integer.iter().rev() {
            sum = sum * &p + (c << shift);
            shift += s;
        }
        quotient(&sum, &self.denominator, -(shift - s))
    }
}

/// `n / d · 2^exponent` som nærmeste flyttall. `d` er positiv.
fn quotient(n: &BigInt, d: &BigInt, exponent: i64) -> f64 {
    if n.is_zero() {
        return 0.0;
    }
    // Kvotienten får minst 65 biter; en rest merkes i den laveste, så avrundingen blir riktig.
    let shift = 65 + d.bits() as i64 - n.bits() as i64;
    let magnitude = n.magnitude();
    let (mut q, rest) = if shift >= 0 {
        (magnitude << shift).div_rem(d.magnitude())
    } else {
        magnitude.div_rem(&(d.magnitude() << -shift))
    };
    if !rest.is_zero() {
        q |= BigUint::one();
    }
    let mut value = q.to_f64().unwrap_or(f64::INFINITY);
    // I flere steg, så mellomresultatet ikke går ut av flyttallenes område.
    let mut left = (exponent - shift).clamp(-4000, 4000) as i32;
    while left != 0 {
        let step = left.clamp(-1000, 1000);
        value *= 2f64.powi(step);
        left -= step;
    }
    if n.is_negative() { -value } else { value }
}

/// Bytt ut polynomdelene med hjelpenavn, så de kan regnes nøyaktig.
fn extract_polynomials(node: &Node, var: &str, out: &mut Vec<Polynomial>) -> Node {
    if let Some(p) = Polynomial::new(node, var) {
        out.push(p);
        return node::sym(&placeholder::polynomial(out.len() - 1));
    }
    match node {
        Node::Func(name, args) => Node::Func(
            name.clone(),
            args.iter().map(|a| extract_polynomials(a, var, out)).collect(),
        ),
        Node::Pow(b, x) => Node::Pow(
            Box::new(extract_polynomials(b, var, out)),
            Box::new(extract_polynomials(x, var, out)),
        ),
        Node::Add(a) => {
            // Polynomleddene kan også stå ganget ut ved siden av andre ledd, som i
            // `x^2 - 14x + 49 + sin(x)`.
            let (part, mut rest): (Vec<Node>, Vec<Node>) =
                a.iter().cloned().partition(|t| is_power_term(t, var));
            match Polynomial::new(&Node::Add(part), var) {
                Some(p) if !rest.is_empty() => {
                    out.push(p);
                    let name = node::sym(&placeholder::polynomial(out.len() - 1));
                    rest = rest.iter().map(|c| extract_polynomials(c, var, out)).collect();
                    rest.push(name);
                    Node::Add(rest)
                }
                _ => Node::Add(a.iter().map(|c| extract_polynomials(c, var, out)).collect()),
            }
        }
        Node::Mul(a) => Node::Mul(a.iter().map(|c| extract_polynomials(c, var, out)).collect()),
        other => other.clone(),
    }
}

/// En funksjon av én variabel.
pub(crate) struct Fun {
    expr: Expr,
    var: String,
    polynomials: Vec<Polynomial>,
    /// Arbeidsenheter per utregning.
    cost: u64,
}

struct Point<'a> {
    fun: &'a Fun,
    x: f64,
}

impl Env for Point<'_> {
    fn var(&self, name: &str) -> Option<f64> {
        if name == self.fun.var {
            return Some(self.x);
        }
        let index = placeholder::polynomial_index(name)?;
        self.fun.polynomials.get(index).map(|p| p.at(self.x))
    }
    fn call_expr(&self, name: &str, args: &[Expr]) -> Option<std::result::Result<f64, EvalError>> {
        distribution(name, args, self)
    }
}

impl Fun {
    /// Feiler når uttrykket har andre ukjente enn `var`, eller ikke kan regnes ut.
    pub(crate) fn new(node: &Node, var: &str) -> Result<Fun> {
        let cost = 1 + node.size() as u64 / 4;
        let mut polynomials = Vec::new();
        let node = extract_polynomials(node, var, &mut polynomials);
        let expr = convert::to_expr(&node)?;
        let f = Fun { expr, var: var.to_owned(), polynomials, cost };
        eval_f64(&f.expr, &Point { fun: &f, x: 0.5 })?;
        Ok(f)
    }

    pub(crate) fn at(&self, x: f64) -> f64 {
        // Uten budsjett igjen blir hele kallet forkastet; da er det ingen grunn til å regne.
        if crate::budget::charge(self.cost) {
            return f64::NAN;
        }
        eval_f64(&self.expr, &Point { fun: self, x }).unwrap_or(f64::NAN)
    }

    /// Er en del av uttrykket for stor for flyttall i `x` (`e^(1000x)` i 71)?
    pub(crate) fn overflows(&self, x: f64) -> bool {
        fn infinite(e: &Expr, at: &Point) -> bool {
            eval_f64(e, at).is_ok_and(f64::is_infinite)
                || e.children().into_iter().any(|c| infinite(c, at))
        }
        infinite(&self.expr, &Point { fun: self, x })
    }
}

// Selve søkene og integrasjonen ligger i `setika-num`. Her kobles de til budsjettet og
// feilmeldingene.

/// Alle røtter i `[a, b]`: oppløsningen økes til antallet står stille.
pub(crate) fn all_roots_in(f: &dyn Fn(f64) -> f64, a: f64, b: f64) -> Result<Vec<f64>> {
    let found = search::roots_in_checked(f, a, b, &crate::budget::charge);
    if found.complete {
        return Ok(found.points);
    }
    // Grafen viser det søket fant og sier fra; en kommando gir en feil.
    if crate::budget::is_best_effort() && !crate::budget::exhausted() {
        crate::budget::mark_incomplete();
        return Ok(found.points);
    }
    unsupported(msg!("cas.rootsTooClose"))
}

/// Røtter i `[a, b]`.
pub(crate) fn roots_in(f: &dyn Fn(f64) -> f64, a: f64, b: f64) -> Vec<f64> {
    search::roots_in(f, a, b, &crate::budget::charge)
}

/// Røtter på hele tallinja: tett rundt origo og logaritmisk utover.
pub(crate) fn roots_global(f: &dyn Fn(f64) -> f64) -> Vec<f64> {
    search::roots_global(f, &crate::budget::charge)
}

/// Som [`roots_global`], og om det fantes flere røtter enn [`MAX_ROOTS`].
pub(crate) fn roots_global_counted(f: &dyn Fn(f64) -> f64) -> (Vec<f64>, bool) {
    search::roots_global_counted(f, &crate::budget::charge)
}

/// Som [`roots_global_counted`], med ekstra tette prøver rundt `special` (poler og kanter).
pub(crate) fn roots_global_around(f: &dyn Fn(f64) -> f64, special: &[f64]) -> (Vec<f64>, bool) {
    search::roots_global_around(f, special, &crate::budget::charge)
}

/// Alle reelle røtter i et polynom (koeffisienter fra grad 0).
pub(crate) fn polynomial_roots(c: &[f64]) -> Vec<f64> {
    search::polynomial_roots(c, &crate::budget::charge)
}

/// Adaptiv numerisk integrasjon, se [`setika_num::quadrature::checked`].
pub(crate) fn quadrature(
    f: &dyn Fn(f64) -> f64,
    a: f64,
    b: f64,
    known: quadrature::Known,
    piecewise: bool,
) -> Result<f64> {
    quadrature::checked(f, a, b, known, piecewise).map_err(|refusal| match refusal {
        Refusal::Undefined => CasError::Undefined,
        Refusal::Divergent => CasError::DivergentIntegral,
        Refusal::Imprecise => CasError::Unsupported(msg!("cas.integralImprecise")),
        Refusal::Unseen => CasError::Unsupported(msg!("cas.narrowPeak")),
    })
}

/// Har uttrykket trigonometriske funksjoner av `var`?
pub(crate) fn has_trig(f: &Node, var: &str) -> bool {
    f.any(&|x| matches!(x, Node::Func(n, _) if funcs::is_trig(n)) && x.depends_on(var))
}

/// Har uttrykket funksjoner med sprang?
pub(crate) fn has_steps(f: &Node) -> bool {
    f.any(&|x| matches!(x, Node::Func(n, _) if funcs::has_jumps(n)))
}

/// Avrundingen i én flyttallsoperasjon.
const UNIT: f64 = f64::EPSILON / 2.0;

/// Flyttallsverdien til et konstant uttrykk og et anslag over den absolutte feilen i den, når
/// alle deluttrykkene regnes i flyttall. Feilen følger med gjennom hver operasjon: avrundingen i
/// tallene og i operasjonen selv, forsterket av det som kommer etter (en potens ganger den
/// relative feilen med eksponenten, `sin` nær et nullpunkt deler på en liten verdi). Den
/// deriverte av en funksjon anslås med en differansekvotient. `None` når det ikke kan anslås.
fn error_bound(node: &Node) -> Option<(f64, f64)> {
    let value = raw_value(node).filter(|v| v.is_finite())?;
    let error = match node {
        Node::Num(r) => {
            if BigRational::from_float(value).as_ref() == Some(r) {
                0.0
            } else {
                UNIT * value.abs()
            }
        }
        Node::Const(Cn::Pi | Cn::E) => UNIT * value.abs(),
        Node::Add(terms) => {
            let mut error = 0.0;
            let mut size = 0.0;
            for t in terms {
                let (v, e) = error_bound(t)?;
                error += e;
                size += v.abs();
            }
            error + (terms.len() as f64 - 1.0) * UNIT * size
        }
        Node::Mul(factors) => {
            let mut relative = (factors.len() as f64 - 1.0) * UNIT;
            for f in factors {
                let (v, e) = error_bound(f)?;
                if v == 0.0 {
                    return (e == 0.0).then_some((value, 0.0));
                }
                relative += e / v.abs();
            }
            relative * value.abs()
        }
        Node::Pow(b, x) => {
            let (bv, be) = error_bound(b)?;
            let (xv, xe) = error_bound(x)?;
            if bv == 0.0 {
                return None;
            }
            (xv.abs() * be / bv.abs() + bv.abs().ln().abs() * xe + UNIT) * value.abs()
        }
        Node::Func(name, args) => {
            let mut error = UNIT * value.abs();
            for (i, a) in args.iter().enumerate() {
                let (av, ae) = error_bound(a)?;
                if ae == 0.0 {
                    continue;
                }
                let at = |x: f64| {
                    let mut moved = args.clone();
                    moved[i] = node::num(BigRational::from_float(x)?);
                    raw_value(&Node::Func(name.clone(), moved)).filter(|v| v.is_finite())
                };
                // Nær en pol eller kanten av definisjonsmengden (`tan(π/2 - 10^-10)`,
                // `acos(1 - 10^-12)`) går steget over den, og stigningen blir mange tierpotenser
                // for liten. Steget gjøres da mindre til stigningene på hver side stemmer; stemmer
                // de aldri, gjelder den største (runde 2: L2-C-5).
                let floor = ae.max(av.abs() * UNIT).max(1e-300);
                let mut h = (av.abs() * 1e-7).max(floor);
                let slope = loop {
                    let forward = at(av + h).map(|p| (p - value) / h);
                    let backward = at(av - h).map(|q| (value - q) / h);
                    let last = h <= floor;
                    match (forward, backward) {
                        (Some(f), Some(b))
                            if (f - b).abs() * ae <= UNIT * value.abs()
                                || (f - b).abs() <= 0.1 * f.abs().max(b.abs()) =>
                        {
                            break f64::midpoint(f, b);
                        }
                        (Some(f), Some(b)) if last => break f.abs().max(b.abs()),
                        (Some(s), None) | (None, Some(s)) if last => break s,
                        (None, None) if last => return None,
                        _ => h = (h / 1000.0).max(floor),
                    }
                };
                error += slope.abs() * ae;
            }
            error
        }
        _ => return None,
    };
    Some((value, error))
}

/// Hvor mange gjeldende siffer flyttallsverdien av uttrykket har, ifølge [`error_bound`]: et
/// siffer teller når feilen er under en halv enhet på den plassen. `None` når feilen ikke kan
/// anslås.
fn bound_digits(node: &Node) -> Option<f64> {
    let (value, error) = error_bound(node)?;
    if value == 0.0 {
        return None;
    }
    if error == 0.0 {
        return Some(17.0);
    }
    Some((value.abs().log10().floor() + 1.0 - (2.0 * error).log10()).floor())
}

/// Hvor mange av de ønskede sifrene overlever i flyttall? Utslokning i summer og forsterket
/// avrunding ([`error_bound`]) teller begge.
pub(crate) fn trusted_digits(node: &Node, wanted: u8) -> Result<u8> {
    let loss = cancellation(node);
    if precise::evaluate(node).is_some() {
        return Ok(wanted);
    }
    let mut left = if loss >= 1e-3 { 17.0 } else { (15.0 + loss.log10()).floor() };
    if let Some(digits) = bound_digits(node) {
        left = left.min(digits);
    }
    if left >= f64::from(wanted) {
        return Ok(wanted);
    }
    if left < 3.0 {
        return unsupported(msg!("cas.unreliableDecimal"));
    }
    Ok(wanted.min(left as u8))
}

/// Verdien med høy presisjon når flyttallene har mistet sifre som trengs.
pub(crate) fn more_precise(node: &Node, wanted: u8) -> Option<f64> {
    if bound_digits(node).is_none_or(|d| d >= f64::from(wanted)) {
        return None;
    }
    let exact = precise::evaluate(node)?;
    ToPrimitive::to_f64(&exact).filter(|w| w.is_finite() && *w != 0.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Heltallsregningen skal gi samme verdi som brøkregning, bit for bit.
    #[expect(clippy::float_cmp, reason = "nøyaktig likhet først, så toleranse")]
    #[test]
    fn exact_polynomials_agree_with_rational_arithmetic() {
        let r = |n: i64, d: i64| BigRational::new(BigInt::from(n), BigInt::from(d));
        let polynomials = [
            vec![r(1, 1), r(-2, 1), r(1, 1)],
            vec![r(-32, 1), r(0, 1), r(80, 1), r(0, 1), r(-80, 1), r(0, 1), r(40, 1)],
            vec![r(1, 3), r(-7, 11), r(0, 1), r(5, 1_000_000_007)],
            vec![r(0, 1), r(0, 1), r(-1, 7)],
        ];
        let points =
            [0.0, 1.0, -1.0, 3.0, 1.0 + 1e-9, 0.999_999, -2.5e-7, std::f64::consts::SQRT_2];
        let far = [1e-300, -1e-310, 5e-324, 1e20, -1e120, 2f64.powi(60)];
        for c in &polynomials {
            let p = Polynomial::from_coefficients(c).unwrap();
            for x in points.into_iter().chain(far) {
                let at = BigRational::from_float(x).unwrap();
                let want = c.iter().rev().fold(BigRational::zero(), |acc, c| acc * &at + c);
                let want = want.to_f64().unwrap();
                let got = p.exact_at(x);
                // Subnormale tall avrundes to ganger.
                let near = want.abs() < f64::MIN_POSITIVE && (got - want).abs() <= 1e-323;
                assert!(got == want || near, "{c:?} i {x:e}: {got:e} != {want:e}");
            }
        }
    }
}
