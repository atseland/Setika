//! Hvor et bestemt integral med ukjente tall gjelder. `ln|a|` er en antiderivert på begge sider av
//! null, men `∫₁ᵃ 1/x dx` finnes bare for `a > 0`: grensene må ligge på samme side av polen.

use std::cmp::Ordering;

use num_traits::ToPrimitive;
use setika_expr::Expr;

use super::definite::diverges_beside;
use super::*;
use crate::condition;
use crate::solve::Root;

/// Medlemmer av en periodisk familie av poler som prøves på hver side av den kjente grensen.
const MEMBERS: i64 = 2;

/// Verdien av integralet av `f` fra `a` til `b` og vilkårene det gjelder under. Et vilkår som
/// følger av at verdien er definert (`ln(a)`), står ikke for seg.
pub(crate) fn restricted(
    value: Node,
    f: &Node,
    given: &[Constraint],
    x: &str,
    a: &Node,
    b: &Node,
) -> Result<(Node, Vec<Expr>)> {
    if !a.has_symbols() && !b.has_symbols() && f.symbols().iter().all(|s| s == x) {
        return Ok((value, Vec::new()));
    }
    // Søket etter poler merker ikke svaret.
    let (caveat, rounded) = (crate::budget::peek_caveat(), crate::budget::peek_approximated());
    let conditions = conditions(f, given, x, a, b);
    crate::budget::set_caveat(caveat);
    crate::budget::set_approximated(rounded);
    let conditions = conditions?;
    if conditions.is_empty() {
        return Ok((value, Vec::new()));
    }
    let mut reduced = Vec::new();
    for c in &conditions {
        if !condition::reduce(c, &condition::Assumptions::new(), &mut reduced)? {
            return Err(CasError::DivergentIntegral);
        }
    }
    let Some(settled) = condition::settle(reduced) else { return Err(CasError::DivergentIntegral) };
    let value = simplify(&without_abs(&value, &settled))?;
    let mut own = Vec::new();
    let known = constraint::domain(&value, &mut own).is_ok();
    let kept: Vec<Constraint> =
        settled.into_iter().filter(|c| !(known && never(&own, broken(c)))).collect();
    Ok((value, condition::relations(&kept)?))
}

/// Det motsatte av en ulikhet.
fn broken(c: &Constraint) -> Option<Constraint> {
    match c {
        Constraint::Positive(g) => Some(Constraint::NonNegative(node::neg(g.clone()))),
        Constraint::NonNegative(g) => Some(Constraint::Positive(node::neg(g.clone()))),
        Constraint::NonZero(_) => None,
    }
}

/// Er det bevist at ingen tall oppfyller både `list` og `extra`?
fn never(list: &[Constraint], extra: Option<Constraint>) -> bool {
    let Some(extra) = extra else { return false };
    let all: Vec<Constraint> = list.iter().cloned().chain([extra]).collect();
    matches!(condition::solved(&all), Some((_, found)) if found.is_empty())
}

/// `|g|` som `g` eller `-g` der vilkårene avgjør fortegnet.
fn without_abs(n: &Node, conditions: &[Constraint]) -> Node {
    let n = n.map(&mut |c| without_abs(c, conditions));
    let Node::Func(name, args) = &n else { return n };
    let ("abs", [g]) = (&**name, args.as_slice()) else { return n };
    let minus = node::neg(g.clone());
    if never(conditions, Some(Constraint::Positive(minus.clone()))) {
        g.clone()
    } else if never(conditions, Some(Constraint::Positive(g.clone()))) {
        minus
    } else {
        n
    }
}

/// Et sted integranden ikke er definert, og verdien når den er et tall. Et sted i en periodisk
/// familie står for flere enn dem som er med i lista.
struct Cut {
    at: Node,
    value: Option<f64>,
    periodic: bool,
}

