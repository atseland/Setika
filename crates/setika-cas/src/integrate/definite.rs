//! Bestemte integraler.

use super::*;
use crate::decimal;

/// Ligger det en ikke-integrerbar singularitet inne i `(a, b)`?
pub(crate) fn singular_inside(
    f: &Node,
    expr_conditions: &[Constraint],
    x: &str,
    a: f64,
    b: f64,
) -> bool {
    singularity(f, expr_conditions, x, a, b, false)
}

pub(crate) fn singularity(
    f: &Node,
    expr_conditions: &[Constraint],
    x: &str,
    a: f64,
    b: f64,
    extrema: bool,
) -> bool {
    // Stedene, med den eksakte verdien når den finnes.
    let mut suspects: Vec<(f64, Option<Node>)> = Vec::new();
    let mut targets: Vec<Node> = expr_conditions.iter().map(|c| c.argument().clone()).collect();
    if let Ok(d) = crate::factor::denominator(f) {
        targets.push(d);
    }
    for g in targets {
        if !g.depends_on(x) {
            continue;
        }
        let exact = solve::zeros(&g, x, Domain::Real, 0)
            .ok()
            .filter(|r| r.list.iter().all(|r| r.param.is_none()));
        match exact {
            Some(r) => suspects.extend(r.list.iter().filter_map(|r| {
                Some((numeric::value(&r.value)?, r.exact.then(|| r.value.clone())))
            })),
            None => {
                if let Ok(fun) = Fun::new(&g, x) {
                    let found = numeric::roots_in(&|t| fun.at(t), a, b);
                    suspects.extend(found.into_iter().map(|s| (s, None)));
                }
            }
        }
    }
    let Ok(fun) = Fun::new(f, x) else { return false };
    suspects.into_iter().filter(|(s, _)| *s >= a - 1e-12 && *s <= b + 1e-12).any(|(s, at)| {
        // Også en integrerbar indre singularitet kan gjøre funksjonen ubegrenset.
        if extrema && s > a && s < b && !fun.at(s).is_finite() {
            return true;
        }
        let side = |direction: f64| {
            let inside = s + direction * 1e-6 >= a && s + direction * 1e-6 <= b;
            inside && diverges_beside(f, &fun, x, (s, at.as_ref()), direction)
        };
        side(1.0) || side(-1.0)
    })
}

/// Vokser `|f|` minst som `1/|x − s|` når `x` går mot `s` fra høyre (`direction = 1`) eller venstre
/// (`-1`)? Da er singulariteten ikke integrerbar. Ordenen leses eksakt når stedet `at` er kjent:
/// `x^(-10/11)` er integrerbar i 0, men skilles ikke fra `1/x` i flyttall.
pub(crate) fn diverges_beside(
    f: &Node,
    fun: &Fun,
    x: &str,
    (s, at): (f64, Option<&Node>),
    direction: f64,
) -> bool {
    if let Some(order) = at.and_then(|at| order_at(f, x, at)) {
        return order <= -BigRational::one();
    }
    let scaled = |h: f64| (fun.at(s + direction * h) * h).abs();
    // Tett nok på forsvinner nevneren i avrundingen (`1 + cos(x)` ved π). Da måles det lenger ute,
    // med det samme forholdet mellom avstandene.
    let (near, nearer) = match scaled(1e-9) {
        v if v.is_finite() => (scaled(1e-6), v),
        _ => (scaled(1e-3), scaled(1e-6)),
    };
    nearer.is_finite() && nearer > 1e-12 && nearer > 0.5 * near
}

/// Den eksakte ordenen `k` når `f` oppfører seg som `c·(x − at)^k` med `c ≠ 0` nær `at`: produkter og
/// potenser av faktorer som kan deriveres i `at`. `None` når formen er en annen.
fn order_at(f: &Node, x: &str, at: &Node) -> Option<BigRational> {
    /// Så mange deriverte prøves for å finne ordenen til et nullpunkt.
    const DERIVATIVES: i64 = 4;
    match f {
        Node::Mul(factors) => {
            factors.iter().try_fold(BigRational::zero(), |sum, g| Some(sum + order_at(g, x, at)?))
        }
        Node::Pow(base, exponent) if exponent.as_num().is_some() => {
            Some(order_at(base, x, at)? * exponent.as_num()?)
        }
        _ => {
            let mut g = f.clone();
            for k in 0..=DERIVATIVES {
                let value = simplify(&g.subs(x, at)).ok()?;
                if value == Node::Undefined || value.any(&|n| *n == node::inf()) {
                    return None;
                }
                if !simplify::is_zero(&value) {
                    return Some(BigRational::from_integer(k.into()));
                }
                g = differentiate(&g, x).ok()?;
            }
            None
        }
    }
}

