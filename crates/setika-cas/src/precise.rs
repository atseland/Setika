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

/// En verdi så liten mot leddene den er summen av, er null når leddene har røtter, `π` eller `e`,
/// som har omtrent 390 biter. Regnet av brøker alene er verdien eksakt.
const ZERO_BITS: u64 = 300;

/// `value`, eller null når den ikke kan skilles fra avrundingen i ledd av størrelsen `size`. Er
/// regningen eksakt, er den null bare når den er det: `1/10^100` er et tall (#219).
fn settled(value: BigRational, size: &BigRational, exact: bool) -> BigRational {
    if exact {
        return value;
    }
    let noise = size * BigRational::new(BigInt::one(), BigInt::one() << ZERO_BITS);
    if value.abs() <= noise { BigRational::zero() } else { value }
}

/// `a·x² + b·xy + c·y² + d·x + e·y + f`, i den rekkefølgen.
type Quadratic = [BigRational; 6];

/// Koeffisientene til `node` når det er et polynom av høyst andre grad i `x` og `y` med
/// koeffisienter [`rational`] kan regne, og da eksakt, ellers [`evaluate`]. Leses av verdier i
/// heltallspunkter og prøves i tre til. Også om koeffisientene er eksakte.
fn quadratic(node: &Node) -> Option<(Quadratic, bool)> {
    match quadratic_by(node, rational, true) {
        Some(q) => Some((q, true)),
        None => Some((quadratic_by(node, evaluate, false)?, false)),
    }
}

fn quadratic_by(
    node: &Node,
    value: impl Fn(&Node) -> Option<BigRational>,
    exact: bool,
) -> Option<Quadratic> {
    let int = |n: i64| BigRational::from_integer(n.into());
    let at =
        |x: i64, y: i64| value(&node.subs("x", &node::num(int(x))).subs("y", &node::num(int(y))));
    let two = int(2);
    let f = at(0, 0)?;
    let (right, left, up, down) = (at(1, 0)?, at(-1, 0)?, at(0, 1)?, at(0, -1)?);
    let a = (&right + &left) / &two - &f;
    let c = (&up + &down) / &two - &f;
    let d = (&right - &left) / &two;
    let e = (&up - &down) / &two;
    let b = at(1, 1)? - &a - &c - &d - &e - &f;
    let size = [&right, &left, &up, &down, &f].into_iter().map(Signed::abs).max()?;
    let q = [a, b, c, d, e, f].map(|v| settled(v, &size, exact));
    for (x, y) in [(2, 3), (-3, 5), (7, -4)] {
        let monomials = [x * x, x * y, y * y, x, y, 1].map(int);
        let terms: Vec<BigRational> = q.iter().zip(&monomials).map(|(k, m)| k * m).collect();
        let size = terms.iter().map(Signed::abs).max()?.max(size.clone());
        let sum = terms.into_iter().fold(BigRational::zero(), |s, t| s + t);
        if !settled(sum - at(x, y)?, &size, exact).is_zero() {
            return None;
        }
    }
    Some(q)
}

/// Punktene der en linje møter en kurve av høyst andre grad, eller der to kurver med samme
/// andregradsledd (to sirkler) møtes. Et berøringspunkt står én gang. `None` når kurvene ikke er
/// av den typen, eller faller sammen.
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
                let term = &p[i] * &factor;
                let size = term.abs().max(q[i].abs());
                settled(&q[i] - term, &size, exact)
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
        settled(terms.iter().fold(BigRational::zero(), |s, t| s + t), &size, exact)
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

/// Koeffisientene fra [`quadratic`] i flyttall.
pub(crate) fn coefficients(node: &Node) -> Option<[f64; 6]> {
    let mut out = [0.0; 6];
    for (into, v) in out.iter_mut().zip(quadratic(node)?.0) {
        *into = v.to_f64().filter(|v| v.is_finite())?;
    }
    Some(out)
}

