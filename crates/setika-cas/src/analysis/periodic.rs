//! Punkter som kommer i en uendelig familie: `sin(x) = 0` har løsningene `k·π`. Likningen løses
//! én gang for hele tallinja; familien kan så settes inn for de heltallene som gir punkter i
//! et utsnitt, uten å løse likningen på nytt.

use num_integer::Integer;
use num_rational::BigRational;
use num_traits::{One, ToPrimitive};
use setika_expr::msg;

use super::{PointKind, found, kinks, sides};
use crate::calculus;
use crate::constraint::Constraint;
use crate::convert;
use crate::error::Result;
use crate::node::{self, Node};
use crate::numeric::{self, Fun};
use crate::simplify::simplify;
use crate::solve::{self, Domain, KLimits, Root, Test};

/// Punkter `x(k)` for hvert heltall `k`, med verdien funksjonen har der.
pub(crate) struct Family {
    pub param: String,
    pub x: Node,
    /// Funksjonen satt inn i `x(k)`, ikke forenklet.
    pub value: Node,
    /// Topp eller bunn; `None` for nullpunkter.
    pub kind: Option<PointKind>,
    /// `x(0)` og avstanden mellom to etterfølgende punkter. `x` er lineær i `k`.
    pub origin: f64,
    pub step: f64,
    /// Heltallene `k` familien gjelder for, fra definisjonsmengden (`x ≥ 0` gir `k ≥ 0`).
    pub limits: KLimits,
}

/// De endelig mange punktene og familiene ved siden av dem.
pub(crate) struct Found {
    pub fixed: Vec<Root>,
    pub families: Vec<Family>,
}

/// `x(k)` som tall, når `x` er lineær i `k` (`π/6 + k·2π`).
pub(crate) fn linear_in(x: &Node, param: &str) -> Option<(f64, f64)> {
    let fun = Fun::new(x, param).ok()?;
    let at: Vec<f64> = (0..4).map(|k| fun.at(f64::from(k))).collect();
    let step = at[1] - at[0];
    let tolerance = 1e-9 * at.iter().fold(1.0, |m: f64, v| m.max(v.abs()));
    let straight = at.iter().all(|v| v.is_finite())
        && (at[2] - at[1] - step).abs() <= tolerance
        && (at[3] - at[2] - step).abs() <= tolerance;
    (straight && step.abs() > 1e-12).then_some((at[0], step))
}

/// Familien av punkter for den periodiske roten `root`, uten grensene på `k` ([`limited`]).
fn family(root: &Root, f: &Node, var: &str, kind: Option<PointKind>) -> Option<Family> {
    let param = root.param.as_ref()?;
    let (origin, step) = linear_in(&root.value, param)?;
    Some(Family {
        param: param.clone(),
        x: root.value.clone(),
        value: f.subs(var, &root.value),
        kind,
        origin,
        step,
        limits: KLimits::default(),
    })
}

/// [`family`] med grensene definisjonsmengden `domain` og vilkårene på `root` setter på `k`.
/// Medlemmene prøves rundt stedet der familien krysser en kant av definisjonsmengden.
fn limited(
    root: &Root,
    f: &Node,
    var: &str,
    kind: Option<PointKind>,
    (domain, strict): (&[Constraint], bool),
) -> Option<Family> {
    let mut family = family(root, f, var, kind)?;
    if domain.is_empty() && root.conditions.is_empty() {
        return Some(family);
    }
    let center = solve::boundaries(domain, var)
        .first()
        .map_or(0, |b| ((b - family.origin) / family.step).round() as i64);
    let test = Test { conditions: domain, guards: &[], f, var };
    match solve::family_limits(root, &test, center) {
        Some(limits) => family.limits = limits,
        // Definisjonsmengden gjentar seg (`tan`) eller kan ikke leses som grenser: medlemmer
        // utenfor er ikke definert, og punktene sjekkes ett for ett når de settes inn. Vilkårene på
        // roten selv kan ikke sjekkes slik.
        None if strict || !root.conditions.is_empty() => return None,
        None => {}
    }
    Some(family)
}

