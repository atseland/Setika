//! Likninger og ulikheter på et oppgitt intervall: `Løs(sin(x) = 1/2, 0 <= x <= 2π; x)`.
//!
//! Alle nullpunktene hentes fra den symbolske løseren, som må gi dem eksakt (periodiske familier
//! telles opp over intervallet). Ulikheter får fortegnsskjema over nullpunktene og punktene der
//! uttrykket slutter å være definert. Kan et endepunkt eller et fortegn ikke avgjøres sikkert,
//! gis det en feilmelding.

use setika_expr::msg;
use std::cmp::Ordering;

use setika_expr::{BinaryOp, BindVar, EmptyEnv, Expr, RelOp, eval_f64};

use crate::constraint::{self, Constraint};
use crate::convert;
use crate::decimal;
use crate::error::{CasError, Result, invalid, unsupported};
use crate::funcs;
use crate::node::{self, Cn, Node};
use crate::numeric;
use crate::simplify::{self, simplify};
use crate::solve::{self, Domain, Root, Solution};

/// Flest løsninger (eller delepunkter) i et intervall.
const MAX_POINTS: i64 = 1_000;

struct Range {
    low: Node,
    high: Node,
    low_closed: bool,
    high_closed: bool,
}

fn bound(e: &Expr, var: &str) -> Result<Node> {
    let n = simplify(&convert::from_expr(e)?)?;
    if n.depends_on(var)
        || n.has_symbols()
        || n == Node::Undefined
        || n.any(&|x| matches!(x, Node::Const(Cn::I | Cn::Inf)))
        || numeric::value(&n).is_none()
    {
        return invalid(msg!("cas.finiteBounds"));
    }
    Ok(n)
}

/// `v` sammenliknet med grensen `b`. Likhet godtas bare når den er bevist.
fn compare(v: &Node, b: &Node) -> Result<Ordering> {
    let d = simplify(&node::sub(v.clone(), b.clone()))?;
    if simplify::is_zero(&d) {
        return Ok(Ordering::Equal);
    }
    let size = numeric::value(b).map_or(1.0, |x| 1.0 + x.abs());
    match numeric::value(&d) {
        Some(x) if x.abs() > 1e-9 * size => {
            Ok(if x > 0.0 { Ordering::Greater } else { Ordering::Less })
        }
        _ => unsupported(msg!("cas.endpointUnknown")),
    }
}

impl Range {
    fn new(low: &Expr, high: &Expr, closed: (bool, bool), var: &str) -> Result<Range> {
        let (low, high) = (bound(low, var)?, bound(high, var)?);
        if compare(&low, &high)? != Ordering::Less {
            return invalid(msg!("cas.invalidInterval"));
        }
        Ok(Range { low, high, low_closed: closed.0, high_closed: closed.1 })
    }

    /// Ligger `v` i det lukkede intervallet? Og eventuelt på en av kantene.
    fn closure(&self, v: &Node) -> Result<Option<(bool, bool)>> {
        let (a, b) = (compare(v, &self.low)?, compare(v, &self.high)?);
        Ok((a != Ordering::Less && b != Ordering::Greater)
            .then_some((a == Ordering::Equal, b == Ordering::Equal)))
    }

    fn holds(&self, v: &Node) -> Result<bool> {
        Ok(self
            .closure(v)?
            .is_some_and(|(low, high)| (!low || self.low_closed) && (!high || self.high_closed)))
    }

    /// Et numerisk søk i intervallet uten treff.
    fn nothing_found(&self) -> CasError {
        let end = |n: &Node| numeric::value(n).unwrap_or(f64::NAN);
        solve::nothing_found(end(&self.low), end(&self.high))
    }
}

#[derive(Clone)]
struct Found {
    node: Node,
    value: f64,
    exact: bool,
}

fn found(node: Node, exact: bool) -> Result<Found> {
    let value = numeric::value(&node).ok_or(CasError::CannotSolve)?;
    Ok(Found { node, value, exact })
}

