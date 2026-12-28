//! Polynomer i én variabel over de rasjonale tallene, med faktorisering.

use num_bigint::BigInt;
use num_integer::Integer;
use num_rational::BigRational;
use num_traits::{One, Signed, Zero};

use crate::arith;
use crate::error::Result;
use crate::mpoly::{self, Gens, MPoly};
use crate::node::{self, Node};

const MAX_KRONECKER_TRIES: usize = 20_000;

/// Koeffisienter fra grad 0, uten nuller på slutten.
/// Anslått arbeid for en operasjon mellom alle koeffisientene i to polynomer.
fn cost(a: &[BigRational], b: &[BigRational]) -> u64 {
    let words = |c: &[BigRational]| {
        c.iter().map(|k| k.numer().bits().max(k.denom().bits())).max().unwrap_or(0) / 64 + 1
    };
    (a.len() as u64 * b.len() as u64).saturating_mul(words(a) * words(b))
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct UPoly(pub Vec<BigRational>);

/// `b^n · p(t/b)` i hele tall for et polynom med heltallskoeffisienter (fra grad 0).
fn homogeneous_value(coefficients: &[BigInt], t: &BigInt, b: &BigInt) -> BigInt {
    let Some((lead, rest)) = coefficients.split_last() else { return BigInt::zero() };
    let mut power = BigInt::one();
    rest.iter().rev().fold(lead.clone(), |acc, c| {
        power *= b;
        acc * t + c * &power
    })
}

impl UPoly {
    /// Polynomet `p` i uttrykket `x`, når alle variablene i `p` er `x` og koeffisientene tall.
    pub(crate) fn from_mpoly(p: &MPoly, gens: &Gens, x: &Node) -> Option<UPoly> {
        let vars = p.vars();
        if vars.iter().any(|v| gens.list[*v] != *x) {
            return None;
        }
        match vars.iter().next() {
            Some(&v) => {
                p.coeffs(v).iter().map(MPoly::as_constant).collect::<Option<_>>().map(UPoly::new)
            }
            None => p.as_constant().map(UPoly::constant),
        }
    }

    /// Teller og nevner når `node` er en rasjonal funksjon av `x` med tallkoeffisienter.
    pub(crate) fn fraction_of(node: &Node, x: &Node) -> Result<Option<(UPoly, UPoly)>> {
        let (rat, gens) = mpoly::rational_form(node, false)?;
        let convert = |p: &MPoly| UPoly::from_mpoly(p, &gens, x);
        Ok(convert(&rat.n).zip(convert(&rat.d)))
    }

    /// `node` som polynom i `x` med tallkoeffisienter.
    pub(crate) fn of(node: &Node, x: &Node) -> Option<UPoly> {
        let (numerator, denominator) = UPoly::fraction_of(node, x).ok()??;
        (denominator.degree() == 0 && !denominator.is_zero())
            .then(|| numerator.scale(&denominator.lead().recip()))
    }

    /// Polynomet som uttrykk i `x`.
    pub(crate) fn to_node(&self, x: &Node) -> Node {
        node::add(
            self.0
                .iter()
                .enumerate()
                .filter(|(_, c)| !c.is_zero())
                .map(|(i, c)| {
                    node::mul(vec![node::num(c.clone()), node::pow(x.clone(), node::n(i as i64))])
                })
                .collect(),
        )
    }

    pub(crate) fn new(mut c: Vec<BigRational>) -> Self {
        while c.last().is_some_and(Zero::is_zero) {
            c.pop();
        }
        UPoly(c)
    }

    pub(crate) fn from_ints(c: &[i64]) -> Self {
        Self::new(c.iter().map(|x| arith::int(*x)).collect())
    }

    pub(crate) fn constant(c: BigRational) -> Self {
        Self::new(vec![c])
    }

    pub(crate) fn is_zero(&self) -> bool {
        self.0.is_empty()
    }

    pub(crate) fn degree(&self) -> usize {
        self.0.len().saturating_sub(1)
    }

    pub(crate) fn lead(&self) -> BigRational {
        self.0.last().cloned().unwrap_or_else(BigRational::zero)
    }

    pub(crate) fn coeff(&self, i: usize) -> BigRational {
        self.0.get(i).cloned().unwrap_or_else(BigRational::zero)
    }

    pub(crate) fn eval(&self, x: &BigRational) -> BigRational {
        self.0.iter().rev().fold(BigRational::zero(), |acc, c| acc * x + c)
    }

    pub(crate) fn add(&self, o: &Self) -> Self {
        let len = self.0.len().max(o.0.len());
        Self::new((0..len).map(|i| arith::add(&self.coeff(i), &o.coeff(i))).collect())
    }

    pub(crate) fn scale(&self, k: &BigRational) -> Self {
        Self::new(self.0.iter().map(|c| arith::mul(c, k)).collect())
    }

    pub(crate) fn sub(&self, o: &Self) -> Self {
        self.add(&o.scale(&arith::int(-1)))
    }

    pub(crate) fn mul(&self, o: &Self) -> Self {
        if self.is_zero() || o.is_zero() {
            return UPoly(Vec::new());
        }
        let mut out = vec![BigRational::zero(); self.0.len() + o.0.len() - 1];
        if crate::budget::charge(cost(&self.0, &o.0)) {
            return UPoly(Vec::new());
        }
        for (i, a) in self.0.iter().enumerate() {
            for (j, b) in o.0.iter().enumerate() {
                out[i + j] = arith::add(&out[i + j], &arith::mul(a, b));
            }
        }
        Self::new(out)
    }

    /// Kvotient og rest. `d` må være forskjellig fra null.
    pub(crate) fn divrem(&self, d: &Self) -> (Self, Self) {
        let mut r = self.0.clone();
        if self.0.len() < d.0.len() {
            return (UPoly(Vec::new()), self.clone());
        }
        let lead = d.lead();
        if crate::budget::charge(cost(&r, &d.0)) {
            return (UPoly(Vec::new()), self.clone());
        }
        let mut q = vec![BigRational::zero(); self.0.len() - d.0.len() + 1];
        for i in (0..q.len()).rev() {
            let c = &r[i + d.degree()] / &lead;
            for (j, dc) in d.0.iter().enumerate() {
                r[i + j] = arith::sub(&r[i + j], &arith::mul(&c, dc));
            }
            q[i] = c;
        }
        (Self::new(q), Self::new(r))
    }

    pub(crate) fn exact_div(&self, d: &Self) -> Option<Self> {
        let (q, r) = self.divrem(d);
        r.is_zero().then_some(q)
    }

    pub(crate) fn derivative(&self) -> Self {
        Self::new(
            self.0.iter().enumerate().skip(1).map(|(i, c)| c * arith::int(i as i64)).collect(),
        )
    }

    /// Tallinnhold (med fortegnet til ledende koeffisient) og primitivt heltallspolynom.
    pub(crate) fn primitive(&self) -> (BigRational, Self) {
        if self.is_zero() {
            return (BigRational::zero(), self.clone());
        }
        let mut num = BigInt::zero();
        let mut den = BigInt::one();
        for c in &self.0 {
            num = num.gcd(c.numer());
            den = den.lcm(c.denom());
        }
        let mut unit = BigRational::new(num, den);
        if self.lead().is_negative() {
            unit = -unit;
        }
        let p = self.scale(&unit.recip());
        (unit, p)
    }

    pub(crate) fn gcd(&self, o: &Self) -> Self {
        let mut a = self.primitive().1;
        let mut b = o.primitive().1;
        while !b.is_zero() {
            if crate::budget::exhausted() {
                return UPoly::from_ints(&[1]);
            }
            let r = a.divrem(&b).1.primitive().1;
            a = b;
            b = r;
        }
        a
    }

    /// Kvadratfri oppdeling (Yun): par av faktor og multiplisitet.
    pub(crate) fn square_free(&self) -> Vec<(UPoly, u32)> {
        let mut out = Vec::new();
        if self.degree() == 0 {
            return out;
        }
        let p = self.primitive().1;
        let d = p.derivative();
        let mut a = p.gcd(&d);
        let Some(mut b) = p.exact_div(&a) else { return vec![(p, 1)] };
        let Some(mut c) = d.exact_div(&a) else { return vec![(p, 1)] };
        let mut i = 1;
        while b.degree() > 0 && !crate::budget::exhausted() {
            let dd = c.sub(&b.derivative());
            a = if dd.is_zero() { b.primitive().1 } else { b.gcd(&dd) };
            if a.degree() > 0 {
                out.push((a.clone(), i));
            }
            let (Some(nb), nc) = (b.exact_div(&a), dd.exact_div(&a)) else { break };
            b = nb;
            c = nc.unwrap_or_else(|| UPoly(Vec::new()));
            i += 1;
        }
        out
    }

    /// Alle rasjonale røtter (uten multiplisitet).
    pub(crate) fn rational_roots(&self) -> Vec<BigRational> {
        self.rational_roots_checked().0
    }

    /// Som [`Self::rational_roots`], og om alle kandidatene ble prøvd (`false` når søket ga opp).
    fn rational_roots_checked(&self) -> (Vec<BigRational>, bool) {
        let mut roots = Vec::new();
        if self.degree() == 0 {
            return (roots, true);
        }
        let p = self.primitive().1;
        let low = p.0.iter().position(|c| !c.is_zero()).unwrap_or(0);
        if low > 0 {
            roots.push(BigRational::zero());
        }
        let q = UPoly::new(p.0[low..].to_vec());
        if q.degree() == 0 {
            return (roots, true);
        }
        if q.degree() == 1 {
            roots.push(-q.coeff(0) / q.coeff(1));
            return (roots, true);
        }
        if q.degree() == 2 {
            let (a, b, c) = (q.coeff(2), q.coeff(1), q.coeff(0));
            if let Some(s) = arith::rational_sqrt(&(&b * &b - arith::int(4) * &a * &c)) {
                let two_a = arith::int(2) * &a;
                roots.push((-&b + &s) / &two_a);
                if !s.is_zero() {
                    roots.push((-&b - &s) / &two_a);
                }
            }
            return (roots, true);
        }
        let (Some(tops), Some(bottoms)) =
            (arith::divisors(q.coeff(0).numer()), arith::divisors(q.lead().numer()))
        else {
            return (roots, false);
        };
        if tops.len() * bottoms.len() > 20_000 {
            return (roots, false);
        }
        let ints: Vec<BigInt> = q.0.iter().map(|c| c.numer().clone()).collect();
        let (at_one, at_minus_one) = (q.eval(&arith::int(1)), q.eval(&arith::int(-1)));
        // `t/b` (forkortet) er en rot i et heltallspolynom bare når `b − t` deler p(1) og `b + t`
        // deler p(−1). Filteret og prøven i hele tall gjør at store koeffisienter ikke koster
        // sekunder (en annuitetslikning med desimaler, KR12).
        let divides = |d: &BigInt, v: &BigRational| {
            if d.is_zero() { v.is_zero() } else { (v.numer() % d).is_zero() }
        };
        for t in &tops {
            for b in &bottoms {
                if crate::budget::charge(q.0.len() as u64 * 4) {
                    return (roots, false);
                }
                if !t.gcd(b).is_one() {
                    continue;
                }
                for sign in [1i64, -1] {
                    let t = t * sign;
                    if !divides(&(b - &t), &at_one) || !divides(&(b + &t), &at_minus_one) {
                        continue;
                    }
                    let r = BigRational::new(t.clone(), b.clone());
                    if homogeneous_value(&ints, &t, b).is_zero() && !roots.contains(&r) {
                        roots.push(r);
                    }
                }
            }
        }
        (roots, true)
    }

    /// En andregradsfaktor med heltallskoeffisienter (Kroneckers metode). `None`: søket ga opp;
    /// `Some(None)`: det finnes ingen.
    fn quadratic_factor(&self) -> Option<Option<UPoly>> {
        let p = self.primitive().1;
        let at = |x: i64| p.eval(&arith::int(x));
        let leads = arith::divisors(p.lead().numer())?;
        let zeros = arith::divisors(at(0).numer())?;
        let ones = arith::divisors(at(1).numer())?;
        if leads.len() * zeros.len() * ones.len() * 4 > MAX_KRONECKER_TRIES {
            return None;
        }
        let (at_minus_one, at_two) = (at(-1).numer().clone(), at(2).numer().clone());
        for a in &leads {
            for c in &zeros {
                for d in &ones {
                    if crate::budget::charge(p.0.len() as u64 * 8) {
                        return None;
                    }
                    for (sc, sd) in [(1i64, 1i64), (1, -1), (-1, 1), (-1, -1)] {
                        let c = c * sc;
                        let b = d * sd - a - &c;
                        // q(−1) og q(2) må dele p(−1) og p(2): et billig filter før divisjonen.
                        let fits = |x: i64, value: &BigInt| {
                            let v = &c + &b * x + a * x * x;
                            v.is_zero() || (value % &v).is_zero()
                        };
                        if !fits(-1, &at_minus_one) || !fits(2, &at_two) {
                            continue;
                        }
                        let q = UPoly::new(
                            [c, b, a.clone()].into_iter().map(BigRational::from_integer).collect(),
                        );
                        if p.exact_div(&q).is_some() {
                            return Some(Some(q.primitive().1));
                        }
                    }
                }
            }
        }
        Some(None)
    }

    /// Kronecker for tredjegrad. Ledende koeffisient og verdiene i
    /// 0, 1 og −1 bestemmer kandidaten entydig. `None`: søket ga opp; `Some(None)`: det finnes
    /// ingen.
    fn cubic_factor(&self) -> Option<Option<UPoly>> {
        let p = self.primitive().1;
        let signed = |x| {
            let values = arith::divisors(p.eval(&arith::int(x)).numer())?;
            Some(values.into_iter().flat_map(|v| [-&v, v]).collect::<Vec<_>>())
        };
        let leads = arith::divisors(p.lead().numer())?;
        let zeros = signed(0)?;
        let plus = signed(1)?;
        let minus = signed(-1)?;
        if [leads.len(), zeros.len(), plus.len(), minus.len()]
            .into_iter()
            .fold(1usize, usize::saturating_mul)
            > MAX_KRONECKER_TRIES
        {
            return None;
        }
        let (at_two, at_minus_two) =
            (p.eval(&arith::int(2)).numer().clone(), p.eval(&arith::int(-2)).numer().clone());
        for u in &plus {
            for v in &minus {
                if (u - v).is_odd() {
                    continue;
                }
                for d in &zeros {
                    for a in &leads {
                        if crate::budget::charge(p.0.len() as u64 * 8) {
                            return None;
                        }
                        let b = (u + v) / 2 - d;
                        let c = (u - v) / 2 - a;
                        // q(2) og q(−2) må dele p(2) og p(−2): et billig filter før divisjonen.
                        let fits = |x: i64, value: &BigInt| {
                            let q: BigInt = d + &c * x + &b * x * x + a * x * x * x;
                            q.is_zero() || (value % &q).is_zero()
                        };
                        if !fits(2, &at_two) || !fits(-2, &at_minus_two) {
                            continue;
                        }
                        let q = UPoly::new(
                            [d.clone(), c, b, a.clone()]
                                .into_iter()
                                .map(BigRational::from_integer)
                                .collect(),
                        );
                        if p.exact_div(&q).is_some() {
                            return Some(Some(q.primitive().1));
                        }
                    }
                }
            }
        }
        Some(None)
    }

    // De øverste koeffisientene bestemmer A entydig når p = A² - B²
    // og graden til B² er lavere enn graden til A.
    fn square_part(&self) -> Option<Self> {
        let d = self.degree() / 2;
        if self.degree() != 2 * d || d > 32 {
            return None;
        }
        let mut a = vec![BigRational::zero(); d + 1];
        a[d] = arith::rational_sqrt(&self.lead())?;
        let twice = &a[d] + &a[d];
        for i in (0..d).rev() {
            let mut v = self.coeff(d + i);
            for j in i + 1..d {
                v -= &a[j] * &a[d + i - j];
            }
            a[i] = v / &twice;
            if a[i].denom() != &BigInt::one() || crate::budget::exhausted() {
                return None;
            }
        }
        Some(Self::new(a))
    }

    fn difference_of_squares(&self) -> Option<Self> {
        let a = self.square_part()?;
        let rem = a.mul(&a).sub(self);
        if rem.is_zero() || rem.degree() >= a.degree() {
            return None;
        }
        let b = rem.square_part()?;
        (b.mul(&b) == rem).then(|| a.sub(&b).primitive().1)
    }

    /// Kronecker med Newton-interpolasjon. En heltallsfaktor må ta en
    /// divisorverdi i hvert prøvepunkt, og alle delte differanser må
    /// være heltall. Forkast en umulig gren før neste prøvepunkt. Prøver faktorer av grad 4 til 8;
    /// `None`: søket ga opp, `Some(None)`: det finnes ingen av de gradene.
    fn interpolated_factor(&self) -> Option<Option<Self>> {
        fn search(
            p: &UPoly,
            leads: &[BigInt],
            samples: &[(BigRational, Vec<BigInt>)],
            q: &UPoly,
            basis: &UPoly,
            left: &mut usize,
        ) -> Option<UPoly> {
            let Some(((x, values), rest)) = samples.split_first() else {
                // Basispolynomet er monisk. Bare positive divisorer av
                // ledende koeffisient kan fullføre interpolasjonen.
                for lead in leads {
                    if *left == 0 || crate::budget::exhausted() {
                        return None;
                    }
                    *left -= 1;
                    let candidate = q.add(&basis.scale(&BigRational::from_integer(lead.clone())));
                    if p.exact_div(&candidate).is_some() {
                        return Some(candidate.primitive().1);
                    }
                }
                return None;
            };
            if crate::budget::exhausted() {
                return None;
            }
            let divisor = basis.eval(x).to_integer();
            let known = q.eval(x).to_integer();
            let next = basis.mul(&UPoly::new(vec![-x, arith::int(1)]));
            for v in values {
                if *left == 0 || crate::budget::charge(8) {
                    return None;
                }
                *left -= 1;
                let (k, r) = (v - &known).div_rem(&divisor);
                if !r.is_zero() {
                    continue;
                }
                let candidate = q.add(&basis.scale(&BigRational::from_integer(k)));
                if let Some(f) = search(p, leads, rest, &candidate, &next, left) {
                    return Some(f);
                }
            }
            None
        }
        let leads = arith::divisors(self.lead().numer())?;
        let mut samples = Vec::new();
        for i in [0, 1, -1, 2, -2, 3, -3, 4, -4, 5, -5] {
            let x = arith::int(i);
            let y = self.eval(&x);
            if let Some(ds) = arith::divisors(y.numer()) {
                samples.push((x, ds.into_iter().flat_map(|v| [-&v, v]).collect::<Vec<_>>()));
            }
        }
        samples.sort_by_key(|(_, v)| v.len());
        let mut left = MAX_KRONECKER_TRIES;
        for degree in 4..=(self.degree() / 2).min(8) {
            if let Some(q) = search(
                self,
                &leads,
                samples.get(..degree)?,
                &UPoly::new(vec![]),
                &UPoly::constant(arith::int(1)),
                &mut left,
            ) {
                return Some(Some(q));
            }
            if left == 0 || crate::budget::exhausted() {
                return None;
            }
        }
        Some(None)
    }

    // En rasjonal rot a i polynomet i t = x^k gir faktoren x^k - a.
    fn power_factor(&self) -> Option<Self> {
        let k = self
            .0
            .iter()
            .enumerate()
            .filter(|(_, c)| !c.is_zero())
            .fold(0usize, |g, (i, _)| g.gcd(&i));
        if k < 2 || k == self.degree() {
            return None;
        }
        let compressed = Self::new(self.0.iter().step_by(k).cloned().collect());
        let a = compressed.rational_roots().into_iter().next()?;
        let mut coeffs = vec![BigRational::zero(); k + 1];
        coeffs[0] = -a;
        coeffs[k] = arith::int(1);
        Some(Self::new(coeffs).primitive().1)
    }

    /// Faktorene i et kvadratfritt polynom, og om hver av dem er vist irredusibel (`false` når et
    /// søk ga opp eller ikke prøver alle gradene en faktor kan ha, E20b).
    fn split_square_free(&self, extended: bool) -> (Vec<UPoly>, bool) {
        let mut rest = self.primitive().1;
        let mut out = Vec::new();
        let (roots, mut proven) = rest.rational_roots_checked();
        for r in roots {
            let f = UPoly::new(vec![
                BigRational::from_integer(-r.numer()),
                BigRational::from_integer(r.denom().clone()),
            ]);
            if let Some(q) = rest.exact_div(&f) {
                rest = q;
                out.push(f);
            }
        }
        while rest.degree() >= 4 {
            let gave_up = std::cell::Cell::new(false);
            let tried = |found: Option<Option<UPoly>>| {
                found.unwrap_or_else(|| {
                    gave_up.set(true);
                    None
                })
            };
            let Some(f) = (if extended { rest.power_factor() } else { None })
                .or_else(|| tried(rest.quadratic_factor()))
                .or_else(|| if rest.degree() >= 6 { tried(rest.cubic_factor()) } else { None })
                .or_else(|| {
                    if extended && rest.degree() >= 8 {
                        rest.difference_of_squares().or_else(|| tried(rest.interpolated_factor()))
                    } else {
                        None
                    }
                })
            else {
                // Det som står igjen, er irredusibelt bare når hver grad en faktor kan ha (opptil
                // halve graden), er prøvd helt: 2 og 3 alltid, 4 til 8 bare i det utvidede søket.
                let all_degrees = match extended {
                    true => rest.degree() / 2 <= 8,
                    false => rest.degree() < 8,
                };
                proven &= all_degrees && !gave_up.get();
                break;
            };
            let Some(q) = rest.exact_div(&f) else {
                proven = false;
                break;
            };
            rest = q;
            if f.degree() >= 4 {
                let (parts, whole) = f.split_square_free(extended);
                proven &= whole;
                out.extend(parts);
            } else {
                out.push(f);
            }
        }
        if rest.degree() > 0 {
            out.push(rest.primitive().1);
        }
        (out, proven)
    }

    /// Faktorisering over Q: tallfaktor og primitive faktorer med multiplisitet.
    pub(crate) fn factor(&self) -> (BigRational, Vec<(UPoly, u32)>) {
        self.factor_with_search(false)
    }

    pub(crate) fn factor_with_search(&self, extended: bool) -> (BigRational, Vec<(UPoly, u32)>) {
        let (unit, factors, _) = self.factor_checked(extended);
        (unit, factors)
    }

    /// Som [`Self::factor_with_search`], og om faktorene er vist irredusible (E20b).
    pub(crate) fn factor_checked(&self, extended: bool) -> (BigRational, Vec<(UPoly, u32)>, bool) {
        let mut out = Vec::new();
        let mut proven = true;
        for (part, mult) in self.square_free() {
            let (parts, whole) = part.split_square_free(extended);
            proven &= whole;
            for f in parts {
                out.push((f, mult));
            }
        }
        let product_lead = out.iter().fold(BigRational::one(), |acc, (f, m): &(UPoly, u32)| {
            acc * num_traits::pow(f.lead(), *m as usize)
        });
        (self.lead() / product_lead, out, proven)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn check(c: &[i64], degrees: &[(usize, u32)]) {
        let p = UPoly::from_ints(c);
        let (unit, factors) = p.factor();
        let mut product = UPoly::constant(unit);
        for (f, m) in &factors {
            for _ in 0..*m {
                product = product.mul(f);
            }
        }
        assert_eq!(product, p, "{c:?}");
        let mut got: Vec<(usize, u32)> = factors.iter().map(|(f, m)| (f.degree(), *m)).collect();
        got.sort_unstable();
        assert_eq!(got, degrees, "{c:?}: {factors:?}");
    }

    #[test]
    fn factorisation() {
        check(&[6, -5, 1], &[(1, 1), (1, 1)]);
        check(&[1, 2, 1], &[(1, 2)]);
        check(&[1, 0, 1], &[(2, 1)]);
        check(&[-1, 0, 0, 1], &[(1, 1), (2, 1)]);
        check(&[1, 0, 1, 0, 1], &[(2, 1), (2, 1)]);
        check(&[4, 0, 0, 0, 1], &[(2, 1), (2, 1)]);
        check(&[0, 0, -4, 0, 1], &[(1, 1), (1, 1), (1, 2)]);
        check(&[-8, 12, -6, 1], &[(1, 3)]);
        check(&[2, 7, 6], &[(1, 1), (1, 1)]);
        check(&[1, 1, 0, 0, 0, 1], &[(2, 1), (3, 1)]);
    }
}
