//! Forenkling og utvidelse.

use num_traits::{Signed, ToPrimitive};

use crate::enclosure;
use crate::error::{CasError, Result};
use crate::factor;
use crate::mpoly::{self, Gens, MPoly};
use crate::node::{self, Cn, Node};

const MAX_EXPAND_TERMS: usize = 5000;
const MAX_EXPAND_POWER: i64 = 100;
/// Et tall deles ikke på en sum med flere ledd enn dette, og så mange brøker i en sum settes ikke
/// på felles brøkstrek ([`long_product`], [`long_fraction_sum`]).
const LONG_SUM: usize = 10;
/// Så mange ledd kan et tall få når det ganges ut, dersom en av summene har mer enn [`WIDE_SUM`]
/// ledd. Korte summer (`(1 + √5)^30`) kan gå opp i hverandre og ganges ut som før.
const MAX_NUMBER_TERMS: usize = 150;
const WIDE_SUM: usize = 5;

/// Full forenkling.
pub(crate) fn simplify(node: &Node) -> Result<Node> {
    let prepared = inner(node)?;
    let result = outer(&prepared)?;
    let rewritten = identities(&result);
    let result = if rewritten == result { result } else { outer(&rewritten)? };
    if result == Node::Undefined { Err(CasError::Undefined) } else { Ok(result) }
}

/// Forenkle argumentene til funksjoner og eksponenter.
fn inner(node: &Node) -> Result<Node> {
    Ok(match node {
        Node::Func(name, args) => {
            node::func(name, args.iter().map(simplify).collect::<Result<_>>()?)
        }
        Node::Pow(b, x) => {
            let x = if x.as_num().is_some() { (**x).clone() } else { simplify(x)? };
            node::pow(inner(b)?, x)
        }
        Node::Add(t) => node::add(t.iter().map(inner).collect::<Result<_>>()?),
        Node::Mul(f) => node::mul(factorials(f.iter().map(inner).collect::<Result<_>>()?)),
        other => other.clone(),
    })
}

/// Fakulteter i teller og nevner som skiller seg med et lite helt tall, forkortet:
/// `n!/(n − 2)! = n(n − 1)` og `2000!/1998! = 2000·1999`.
fn factorials(mut factors: Vec<Node>) -> Vec<Node> {
    /// Så mange faktorer skrives ut når argumentene er tall, og når de har bokstaver.
    const NUMBERS: i64 = 1000;
    const LETTERS: i64 = 10;
    let factorial = |f: &Node| {
        let (base, power) = match f {
            Node::Pow(b, x) => (&**b, x.as_num()?.clone()),
            other => (other, crate::arith::int(1)),
        };
        let Node::Func(name, args) = base else { return None };
        let whole = power.is_integer().then(|| power.numer().to_i64()).flatten()?;
        (name == "factorial").then(|| Some((args.first()?.clone(), whole)))?
    };
    let found: Vec<(usize, Node, i64)> = factors
        .iter()
        .enumerate()
        .filter_map(|(i, f)| factorial(f).map(|(arg, k)| (i, arg, k)))
        .collect();
    for (i, over, k) in found.iter().filter(|(.., k)| *k > 0) {
        for (j, under, m) in found.iter().filter(|(.., m)| *m < 0) {
            let gap = expand(&node::sub(over.clone(), under.clone())).ok();
            let gap = gap.as_ref().and_then(Node::as_num).filter(|r| r.is_integer());
            let Some(gap) = gap.and_then(|r| r.numer().to_i64()) else {
                continue;
            };
            let most = if over.has_symbols() { LETTERS } else { NUMBERS };
            if gap.abs() > most {
                continue;
            }
            let shared = (*k).min(-m);
            let (low, sign) = if gap > 0 { (under, shared) } else { (over, -shared) };
            let written = node::mul(
                (1..=gap.abs()).map(|s| node::add(vec![low.clone(), node::n(s)])).collect(),
            );
            factors[*i] =
                node::pow(node::func("factorial", vec![over.clone()]), node::n(k - shared));
            factors[*j] =
                node::pow(node::func("factorial", vec![under.clone()]), node::n(m + shared));
            factors.push(node::pow(written, node::n(sign)));
            return factorials(factors);
        }
    }
    factors
}