/// Heltallene `k` som kan gi et medlem av familien i `range`: alle som gjør det, og noen få til.
fn indices(root: &Root, parameter: &str, range: &Range) -> Result<Vec<i64>> {
    let (Some(a), Some(b)) = (numeric::value(&range.low), numeric::value(&range.high)) else {
        return Err(CasError::CannotSolve);
    };
    let Some(period) = root.step().filter(|step| !step.has_symbols()) else {
        return uneven_indices(root, parameter, (a, b));
    };
    let (Some(o), Some(p)) = (numeric::value(&root.sample()), numeric::value(&period)) else {
        return Err(CasError::CannotSolve);
    };
    if p == 0.0 || !p.is_finite() {
        return Err(CasError::CannotSolve);
    }
    let (x, y) = ((a - o) / p, (b - o) / p);
    let (first, last) = (x.min(y).floor() - 1.0, x.max(y).ceil() + 1.0);
    let span = last - first;
    if !span.is_finite() || span > MAX_POINTS as f64 || first.abs().max(last.abs()) > 1e12 {
        return unsupported(msg!("cas.manySolutionsInInterval"));
    }
    Ok((first as i64..=last as i64).collect())
}

/// [`indices`] for en familie uten fast avstand (`√(π/6 + 2πk)`, `ln(πk)`): alle `|k| ≤ MAX_POINTS`
/// prøves. Kan det finnes medlemmer lenger ute (`1/(πk)` mot 0), meldes det.
fn uneven_indices(root: &Root, parameter: &str, (a, b): (f64, f64)) -> Result<Vec<i64>> {
    let slack = 1e-6 * (1.0 + a.abs().max(b.abs()));
    let (a, b) = (a - slack, b + slack);
    let far = MAX_POINTS as f64;
    let fun = numeric::Fun::new(&root.value, parameter).ok().filter(|x| {
        [far, -far].into_iter().all(|from| {
            let edge = if x.at(from) > b { b } else { a };
            solve::stays_beside(root, from as i64, edge)
        })
    });
    let Some(x) = fun else { return unsupported(msg!("cas.familyNotCountable")) };
    let inside = |k: &i64| (a..=b).contains(&x.at(*k as f64));
    if inside(&MAX_POINTS) || inside(&-MAX_POINTS) {
        return unsupported(msg!("cas.manySolutionsInInterval"));
    }
    Ok((-MAX_POINTS..=MAX_POINTS).filter(inside).collect())
}

/// Medlemmene av en rot (eller en periodisk familie) i det lukkede intervallet.
fn members(root: &Root, range: &Range) -> Result<Vec<Found>> {
    let Some(parameter) = &root.param else {
        if root.value == Node::Undefined || solve::is_unreal(&root.value) {
            return Ok(Vec::new());
        }
        return Ok(match range.closure(&root.value)? {
            Some(_) => vec![found(root.value.clone(), root.exact)?],
            None => Vec::new(),
        });
    };
    let mut out = Vec::new();
    for k in indices(root, parameter, range)? {
        if crate::budget::charge(100) {
            return Err(CasError::TooLarge);
        }
        // Grensene på parameteren (`k ≠ 0` fra en nevner) holder noen medlemmer utenfor.
        if !root.exists(k) {
            continue;
        }
        let v = simplify(&root.value.subs(parameter, &node::n(k)))?;
        if range.closure(&v)?.is_some() {
            out.push(found(v, root.exact)?);
        }
    }
    Ok(out)
}

/// Samme tall? Tall som ligger tett uten å være bevist like, gir opp.
fn same(a: &Found, b: &Found) -> Result<bool> {
    if (a.value - b.value).abs() > 1e-9 * (1.0 + a.value.abs()) {
        return Ok(false);
    }
    if a.node == b.node || simplify::is_zero(&node::sub(a.node.clone(), b.node.clone())) {
        return Ok(true);
    }
    unsupported(msg!("cas.solutionsTooClose"))
}

