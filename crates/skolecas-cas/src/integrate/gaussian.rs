//! Uegentlige integraler av `P(x)·e^(−a x² + b x + c)` med `a > 0`: normalfordelingen og dens
//! momenter. Over hele tallinja (`−∞` til `∞`) for alle `b`, og over `[0, ∞)` eller `(−∞, 0]` når
//! `b = 0`. Det finnes ingen elementær antiderivert, så svaret regnes fra momentene
//! `∫ t^j e^(−a t²) dt` etter at kvadratet er fullført. Grensene med endelige verdier (`erf`) dekkes ikke.

use super::*;

/// Høyeste grad i polynomfaktoren.
const MAX_DEGREE: usize = 12;

/// Er `n` et endelig tall som aldri er null (for alle verdier symbolene kan ha der uttrykket er
/// definert)? Tall, `π`, `e`, negative potenser og produkter av dem.
fn finite_nonzero(n: &Node) -> bool {
    match n {
        Node::Num(r) => !r.is_zero(),
        Node::Const(c) => matches!(c, node::Cn::Pi | node::Cn::E),
        Node::Mul(f) => f.iter().all(finite_nonzero),
        Node::Pow(b, e) => {
            e.as_num().is_some_and(Signed::is_negative)
                || (finite_nonzero(b) && e.as_num().is_some())
        }
        _ => false,
    }
}

/// Er `a` bevist større enn null?
fn positive(a: &Node) -> bool {
    let none = crate::condition::Assumptions::new();
    crate::sign::positive(a, &none) || (crate::sign::nonneg(a, &none) && finite_nonzero(a))
}

/// Koeffisientene til `r` som polynom i `x` (lavest grad først).
fn coefficients(r: &Node, x: &str) -> Option<Vec<Node>> {
    if !methods::is_polynomial(r, x) {
        return None;
    }
    let mut out = Vec::new();
    let mut derivative = simplify(r).ok()?;
    let mut factorial = 1_i64;
    for k in 0..=MAX_DEGREE as i64 {
        if simplify::is_zero(&derivative) {
            return Some(out);
        }
        if k > 0 {
            factorial *= k;
        }
        let at_zero = simplify(&derivative.subs(x, &node::n(0))).ok()?;
        out.push(simplify(&node::div(at_zero, node::n(factorial))).ok()?);
        derivative = simplify(&differentiate(&derivative, x).ok()?).ok()?;
    }
    None
}

/// `(j − 1)!!` for partall `j`.
fn double_factorial(j: usize) -> i64 {
    (1..j as i64).step_by(2).product()
}

fn binomial(n: usize, k: usize) -> i64 {
    (0..k as i64).fold(1, |acc, i| acc * (n as i64 - i) / (i + 1))
}

/// Ett ledd `P(x)·e^(E(x))`. `side` er 0 over hele tallinja, `1` over `[0, ∞)` og `-1` over
/// `(−∞, 0]`.
fn term(f: &Node, x: &str, side: i32) -> Option<Node> {
    let factors = match f {
        Node::Mul(v) => v.clone(),
        other => vec![other.clone()],
    };
    let (exponentials, rest): (Vec<Node>, Vec<Node>) =
        factors.into_iter().partition(|g| matches!(g, Node::Pow(b, _) if **b == node::e()));
    if exponentials.is_empty() {
        return None;
    }
    let exponent = node::add(
        exponentials
            .iter()
            .filter_map(|g| match g {
                Node::Pow(_, e) => Some((**e).clone()),
                _ => None,
            })
            .collect(),
    );
    let first = simplify(&differentiate(&exponent, x).ok()?).ok()?;
    let second = simplify(&differentiate(&first, x).ok()?).ok()?;
    if second.depends_on(x) || simplify::is_zero(&second) {
        return None;
    }
    // E = α x² + β x + γ.
    let alpha = simplify(&node::div(second, node::n(2))).ok()?;
    let beta = simplify(&first.subs(x, &node::n(0))).ok()?;
    let gamma = simplify(&exponent.subs(x, &node::n(0))).ok()?;
    let a = simplify(&node::neg(alpha)).ok()?;
    if !positive(&a) {
        return None;
    }
    let p = coefficients(&node::mul(rest), x)?;
    let two_a = node::mul(vec![node::n(2), a.clone()]);
    let pi = node::pi();
    let value = if side == 0 {
        let m = node::div(beta.clone(), two_a.clone());
        let shift = node::div(node::pow(beta, node::n(2)), node::mul(vec![node::n(4), a.clone()]));
        let mut sum = Vec::new();
        for (k, pk) in p.iter().enumerate() {
            for j in (0..=k).step_by(2) {
                sum.push(node::mul(vec![
                    pk.clone(),
                    node::n(binomial(k, j) * double_factorial(j)),
                    node::pow(m.clone(), node::n((k - j) as i64)),
                    node::pow(two_a.clone(), node::ratio(-(j as i64), 2)),
                ]));
            }
        }
        node::mul(vec![
            node::pow(node::e(), node::add(vec![gamma, shift])),
            node::sqrt(node::div(pi, a)),
            node::add(sum),
        ])
    } else {
        if !simplify::is_zero(&beta) {
            return None;
        }
        let mut sum = Vec::new();
        for (k, pk) in p.iter().enumerate() {
            let sign = if side < 0 && k % 2 == 1 { -1 } else { 1 };
            let moment = if k % 2 == 0 {
                node::mul(vec![
                    node::ratio(double_factorial(k), 1 << (k / 2 + 1)),
                    node::sqrt(pi.clone()),
                ])
            } else {
                let half: i64 = (1..=(k as i64 - 1) / 2).product();
                node::ratio(half, 2)
            };
            sum.push(node::mul(vec![
                node::n(sign),
                pk.clone(),
                moment,
                node::pow(a.clone(), node::ratio(-(k as i64 + 1), 2)),
            ]));
        }
        node::mul(vec![node::pow(node::e(), gamma), node::add(sum)])
    };
    simplify(&value).ok()
}

/// Integralet av `f` fra `a` til `b` når minst en grense er uendelig og `f` er en sum av ledd
/// `P(x)·e^(−a x² + b x + c)`. `None` når formen ikke passer.
pub(super) fn improper(f: &Node, x: &str, a: &Node, b: &Node) -> Option<Node> {
    let sign_of = |n: &Node| -> Option<i32> {
        let (c, rest) = node::split_coeff(n);
        (rest == node::inf()).then(|| if c.is_negative() { -1 } else { 1 })
    };
    let side = match (sign_of(a), sign_of(b)) {
        (Some(-1), Some(1)) => 0,
        (Some(1), Some(-1)) => 0,
        (None, Some(1)) if a.is_zero() => 1,
        (Some(-1), None) if b.is_zero() => -1,
        (Some(1), None) if b.is_zero() => 1,
        (None, Some(-1)) if a.is_zero() => -1,
        _ => return None,
    };
    // Overgangen mot grensene i feil rekkefølge snur fortegnet.
    let reversed = matches!((sign_of(a), sign_of(b)), (Some(1), _) | (_, Some(-1)));
    let terms = match f {
        Node::Add(t) => t.clone(),
        other => vec![other.clone()],
    };
    let parts = terms.iter().map(|t| term(t, x, side)).collect::<Option<Vec<_>>>()?;
    let total = node::add(parts);
    simplify(&if reversed { node::neg(total) } else { total }).ok()
}
