//! Uendelige summer av rasjonale ledd, `Σ P(n)/Q(n)` der `Q` faller i førstegradsfaktorer over de
//! rasjonale tallene (og `(-1)^n·P(n)/Q(n)` med hele forskyvninger). Leddene spaltes i delbrøker
//! `A/(n + s)^k`; de med `k = 1` teleskoperer (summen av `A` må være null), og de med `k ≥ 2` gir
//! `ζ(k)`, som har lukket form for partall (`ζ(2) = π²/6`, `ζ(4) = π⁴/90`). `ζ` av oddetall har
//! ingen kjent lukket form, så en slik rekke gir ikke svar med mindre leddene opphever hverandre.
//! Med en bokstav som øvre grense gis summen når den teleskoperer til en brøk i grensen.

use std::collections::BTreeMap;

use num_bigint::BigInt;
use num_rational::BigRational;
use num_traits::{One, ToPrimitive, Zero};
use skolecas_expr::msg;

use crate::error::{CasError, Result, unsupported};
use crate::node::{self, Node};
use crate::partial;
use crate::simplify::simplify;
use crate::upoly::UPoly;

/// Høyeste avstand mellom nedre grense og et nullpunkt i nevneren som regnes ut ledd for ledd.
const MAX_SHIFT: i64 = 200;

/// Høyeste antall ledd som summeres eksakt for å komme fram til nedre grense. Lenger ute gis ingen
/// lukket form i stedet for en regning uten budsjett.
const MAX_TERMS: i64 = 300;

fn rat(a: i64, b: i64) -> BigRational {
    BigRational::new(a.into(), b.into())
}

/// `Σ_{j=1}^{m} j^(-k)`.
fn harmonic(m: i64, k: u32) -> BigRational {
    (1..=m).map(|j| BigRational::new(BigInt::one(), BigInt::from(j).pow(k))).sum()
}

/// `(−1)^e`.
fn parity(e: i64) -> i64 {
    if e % 2 == 0 { 1 } else { -1 }
}

/// Bernoullitallene `B_0..=B_n` (med `B_1 = −1/2`).
fn bernoulli(n: usize) -> Vec<BigRational> {
    let mut b: Vec<BigRational> = vec![BigRational::one()];
    for m in 1..=n {
        let mut acc = BigRational::zero();
        let mut binomial = BigInt::one();
        for (j, bj) in b.iter().enumerate() {
            acc += BigRational::from_integer(binomial.clone()) * bj;
            binomial = binomial * BigInt::from(m + 1 - j) / BigInt::from(j + 1);
        }
        b.push(-acc / BigRational::from_integer(BigInt::from(m + 1)));
    }
    b
}

/// `ζ(k)` for partall `k` som en rasjonal faktor ganger `π^k`.
fn even_zeta(k: u32) -> BigRational {
    let b = bernoulli(k as usize);
    let m = i64::from(k / 2);
    let factorial: BigInt = (1..=i64::from(k)).map(BigInt::from).product();
    let power = BigRational::from_integer(BigInt::from(2).pow(k));
    let sign = BigRational::from_integer(BigInt::from(parity(m + 1)));
    sign * &b[k as usize] * power / BigRational::from_integer(BigInt::from(2) * factorial)
}

/// En delbrøk `a/(n + s)^k`.
struct Part {
    a: BigRational,
    s: BigRational,
    k: u32,
}

/// `(−1)^(n+c)`-faktoren, delbrøkene og om leddet har en polynomdel.
type Split = (Option<i64>, Vec<Part>, bool);

