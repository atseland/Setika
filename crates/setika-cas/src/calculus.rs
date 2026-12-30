//! Derivasjon og grenseverdier.

use num_integer::Integer;
use num_traits::{One, Signed, Zero};
use setika_expr::msg;

use crate::constraint::{self, Constraint};
use crate::decimal;
use crate::error::{CasError, Result, unsupported};
use crate::funcs;
use crate::growth;
use crate::mpoly;
use crate::node::{self, Cn, Node, func1};
use crate::numeric::{self, Fun};
use crate::simplify::{self, simplify};
use setika_num::limit::{Approach, approach, contradicted, far_points};

fn describe(node: &Node) -> String {
    crate::convert::to_expr(node).map(|e| setika_expr::to_text(&e)).unwrap_or_default()
}

/// Den deriverte uten etterfølgende forenkling.
pub(crate) fn differentiate(f: &Node, x: &str) -> Result<Node> {
    if !f.depends_on(x) {
        return Ok(node::n(0));
    }
    Ok(match f {
        Node::Sym(_) => node::n(1),
        Node::Add(t) => node::add(t.iter().map(|t| differentiate(t, x)).collect::<Result<_>>()?),
        Node::Mul(factors) => {
            let mut terms = Vec::new();
            for (i, factor) in factors.iter().enumerate() {
                if !factor.depends_on(x) {
                    continue;
                }
                let mut product = factors.clone();
                product[i] = differentiate(factor, x)?;
                terms.push(node::mul(product));
            }
            node::add(terms)
        }
        Node::Pow(b, e) => {
            let (b, e) = (&**b, &**e);
            if !e.depends_on(x) {
                node::mul(vec![
                    e.clone(),
                    node::pow(b.clone(), node::sub(e.clone(), node::n(1))),
                    differentiate(b, x)?,
                ])
            } else if !b.depends_on(x) {
                node::mul(vec![f.clone(), node::ln(b.clone()), differentiate(e, x)?])
            } else {
                // (b^e)' = b^e · (e'·ln b + e·b'/b)
                let first = node::mul(vec![differentiate(e, x)?, node::ln(b.clone())]);
                let second = node::mul(vec![e.clone(), node::div(differentiate(b, x)?, b.clone())]);
                node::mul(vec![f.clone(), node::add(vec![first, second])])
            }
        }
        Node::Func(name, args) => {
            let outer = match (name.as_str(), args.as_slice()) {
                ("log", [b, u]) => {
                    if b.depends_on(x) {
                        return differentiate(
                            &node::div(node::ln(u.clone()), node::ln(b.clone())),
                            x,
                        );
                    }
                    let inverse =
                        node::pow(node::mul(vec![u.clone(), node::ln(b.clone())]), node::n(-1));
                    return Ok(node::mul(vec![inverse, differentiate(u, x)?]));
                }
                (_, [u]) => derivative_of(name, u)
                    .ok_or_else(|| CasError::CannotDifferentiate(describe(f)))?,
                _ => return Err(CasError::CannotDifferentiate(describe(f))),
            };
            node::mul(vec![outer, differentiate(&args[0], x)?])
        }
        _ => return Err(CasError::CannotDifferentiate(describe(f))),
    })
}

/// `g'(u)` for de elementære funksjonene.
fn derivative_of(name: &str, u: &Node) -> Option<Node> {
    let square = || node::pow(u.clone(), node::n(2));
    let inverse = |a: Node| node::pow(a, node::n(-1));
    let inverse_root = |a: Node| node::pow(a, node::ratio(-1, 2));
    let one_minus = || node::sub(node::n(1), square());
    Some(match name {
        "sin" => func1("cos", u.clone()),
        "cos" => node::neg(func1("sin", u.clone())),
        "tan" => node::pow(func1("cos", u.clone()), node::n(-2)),
        "cot" => node::neg(node::pow(func1("sin", u.clone()), node::n(-2))),
        "sec" => node::mul(vec![
            func1("sin", u.clone()),
            node::pow(func1("cos", u.clone()), node::n(-2)),
        ]),
        "csc" => node::mul(vec![
            node::n(-1),
            func1("cos", u.clone()),
            node::pow(func1("sin", u.clone()), node::n(-2)),
        ]),
        "asin" => inverse_root(one_minus()),
        "acos" => node::neg(inverse_root(one_minus())),
        "atan" => inverse(node::add(vec![square(), node::n(1)])),
        "acot" => node::neg(inverse(node::add(vec![square(), node::n(1)]))),
        "sinh" => func1("cosh", u.clone()),
        "cosh" => func1("sinh", u.clone()),
        "tanh" => node::pow(func1("cosh", u.clone()), node::n(-2)),
        "asinh" => inverse_root(node::add(vec![square(), node::n(1)])),
        "acosh" => inverse_root(node::sub(square(), node::n(1))),
        "atanh" => inverse(one_minus()),
        "ln" => inverse(u.clone()),
        "lg" => inverse(node::mul(vec![u.clone(), node::ln(node::n(10))])),
        "abs" => node::div(u.clone(), func1("abs", u.clone())),
        // erf'(u) = 2/√π · e^(−u²).
        "erf" => node::mul(vec![
            node::n(2),
            node::pow(node::pi(), node::ratio(-1, 2)),
            node::pow(node::e(), node::neg(square())),
        ]),
        _ => return None,
    })
}

/// Derivert av orden `order`, forenklet.
pub(crate) fn derivative(f: &Node, x: &str, order: u32) -> Result<Node> {
    if order > 20 {
        return Err(CasError::TooLarge);
    }
    let mut out = simplify(f)?;
    for _ in 0..order {
        out = simplify(&differentiate(&out, x)?)?;
        if out.size() > 3000 {
            return Err(CasError::TooLarge);
        }
    }
    Ok(out)
}

pub(crate) fn is_infinite(a: &Node) -> bool {
    node::split_coeff(a).1 == node::inf()
}

/// Ledende grad og koeffisient i et polynom i `x` med konstante koeffisienter.
fn leading(f: &mpoly::MPoly, gens: &mpoly::Gens, x: &str) -> Option<(u32, Node)> {
    let vars: Vec<usize> = f.vars().into_iter().filter(|i| gens.list[*i].depends_on(x)).collect();
    match vars.as_slice() {
        [] => Some((0, f.to_node(gens))),
        [v] if gens.list[*v] == node::sym(x) => {
            let top = f.coeffs(*v).pop()?;
            Some((f.degree(*v), top.to_node(gens)))
        }
        _ => None,
    }
}

fn rational_at_infinity(f: &Node, x: &str, positive: bool) -> Result<Option<Node>> {
    let (rat, gens) = mpoly::rational_form(f, false)?;
    let (Some((n, a)), Some((d, b))) = (leading(&rat.n, &gens, x), leading(&rat.d, &gens, x))
    else {
        return Ok(None);
    };
    if rat.n.is_zero() {
        return Ok(Some(node::n(0)));
    }
    // En ledende koeffisient med parametre som kan bli null, gir et annet svar for de verdiene
    // (`b x/(b x + 1)` går mot 0 når b = 0); da svarer bare [`parameter_cases_at_infinity`].
    // Med lavere grad over brøkstreken er en null i telleren likegyldig (svaret er 0 eller a/b).
    let leading_terms = if n > d { vec![&a, &b] } else { vec![&b] };
    let mut names: Vec<String> = leading_terms
        .into_iter()
        .filter(|c| may_vanish(c, x))
        .flat_map(Node::symbols)
        .filter(|s| s != x)
        .collect();
    if !names.is_empty() {
        names.sort();
        names.dedup();
        return unsupported(msg!("cas.limitParameter", names = names.join(", ")));
    }
    if n < d {
        return Ok(Some(node::n(0)));
    }
    let ratio = simplify(&node::div(a, b))?;
    if n == d {
        return Ok(Some(ratio));
    }
    let Some(s) = simplify::sign(&ratio) else { return Ok(None) };
    let flip = !positive && (n - d) % 2 == 1;
    let up = (s > 0) != flip;
    Ok(Some(if up { node::inf() } else { node::neg(node::inf()) }))
}

