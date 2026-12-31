//! Tallverdier med høy presisjon for uttrykk der flyttall slukes ut (`10⁷ − √(10¹⁴ − 1)`).

use num_bigint::BigInt;
use num_rational::BigRational;
use num_traits::{One, Signed, ToPrimitive, Zero};

use crate::conic_pair;
use crate::enclosure;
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

fn is_whole(exponent: &Node) -> bool {
    exponent.as_num().is_some_and(BigRational::is_integer)
}

/// Verdien til et uttrykk av tall, `π`, `e`, summer, produkter og potenser med brøkeksponent.
/// Relativ feil er omtrent `2^-390`.
pub(crate) fn evaluate(node: &Node) -> Option<BigRational> {
    match node {
        Node::Num(r) => Some(r.clone()),
        Node::Const(Cn::Pi) => constant(PI),
        Node::Const(Cn::E) => constant(E),
        Node::Add(t) => {
            let (mut sum, mut size) = (BigRational::zero(), BigRational::zero());
            for x in t {
                let term = evaluate(x)?;
                size = size.max(term.abs());
                sum = trim(sum + term)?;
            }
            // `√2 + √3 − √(5 + 2√6)` er 0; det som står igjen, er avrundingen i røttene. Med store
            // tall kan en så liten verdi være ekte, og da står den.
            let small = |r: &BigRational| r.numer().bits().max(r.denom().bits()) <= 64;
            let exact = !node.any(&|x| matches!(x, Node::Pow(_, e) if !is_whole(e)))
                || node.any(&|x| matches!(x, Node::Num(r) if !small(r)));
            Some(settled(sum, &size, exact))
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

/// Største eksponent en brøk opphøyes i uten avrunding.
const MAX_EXPONENT: u32 = 10_000;

/// Verdien til et uttrykk av brøker, summer, produkter og heltallspotenser, helt uten avrunding.
/// `None` når det har noe annet (røtter, `π`), eller tallene blir for store.
fn rational(node: &Node) -> Option<BigRational> {
    let small = |r: BigRational| (r.numer().bits().max(r.denom().bits()) <= MAX_BITS).then_some(r);
    match node {
        Node::Num(r) => Some(r.clone()),
        Node::Add(t) => t.iter().try_fold(BigRational::zero(), |sum, x| small(sum + rational(x)?)),
        Node::Mul(f) => {
            f.iter().try_fold(BigRational::one(), |product, x| small(product * rational(x)?))
        }
        Node::Pow(b, x) => {
            let (base, x) = (rational(b)?, x.as_num()?);
            let n = x.is_integer().then(|| x.to_i32())??;
            let bits = base.numer().bits().max(base.denom().bits());
            let fits = n.unsigned_abs() <= MAX_EXPONENT
                && bits.saturating_mul(u64::from(n.unsigned_abs())) <= MAX_BITS;
            (fits && (n >= 0 || !base.is_zero())).then(|| base.pow(n))
        }
        _ => None,
    }
}

/// En verdi så liten mot leddene den er summen av, er null når leddene har røtter, `π`, `e` eller
/// funksjoner. I [`evaluate`] har de omtrent 390 biter. Regnet av brøker alene er verdien eksakt.
const ZERO_BITS: u64 = 300;
/// Det samme for koeffisientene fra [`enclosure::value`].
const COEFFICIENT_ZERO_BITS: u64 = enclosure::RELATIVE / 2;

/// `value`, eller null når den ikke kan skilles fra avrundingen i ledd av størrelsen `size`. Er
/// regningen eksakt, er den null bare når den er det: `1/10^100` er et tall (#219).
fn settled(value: BigRational, size: &BigRational, exact: bool) -> BigRational {
    settled_by(value, size, exact, ZERO_BITS)
}

fn settled_by(value: BigRational, size: &BigRational, exact: bool, bits: u64) -> BigRational {
    if exact {
        return value;
    }
    let noise = size * BigRational::new(BigInt::one(), BigInt::one() << bits);
    if value.abs() <= noise { BigRational::zero() } else { value }
}

/// Summen av `terms`, etter [`settled`] for koeffisienter.
pub(crate) fn sum_of(terms: &[BigRational], exact: bool) -> BigRational {
    let size = terms.iter().map(Signed::abs).max().unwrap_or_else(BigRational::zero);
    let sum = terms.iter().fold(BigRational::zero(), |s, t| s + t);
    settled_by(sum, &size, exact, COEFFICIENT_ZERO_BITS)
}

/// `a·x² + b·xy + c·y² + d·x + e·y + f`, i den rekkefølgen.
pub(crate) type Quadratic = [BigRational; 6];

fn int(n: i64) -> Node {
    node::num(BigRational::from_integer(n.into()))
}

/// Koeffisientene til `node` når det er et polynom av høyst andre grad i `x` og `y`, og om de er
/// eksakte: brøker når [`rational`] kan regne dem, ellers verdiene fra [`enclosure::value`]. Leses av
/// verdier i heltallspunkter og prøves i tre til.
fn quadratic(node: &Node) -> Option<(Quadratic, bool)> {
    if let Some(q) = rational_quadratic(node) {
        return Some((q, true));
    }
    let varies = |n: &Node| n.any(&|x| matches!(x, Node::Sym(_)));
    let transcendental = |n: &Node| match n {
        Node::Func(..) => varies(n),
        Node::Pow(_, exponent) => varies(exponent),
        _ => false,
    };
    if node.any(&transcendental) {
        return None;
    }
    let at = |x: i64, y: i64| node.subs("x", &int(x)).subs("y", &int(y));
    let combined = |terms: &[(i64, i64, &Node)]| {
        let part = |(p, q, n): &(i64, i64, &Node)| {
            let share = node::num(BigRational::new((*p).into(), (*q).into()));
            Node::Mul(vec![share, (*n).clone()])
        };
        Node::Add(terms.iter().map(part).collect())
    };
    let [zero, right, left, up, down, corner] =
        [(0, 0), (1, 0), (-1, 0), (0, 1), (0, -1), (1, 1)].map(|(x, y)| at(x, y));
    let nodes = [
        combined(&[(1, 2, &right), (1, 2, &left), (-1, 1, &zero)]),
        combined(&[(1, 1, &corner), (-1, 1, &right), (-1, 1, &up), (1, 1, &zero)]),
        combined(&[(1, 2, &up), (1, 2, &down), (-1, 1, &zero)]),
        combined(&[(1, 2, &right), (-1, 2, &left)]),
        combined(&[(1, 2, &up), (-1, 2, &down)]),
        zero.clone(),
    ];
    for (x, y) in [(2, 3), (-3, 5), (7, -4)] {
        let value = at(x, y);
        let monomials = [x * x, x * y, y * y, x, y, 1];
        let mut terms: Vec<_> = nodes.iter().zip(monomials).map(|(k, m)| (m, 1, k)).collect();
        terms.push((-1, 1, &value));
        if enclosure::differs_from_zero(&combined(&terms)) {
            return None;
        }
    }
    let values: Vec<BigRational> = nodes.iter().map(enclosure::value).collect::<Option<_>>()?;
    Some((values.try_into().ok()?, false))
}

fn rational_quadratic(node: &Node) -> Option<Quadratic> {
    let int = |n: i64| BigRational::from_integer(n.into());
    let at = |x: i64, y: i64| {
        rational(&node.subs("x", &node::num(int(x))).subs("y", &node::num(int(y))))
    };
    let two = int(2);
    let f = at(0, 0)?;
    let (right, left, up, down) = (at(1, 0)?, at(-1, 0)?, at(0, 1)?, at(0, -1)?);
    let a = (&right + &left) / &two - &f;
    let c = (&up + &down) / &two - &f;
    let d = (&right - &left) / &two;
    let e = (&up - &down) / &two;
    let b = at(1, 1)? - &a - &c - &d - &e - &f;
    let q = [a, b, c, d, e, f];
    for (x, y) in [(2, 3), (-3, 5), (7, -4)] {
        let monomials = [x * x, x * y, y * y, x, y, 1].map(int);
        let sum = q.iter().zip(&monomials).fold(BigRational::zero(), |s, (k, m)| s + k * m);
        if sum != at(x, y)? {
            return None;
        }
    }
    Some(q)
}

/// Punktene der to kurver av høyst andre grad møtes. Et berøringspunkt står én gang. `None` når
/// kurvene ikke er av den typen, eller har en hel linje eller kurve felles.
pub(crate) fn crossings(curves: &[Node; 2]) -> Option<Vec<(f64, f64)>> {
    let [(p, p_exact), (q, q_exact)] = [quadratic(&curves[0])?, quadratic(&curves[1])?];
    let exact = p_exact && q_exact;
    let linear = |q: &Quadratic| q[..3].iter().all(Zero::is_zero);
    let (line, curve) = match (linear(&p), linear(&q)) {
        (true, _) => (p, q),
        (_, true) => (q, p),
        // Differansen mellom likningene er en linje når andregradsleddene er proporsjonale.
        _ => {
            let pivot = p[..3].iter().position(|v| !v.is_zero())?;
            let factor = &q[pivot] / &p[pivot];
            let rest: Quadratic = std::array::from_fn(|i| {
                sum_of(&[q[i].clone(), -(&p[i] * &factor)], exact)
            });
            if !linear(&rest) {
                return conic_pair::meetings(&p, &q, exact);
            }
            (rest, p)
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
    let sum = |terms: &[BigRational]| sum_of(terms, exact);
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

/// Er de to likningene samme kurve av høyst andre grad? `None` når ikke begge har rasjonale
/// koeffisienter, så det ikke er avgjort eksakt.
pub(crate) fn same_curve(curves: &[Node; 2]) -> Option<bool> {
    let (p, q) = (rational_quadratic(&curves[0])?, rational_quadratic(&curves[1])?);
    let pivot = p.iter().position(|v| !v.is_zero())?;
    Some(!q[pivot].is_zero() && (0..6).all(|i| &p[i] * &q[pivot] == &q[i] * &p[pivot]))
}
