//! Trigonometriske integrander: potenser og produkter av `sin`, `cos` og `tan`, også ganget med et
//! polynom eller en eksponentialfunksjon.

use super::*;

/// Største potens en metode her går løs på.
const MAX_POWER: i64 = 25;

/// Største antall faktorer `sin` og `cos` som skrives som en sum. Hver faktor dobler antall ledd.
const MAX_FACTORS: i64 = 8;

/// `sin(u)^m·cos(u)^n·…` som liste av funksjon, vinkel og eksponent. `None` når noe annet er med.
fn powers(f: &Node) -> Option<Vec<(&str, &Node, i64)>> {
    let factors = match f {
        Node::Mul(v) => v.as_slice(),
        other => std::slice::from_ref(other),
    };
    factors.iter().map(power).collect()
}

fn power(f: &Node) -> Option<(&str, &Node, i64)> {
    let (base, k) = match f {
        Node::Pow(b, e) => (&**b, e.as_num().and_then(arith::to_i64)?),
        other => (other, 1),
    };
    match base {
        Node::Func(name, args) if matches!(name.as_str(), "sin" | "cos" | "tan") => {
            Some((name, args.first()?, k))
        }
        _ => None,
    }
}

/// `sin^m(u)·cos^n(u)` der en av eksponentene er positiv og odde: bruk `sin² + cos² = 1` og
/// substituer. Den andre kan være negativ (`sin(x)^3/cos(x)^2`).
pub(super) fn odd_trig_power(f: &Node, x: &str, depth: u32) -> Option<Node> {
    let mut found: [i64; 2] = [0, 0];
    let mut argument: Option<&Node> = None;
    for (name, u, k) in powers(f)? {
        if name == "tan" || argument.is_some_and(|a| a != u) || k.abs() > MAX_POWER {
            return None;
        }
        argument = Some(u);
        found[usize::from(name == "cos")] = k;
    }
    let u = argument?;
    let a = slope(u, x)?;
    let [sines, cosines] = found;
    let odd = |k: i64| k > 0 && k % 2 == 1;
    // Med t = sin u (eller cos u) blir resten et polynom i t.
    let (own, other, name, sign) = if odd(cosines) {
        (sines, cosines, "sin", 1)
    } else if odd(sines) {
        (cosines, sines, "cos", -1)
    } else {
        return None;
    };
    let variable = fresh(x);
    let t = node::sym(&variable);
    let square = node::sub(node::n(1), node::pow(t.clone(), node::n(2)));
    let polynomial =
        node::mul(vec![node::pow(t, node::n(own)), node::pow(square, node::n((other - 1) / 2))]);
    let integral = attempt(&simplify::expand(&polynomial).ok()?, &variable, depth + 1)?;
    let value = integral.subs(&variable, &func1(name, u.clone()));
    Some(node::div(node::mul(vec![node::n(sign), value]), a))
}

/// `tan(u)^n` og `sin(u)^n/cos(u)^n` for hele `n`, også negative: `tan² = 1/cos² − 1` senker
/// eksponenten med to om gangen.
pub(super) fn tangent_power(f: &Node, x: &str) -> Option<Node> {
    let (u, n) = match powers(f)?.as_slice() {
        [("tan", u, n)] => (*u, *n),
        [("sin", u, m), ("cos", v, n)] | [("cos", v, n), ("sin", u, m)] if u == v && *m == -n => {
            (*u, *m)
        }
        _ => return None,
    };
    if !(1..=MAX_POWER).contains(&n.abs()) {
        return None;
    }
    let a = slope(u, x)?;
    let step = n.signum();
    // `cos(u)/sin(u)` er definert også der `tan(u)` ikke er det (`1/tan(u) = 0`).
    let tangent = |k: i64| match step {
        1 => node::pow(func1("tan", u.clone()), node::n(k)),
        _ => node::pow(node::div(func1("cos", u.clone()), func1("sin", u.clone())), node::n(-k)),
    };
    let mut terms = Vec::new();
    let (mut k, mut sign) = (n, 1);
    while k.abs() > 1 {
        let next = k - step;
        // `∫tan^k = tan^(k−1)/(k−1) − ∫tan^(k−2)`, og speilet for negative `k`.
        terms.push(node::mul(vec![node::ratio(sign * step, next.abs()), tangent(next)]));
        (k, sign) = (k - 2 * step, -sign);
    }
    terms.push(if k == 0 {
        node::mul(vec![node::n(sign), u.clone()])
    } else {
        let inside = func1(if step > 0 { "cos" } else { "sin" }, u.clone());
        node::mul(vec![node::n(-step * sign), node::ln(func1("abs", inside))])
    });
    Some(node::div(node::add(terms), a))
}

/// `tan(u)` sammen med `sin(u)` og `cos(u)`: `tan(x)·cos(x)` er `sin(x)`, og `tan(x)^2·sin(x)` er
/// `sin(x)^3/cos(x)^2`.
pub(super) fn without_tangent(f: &Node, x: &str, depth: u32) -> Option<Node> {
    let found = powers(f)?;
    if found.len() < 2 || found.iter().all(|(name, ..)| *name != "tan") {
        return None;
    }
    let power = |name: &str, u: &Node, k: i64| node::pow(func1(name, u.clone()), node::n(k));
    let factors = found.into_iter().flat_map(|(name, u, k)| match name {
        "tan" => vec![power("sin", u, k), power("cos", u, -k)],
        _ => vec![power(name, u, k)],
    });
    attempt(&simplify(&node::mul(factors.collect())).ok()?, x, depth + 1)
}

