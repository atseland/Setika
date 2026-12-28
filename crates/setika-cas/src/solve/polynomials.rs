//! Polynomlikninger, og sortering og sammenligning av røtter.

use super::*;
use crate::decimal;
use std::cell::Cell;

/// Røttene til et polynom med koeffisienter (fra grad 0) som ikke inneholder den ukjente.
pub(super) fn polynomial(coeffs: &[Node], domain: Domain) -> Result<Vec<Root>> {
    let mut c = coeffs.to_vec();
    while c.last().is_some_and(simplify::is_zero) {
        c.pop();
    }
    if c.len() < 2 {
        return Ok(Vec::new());
    }
    if c[0].is_zero() {
        let mut out = vec![Root::exact(node::n(0))];
        out.extend(polynomial(&c[1..], domain)?);
        return Ok(out);
    }
    let degree = c.len() - 1;
    if degree == 1 {
        return Ok(vec![Root::exact(tidy(node::neg(node::div(c[0].clone(), c[1].clone())))?)]);
    }
    if degree == 2 && !(domain == Domain::Real && c[1].is_zero() && c.iter().any(Node::has_symbols))
    {
        return quadratic(&c[2], &c[1], &c[0], domain);
    }
    let step = c.iter().enumerate().filter(|(_, k)| !k.is_zero()).fold(0, |g, (i, _)| g.gcd(&i));
    if step == degree && domain == Domain::Real {
        let value = tidy(node::neg(node::div(c[0].clone(), c[degree].clone())))?;
        let root = node::pow(value.clone(), node::ratio(1, degree as i64));
        if degree % 2 == 1 {
            return Ok(vec![Root::exact(root)]);
        }
        match sign(&value) {
            Some(-1) => return Ok(Vec::new()),
            _ => return Ok(vec![Root::exact(node::neg(root.clone())), Root::exact(root)]),
        }
    }
    if step > 1 && step < degree && domain == Domain::Real {
        let reduced: Vec<Node> = c.iter().step_by(step).cloned().collect();
        let mut out = Vec::new();
        for u in polynomial(&reduced, domain)? {
            if !u.exact {
                return numeric_polynomial(&c, domain);
            }
            let root = node::pow(u.value.clone(), node::ratio(1, step as i64));
            if step % 2 == 1 {
                out.push(Root::exact(root));
            } else if sign(&u.value) != Some(-1) {
                out.push(Root::exact(node::neg(root.clone())));
                out.push(Root::exact(root));
            }
        }
        return Ok(out);
    }
    if degree == 3
        && CUBIC_FORM.with(Cell::get)
        && let Some(roots) = three_real_cubic_roots(&c)
    {
        return Ok(roots);
    }
    numeric_polynomial(&c, domain)
}

thread_local! {
    static CUBIC_FORM: Cell<bool> = const { Cell::new(false) };
}

/// Cosinusformen for tre irrasjonale røtter gjelder bare svarene `Løs` og `Nullpunkt` viser. Brukt
/// videre (grensene i et integral av `abs`) blir den lange uttrykk der et kort desimaltall er bedre
/// (N9).
pub(crate) fn with_cubic_form<T>(f: impl FnOnce() -> T) -> T {
    let before = CUBIC_FORM.with(|c| c.replace(true));
    let out = f();
    CUBIC_FORM.with(|c| c.set(before));
    out
}