/// `u^v` med `x` i både grunntall og eksponent (`(1 + 1/x)^x`): grensen er `e` opphøyd i grensen
/// av `v·ln(u)`, eksakt når den er det (E65). `None` når formen er en annen eller grensen av
/// eksponenten ikke er et eksakt, endelig tall.
fn through_logarithm(f: &Node, x: &str, a: &Node, side: Option<bool>) -> Result<Option<Node>> {
    let Node::Pow(u, v) = f else { return Ok(None) };
    if !u.depends_on(x) || !v.depends_on(x) {
        return Ok(None);
    }
    let exponent = simplify(&node::mul(vec![(**v).clone(), func1("ln", (**u).clone())]))?;
    // Mot `±∞` byttes `x` med `±1/t` og `t → 0`, så L'Hôpital tar `ln(1 + t)/t`.
    let found = if is_infinite(a) {
        let t = crate::placeholder::SUBSTITUTE;
        let sign = if node::split_coeff(a).0.is_positive() { 1 } else { -1 };
        let step = node::mul(vec![node::n(sign), node::pow(node::sym(t), node::n(-1))]);
        limit(&exponent.subs(x, &step), t, &node::n(0))
    } else {
        match side {
            Some(above) => limit_from(&exponent, x, a, above),
            None => limit(&exponent, x, a),
        }
    };
    match found {
        Ok((l, true)) if !l.any(&|n| *n == Node::Const(Cn::Inf)) && is_real(&l) => {
            Ok(Some(simplify(&node::pow(node::e(), l))?))
        }
        _ => Ok(None),
    }
}

/// Kan den ledende koeffisienten `c` bli null for noen verdier av parametrene?
fn may_vanish(c: &Node, x: &str) -> bool {
    c.symbols().iter().any(|s| s != x)
        && !crate::sign::nonzero(c, &crate::condition::Assumptions::new())
}

/// Grensen mot `±∞` av en brøk av polynomer i `x` der den ledende koeffisienten har ukjent
/// fortegn (`a x`, `(a x^2 + 1)/x`) eller kan bli null (`b x/(b x + 1)`): svaret står i tilfeller,
/// `∞ når a > 0`, `−∞ når a < 0`, og grensen med parameteren satt inn der en ledende koeffisient
/// er null (E65). Hvert tilfelle er verdien og vilkåret. `None` når formen er en annen, når
/// fortegnet er kjent og koeffisientene ikke kan bli null (da svarer [`limit`]), eller når det er
/// mer enn én parameter å drøfte (da sier [`limit`] at grensen avhenger av dem).
pub(crate) fn parameter_cases_at_infinity(
    f: &Node,
    x: &str,
    positive: bool,
) -> Result<Option<Vec<(Node, setika_expr::Expr)>>> {
    use setika_expr::Expr;
    let f = simplify(f)?;
    if !f.depends_on(x) || f.symbols().iter().all(|s| s == x) {
        return Ok(None);
    }
    let (rat, gens) = mpoly::rational_form(&f, false)?;
    let (Some((n, a)), Some((d, b))) = (leading(&rat.n, &gens, x), leading(&rat.d, &gens, x))
    else {
        return Ok(None);
    };
    if rat.n.is_zero() {
        return Ok(None);
    }
    // Fortegnet til forholdet a/b er fortegnet til produktet, som ikke har brøk.
    let product = simplify(&node::mul(vec![a.clone(), b.clone()]))?;
    let unknown_sign = n > d && simplify::sign(&product).is_none();
    let vanishing: Vec<&Node> = match n > d {
        true => vec![&a, &b],
        false => vec![&b],
    }
    .into_iter()
    .filter(|c| may_vanish(c, x))
    .collect();
    if !unknown_sign && vanishing.is_empty() {
        return Ok(None);
    }
    let mut parameters: Vec<String> =
        [&a, &b].into_iter().flat_map(Node::symbols).filter(|s| s != x).collect();
    parameters.sort();
    parameters.dedup();
    let [p] = parameters.as_slice() else { return Ok(None) };
    let p = p.clone();
    // `a − 1 > 0` skrives `a > 1`, som ellers i svar med vilkår. `None` når vilkårene aldri holder.
    let condition = |list: Vec<Constraint>| -> Result<Option<Option<Expr>>> {
        let mut reduced = Vec::new();
        for c in &list {
            if !crate::condition::reduce(c, &crate::condition::Assumptions::new(), &mut reduced)? {
                return Ok(None);
            }
        }
        let Some(settled) = crate::condition::settle(reduced) else { return Ok(None) };
        let parts = crate::condition::relations(&settled)?;
        Ok(Some(parts.into_iter().reduce(|a, b| Expr::binary(setika_expr::BinaryOp::And, a, b))))
    };
    let nonzero: Vec<Constraint> =
        vanishing.iter().map(|c| Constraint::NonZero((*c).clone())).collect();
    // Der en ledende koeffisient er null, faller graden: grensen regnes på nytt med verdien satt
    // inn.
    let mut zeros: Vec<Node> = Vec::new();
    for c in vanishing {
        let roots =
            crate::solve::zeros(&crate::solve::prepare(c, &p), &p, crate::solve::Domain::Real, 0)?;
        if roots.all
            || roots.list.iter().any(|r| r.param.is_some() || !r.exact || !r.conditions.is_empty())
        {
            return Ok(None);
        }
        for root in roots.list {
            if !zeros.iter().any(|z| {
                simplify::is_zero(&node::add(vec![z.clone(), node::neg(root.value.clone())]))
            }) {
                zeros.push(root.value);
            }
        }
    }
    let mut generic: Vec<(Node, Vec<Constraint>)> = Vec::new();
    if n > d {
        let (k, rest) = node::split_coeff(&product);
        let flip = !positive && (n - d) % 2 == 1;
        let up = |s: i8| if (s > 0) != flip { node::inf() } else { node::neg(node::inf()) };
        let (above, below) = if k.is_negative() { (-1, 1) } else { (1, -1) };
        // Fortegnet til produktet gir også at ingen av koeffisientene er null.
        for (s, sign) in [(above, rest.clone()), (below, node::neg(rest))] {
            generic.push((up(s), vec![Constraint::Positive(sign)]));
        }
    } else {
        let value = if n == d { simplify(&node::div(a, b))? } else { node::n(0) };
        generic.push((value, nonzero));
    }
    let mut cases = Vec::new();
    for (value, list) in generic {
        match condition(list)? {
            None => {}
            Some(Some(c)) => cases.push((value, c)),
            // Et tilfelle uten vilkår skulle vært svart av `limit`.
            Some(None) => return Ok(None),
        }
    }
    for zero in zeros {
        let g = f.subs(&p, &zero);
        let at = if positive { node::inf() } else { node::neg(node::inf()) };
        let (value, _) = limit(&g, x, &at)?;
        cases.push((
            value,
            Expr::equation(Expr::symbol(p.clone()), crate::convert::to_expr(&zero)?),
        ));
    }
    Ok(Some(cases))
}

/// Er `f` bygget av potenser av `x` med konstante koeffisienter (minst én positiv potens)?
fn grows_like_power(f: &Node, x: &str) -> bool {
    let power = |g: &Node| match g {
        Node::Sym(s) => s == x,
        Node::Pow(b, e) => {
            matches!(&**b, Node::Sym(s) if s == x) && e.as_num().is_some_and(Signed::is_positive)
        }
        _ => false,
    };
    let term = |g: &Node| match g {
        Node::Mul(factors) => {
            factors.iter().any(power) && factors.iter().all(|h| power(h) || !h.depends_on(x))
        }
        other => power(other) || !other.depends_on(x),
    };
    match f {
        Node::Add(t) => t.iter().all(term) && t.iter().any(|g| g.depends_on(x)),
        other => other.depends_on(x) && term(other),
    }
}

