//! Ulikheter i én variabel, løst med fortegnsskjema.

use num_rational::BigRational;
use skolecas_expr::msg;
use std::cmp::Ordering;

use skolecas_expr::{BinaryOp, Constant, Expr, RelOp};

use crate::constraint::{self, Constraint};
use crate::convert;
use crate::error::{CasError, Result, unsupported};
use crate::node::{self, Node};
use crate::numeric::{self, Fun};
use crate::sign;
use crate::simplify::{self, simplify};
use crate::solve::{self, Domain, Solution};

/// Et endepunkt: `node` er `None` for uendelig.
#[derive(Debug, Clone)]
struct End {
    node: Option<Node>,
    value: f64,
    closed: bool,
    exact: bool,
    /// Bevist et annet punkt enn naboer toleransen ellers ville slått det sammen med.
    apart: bool,
}

impl End {
    fn infinite(value: f64) -> Self {
        End { node: None, value, closed: false, exact: true, apart: false }
    }
}

#[derive(Debug, Clone)]
struct Piece {
    low: End,
    high: End,
}

/// Avstanden flyttallsavrunding alene kan forklare mellom to utregninger av samme tall.
fn rounding(a: f64, b: f64) -> bool {
    (a - b).abs() <= 64.0 * f64::EPSILON * a.abs().max(1.0)
}

/// Er to endepunkter (eller delepunkter) samme tall?
#[expect(clippy::float_cmp, reason = "to endepunkter er like når tallene er like")]
fn same(a: &End, b: &End) -> bool {
    match (&a.node, &b.node) {
        (Some(p), Some(q)) if a.apart || b.apart => p == q || rounding(a.value, b.value),
        (Some(p), Some(q)) => solve::same_value((p, a.value, a.exact), (q, b.value, b.exact)),
        _ => a.value == b.value,
    }
}

/// Rekkefølgen på tallinja. Flyttall skiller ikke alltid to eksakte tall som ligger tett.
fn order(a: &End, b: &End) -> Ordering {
    solve::compare_values((a.node.as_ref(), a.value), (b.node.as_ref(), b.value))
}

fn before(a: &End, b: &End) -> bool {
    order(a, b) == Ordering::Less
}

fn intersect(a: &[Piece], b: &[Piece]) -> Vec<Piece> {
    let mut out = Vec::new();
    for x in a {
        for y in b {
            let low = if same(&x.low, &y.low) {
                let mut e = x.low.clone();
                e.closed = x.low.closed && y.low.closed;
                e
            } else if before(&y.low, &x.low) {
                x.low.clone()
            } else {
                y.low.clone()
            };
            let high = if same(&x.high, &y.high) {
                let mut e = x.high.clone();
                e.closed = x.high.closed && y.high.closed;
                e
            } else if before(&x.high, &y.high) {
                x.high.clone()
            } else {
                y.high.clone()
            };
            let point = same(&low, &high);
            if (point && low.closed && high.closed) || (!point && before(&low, &high)) {
                out.push(Piece { low, high });
            }
        }
    }
    out.sort_by(|a, b| order(&a.low, &b.low));
    out
}

fn union(mut pieces: Vec<Piece>) -> Vec<Piece> {
    pieces.sort_by(|a, b| order(&a.low, &b.low).then(b.low.closed.cmp(&a.low.closed)));
    let mut out: Vec<Piece> = Vec::new();
    for p in pieces {
        if let Some(last) = out.last_mut() {
            let touching = same(&p.low, &last.high) && (p.low.closed || last.high.closed);
            if touching || before(&p.low, &last.high) && !same(&p.low, &last.high) {
                if same(&p.high, &last.high) {
                    last.high.closed |= p.high.closed;
                } else if before(&last.high, &p.high) {
                    last.high = p.high;
                }
                continue;
            }
        }
        out.push(p);
    }
    out
}

struct Critical {
    node: Node,
    value: f64,
    exact: bool,
    /// Nullpunkt for differansen mellom sidene.
    zero: bool,
    /// Se [`End::apart`].
    apart: bool,
}

#[expect(clippy::float_cmp, reason = "sammenlikningen brukeren skrev, regnet på tall")]
fn compare(op: RelOp, l: f64, r: f64) -> bool {
    if l.is_nan() || r.is_nan() {
        return false;
    }
    match op {
        RelOp::Lt => l < r,
        RelOp::Le => l <= r,
        RelOp::Gt => l > r,
        RelOp::Ge => l >= r,
        RelOp::Ne => l != r,
    }
}

/// De to sidene av ulikheten.
struct Sides {
    left: Fun,
    right: Fun,
}

impl Sides {
    /// Er det eksakte punktet `exact` beviselig et annet enn den tilnærmede nullpunktet `near`
    /// for differansen? Slik er det når sidene tydelig er ulike i det eksakte punktet: en rot
    /// tett inntil en kant av definisjonsmengden (`e^(-11) = sqrt(x + 3)`).
    fn apart(&self, exact: f64, near: f64) -> bool {
        if rounding(exact, near) {
            return false;
        }
        let (l, r) = (self.left.at(exact), self.right.at(exact));
        let d = (l - r).abs();
        d.is_finite() && d > 1e-12 && d > 1e-9 * l.abs().max(r.abs())
    }
}

/// Nullpunktene og polene til `u` i hver `|u|` i `f`, merket for kontroll (der er `f` null
/// bare hvis den opprinnelige siden er det). Mellom dem har hver `u` fast fortegn.
fn kinks(f: &Node, var: &str, out: &mut Vec<solve::Root>) -> Result<()> {
    if let Node::Func(name, args) = f
        && name == "abs"
        && let [u] = args.as_slice()
        && u.depends_on(var)
    {
        let below = crate::factor::denominator(u)?;
        let parts = if below.depends_on(var) { vec![u.clone(), below] } else { vec![u.clone()] };
        for part in &parts {
            let roots = solve::zeros(&solve::prepare(part, var), var, Domain::Real, 0)?;
            if roots.all {
                return Err(CasError::CannotSolve);
            }
            out.extend(roots.list.into_iter().map(solve::Root::checked));
        }
    }
    for c in f.children() {
        kinks(c, var, out)?;
    }
    Ok(())
}