/// Løsningene av `f = 0` når noen av dem har en heltallsparameter. `None` når likningen ikke lar
/// seg løse, ikke har slike løsninger, eller en familie ikke er lineær i parameteren.
pub(crate) fn zeros(
    f: &Node,
    var: &str,
    domain: &[Constraint],
    strict: bool,
) -> Result<Option<Found>> {
    let Ok(roots) = solve::equation(&convert::to_expr(f)?, var, Domain::Real) else {
        return Ok(None);
    };
    if roots.all {
        return Ok(None);
    }
    let mut found = Found { fixed: Vec::new(), families: Vec::new() };
    for root in roots.list {
        match root.param {
            Some(_) => match limited(&root, f, var, None, (domain, strict)) {
                Some(family) => found.families.push(family),
                None => return Ok(None),
            },
            None if domain.iter().all(|c| c.holds(var, &root)) => found.fixed.push(root),
            None => {}
        }
    }
    Ok((!found.families.is_empty()).then_some(found))
}

/// Typen på punktet `at` der `d = f'` er null: topp, bunn eller terrasse.
fn kind_at(d: &Node, var: &str, at: f64, others: &[f64]) -> Result<Option<PointKind>> {
    Ok(match sides(d, var, at, others)? {
        (Some(true), Some(false)) => Some(PointKind::Maximum),
        (Some(false), Some(true)) => Some(PointKind::Minimum),
        (Some(a), Some(b)) if a == b => Some(PointKind::Terrace),
        _ => None,
    })
}

/// Topp- og bunnpunktene til `f` når alle nullpunktene til `f'` er familier. Typen skifter
/// gjerne mellom annenhvert punkt (`cos(x) = 0` gir `π/2 + k·π`), så en familie deles i to når
/// det trengs. `None` når `f'` har andre nullpunkter, en knekk, eller typene ikke gjentar seg.
pub(crate) fn extrema(
    f: &Node,
    var: &str,
    (domain, strict): (&[Constraint], bool),
) -> Result<Option<Vec<Family>>> {
    let f = simplify(f)?;
    let d = calculus::derivative(&f, var, 1)?;
    if d.is_zero() || !kinks(&f, &d, var, None).is_ok_and(|(k, _)| k.is_empty()) {
        return Ok(None);
    }
    let Ok(roots) = solve::equation(&convert::to_expr(&d)?, var, Domain::Real) else {
        return Ok(None);
    };
    if roots.all || roots.list.is_empty() || roots.list.iter().any(|r| r.param.is_none()) {
        return Ok(None);
    }
    let mut out: Vec<(Root, PointKind)> = Vec::new();
    for root in &roots.list {
        let Some(param) = root.param.clone() else { return Ok(None) };
        let member = |k: i64| root.value.subs(&param, &node::n(k));
        let xs: Vec<Node> = (-1..=6).map(member).collect();
        let values: Vec<f64> = xs.iter().filter_map(numeric::value).collect();
        if values.len() != xs.len() {
            return Ok(None);
        }
        let mut kinds = Vec::new();
        for at in values.iter().skip(1) {
            match kind_at(&d, var, *at, &values)? {
                Some(kind) => kinds.push(kind),
                None => return Ok(None),
            }
        }
        // Kjenner igjen et mønster med periode 1 eller 2, også for de siste punktene.
        if kinds.len() < 4 || (0..kinds.len() - 2).any(|i| kinds[i] != kinds[i + 2]) {
            return Ok(None);
        }
        let every_other = |r: i64| -> Root {
            // `x(2j + r)` i parameteren `j`.
            let index = node::add(vec![node::mul(vec![node::n(2), node::sym(&param)]), node::n(r)]);
            let mut half = root.clone();
            half.value = root.value.subs(&param, &index);
            for c in &mut half.conditions {
                *c = c.subs(&param, &index);
            }
            half
        };
        if kinds[0] == kinds[1] {
            out.push((root.clone(), kinds[0]));
        } else {
            out.push((every_other(0), kinds[0]));
            out.push((every_other(1), kinds[1]));
        }
    }
    out.retain(|(_, kind)| matches!(kind, PointKind::Maximum | PointKind::Minimum));
    Ok(out
        .iter()
        .map(|(root, kind)| limited(root, &f, var, Some(*kind), (domain, strict)))
        .collect())
}

