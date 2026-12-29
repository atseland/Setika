//! Heltalls- og brøkaritmetikk: røtter, faktorisering og eksakte logaritmer.

use std::collections::BTreeMap;

use num_bigint::BigInt;
use num_integer::Integer;
use num_rational::BigRational;
use num_traits::{One, Signed, ToPrimitive, Zero};

/// Største primtall som prøves ved faktorisering.
const TRIAL_LIMIT: u64 = 100_000;
/// Største antall biter en potens får ha.
const MAX_BITS: u64 = 100_000;

pub(crate) fn int(value: i64) -> BigRational {
    BigRational::from_integer(BigInt::from(value))
}

pub(crate) fn frac(num: i64, den: i64) -> BigRational {
    BigRational::new(BigInt::from(num), BigInt::from(den))
}

/// To hele tall. Da trengs ingen forkorting: `BigRational` leter ellers etter en felles faktor med
/// nevneren 1 ved hver operasjon, og det tok det meste av tiden i tunge polynomregninger.
fn whole(a: &BigRational, b: &BigRational) -> bool {
    a.denom().is_one() && b.denom().is_one()
}

pub(crate) fn add(a: &BigRational, b: &BigRational) -> BigRational {
    if whole(a, b) { BigRational::from_integer(a.numer() + b.numer()) } else { a + b }
}

pub(crate) fn sub(a: &BigRational, b: &BigRational) -> BigRational {
    if whole(a, b) { BigRational::from_integer(a.numer() - b.numer()) } else { a - b }
}

pub(crate) fn mul(a: &BigRational, b: &BigRational) -> BigRational {
    if whole(a, b) { BigRational::from_integer(a.numer() * b.numer()) } else { a * b }
}

#[test]
fn whole_numbers_and_fractions_give_the_same_as_the_operators() {
    let values = [int(0), int(1), int(-1), int(6), int(-35), frac(1, 2), frac(-7, 6), frac(5, 6)];
    for a in &values {
        for b in &values {
            assert_eq!(add(a, b), a + b, "{a} + {b}");
            assert_eq!(sub(a, b), a - b, "{a} - {b}");
            assert_eq!(mul(a, b), a * b, "{a} * {b}");
        }
    }
}

/// `base^exp` for heltallig eksponent. `None` for `0^negativ` og for urimelig store resultater.
pub(crate) fn pow_int(base: &BigRational, exp: i64) -> Option<BigRational> {
    if base.is_zero() {
        return match exp {
            0 => Some(BigRational::one()),
            e if e > 0 => Some(BigRational::zero()),
            _ => None,
        };
    }
    if base.is_one() {
        return Some(BigRational::one());
    }
    if *base == int(-1) {
        return Some(int(if exp % 2 == 0 { 1 } else { -1 }));
    }
    let bits = base.numer().bits().max(base.denom().bits());
    if bits.saturating_mul(exp.unsigned_abs()) > MAX_BITS {
        return None;
    }
    let e = usize::try_from(exp.unsigned_abs()).ok()?;
    let r = BigRational::new(
        num_traits::pow(base.numer().clone(), e),
        num_traits::pow(base.denom().clone(), e),
    );
    Some(if exp < 0 { r.recip() } else { r })
}

/// Eksakt `k`-te rot av et ikke-negativt heltall.
pub(crate) fn exact_root(n: &BigInt, k: u32) -> Option<BigInt> {
    if n.is_negative() || k == 0 {
        return None;
    }
    let r = n.nth_root(k);
    (num_traits::pow(r.clone(), k as usize) == *n).then_some(r)
}

/// Eksakt kvadratrot av et brøktall.
pub(crate) fn rational_sqrt(r: &BigRational) -> Option<BigRational> {
    Some(BigRational::new(exact_root(r.numer(), 2)?, exact_root(r.denom(), 2)?))
}

/// Meld forbruket i prøvedivisjonen, i bolker. Når budsjettet er brukt opp, forkaster
/// [`crate::budget::run`] hele resultatet, så et avbrutt svar slipper aldri ut.
fn out_of_budget(p: u64, rest: &BigInt) -> bool {
    p % 128 == 127 && crate::budget::charge(8 * (1 + rest.bits() / 64))
}