fn conditions(
    f: &Node,
    given: &[Constraint],
    x: &str,
    a: &Node,
    b: &Node,
) -> Result<Vec<Constraint>> {
    let f = simplify(f)?;
    let known = [(a, b), (b, a)].into_iter().find_map(|(end, other)| {
        let value = position(end)?;
        other.has_symbols().then_some((value, end, other))
    });
    let Some(cuts) = cuts(&f, given, x, known.as_ref().map_or(0.0, |(c, ..)| *c)) else {
        return Ok(Vec::new());
    };
    // Bokstavene i integranden får hver sin verdi når det prøves om et sted er en pol.
    let letters: Vec<(String, Node)> = f
        .symbols()
        .into_iter()
        .filter(|s| s != x)
        .zip(0..)
        .map(|(s, i)| (s, node::ratio(1009 + 211 * i, 997)))
        .collect();
    let sample = |n: &Node| letters.iter().fold(n.clone(), |n, (s, v)| n.subs(s, v));
    let sampled = sample(&f);
    let Ok(fun) = Fun::new(&sampled, x) else { return Ok(Vec::new()) };
    if cuts.iter().all(|c| c.value.is_some())
        && let Some((start, exact, other)) = known
    {
        return around((&sampled, &fun), given, x, (start, exact), &cuts, other);
    }
    // Uten en kjent grense: begge må ligge på samme side av hver pol.
    let poles: Vec<&Cut> = cuts
        .iter()
        .filter(|c| {
            let at = sample(&c.at);
            numeric::value(&at).is_some_and(|p| {
                [1.0, -1.0].iter().any(|d| diverges_beside(&sampled, &fun, x, (p, Some(&at)), *d))
            })
        })
        .collect();
    if poles.iter().any(|p| p.periodic) {
        return unsupported(msg!("cas.integralManyPoles"));
    }
    poles
        .into_iter()
        .map(|p| {
            let sides = node::mul(vec![offset(a, &p.at), offset(b, &p.at)]);
            Ok(Constraint::Positive(simplify(&sides)?))
        })
        .collect()
}

/// `end − pole`, eller fortegnet når grensen er uendelig.
fn offset(end: &Node, pole: &Node) -> Node {
    let (k, rest) = node::split_coeff(end);
    if rest == node::inf() {
        return node::num(k.signum());
    }
    node::sub(end.clone(), pole.clone())
}

fn position(end: &Node) -> Option<f64> {
    let (k, rest) = node::split_coeff(end);
    if rest == node::inf() {
        return Some(f64::INFINITY.copysign(k.to_f64()?));
    }
    if end.has_symbols() { None } else { numeric::value(end) }
}

/// Nullpunktene til betingelsene og nevneren. `None` når de ikke kan finnes eksakt.
fn cuts(f: &Node, given: &[Constraint], x: &str, near: f64) -> Option<Vec<Cut>> {
    let mut targets: Vec<Node> = given.iter().map(|c| c.argument().clone()).collect();
    targets.push(crate::factor::denominator(f).ok()?);
    let mut out: Vec<Cut> = Vec::new();
    for g in targets.iter().filter(|g| g.depends_on(x)) {
        let roots = solve::zeros(g, x, Domain::Real, 0).ok()?;
        for root in &roots.list {
            if !root.exact || !root.conditions.is_empty() {
                return None;
            }
            for member in members(root, near)? {
                let at = simplify(&member.value).ok()?;
                if !out.iter().any(|c| c.at == at) {
                    let periodic = root.param.is_some();
                    out.push(Cut { value: numeric::value(&at), at, periodic });
                }
            }
        }
    }
    Some(out)
}

/// Roten selv, eller medlemmene av en familie nærmest `near`.
fn members(root: &Root, near: f64) -> Option<Vec<Root>> {
    let Some(param) = &root.param else { return Some(vec![root.clone()]) };
    let (origin, step) = crate::analysis::periodic::linear_in(&root.value, param)?;
    let center = ((near - origin) / step).round().to_i64().filter(|_| near.is_finite())?;
    Some((center - MEMBERS..=center + MEMBERS).map(|k| root.member(k)).collect())
}