/// `sin(u)·sin(2u)` og lignende: formlene for den doble vinkelen gir potenser av `sin(u)` og
/// `cos(u)`, og svaret blir det eleven får med substitusjon (`2·sin(x)^3/3`).
pub(super) fn double_angle(f: &Node, x: &str, depth: u32) -> Option<Node> {
    let found = powers(f)?;
    let twice = |u: &Node| simplify(&node::mul(vec![node::n(2), u.clone()])).ok();
    let u = found.iter().map(|(_, u, _)| *u).find(|u| {
        let double = twice(u);
        found.iter().any(|(_, v, _)| double.as_ref() == Some(v))
    })?;
    let double = twice(u)?;
    let (mut sines, mut cosines, mut rest) = (0, 0, Vec::new());
    for (name, v, k) in found {
        match (name, *v == *u, *v == double) {
            ("tan", ..) => return None,
            _ if !(1..=MAX_POWER).contains(&k) => return None,
            ("sin", true, _) => sines += k,
            ("cos", true, _) => cosines += k,
            ("sin", _, true) => {
                (sines, cosines) = (sines + k, cosines + k);
                rest.push(node::n(1 << k));
            }
            (_, _, true) => rest.push(node::pow(node::sym(SUBSTITUTE), node::n(k))),
            _ => return None,
        }
    }
    // `cos(2u)` skrives med den av `sin(u)` og `cos(u)` som blir den nye variabelen.
    let (by, sign) = if cosines % 2 == 1 {
        ("sin", -1)
    } else if sines % 2 == 1 {
        ("cos", 1)
    } else {
        return None;
    };
    let square = node::pow(func1(by, u.clone()), node::n(2));
    let double = node::add(vec![node::mul(vec![node::n(2 * sign), square]), node::n(-sign)]);
    rest.push(node::pow(func1("sin", u.clone()), node::n(sines)));
    rest.push(node::pow(func1("cos", u.clone()), node::n(cosines)));
    let single = node::mul(rest).subs(SUBSTITUTE, &double);
    attempt(&simplify::expand(&single).ok()?, x, depth + 1)
}

/// Et produkt med minst to faktorer `sin` og `cos` (`sin(3x)·cos(5x)`, `x·sin(x)·cos(x)`,
/// `sin(x)^6`) skrevet som en sum der hvert ledd har én, med `sin(a)·sin(b) =
/// (cos(a−b) − cos(a+b))/2` og de to andre produktformlene.
pub(super) fn product_to_sum(f: &Node, x: &str, depth: u32) -> Option<Node> {
    let factors = match f {
        Node::Mul(v) => v.as_slice(),
        other => std::slice::from_ref(other),
    };
    let mut rest = Vec::new();
    let mut waves: Vec<(&str, &Node)> = Vec::new();
    for g in factors {
        match power(g) {
            Some((name, u, k)) if name != "tan" && k > 0 && slope(u, x).is_some() => {
                if waves.len() as i64 + k > MAX_FACTORS {
                    return None;
                }
                waves.extend((0..k).map(|_| (name, u)));
            }
            _ => rest.push(g.clone()),
        }
    }
    let ((first, u), others) = waves.split_first().filter(|(_, others)| !others.is_empty())?;
    let mut sum: Vec<(i64, &str, Node)> = vec![(1, *first, (*u).clone())];
    for (name, v) in others {
        sum = sum
            .into_iter()
            .flat_map(|(sign, wave, u)| {
                let plus = node::add(vec![u.clone(), (*v).clone()]);
                let minus = node::sub(u, (*v).clone());
                match (wave, *name) {
                    ("sin", "sin") => [(sign, "cos", minus), (-sign, "cos", plus)],
                    ("cos", "cos") => [(sign, "cos", minus), (sign, "cos", plus)],
                    ("sin", _) => [(sign, "sin", plus), (sign, "sin", minus)],
                    _ => [(sign, "sin", plus), (-sign, "sin", minus)],
                }
            })
            .collect();
    }
    let scale = node::ratio(1, 1 << others.len());
    let sum = sum.into_iter().map(|(sign, wave, u)| {
        Some(node::mul(vec![node::n(sign), scale.clone(), func1(wave, simplify::expand(&u).ok()?)]))
    });
    rest.push(simplify(&node::add(sum.collect::<Option<_>>()?)).ok()?);
    attempt(&simplify::expand(&node::mul(rest)).ok()?, x, depth + 1)
}

/// `∫e^(px)·sin(qx) dx` og tilsvarende med cosinus.
pub(super) fn exponential_trig(f: &Node, x: &str) -> Option<Node> {
    let Node::Mul(factors) = f else { return None };
    let [a, b] = factors.as_slice() else { return None };
    for (first, second) in [(a, b), (b, a)] {
        let Node::Pow(base, e) = first else { continue };
        if **base != node::e() {
            continue;
        }
        let Node::Func(name, args) = second else { continue };
        let [u] = args.as_slice() else { continue };
        let (p, q) = (slope(e, x)?, slope(u, x)?);
        let sine = func1("sin", u.clone());
        let cosine = func1("cos", u.clone());
        let inner = match name.as_str() {
            "sin" => {
                node::sub(node::mul(vec![p.clone(), sine]), node::mul(vec![q.clone(), cosine]))
            }
            "cos" => node::add(vec![
                node::mul(vec![p.clone(), cosine]),
                node::mul(vec![q.clone(), sine]),
            ]),
            _ => continue,
        };
        let norm = node::add(vec![node::pow(p, node::n(2)), node::pow(q, node::n(2))]);
        return Some(node::div(node::mul(vec![first.clone(), inner]), norm));
    }
    None
}