/// Grensen mot uendelig satt sammen av grensene til delene. `None` når formen er ubestemt.
fn at_infinity(f: &Node, x: &str, positive: bool) -> Option<Node> {
    let minus_infinity = || node::neg(node::inf());
    if !f.depends_on(x) {
        return Some(f.clone());
    }
    let go = |g: &Node| at_infinity(g, x, positive);
    let direction = |g: &Node| -> Option<i8> {
        if is_infinite(g) {
            Some(if node::split_coeff(g).0.is_positive() { 1 } else { -1 })
        } else {
            None
        }
    };
    Some(match f {
        Node::Sym(_) => {
            if positive {
                node::inf()
            } else {
                minus_infinity()
            }
        }
        Node::Add(t) => {
            let parts: Option<Vec<Node>> = t.iter().map(go).collect();
            let sum = node::add(parts?);
            if sum == Node::Undefined {
                return None;
            }
            sum
        }
        Node::Mul(factors) => {
            // Avtagende eksponentialfunksjoner slår potenser og logaritmer.
            let decaying = |g: &Node| {
                matches!(g, Node::Pow(b, e) if **b == node::e()
                    && grows_like_power(e, x)
                    && at_infinity(e, x, positive).is_some_and(|l| direction(&l) == Some(-1)))
            };
            let tame = |g: &Node| {
                !g.depends_on(x)
                    || matches!(g, Node::Sym(_))
                    || matches!(g, Node::Func(n, a) if (n == "ln" || n == "lg")
                        && a.iter().all(|u| grows_like_power(u, x)))
                    || matches!(g, Node::Pow(b, e) if matches!(**b, Node::Sym(_)) && !e.depends_on(x))
            };
            if factors.iter().any(decaying) && factors.iter().all(|g| decaying(g) || tame(g)) {
                return Some(node::n(0));
            }
            if squeezed(factors, x, positive) {
                return Some(node::n(0));
            }
            let parts: Vec<Node> = factors.iter().map(go).collect::<Option<_>>()?;
            if parts.iter().any(is_infinite) {
                let mut sign = 1;
                for p in &parts {
                    sign *= match direction(p) {
                        Some(s) => s,
                        None => simplify::sign(p).filter(|s| *s != 0)?,
                    };
                }
                if sign > 0 { node::inf() } else { minus_infinity() }
            } else {
                node::mul(parts)
            }
        }
        Node::Pow(b, e) => {
            let (base, exp) = (go(b)?, go(e)?);
            if let Some(s) = direction(&exp) {
                if **b == node::e() {
                    if s > 0 { node::inf() } else { node::n(0) }
                } else if b.as_num().is_some_and(|r| r.is_positive() && !r.is_one()) {
                    node::pow((**b).clone(), exp)
                } else {
                    return None;
                }
            } else if let Some(s) = direction(&base) {
                let k = exp.as_num()?;
                if k.is_zero() {
                    // ∞^0 er ubestemt.
                    return None;
                } else if k.is_negative() {
                    node::n(0)
                } else if s > 0 || (k.numer().is_even() && k.denom().is_odd()) {
                    node::inf()
                } else if k.denom().is_odd() {
                    minus_infinity()
                } else {
                    return None;
                }
            } else if base.is_zero() && !exp.as_num().is_some_and(Signed::is_positive) {
                return None;
            } else {
                node::pow(base, exp)
            }
        }
        Node::Func(name, args) => {
            let [u] = args.as_slice() else { return None };
            let inner = go(u)?;
            match (name.as_str(), direction(&inner)) {
                ("ln" | "lg", Some(1)) => node::inf(),
                ("atan", Some(s)) => node::mul(vec![node::ratio(i64::from(s), 2), node::pi()]),
                ("erf", Some(s)) => node::n(i64::from(s)),
                ("abs", Some(_)) => node::inf(),
                ("floor" | "ceil", Some(s)) => {
                    if s > 0 {
                        node::inf()
                    } else {
                        minus_infinity()
                    }
                }
                (_, Some(_)) => return None,
                ("ln" | "lg", None) if simplify::sign(&inner) != Some(1) => return None,
                (n, None) if funcs::has_jumps(n) => return None,
                (_, None) => node::func(name, vec![inner]),
            }
        }
        _ => return None,
    })
}

/// Er `g` begrenset overalt der den er definert: `sin(u)`, `cos(u)` og hele, positive potenser av
/// dem. Ikke `tan`, og ikke negative eller ikke-hele eksponenter.
fn bounded(g: &Node) -> bool {
    match g {
        Node::Func(name, args) => matches!(name.as_str(), "sin" | "cos") && args.len() == 1,
        Node::Pow(b, e) => {
            bounded(b) && e.as_num().is_some_and(|r| r.is_integer() && r.is_positive())
        }
        _ => false,
    }
}

/// Skviseregelen (#9): en begrenset faktor ([`bounded`]) ganger noe som går mot `0` mot `±∞`, går
/// mot `0` (`sin(x)/x`, `cos(3x)/x²`). Resten må ha den eksakte grensen `0`; ellers sier regelen
/// ingenting. Regelen gjelder bare når produktet er definert overalt langt ute
/// ([`surely_defined_towards`]): `sin(1/floor(1/x))/x` er ikke definert for `x > 1`.
fn squeezed(factors: &[Node], x: &str, positive: bool) -> bool {
    let oscillates = |g: &Node| g.depends_on(x) && bounded(g);
    if !factors.iter().any(oscillates) {
        return false;
    }
    let mut conditions = Vec::new();
    if constraint::domain(&node::mul(factors.to_vec()), &mut conditions).is_err()
        || !surely_defined_towards(&conditions, x, positive)
    {
        return false;
    }
    let rest: Vec<Node> = factors.iter().filter(|g| !oscillates(g)).cloned().collect();
    at_infinity(&node::mul(rest), x, positive).is_some_and(|l| simplify::is_zero(&l))
}

/// Skviseregelen ved et endelig punkt fra én side (`x·sin(1/x)` mot 0): med `x = a ± 1/t` er det
/// regelen mot `+∞` i `t`. `None` når regelen ikke gjelder, eller funksjonen ikke er definert på
/// den siden.
fn squeezed_side(f: &Node, x: &str, a: &Node, above: bool) -> Option<Node> {
    let direction = if above { 1 } else { -1 };
    let step = node::mul(vec![node::n(direction), node::pow(node::sym(x), node::n(-1))]);
    let g = simplify(&f.subs(x, &node::add(vec![a.clone(), step]))).ok()?;
    let mut conditions = Vec::new();
    constraint::domain(&g, &mut conditions).ok()?;
    if defined_towards(&conditions, x, true) != Some(true) {
        return None;
    }
    let Node::Mul(factors) = &g else { return None };
    squeezed(factors, x, true).then(|| node::n(0))
}

/// Hver `abs(u)` i `f` (som avhenger av `x`) byttet ut med `u` eller `−u` etter fortegnet `sign(u)`
/// sier at `u` får nær punktet grensen tas mot (#9): `abs(x)/x` mot 0 ovenfra er `x/x`. Bare et
/// bevist fortegn (±1) bytter; `None` når ingen ble byttet.
fn without_abs(f: &Node, x: &str, sign: &dyn Fn(&Node) -> Option<i8>) -> Option<Node> {
    fn collect(f: &Node, x: &str, out: &mut Vec<Node>) {
        if let Node::Func(name, args) = f
            && name == "abs"
            && args.len() == 1
            && f.depends_on(x)
            && !out.contains(f)
        {
            out.push(f.clone());
        }
        for c in f.children() {
            collect(c, x, out);
        }
    }
    let mut found = Vec::new();
    collect(f, x, &mut found);
    let mut g = f.clone();
    let mut changed = false;
    for term in found {
        let Node::Func(_, args) = &term else { continue };
        let u = &args[0];
        let replacement = match sign(u) {
            Some(1) => u.clone(),
            Some(-1) => node::neg(u.clone()),
            _ => continue,
        };
        let next = g.replace(&term, &replacement);
        changed |= next != g;
        g = next;
    }
    changed.then(|| simplify(&g).ok()).flatten()
}