// Bare primtall kan dele resten når alle mindre faktorer er tatt ut.
// Behold budsjettkontrollene ved samme kandidater som i den vanlige løkka.
static SQUARE_TRIALS: std::sync::LazyLock<Vec<u64>> = std::sync::LazyLock::new(|| {
    let limit = TRIAL_LIMIT as usize;
    let mut composite = vec![false; limit + 1];
    let mut trials = Vec::new();
    for p in 2..=limit {
        if !composite[p] {
            if p <= limit / p {
                for multiple in (p * p..=limit).step_by(p) {
                    composite[multiple] = true;
                }
            }
            trials.push(p as u64);
        } else if p % 128 == 127 {
            trials.push(p as u64);
        }
    }
    trials
});

/// Skriv `n^(1/q)` som `utenfor * innenfor^(1/indeks)` for `n > 0` og `q >= 2`.
pub(crate) fn extract_root(n: &BigInt, q: u32) -> (BigInt, BigInt, u32) {
    let mut rest = n.clone();
    let mut outside = BigInt::one();
    let mut inside = BigInt::one();
    // Desimaler fra glidere gir ofte store heltall under kvadratroten.
    // Samme prøvedivisjon og budsjett, uten å bygge BigInt for hver kandidat.
    if q == 2
        && let Some(mut value) = rest.to_u64()
    {
        for &p in SQUARE_TRIALS.iter() {
            if (p % 128 == 127 && out_of_budget(p, &BigInt::from(value))) || p * p > value {
                break;
            }
            if value.is_multiple_of(p) {
                value /= p;
                let mut count = 1;
                while value.is_multiple_of(p) {
                    value /= p;
                    count += 1;
                }
                outside *= p.pow(count / 2);
                if count % 2 != 0 {
                    inside *= p;
                }
            }
        }
        rest = BigInt::from(value);
    } else {
        let mut p: u64 = 2;
        while p <= TRIAL_LIMIT {
            if out_of_budget(p, &rest) {
                break;
            }
            let bp = BigInt::from(p);
            if num_traits::pow(bp.clone(), q as usize) > rest {
                break;
            }
            let mut count = 0u32;
            while rest.is_multiple_of(&bp) {
                rest /= &bp;
                count += 1;
            }
            if count > 0 {
                outside *= num_traits::pow(bp.clone(), (count / q) as usize);
                inside *= num_traits::pow(bp, (count % q) as usize);
            }
            p += if p == 2 { 1 } else { 2 };
        }
    }
    if let Some(r) = exact_root(&rest, q) {
        outside *= r;
    } else {
        inside *= rest;
    }
    // Reduser rotindeksen: fjerderot av 4 er kvadratrot av 2.
    let mut index = q;
    let mut k = 2;
    while k <= index {
        if index.is_multiple_of(k)
            && let Some(r) = exact_root(&inside, k)
        {
            inside = r;
            index /= k;
        } else {
            k += 1;
        }
    }
    (outside, inside, index)
}

#[test]
fn square_root_trial_division_preserves_large_integers() {
    for (n, out, rest) in [
        (1_u64, 1_u64, 1_u64),
        (72, 6, 2),
        (1 << 63, 1 << 31, 2),
        (99_991_u64.pow(2) * 7, 99_991, 7),
        (u64::MAX, 1, u64::MAX),
    ] {
        assert_eq!(
            extract_root(&BigInt::from(n), 2),
            (BigInt::from(out), BigInt::from(rest), if rest == 1 { 1 } else { 2 })
        );
    }
}

/// Primfaktorer med multiplisitet. Det som ikke deles av små primtall blir én siste faktor.
pub(crate) fn factor_integer(n: &BigInt) -> Vec<(BigInt, u32)> {
    let mut rest = n.abs();
    let mut out = Vec::new();
    if rest <= BigInt::one() {
        return out;
    }
    let mut p: u64 = 2;
    while p <= TRIAL_LIMIT {
        if out_of_budget(p, &rest) {
            return out;
        }
        let bp = BigInt::from(p);
        if &bp * &bp > rest {
            break;
        }
        let mut count = 0;
        while rest.is_multiple_of(&bp) {
            rest /= &bp;
            count += 1;
        }
        if count > 0 {
            out.push((bp, count));
        }
        p += if p == 2 { 1 } else { 2 };
    }
    if rest > BigInt::one() {
        let mut large = Vec::new();
        split_large(&rest, &mut large);
        large.sort();
        for p in large {
            match out.last_mut() {
                Some((q, k)) if *q == p => *k += 1,
                _ => out.push((p, 1)),
            }
        }
    }
    out
}

