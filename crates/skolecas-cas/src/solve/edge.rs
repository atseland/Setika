//! Isoler en rot nær en åpen kant uten å krysse kanten. Regn med
//! avstanden til kanten slik at x - a beholder gjeldende sifre.
use super::*;
use crate::upoly::UPoly;

#[derive(Clone, Copy)]
struct Band(f64, f64);

impl Band {
    fn outward(lo: f64, hi: f64) -> Option<Self> {
        (lo.is_finite() && hi.is_finite()).then(|| Self(lo.next_down(), hi.next_up()))
    }
    fn product(self, r: Self) -> Option<Self> {
        let p = [self.0 * r.0, self.0 * r.1, self.1 * r.0, self.1 * r.1];
        Self::outward(
            p.into_iter().fold(f64::INFINITY, f64::min),
            p.into_iter().fold(f64::NEG_INFINITY, f64::max),
        )
    }
    fn sign(self) -> Option<bool> {
        if self.0 > 0.0 {
            Some(true)
        } else if self.1 < 0.0 {
            Some(false)
        } else {
            None
        }
    }
}

/// Bare kontinuerlige operasjoner på hele intervallet. Ingen slutning
/// fra et fortegnsskifte over en pol eller et hull i definisjonsmengden.
fn interval(n: &Node, var: &str, x: Band) -> Option<Band> {
    let eval = |e| interval(e, var, x);
    match n {
        Node::Sym(s) if s == var => Some(x),
        Node::Num(q) => {
            let v = q.to_f64()?;
            Band::outward(v, v)
        }
        Node::Add(a) => a.iter().try_fold(Band(0., 0.), |s, t| {
            let v = eval(t)?;
            Band::outward(s.0 + v.0, s.1 + v.1)
        }),
        Node::Mul(a) => a.iter().try_fold(Band(1., 1.), |s, t| s.product(eval(t)?)),
        Node::Pow(b, e) if e.as_num()?.is_integer() => {
            let k = e.as_num()?.to_i32()?;
            if k.unsigned_abs() > 12 {
                return None;
            }
            let v = eval(b)?;
            let p = (0..k.unsigned_abs()).try_fold(Band(1., 1.), |s, _| s.product(v))?;
            if k >= 0 {
                Some(p)
            } else {
                p.sign()?;
                Band::outward(1. / p.1, 1. / p.0)
            }
        }
        Node::Func(name, args) if name == "ln" => {
            let Band(l, h) = eval(args.first()?)?;
            if l <= 0. {
                return None;
            }
            let (a, b) = (l.ln(), h.ln());
            let pad = 16. * f64::EPSILON * a.abs().max(b.abs()).max(1.);
            Band::outward(a - pad, b + pad)
        }
        _ => None,
    }
}

fn isolate(f: &Node, var: &str, mut l: f64, mut h: f64) -> Option<f64> {
    let sign = |v| interval(f, var, Band(v, v))?.sign();
    if l >= h || interval(f, var, Band(l, h))?.sign().is_some() {
        return None;
    }
    let left = sign(l)?;
    if left == sign(h)? {
        return None;
    }
    for _ in 0..64 {
        let m = l.midpoint(h);
        if m <= l || m >= h {
            break;
        }
        match sign(m) {
            Some(s) if s == left => l = m,
            Some(_) => h = m,
            None if h - l <= 1e-10 * m.abs() => return Some(m),
            None => return None,
        }
    }
    (h - l <= 1e-10 * l.abs()).then(|| l.midpoint(h))
}

pub(crate) fn recover(
    f: &Node,
    var: &str,
    conditions: &[Constraint],
    (a, b): (f64, f64),
) -> Vec<f64> {
    let mut out = Vec::new();
    if conditions.is_empty() || conditions.len() > 12 || f.size() > 100 {
        return out;
    }
    let symbol = node::sym(var);
    for c in conditions {
        if matches!(c, Constraint::NonNegative(_)) || crate::budget::exhausted() {
            continue;
        }
        let Some(p) = UPoly::of(c.argument(), &symbol).filter(|p| matches!(p.degree(), 1 | 2))
        else {
            continue;
        };
        for edge in p.rational_roots() {
            let Some(center) = edge.to_f64().filter(|x| x.is_finite()) else {
                continue;
            };
            let radius = 2e-12 * center.abs() + 2e-13;
            if center + radius < a || center - radius > b {
                continue;
            }
            let shifted = node::add(vec![node::num(edge.clone()), symbol.clone()]);
            // Skriv p(kant+t) uten subtraksjon av nesten like tall.
            let shift = |expr: &Node| {
                let raw = expr.subs(var, &shifted);
                if p.degree() == 1 {
                    return simplify(&raw);
                }
                let slope = p.coeff(1) + arith::int(2) * p.coeff(2) * &edge;
                let local = node::mul(vec![
                    symbol.clone(),
                    node::add(vec![
                        node::num(slope),
                        node::mul(vec![node::num(p.coeff(2)), symbol.clone()]),
                    ]),
                ]);
                simplify(&raw.replace(&c.argument().subs(var, &shifted), &local))
            };
            let Ok(local) = shift(f) else {
                continue;
            };
            let gap = if center == 0.0 {
                radius * 1e-15
            } else {
                (center.next_up() - center).max(radius * 1e-18)
            };
            for (lo, hi) in [(-radius, -gap), (gap, radius)] {
                let (l, h) = (lo.max(a - center), hi.min(b - center));
                if l >= h
                    || !conditions.iter().all(|condition| {
                        let Ok(g) = shift(condition.argument()) else {
                            return false;
                        };
                        let Some(band) = interval(&g, var, Band(l, h)) else {
                            return false;
                        };
                        match condition {
                            Constraint::Positive(_) => band.0 > 0.,
                            Constraint::NonZero(_) => band.sign().is_some(),
                            Constraint::NonNegative(_) => band.0 >= 0.,
                        }
                    })
                {
                    continue;
                }
                if let Some(t) = isolate(&local, var, l, h)
                    && let Some(delta) = BigRational::from_float(t)
                    && let Some(v) = (&edge + delta).to_f64()
                    && (a..=b).contains(&v)
                    && (v - center).abs() > 0.
                    && conditions
                        .iter()
                        .all(|c| Fun::new(c.argument(), var).is_ok_and(|g| c.admits(g.at(v))))
                {
                    out.push(v);
                }
            }
        }
    }
    out.sort_by(f64::total_cmp);
    out.dedup();
    out
}

pub(crate) fn supplement(
    list: &mut Vec<Root>,
    f: &Node,
    var: &str,
    conditions: &[Constraint],
    range: (f64, f64),
) {
    if conditions.is_empty() {
        return;
    }
    let before = list.len();
    for v in recover(f, var, conditions, range) {
        if !list.iter().any(|r| {
            numeric::value(&r.value).is_some_and(|x| (x - v).abs() <= 4. * f64::EPSILON * v.abs())
        }) && let Some(root) = Root::approximate(v)
        {
            list.push(root);
        }
    }
    if before != list.len() {
        sort_roots(list);
    }
}