/// Fortegnet `u` får nær `a` fra den ene siden: fortegnet mot `+∞` av `u(a ± 1/t)`.
fn sign_beside(u: &Node, x: &str, a: &Node, above: bool) -> Option<i8> {
    let direction = if above { 1 } else { -1 };
    let step = node::mul(vec![node::n(direction), node::pow(node::sym(x), node::n(-1))]);
    let g = simplify(&u.subs(x, &node::add(vec![a.clone(), step]))).ok()?;
    sign_towards(&g, x, true).filter(|s| *s != 0)
}

/// Grensen av `f` uten absoluttverdiene ([`without_abs`]), når den er eksakt. Et numerisk anslag
/// teller ikke: da står merket om tilnærming som før, og kalleren regner videre med `f`.
fn exact_without_abs(
    f: Option<Node>,
    limit: impl FnOnce(&Node) -> Result<(Node, bool)>,
) -> Result<Option<Node>> {
    let Some(g) = f else { return Ok(None) };
    let saved = crate::budget::peek_approximated();
    match limit(&g) {
        Ok((v, true)) => Ok(Some(v)),
        Err(CasError::TooLarge) => Err(CasError::TooLarge),
        _ => {
            crate::budget::set_approximated(saved);
            Ok(None)
        }
    }
}

/// Har uttrykket ledd som endrer seg så sakte at de vanlige stikkprøvene kan lure oss:
/// logaritmer av noe som går mot `0` eller `∞`, eller potenser med svært liten eksponent?
fn creeps(f: &Node, x: &str, at: f64, side: f64) -> bool {
    f.any(&|n| match n {
        Node::Func(name, args) if matches!(name.as_str(), "ln" | "lg" | "log") => {
            let Some(u) = args.last().filter(|u| u.depends_on(x)) else { return false };
            let Ok(fun) = Fun::new(u, x) else { return true };
            far_points(at, side).any(|p| {
                let v = fun.at(p).abs();
                !(1e-6..=1e6).contains(&v)
            })
        }
        Node::Pow(b, e) => {
            b.depends_on(x)
                && e.as_num().is_some_and(|r| !r.is_zero() && r.abs() < crate::arith::frac(1, 10))
        }
        _ => false,
    })
}

/// Har `g` et ledd som kan svinge langt ute mot `±∞`: en trigonometrisk funksjon eller en
/// funksjon med sprang der argumentet ikke har en endelig grense? Uten bevis for en endelig grense
/// regnes leddet som svingende.
fn oscillates(g: &Node, x: &str, positive: bool) -> bool {
    g.any(&|n| match n {
        Node::Func(name, args) => {
            (matches!(name.as_str(), "sin" | "cos" | "tan" | "cot" | "sec" | "csc")
                || funcs::has_jumps(name))
                && args.iter().any(|u| u.depends_on(x) && !finite_towards(u, x, positive))
        }
        _ => false,
    })
}

/// Har `u` en endelig grense mot `±∞`, bevist eksakt?
fn finite_towards(u: &Node, x: &str, positive: bool) -> bool {
    at_infinity(u, x, positive)
        .or_else(|| growth::limit(u, x, positive))
        .is_some_and(|l| !is_infinite(&l) && numeric::value(&l).is_some_and(f64::is_finite))
}

/// Et intervall som inneholder alle verdiene `g` kan få, når `g` er bygd av tall, `sin`, `cos`,
/// `abs`, summer, produkter og potenser med positiv heltallseksponent. `None` ellers.
fn bounds(g: &Node, x: &str) -> Option<(f64, f64)> {
    let product = |(a, b): (f64, f64), (c, d): (f64, f64)| {
        let p = [a * c, a * d, b * c, b * d];
        (
            p.iter().copied().fold(f64::INFINITY, f64::min),
            p.iter().copied().fold(f64::NEG_INFINITY, f64::max),
        )
    };
    let range = match g {
        _ if !g.depends_on(x) => numeric::value(g).map(|v| (v, v)),
        Node::Func(name, args) if matches!(name.as_str(), "sin" | "cos") && args.len() == 1 => {
            Some((-1.0, 1.0))
        }
        Node::Func(name, args) if name == "abs" && args.len() == 1 => {
            let (lo, hi) = bounds(&args[0], x)?;
            Some(if lo >= 0.0 {
                (lo, hi)
            } else if hi <= 0.0 {
                (-hi, -lo)
            } else {
                (0.0, hi.max(-lo))
            })
        }
        Node::Add(terms) => terms.iter().try_fold((0.0, 0.0), |(lo, hi), t| {
            let (a, b) = bounds(t, x)?;
            Some((lo + a, hi + b))
        }),
        Node::Mul(factors) => {
            factors.iter().try_fold((1.0, 1.0), |acc, f| Some(product(acc, bounds(f, x)?)))
        }
        Node::Pow(b, e) => {
            let n = e.as_num().filter(|r| r.is_integer() && r.is_positive())?;
            let n = i32::try_from(n.to_integer()).ok()?;
            let (lo, hi) = bounds(b, x)?;
            let (small, large) = (lo.abs().min(hi.abs()), lo.abs().max(hi.abs()));
            Some(if n % 2 == 1 {
                (lo.powi(n), hi.powi(n))
            } else if lo <= 0.0 && hi >= 0.0 {
                (0.0, large.powi(n))
            } else {
                (small.powi(n), large.powi(n))
            })
        }
        _ => None,
    }?;
    (range.0.is_finite() && range.1.is_finite()).then_some(range)
}

/// Er det bevist at `g` ikke har nullpunkter langt ute mot `±∞` (#50, #98)? Bare ledd som kan
/// svinge ([`oscillates`]), trenger bevis. Et produkt er null der en faktor er null. Ellers holder
/// det at fortegnet `g` til slutt får er kjent, eller at `g = N + B` der `B` er begrenset
/// ([`bounds`]) og `N` går mot `±∞` eller mot en grense som holder `N + B` strengt borte fra null:
/// `2 + sin(x)` holder, `1 + sin(x)` og `1 + 1/x + sin(x)` gjør det ikke.
fn stays_nonzero(g: &Node, x: &str, positive: bool) -> bool {
    if !oscillates(g, x, positive) {
        return true;
    }
    match g {
        Node::Mul(factors) => return factors.iter().all(|f| stays_nonzero(f, x, positive)),
        Node::Pow(b, _) => return stays_nonzero(b, x, positive),
        Node::Func(name, args) if name == "abs" && args.len() == 1 => {
            return stays_nonzero(&args[0], x, positive);
        }
        // En sum med felles faktor, som `x·sin(x) + 2x`, ses faktor for faktor.
        Node::Add(_) => {
            if let Ok((factors, false)) = crate::factor::numerator_factors(g)
                && factors.len() > 1
            {
                return factors.iter().all(|f| stays_nonzero(f, x, positive));
            }
        }
        _ => {}
    }
    if matches!(sign_towards(g, x, positive), Some(1 | -1)) {
        return true;
    }
    let terms = match g {
        Node::Add(terms) => terms.clone(),
        other => vec![other.clone()],
    };
    let (bounded, rest): (Vec<Node>, Vec<Node>) =
        terms.into_iter().partition(|t| bounds(t, x).is_some());
    let Some((lo, hi)) = bounds(&node::add(bounded), x) else { return false };
    let rest = node::add(rest);
    let Some(l) = at_infinity(&rest, x, positive).or_else(|| growth::limit(&rest, x, positive))
    else {
        return false;
    };
    if is_infinite(&l) {
        return true;
    }
    let Some(v) = numeric::value(&l).filter(|v| v.is_finite()) else { return false };
    // Litt margin for avrundingen i flyttallene over.
    let margin = 1e-9 * (1.0 + v.abs() + lo.abs() + hi.abs());
    v + lo > margin || v + hi < -margin
}

