//! Summer i kanonisk form.

use super::*;

/// Sum i kanonisk form.
pub(crate) fn add(terms: Vec<Node>) -> Node {
    let mut flat = Vec::with_capacity(terms.len());
    let mut stack: Vec<Node> = terms.into_iter().rev().collect();
    while let Some(t) = stack.pop() {
        match t {
            Node::Add(inner) => stack.extend(inner.into_iter().rev()),
            Node::Undefined => return Node::Undefined,
            other => flat.push(other),
        }
    }
    let mut infinity: Option<bool> = None;
    let mut map: BTreeMap<Node, BigRational> = BTreeMap::new();
    for t in flat {
        let (c, rest) = split_coeff(&t);
        if rest == inf() {
            let positive = c.is_positive();
            if infinity.is_some_and(|p| p != positive) {
                return Node::Undefined;
            }
            infinity = Some(positive);
            continue;
        }
        let (c, rest) = opposite_power_in(&map, c, rest);
        *map.entry(rest).or_insert_with(BigRational::zero) += c;
    }
    // Ledd som inneholder ∞ uten å være `c·∞` (`x·∞`), har ukjent verdi og kan ikke nulle
    // hverandre ut eller slukes av `∞`.
    if map.iter().any(|(r, c)| c.is_zero() && has_infinity(r)) {
        return Node::Undefined;
    }
    if let Some(positive) = infinity {
        let big = if positive { inf() } else { Node::Mul(vec![n(-1), inf()]) };
        map.retain(|r, _| has_infinity(r));
        if map.is_empty() {
            return big;
        }
        map.insert(inf(), int(if positive { 1 } else { -1 }));
    }
    merge_angles(&mut map);
    merge_logs(&mut map);
    let mut out: Vec<Node> =
        map.into_iter().filter(|(_, c)| !c.is_zero()).map(|(r, c)| make_term(c, r)).collect();
    match out.len() {
        // Ingen ledd gir 0, ett ledd gir leddet selv.
        0 | 1 => out.pop().unwrap_or_else(|| n(0)),
        _ => {
            out.sort();
            Node::Add(out)
        }
    }
}

/// Leddet med hver `sin(k·π)`, `cos(k·π)` og `tan(k·π)` skrevet med vinkelen i første kvadrant, og
/// om fortegnet skifter. Det siste er leddet med vinkelen under 45° (`cos(7π/18)` er
/// `sin(π/9)`), likt for ledd med samme verdi. `None` uten slike faktorer.
fn first_quadrant(term: &Node) -> Option<(Node, bool, Node)> {
    let factors = match term {
        Node::Mul(f) => f.as_slice(),
        one => std::slice::from_ref(one),
    };
    let trigonometric = |f: &Node| {
        let base = if let Node::Pow(b, _) = f { b } else { f };
        matches!(base, Node::Func(name, _) if matches!(&**name, "sin" | "cos" | "tan"))
    };
    if !factors.iter().any(trigonometric) {
        return None;
    }
    let (mut negative, mut found) = (false, false);
    let (mut shown, mut key) = (Vec::new(), Vec::new());
    for f in factors {
        let (base, k) = match f {
            Node::Pow(b, k) => {
                (&**b, k.as_num().filter(|k| k.is_integer()).map(BigRational::numer))
            }
            other => (other, Some(&BigInt::one())),
        };
        let angle = match base {
            Node::Func(name, args) if args.len() == 1 && k.is_some() => pi_multiple(&args[0])
                .and_then(|turn| functions::first_quadrant(name, &turn).map(|q| (name, q))),
            _ => None,
        };
        let (Some((name, (minus, turn))), Some(k)) = (angle, k) else {
            shown.push(f.clone());
            key.push(f.clone());
            continue;
        };
        found = true;
        negative ^= minus && k.is_odd();
        let written = |name: &str, turn: BigRational| {
            pow(Node::Func(name.into(), vec![mul(vec![num(turn), pi()])]), num(k.clone().into()))
        };
        shown.push(written(name, turn.clone()));
        key.push(match &**name {
            "sin" if turn > frac(1, 4) => written("cos", frac(1, 2) - turn),
            "cos" if turn > frac(1, 4) => written("sin", frac(1, 2) - turn),
            _ => written(name, turn),
        });
    }
    found.then(|| (mul(shown), negative, mul(key)))
}