/// Største tall vi forsøker å dele opp videre.
const RHO_BITS: u64 = 130;
const RHO_STEPS: u32 = 400_000;

/// Miller–Rabin. Sikker for tall under `3·10²⁴`, deretter overveldende sannsynlig.
pub(crate) fn is_prime(n: &BigInt) -> bool {
    const BASES: [u32; 13] = [2, 3, 5, 7, 11, 13, 17, 19, 23, 29, 31, 37, 41];
    if *n < BigInt::from(2) {
        return false;
    }
    for p in BASES {
        let p = BigInt::from(p);
        if n.is_multiple_of(&p) {
            return *n == p;
        }
    }
    let minus: BigInt = n - 1u32;
    let twos: u64 = minus.trailing_zeros().unwrap_or(0);
    let odd: BigInt = &minus >> twos;
    BASES.iter().all(|a| {
        let mut x = BigInt::from(*a).modpow(&odd, n);
        if x.is_one() || x == minus {
            return true;
        }
        (1..twos).any(|_| {
            x = &x * &x % n;
            x == minus
        })
    })
}

/// Pollards rho. `None` når budsjettet tar slutt.
fn rho(n: &BigInt) -> Option<BigInt> {
    let mut steps = 0;
    for c in 1u32..6 {
        let next = |x: &BigInt| (x * x + c) % n;
        let (mut x, mut y) = (BigInt::from(2), BigInt::from(2));
        loop {
            // Differansene ganges sammen, så sfd bare regnes ut av og til.
            let (start_x, start_y) = (x.clone(), y.clone());
            let mut product = BigInt::one();
            for _ in 0..64 {
                x = next(&x);
                y = next(&next(&y));
                product = product * (&x - &y).abs() % n;
            }
            steps += 64;
            if crate::budget::charge(256) {
                return None;
            }
            let g = product.gcd(n);
            if g.is_one() {
                if steps > RHO_STEPS {
                    return None;
                }
                continue;
            }
            if g < *n {
                return Some(g);
            }
            // Flere faktorer i samme bolk: gå gjennom den ett steg om gangen.
            let (mut x, mut y) = (start_x, start_y);
            for _ in 0..64 {
                x = next(&x);
                y = next(&next(&y));
                let g = (&x - &y).abs().gcd(n);
                if !g.is_one() {
                    if g < *n {
                        return Some(g);
                    }
                    break;
                }
            }
            break;
        }
    }
    None
}

/// Del opp en rest uten små faktorer. Det som ikke lar seg dele, legges inn som det er.
fn split_large(n: &BigInt, out: &mut Vec<BigInt>) {
    let small = BigInt::from(TRIAL_LIMIT) * BigInt::from(TRIAL_LIMIT);
    if *n < small || n.bits() > RHO_BITS || is_prime(n) {
        out.push(n.clone());
        return;
    }
    let root = n.sqrt();
    let factor = if &root * &root == *n { Some(root) } else { rho(n) };
    match factor {
        Some(f) => {
            split_large(&f, out);
            split_large(&(n / &f), out);
        }
        None => out.push(n.clone()),
    }
}

/// Primfaktorer av et positivt brøktall; nevnerens faktorer har negativ eksponent.
pub(crate) fn prime_exponents(r: &BigRational) -> BTreeMap<BigInt, i64> {
    let mut map = BTreeMap::new();
    for (p, k) in factor_integer(r.numer()) {
        *map.entry(p).or_insert(0) += i64::from(k);
    }
    for (p, k) in factor_integer(r.denom()) {
        *map.entry(p).or_insert(0) -= i64::from(k);
    }
    map
}

/// `log_base(x)` når svaret er et brøktall.
pub(crate) fn exact_log(base: &BigRational, x: &BigRational) -> Option<BigRational> {
    if !base.is_positive() || base.is_one() || !x.is_positive() {
        return None;
    }
    if x.is_one() {
        return Some(BigRational::zero());
    }
    let b = prime_exponents(base);
    let v = prime_exponents(x);
    if b.len() != v.len() {
        return None;
    }
    let mut ratio: Option<BigRational> = None;
    for ((p, i), (q, j)) in b.iter().zip(v.iter()) {
        if p != q {
            return None;
        }
        let r = frac(*j, *i);
        match &ratio {
            Some(prev) if *prev != r => return None,
            _ => ratio = Some(r),
        }
    }
    ratio
}