/// Er det bevist at betingelsene `g ≠ 0` og `g > 0` i `f` ikke har nullpunkter som hoper seg opp
/// mot `a` fra siden `side` (`x = a ± 1/t` ved et endelig punkt)? Ellers har funksjonen poler eller
/// hull så nær punktet vi vil, og stikkprøvene mellom dem kan se ut som en grense: `tan(x)/x` og
/// `1/(x(1 + sin(x)))` mot ∞, `x·tan(1/x)` mot 0 (#50, #98).
fn no_zeros_near(f: &Node, x: &str, a: &Node, side: f64) -> bool {
    let (g, positive) = if is_infinite(a) {
        (f.clone(), node::split_coeff(a).0.is_positive())
    } else {
        let step = node::mul(vec![node::n(side as i64), node::pow(node::sym(x), node::n(-1))]);
        // Uten forenklet uttrykk eller definisjonsmengde er det ingen betingelser å se på; da
        // avgjør stikkprøvene som før.
        let Ok(g) = simplify(&f.subs(x, &node::add(vec![a.clone(), step]))) else { return true };
        (g, true)
    };
    let mut conditions = Vec::new();
    if constraint::domain(&g, &mut conditions).is_err() {
        return true;
    }
    conditions.iter().all(|c| match c {
        Constraint::NonZero(u) | Constraint::Positive(u) => {
            !u.depends_on(x) || stays_nonzero(u, x, positive)
        }
        Constraint::NonNegative(_) => true,
    })
}

fn numeric_limit(f: &Node, x: &str, a: &Node) -> Result<Node> {
    numeric_limit_from(f, x, a, None)
}

/// Som [`numeric_limit`]; med `side` (`-1.0` eller `1.0`) følges bare den ene siden av et endelig punkt.
#[expect(clippy::float_cmp, reason = "nøyaktig likhet først, så toleranse")]
fn numeric_limit_from(f: &Node, x: &str, a: &Node, side: Option<f64>) -> Result<Node> {
    let at = if is_infinite(a) {
        if node::split_coeff(a).0.is_positive() { f64::INFINITY } else { f64::NEG_INFINITY }
    } else {
        numeric::value(a).ok_or(CasError::NoLimit)?
    };
    if numeric::has_steps(f) && at.is_infinite() {
        return Err(CasError::NoLimit);
    }
    let sides: &[f64] = match side {
        _ if at.is_infinite() => &[1.0],
        Some(s) if s > 0.0 => &[1.0],
        Some(_) => &[-1.0],
        None => &[-1.0, 1.0],
    };
    if sides.iter().any(|s| !no_zeros_near(f, x, a, *s)) {
        return Err(CasError::NoLimit);
    }
    let fun = Fun::new(f, x)?;
    let value_at = |t: f64| fun.at(t);
    let follow = |side: f64| match approach(&value_at, at, side) {
        Approach::Value(v) if creeps(f, x, at, side) && contradicted(&value_at, at, side, v) => {
            Approach::Unknown
        }
        other => other,
    };
    let value = if at.is_infinite() {
        match follow(1.0) {
            Approach::Value(v) => v,
            _ => return Err(CasError::NoLimit),
        }
    } else if let Some(side) = side {
        match follow(side) {
            Approach::Value(v) => v,
            _ => return Err(CasError::NoLimit),
        }
    } else {
        match (follow(-1.0), follow(1.0)) {
            (Approach::Value(a), Approach::Value(b)) => {
                let close =
                    a.is_finite() && b.is_finite() && (a - b).abs() <= 1e-4 * a.abs().max(1.0);
                if a == b || close {
                    0.5 * a + 0.5 * b
                } else {
                    return Err(CasError::NoLimit);
                }
            }
            // Funksjonen finnes bare på den ene siden: grensen er den ensidige.
            (Approach::Outside, Approach::Value(v)) | (Approach::Value(v), Approach::Outside) => v,
            _ => return Err(CasError::NoLimit),
        }
    };
    if value.is_infinite() {
        return Ok(if value > 0.0 { node::inf() } else { node::neg(node::inf()) });
    }
    if value == 0.0 && sides.iter().any(|s| lost_in_rounding(f, x, at, *s)) {
        return unsupported(msg!("cas.unreliableDecimal"));
    }
    let rounded = decimal::round_significant(value, 6) + 0.0;
    let rational = num_rational::BigRational::from_float(rounded).ok_or(CasError::NoLimit)?;
    crate::budget::mark_approximated();
    Ok(node::num(rational))
}

/// Er verdiene nær punktet bare avrundingsrester, fordi leddene slukker hverandre ut? Da er en
/// grense lik 0 et tegn på at sifrene er borte, ikke på at funksjonen går mot 0 (#228).
fn lost_in_rounding(f: &Node, x: &str, at: f64, side: f64) -> bool {
    [4, 6, 8].into_iter().any(|k| {
        let scale = 10f64.powi(k);
        let t = if at.is_infinite() { at.signum() * scale } else { at + side / scale };
        num_rational::BigRational::from_float(t).is_some_and(|t| {
            matches!(numeric::reliable(&f.subs(x, &node::num(t))), numeric::Value::Cancelled(_))
        })
    })
}

/// Kan funksjonsverdien i punktet brukes som svar?
fn is_real(value: &Node) -> bool {
    value.has_symbols() || numeric::value(value).is_some()
}

/// Uttrykket med punktet satt inn, forenklet, når det er et reelt tall. Nevneren kan først bli null
/// når den forenkles (`x² − x − 1` i `1/2 + √5/2`): da har uttrykket ingen verdi i punktet, og det
/// er en pol eller et hull grensen må undersøke, ikke en feil.
fn value_there(direct: &Node) -> Result<Option<Node>> {
    match simplify(direct) {
        Ok(v) => Ok(is_real(&v).then_some(v)),
        Err(CasError::Undefined) => Ok(None),
        Err(e) => Err(e),
    }
}

/// Potenser på formen `0^0`, der innsetting ikke sier noe om grensen.
fn zero_to_zero(f: &Node, x: &str, a: &Node) -> bool {
    f.any(&|n| {
        matches!(n, Node::Pow(b, e) if b.depends_on(x) && e.depends_on(x)
            && simplify::is_zero(&b.subs(x, a)) && simplify::is_zero(&e.subs(x, a)))
    })
}

/// Fortegnet `g` til slutt får mot `±∞`.
fn sign_towards(g: &Node, x: &str, positive: bool) -> Option<i8> {
    if !g.depends_on(x) {
        return simplify::sign(g);
    }
    if let Some(s) = growth::eventual_sign(g, x, positive) {
        return Some(s);
    }
    let value = at_infinity(g, x, positive)?;
    if is_infinite(&value) {
        return Some(if node::split_coeff(&value).0.is_positive() { 1 } else { -1 });
    }
    simplify::sign(&value).filter(|s| *s != 0)
}

/// Er betingelsene oppfylt langt ute mot `±∞`? `Some(false)` når en av dem er brutt der, `None`
/// når det ikke kan avgjøres.
fn defined_towards(conditions: &[Constraint], x: &str, positive: bool) -> Option<bool> {
    let mut known = true;
    for c in conditions.iter().filter(|c| c.argument().depends_on(x)) {
        let sign = sign_towards(c.argument(), x, positive);
        match (c, sign) {
            // Nullpunkter lenger og lenger ute gir ingen grense, men det avgjøres ikke her.
            (Constraint::NonZero(_), _) => {}
            (_, Some(-1)) => return Some(false),
            (_, Some(_)) => {}
            (_, None) => known = false,
        }
    }
    known.then_some(true)
}

