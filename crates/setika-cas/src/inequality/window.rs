//! Ulikheter med grenser på begge sider og periodiske ulikheter, talt opp over et vindu.

use setika_expr::msg;

use setika_expr::{BinaryOp, Expr, RelOp};

use crate::condition::Assumptions;
use crate::constraint::Constraint;
use crate::convert;
use crate::decimal;
use crate::error::{CasError, Result, unsupported};
use crate::node::{self, Node};
use crate::numeric::{self, Fun};
use crate::sign;
use crate::simplify::{self, simplify};
use crate::solve::{self, Domain, Solution};

pub(super) fn periodic_inequality(expr: &Expr, var: &str) -> Result<Option<Vec<Solution>>> {
    // Alle forekomster av den ukjente må ligge i en trigonometrisk funksjon
    // med samme vinkelfart. Ellers kan ikke ett vindu gjentas.
    // `half`: bare `tan` og `cot`, som gjentar seg to ganger på en runde.
    fn scan(e: &Expr, var: &str, speed: &mut Option<Node>, half: &mut bool) -> Option<()> {
        if !e.free_symbols().contains(var) {
            return Some(());
        }
        if let Expr::Call { name, args } = e
            && matches!(name.as_str(), "sin" | "cos" | "tan" | "cot")
            && let [arg] = args.as_slice()
        {
            *half &= matches!(name.as_str(), "tan" | "cot");
            let f = convert::from_expr(arg).ok()?;
            let row = crate::linear::linear_row(&f, &[var.to_owned()]).ok()??;
            let mut a = row[0].clone();
            let v =
                setika_expr::eval_f64(&convert::to_expr(&a).ok()?, &setika_expr::EmptyEnv).ok()?;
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
            scan(child, var, speed, half)?;
        }
        Some(())
    }
    let (mut speed, mut half) = (None, true);
    if scan(expr, var, &mut speed, &mut half).is_none() {
        return Ok(None);
    }
    let Some(a) = speed else { return Ok(None) };
    let turn = if half { node::pi() } else { node::mul(vec![node::n(2), node::pi()]) };
    let period = simplify(&node::div(turn, a))?;
    let mut out = crate::interval::solve(
        expr,
        var,
        &Expr::int(0),
        &convert::to_expr(&period)?,
        (true, false),
    )?;
    if joined_across(&mut out, &period)? {
        return Ok(Some(vec![Solution::All { vars: vec![var.to_owned()] }]));
    }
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

/// Vinduet `[0, periode)` deler en sammenhengende bit som går over skillet: `cos(x) > 0` ga
/// `[0, π/2)` og `(3π/2, 2π)`. Den siste biten fortsetter i den første fra neste periode. Sant når
/// hele perioden er løsning, altså alle tall.
fn joined_across(pieces: &mut Vec<Solution>, period: &Node) -> Result<bool> {
    let at = |e: &Expr| convert::from_expr(e).and_then(|n| simplify(&n));
    let Some(Solution::Interval { interval: Expr::Interval { end, .. }, conditions, .. }) =
        pieces.last()
    else {
        return Ok(false);
    };
    if !conditions.is_empty() || at(end)? != *period {
        return Ok(false);
    }
    let (rest, closed) = match pieces.first() {
        Some(Solution::Interval {
            interval: Expr::Interval { start, end, start_closed: true, end_closed },
            conditions,
            ..
        }) if conditions.is_empty() && at(start)?.is_zero() => (at(end)?, *end_closed),
        Some(Solution::Values { values, conditions, .. }) if conditions.is_empty() => {
            match values.as_slice() {
                [(_, zero)] if at(zero)?.is_zero() => (node::n(0), true),
                _ => return Ok(false),
            }
        }
        _ => return Ok(false),
    };
    if pieces.len() == 1 {
        return Ok(true);
    }
    let through = convert::to_expr(&simplify(&node::add(vec![rest, period.clone()]))?)?;
    pieces.remove(0);
    if let Some(Solution::Interval { interval: Expr::Interval { end, end_closed, .. }, .. }) =
        pieces.last_mut()
    {
        (**end, *end_closed) = (through, closed);
    }
    Ok(false)
}

/// Feil som betyr at ulikheten ikke lar seg løse på hele tallinja (uendelig mange delepunkter),
/// men kanskje på et vindu.
pub(super) fn opens_window(e: &CasError) -> bool {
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
pub(super) fn inequality_with_bounds(expr: &Expr, var: &str) -> Result<Option<Vec<Solution>>> {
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
pub(super) fn conjuncts<'a>(e: &'a Expr, out: &mut Vec<&'a Expr>) {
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

/// Én rot med én parameter (`x = 2(y − 1)/5` med `0 <= x <= 4`): grensene på den ukjente blir et
/// vilkår på parameteren, løst som en ulikhet (`1 <= y <= 11`), og svaret står med vilkåret
/// (E58 (8)). `None` når roten har flere parametre eller ulikheten ikke kan løses.
fn bounds_on_parameter(
    root: &solve::Root,
    bounds: &[Bound],
    var: &str,
) -> Result<Option<Vec<Solution>>> {
    let symbols = root.value.symbols();
    let mut names = symbols.iter().filter(|s| *s != var);
    let (Some(parameter), None) = (names.next(), names.next()) else { return Ok(None) };
    if root.param.is_some() {
        return Ok(None);
    }
    let value = root.to_expr()?;
    let mut condition: Option<Expr> = None;
    for b in bounds {
        let relation = Expr::relation(b.op, value.clone(), convert::to_expr(&b.node)?);
        condition = Some(match condition {
            Some(c) => Expr::binary(BinaryOp::And, c, relation),
            None => relation,
        });
    }
    let Some(condition) = condition else { return Ok(None) };
    let Ok(pieces) = crate::inequality::solve_inequality(&condition, parameter) else {
        return Ok(None);
    };
    let mut out = Vec::new();
    for piece in pieces {
        let conditions = match &piece {
            Solution::All { .. } => Vec::new(),
            other if other.conditions().is_empty() => vec![other.to_expr()],
            _ => return Ok(None),
        };
        out.push(Solution::Values {
            values: vec![(var.to_owned(), value.clone())],
            exact: root.exact,
            conditions,
        });
    }
    Ok(Some(out))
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

fn sig(d: &Node, a: &Assumptions) -> Sig {
    if d.is_zero() {
        Sig::Zero
    } else if sign::positive(d, a) {
        Sig::Pos
    } else if sign::negative(d, a) {
        Sig::Neg
    } else if sign::nonneg(d, a) {
        Sig::NonNeg
    } else if sign::nonpos(d, a) {
        Sig::NonPos
    } else {
        Sig::Unknown
    }
}

/// Fortegnet til `r - b`. Er begge sider positive, avgjør logaritmene det samme.
fn difference(r: &Node, b: &Node, a: &Assumptions) -> Result<(Sig, Node)> {
    let d = simplify(&node::sub(r.clone(), b.clone()))?;
    let found = sig(&d, a);
    if found != Sig::Unknown || !(sign::positive(r, a) && sign::positive(b, a)) {
        return Ok((found, d));
    }
    let ln = |x: &Node| simplify(&Node::Func("ln".into(), vec![x.clone()]));
    let d = simplify(&node::sub(ln(r)?, ln(b)?))?;
    Ok((sig(&d, a), d))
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

/// Grensene `test` (alle verdier på den ene siden av `edge`) og familien selv setter på `k`.
/// `Some(None)` når ingen medlemmer oppfyller dem, `None` når det ikke kan avgjøres.
fn side_limits(
    root: &solve::Root,
    param: &str,
    test: &solve::Test<'_>,
    edge: f64,
) -> Option<Option<solve::KLimits>> {
    const FAR: i64 = 50;
    // Medlemmene prøves rundt stedet der grensen skjærer familien.
    let line = crate::analysis::periodic::linear_in(&root.value, param);
    let center = line.map_or(0, |(origin, step)| ((edge - origin) / step).round() as i64);
    if line.is_none() {
        let x = Fun::new(&root.value, param).ok()?;
        let settled = |k: i64| !root.exists(k) || solve::stays_beside(&x, k as f64, edge);
        if !settled(FAR) || !settled(-FAR) {
            return None;
        }
    }
    if let Some(limits) = solve::family_limits(root, test, center) {
        return Some(Some(limits));
    }
    // Familien er en halvlinje i `k`, og verdiene krysser `edge` høyst én gang: finnes ingen rundt
    // stedet det skjer og ingen langt ute, finnes ingen.
    let reach = center.abs().max(FAR) + 2 * FAR;
    let passes = |k: i64| root.exists(k) && test.verdict(&root.member(k)) == Some(true);
    let none =
        (center - FAR..=center + FAR).chain(-FAR..=FAR).chain([-reach, reach]).all(|k| !passes(k));
    none.then_some(None)
}

/// Så mange medlemmer av en familie skrives ut hver for seg når både `k` nedover og oppover stopper.
const MAX_LISTED: i64 = 10;

/// Periodiske løsninger med en grense bare på én side (`sin(x) = 0, x ≥ 0`): hver familie får
/// en grense på heltallsparameteren (`k ≥ 0`), og løsninger uten parameter må oppfylle grensene.
/// `edge` er den strengeste av grensene.
fn one_sided(
    roots: &[solve::Root],
    bounds: &[Bound],
    edge: f64,
    var: &str,
) -> Result<Vec<Solution>> {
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
    let shown = |value: &Node, exact: bool, conditions: Vec<Expr>| -> Result<Solution> {
        let value = convert::to_expr(value)?;
        let value = if exact { value } else { decimal::approximate(&value, 12)? };
        Ok(Solution::Values { values: vec![(var.to_owned(), value)], exact, conditions })
    };
    let mut out = Vec::new();
    for r in roots {
        let Some(param) = &r.param else {
            if constraints.iter().all(|c| c.holds(var, r)) {
                out.push(shown(&r.value, r.exact, Vec::new())?);
            }
            continue;
        };
        let limits = match side_limits(r, param, &test, edge) {
            Some(Some(limits)) => limits,
            Some(None) => continue,
            None => return unsupported(msg!("cas.boundUndecided")),
        };
        // Noen få medlemmer skrives ut: `x = π/6`, ikke `x = π/6 + k·2π` med `k ≥ 0` og `k ≤ 0`.
        if let (Some(low), Some(high)) = (limits.low, limits.high)
            && high - low < MAX_LISTED
        {
            for k in (low..=high).filter(|k| !limits.except.contains(k)) {
                out.push(shown(&simplify(&r.member(k).value)?, r.exact, Vec::new())?);
            }
            continue;
        }
        let conditions = limits
            .constraints(&node::sym(param))
            .iter()
            .map(crate::condition::relation)
            .collect::<Result<_>>()?;
        out.push(shown(&r.value, r.exact, conditions)?);
    }
    Ok(out)
}

/// Én likning krysset med grenser på den ukjente. `None` når de vanlige delepunktene rekker
/// (alle løsninger er tall). Periodiske løsninger telles opp i vinduet fra grensene, og
/// løsninger med parametre prøves mot grensene symbolsk, med antakelsene om parametrene til hjelp.
/// Det som ikke kan avgjøres, gir feil.
pub(super) fn equation_with_bounds(
    expr: &Expr,
    var: &str,
    assumptions: &Assumptions,
) -> Result<Option<Vec<Solution>>> {
    let mut leaves = Vec::new();
    conjuncts(expr, &mut leaves);
    let mut equations = leaves.iter().filter(|e| matches!(e, Expr::Equation { .. }));
    let (Some(equation), None) = (equations.next(), equations.next()) else { return Ok(None) };
    // Ulikheter som ikke er grenser på den ukjente (`cos(v) > 0`) er vilkår på løsningene i vinduet.
    let mut bounds: Vec<Bound> = Vec::new();
    let mut tests: Vec<&Expr> = Vec::new();
    for e in leaves.iter().filter(|e| !matches!(e, Expr::Equation { .. })) {
        match bound_of(e, var) {
            Some(b) => bounds.push(b),
            None if matches!(e, Expr::Relation { .. }) => tests.push(e),
            None => return Ok(None),
        }
    }
    if bounds.is_empty() {
        return Ok(None);
    }
    if !tests.is_empty() {
        let (Some(low), Some(high)) = window(&bounds) else { return Ok(None) };
        if empty_window(&low, &high)? {
            return Ok(Some(Vec::new()));
        }
        let ((_, ln, lc), (_, hn, hc)) = (low, high);
        let (a, b) = (convert::to_expr(&ln)?, convert::to_expr(&hn)?);
        let mut kept = Vec::new();
        for s in crate::interval::solve(equation, var, &a, &b, (lc, hc))? {
            let Solution::Values { values, .. } = &s else {
                return unsupported(msg!("cas.boundUndecided"));
            };
            let mut all = true;
            for t in &tests {
                all &= solve::relation_holds(t, values)?;
            }
            if all {
                kept.push(s);
            }
        }
        return Ok(Some(kept));
    }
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
        let (low, high) = match window(&bounds) {
            (Some(low), Some(high)) => (low, high),
            (Some((edge, ..)), None) | (None, Some((edge, ..))) => {
                return one_sided(&roots.list, &bounds, edge, var).map(Some);
            }
            (None, None) => return Ok(None),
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
            let (s, d) = difference(&r.value, &b.node, assumptions)?;
            match fit(b.op, s) {
                Some(f) => fits.push((f, d)),
                None => {
                    if let [only] = roots.list.as_slice()
                        && let Some(cases) = bounds_on_parameter(only, &bounds, var)?
                    {
                        return Ok(Some(cases));
                    }
                    return unsupported(msg!("cas.boundUndecided"));
                }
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
            decimal::approximate(&convert::to_expr(&r.value)?, 12)?
        };
        out.push(Solution::Values {
            values: vec![(var.to_owned(), shown)],
            exact: r.exact,
            conditions: Vec::new(),
        });
    }
    Ok(Some(out))
}