fn solution(var: &str, f: &Found) -> Result<Solution> {
    let e = convert::to_expr(&f.node)?;
    let e = if f.exact { e } else { decimal::approximate(&e, 12)? };
    Ok(Solution::Values {
        values: vec![(var.to_owned(), e)],
        exact: f.exact,
        conditions: Vec::new(),
    })
}

pub(crate) fn retry_between(e: &CasError) -> bool {
    match e {
        CasError::CannotSolve => true,
        CasError::Unsupported(m) => m.code == msg!("cas.veryManySolutions").code,
        _ => false,
    }
}

fn zeros_in(equation: &Expr, var: &str, range: &Range) -> Result<Option<(Vec<Found>, bool)>> {
    let roots = match solve::equation(equation, var, Domain::Real) {
        // Uten grenser kan familien ikke skrives med unntak; i intervallet prøves hvert medlem.
        Err(e) if retry_between(&e) => {
            let (Some(a), Some(b)) = (numeric::value(&range.low), numeric::value(&range.high))
            else {
                return Err(e);
            };
            solve::equation_between(equation, var, a, b).map_err(|_| e)?
        }
        other => other?,
    };
    if roots.all {
        return Ok(None);
    }
    let approximate = roots.list.iter().any(|r| !r.exact);
    let mut list = Vec::new();
    for r in &roots.list {
        list.extend(members(r, range)?);
        if list.len() as i64 > MAX_POINTS {
            return unsupported(msg!("cas.manySolutionsInInterval"));
        }
    }
    Ok(Some((list, approximate)))
}

fn equation_on(expr: &Expr, var: &str, range: &Range) -> Result<Vec<Solution>> {
    let Some((mut list, approximate)) = zeros_in(expr, var, range)? else {
        // En identitet gjelder der den er definert: `a = b` er da det samme som `a ≤ b`, og
        // fortegnsskjemaet tar med definisjonsmengden (`tan(x) = sin(x)/cos(x)` uten `π/2`).
        return match expr {
            Expr::Equation { lhs, rhs } => {
                let relation = Expr::relation(RelOp::Le, (**lhs).clone(), (**rhs).clone());
                inequality_on(&relation, var, range)
            }
            _ => unsupported(msg!("cas.identity")),
        };
    };
    list.sort_by(|a, b| a.value.total_cmp(&b.value));
    let mut kept: Vec<Found> = Vec::new();
    for f in list {
        if !range.holds(&f.node)? {
            continue;
        }
        if let Some(last) = kept.last()
            && same(last, &f)?
        {
            continue;
        }
        kept.push(f);
    }
    if kept.is_empty() && approximate {
        return Err(range.nothing_found());
    }
    kept.iter().map(|f| solution(var, f)).collect()
}

struct Relation {
    op: RelOp,
    lhs: Expr,
    rhs: Expr,
    /// Sidene er like overalt der de er definert.
    identical: bool,
    domain: Vec<Constraint>,
}

enum Tree {
    Leaf(usize),
    Both(BinaryOp, Box<Tree>, Box<Tree>),
}

fn tree(e: &Expr, out: &mut Vec<Relation>) -> Result<Tree> {
    match e {
        Expr::Relation { op, lhs, rhs } => {
            out.push(Relation {
                op: *op,
                lhs: (**lhs).clone(),
                rhs: (**rhs).clone(),
                identical: false,
                domain: Vec::new(),
            });
            Ok(Tree::Leaf(out.len() - 1))
        }
        Expr::Binary { op: op @ (BinaryOp::And | BinaryOp::Or), lhs, rhs } => {
            Ok(Tree::Both(*op, Box::new(tree(lhs, out)?), Box::new(tree(rhs, out)?)))
        }
        Expr::List(items) if !items.is_empty() => {
            let mut parts = items.iter().map(|i| tree(i, out)).collect::<Result<Vec<_>>>()?;
            let mut acc = parts.remove(0);
            for p in parts {
                acc = Tree::Both(BinaryOp::And, Box::new(acc), Box::new(p));
            }
            Ok(acc)
        }
        _ => unsupported(msg!("cas.onlyInequalities")),
    }
}