/// Nullpunktene til `f` når en `|u|` i den gjør `f` null på et helt intervall (L2-C-13).
/// Mellom knekkpunktene har hver `|u|` fast fortegn, så der er `f` et uttrykk uten
/// absoluttverdi, og nullpunktene til det i intervallet er nullpunktene til `f` der. Knekkpunktene
/// alene er ikke nok: `(x − 100)(|x − 1| + |x + 1| − 2)` skifter fortegn i 100.
///
/// Intervallene mellom knekkpunkter der `f` er null overalt, legges i `flat`.
fn piecewise_zeros(f: &Node, var: &str, flat: &mut Vec<(f64, f64)>) -> Result<Vec<solve::Root>> {
    let mut out = Vec::new();
    kinks(f, var, &mut out)?;
    if out.iter().any(|r| r.param.is_some()) {
        return unsupported(msg!("cas.trigInequality"));
    }
    let mut kinks: Vec<(f64, &Node)> =
        out.iter().filter_map(|r| Some((numeric::value(&r.value)?, &r.value))).collect();
    kinks.sort_by(|a, b| a.0.total_cmp(&b.0));
    // Ulike knekkpunkter som er samme flyttall (`10^17` og `10^17 + 1`), har et intervall mellom
    // seg som ikke kan prøves.
    if kinks.windows(2).any(|w| {
        w[0].0.total_cmp(&w[1].0).is_eq()
            && !simplify::is_zero(&node::sub(w[0].1.clone(), w[1].1.clone()))
    }) {
        return Err(CasError::CannotSolve);
    }
    let mut ends = vec![f64::NEG_INFINITY];
    ends.extend(kinks.iter().map(|k| k.0));
    ends.push(f64::INFINITY);
    ends.dedup();
    for w in ends.windows(2) {
        let (a, b) = (w[0], w[1]);
        let piece = without_abs(f, var, &piece_samples(a, b)?)?;
        let roots = solve::zeros(&solve::prepare(&piece, var), var, Domain::Real, 0)?;
        // Er `f` null på hele intervallet, vet vi det eksakt; prøvepunktene ville latt avrundingen
        // i `|x − 100| + |x − 100.001| − 0.001` avgjøre (runde 2: L2-C-2).
        if roots.all {
            flat.push((a, b));
            continue;
        }
        for r in roots.list {
            if r.param.is_some() {
                return unsupported(msg!("cas.trigInequality"));
            }
            let Some(v) = numeric::value(&r.value) else { continue };
            // Utenfor intervallet er det ikke `f` som er null; i kanten er det et knekkpunkt.
            let slack = 1e-9 * (1.0 + v.abs());
            if v > a - slack && v < b + slack {
                out.push(r.checked());
            }
        }
    }
    Ok(out)
}

/// Prøvepunkter inni det åpne intervallet `(a, b)`, der fortegnet til hver `u` prøves.
fn piece_samples(a: f64, b: f64) -> Result<Vec<f64>> {
    let samples: Vec<f64> = match (a.is_finite(), b.is_finite()) {
        (true, true) => [0.5, 0.01, 0.99].iter().map(|t| a + (b - a) * t).collect(),
        (false, true) => [1.0, 1e-3, 1e3].iter().map(|d| b - d).collect(),
        (true, false) => [1.0, 1e-3, 1e3].iter().map(|d| a + d).collect(),
        (false, false) => vec![0.0, -1e3, 1e3],
    };
    // Knekkpunkter som er (nesten) samme flyttall, har ingen punkter mellom seg.
    if samples.iter().any(|x| !(*x > a && *x < b)) {
        return Err(CasError::CannotSolve);
    }
    Ok(samples)
}

/// `f` med hver `|u|` byttet ut med `u` eller `−u` etter fortegnet til `u` i prøvepunktene.
/// Skifter `u` fortegn mellom dem, gir vi opp.
fn without_abs(f: &Node, var: &str, samples: &[f64]) -> Result<Node> {
    if !f.depends_on(var) {
        return Ok(f.clone());
    }
    if let Node::Func(name, args) = f
        && name == "abs"
        && let [u] = args.as_slice()
    {
        // Fortegnet avgjøres eksakt i prøvepunktet, ikke av avrundingen.
        let sign_at = |x: f64| -> Result<i8> {
            let at = node::num(BigRational::from_float(x).ok_or(CasError::CannotSolve)?);
            let value = simplify(&u.subs(var, &at)).map_err(|_| CasError::CannotSolve)?;
            simplify::sign_proven(&value).ok_or(CasError::CannotSolve)
        };
        let signs = samples.iter().map(|x| sign_at(*x)).collect::<Result<Vec<i8>>>()?;
        let inner = without_abs(u, var, samples)?;
        return if signs.iter().all(|s| *s > 0) {
            Ok(inner)
        } else if signs.iter().all(|s| *s < 0) {
            Ok(node::neg(inner))
        } else {
            Err(CasError::CannotSolve)
        };
    }
    let mut failed = None;
    let out = f.map(&mut |c| {
        without_abs(c, var, samples).unwrap_or_else(|e| {
            failed = Some(e);
            c.clone()
        })
    });
    failed.map_or(Ok(out), Err)
}

/// Er `f` null i roten `r`? Avgjort eksakt: `2·10^-7` er ikke null. Et tilnærmet punkt eller et
/// fortegn som ikke kan bevises, gir feil.
fn exact_zero(f: &Node, var: &str, r: &solve::Root) -> Result<bool> {
    if !r.exact {
        return Err(CasError::CannotSolve);
    }
    match simplify(&f.subs(var, &r.value)) {
        Ok(value) => simplify::sign_proven(&value).map(|s| s == 0).ok_or(CasError::CannotSolve),
        // Udefinert i punktet (en pol i `u`): ikke et nullpunkt.
        Err(CasError::Undefined) => Ok(false),
        Err(e) => Err(e),
    }
}