/// Den største `k` som gjør `n > 0` til en `k`-te potens. 0 for `n = 1`, som er det for alle `k`.
///
/// Røttene prøves uten å faktorisere: et sammensatt tall med seksti sifre tar sekunder å dele opp.
fn power_of(n: &BigInt) -> i64 {
    const SMALL: [u32; 10] = [2, 3, 5, 7, 11, 13, 17, 19, 23, 29];
    if n.is_one() {
        return 0;
    }
    // En primfaktor må gå opp et antall ganger som `k` deler. Går ingen av de små opp, er grunntallet over 29.
    let mut small = 0i64;
    for p in SMALL {
        let (mut rest, mut count) = (n.clone(), 0i64);
        while rest.is_multiple_of(&BigInt::from(p)) {
            rest /= p;
            count += 1;
        }
        small = small.gcd(&count);
        if small == 1 {
            return 1;
        }
    }
    let highest = if small > 0 { small } else { i64::try_from(n.bits() / 4).unwrap_or(1) };
    let (mut base, mut k, mut q) = (n.clone(), 1i64, 2u32);
    while k * i64::from(q) <= highest {
        match exact_root(&base, q) {
            Some(root) => (base, k) = (root, k * i64::from(q)),
            None => q += if q == 2 { 1 } else { 2 },
        }
    }
    k
}

/// Skriv `r > 0` som `grunn^k` med størst mulig `k`.
pub(crate) fn perfect_power(r: &BigRational) -> Option<(BigRational, i64)> {
    if !r.is_positive() || r.is_one() {
        return None;
    }
    let k = power_of(r.numer()).gcd(&power_of(r.denom()));
    if k < 2 {
        return None;
    }
    let root = |n: &BigInt| exact_root(n, u32::try_from(k).ok()?);
    Some((BigRational::new(root(r.numer())?, root(r.denom())?), k))
}

#[test]
fn a_perfect_power_is_found_without_factoring() {
    let int = |s: &str| BigRational::from_integer(s.parse().unwrap());
    for (n, power) in [
        ("4", Some(("2", 2))),
        ("64", Some(("2", 6))),
        ("36", Some(("6", 2))),
        ("72", None),
        ("2", None),
        ("97", None),
        ("961", Some(("31", 2))),
        ("28629151", Some(("31", 5))),
        // `31^2·37^3` er ingen potens, selv om hver faktor er det.
        ("48677533", None),
        // Et sammensatt tall uten små faktorer, og kvadratet av det.
        ("1000000000000000000000000000060000000000000000000000000000171", None),
        (
            "1000000000000000000000000000114000000000000000000000000003249",
            Some(("1000000000000000000000000000057", 2)),
        ),
    ] {
        assert_eq!(perfect_power(&int(n)), power.map(|(b, k)| (int(b), k)), "{n}");
    }
    let quarter = BigRational::new(1.into(), 4.into());
    assert_eq!(perfect_power(&quarter), Some((BigRational::new(1.into(), 2.into()), 2)));
    assert_eq!(perfect_power(&BigRational::new(4.into(), 27.into())), None);
    assert_eq!(perfect_power(&BigRational::new(16.into(), 81.into())).unwrap().1, 4);
}

pub(crate) fn to_i64(r: &BigRational) -> Option<i64> {
    if r.is_integer() { r.numer().to_i64() } else { None }
}

/// Alle positive divisorer. `None` når tallet er for stort til å undersøkes.
pub(crate) fn divisors(n: &BigInt) -> Option<Vec<BigInt>> {
    let n = n.abs();
    if n.is_zero() || n.bits() > 48 {
        return None;
    }
    let mut out = vec![BigInt::one()];
    for (p, k) in factor_integer(&n) {
        let prev = out.clone();
        let mut power = BigInt::one();
        for _ in 0..k {
            power *= &p;
            out.extend(prev.iter().map(|d| d * &power));
        }
        if out.len() > 2000 {
            return None;
        }
    }
    out.sort();
    Some(out)
}