impl Tree {
    fn value(&self, leaves: &[bool]) -> bool {
        match self {
            Tree::Leaf(i) => leaves[*i],
            Tree::Both(BinaryOp::And, a, b) => a.value(leaves) && b.value(leaves),
            Tree::Both(_, a, b) => a.value(leaves) || b.value(leaves),
        }
    }
}

fn has_jumps(e: &Expr) -> bool {
    matches!(e, Expr::Call { name, .. } if funcs::has_jumps(name))
        || e.children().into_iter().any(has_jumps)
}

fn compare_values(op: RelOp, difference: f64) -> bool {
    match op {
        RelOp::Lt => difference < 0.0,
        RelOp::Le => difference <= 0.0,
        RelOp::Gt => difference > 0.0,
        RelOp::Ge => difference >= 0.0,
        RelOp::Ne => difference != 0.0,
    }
}

/// Sidene i `x`: verdiene, eller `None` når uttrykket ikke er definert der.
fn sides(r: &Relation, var: &str, x: f64) -> Option<(f64, f64)> {
    let env = BindVar { name: var, value: x, parent: &EmptyEnv };
    match (eval_f64(&r.lhs, &env), eval_f64(&r.rhs, &env)) {
        (Ok(a), Ok(b)) if a.is_finite() && b.is_finite() => Some((a, b)),
        _ => None,
    }
}

/// Sannhetsverdien mellom to delepunkter, etterprøvd i flere punkter.
fn between(t: &Tree, relations: &[Relation], var: &str, a: f64, b: f64) -> Result<bool> {
    let mut verdict = None;
    let mut defined: Vec<Option<bool>> = vec![None; relations.len()];
    // Prøvene helt inntil delepunktene (de fire første) kan være for nære til å avgjøre. De
    // andre må avgjøre: ellers kunne sidene være like på en del av intervallet.
    let samples = [1e-4, 0.9999, 0.02, 0.98, 0.4871, 0.117, 0.23, 0.65, 0.77, 0.883];
    'samples: for (index, s) in samples.into_iter().enumerate() {
        let x = a + (b - a) * s;
        let mut leaves = Vec::with_capacity(relations.len());
        for (i, r) in relations.iter().enumerate() {
            let at = sides(r, var, x);
            if *defined[i].get_or_insert(at.is_some()) != at.is_some() {
                return unsupported(msg!("cas.intervalDomainUnknown"));
            }
            leaves.push(match at {
                None => false,
                Some(_) if r.identical => compare_values(r.op, 0.0),
                Some((p, q)) => {
                    // Så nær at avrunding kan avgjøre: dette punktet sier ingenting.
                    if (p - q).abs() <= 1e-12 * (1.0 + p.abs().max(q.abs())) {
                        if index < 4 {
                            continue 'samples;
                        }
                        return unsure();
                    }
                    compare_values(r.op, p - q)
                }
            });
        }
        let value = t.value(&leaves);
        if *verdict.get_or_insert(value) != value {
            return unsure();
        }
    }
    match verdict {
        Some(v) => Ok(v),
        None => unsure(),
    }
}

fn unsure<T>() -> Result<T> {
    unsupported(msg!("cas.noSignChart"))
}

struct Point {
    at: Found,
    /// Relasjonene der sidene er like her.
    equal: Vec<usize>,
}