/// Har uttrykket en nevner som bør samles og forkortes?
fn has_denominator(node: &Node) -> bool {
    match node {
        Node::Pow(b, x) => {
            let negative = x.as_num().is_some_and(Signed::is_negative);
            (negative && !matches!(**b, Node::Num(_))) || has_denominator(b)
        }
        Node::Add(a) | Node::Mul(a) => a.iter().any(has_denominator),
        _ => false,
    }
}

/// Har tallet en potens, et produkt eller en nevner av en lang sum (`S^2` og `1/S` der `S` er en
/// trapessum)? Ganget ut får det tusenvis av ledd, tar sekunder og blir ikke enklere (#230).
fn long_product(node: &Node) -> bool {
    let terms = |x: &Node| if let Node::Add(t) = x { t.len() } else { 1 };
    let many = || estimate(node) > MAX_NUMBER_TERMS;
    match node {
        Node::Add(t) => t.iter().any(long_product),
        Node::Mul(f) => {
            let wide =
                |x: &Node| if let Node::Pow(b, _) = x { terms(b) } else { terms(x) } > WIDE_SUM;
            f.iter().any(long_product) || f.iter().any(wide) && many()
        }
        Node::Pow(b, x) => {
            let divisor = x.as_num().is_some_and(Signed::is_negative);
            long_product(b) || divisor && terms(b) > LONG_SUM || terms(b) > WIDE_SUM && many()
        }
        _ => false,
    }
}

/// En lang sum av brøker med hver sin nevner (`1/ln(2) + 1/ln(3) + …`), der leddene er forenklet
/// hver for seg. På felles brøkstrek ville den fått alle nevnerne ganget sammen.
fn long_fraction_sum(node: &Node) -> Result<Option<Node>> {
    let many = |x: &Node| matches!(x, Node::Add(t) if t.iter().filter(|x| has_denominator(x)).count() > LONG_SUM);
    let Node::Add(terms) = node else { return Ok(None) };
    if !many(node) {
        return Ok(None);
    }
    let sum = node::add(terms.iter().map(outer).collect::<Result<_>>()?);
    if many(&sum) { Ok(Some(sum)) } else { outer(&sum).map(Some) }
}

/// Har uttrykket en nevner der leddene nuller ut hverandre? Den kan være 0 og må regnes ut.
fn uncertain_divisor(node: &Node) -> bool {
    node.any(&|x| {
        matches!(x, Node::Pow(b, x) if x.as_num().is_some_and(Signed::is_negative)
            && crate::numeric::cancels(b))
    })
}

fn outer(node: &Node) -> Result<Node> {
    let number = !node.has_symbols();
    let denominator = has_denominator(node);
    let keeps = || number && !(denominator && uncertain_divisor(node));
    if number {
        if long_product(node) && keeps() {
            return Ok(node.clone());
        }
        if let Some(sum) = long_fraction_sum(node)? {
            return Ok(sum);
        }
    }
    let sum = matches!(node, Node::Add(_)) || number && node.any(&|x| matches!(x, Node::Add(_)));
    if !denominator && !sum {
        return Ok(node.clone());
    }
    match rational(node) {
        // For store uttrykk beholdes slik de er.
        Err(CasError::TooLarge) if !denominator || keeps() => Ok(node.clone()),
        other => other,
    }
}

/// Samle til én forkortet brøk.
pub(crate) fn rational(node: &Node) -> Result<Node> {
    if !expansion_is_small(node) {
        return Err(CasError::TooLarge);
    }
    let mut gens = Gens::new(false);
    gens.seed(node);
    let rat = mpoly::to_rat(node, &mut gens)?.cancel()?.rationalize(&gens)?;
    let mut shown = present(&rat, &gens)?;
    // Den korteste av dem: `(x + 1)^(3/2)` skal ikke bli `x*sqrt(x + 1) + sqrt(x + 1)`.
    match rat.without_root_powers(&mut gens) {
        Ok(others) => {
            for rat in others {
                let other = present(&rat, &gens)?;
                if other.size() < shown.size() {
                    shown = other;
                }
            }
        }
        Err(CasError::Undefined) => return Err(CasError::Undefined),
        Err(_) => {}
    }
    Ok(shown)
}