/// Leddet splittet i `(−1)^(n+c)` (`c` er `Some` når faktoren er med) og delbrøker. `None` når
/// leddet ikke er rasjonalt, har faktorer av høyere grad, eller faller utenfor.
fn parts(term: &Node, var: &str) -> Result<Option<Split>> {
    let x = node::sym(var);
    // Faktoren (-1)^(n + c).
    let mut alternating = None;
    let factors = match term {
        Node::Mul(f) => f.clone(),
        other => vec![other.clone()],
    };
    let mut rest = Vec::new();
    for f in factors {
        if let Node::Pow(b, e) = &f
            && b.as_num().is_some_and(|r| *r == -BigRational::one())
            && e.depends_on(var)
        {
            let offset = simplify(&node::sub((**e).clone(), x.clone()))?;
            let Some(c) =
                offset.as_num().filter(|r| r.is_integer()).and_then(|r| r.numer().to_i64())
            else {
                return Ok(None);
            };
            if alternating.is_some() {
                return Ok(None);
            }
            alternating = Some(c);
            continue;
        }
        rest.push(f);
    }
    let rest = node::mul(rest);
    let Some((n, d)) = UPoly::fraction_of(&rest, &x)? else { return Ok(None) };
    if d.is_zero() || d.degree() == 0 || d.degree() > 30 || n.degree() > 60 {
        return Ok(None);
    }
    let common = n.gcd(&d);
    let (Some(n), Some(d)) = (n.exact_div(&common), d.exact_div(&common)) else { return Ok(None) };
    let (whole, remainder) = n.divrem(&d);
    let (_, factors) = d.factor();
    if factors.iter().any(|(f, _)| f.degree() != 1) {
        return Ok(None);
    }
    let numerators = partial::split(&remainder, &d, &factors)?;
    let mut out = Vec::new();
    let mut numerators = numerators.into_iter();
    for (f, m) in &factors {
        let (alpha, beta) = (f.coeff(1), f.coeff(0));
        for k in 1..=*m {
            let Some(c) = numerators.next() else { return Ok(None) };
            if c.is_zero() {
                continue;
            }
            let scale = (0..k).fold(BigRational::one(), |acc, _| acc * &alpha);
            out.push(Part { a: c.coeff(0) / scale, s: &beta / &alpha, k });
        }
    }
    Ok(Some((alternating, out, !whole.is_zero())))
}

/// En sum av (`rational`, `ζ(k)`-koeffisienter, `ln 2`-koeffisient).
#[derive(Default)]
struct Total {
    rational: BigRational,
    zeta: BTreeMap<u32, BigRational>,
    ln2: BigRational,
}

impl Total {
    fn zeta(&mut self, k: u32, c: BigRational) {
        *self.zeta.entry(k).or_default() += c;
    }

    fn node(self) -> Option<Node> {
        let mut terms = vec![node::num(self.rational)];
        for (k, c) in self.zeta {
            if c.is_zero() {
                continue;
            }
            if k % 2 == 1 {
                return None;
            }
            terms.push(node::mul(vec![
                node::num(c * even_zeta(k)),
                node::pow(node::pi(), node::n(i64::from(k))),
            ]));
        }
        if !self.ln2.is_zero() {
            terms.push(node::mul(vec![node::num(self.ln2), node::ln(node::n(2))]));
        }
        simplify(&node::add(terms)).ok()
    }
}