/// Grensene for den ukjente enden når integralet starter i `start`: til den første polen eller
/// enden av definisjonsmengden på hver side.
fn around(
    (f, fun): (&Node, &Fun),
    given: &[Constraint],
    x: &str,
    (start, exact): (f64, &Node),
    cuts: &[Cut],
    end: &Node,
) -> Result<Vec<Constraint>> {
    let mut sorted: Vec<(f64, &Node)> =
        cuts.iter().filter_map(|c| Some((c.value?, &c.at))).collect();
    sorted.sort_by(|p, q| p.0.partial_cmp(&q.0).unwrap_or(Ordering::Equal));
    let plain: Vec<&Constraint> =
        given.iter().filter(|c| c.argument().symbols().iter().all(|s| s == x)).collect();
    let defined = |low: f64, high: f64| {
        let middle = match (low.is_finite(), high.is_finite()) {
            (true, true) => f64::midpoint(low, high),
            (true, false) => low + 1.0,
            (false, true) => high - 1.0,
            (false, false) => 0.0,
        };
        let Some(middle) = BigRational::from_float(middle) else { return false };
        let root = Root::exact(node::num(middle));
        plain.iter().all(|c| c.holds(x, &root))
    };
    // Bare et sted integranden ikke er definert kan være en pol: `1/x` vokser like fort som en pol
    // sett fra `x = 10^-9`.
    let undefined_at_start = sorted.iter().any(|(v, _)| (*v - start).abs() <= 1e-12);
    let mut limits = Vec::new();
    let mut open = 0;
    for above in [true, false] {
        // Bortenfor uendelig er det ingenting.
        if start.is_infinite() && (start > 0.0) == above {
            continue;
        }
        let ahead_of = if above { 1.0 } else { -1.0 };
        let mut from = (start, None::<&Node>);
        let mut ahead: Vec<(f64, &Node)> = sorted
            .iter()
            .filter(|(v, _)| if above { *v > start + 1e-12 } else { *v < start - 1e-12 })
            .copied()
            .collect();
        if !above {
            ahead.reverse();
        }
        let ends = ahead
            .into_iter()
            .map(|(v, n)| (v, Some(n)))
            .chain([(if above { f64::INFINITY } else { f64::NEG_INFINITY }, None)]);
        for (to, node) in ends {
            let (low, high) = if above { (from.0, to) } else { (to, from.0) };
            // Slutten på definisjonsmengden er med selv, en pol er det ikke.
            if !defined(low, high) {
                limits.push(bound(end, from.1.unwrap_or(exact), above, true)?);
                break;
            }
            // Polen i startpunktet (`∫₀ᵃ 1/x dx`) gjelder begge veier.
            if from.1.is_none()
                && undefined_at_start
                && diverges_beside(f, fun, x, (start, Some(exact)), ahead_of)
            {
                limits.push(bound(end, exact, above, true)?);
                break;
            }
            open += 1;
            let Some(node) = node else { break };
            if diverges_beside(f, fun, x, (to, Some(node)), -ahead_of) {
                limits.push(bound(end, node, above, false)?);
                break;
            }
            from = (to, Some(node));
        }
    }
    if open == 0 {
        return Err(CasError::DivergentIntegral);
    }
    Ok(limits)
}

/// `end < limit` når området ligger over startpunktet, ellers `end > limit`.
fn bound(end: &Node, limit: &Node, above: bool, closed: bool) -> Result<Constraint> {
    let limit = limit.clone();
    let room = if above { node::sub(limit, end.clone()) } else { node::sub(end.clone(), limit) };
    let room = simplify(&room)?;
    Ok(if closed { Constraint::NonNegative(room) } else { Constraint::Positive(room) })
}