fn add_point(points: &mut Vec<Point>, f: Found, equal: Option<usize>) -> Result<()> {
    for p in points.iter_mut() {
        if same(&p.at, &f)? {
            p.equal.extend(equal);
            return Ok(());
        }
    }
    points.push(Point { at: f, equal: equal.into_iter().collect() });
    if points.len() as i64 > MAX_POINTS {
        return unsupported(msg!("cas.manyIntervals"));
    }
    Ok(())
}

/// Løsningene et numerisk søk finner i intervallet, for en likning uten eksakt svar
/// (`e^(-x/10)·sin(x) = 1/5`). Fortegnet mellom dem prøves etterpå ([`between`]).
fn searched(equation: &Expr, var: &str, range: &Range) -> Result<Vec<Found>> {
    let (Some(a), Some(b)) = (numeric::value(&range.low), numeric::value(&range.high)) else {
        return Err(CasError::CannotSolve);
    };
    crate::budget::mark_searched();
    let list = match solve::numeric_roots(equation, var, Some((a, b))) {
        Ok(list) => list,
        Err(CasError::Unsupported(m)) if &*m.code == "cas.noSolutionInInterval" => Vec::new(),
        Err(e) => return Err(e),
    };
    let difference = convert::difference(equation)?;
    let mut out = Vec::new();
    for s in list {
        let Solution::Values { values, exact, .. } = s else { continue };
        for (_, value) in values {
            let root = found(convert::from_expr(&value)?, exact)?;
            // En rot i enden av intervallet er enden selv når den er en løsning.
            let end = [(&range.low, a), (&range.high, b)].into_iter().find(|(end, at)| {
                (root.value - at).abs() <= 1e-9 * (1.0 + at.abs())
                    && simplify(&difference.subs(var, end)).is_ok_and(|d| d.is_zero())
            });
            out.push(match end {
                Some((end, _)) => found(end.clone(), true)?,
                None => root,
            });
        }
    }
    Ok(out)
}

/// En ende av et svar, tilnærmet når den er funnet ved søk.
fn end_expr(f: &Found) -> Result<Expr> {
    let e = convert::to_expr(&f.node)?;
    if f.exact {
        return Ok(e);
    }
    crate::budget::mark_approximated();
    decimal::approximate(&e, 12)
}

