//! Møtepunktene til to kjeglesnitt, avgjort eksakt: resultanten er et fjerdegradspolynom, og Sturms
//! setning skiller en berøring fra to tette punkter og fra kurver som går klar (#219, #225).

use num_bigint::BigInt;
use num_integer::Integer;
use num_traits::{One, Signed, ToPrimitive, Zero};

use crate::precise::Quadratic;

/// Hva regningen med hele tall er verdt. Er tallene avrundet, er en sum som forsvinner i leddene
/// sine, null.
#[derive(Clone, Copy)]
enum Digits {
    Exact,
    /// Koeffisientene er avrundet til [`ROUNDED_BITS`].
    Rounded,
}

/// Biter i koeffisientene når de er avrundet.
const ROUNDED_BITS: u64 = 1_000;
/// En sum så mye mindre enn leddene er null når tallene er avrundet.
const ZERO_BITS: u64 = 500;
/// Eksakte koeffisienter med flere biter avrundes.
const MAX_BITS: u64 = 3_000;
/// Nøyaktigheten på en rot, i biter av tallinjen røttene ligger på.
const ROOT_BITS: u64 = 250;
/// En koordinat så mye mindre enn leddene den er summen av, er null.
const COORDINATE_BITS: u64 = 150;

fn sum(terms: &[BigInt], digits: Digits) -> BigInt {
    let sum: BigInt = terms.iter().sum();
    let largest = terms.iter().map(|t| t.bits()).max().unwrap_or(0);
    let gone = matches!(digits, Digits::Rounded) && sum.bits() + ZERO_BITS < largest;
    if gone { BigInt::zero() } else { sum }
}

/// Et tall `n/2^s`.
#[derive(Clone)]
struct Dyadic {
    n: BigInt,
    s: u64,
}

/// Koeffisientene til et polynom i én variabel, laveste grad først. Den siste er ikke null.
#[derive(Clone)]
struct Poly(Vec<BigInt>);

impl Poly {
    fn new(mut c: Vec<BigInt>) -> Self {
        while c.last().is_some_and(Zero::is_zero) {
            c.pop();
        }
        Poly(c)
    }

    /// Leddene i verdien ganget med `2^(s·grad)`.
    fn terms_at(&self, x: &Dyadic) -> Vec<BigInt> {
        let mut power = BigInt::one();
        let mut terms = Vec::with_capacity(self.0.len());
        for (i, c) in self.0.iter().enumerate() {
            terms.push((c * &power) << (x.s * (self.0.len() - 1 - i) as u64));
            power *= &x.n;
        }
        terms
    }

    fn at(&self, x: &Dyadic) -> BigInt {
        self.terms_at(x).iter().sum()
    }

    fn derivative(&self) -> Self {
        Poly::new(self.0.iter().enumerate().skip(1).map(|(i, c)| c * i).collect())
    }

    /// Delt på en positiv faktor, så tallene er korte.
    fn short(self, digits: Digits) -> Self {
        let longest = self.0.iter().map(BigInt::bits).max().unwrap_or(0);
        match digits {
            Digits::Exact => {
                let content = self.0.iter().fold(BigInt::zero(), |g, c| g.gcd(c));
                if content.is_zero() || content.is_one() {
                    return self;
                }
                Poly(self.0.into_iter().map(|c| c / &content).collect())
            }
            Digits::Rounded => {
                let spare = longest.saturating_sub(ROUNDED_BITS);
                Poly(self.0.into_iter().map(|c| c >> spare).collect())
            }
        }
    }

    /// Kvotienten og resten, begge ganget med samme positive faktor.
    fn divided(&self, by: &Poly, digits: Digits) -> Option<(Poly, Poly)> {
        let top = by.0.last()?;
        let (size, sign) = (top.abs(), top.signum());
        let mut rest = self.0.clone();
        let mut quotient: Vec<BigInt> = Vec::new();
        while rest.len() >= by.0.len() {
            let factor = rest.pop()? * &sign;
            let shift = rest.len() + 1 - by.0.len();
            for (i, c) in rest.iter_mut().enumerate() {
                *c = match i.checked_sub(shift) {
                    Some(j) => sum(&[&*c * &size, -(&by.0[j] * &factor)], digits),
                    None => &*c * &size,
                };
            }
            for q in &mut quotient {
                *q *= &size;
            }
            quotient.push(factor);
        }
        quotient.reverse();
        Some((Poly::new(quotient), Poly::new(rest)))
    }