/// En tredjegradslikning med rasjonale koeffisienter og tre ulike reelle røtter som ikke er
/// rasjonale, eksakt på cosinusform: med `x = t − b/(3a)` blir likningen `t³ + pt + q = 0`, og
/// `t = 2·√(−p/3)·cos(acos((3q)/(2p)·√(−3/p))/3 − 2πk/3)` for k = 0, 1, 2 (E64 (1)). Røttene
/// kontrolleres mot det numeriske søket før de brukes.
fn three_real_cubic_roots(c: &[Node]) -> Option<Vec<Root>> {
    let [d, cc, b, a] = c else { return None };
    let (a, b, cc, d) = (a.as_num()?, b.as_num()?, cc.as_num()?, d.as_num()?);
    let r = |n: i64| BigRational::from_integer(BigInt::from(n));
    let p = (r(3) * a * cc - b * b) / (r(3) * a * a);
    let q = (r(2) * b * b * b - r(9) * a * b * cc + r(27) * a * a * d) / (r(27) * a * a * a);
    if !p.is_negative() || !(r(4) * &p * &p * &p + r(27) * &q * &q).is_negative() {
        return None;
    }
    let half = node::ratio(1, 2);
    let scale = node::mul(vec![node::n(2), node::pow(node::num(-&p / r(3)), half.clone())]);
    let inner =
        node::mul(vec![node::num(r(3) * &q / (r(2) * &p)), node::pow(node::num(r(-3) / &p), half)]);
    let third = node::mul(vec![node::ratio(1, 3), node::func1("acos", inner)]);
    let shift = node::num(-(b / (r(3) * a)));
    let mut roots = Vec::new();
    for k in 0..3 {
        let angle =
            node::add(vec![third.clone(), node::mul(vec![node::ratio(-2 * k, 3), node::pi()])]);
        let t = node::mul(vec![scale.clone(), node::func1("cos", angle)]);
        roots.push(simplify(&node::add(vec![t, shift.clone()])).ok()?);
    }
    let mut values: Vec<f64> = roots.iter().map(numeric::value).collect::<Option<_>>()?;
    values.sort_by(f64::total_cmp);
    let exact: Vec<BigRational> = c.iter().map(|k| k.as_num().cloned()).collect::<Option<_>>()?;
    let floats: Vec<f64> = c.iter().map(numeric::value).collect::<Option<_>>()?;
    let searched = verify::real_roots(&exact, &floats)?;
    let agree = searched.len() == 3
        && searched.iter().zip(&values).all(|(s, v)| (s - v).abs() <= 1e-9 * s.abs().max(1.0));
    agree.then(|| roots.into_iter().map(Root::exact).collect())
}

pub(super) fn numeric_polynomial(c: &[Node], domain: Domain) -> Result<Vec<Root>> {
    if c.iter().any(Node::has_symbols) {
        return Err(CasError::CannotSolve);
    }
    // Eksakte koeffisienter, for irrasjonale tall med svært høy presisjon.
    let exact: Option<Vec<BigRational>> = c.iter().map(precise::evaluate).collect();
    let values: Option<Vec<f64>> = c.iter().map(numeric::value).collect();
    let (Some(exact), Some(values)) = (exact, values) else { return Err(CasError::CannotSolve) };
    if domain == Domain::Real {
        let roots = verify::real_roots(&exact, &values).ok_or(CasError::CannotSolve)?;
        return Ok(roots.into_iter().filter_map(Root::approximate).collect());
    }
    let found = numeric::complex_roots(&values);
    if !verify::complex_roots_hold(&exact, &found) {
        return Err(CasError::CannotSolve);
    }
    let clean = |v: f64| if v.abs() < 1e-10 { 0.0 } else { decimal::round_significant(v, DIGITS) };
    Ok(found
        .into_iter()
        .filter_map(|(re, im)| {
            let re = BigRational::from_float(clean(re))?;
            let im = BigRational::from_float(clean(im))?;
            let value =
                node::add(vec![node::num(re), node::mul(vec![node::num(im), Node::Const(Cn::I)])]);
            Some(Root::new(value, false))
        })
        .collect())
}

pub(crate) fn quadratic(a: &Node, b: &Node, c: &Node, domain: Domain) -> Result<Vec<Root>> {
    let disc = node::sub(
        node::pow(b.clone(), node::n(2)),
        node::mul(vec![node::n(4), a.clone(), c.clone()]),
    );
    let disc = simplify(&simplify::expand(&disc)?)?;
    let denominator = node::mul(vec![node::n(2), a.clone()]);
    let s = sign(&disc);
    if s == Some(0) {
        return Ok(vec![Root::exact(tidy(node::div(node::neg(b.clone()), denominator))?)]);
    }
    if s == Some(-1) && domain == Domain::Real {
        return Ok(Vec::new());
    }
    let root = if s == Some(-1) && disc.as_num().is_none() {
        node::mul(vec![Node::Const(Cn::I), node::sqrt(node::neg(disc))])
    } else {
        node::sqrt(disc)
    };
    [node::neg(root.clone()), root]
        .into_iter()
        .map(|r| {
            let value = node::div(node::add(vec![node::neg(b.clone()), r]), denominator.clone());
            Ok(Root::exact(tidy(value)?))
        })
        .collect()
}