fn present(rat: &mpoly::Rat, gens: &Gens) -> Result<Node> {
    let numerator = rat.n.to_node(gens);
    if rat.d == MPoly::one() {
        return Ok(numerator);
    }
    // Ett ledd er ferdig faktorisert, uansett grad: `abs(x − 1)^(−199/100)` er generatoren
    // `abs(x − 1)^(1/100)` i 199. potens.
    if rat.d.0.len() == 1 {
        let denominator = rat.d.to_node(gens);
        return Ok(node::mul(vec![numerator, node::pow(denominator, node::n(-1))]));
    }
    let (unit, factors) = factor::factor_mpoly(&rat.d)?;
    let repeated = factors.iter().any(|(_, m)| *m > 1);
    let denominator = if repeated {
        let mut parts = vec![node::num(unit)];
        for (f, m) in &factors {
            parts.push(node::pow(f.to_node(gens), node::n(i64::from(*m))));
        }
        node::mul(parts)
    } else {
        rat.d.to_node(gens)
    };
    Ok(node::mul(vec![numerator, node::pow(denominator, node::n(-1))]))
}

/// Anslå antall ledd etter utmultiplisering.
fn estimate(node: &Node) -> usize {
    match node {
        Node::Add(t) => t.iter().map(estimate).fold(0, usize::saturating_add),
        Node::Mul(f) => f.iter().map(estimate).fold(1, usize::saturating_mul),
        Node::Pow(b, x) => {
            let terms = estimate(b);
            match x.as_num().filter(|r| r.is_integer()).and_then(|r| r.numer().abs().to_usize()) {
                Some(k) if terms > 1 => {
                    // Antall monomer i (t1 + … + tm)^k er binomialkoeffisienten (m+k-1 over k).
                    let mut c: usize = 1;
                    for i in 1..terms.min(50) {
                        c = c.saturating_mul(k.saturating_add(i)) / i;
                        if c > MAX_EXPAND_TERMS {
                            break;
                        }
                    }
                    c
                }
                _ => 1,
            }
        }
        _ => 1,
    }
}

fn expansion_is_small(node: &Node) -> bool {
    estimate(node) <= MAX_EXPAND_TERMS
}

/// Pytagoreiske identiteter og `sin/cos = tan`.
fn identities(node: &Node) -> Node {
    let node = node.map(&mut |c| identities(c));
    match &node {
        Node::Add(terms) => pythagoras(terms).unwrap_or(node),
        Node::Mul(factors) => tangent(factors).unwrap_or(node),
        _ => node,
    }
}

/// Finn `f(u)^k` med `k >= 2` blant faktorene i et ledd og del leddet i resten og `u`.
fn square_factor(term: &Node, name: &str) -> Vec<(Node, Node)> {
    let factors: Vec<&Node> = match term {
        Node::Mul(f) => f.iter().collect(),
        other => vec![other],
    };
    let mut out = Vec::new();
    for f in factors {
        if let Node::Pow(b, x) = f
            && let Node::Func(n, args) = &**b
            && args.len() == 1
            && let (n, arg) = square_angle(n, &args[0])
            && n == name
            && x.as_num().is_some_and(|r| r.is_integer() && *r >= crate::arith::int(2))
        {
            let rest = node::mul(vec![term.clone(), node::pow((**b).clone(), node::n(-2))]);
            out.push((rest, arg));
        }
    }
    out
}