fn collect(
    points: &mut Vec<Critical>,
    f: &Node,
    var: &str,
    zero: bool,
    special: &[f64],
    sides: &Sides,
    flat: &mut Vec<(f64, f64)>,
) -> Result<()> {
    // Fra det stykkevise søket avgjøres hvert nullpunkt eksakt.
    let mut piecewise = false;
    let roots = match solve::zeros(&solve::prepare(f, var), var, Domain::Real, 0) {
        Ok(r) => r.list,
        Err(CasError::CannotSolve | CasError::TooLarge) => {
            let fun = Fun::new(f, var)?;
            let at = |x: f64| fun.at(x);
            let (found, truncated) = numeric::roots_global_around(&at, special);
            // Med uendelig mange fortegnsskifter blir svaret ufullstendig.
            if truncated || found.len() >= numeric::MAX_ROOTS {
                return unsupported(msg!("cas.manyIntervals"));
            }
            // Finner søket ingenting, vet vi ikke om det finnes fortegnsskifter.
            let (Some(first), Some(last)) = (found.first(), found.last()) else {
                return Err(CasError::CannotSolve);
            };
            if numeric::has_trig(f, var) && first.abs().max(last.abs()) > 40.0 {
                return Err(CasError::CannotSolve);
            }
            if numeric::changes_far_out(&at, *first, -1.0)
                || numeric::changes_far_out(&at, *last, 1.0)
            {
                return Err(CasError::CannotSolve);
            }
            found.into_iter().filter_map(solve::Root::approximate).collect()
        }
        // `|x − 1| + |x + 1| − 2` er null på hele `[−1, 1]`: knekkpunktene og nullpunktene
        // mellom dem blir delepunkter, og prøvepunktene avgjør hvert intervall (L2-C-13).
        Err(CasError::Unsupported(m)) if m.code == msg!("cas.infinitelyManySolutions").code => {
            piecewise = true;
            piecewise_zeros(f, var, flat)?
        }
        Err(e) => return Err(e),
    };
    for r in roots {
        if r.param.is_some() {
            return unsupported(msg!("cas.trigInequality"));
        }
        let Some(value) = numeric::value(&r.value) else { continue };
        // Falske røtter (etter kvadrering o.l.) er bare vanlige delepunkter.
        // En eksakt kandidat avgjøres eksakt: med toleranse er `(|x − 1| + |x + 1|)/10^6 − 10^-6`
        // null i ±1/2 (runde 2: L2-G-3).
        let zero = if !zero {
            false
        } else if piecewise {
            exact_zero(f, var, &r)?
        } else if !r.needs_check() {
            true
        } else {
            exact_zero(f, var, &r).unwrap_or_else(|_| solve::satisfies(f, var, &r))
        };
        let mut apart = false;
        let mut found = None;
        for p in points.iter_mut() {
            if !solve::same_value((&p.node, p.value, p.exact), (&r.value, value, r.exact)) {
                continue;
            }
            if p.zero && !p.exact && r.exact && sides.apart(value, p.value) {
                (p.apart, apart) = (true, true);
                continue;
            }
            found = Some(p);
            break;
        }
        match found {
            Some(p) => p.zero |= zero,
            None => points.push(Critical { node: r.value, value, exact: r.exact, zero, apart }),
        }
    }
    Ok(())
}

/// Sannhetsverdien i det åpne intervallet `(a, b)` uten delepunkter, etterprøvd i flere punkter.
/// Uenighet betyr at et delepunkt mangler eller at avrunding avgjør, og da gir vi opp. Der sidene
/// er like i flyttall, avgjør `exact` (fortegnet til den eksakte differansen i punktet).
fn between(
    op: RelOp,
    (l, r): (&Fun, &Fun),
    exact: &dyn Fn(f64) -> Option<i8>,
    domain: &[(Fun, &Constraint)],
    a: Option<f64>,
    b: Option<f64>,
) -> Result<bool> {
    let samples: Vec<f64> = match (a, b) {
        (None, None) => vec![0.3217, -0.8, -7.3, 4.9, -63.0, 71.0],
        (None, Some(b)) => {
            [1.0 + b.abs() * 1e-3, 1e-3, 0.37, 7.7, 53.0].iter().map(|d| b - d).collect()
        }
        (Some(a), None) => {
            [1.0 + a.abs() * 1e-3, 1e-3, 0.37, 7.7, 53.0].iter().map(|d| a + d).collect()
        }
        (Some(a), Some(b)) => [0.4871, 1e-5, 0.002, 0.02, 0.23, 0.77, 0.98, 0.998, 0.99999]
            .iter()
            .map(|t| a + (b - a) * t)
            .collect(),
    };
    // Delepunkter som er (nesten) samme flyttall, har ingen prøvepunkter mellom seg.
    let inside = |x: &f64| a.is_none_or(|a| *x > a) && b.is_none_or(|b| *x < b);
    let samples: Vec<f64> = samples.into_iter().filter(inside).collect();
    if samples.is_empty() {
        return Err(CasError::CannotSolve);
    }
    let mut verdict = None;
    let mut equal = false;
    let mut undefined = 0;
    for x in &samples {
        let (p, q) = (l.at(*x), r.at(*x));
        // Forenklingen kan ha utvidet definisjonsmengden (`e^(ln u)` blir `u`).
        let outside = domain.iter().any(|(g, c)| !c.admits(g.at(*x)));
        if outside || p.is_nan() || q.is_nan() {
            undefined += 1;
            continue;
        }
        // Like sider kan skille seg i siste siffer (`|x − 3| − |x + 1|` er 4 for x < −1), og
        // ulike sider kan bli like (`x + 2000000000001 > x + 2000000000000`): nær likhet avgjøres
        // eksakt, og kan den ikke det, gir vi opp.
        let t = if (p - q).abs() <= 1e-12 * p.abs().max(q.abs()) {
            match exact(*x) {
                Some(0) => {
                    equal = true;
                    continue;
                }
                Some(s) => compare(op, f64::from(s), 0.0),
                None => return Err(CasError::CannotSolve),
            }
        } else {
            compare(op, p, q)
        };
        if verdict.is_some_and(|v| v != t) {
            return Err(CasError::CannotSolve);
        }
        verdict = Some(t);
    }
    match verdict {
        Some(true) if undefined > 0 => Err(CasError::CannotSolve),
        // Like sider i noen prøvepunkter og ikke i andre: et nullintervall uten delepunkter rundt.
        Some(v) if equal && v != matches!(op, RelOp::Le | RelOp::Ge) => Err(CasError::CannotSolve),
        Some(v) => Ok(v),
        // Sidene er like i hele intervallet, eller udefinerte i hele intervallet.
        None => Ok(equal && matches!(op, RelOp::Le | RelOp::Ge)),
    }
}