/// Ledd som er like fordi vinklene er det (`sin(8π/7) = −sin(π/7)`, `cos(70°) = sin(20°)`), slås
/// sammen, med vinkelen i første kvadrant (#245). Et ledd som ikke møter et annet, står som det er.
fn merge_angles(map: &mut BTreeMap<Node, BigRational>) {
    if map.len() < 2 {
        return;
    }
    let mut same: BTreeMap<Node, Vec<(Node, Node, bool)>> = BTreeMap::new();
    for term in map.keys() {
        if let Some((shown, negative, key)) = first_quadrant(term) {
            same.entry(key).or_default().push((term.clone(), shown, negative));
        }
    }
    for group in same.into_values().filter(|g| g.len() > 1) {
        let mut sum = BigRational::zero();
        let mut written = None;
        for (term, shown, negative) in group {
            let c = map.remove(&term).unwrap_or_else(BigRational::zero);
            sum += if negative { -c } else { c };
            written.get_or_insert(shown);
        }
        if let Some(term) = written {
            *map.entry(term).or_insert_with(BigRational::zero) += sum;
        }
    }
}

/// Største tall (i bits) i en logaritme [`merge_logs`] faktoriserer.
const MAX_LOG_BITS: u64 = 64;

/// Logaritmer av tall med samme grunntall som til sammen er et brøktall, regnes ut: `lg(5) + lg(20)`
/// er 2 og `ln(6) − ln(2) − ln(3)` er 0. Blir summen fortsatt en logaritme (`ln(2) + ln(3)`), står
/// leddene som de er; dem slår bare `Forenkle` sammen (`crate::combine`).
fn merge_logs(map: &mut BTreeMap<Node, BigRational>) {
    fn parts(term: &Node) -> Option<(Node, &BigRational)> {
        let Node::Func(name, args) = term else { return None };
        let (base, value) = match (name.as_str(), args.as_slice()) {
            ("ln", [x]) => (e(), x),
            ("lg", [x]) => (n(10), x),
            // Et grunntall med en variabel er kanskje ikke gyldig: `log(-x² - 1, 2)` finnes ikke.
            ("log", [base, x]) if base.as_num().is_some_and(Signed::is_positive) => {
                (base.clone(), x)
            }
            _ => return None,
        };
        let value = value.as_num().filter(|v| v.is_positive())?;
        (value.numer().bits().max(value.denom().bits()) <= MAX_LOG_BITS).then_some((base, value))
    }
    let mut same: BTreeMap<Node, Vec<Node>> = BTreeMap::new();
    for term in map.keys() {
        if let Some((base, _)) = parts(term) {
            same.entry(base).or_default().push(term.clone());
        }
    }
    for (base, group) in same.into_iter().filter(|(_, g)| g.len() > 1) {
        // Eksponenten til hver primfaktor i `p₁^k₁ · p₂^k₂ ⋯`.
        let mut exponents: BTreeMap<BigInt, BigRational> = BTreeMap::new();
        for term in &group {
            let (Some((_, value)), Some(k)) = (parts(term), map.get(term)) else { continue };
            for (prime, count) in arith::prime_exponents(value) {
                *exponents.entry(prime).or_insert_with(BigRational::zero) += k * int(count);
            }
        }
        exponents.retain(|_, k| !k.is_zero());
        // Potensen av grunntallet produktet er.
        let sum = if exponents.is_empty() {
            Some(BigRational::zero())
        } else {
            base.as_num().filter(|b| b.is_positive()).and_then(|b| {
                let of_base = arith::prime_exponents(b);
                let (prime, count) = of_base.iter().next()?;
                let power = exponents.get(prime)? / int(*count);
                let same = of_base.len() == exponents.len()
                    && of_base.iter().all(|(p, i)| exponents.get(p) == Some(&(&power * int(*i))));
                same.then_some(power)
            })
        };
        if let Some(sum) = sum {
            map.retain(|term, _| !group.contains(term));
            *map.entry(n(1)).or_insert_with(BigRational::zero) += sum;
        }
    }
}

/// `(b − a)^k` når `(a − b)^k` allerede står i summen, skrevet som det leddet: like for partall
/// `k`, med motsatt fortegn for oddetall. Så `(π − 2)² + (2 − π)²` blir `2(π − 2)²` (#95). Den
/// skrivemåten som kom først, beholdes.
fn opposite_power_in(
    map: &BTreeMap<Node, BigRational>,
    c: BigRational,
    rest: Node,
) -> (BigRational, Node) {
    let Node::Pow(b, e) = &rest else { return (c, rest) };
    let (Node::Add(terms), Some(k)) = (&**b, e.as_num().filter(|k| k.is_integer())) else {
        return (c, rest);
    };
    if map.contains_key(&rest) {
        return (c, rest);
    }
    let opposite = add(terms.iter().map(|t| mul(vec![n(-1), t.clone()])).collect());
    let flipped = Node::Pow(Box::new(opposite), e.clone());
    if !map.contains_key(&flipped) {
        return (c, rest);
    }
    let odd = k.numer().is_odd();
    (if odd { -c } else { c }, flipped)
}