/// Kvadratet `sin(k·π)²` eller `cos(k·π)²` skrevet med en vinkel i `[0, π/4]`: kvadratet har
/// periode π, er symmetrisk om π/2, og `sin(π/2 − v)² = cos(v)²`. Da kjenner `pythagoras` igjen
/// `sin(110°)² + cos(70°)²` og `sin(20°)² + sin(70°)²` (KR12). Andre argumenter står som de er.
fn square_angle<'a>(name: &'a str, arg: &Node) -> (&'a str, Node) {
    let Some(k) = (matches!(name, "sin" | "cos")).then(|| node::pi_multiple(arg)).flatten() else {
        return (name, arg.clone());
    };
    let half = crate::arith::frac(1, 2);
    let quarter = crate::arith::frac(1, 4);
    let mut k = &k - k.floor();
    if k > half {
        k = crate::arith::int(1) - k;
    }
    let mut name = name;
    if k > quarter {
        k = half - k;
        name = if name == "sin" { "cos" } else { "sin" };
    }
    (name, node::mul(vec![node::num(k), node::pi()]))
}

fn pythagoras(terms: &[Node]) -> Option<Node> {
    let mut terms = terms.to_vec();
    let mut changed = false;
    'search: for _ in 0..20 {
        for (i, term) in terms.iter().enumerate() {
            for (rest, arg) in square_factor(term, "sin") {
                // M·sin² + M·cos² = M
                for (j, other) in terms.iter().enumerate() {
                    if i == j {
                        continue;
                    }
                    let matches =
                        square_factor(other, "cos").into_iter().any(|(r, a)| r == rest && a == arg);
                    if matches {
                        replace_two(&mut terms, i, j, rest);
                        changed = true;
                        continue 'search;
                    }
                }
            }
        }
        // M − M·sin² = M·cos²
        for (name, partner) in [("sin", "cos"), ("cos", "sin")] {
            for (i, term) in terms.iter().enumerate() {
                for (rest, arg) in square_factor(term, name) {
                    let wanted = node::neg(rest);
                    if let Some(j) = terms.iter().position(|t| *t == wanted) {
                        let square = node::pow(node::func1(partner, arg), node::n(2));
                        let combined = node::mul(vec![wanted, square]);
                        replace_two(&mut terms, i, j, combined);
                        changed = true;
                        continue 'search;
                    }
                }
            }
        }
        break;
    }
    changed.then(|| node::add(terms))
}

fn replace_two(terms: &mut Vec<Node>, i: usize, j: usize, new: Node) {
    terms.remove(i.max(j));
    terms.remove(i.min(j));
    terms.push(new);
}

fn tangent(factors: &[Node]) -> Option<Node> {
    for f in factors {
        let Node::Pow(b, x) = f else { continue };
        let Node::Func(name, args) = &**b else { continue };
        if name != "cos" || **x != node::n(-1) {
            continue;
        }
        let sine = Node::Func("sin".into(), args.clone());
        if factors.contains(&sine) {
            let mut rest: Vec<Node> =
                factors.iter().filter(|g| *g != f && **g != sine).cloned().collect();
            rest.push(Node::Func("tan".into(), args.clone()));
            return Some(node::mul(rest));
        }
    }
    None
}

/// Multipliser ut alle parenteser.
pub(crate) fn expand(node: &Node) -> Result<Node> {
    let terms = expanded_terms(node)?;
    let result = node::add(terms);
    if result == Node::Undefined { Err(CasError::Undefined) } else { Ok(result) }
}

fn terms_of(node: Node) -> Vec<Node> {
    match node {
        Node::Add(t) => t,
        other => vec![other],
    }
}

fn product(a: &[Node], b: &[Node]) -> Result<Vec<Node>> {
    if a.len().saturating_mul(b.len()) > MAX_EXPAND_TERMS * 4 {
        return Err(CasError::TooLarge);
    }
    let mut out = Vec::with_capacity(a.len() * b.len());
    for x in a {
        for y in b {
            out.push(node::mul(vec![x.clone(), y.clone()]));
        }
    }
    let out = terms_of(node::add(out));
    if out.len() > MAX_EXPAND_TERMS { Err(CasError::TooLarge) } else { Ok(out) }
}

