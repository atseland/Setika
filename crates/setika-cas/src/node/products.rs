//! Produkter i kanonisk form.

use super::*;

pub(super) fn is_radical_number(base: &Node, exp: &Node) -> Option<(BigInt, BigInt, u32)> {
    let (Node::Num(b), Node::Num(x)) = (base, exp) else { return None };
    if x.is_integer() || !b.is_integer() || !b.is_positive() {
        return None;
    }
    Some((b.numer().clone(), x.numer().clone(), x.denom().to_u32()?))
}

/// `4^(1/3)` er `2^(2/3)`: da samles den med de andre røttene av 2, og `√2·4^(1/3)·32^(1/6)` er 4.
fn as_smallest_base(base: Node, exp: Node) -> (Node, Node) {
    if is_radical_number(&base, &exp).is_none() {
        return (base, exp);
    }
    match base.as_num().and_then(arith::perfect_power) {
        Some((root, k)) => (num(root), mul(vec![n(k), exp])),
        None => (base, exp),
    }
}

/// Legg faktorene i et delprodukt til resultatet, med tallene samlet i koeffisienten.
pub(super) fn absorb(factors: Vec<Node>, coeff: &mut BigRational, out: &mut Vec<Node>) {
    for f in factors {
        match f {
            Node::Num(r) => *coeff *= r,
            other => out.push(other),
        }
    }
}

/// Produkt i kanonisk form.
pub(crate) fn mul(factors: Vec<Node>) -> Node {
    mul_depth(factors, 0)
}

/// `lg(8)/lg(2)` er 3: `lg` av to potenser av samme tall går opp i hverandre når eksponentene er
/// motsatte. `ln` skrives alltid som `k·ln(q)` og trenger det ikke; `lg(8)` alene står.
fn cancel_lg(bases: &mut BTreeMap<Node, Vec<Node>>, coeff: &mut BigRational) {
    let power = |n: &Node| -> Option<(BigRational, i64)> {
        let Node::Func(name, args) = n else { return None };
        let [Node::Num(p)] = args.as_slice() else { return None };
        if name != "lg" || !p.is_positive() || p.is_one() {
            return None;
        }
        let (q, k) = arith::perfect_power(p).unwrap_or_else(|| (p.clone(), 1));
        Some(if q < BigRational::one() { (q.recip(), -k) } else { (q, k) })
    };
    let whole = |x: &[Node]| match x {
        [only] => only.as_num().filter(|r| r.is_integer())?.to_integer().to_i32(),
        _ => None,
    };
    let mut logs: Vec<(Node, BigRational, i64, i32)> = Vec::new();
    for (node, x) in bases.iter() {
        if let (Some((q, k)), Some(e)) = (power(node), whole(x)) {
            logs.push((node.clone(), q, k, e));
        }
    }
    while let Some((node, q, k, e)) = logs.pop() {
        let Some(at) = logs.iter().position(|(_, p, _, f)| *p == q && *f == -e) else { continue };
        let (other, _, j, _) = logs.swap_remove(at);
        *coeff *= BigRational::new(k.into(), j.into()).pow(e);
        bases.remove(&node);
        bases.remove(&other);
    }
}

pub(super) fn mul_depth(factors: Vec<Node>, depth: u8) -> Node {
    let mut coeff = BigRational::one();
    let mut bases: BTreeMap<Node, Vec<Node>> = BTreeMap::new();
    let mut infinite = false;
    let mut stack: Vec<Node> = factors.into_iter().rev().collect();
    while let Some(f) = stack.pop() {
        match f {
            Node::Mul(inner) => stack.extend(inner.into_iter().rev()),
            Node::Undefined => return Node::Undefined,
            Node::Num(r) => coeff *= r,
            Node::Const(Cn::Inf) => infinite = true,
            Node::Pow(b, x) => {
                let (b, x) = as_smallest_base(*b, *x);
                bases.entry(b).or_default().push(x);
            }
            other => bases.entry(other).or_default().push(n(1)),
        }
    }
    if infinite {
        if coeff.is_zero() {
            return Node::Undefined;
        }
        let known =
            bases.iter().all(|(b, x)| is_positive(b) && x.iter().all(|k| k.as_num().is_some()));
        if known {
            let s = if coeff.is_negative() { -1 } else { 1 };
            return if s == 1 { inf() } else { Node::Mul(vec![n(-1), inf()]) };
        }
    }
    if coeff.is_zero() {
        return n(0);
    }
    let bits = coeff.numer().bits() + coeff.denom().bits();
    if bits > MAX_COEFFICIENT_BITS || crate::budget::charge(1 + bits / 4096) {
        crate::budget::exhaust();
        return Node::Undefined;
    }
    if infinite {
        // Fortegnet er ukjent: behold produktet slik det er.
        bases.entry(Node::Const(Cn::Inf)).or_default().push(n(1));
    }
    cancel_lg(&mut bases, &mut coeff);
    let mut out: Vec<Node> = Vec::new();
    // Tallrøtter med samme rotindeks slås sammen: √2·√3 = √6.
    let mut radicals: BTreeMap<u32, Vec<(BigInt, BigInt)>> = BTreeMap::new();
    let mut again = false;
    for (base, exps) in bases {
        let exponent = match <[Node; 1]>::try_from(exps) {
            Ok([only]) => only,
            Err(exps) => add(exps),
        };
        let p = pow(base, exponent);
        match p {
            Node::Undefined => return Node::Undefined,
            Node::Num(r) => coeff *= r,
            Node::Mul(inner) => {
                again = true;
                absorb(inner, &mut coeff, &mut out);
            }
            Node::Pow(b, x) => match is_radical_number(&b, &x) {
                Some((base, p, q)) => radicals.entry(q).or_default().push((base, p)),
                None => out.push(Node::Pow(b, x)),
            },
            other => out.push(other),
        }
    }
    for (q, list) in radicals {
        if list.len() == 1 {
            let (b, p) = &list[0];
            out.push(Node::Pow(
                Box::new(num(BigRational::from_integer(b.clone()))),
                Box::new(num(BigRational::new(p.clone(), BigInt::from(q)))),
            ));
            continue;
        }
        let mut product = BigInt::one();
        for (b, p) in &list {
            let p = p.to_usize().unwrap_or(1);
            product *= num_traits::pow(b.clone(), p);
        }
        let merged = pow(num(BigRational::from_integer(product)), ratio(1, i64::from(q)));
        match merged {
            Node::Num(r) => coeff *= r,
            Node::Mul(inner) => {
                again = true;
                absorb(inner, &mut coeff, &mut out);
            }
            other => out.push(other),
        }
    }
    if again && depth < 4 {
        out.push(Node::Num(coeff));
        return mul_depth(out, depth + 1);
    }
    if coeff.is_zero() {
        return n(0);
    }
    out.sort();
    if out.is_empty() {
        return Node::Num(coeff);
    }
    if out.len() == 1 {
        if coeff.is_one()
            && let Some(only) = out.pop()
        {
            return only;
        }
        // Et tall ganger en sum ganges inn: 2(x + 1) = 2x + 2.
        if let Node::Add(terms) = &out[0] {
            let c = Node::Num(coeff);
            return add(terms.iter().map(|t| mul(vec![c.clone(), t.clone()])).collect());
        }
    }
    if !coeff.is_one() {
        out.insert(0, Node::Num(coeff));
    }
    Node::Mul(out)
}