    /// Sturmkjeden: polynomet, den deriverte og restene med snudd fortegn. Den siste er største
    /// felles faktor av de to første.
    fn chain(&self, digits: Digits) -> Option<Vec<Poly>> {
        let mut chain = vec![self.clone().short(digits), self.derivative().short(digits)];
        while let [.., a, b] = chain.as_slice() {
            if b.0.is_empty() {
                chain.pop();
                break;
            }
            let rest = a.divided(b, digits)?.1;
            chain.push(Poly(rest.0.into_iter().map(|c| -c).collect()).short(digits));
        }
        Some(chain)
    }

    /// De reelle røttene, stigende og hver én gang.
    fn roots(&self, digits: Digits) -> Option<Vec<Dyadic>> {
        if self.0.len() < 2 {
            return Some(Vec::new());
        }
        // Uten gjentatte faktorer skifter polynomet fortegn i hver rot.
        let simple = self.divided(self.chain(digits)?.last()?, digits)?.0.short(digits);
        // Alle røttene ligger mellom `-2^m` og `2^m` (Cauchy), så med `u = 2^m·t` ligger `t` mellom
        // -1 og 1.
        let top = simple.0.last()?.bits();
        let m = simple.0.iter().map(BigInt::bits).max()?.saturating_sub(top) + 2;
        let inner = Poly((0u64..).zip(&simple.0).map(|(i, c)| c << (m * i)).collect());
        let chain = inner.chain(digits)?;
        let changes = |x: &Dyadic| {
            let values = chain.iter().map(|p| p.at(x)).filter(|v| !v.is_zero());
            let signs: Vec<bool> = values.map(|v| v.is_positive()).collect();
            signs.windows(2).filter(|w| w[0] != w[1]).count()
        };
        // Et intervall `(n/2^s, (n + 1)/2^s]` og fortegnsskiftene i endene.
        let ends = [-1, 0, 1].map(|n: i64| changes(&Dyadic { n: n.into(), s: 0 }));
        let mut pending = vec![
            (BigInt::zero(), 0, ends[1], ends[2]),
            (BigInt::from(-1), 0, ends[0], ends[1]),
        ];
        let mut roots = Vec::new();
        while let Some((n, s, before, after)) = pending.pop() {
            match before.checked_sub(after)? {
                0 => {}
                1 => roots.push(refined(&inner, n, s)),
                // Røttene kan ikke skilles.
                _ if s >= ROOT_BITS => return None,
                _ => {
                    let middle = Dyadic { n: &n * 2 + 1, s: s + 1 };
                    let between = changes(&middle);
                    pending.push((middle.n, s + 1, between, after));
                    pending.push((n * 2, s + 1, before, between));
                }
            }
        }
        Some(roots.into_iter().map(|t| Dyadic { n: t.n << m, s: t.s }).collect())
    }
}

/// Den ene roten i `(n/2^s, (n + 1)/2^s]`.
fn refined(p: &Poly, mut n: BigInt, mut s: u64) -> Dyadic {
    let end = Dyadic { n: &n + 1, s };
    let above = p.at(&end);
    if above.is_zero() {
        return end;
    }
    while s < ROOT_BITS {
        let middle = Dyadic { n: &n * 2 + 1, s: s + 1 };
        let value = p.at(&middle);
        if value.is_zero() {
            return middle;
        }
        n = if value.is_positive() == above.is_positive() { n * 2 } else { middle.n };
        s += 1;
    }
    Dyadic { n: n * 2 + 1, s: s + 1 }
}

/// `n/d` som flyttall, og 0 når den er forsvinnende liten mot `size/d`.
fn quotient(n: &BigInt, size: &BigInt, d: &BigInt) -> Option<f64> {
    if n.bits() + COORDINATE_BITS < size.bits() || n.is_zero() {
        return Some(0.0);
    }
    // 80 biter, så avrundingen i roten ikke når de sifrene flyttallet har.
    let shift = 80 + d.bits() as i64 - n.bits() as i64;
    let (n, d) = if shift >= 0 { (n << shift, d.clone()) } else { (n.clone(), d << -shift) };
    let doubled: BigInt = n * 2 + &d;
    let v = doubled.div_floor(&(d * 2)).to_f64()?;
    // To steg, så en liten potens ikke blir 0 før produktet er regnet ut.
    let half = i32::try_from(shift / 2).ok()?;
    let rest = i32::try_from(shift).ok()? - half;
    Some(v * 2f64.powi(-half) * 2f64.powi(-rest)).filter(|v| v.is_finite())
}