/// Er funksjonen ikke definert et sted mellom `a` og `b`, selv om endene ligger i definisjonsmengden
/// (`sqrt(x^2 - 1)` på `[-2, 2]`)? Nullpunktene til betingelsene deler intervallet, og midt i hver
/// del avgjør om betingelsene holder.
pub(crate) fn domain_gap(conditions: &[Constraint], x: &str, a: f64, b: f64) -> bool {
    let mut cuts = vec![a, b];
    for c in conditions.iter().map(Constraint::argument).filter(|g| g.depends_on(x)) {
        let exact = solve::zeros(c, x, Domain::Real, 0)
            .ok()
            .filter(|r| r.list.iter().all(|r| r.param.is_none()));
        match exact {
            Some(r) => cuts.extend(r.list.iter().filter_map(|r| numeric::value(&r.value))),
            None => {
                if let Ok(fun) = Fun::new(c, x) {
                    cuts.extend(numeric::roots_in(&|t| fun.at(t), a, b));
                }
            }
        }
    }
    cuts.retain(|c| *c >= a && *c <= b);
    cuts.sort_by(f64::total_cmp);
    cuts.windows(2).filter(|w| w[1] > w[0]).any(|w| {
        let Some(mid) = BigRational::from_float(f64::midpoint(w[0], w[1])) else { return false };
        let root = solve::Root::exact(Node::Num(mid));
        !conditions.iter().all(|c| c.holds(x, &root))
    })
}

/// Verdien i et endepunkt der ledd av typen `x·ln x` går mot null.
fn logarithmic_endpoint(primitive: &Node, x: &str, end: &Node) -> Option<Node> {
    let terms = match primitive {
        Node::Add(t) => t.clone(),
        other => vec![other.clone()],
    };
    let is_log = |g: &Node| {
        let base = match g {
            Node::Pow(b, e) if e.as_num().is_some_and(Signed::is_positive) => &**b,
            other => other,
        };
        matches!(base, Node::Func(n, a) if (n == "ln" || n == "lg")
            && !a.iter().any(|a| a.any(&|y| matches!(y, Node::Pow(_, e) if e.has_symbols()))))
    };
    let mut values = Vec::new();
    for term in terms {
        let direct = term.subs(x, end);
        if direct != Node::Undefined {
            values.push(direct);
            continue;
        }
        let Node::Mul(factors) = &term else { return None };
        let (logs, others): (Vec<Node>, Vec<Node>) =
            factors.iter().cloned().partition(|g| is_log(g));
        let rest = node::mul(others).subs(x, end);
        if logs.is_empty() || rest == Node::Undefined || !simplify::is_zero(&rest) {
            return None;
        }
    }
    Some(node::add(values))
}

/// `√a·√b` som `√(a·b)` når begge rotuttrykkene er ikke-negative i hele intervallet (målt i
/// prøvepunkter). `None` når ingenting kan slås sammen.
fn merged_roots(f: &Node, x: &str, low: f64, high: f64) -> Option<Node> {
    fn radicand(g: &Node) -> Option<&Node> {
        match g {
            Node::Pow(b, e) if **e == node::ratio(1, 2) => Some(&**b),
            _ => None,
        }
    }
    let mut changed = false;
    let merged = f.map(&mut |c| merged_roots(c, x, low, high).unwrap_or_else(|| c.clone()));
    let out = match &merged {
        Node::Mul(factors) => {
            let (roots, rest): (Vec<Node>, Vec<Node>) =
                factors.iter().cloned().partition(|g| radicand(g).is_some());
            let sampled = |b: &Node| {
                Fun::new(b, x).is_ok_and(|fun| {
                    (1..8).all(|i| fun.at(low + (high - low) * f64::from(i) / 8.0) >= -1e-12)
                })
            };
            let bases: Vec<Node> = roots.iter().filter_map(|g| radicand(g).cloned()).collect();
            if bases.len() >= 2 && bases.iter().all(sampled) {
                let product = simplify(&simplify::expand(&node::mul(bases)).ok()?).ok()?;
                changed = true;
                let mut parts = rest;
                parts.push(node::sqrt(product));
                node::mul(parts)
            } else {
                merged.clone()
            }
        }
        _ => merged.clone(),
    };
    (changed || out != *f).then(|| simplify(&out).unwrap_or(out))
}

/// Går `x·f(x)` mot et tall som ikke er null (eller mot `±∞`) når `x` går mot den uendelige
/// grensen `end`, er `|f|` større enn `c/|x|` for et `c > 0` og med fast fortegn langt ute, og
/// integralet divergerer (sammenligning med `1/x`).
fn tail_diverges(f: &Node, x: &str, end: &Node) -> bool {
    let scaled = node::mul(vec![node::sym(x), f.clone()]);
    let Ok(scaled) = simplify(&scaled) else { return false };
    matches!(calculus::limit(&scaled, x, end), Ok((v, true)) if v != Node::Undefined && !simplify::is_zero(&v))
}