/// Samler vinkelfartene til `f`: stigningen til hver vinkel i `sin`, `cos` og `tan`. `false` når
/// `var` også står utenfor en slik vinkel, eller vinkelen ikke er lineær.
pub(crate) fn angular_speeds(f: &Node, var: &str, out: &mut Vec<Node>) -> bool {
    match f {
        f if !f.depends_on(var) => true,
        Node::Func(name, args) if matches!(name.as_str(), "sin" | "cos" | "tan") => {
            let speed = calculus::differentiate(&args[0], var).and_then(|d| simplify(&d));
            match speed {
                Ok(speed) if !speed.has_symbols() => out.push(speed),
                _ => return false,
            }
            true
        }
        Node::Func(_, args) | Node::Mul(args) | Node::Add(args) => {
            args.iter().all(|a| angular_speeds(a, var, out))
        }
        Node::Pow(base, exponent) => {
            angular_speeds(base, var, out) && angular_speeds(exponent, var, out)
        }
        _ => false,
    }
}

/// En felles periode for `parts`, når `var` bare står i vinkler med rasjonale forhold mellom
/// vinkelfartene (`sin 2x + cos 3x`, ikke `sin x + sin √2x`).
fn period<'a>(mut parts: impl Iterator<Item = &'a Node>, var: &str) -> Option<f64> {
    let mut speeds = Vec::new();
    if !parts.all(|f| angular_speeds(f, var, &mut speeds)) {
        return None;
    }
    let base = speeds.first()?;
    let mut common = BigRational::one();
    for speed in &speeds[1..] {
        let ratio = node::mul(vec![speed.clone(), node::pow(base.clone(), node::n(-1))]);
        let Node::Num(q) = simplify(&ratio).ok()? else { return None };
        common = BigRational::new(
            (common.numer() * q.denom()).gcd(&(q.numer() * common.denom())),
            common.denom() * q.denom(),
        );
    }
    let speed = numeric::value(base)?.abs() * common.to_f64()?;
    let period = std::f64::consts::TAU / speed;
    (period.is_finite() && period > 0.0).then_some(period)
}

/// Uendelig mange nullpunkter i den deriverte av orden `order` er ikke uendelig mange punkter:
/// `sin x` har ingen terrassepunkter, og `tan x` har ingen ekstremalpunkter. Gjentar den deriverte
/// og definisjonsmengden seg, avgjør `search` i én periode om det finnes noen. `answer` er svaret
/// for hele tallinja, og står når det ikke er en slik feil.
pub(crate) fn any_in_a_period<T>(
    answer: Result<Vec<T>>,
    f: &Node,
    var: &str,
    order: u32,
    domain: &[Constraint],
    search: impl Fn((f64, f64)) -> Result<Vec<T>>,
) -> Result<Vec<T>> {
    if !found::is_open_ended(&answer) {
        return answer;
    }
    let derivative = simplify(f).and_then(|f| calculus::derivative(&f, var, order));
    let period = derivative.ok().and_then(|d| {
        period(std::iter::once(&d).chain(domain.iter().map(Constraint::argument)), var)
    });
    let Some(period) = period else { return answer };
    // Søket tar ikke med endene, så det går litt over én periode: da er et punkt i den ene enden
    // også inne i området, uansett hvor punktene ligger.
    let from = -0.123_456_7 * period;
    match search((from, from + 1.01 * period)) {
        Ok(points) if points.is_empty() => Ok(points),
        Ok(_) => crate::error::unsupported(msg!("cas.infinitelyManyPoints")),
        Err(_) => answer,
    }
}