/// `sign(u) > c` og lignende, skrevet om til ulikheter i `u`. `None` for andre ulikheter.
fn sign_relation(op: RelOp, lhs: &Expr, rhs: &Expr, var: &str) -> Option<Result<Vec<Piece>>> {
    let inner = |e: &Expr| match e {
        Expr::Call { name, args } if name == "sign" && args.len() == 1 => Some(args[0].clone()),
        _ => None,
    };
    let (u, other, sign_left) = match (inner(lhs), inner(rhs)) {
        (Some(u), None) => (u, rhs, true),
        (None, Some(u)) => (u, lhs, false),
        _ => return None,
    };
    if !u.free_symbols().contains(var) {
        return None;
    }
    let c = convert::from_expr(other).ok()?.as_num()?.clone();
    let holds = |s: i64| {
        let s = crate::arith::int(s);
        let (a, b) = if sign_left { (&s, &c) } else { (&c, &s) };
        match op {
            RelOp::Lt => a < b,
            RelOp::Le => a <= b,
            RelOp::Gt => a > b,
            RelOp::Ge => a >= b,
            RelOp::Ne => a != b,
        }
    };
    let with = |op: RelOp| Expr::relation(op, u.clone(), Expr::int(0));
    let both = |op, a, b| Expr::binary(op, with(a), with(b));
    let rewritten = match (holds(-1), holds(0), holds(1)) {
        (false, false, false) => return Some(Ok(Vec::new())),
        (false, false, true) => with(RelOp::Gt),
        (true, false, false) => with(RelOp::Lt),
        (false, true, false) => both(BinaryOp::And, RelOp::Ge, RelOp::Le),
        (false, true, true) => with(RelOp::Ge),
        (true, true, false) => with(RelOp::Le),
        (true, false, true) => with(RelOp::Ne),
        (true, true, true) => both(BinaryOp::Or, RelOp::Ge, RelOp::Le),
    };
    Some(set(&rewritten, var))
}

fn relation(expr: &Expr, op: RelOp, lhs: &Expr, rhs: &Expr, var: &str) -> Result<Vec<Piece>> {
    if let Some(pieces) = sign_relation(op, lhs, rhs, var) {
        return pieces;
    }
    let left = convert::from_expr(lhs)?;
    let right = convert::from_expr(rhs)?;
    let difference = node::sub(left.clone(), right.clone());
    if difference.symbols().iter().any(|s| s != var) {
        return unsupported(msg!("cas.inequalityUnknowns"));
    }
    let mut conditions = Vec::new();
    constraint::as_written(expr, var, &mut conditions);
    if difference.any(&|x| *x == Node::Const(node::Cn::I)) || solve::has_unreal_constant(expr) {
        return unsupported(msg!("cas.inequalityComplex"));
    }
    if numeric::has_steps(&difference) {
        return unsupported(msg!("cas.inequalitySteps"));
    }
    // Er sidene like (`(x² − 1)/(x + 1) ≤ x − 1`), skal ikke avrunding i flyttallene avgjøre:
    // samme side på begge sider gjør dem like overalt der uttrykket er definert.
    let identical = simplify::is_zero(&difference);
    let right_fun = if identical { Fun::new(&left, var)? } else { Fun::new(&right, var)? };
    let sides = Sides { left: Fun::new(&left, var)?, right: right_fun };
    let mut points = Vec::new();
    // Intervallene der differansen er null overalt (fra det stykkevise søket).
    let mut flat = Vec::new();
    if difference.depends_on(var) {
        let special = solve::boundaries(&conditions, var);
        collect(&mut points, &difference, var, true, &special, &sides, &mut flat)?;
        let denominator = crate::factor::denominator(&difference)?;
        if denominator.depends_on(var) {
            collect(&mut points, &denominator, var, false, &[], &sides, &mut Vec::new())?;
        }
    }
    for c in &conditions {
        collect(&mut points, c.argument(), var, false, &[], &sides, &mut Vec::new())?;
    }
    points
        .sort_by(|a, b| solve::compare_values((Some(&a.node), a.value), (Some(&b.node), b.value)));
    let Sides { left: l, right: r } = &sides;
    let domain = conditions
        .iter()
        .map(|c| Ok((Fun::new(c.argument(), var)?, c)))
        .collect::<Result<Vec<_>>>()?;
    // Fortegnet til den eksakte differansen i et prøvepunkt der flyttallene ikke skiller sidene.
    let exact_at = |at: &Node| -> Option<i8> {
        if identical {
            return Some(0);
        }
        simplify::sign_proven(&simplify(&difference.subs(var, at)).ok()?)
    };
    let exact = |x: f64| exact_at(&node::num(BigRational::from_float(x)?));
    // Annenhver gang et åpent intervall og et punkt.
    let mut truth = Vec::with_capacity(points.len() * 2 + 1);
    for i in 0..=points.len() {
        let low = i.checked_sub(1).map(|j| points[j].value);
        let high = points.get(i).map(|p| p.value);
        let zero_here = domain.is_empty()
            && matches!((low, high), (Some(a), Some(b))
                if flat.iter().any(|(x, y)| *x <= a && b <= *y));
        truth.push(match zero_here {
            true => matches!(op, RelOp::Le | RelOp::Ge),
            false => between(op, (l, r), &exact, &domain, low, high)?,
        });
        let Some(p) = points.get(i) else { break };
        let defined = conditions.iter().all(|c| holds(c, var, p));
        let value = if !defined {
            false
        } else if p.zero {
            matches!(op, RelOp::Le | RelOp::Ge)
        } else {
            let (a, b) = (l.at(p.value), r.at(p.value));
            if !(a.is_finite() && b.is_finite()) {
                false
            } else if p.exact && (a - b).abs() <= 1e-12 * a.abs().max(b.abs()) {
                // Nesten like sider i et eksakt punkt avgjøres eksakt, som i `between`.
                let s = exact_at(&p.node).ok_or(CasError::CannotSolve)?;
                compare(op, f64::from(s), 0.0)
            } else {
                compare(op, a, b)
            }
        };
        truth.push(value);
    }
    let end = |i: usize, closed: bool| {
        let p = &points[i];
        End { node: Some(p.node.clone()), value: p.value, closed, exact: p.exact, apart: p.apart }
    };
    let mut out = Vec::new();
    let mut start: Option<End> = None;
    for (k, t) in truth.iter().enumerate() {
        let is_point = k % 2 == 1;
        if *t {
            if start.is_none() {
                start = Some(if is_point {
                    end(k / 2, true)
                } else if k == 0 {
                    End::infinite(f64::NEG_INFINITY)
                } else {
                    end(k / 2 - 1, false)
                });
            }
        } else if let Some(low) = start.take() {
            // Forrige element var det siste sanne.
            let high = if is_point { end(k / 2, false) } else { end(k / 2 - 1, true) };
            out.push(Piece { low, high });
        }
    }
    if let Some(low) = start {
        out.push(Piece { low, high: End::infinite(f64::INFINITY) });
    }
    Ok(out)
}