/// Er de to likningene samme kurve av høyst andre grad? `None` når ikke begge har rasjonale
/// koeffisienter, så det ikke er avgjort eksakt.
pub(crate) fn same_curve(curves: &[Node; 2]) -> Option<bool> {
    let [p, q] = [&curves[0], &curves[1]].map(|c| quadratic_by(c, rational, true));
    let (p, q) = (p?, q?);
    let pivot = p.iter().position(|v| !v.is_zero())?;
    Some(!q[pivot].is_zero() && (0..6).all(|i| &p[i] * &q[pivot] == &q[i] * &p[pivot]))
}

/// Hvor mange ganger en ellipse møter et annet kjeglesnitt, så langt diskriminanten til
/// kjeglesnittbuntet sier det.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Meetings {
    /// Nøyaktig to punkter.
    Two,
    /// Ingen eller fire.
    NoneOrFour,
    /// Kurvene berører hverandre.
    Touching,
}

/// Fortegnet til diskriminanten til `det(λP + Q)`, regnet i brøker. Tredjegradslikningen har én
/// reell rot når to av de fire møtepunktene er reelle, tre når ingen eller alle er det, og en
/// dobbel rot når to av dem faller sammen. `None` når koeffisientene ikke er rasjonale, ingen av
/// kurvene er en ellipse (da kan møtepunkter ligge i det uendelige) eller en av dem er utartet.
pub(crate) fn meetings(curves: &[Node; 2]) -> Option<Meetings> {
    let [p, q] = [&curves[0], &curves[1]].map(|c| quadratic_by(c, rational, true));
    let (p, q) = (p?, q?);
    let n = |v: i64| BigRational::from_integer(v.into());
    let ellipse = |[a, b, c, ..]: &Quadratic| (n(4) * a * c - b * b).is_positive();
    if !ellipse(&p) && !ellipse(&q) {
        return None;
    }
    // Den symmetriske matrisen ganget med 2, og dens adjungerte.
    let matrix = |[a, b, c, d, e, f]: &Quadratic| {
        let two = |v: &BigRational| v * n(2);
        [
            [two(a), b.clone(), d.clone()],
            [b.clone(), two(c), e.clone()],
            [d.clone(), e.clone(), two(f)],
        ]
    };
    let adjugate = |m: &[[BigRational; 3]; 3]| -> [[BigRational; 3]; 3] {
        std::array::from_fn(|i| {
            std::array::from_fn(|j| {
                let at = |r: usize, c: usize| &m[(j + r) % 3][(i + c) % 3];
                at(1, 1) * at(2, 2) - at(1, 2) * at(2, 1)
            })
        })
    };
    let trace = |a: &[[BigRational; 3]; 3], b: &[[BigRational; 3]; 3]| {
        let cells = (0..3).flat_map(|i| (0..3).map(move |j| (i, j)));
        cells.fold(BigRational::zero(), |s, (i, j)| s + &a[i][j] * &b[j][i])
    };
    let (mp, mq) = (matrix(&p), matrix(&q));
    let (ap, aq) = (adjugate(&mp), adjugate(&mq));
    // `det(λP + Q) = a·λ³ + b·λ² + c·λ + d`.
    let (a, b) = (trace(&mp, &ap) / n(3), trace(&ap, &mq));
    let (c, d) = (trace(&mp, &aq), trace(&mq, &aq) / n(3));
    if a.is_zero() || d.is_zero() {
        return None;
    }
    let discriminant = &b * &b * &c * &c - n(4) * &a * &c * &c * &c - n(4) * &b * &b * &b * &d
        + n(18) * &a * &b * &c * &d
        - n(27) * &a * &a * &d * &d;
    Some(match discriminant {
        v if v.is_zero() => Meetings::Touching,
        v if v.is_negative() => Meetings::Two,
        _ => Meetings::NoneOrFour,
    })
}
