//! Tallverdier med høy presisjon for uttrykk der flyttall slukes ut (`10⁷ − √(10¹⁴ − 1)`).

use num_bigint::BigInt;
use num_rational::BigRational;
use num_traits::{One, Signed, ToPrimitive, Zero};

use crate::node::{self, Cn, Node};

/// Antall biter bak komma i mellomresultatene.
const BITS: u64 = 400;
const MAX_BITS: u64 = 20_000;

const PI: &str =
    "314159265358979323846264338327950288419716939937510582097494459230781640628620899";
const E: &str = "271828182845904523536028747135266249775724709369995957496696762772407663035354759";

fn constant(digits: &str) -> Option<BigRational> {
    let n: BigInt = digits.parse().ok()?;
    Some(BigRational::new(n, num_traits::pow(BigInt::from(10), digits.len() - 1)))
}

/// Avrund til `BITS` signifikante biter, så brøkene ikke vokser uten grense.
fn trim(r: BigRational) -> Option<BigRational> {
    let (n, d) = (r.numer().bits(), r.denom().bits());
    if n.max(d) > MAX_BITS {
        return None;
    }
    let spare = n.min(d).saturating_sub(BITS);
    if spare == 0 {
        return Some(r);
    }
    let denom: BigInt = r.denom() >> spare;
    if denom.is_zero() {
        return Some(r);
    }
    Some(BigRational::new(r.numer() >> spare, denom))
}

fn root(b: &BigRational, q: u32) -> Option<BigRational> {
    if b.is_zero() {
        return Some(BigRational::zero());
    }
    if b.is_negative() {
        return if q % 2 == 1 { root(&-b, q).map(|r| -r) } else { None };
    }
    // Skaler slik at heltallsroten får BITS signifikante biter.
    let magnitude = b.numer().bits() as i64 - b.denom().bits() as i64;
    let shift = (BITS as i64 - magnitude / i64::from(q)).max(0) as u64;
    if shift.saturating_mul(u64::from(q)) > MAX_BITS {
        return None;
    }
    let scaled: BigInt = (b.numer() << (shift * u64::from(q))) / b.denom();
    Some(BigRational::new(scaled.nth_root(q), BigInt::one() << shift))
}

/// Verdien til et uttrykk av tall, `π`, `e`, summer, produkter og potenser med brøkeksponent.
/// Relativ feil er omtrent `2^-390`.
pub(crate) fn evaluate(node: &Node) -> Option<BigRational> {
    match node {
        Node::Num(r) => Some(r.clone()),
        Node::Const(Cn::Pi) => constant(PI),
        Node::Const(Cn::E) => constant(E),
        Node::Add(t) => {
            let mut sum = BigRational::zero();
            for x in t {
                sum = trim(sum + evaluate(x)?)?;
            }
            Some(sum)
        }
        Node::Mul(f) => {
            let mut product = BigRational::one();
            for x in f {
                product = trim(product * evaluate(x)?)?;
            }
            Some(product)
        }
        Node::Pow(b, x) => {
            let x = x.as_num()?;
            let mut base = evaluate(b)?;
            let q = x.denom().to_u32().filter(|q| *q <= 12)?;
            if q > 1 {
                base = root(&base, q)?;
            }
            let p = x.numer().to_i64()?;
            if base.is_zero() {
                return (p > 0).then(BigRational::zero);
            }
            // Kvadrering med avrunding etter hvert steg: `(1 + 10^-12)^(10^12)` tar 40 steg.
            // Den relative feilen dobles per steg, og 64 steg er langt unna de 390 bitene.
            let mut left = p.unsigned_abs();
            let mut square = base;
            let mut power = BigRational::one();
            while left > 0 {
                if left & 1 == 1 {
                    power = trim(power * &square)?;
                }
                left >>= 1;
                if left > 0 {
                    square = trim(&square * &square)?;
                }
            }
            trim(if p < 0 { power.recip() } else { power })
        }
        _ => None,
    }
}

/// En verdi så liten mot leddene den er summen av, er null: brøker med færre enn nitti sifre er
/// regnet eksakt, og røtter, `π` og `e` har omtrent 390 biter.
const ZERO_BITS: u64 = 300;

/// `value`, eller null når den ikke kan skilles fra avrundingen i ledd av størrelsen `size`.
fn settled(value: BigRational, size: &BigRational) -> BigRational {
    let noise = size * BigRational::new(BigInt::one(), BigInt::one() << ZERO_BITS);
    if value.abs() <= noise { BigRational::zero() } else { value }
}

/// `a·x² + b·xy + c·y² + d·x + e·y + f`, i den rekkefølgen.
type Quadratic = [BigRational; 6];