pub(super) fn sort_roots(list: &mut Vec<Root>) {
    let key = |r: &Root| numeric::value(&r.sample()).unwrap_or(f64::INFINITY);
    let plain = |r: &Root| r.param.is_none().then_some(&r.value).cloned();
    list.sort_by(|a, b| compare_values((plain(a).as_ref(), key(a)), (plain(b).as_ref(), key(b))));
    let mut out: Vec<Root> = Vec::new();
    for r in list.drain(..) {
        let k = key(&r);
        let same = |o: &Root| {
            o.value == r.value
                || (o.param.is_none()
                    && r.param.is_none()
                    && k.is_finite()
                    && same_value((&o.value, key(o), o.exact), (&r.value, k, r.exact)))
        };
        let within = |a: &Root, b: &Root| a.conditions.iter().all(|c| b.conditions.contains(c));
        // Av to like verdier beholdes den med færrest betingelser; ulike betingelser beholdes.
        if out.iter().any(|o| same(o) && within(o, &r)) {
            continue;
        }
        match out.iter().position(|o| same(o) && within(&r, o)) {
            Some(i) => out[i] = r,
            None => out.push(r),
        }
    }
    minus_first(&mut out);
    *list = out;
}

/// To løsninger som bare skiller seg i fortegn (`x = -r` og `x = r`, lik betingelse) står med
/// minus-løsningen først, så eleven kan forutsi nummereringen. Tallverdier står alt i stigende
/// rekkefølge. Andre rekkefølger røres ikke.
fn minus_first(list: &mut [Root]) {
    for i in 0..list.len() {
        for j in i + 1..list.len() {
            let (a, b) = (&list[i], &list[j]);
            if a.param.is_some() || b.param.is_some() || a.conditions != b.conditions {
                continue;
            }
            if a.value.as_num().is_some() || node::neg(a.value.clone()) != b.value {
                continue;
            }
            if node::split_coeff(&a.value).0 > node::split_coeff(&b.value).0 {
                list.swap(i, j);
            }
        }
    }
}

/// Rekkefølgen på tallinja. Flyttall skiller ikke alltid to eksakte tall som ligger tett, så da
/// avgjør fortegnet til differansen.
pub(crate) fn compare_values(a: (Option<&Node>, f64), b: (Option<&Node>, f64)) -> Ordering {
    let rough = a.1.total_cmp(&b.1);
    let (Some(p), Some(q)) = (a.0, b.0) else { return rough };
    if p == q || (a.1 - b.1).abs() > 1e-10 * a.1.abs().max(1.0) {
        return rough;
    }
    match sign(&node::sub(p.clone(), q.clone())) {
        Some(s) => s.cmp(&0),
        None => rough,
    }
}

/// [`same_value`] for to røtter uten parameter.
pub(crate) fn same_root(a: &Root, b: &Root) -> bool {
    match (numeric::value(&a.value), numeric::value(&b.value)) {
        (Some(x), Some(y)) if !(a.exact && b.exact) => (x - y).abs() <= 1e-6 * y.abs().max(1.0),
        (Some(x), Some(y)) => same_value((&a.value, x, true), (&b.value, y, true)),
        _ => a.value == b.value,
    }
}

/// Er to endelige verdier samme tall? To eksakte verdier slås bare sammen når forenklingen eller
/// utregning med høy presisjon viser at de er like; toleransen gjelder tilnærminger.
pub(crate) fn same_value(a: (&Node, f64, bool), b: (&Node, f64, bool)) -> bool {
    let ((p, x, p_exact), (q, y, q_exact)) = (a, b);
    if p == q {
        return true;
    }
    if (x - y).abs() > 1e-10 * x.abs().max(1.0) {
        return false;
    }
    if !(p_exact && q_exact) {
        return true;
    }
    let difference = node::sub(p.clone(), q.clone());
    if simplify::is_zero(&difference) {
        return true;
    }
    if simplify(&difference).is_ok_and(|d| d.as_num().is_some()) {
        return false;
    }
    match (precise::evaluate(p), precise::evaluate(q)) {
        (Some(a), Some(b)) => {
            let scale = a.abs().max(BigRational::one());
            (a - b).abs() <= scale / BigRational::from_integer(BigInt::one() << 300)
        }
        // Logaritmer og vinkler: bare verdier flyttall ikke kan skille, regnes som samme tall.
        _ => (x - y).abs() <= 4.0 * f64::EPSILON * x.abs(),
    }
}