/// Bestemt integral. Det andre resultatet er usant når svaret er numerisk.
pub(crate) fn definite(
    f: &Node,
    conditions: &[Constraint],
    x: &str,
    a: &Node,
    b: &Node,
) -> Result<(Node, bool)> {
    if a == b {
        return Ok((node::n(0), true));
    }
    let before = crate::budget::peek_approximated();
    let f = simplify(f)?;
    let infinite = |n: &Node| node::split_coeff(n).1 == node::inf();
    let bound = |n: &Node| -> Option<f64> {
        if infinite(n) {
            return Some(f64::INFINITY.copysign(node::split_coeff(n).0.to_f64()?));
        }
        numeric::value(n)
    };
    let (low, high) = (bound(a), bound(b));
    if let (Some(low), Some(high)) = (low, high)
        && singular_inside(&f, conditions, x, low.min(high), low.max(high))
    {
        return Err(CasError::DivergentIntegral);
    }
    if let (Some(low), Some(high)) = (low, high)
        && constraint::broken_between(conditions, x, low.min(high), low.max(high))
    {
        // Integranden er udefinert i en del av intervallet. Da finnes ikke integralet, selv om
        // en antiderivert kan regnes ut i endepunktene.
        return Err(CasError::Undefined);
    }
    if let Some(value) = abs::split(&f, conditions, x, a, b) {
        return Ok((value, true));
    }
    if (infinite(a) || infinite(b))
        && let Some(value) = gaussian::improper(&f, x, a, b)
    {
        return Ok((value, true));
    }
    let numeric_value = |low: f64, high: f64| -> Result<f64> {
        if !low.is_finite() || !high.is_finite() {
            return unsupported(msg!("cas.improperUnknown"));
        }
        // En integrand med meningsløse flyttallsverdier gir et meningsløst tall.
        if numeric::lost_period(&f) {
            return unsupported(msg!("cas.trigTooLarge"));
        }
        peaks::integrate_numeric(&f, x, low, high)
    };
    // En antiderivert uten endelig grense viser at integralet divergerer.
    let diverges = Cell::new(false);
    let evaluate = |primitive: Node| -> Option<Node> {
        let at = |end: &Node| -> Option<Node> {
            if infinite(end) {
                let (v, exact) = calculus::limit(&primitive, x, end).ok()?;
                if exact && infinite(&v) {
                    diverges.set(true);
                }
                return (exact && !infinite(&v)).then_some(v);
            }
            let direct = primitive.subs(x, end);
            if direct != Node::Undefined {
                return Some(direct);
            }
            logarithmic_endpoint(&primitive, x, end).or_else(|| {
                calculus::limit(&primitive, x, end).ok().filter(|(_, e)| *e).map(|(v, _)| v)
            })
        };
        let value = simplify(&node::sub(at(b)?, at(a)?)).ok()?;
        // En konstant integrand har en antiderivert uten sprang, så det eksakte svaret står seg
        // selv om det ikke kan etterprøves i flyttall.
        if value.has_symbols() || (!f.depends_on(x) && numeric::lost_period(&value)) {
            return Some(value);
        }
        let v = numeric::value(&value)?;
        // Kontroller mot numerisk integrasjon: antideriverte kan ha sprang.
        if let (Some(low), Some(high)) = (low, high)
            && let Ok(check) = numeric_value(low, high)
            && (check - v).abs() > 1e-4 * v.abs().max(1.0)
        {
            return None;
        }
        Some(value)
    };
    let exact = antiderivative(&f, x).ok().and_then(&evaluate).or_else(|| {
        let merged = merged_roots(&f, x, low?, high?)?;
        antiderivative(&merged, x).ok().and_then(&evaluate)
    });
    if let Some(v) = exact {
        return Ok((v, true));
    }
    if diverges.get() || [a, b].into_iter().any(|end| infinite(end) && tail_diverges(&f, x, end)) {
        return Err(CasError::DivergentIntegral);
    }
    // Før tilnærming: `sqrt(g²)` er `abs(g)`, og `abs` faller bort der fortegnet er fast.
    for rewritten in
        [radical::square_roots(&f, x), radical::square_factors(&f, x)].into_iter().flatten()
    {
        if let Ok((value, true)) = definite(&rewritten, conditions, x, a, b) {
            // Kontrollen av første forsøk regnet numerisk, men svaret her er eksakt.
            crate::budget::set_approximated(before);
            return Ok((value, true));
        }
    }
    // Med andre ukjente enn `x` finnes det ikke noe tall å regne ut.
    let (Some(low), Some(high)) = (low, high) else { return Err(CasError::CannotIntegrate) };
    if low.is_finite() && high.is_finite() && f.symbols().iter().any(|s| s != x) {
        return Err(CasError::CannotIntegrate);
    }
    let v = numeric_value(low, high)?;
    let v = decimal::round_significant(v, 12);
    let rational = BigRational::from_float(v).ok_or(CasError::DivergentIntegral)?;
    crate::budget::mark_approximated();
    Ok((node::num(rational), false))
}