fn holds(c: &Constraint, var: &str, p: &Critical) -> bool {
    c.satisfied(&c.argument().subs(var, &p.node), p.exact) == Some(true)
}

fn set(expr: &Expr, var: &str) -> Result<Vec<Piece>> {
    match expr {
        Expr::Relation { op, lhs, rhs } => relation(expr, *op, lhs, rhs, var),
        Expr::Binary { op: BinaryOp::And, lhs, rhs } => {
            Ok(intersect(&set(lhs, var)?, &set(rhs, var)?))
        }
        Expr::Binary { op: BinaryOp::Or, lhs, rhs } => {
            let mut all = set(lhs, var)?;
            all.extend(set(rhs, var)?);
            Ok(union(all))
        }
        Expr::List(items) => {
            let mut acc: Option<Vec<Piece>> = None;
            for item in items {
                let s = set(item, var)?;
                acc = Some(match acc {
                    Some(a) => intersect(&a, &s),
                    None => s,
                });
            }
            Ok(acc.unwrap_or_default())
        }
        Expr::Equation { .. } => {
            let roots = solve::equation(expr, var, Domain::Real)?;
            if roots.all {
                return defined(expr, var);
            }
            let mut out = Vec::new();
            for r in roots.list {
                // En løsning uten tallverdi (periodisk eller med parametre) kan ikke
                // krysses med de andre betingelsene her, og må ikke bare falle bort.
                let value = match numeric::value(&r.value) {
                    Some(v) if r.param.is_none() => v,
                    _ => return unsupported(msg!("cas.boundUndecided")),
                };
                let e =
                    End { node: Some(r.value), value, closed: true, exact: r.exact, apart: false };
                out.push(Piece { low: e.clone(), high: e });
            }
            Ok(out)
        }
        _ => unsupported(msg!("cas.expectedInequality")),
    }
}

/// Der `expr` er definert, slik det er skrevet: en identitet som `x/x = 1` gjelder bare der
/// (`x ≠ 0`), og ikke på hele tallinja.
fn defined(expr: &Expr, var: &str) -> Result<Vec<Piece>> {
    let mut conditions = Vec::new();
    constraint::as_written(expr, var, &mut conditions);
    let mut acc =
        vec![Piece { low: End::infinite(f64::NEG_INFINITY), high: End::infinite(f64::INFINITY) }];
    for c in &conditions {
        let op = match c {
            Constraint::NonZero(_) => RelOp::Ne,
            Constraint::Positive(_) => RelOp::Gt,
            Constraint::NonNegative(_) => RelOp::Ge,
        };
        let condition = Expr::relation(op, convert::to_expr(c.argument())?, Expr::int(0));
        acc = intersect(&acc, &set(&condition, var)?);
    }
    Ok(acc)
}

fn end_expr(e: &End) -> Result<Expr> {
    match &e.node {
        Some(n) => {
            let x = convert::to_expr(n)?;
            if e.exact { Ok(x) } else { numeric::approximate(&x, 12) }
        }
        None => {
            let inf = Expr::Constant(Constant::Infinity);
            Ok(if e.value < 0.0 { Expr::negate(inf) } else { inf })
        }
    }
}