/// Er hver betingelse bevist oppfylt langt ute mot `±∞`, med fortegnet argumentet til slutt får?
/// Strengere enn [`defined_towards`]: også `NonZero` må bevises, og uten bevis er svaret `false`.
fn surely_defined_towards(conditions: &[Constraint], x: &str, positive: bool) -> bool {
    conditions.iter().filter(|c| c.argument().depends_on(x)).all(|c| {
        let sign = sign_towards(c.argument(), x, positive);
        match c {
            Constraint::NonZero(_) => matches!(sign, Some(1 | -1)),
            Constraint::Positive(_) => sign == Some(1),
            Constraint::NonNegative(_) => matches!(sign, Some(0 | 1)),
        }
    })
}

fn nowhere<T>() -> Result<T> {
    unsupported(msg!("cas.limitNoDomain"))
}

/// Feiler når uttrykket slik det er skrevet ikke er definert på veien mot `a`: langt ute mot `±∞`,
/// eller på siden av et tall `above` ber om (`Some(true)` over, `None` begge sider).
pub(crate) fn require_defined_towards(
    conditions: &[Constraint],
    x: &str,
    a: &Node,
    above: Option<bool>,
) -> Result<()> {
    let gone = if is_infinite(a) {
        defined_towards(conditions, x, node::split_coeff(a).0.is_positive()) == Some(false)
    } else {
        match above {
            Some(above) => undefined_beside(conditions, x, a, above),
            None => [true, false].into_iter().all(|s| undefined_beside(conditions, x, a, s)),
        }
    };
    if gone { nowhere() } else { Ok(()) }
}

/// Siden av tallet `a` uttrykket er definert på (`true` over), når det bare er den ene.
pub(crate) fn only_side(conditions: &[Constraint], x: &str, a: &Node) -> Option<bool> {
    if is_infinite(a) {
        return None;
    }
    let below = undefined_beside(conditions, x, a, false);
    (below != undefined_beside(conditions, x, a, true)).then_some(below)
}

/// Er en av betingelsene brutt rett over (`above`) eller rett under tallet `a`? Er argumentet 0 i `a`
/// (`ln(x)` i 0) eller uten verdi der (`ln(1/x)` i 0), avgjør fortegnet etter `x = a ± 1/t`. `false` når det ikke kan avgjøres.
fn undefined_beside(conditions: &[Constraint], x: &str, a: &Node, above: bool) -> bool {
    if a.has_symbols() {
        return false;
    }
    let needs =
        |c: &&Constraint| !matches!(c, Constraint::NonZero(_)) && c.argument().depends_on(x);
    conditions.iter().filter(needs).any(|c| {
        let g = c.argument();
        match simplify::sign(&g.subs(x, a)) {
            Some(0) | None => {
                let step = node::pow(node::sym(x), node::n(-1));
                let step = if above { step } else { node::neg(step) };
                let g = g.subs(x, &node::add(vec![a.clone(), step]));
                sign_towards(&g, x, true) == Some(-1)
            }
            sign => sign == Some(-1),
        }
    })
}

/// Grensen ved et endelig punkt, bevist med vekstrangering etter `x = a ± 1/t`.
fn growth_at(f: &Node, x: &str, a: &Node) -> Option<Node> {
    let side = |direction: i64| -> Option<Option<Node>> {
        let step = node::mul(vec![node::n(direction), node::pow(node::sym(x), node::n(-1))]);
        let g = f.subs(x, &node::add(vec![a.clone(), step]));
        let mut conditions = Vec::new();
        constraint::domain(&g, &mut conditions).ok()?;
        match defined_towards(&conditions, x, true) {
            Some(true) => growth::limit(&g, x, true).map(Some),
            // Funksjonen finnes ikke på denne siden.
            Some(false) => Some(None),
            None => None,
        }
    };
    match (side(-1)?, side(1)?) {
        (Some(l), Some(r)) => (l == r).then_some(l),
        (Some(v), None) | (None, Some(v)) => Some(v),
        (None, None) => None,
    }
}

/// Grensen fra én side av `a` når `f` er et tall delt på noe som er null i `a` (en pol). Fortegnet
/// på nevneren nær `a` leses av den første deriverte som ikke er null der, så også en dobbel rot
/// (`1/(1 + sin(x))` mot −π/2) gir ∞ og ikke «ingen grense» (E62 (2)). `None` når det ikke kan
/// avgjøres; `Some(None)` når funksjonen ikke finnes på den siden.
fn pole_side(f: &Node, x: &str, a: &Node, above: bool) -> Option<Option<Node>> {
    let direction = if above { 1 } else { -1 };
    let step = node::mul(vec![node::n(direction), node::pow(node::sym(x), node::n(-1))]);
    let g = f.subs(x, &node::add(vec![a.clone(), step]));
    let mut conditions = Vec::new();
    constraint::domain(&g, &mut conditions).ok()?;
    if !defined_towards(&conditions, x, true)? {
        return Some(None);
    }
    let (rat, gens) = mpoly::rational_form(f, false).ok()?;
    let top = rat.n.to_node(&gens);
    let mut bottom = rat.d.to_node(&gens);
    let p = numeric::value(&simplify(&top.subs(x, a)).ok()?)?;
    if !p.is_finite() || p == 0.0 || !simplify::is_zero(&simplify(&bottom.subs(x, a)).ok()?) {
        return None;
    }
    for order in 1..=6 {
        bottom = simplify(&differentiate(&bottom, x).ok()?).ok()?;
        let at = simplify(&bottom.subs(x, a)).ok()?;
        if simplify::is_zero(&at) {
            continue;
        }
        let d = numeric::value(&at)?;
        if !d.is_finite() || d == 0.0 {
            return None;
        }
        let side = if !above && order % 2 == 1 { -1.0 } else { 1.0 };
        let positive = p * d * side > 0.0;
        return Some(Some(if positive { node::inf() } else { node::neg(node::inf()) }));
    }
    None
}

/// Ensidig grense av `f` når `x → a` ovenfra (`above`) eller nedenfra. Mot `±∞` finnes bare én side,
/// så der er svaret den vanlige grensen.
pub(crate) fn limit_from(f: &Node, x: &str, a: &Node, above: bool) -> Result<(Node, bool)> {
    let f = simplify(f)?;
    if !f.depends_on(x) || is_infinite(a) {
        return limit(&f, x, a);
    }
    let direction = if above { 1 } else { -1 };
    let step = node::mul(vec![node::n(direction), node::pow(node::sym(x), node::n(-1))]);
    let g = f.subs(x, &node::add(vec![a.clone(), step]));
    let mut conditions = Vec::new();
    if constraint::domain(&g, &mut conditions).is_ok()
        && defined_towards(&conditions, x, true) == Some(false)
    {
        return nowhere();
    }
    // Som den tosidige grensen: der uttrykket er definert og glatt, er grensen verdien. Det gir
    // også svar med parametre (`a x² + 3x − 4` mot −2 gir `4a − 10`).
    let jumps = numeric::has_steps(&f) || f.any(&|n| matches!(n, Node::Func(m, _) if m == "acot"));
    if !jumps && !zero_to_zero(&f, x, a) {
        let direct = f.subs(x, a);
        if direct != Node::Undefined
            && !direct.any(&|n| *n == Node::Const(Cn::Inf))
            && let Some(direct) = value_there(&direct)?
        {
            return Ok((direct, true));
        }
    }
    if !numeric::has_steps(&f)
        && let Some(v) = growth::limit(&g, x, true)
    {
        return Ok((simplify(&v)?, true));
    }
    if !jumps {
        let reduced = match zero_to_zero(&f, x, a) {
            true => None,
            false => match lhopital(&f, x, a)? {
                Quotient::Value(v) => return Ok((v, true)),
                Quotient::Pole(g) => Some(g),
            },
        };
        if let Some(Some(v)) = pole_side(reduced.as_ref().unwrap_or(&f), x, a, above) {
            return Ok((v, true));
        }
    }
    if let Some(v) = through_logarithm(&f, x, a, Some(above))? {
        return Ok((v, true));
    }
    let side = |u: &Node| sign_beside(u, x, a, above);
    if let Some(v) = exact_without_abs(without_abs(&f, x, &side), |g| limit_from(g, x, a, above))? {
        return Ok((v, true));
    }
    if let Some(v) = squeezed_side(&f, x, a, above) {
        return Ok((v, true));
    }
    numeric_limit_from(&f, x, a, Some(f64::from(direction as i32))).map(|v| (v, false))
}