/// Koeffisientene til `node` når det er et polynom av høyst andre grad i `x` og `y` med
/// koeffisienter [`evaluate`] kan regne. Leses av verdier i heltallspunkter og prøves i tre til.
fn quadratic(node: &Node) -> Option<Quadratic> {
    let int = |n: i64| BigRational::from_integer(n.into());
    let at = |x: i64, y: i64| {
        evaluate(&node.subs("x", &node::num(int(x))).subs("y", &node::num(int(y))))
    };
    let two = int(2);
    let f = at(0, 0)?;
    let (right, left, up, down) = (at(1, 0)?, at(-1, 0)?, at(0, 1)?, at(0, -1)?);
    let a = (&right + &left) / &two - &f;
    let c = (&up + &down) / &two - &f;
    let d = (&right - &left) / &two;
    let e = (&up - &down) / &two;
    let b = at(1, 1)? - &a - &c - &d - &e - &f;
    let size = [&right, &left, &up, &down, &f].into_iter().map(Signed::abs).max()?;
    let q = [a, b, c, d, e, f].map(|v| settled(v, &size));
    for (x, y) in [(2, 3), (-3, 5), (7, -4)] {
        let monomials = [x * x, x * y, y * y, x, y, 1].map(int);
        let terms: Vec<BigRational> = q.iter().zip(&monomials).map(|(k, m)| k * m).collect();
        let size = terms.iter().map(Signed::abs).max()?.max(size.clone());
        let sum = terms.into_iter().fold(BigRational::zero(), |s, t| s + t);
        if !settled(sum - at(x, y)?, &size).is_zero() {
            return None;
        }
    }
    Some(q)
}

/// Punktene der en linje møter en kurve av høyst andre grad, eller der to kurver med samme
/// andregradsledd (to sirkler) møtes. Et berøringspunkt står én gang. `None` når kurvene ikke er
/// av den typen, eller faller sammen.
pub(crate) fn crossings(curves: &[Node; 2]) -> Option<Vec<(f64, f64)>> {
    let [p, q] = [quadratic(&curves[0])?, quadratic(&curves[1])?];
    let linear = |q: &Quadratic| q[..3].iter().all(Zero::is_zero);
    let (line, curve) = match (linear(&p), linear(&q)) {
        (true, _) => (p, q),
        (_, true) => (q, p),
        // Differansen mellom likningene er en linje når andregradsleddene er proporsjonale.
        _ => {
            let pivot = p[..3].iter().position(|v| !v.is_zero())?;
            let factor = &q[pivot] / &p[pivot];
            let rest: Quadratic = std::array::from_fn(|i| {
                let term = &p[i] * &factor;
                let size = term.abs().max(q[i].abs());
                settled(&q[i] - term, &size)
            });
            (linear(&rest).then_some(rest)?, p)
        }
    };
    let [_, _, _, a, b, c] = line;
    let norm = &a * &a + &b * &b;
    if norm.is_zero() {
        // `0 = c`: aldri oppfylt, eller alltid.
        return (!c.is_zero()).then(Vec::new);
    }
    // Linjen som `(px, py) + t·(ux, uy)`, og kurven langs den som `α·t² + β·t + γ`.
    let (px, py) = (-(&a * &c) / &norm, -(&b * &c) / &norm);
    let (ux, uy) = (-b, a);
    let sum = |terms: &[BigRational]| {
        let size = terms.iter().map(Signed::abs).max().unwrap_or_else(BigRational::zero);
        settled(terms.iter().fold(BigRational::zero(), |s, t| s + t), &size)
    };
    let two = BigRational::from_integer(2.into());
    let [qa, qb, qc, qd, qe, qf] = &curve;
    let alpha = sum(&[qa * &ux * &ux, qb * &ux * &uy, qc * &uy * &uy]);
    let beta = sum(&[
        qa * &two * &px * &ux,
        qb * &px * &uy,
        qb * &py * &ux,
        qc * &two * &py * &uy,
        qd * &ux,
        qe * &uy,
    ]);
    let gamma =
        sum(&[qa * &px * &px, qb * &px * &py, qc * &py * &py, qd * &px, qe * &py, qf.clone()]);
    let steps = if alpha.is_zero() {
        if beta.is_zero() {
            return (!gamma.is_zero()).then(Vec::new);
        }
        vec![-gamma / beta]
    } else {
        let four = &two * &two;
        let disc = sum(&[&beta * &beta, -(four * &alpha * &gamma)]);
        if disc.is_negative() {
            return Some(Vec::new());
        }
        if disc.is_zero() {
            vec![-beta / (two * alpha)]
        } else {
            // Den stabile formelen: `β` og roten har samme fortegn i summen.
            let width = root(&disc, 2)?;
            let k = -(if beta.is_negative() { &beta - &width } else { &beta + &width }) / &two;
            vec![&k / &alpha, gamma / k]
        }
    };
    steps
        .into_iter()
        .map(|t| Some(((&px + &t * &ux).to_f64()?, (&py + &t * &uy).to_f64()?)))
        .collect()
}
