//! Fortegnsskjemaet: samler kritiske punkter og setter sammen løsningsmengden til en ulikhet.

use num_rational::BigRational;
use setika_expr::msg;

use setika_expr::{BinaryOp, Constant, Expr, RelOp};

use super::pieces::{
    Critical, End, Piece, Sides, compare, exact_zero, intersect, piecewise_zeros, union,
};
use crate::constraint::{self, Constraint};
use crate::convert;
use crate::decimal;
use crate::error::{CasError, Result, unsupported};
use crate::node::{self, Node};
use crate::numeric::{self, Fun};
use crate::simplify::{self, simplify};
use crate::solve::{self, Domain};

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
            // Grensene kommer fra søket og er ikke bevist fullstendige (E20a).
            crate::budget::mark_searched();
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

/// Hva et prøvepunkt sier om en ulikhet.
enum Probe {
    Undefined,
    /// Sidene er beviselig like.
    Equal,
    Holds(bool),
    /// Flyttallene skiller ikke sidene, og fortegnet lar seg ikke bevise.
    Unknown,
}

/// Hvor mange ganger et prøvepunkt som ikke avgjør noe, trekkes nærmere (en åttedel hver gang).
const PULLS: i32 = 8;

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
    let probe = |x: f64| {
        // Forenklingen kan ha utvidet definisjonsmengden (`e^(ln u)` blir `u`).
        if domain.iter().any(|(g, c)| !c.admits(g.at(x))) {
            return Probe::Undefined;
        }
        let (p, q) = (l.at(x), r.at(x));
        if (p - q).is_nan() {
            let lost = l.overflows(x) || r.overflows(x);
            return if lost { Probe::Unknown } else { Probe::Undefined };
        }
        // Like sider kan skille seg i siste siffer (`|x − 3| − |x + 1|` er 4 for x < −1), og
        // ulike sider kan bli like (`x + 2000000000001 > x + 2000000000000`): nær likhet avgjøres
        // eksakt.
        if (p - q).abs() <= 1e-12 * p.abs().max(q.abs()).min(f64::MAX) {
            return match exact(x) {
                Some(0) => Probe::Equal,
                Some(s) => Probe::Holds(compare(op, f64::from(s), 0.0)),
                None => Probe::Unknown,
            };
        }
        Probe::Holds(compare(op, p, q))
    };
    // Langt ute blir `e^(1000x)` uendelig og `e^(-x^2)` null i flyttall. Fortegnet er det samme i
    // hele intervallet, så da prøves det nærmere.
    let near = match (a, b) {
        (Some(a), Some(b)) => {
            if a.abs() <= b.abs() {
                a
            } else {
                b
            }
        }
        (a, b) => a.or(b).unwrap_or(0.0),
    };
    let mut verdict = None;
    let mut equal = false;
    let mut undefined = 0;
    for x in samples {
        let seen = (0..=PULLS)
            .map(|k| near + (x - near) * 0.125f64.powi(k))
            .filter(inside)
            .map(&probe)
            .find(|p| !matches!(p, Probe::Unknown));
        match seen {
            Some(Probe::Undefined) => undefined += 1,
            Some(Probe::Equal) => equal = true,
            Some(Probe::Holds(t)) if verdict.is_none_or(|v| v == t) => verdict = Some(t),
            _ => return Err(CasError::CannotSolve),
        }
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
    constraint::computed_range(expr, var, &mut conditions);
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
    let denominator = crate::factor::denominator(&difference)?;
    // Et eksakt nullpunkt i nevneren er en pol, selv når flyttallene ikke opphever hverandre
    // (`x²·ln 10 + x·ln 10 − 6·ln 10` i x = −3 blir et stort, endelig tall).
    let pole = |p: &Critical| {
        p.exact
            && denominator.depends_on(var)
            && simplify(&denominator.subs(var, &p.node)).is_ok_and(|d| simplify::is_zero(&d))
    };
    // Intervallene der differansen er null overalt (fra det stykkevise søket).
    let mut flat = Vec::new();
    if difference.depends_on(var) {
        let special = solve::boundaries(&conditions, var);
        collect(&mut points, &difference, var, true, &special, &sides, &mut flat)?;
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
        let value = if !defined || pole(p) {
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

pub(super) fn set(expr: &Expr, var: &str) -> Result<Vec<Piece>> {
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

pub(super) fn end_expr(e: &End) -> Result<Expr> {
    match &e.node {
        Some(n) => {
            let x = convert::to_expr(n)?;
            if e.exact {
                return Ok(x);
            }
            // En grense funnet ved søk er en tilnærming, og svaret skal vises med «≈» (E58).
            crate::budget::mark_approximated();
            decimal::approximate(&x, 12)
        }
        None => {
            let inf = Expr::Constant(Constant::Infinity);
            Ok(if e.value < 0.0 { Expr::negate(inf) } else { inf })
        }
    }
}