/// Løs en ulikhet, eller flere kombinert med «og»/«eller».
pub(crate) fn solve_inequality(expr: &Expr, var: &str) -> Result<Vec<Solution>> {
    if let Some(solutions) = equation_with_bounds(expr, var)? {
        return Ok(solutions);
    }
    let pieces = match set(expr, var) {
        Ok(pieces) => pieces,
        // Periodiske ulikheter med grenser på begge sider telles opp over vinduet.
        Err(e @ (CasError::CannotSolve | CasError::Unsupported(_))) if opens_window(&e) => {
            return match inequality_with_bounds(expr, var)? {
                Some(solutions) => Ok(solutions),
                None => periodic_inequality(expr, var)?.ok_or(e),
            };
        }
        Err(e) => return Err(e),
    };
    pieces
        .iter()
        .map(|p| {
            if p.low.node.is_none() && p.high.node.is_none() {
                return Ok(Solution::All { vars: vec![var.to_owned()] });
            }
            if p.low.node.is_some() && p.high.node.is_some() && same(&p.low, &p.high) {
                return Ok(Solution::Values {
                    values: vec![(var.to_owned(), end_expr(&p.low)?)],
                    exact: p.low.exact,
                    conditions: Vec::new(),
                });
            }
            Ok(Solution::Interval {
                conditions: vec![],
                var: var.to_owned(),
                interval: Expr::Interval {
                    start: Box::new(end_expr(&p.low)?),
                    end: Box::new(end_expr(&p.high)?),
                    start_closed: p.low.closed,
                    end_closed: p.high.closed,
                },
            })
        })
        .collect()
}

fn periodic_inequality(expr: &Expr, var: &str) -> Result<Option<Vec<Solution>>> {
    // Alle forekomster av den ukjente må ligge i en trigonometrisk funksjon
    // med samme vinkelfart. Ellers kan ikke ett vindu gjentas.
    fn scan(e: &Expr, var: &str, speed: &mut Option<Node>) -> Option<()> {
        if !e.free_symbols().contains(var) {
            return Some(());
        }
        if let Expr::Call { name, args } = e
            && matches!(name.as_str(), "sin" | "cos" | "tan" | "cot")
            && let [arg] = args.as_slice()
        {
            let f = convert::from_expr(arg).ok()?;
            let row = crate::linear::linear_row(&f, &[var.to_owned()]).ok()??;
            let mut a = row[0].clone();
            let v = skolecas_expr::eval_f64(&convert::to_expr(&a).ok()?, &skolecas_expr::EmptyEnv)
                .ok()?;
            if !v.is_finite() || v == 0. {
                return None;
            }
            if v < 0. {
                a = node::neg(a);
            }
            if speed.as_ref().is_some_and(|b| *b != a) {
                return None;
            }
            *speed = Some(a);
            return Some(());
        }
        if matches!(e, Expr::Symbol(_)) {
            return None;
        }
        for child in e.children() {
            scan(child, var, speed)?;
        }
        Some(())
    }
    let mut speed = None;
    if scan(expr, var, &mut speed).is_none() {
        return Ok(None);
    }
    let Some(a) = speed else { return Ok(None) };
    let period = node::div(node::mul(vec![node::n(2), node::pi()]), a);
    let mut out = crate::interval::solve(
        expr,
        var,
        &Expr::int(0),
        &convert::to_expr(&period)?,
        (true, false),
    )?;
    let known = expr.free_symbols();
    let Some(&k) = crate::angle::PERIODIC_NAMES.iter().find(|n| !known.contains(**n)) else {
        return Ok(None);
    };
    let shift = |e: &Expr| {
        convert::to_expr(&node::add(vec![
            convert::from_expr(e)?,
            node::mul(vec![period.clone(), node::sym(k)]),
        ]))
    };
    for s in &mut out {
        match s {
            Solution::Interval {
                interval: Expr::Interval { start, end, .. }, conditions, ..
            } => {
                **start = shift(start)?;
                **end = shift(end)?;
                conditions.push(Expr::call(crate::angle::INTEGER, vec![Expr::symbol(k)]));
            }
            Solution::Values { values, .. } => {
                for (_, e) in values {
                    *e = shift(e)?;
                }
            }
            _ => {}
        }
    }
    Ok(Some(out))
}

/// Feil som betyr at ulikheten ikke lar seg løse på hele tallinja (uendelig mange delepunkter),
/// men kanskje på et vindu.
fn opens_window(e: &CasError) -> bool {
    match e {
        CasError::CannotSolve => true,
        CasError::Unsupported(m) => {
            m.code == msg!("cas.trigInequality").code || m.code == msg!("cas.manyIntervals").code
        }
        _ => false,
    }
}

/// Ulikheter (og likninger) med grenser på begge sider av den ukjente, `{f(t) > c, t >= 0,
/// t <= 24}`, løses som `Løs(…, 0 <= t <= 24; t)`: periodiske delepunkter settes inn for k i vinduet.
fn inequality_with_bounds(expr: &Expr, var: &str) -> Result<Option<Vec<Solution>>> {
    let mut leaves = Vec::new();
    conjuncts(expr, &mut leaves);
    let mut bounds = Vec::new();
    let mut rest: Vec<Expr> = Vec::new();
    for leaf in leaves {
        match bound_of(leaf, var) {
            Some(b) => bounds.push(b),
            None => rest.push(leaf.clone()),
        }
    }
    let (Some(low), Some(high)) = window(&bounds) else { return Ok(None) };
    if rest.is_empty() {
        return Ok(None);
    }
    if empty_window(&low, &high)? {
        return Ok(Some(Vec::new()));
    }
    let ((_, ln, lc), (_, hn, hc)) = (low, high);
    let inner = match rest.as_slice() {
        [one] => one.clone(),
        _ => Expr::List(rest),
    };
    let (a, b) = (convert::to_expr(&ln)?, convert::to_expr(&hn)?);
    crate::interval::solve(&inner, var, &a, &b, (lc, hc)).map(Some)
}

// En likning med grenser på den ukjente: `{cos(x) = 1/2, x > 0, x < 2π}`.