fn inequality_on(expr: &Expr, var: &str, range: &Range) -> Result<Vec<Solution>> {
    if has_jumps(expr) {
        return unsupported(msg!("cas.stepInequality"));
    }
    if solve::has_unreal_constant(expr) {
        return Err(CasError::Undefined);
    }
    let mut relations = Vec::new();
    let logic = tree(expr, &mut relations)?;
    let mut numeric = false;
    let mut points: Vec<Point> = Vec::new();
    add_point(&mut points, found(range.low.clone(), true)?, None)?;
    add_point(&mut points, found(range.high.clone(), true)?, None)?;
    for (i, r) in relations.iter_mut().enumerate() {
        let equation = Expr::equation(r.lhs.clone(), r.rhs.clone());
        let zeros = match zeros_in(&equation, var, range) {
            Ok(Some((_, true))) => {
                numeric = true;
                Some(searched(&equation, var, range)?)
            }
            Err(e) if retry_between(&e) => {
                numeric = true;
                Some(searched(&equation, var, range)?)
            }
            exact => exact?.map(|(list, _)| list),
        };
        match zeros {
            None => r.identical = true,
            Some(list) => {
                for f in list {
                    add_point(&mut points, f, Some(i))?;
                }
            }
        }
        constraint::as_written(&equation, var, &mut r.domain);
        for c in &r.domain {
            let g = c.argument();
            if !g.depends_on(var) {
                continue;
            }
            let roots = solve::zeros(&solve::prepare(g, var), var, Domain::Real, 0)?;
            if roots.all {
                return unsupported(msg!("cas.inequalityDomainUnknown"));
            }
            for root in &roots.list {
                if !root.exact {
                    return unsupported(msg!("cas.inequalityDomainUnknown"));
                }
                for f in members(root, range)? {
                    add_point(&mut points, f, None)?;
                }
            }
        }
    }
    points.sort_by(|a, b| a.at.value.total_cmp(&b.at.value));
    let last = points.len() - 1;
    // Annethvert element er et punkt og et åpent intervall.
    let mut truth = Vec::with_capacity(2 * last + 1);
    for (j, p) in points.iter().enumerate() {
        let excluded = (j == 0 && !range.low_closed) || (j == last && !range.high_closed);
        let mut leaves = Vec::with_capacity(relations.len());
        for (i, r) in relations.iter().enumerate() {
            let root = Root::exact(p.at.node.clone());
            let inside = r.domain.iter().all(|c| c.holds(var, &root));
            leaves.push(if !inside {
                false
            } else if r.identical || p.equal.contains(&i) {
                compare_values(r.op, 0.0)
            } else {
                match sides(r, var, p.at.value) {
                    None => false,
                    Some((a, b)) if (a - b).abs() > 1e-9 * (1.0 + a.abs().max(b.abs())) => {
                        compare_values(r.op, a - b)
                    }
                    Some(_) => {
                        return unsupported(msg!("cas.dividingPoint"));
                    }
                }
            });
        }
        truth.push(!excluded && logic.value(&leaves));
        if j < last {
            let next = points[j + 1].at.value;
            truth.push(between(&logic, &relations, var, p.at.value, next)?);
        }
    }
    let mut out = Vec::new();
    let mut i = 0;
    while i < truth.len() {
        if !truth[i] {
            i += 1;
            continue;
        }
        let start = i;
        while i + 1 < truth.len() && truth[i + 1] {
            i += 1;
        }
        let end = i;
        i += 1;
        if start == end && start % 2 == 0 {
            out.push(solution(var, &points[start / 2].at)?);
            continue;
        }
        let low = &points[start / 2].at;
        let high = &points[end.div_ceil(2)].at;
        let interval = Expr::Interval {
            start: Box::new(end_expr(low)?),
            end: Box::new(end_expr(high)?),
            start_closed: start % 2 == 0,
            end_closed: end % 2 == 0,
        };
        out.push(Solution::Interval { conditions: vec![], var: var.to_owned(), interval });
    }
    // Grafen kan røre grensen i et punkt søket ikke så (`cos(sin(x)) >= 1` i grader), så ingen
    // treff er ikke et bevis, som for en likning.
    if out.is_empty() && numeric {
        return Err(range.nothing_found());
    }
    Ok(out)
}

/// Løs `expr` for `var` på intervallet fra `low` til `high`.
pub(crate) fn solve(
    expr: &Expr,
    var: &str,
    low: &Expr,
    high: &Expr,
    closed: (bool, bool),
) -> Result<Vec<Solution>> {
    crate::budget::run(&[expr, low, high], || {
        let range = Range::new(low, high, closed, var)?;
        let mut expr = solve::as_equations(expr);
        if let Expr::List(items) = &expr
            && items.len() == 1
        {
            expr = items[0].clone();
        }
        if expr.free_symbols().iter().any(|s| s != var) {
            return unsupported(msg!("cas.numbersForParameters"));
        }
        // Flere ulikheter i en liste (`{sin(x) < 0, cos(x) > 0}`) gjelder samtidig.
        if let Expr::List(items) = &expr
            && items.iter().all(solve::is_inequality)
        {
            let mut all = items.iter().cloned();
            if let Some(first) = all.next() {
                expr = all.fold(first, |a, b| Expr::binary(BinaryOp::And, a, b));
            }
        }
        if solve::is_inequality(&expr) {
            return inequality_on(&expr, var, &range);
        }
        if matches!(expr, Expr::List(_) | Expr::Binary { op: BinaryOp::And | BinaryOp::Or, .. }) {
            return unsupported(msg!("cas.oneOnInterval"));
        }
        equation_on(&expr, var, &range)
    })
}