/// `f` skrevet slik at delene som er null i roten nær `a`, er nøyaktig null i `a`. `a` er en rot
/// funnet numerisk, med tolv sifre: `x³ − x − 1` er 10⁻¹² der, ikke null, og `1/(x³ − x − 1)` hadde
/// en endelig verdi i det som er en pol. Hver innerste del med et enkelt nullpunkt i `a` innenfor
/// nøyaktigheten til roten blir `u(x) − u(a)`. Kurven flyttes da mindre enn roten er avrundet, og de
/// eksakte grensereglene kan brukes. Felles faktorer er forkortet først, så et hull er borte.
/// `None` når en del kan ha et nullpunkt av høyere orden der, eller ikke kan regnes ut, og når to
/// deler er null i hvert sitt punkt (`(x − 1.3247179572)` over `x³ − x − 1`).
pub(crate) fn settled_at(f: &Node, x: &str, a: &Node) -> Result<Option<Node>> {
    let scale = numeric::value(a).ok_or(CasError::NoLimit)?.abs().max(1.0);
    let mut zeros = Vec::new();
    let settled = settle(&simplify(f)?, x, a, scale, &mut zeros);
    // Samme rot regnet ut av to deler er lik i flere sifre enn de tolv `a` har. Null er et
    // nullpunkt i selve det avrundede tallet.
    let same = |d: &f64| (d - zeros[0]).abs() <= 1e-13 * scale && (*d == 0.0) == (zeros[0] == 0.0);
    Ok(settled.filter(|_| zeros.iter().all(same)))
}

/// `zeros` samler avstanden fra `a` til nullpunktet i hver del.
fn settle(n: &Node, x: &str, a: &Node, scale: f64, zeros: &mut Vec<f64>) -> Option<Node> {
    if !n.depends_on(x) || matches!(n, Node::Sym(_)) {
        return Some(n.clone());
    }
    // Polene til `tan`, `cot`, `sec` og `csc` er nullpunktene til `cos` og `sin`.
    if let Node::Func(name, args) = n
        && let [u] = args.as_slice()
    {
        let (top, bottom) = match name.as_str() {
            "tan" => (func1("sin", u.clone()), "cos"),
            "cot" => (func1("cos", u.clone()), "sin"),
            "sec" => (node::n(1), "cos"),
            "csc" => (node::n(1), "sin"),
            _ => (node::n(1), ""),
        };
        if !bottom.is_empty() {
            let bottom = settle(&func1(bottom, u.clone()), x, a, scale, zeros)?;
            return Some(node::div(settle(&top, x, a, scale, zeros)?, bottom));
        }
    }
    let mut known = true;
    let inner = n.map(&mut |c| {
        settle(c, x, a, scale, zeros).unwrap_or_else(|| {
            known = false;
            c.clone()
        })
    });
    if !known {
        return None;
    }
    // Et produkt eller en potens er null bare når en av delene er det.
    if matches!(inner, Node::Mul(_) | Node::Pow(..)) {
        return Some(inner);
    }
    let there = inner.subs(x, a);
    // En pol i en del (`ln(u)` der `u` nå er null, `1/u + x`) er ikke et nullpunkt.
    if there == Node::Undefined {
        return Some(inner);
    }
    let there = match simplify(&there) {
        Ok(v) => v,
        Err(CasError::Undefined) => return Some(inner),
        Err(_) => return None,
    };
    if there.is_zero() || there.any(&|c| *c == Node::Const(Cn::Inf)) {
        if there.is_zero() && inner == *n {
            zeros.push(0.0);
        }
        return Some(inner);
    }
    let Some(value) = numeric::value(&there) else {
        // `ln(u)` der `u` nå er null, har ingen verdi. Et tall som bare er for upresist, kan være
        // null, og avgjøres ikke.
        let raw = numeric::raw_value(&there);
        return raw.is_none_or(|v| !v.is_finite()).then_some(inner);
    };
    // Avstanden til nullpunktet, lest av den deriverte. En del uten derivert (`abs(u)` der `u` er
    // null) er kommet hit bare når den ikke selv er null.
    let value_at_point = |g: &Node| -> Option<f64> {
        numeric::value(&simplify(&g.subs(x, a)).ok()?).filter(|v| v.is_finite())
    };
    // Mot størrelsen på leddene: `10⁸x³ − 3·10⁸x + 200000001` er ikke null før de nuller ut hverandre.
    let size = match &inner {
        Node::Add(terms) => {
            terms.iter().filter_map(value_at_point).fold(0.0, |m, v| v.abs().max(m))
        }
        _ => 1.0,
    };
    if value.abs() >= 1e-4 * size {
        return Some(inner);
    }
    let first = simplify(&differentiate(&inner, x).ok()?).ok()?;
    let slope = value_at_point(&first)?;
    if value.abs() <= 1e-9 * scale * slope.abs() {
        zeros.push(value / slope);
        return Some(node::sub(inner, there));
    }
    let bend = value_at_point(&simplify(&differentiate(&first, x).ok()?).ok()?)?;
    // Et dobbelt nullpunkt (eller to tett i tett) ser slik ut; det avgjøres ikke her.
    let double =
        slope.abs() <= 1e-5 * scale * bend.abs() && value.abs() <= 1e-10 * scale * bend.abs();
    // Verdi, derivert og andrederivert nær null: et nullpunkt av høyere orden.
    let flat =
        value.abs() <= 1e-12 * size && slope.abs() <= 1e-8 * size && bend.abs() <= 1e-4 * size;
    (!double && !flat).then_some(inner)
}

/// `sqrt(P) + R` skrevet med konjugatsetningen som `(P − R²)/(sqrt(P) − R)`, når ett ledd er en
/// kvadratrot som avhenger av `x` (`sqrt(x² + x) − x`, L2-C-9), også som faktor
/// (`x·(sqrt(x² + 1) − x)`).
fn conjugate(f: &Node, x: &str) -> Option<Node> {
    if let Node::Mul(factors) = f {
        let (at, sum) =
            factors.iter().enumerate().find_map(|(i, g)| Some((i, conjugate(g, x)?)))?;
        let mut factors = factors.clone();
        factors[at] = sum;
        return Some(node::mul(factors));
    }
    let Node::Add(terms) = f else { return None };
    let is_root = |n: &Node| {
        matches!(n, Node::Pow(_, e) if e.as_num().is_some_and(|r| *r == num_rational::BigRational::new(1.into(), 2.into())))
            && n.depends_on(x)
    };
    let mut roots = terms.iter().filter(|t| is_root(t));
    let (Some(root), None) = (roots.next(), roots.next()) else { return None };
    let Node::Pow(p, _) = root else { return None };
    let rest = node::add(terms.iter().filter(|t| *t != root).cloned().collect());
    let top = simplify(&node::sub((**p).clone(), node::pow(rest.clone(), node::n(2)))).ok()?;
    Some(node::div(top, node::sub(root.clone(), rest)))
}