/// Leddene i en konjunksjon (liste eller «og»).
fn conjuncts<'a>(e: &'a Expr, out: &mut Vec<&'a Expr>) {
    match e {
        Expr::List(items) => items.iter().for_each(|i| conjuncts(i, out)),
        Expr::Binary { op: BinaryOp::And, lhs, rhs } => {
            conjuncts(lhs, out);
            conjuncts(rhs, out);
        }
        other => out.push(other),
    }
}

fn mirrored(op: RelOp) -> RelOp {
    match op {
        RelOp::Lt => RelOp::Gt,
        RelOp::Le => RelOp::Ge,
        RelOp::Gt => RelOp::Lt,
        RelOp::Ge => RelOp::Le,
        RelOp::Ne => RelOp::Ne,
    }
}

/// `var op grense` med en grense uten symboler.
struct Bound {
    op: RelOp,
    node: Node,
    value: f64,
}

fn bound_of(e: &Expr, var: &str) -> Option<Bound> {
    let Expr::Relation { op, lhs, rhs } = e else { return None };
    let (op, other) = match (&**lhs, &**rhs) {
        (Expr::Symbol(s), o) if s == var => (*op, o),
        (o, Expr::Symbol(s)) if s == var => (mirrored(*op), o),
        _ => return None,
    };
    if op == RelOp::Ne || !other.free_symbols().is_empty() {
        return None;
    }
    let node = simplify(&convert::from_expr(other).ok()?).ok()?;
    let value = numeric::value(&node)?;
    Some(Bound { op, node, value })
}

/// Den strengeste nedre eller øvre grensen: `(verdi, node, lukket)`.
type Edge = (f64, Node, bool);

/// Er det ingen tall mellom grensene? Grenser som er like i flyttall, sammenlignes eksakt:
/// `10^17 + 4 < x < 10^17 + 5` er ikke tomt. Kan det ikke avgjøres, gir vi opp.
fn empty_window((lv, ln, lc): &Edge, (hv, hn, hc): &Edge) -> Result<bool> {
    if (lv - hv).abs() > 1e-12 * lv.abs().max(hv.abs()) {
        return Ok(lv > hv);
    }
    match simplify::sign_proven(&simplify(&node::sub(hn.clone(), ln.clone()))?) {
        Some(0) => Ok(!(*lc && *hc)),
        Some(s) => Ok(s < 0),
        None => Err(CasError::CannotSolve),
    }
}

#[expect(clippy::float_cmp, reason = "et endepunkt som er det samme tallet")]
fn window(bounds: &[Bound]) -> (Option<Edge>, Option<Edge>) {
    let (mut low, mut high): (Option<Edge>, Option<Edge>) = (None, None);
    for b in bounds {
        let closed = matches!(b.op, RelOp::Ge | RelOp::Le);
        let lower = matches!(b.op, RelOp::Gt | RelOp::Ge);
        let slot = if lower { &mut low } else { &mut high };
        let tighter = match slot {
            None => true,
            Some((v, _, c)) => {
                let beyond = if lower { b.value > *v } else { b.value < *v };
                beyond || (b.value == *v && *c && !closed)
            }
        };
        if tighter {
            *slot = Some((b.value, b.node.clone(), closed));
        }
    }
    (low, high)
}

/// Hva som er bevist om fortegnet til en differanse.
#[derive(Clone, Copy, PartialEq)]
enum Sig {
    Pos,
    Neg,
    NonNeg,
    NonPos,
    Zero,
    Unknown,
}

fn sig(d: &Node) -> Sig {
    let a = crate::condition::Assumptions::new();
    if d.is_zero() {
        Sig::Zero
    } else if sign::positive(d, &a) {
        Sig::Pos
    } else if sign::negative(d, &a) {
        Sig::Neg
    } else if sign::nonneg(d, &a) {
        Sig::NonNeg
    } else if sign::nonpos(d, &a) {
        Sig::NonPos
    } else {
        Sig::Unknown
    }
}

/// Fortegnet til `r - b`. Er begge sider positive, avgjør logaritmene det samme.
fn difference(r: &Node, b: &Node) -> Result<(Sig, Node)> {
    let a = crate::condition::Assumptions::new();
    let d = simplify(&node::sub(r.clone(), b.clone()))?;
    let found = sig(&d);
    if found != Sig::Unknown || !(sign::positive(r, &a) && sign::positive(b, &a)) {
        return Ok((found, d));
    }
    let ln = |x: &Node| simplify(&Node::Func("ln".into(), vec![x.clone()]));
    let d = simplify(&node::sub(ln(r)?, ln(b)?))?;
    Ok((sig(&d), d))
}

/// Svaret på `rot op grense`: oppfylt, brutt, eller bare oppfylt der differansen er null.
#[derive(PartialEq)]
enum Fit {
    Yes,
    No,
    Edge,
}

fn fit(op: RelOp, s: Sig) -> Option<Fit> {
    use {Fit::*, Sig::*};
    Some(match (op, s) {
        (RelOp::Gt, Pos) | (RelOp::Ge, Pos | NonNeg | Zero) => Yes,
        (RelOp::Lt, Neg) | (RelOp::Le, Neg | NonPos | Zero) => Yes,
        (RelOp::Gt, Neg | NonPos | Zero) | (RelOp::Ge, Neg) => No,
        (RelOp::Lt, Pos | NonNeg | Zero) | (RelOp::Le, Pos) => No,
        (RelOp::Ge, NonPos) | (RelOp::Le, NonNeg) => Edge,
        _ => return None,
    })
}