fn expanded_terms(node: &Node) -> Result<Vec<Node>> {
    Ok(match node {
        Node::Add(t) => {
            let mut out = Vec::new();
            for term in t {
                out.extend(expanded_terms(term)?);
            }
            terms_of(node::add(out))
        }
        Node::Mul(f) => {
            let mut acc = vec![node::n(1)];
            for factor in f {
                let terms = expanded_terms(factor)?;
                acc = product(&acc, &terms)?;
            }
            // Produkter kan gi nye parenteser, f.eks. √(x+1)·√(x+1).
            acc
        }
        Node::Pow(b, x) => {
            let k = x.as_num().filter(|r| r.is_integer()).and_then(|r| r.numer().to_i64());
            match k {
                Some(k) if k.abs() <= MAX_EXPAND_POWER => {
                    let base = expanded_terms(b)?;
                    if base.len() == 1 {
                        return Ok(terms_of(node::pow(base[0].clone(), node::n(k))));
                    }
                    if !expansion_is_small(&node::pow(node::add(base.clone()), node::n(k.abs()))) {
                        return Err(CasError::TooLarge);
                    }
                    let mut acc = vec![node::n(1)];
                    for _ in 0..k.unsigned_abs() {
                        acc = product(&acc, &base)?;
                    }
                    if k < 0 { vec![node::pow(node::add(acc), node::n(-1))] } else { acc }
                }
                _ => {
                    let base = node::add(expanded_terms(b)?);
                    let exp = node::add(expanded_terms(x)?);
                    // (a + b)^(5/2) = (a + b)^2 · √(a + b) lar vi stå.
                    terms_of(node::pow(base, exp))
                }
            }
        }
        Node::Func(name, args) => {
            let args = args.iter().map(expand).collect::<Result<Vec<_>>>()?;
            terms_of(node::func(name, args))
        }
        other => vec![other.clone()],
    })
}

/// Er uttrykket identisk null?
pub(crate) fn is_zero(node: &Node) -> bool {
    if node.is_zero() {
        return true;
    }
    match simplify(node) {
        Ok(s) => s.is_zero() || expand(&s).and_then(|e| simplify(&e)).is_ok_and(|e| e.is_zero()),
        Err(_) => false,
    }
}

/// Tegnet til et konstant uttrykk, `None` når det ikke kan avgjøres.
pub(crate) fn sign(node: &Node) -> Option<i8> {
    if let Some(r) = node.as_num() {
        return Some(if r.is_positive() {
            1
        } else if r.is_negative() {
            -1
        } else {
            0
        });
    }
    if node.has_symbols() || node.any(&|x| matches!(x, Node::Const(Cn::I))) {
        return None;
    }
    match crate::numeric::reliable(node) {
        crate::numeric::Value::Good(v) if v.is_finite() && v.abs() >= 1e-11 => {
            Some(if v > 0.0 { 1 } else { -1 })
        }
        crate::numeric::Value::Failed => None,
        _ if is_zero(node) => Some(0),
        _ => enclosure::sign(node),
    }
}

/// Tegnet til et konstant uttrykk, bare når det kan stoles på: eksakte tall, bevist null, eller en
/// tallverdi der leddene ikke nuller ut hverandre. Ellers `None`. Brukes når svaret er sant eller
/// usant, der et avrundingsgjetn ikke duger.
pub(crate) fn sign_proven(node: &Node) -> Option<i8> {
    if node.as_num().is_some() {
        return sign(node);
    }
    if node.has_symbols() || node.any(&|x| matches!(x, Node::Const(Cn::I))) {
        return None;
    }
    // `-3·e^(-4000)` er 0 i flyttall, men formen viser fortegnet.
    let (coeff, rest) = node::split_coeff(node);
    if crate::sign::is_positive(&rest) {
        return sign(&node::num(coeff));
    }
    match crate::numeric::reliable(node) {
        crate::numeric::Value::Good(v) if v != 0.0 => Some(if v > 0.0 { 1 } else { -1 }),
        _ if is_zero(node) => Some(0),
        _ => enclosure::sign(node),
    }
}