/// Koeffisientene som hele tall, og om de er eksakte.
fn whole(q: &Quadratic, exact: bool) -> ([BigInt; 6], bool) {
    let common = q.iter().fold(BigInt::one(), |l, v| l.lcm(v.denom()));
    let all = q.each_ref().map(|v| v.numer() * (&common / v.denom()));
    let longest = all.iter().map(BigInt::bits).max().unwrap_or(0);
    if exact && longest <= MAX_BITS {
        return (all, true);
    }
    let spare = longest.saturating_sub(ROUNDED_BITS);
    (all.map(|v| v >> spare), false)
}

/// Punktene der `p` og `q` møtes. `None` når de har en faktor felles.
///
/// Med `x = u + n·w` og `y = d·w` er hver av dem et andregradspolynom i `w` med koeffisienter i `u`,
/// og de har en felles løsning der resultanten er null. `n/d` velges så ingen to møtepunkter har
/// samme `u`.
pub(crate) fn meetings(p: &Quadratic, q: &Quadratic, exact: bool) -> Option<Vec<(f64, f64)>> {
    let ((p, p_exact), (q, q_exact)) = (whole(p, exact), whole(q, exact));
    let digits = if p_exact && q_exact { Digits::Exact } else { Digits::Rounded };
    let slopes = [(1, 3), (-2, 7), (5, 11), (-8, 13), (12, 17), (-15, 19), (21, 23)];
    slopes.into_iter().find_map(|slope| sheared(&p, &q, slope, digits))
}

fn sheared(
    p: &[BigInt; 6],
    q: &[BigInt; 6],
    (n, m): (i64, i64),
    digits: Digits,
) -> Option<Vec<(f64, f64)>> {
    // Koeffisientene til 1, `w` og `w²`.
    let in_w = |[a, b, c, d, e, f]: &[BigInt; 6]| {
        [
            Poly::new(vec![f.clone(), d.clone(), a.clone()]),
            Poly::new(vec![sum(&[d * n, e * m], digits), sum(&[a * (2 * n), b * m], digits)]),
            Poly::new(vec![sum(&[a * (n * n), b * (n * m), c * (m * m)], digits)]),
        ]
    };
    // `a·d − b·c`
    let minor = |a: &Poly, b: &Poly, c: &Poly, d: &Poly| {
        let mut terms = vec![Vec::new(); a.0.len().max(b.0.len()) + c.0.len().max(d.0.len())];
        for (first, second, sign) in [(a, d, 1), (b, c, -1)] {
            for (i, x) in first.0.iter().enumerate() {
                for (j, y) in second.0.iter().enumerate() {
                    terms[i + j].push(x * y * sign);
                }
            }
        }
        Poly::new(terms.iter().map(|t| sum(t, digits)).collect())
    };
    let ([p0, p1, p2], [q0, q1, q2]) = (in_w(p), in_w(q));
    if p2.0.is_empty() || q2.0.is_empty() {
        return None;
    }
    let (m01, m02, m12) =
        (minor(&p2, &p1, &q2, &q1), minor(&p2, &p0, &q2, &q0), minor(&p1, &p0, &q1, &q0));
    let resultant = minor(&m02, &m01, &m12, &m02);
    if resultant.0.is_empty() || m01.0.is_empty() {
        return None;
    }
    // Er begge null i samme `u`, har to møtepunkter den.
    if let [c, slope] = m01.0.as_slice() {
        let powers = [slope * slope, -(c * slope), c * c];
        let terms: Vec<BigInt> = m02.0.iter().zip(&powers).map(|(k, v)| k * v).collect();
        if sum(&terms, digits).is_zero() {
            return None;
        }
    }
    resultant
        .roots(digits)?
        .into_iter()
        .map(|u| {
            // `w = -t/b`, begge skalert med `2^(s·grad)`.
            let (terms, below) = (m02.terms_at(&u), m01.at(&u));
            let (t, b) = (
                terms.iter().sum::<BigInt>() << (u.s * (m01.0.len() - 1) as u64),
                below << (u.s * m02.0.len().saturating_sub(1) as u64),
            );
            let size = terms.iter().map(Signed::abs).sum::<BigInt>()
                << (u.s * (m01.0.len() - 1) as u64);
            let (t, b) = if b.is_negative() { (t, -b) } else { (-t, b) };
            // `x = u + n·w` med felles nevner `2^s·b`.
            let (own, shift) = (&u.n * &b, (&t * n) << u.s);
            let reach = own.abs() + ((&size * n.abs()) << u.s);
            let x = quotient(&(own + shift), &reach, &(&b << u.s))?;
            Some((x, quotient(&(t * m), &(size * m), &b)?))
        })
        .collect()
}