/// Grensen av `f` når `x → ±∞`, regnet som grensen av `f(±1/t²)` når `t → 0`: begge sider av 0
/// svarer til den samme siden av ∞, så den tosidige grensen (med L'Hôpital) kan brukes. Bare
/// eksakte svar.
fn through_reciprocal(f: &Node, x: &str, positive: bool) -> Option<Node> {
    let t = "\u{3}t";
    let sign = node::n(if positive { 1 } else { -1 });
    let at = node::mul(vec![sign, node::pow(node::sym(t), node::n(-2))]);
    let g = simplify(&f.subs(x, &at)).ok()?;
    match limit(&g, t, &node::n(0)) {
        Ok((v, true)) if is_real(&v) && !v.any(&|n| matches!(n, Node::Sym(s) if s == t)) => Some(v),
        _ => None,
    }
}

/// Grenseverdien av `f` når `x → a`. Det andre resultatet er usant for numeriske anslag.
pub(crate) fn limit(f: &Node, x: &str, a: &Node) -> Result<(Node, bool)> {
    let f = simplify(f)?;
    if !f.depends_on(x) {
        return Ok((f, true));
    }
    if is_infinite(a) {
        let positive = node::split_coeff(a).0.is_positive();
        let mut conditions = Vec::new();
        // Funksjoner uten uttrykkbar definisjonsmengde får ingen betingelser her.
        let _ = constraint::domain(&f, &mut conditions);
        match defined_towards(&conditions, x, positive) {
            Some(false) => return nowhere(),
            Some(true) => {
                if let Some(v) = rational_at_infinity(&f, x, positive)? {
                    return Ok((v, true));
                }
                if let Some(v) = at_infinity(&f, x, positive) {
                    return Ok((simplify(&v)?, true));
                }
                if let Some(v) = growth::limit(&f, x, positive) {
                    return Ok((simplify(&v)?, true));
                }
                // Brøken delt opp i ledd, så skviseregelen ser hvert av dem: `(x + sin(x))/x` er
                // `1 + sin(x)/x` (#9).
                if f.any(&|n| bounded(n) && n.depends_on(x))
                    && let Ok(g) = simplify::expand(&f)
                    && g != f
                    && let Some(v) = at_infinity(&g, x, positive)
                {
                    return Ok((simplify(&v)?, true));
                }
            }
            // Uavklart definisjonsmengde: bare stikkprøvene får svare.
            None => {}
        }
        // `u^v` krever `u > 0`, som ofte ikke kan avgjøres over; grensen gjennom `ln` holder likevel
        // når den finnes, siden `u → 1`.
        if let Some(v) = through_logarithm(&f, x, a, None)? {
            return Ok((v, true));
        }
        // Stikkprøvene trenger tall: med ukjente tall igjen avhenger svaret av dem (E65).
        let mut names: Vec<String> = f.symbols().into_iter().filter(|s| s != x).collect();
        if !names.is_empty() {
            names.sort();
            return unsupported(msg!("cas.limitParameter", names = names.join(", ")));
        }
        // `x = 1/t` med `t → 0` fra riktig side: L'Hôpital og forenkling der gir ofte eksakt svar
        // (`n sin(π/n)` → π, `sqrt(x² + x) − x` → 1/2; L2-C-9, E33).
        if let Some(v) = through_reciprocal(&f, x, positive) {
            return Ok((v, true));
        }
        if let Some(g) = conjugate(&f, x)
            && let Ok((v, true)) = limit(&g, x, a)
        {
            return Ok((v, true));
        }
        let towards = |u: &Node| sign_towards(u, x, positive).filter(|s| *s != 0);
        if let Some(v) = exact_without_abs(without_abs(&f, x, &towards), |g| limit(g, x, a))? {
            return Ok((v, true));
        }
        return numeric_limit(&f, x, a).map(|v| (v, false));
    }
    let at = numeric::value(a);
    // Funksjoner med sprang kan ikke bare settes inn i.
    let jumps = numeric::has_steps(&f) || f.any(&|n| matches!(n, Node::Func(m, _) if m == "acot"));
    if jumps || zero_to_zero(&f, x, a) {
        if !jumps && let Some(v) = through_logarithm(&f, x, a, None)? {
            return Ok((v, true));
        }
        return numeric_limit(&f, x, a).map(|v| (v, false));
    }
    let direct = f.subs(x, a);
    if direct != Node::Undefined
        && !direct.any(&|n| *n == Node::Const(Cn::Inf))
        && let Some(direct) = value_there(&direct)?
    {
        return Ok((direct, true));
    }
    let quotient = match lhopital(&f, x, a)? {
        Quotient::Value(v) => return Ok((v, true)),
        Quotient::Pole(g) => g,
    };
    if at.is_none() {
        return Err(CasError::NoLimit);
    }
    if !numeric::has_steps(&f)
        && let Some(v) = growth_at(&f, x, a)
    {
        return Ok((simplify(&v)?, true));
    }
    if let (Some(below), Some(over)) =
        (pole_side(&quotient, x, a, false), pole_side(&quotient, x, a, true))
    {
        match (below, over) {
            (Some(l), Some(r)) if l == r => return Ok((l, true)),
            (Some(_), Some(_)) => return Err(CasError::NoLimit),
            (Some(v), None) | (None, Some(v)) => return Ok((v, true)),
            (None, None) => {}
        }
    }
    if let Some(v) = through_logarithm(&f, x, a, None)? {
        return Ok((v, true));
    }
    if let Some(v) = two_sided_without_abs(&f, x, a)? {
        return v.map(|v| (v, true));
    }
    if let (Some(below), Some(over)) =
        (squeezed_side(&f, x, a, false), squeezed_side(&f, x, a, true))
        && below == over
    {
        return Ok((below, true));
    }
    numeric_limit(&f, x, a).map(|v| (v, false))
}

enum Quotient {
    Value(Node),
    /// Uttrykket uten 0/0: telleren er ikke null i punktet, men nevneren kan være det.
    Pole(Node),
}

/// L'Hôpital på brøker av formen 0/0: teller og nevner deriveres til en av dem ikke er null i `a`.
/// Hver gang fjerner én orden av nullpunktet, så `(sin(x) − x + x³/6)/x⁵` trenger fem.
fn lhopital(f: &Node, x: &str, a: &Node) -> Result<Quotient> {
    const ORDERS: usize = 12;
    // Deriverte av sammensatte funksjoner vokser for hver gang; da er rekken for lang til dette.
    const LARGEST: usize = 1500;
    let (rat, gens) = mpoly::rational_form(f, false)?;
    let mut top = rat.n.to_node(&gens);
    let mut bottom = rat.d.to_node(&gens);
    for _ in 0..=ORDERS {
        let p = simplify(&top.subs(x, a));
        let q = simplify(&bottom.subs(x, a));
        let (Ok(p), Ok(q)) = (p, q) else { break };
        if !simplify::is_zero(&q) {
            let value = simplify(&node::div(p, q))?;
            if is_real(&value) {
                return Ok(Quotient::Value(value));
            }
            break;
        }
        if !simplify::is_zero(&p) {
            return Ok(Quotient::Pole(node::div(top, bottom)));
        }
        if top.size() + bottom.size() > LARGEST {
            break;
        }
        top = simplify(&differentiate(&top, x)?)?;
        bottom = simplify(&differentiate(&bottom, x)?)?;
    }
    Ok(Quotient::Pole(f.clone()))
}

/// Den tosidige grensen fra de to ensidige uten absoluttverdiene ([`without_abs`]), når begge er
/// eksakte: like gir verdien, ulike gir [`CasError::NoLimit`] (bevist). `None` ellers.
fn two_sided_without_abs(f: &Node, x: &str, a: &Node) -> Result<Option<Result<Node>>> {
    let side = |above: bool| -> Result<Option<Node>> {
        let sign = |u: &Node| sign_beside(u, x, a, above);
        exact_without_abs(without_abs(f, x, &sign), |g| limit_from(g, x, a, above))
    };
    let (Some(below), Some(over)) = (side(false)?, side(true)?) else { return Ok(None) };
    Ok(Some(if below == over { Ok(below) } else { Err(CasError::NoLimit) }))
}