/// `Σ_{n=from}^{∞} term`. `Ok(None)` når formen ikke passer, `Err` når rekken divergerer eller
/// et ledd er udefinert.
pub(crate) fn infinite(term: &Node, var: &str, from: i64) -> Result<Option<Node>> {
    let Some((alternating, parts, polynomial)) = parts(term, var)? else { return Ok(None) };
    if polynomial {
        return unsupported(msg!("cas.seriesDiverges"));
    }
    let mut total = Total::default();
    // Summen av `A` for `k = 1`: den må være null for at rekken skal konvergere (uten `(-1)^n`).
    let mut harmonic_sum = BigRational::zero();
    let mut half_sum = BigRational::zero();
    for Part { a, s, k } in parts {
        if s.is_integer() {
            let Some(shift) = s.numer().to_i64().filter(|v| v.abs() <= MAX_SHIFT) else {
                return Ok(None);
            };
            let m = from + shift;
            if m < 1 {
                return Err(CasError::Undefined);
            }
            if m > MAX_TERMS {
                return Ok(None);
            }
            match alternating {
                None if k == 1 => {
                    harmonic_sum += &a;
                    total.rational -= &a * harmonic(m - 1, 1);
                }
                None => {
                    total.zeta(k, a.clone());
                    total.rational -= &a * harmonic(m - 1, k);
                }
                Some(c) => {
                    // (-1)^(n+c) = (-1)^m · (-1)^(s+c) med m = n + s.
                    let sign = BigRational::from_integer(BigInt::from(parity(shift + c)));
                    let signed = &a * &sign;
                    let head: BigRational = (1..m)
                        .map(|j| BigRational::new(BigInt::from(parity(j)), BigInt::from(j).pow(k)))
                        .sum();
                    total.rational -= &signed * head;
                    if k == 1 {
                        total.ln2 -= &signed;
                    } else {
                        let eta = BigRational::one()
                            - rat(1, 1) / BigRational::from_integer(BigInt::from(2).pow(k - 1));
                        total.zeta(k, -signed * eta);
                    }
                }
            }
        } else if alternating.is_none() && (&s * BigRational::from_integer(2.into())).is_integer() {
            // Halvtallsforskyvning: n + s = j + 1/2.
            let j0 = (BigRational::from_integer(from.into()) + &s - rat(1, 2)).to_integer();
            let Some(j0) = j0.to_i64().filter(|v| v.abs() <= MAX_SHIFT.max(MAX_TERMS)) else {
                return Ok(None);
            };
            let half = |j: i64| rat(2 * j + 1, 2);
            if k == 1 {
                half_sum += &a;
                // −A·ψ(j0 + 1/2), ψ(j + 1/2) = −γ − 2 ln 2 + R(j); γ faller bort mot hele klassen.
                let r: BigRational = if j0 >= 0 {
                    (1..=j0).map(|i| rat(2, 2 * i - 1)).sum()
                } else {
                    -(j0..0).map(|i| half(i).recip()).sum::<BigRational>()
                };
                total.rational -= &a * r;
                total.ln2 += &a * rat(2, 1);
            } else {
                let factor = BigRational::from_integer(BigInt::from(2).pow(k) - 1);
                total.zeta(k, &a * factor);
                let power = |v: BigRational| (0..k).fold(BigRational::one(), |acc, _| acc * &v);
                let finite: BigRational = if j0 >= 0 {
                    (0..j0).map(|j| power(half(j)).recip()).sum()
                } else {
                    -(j0..0).map(|j| power(half(j)).recip()).sum::<BigRational>()
                };
                total.rational -= &a * finite;
            }
        } else {
            return Ok(None);
        }
    }
    if alternating.is_none() && !(harmonic_sum.clone() + half_sum).is_zero() {
        return unsupported(msg!("cas.seriesDiverges"));
    }
    Ok(total.node())
}

/// `Σ_{n=from}^{upper} term` med en bokstav som øvre grense, når leddene teleskoperer til en brøk i
/// grensen (bare `k = 1`, hele forskyvninger, `ΣA = 0`).
pub(crate) fn finite_symbolic(
    term: &Node,
    var: &str,
    from: i64,
    upper: &Node,
) -> Result<Option<Node>> {
    let Some((None, parts, polynomial)) = parts(term, var)? else { return Ok(None) };
    if polynomial || parts.iter().any(|p| p.k != 1 || !p.s.is_integer()) {
        return Ok(None);
    }
    if !parts.iter().map(|p| p.a.clone()).sum::<BigRational>().is_zero() {
        return Ok(None);
    }
    let mut rational = BigRational::zero();
    let mut terms = Vec::new();
    for Part { a, s, .. } in parts {
        let Some(shift) = s.numer().to_i64().filter(|v| v.abs() <= MAX_SHIFT) else {
            return Ok(None);
        };
        if from + shift < 1 {
            return Err(CasError::Undefined);
        }
        if from + shift > MAX_TERMS {
            return Ok(None);
        }
        rational -= &a * harmonic(from + shift - 1, 1);
        // H(N + s) − H(N): ledd 1/(N + t) for t = 1..=s, eller med minus for negative s.
        let range: Vec<i64> =
            if shift >= 0 { (1..=shift).collect() } else { (shift + 1..=0).collect() };
        for t in range {
            let sign = if shift >= 0 { a.clone() } else { -a.clone() };
            terms.push(node::mul(vec![
                node::num(sign),
                node::pow(node::add(vec![upper.clone(), node::n(t)]), node::n(-1)),
            ]));
        }
    }
    terms.push(node::num(rational));
    let value = simplify(&node::add(terms))?;
    Ok((value != Node::Undefined).then_some(value))
}