/// Periodiske løsninger med en grense bare på én side (`sin(x) = 0, x ≥ 0`): hver familie får
/// en grense på heltallsparameteren (`k ≥ 0`), og løsninger uten parameter må oppfylle grensene.
fn one_sided(roots: &[solve::Root], bounds: &[Bound], var: &str) -> Result<Vec<Solution>> {
    let x = node::sym(var);
    let constraints: Vec<Constraint> = bounds
        .iter()
        .map(|b| {
            let lower = matches!(b.op, RelOp::Gt | RelOp::Ge);
            let g = if lower {
                node::sub(x.clone(), b.node.clone())
            } else {
                node::sub(b.node.clone(), x.clone())
            };
            match b.op {
                RelOp::Gt | RelOp::Lt => Constraint::Positive(g),
                _ => Constraint::NonNegative(g),
            }
        })
        .collect();
    let zero = node::n(0);
    let test = solve::Test { conditions: &constraints, guards: &[], f: &zero, var };
    let mut out = Vec::new();
    for r in roots {
        let conditions = match &r.param {
            None if constraints.iter().all(|c| c.holds(var, r)) => Vec::new(),
            None => continue,
            Some(param) => {
                // Prøv medlemmene rundt stedet der den første grensen skjærer familien.
                let center = bounds
                    .first()
                    .and_then(|b| {
                        let (origin, step) = crate::analysis::periodic::linear_in(&r.value, param)?;
                        Some(((b.value - origin) / step).round() as i64)
                    })
                    .unwrap_or(0);
                let Some(limits) = solve::family_limits(r, &test, center) else {
                    return unsupported(msg!("cas.boundUndecided"));
                };
                limits
                    .constraints(&node::sym(param))
                    .iter()
                    .map(crate::condition::relation)
                    .collect::<Result<_>>()?
            }
        };
        let shown = if r.exact {
            convert::to_expr(&r.value)?
        } else {
            numeric::approximate(&convert::to_expr(&r.value)?, 12)?
        };
        out.push(Solution::Values {
            values: vec![(var.to_owned(), shown)],
            exact: r.exact,
            conditions,
        });
    }
    Ok(out)
}

/// Én likning krysset med grenser på den ukjente. `None` når de vanlige delepunktene rekker
/// (alle løsninger er tall). Periodiske løsninger telles opp i vinduet fra grensene, og
/// løsninger med parametre prøves mot grensene symbolsk. Det som ikke kan avgjøres, gir feil.
fn equation_with_bounds(expr: &Expr, var: &str) -> Result<Option<Vec<Solution>>> {
    let mut leaves = Vec::new();
    conjuncts(expr, &mut leaves);
    let mut equations = leaves.iter().filter(|e| matches!(e, Expr::Equation { .. }));
    let (Some(equation), None) = (equations.next(), equations.next()) else { return Ok(None) };
    let bounds: Option<Vec<Bound>> = leaves
        .iter()
        .filter(|e| !matches!(e, Expr::Equation { .. }))
        .map(|e| bound_of(e, var))
        .collect();
    let Some(bounds) = bounds.filter(|b| !b.is_empty()) else { return Ok(None) };
    let roots = match solve::equation(equation, var, Domain::Real) {
        // En familie der bare noen medlemmer er definert (`cos(x)/(1 + sin(x)) = 0`), kan løses
        // i et begrenset intervall, medlem for medlem (L2-C-4).
        Err(e) if crate::interval::retry_between(&e) => {
            let (Some(low), Some(high)) = window(&bounds) else { return Err(e) };
            if empty_window(&low, &high)? {
                return Ok(Some(Vec::new()));
            }
            let ((_, ln, lc), (_, hn, hc)) = (low, high);
            let (a, b) = (convert::to_expr(&ln)?, convert::to_expr(&hn)?);
            return crate::interval::solve(equation, var, &a, &b, (lc, hc)).map(Some);
        }
        other => other?,
    };
    if roots.all {
        return Ok(None);
    }
    if roots.list.iter().any(|r| r.param.is_some()) {
        let (Some(low), Some(high)) = window(&bounds) else {
            return one_sided(&roots.list, &bounds, var).map(Some);
        };
        if empty_window(&low, &high)? {
            return Ok(Some(Vec::new()));
        }
        let ((_, ln, lc), (_, hn, hc)) = (low, high);
        let (a, b) = (convert::to_expr(&ln)?, convert::to_expr(&hn)?);
        return crate::interval::solve(equation, var, &a, &b, (lc, hc)).map(Some);
    }
    if roots.list.iter().all(|r| numeric::value(&r.value).is_some()) {
        return Ok(None);
    }
    // Røtter med parametre: avgjør hver grense ut fra fortegnet til differansen.
    let mut candidates = Vec::new();
    for r in &roots.list {
        let mut fits = Vec::new();
        for b in &bounds {
            let (s, d) = difference(&r.value, &b.node)?;
            match fit(b.op, s) {
                Some(f) => fits.push((f, d)),
                None => return unsupported(msg!("cas.boundUndecided")),
            }
        }
        candidates.push((r, fits));
    }
    let mut out = Vec::new();
    for (i, (r, fits)) in candidates.iter().enumerate() {
        if fits.iter().any(|(f, _)| *f == Fit::No) {
            continue;
        }
        if fits.iter().any(|(f, _)| *f == Fit::Edge) {
            // Bare oppfylt der differansen er null. Den kan falle bort når en annen, oppfylt rot
            // har motsatt differanse, for da er de to like akkurat der.
            let covered = fits.iter().enumerate().all(|(k, (f, d))| {
                *f != Fit::Edge
                    || candidates.iter().enumerate().any(|(j, (_, other))| {
                        j != i
                            && other.iter().all(|(g, _)| *g == Fit::Yes)
                            && simplify(&node::add(vec![d.clone(), other[k].1.clone()]))
                                .is_ok_and(|s| s.is_zero())
                    })
            });
            if covered {
                continue;
            }
            return unsupported(msg!("cas.boundUndecided"));
        }
        let shown = if r.exact {
            convert::to_expr(&r.value)?
        } else {
            numeric::approximate(&convert::to_expr(&r.value)?, 12)?
        };
        out.push(Solution::Values {
            values: vec![(var.to_owned(), shown)],
            exact: r.exact,
            conditions: Vec::new(),
        });
    }
    Ok(Some(out))
}
