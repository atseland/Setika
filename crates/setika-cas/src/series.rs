//! Summer og produkter over hele tall.
//!
//! Summer av polynomer og geometriske rekker får lukkede former (også med bokstaver som grenser;
//! da forutsettes hele tall med øvre grense minst én under nedre). Ellers regnes leddene ett for
//! ett: eksakt når det gir brøktall eller få ledd, ellers som desimaltall.

use num_bigint::BigInt;
use num_rational::BigRational;
use num_traits::{One, Signed, ToPrimitive};
use setika_expr::{BindVar, Constant, EmptyEnv, Expr, RelOp, eval_f64, msg};

use crate::calculus;
use crate::condition::{self, Assumptions};
use crate::constraint::{self, Constraint};
use crate::convert;
use crate::decimal;
use crate::error::{CasError, Result, invalid, unsupported};
use crate::node::{self, Cn, Node};
use crate::numeric;
use crate::placeholder;
use crate::sign;
use crate::simplify::{self, simplify};
use crate::solve;
use crate::upoly::UPoly;

/// Flest ledd som regnes eksakt når svaret ikke blir et brøktall.
const SYMBOLIC_TERMS: i64 = 100;
/// Flest ledd som regnes eksakt når alle er brøktall, og i et produkt.
const EXACT_TERMS: i64 = 1_000;
/// Flest ledd i en numerisk sum.
const NUMERIC_TERMS: i64 = 100_000;
/// Høyeste grad av polynomet i en sum med lukket form.
const MAX_DEGREE: usize = 30;
const DIGITS: u8 = 12;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Kind {
    Sum,
    Product,
}

/// Summen av `term` når `index` går fra `from` til og med `to`.
pub fn sum(term: &Expr, index: &Expr, from: &Expr, to: &Expr) -> Result<Expr> {
    crate::budget::run(&[term, from, to], || run(Kind::Sum, term, index, from, to))
}

/// Produktet av `term` når `index` går fra `from` til og med `to`.
pub fn product(term: &Expr, index: &Expr, from: &Expr, to: &Expr) -> Result<Expr> {
    crate::budget::run(&[term, from, to], || run(Kind::Product, term, index, from, to))
}

/// Løpevariabelen og leddet. `e` og `i` leses som konstanter av parseren, men er her navn.
pub(crate) fn index_of(term: &Expr, index: &Expr) -> Result<(String, Expr)> {
    match index {
        Expr::Symbol(s) => Ok((s.clone(), term.clone())),
        Expr::Constant(c @ (Constant::E | Constant::I)) => {
            let name = if *c == Constant::E { "e" } else { "i" };
            let symbol = Expr::symbol(name);
            let body =
                convert::replace(term, &|x| matches!(x, Expr::Constant(k) if k == c), &symbol);
            Ok((name.to_owned(), body))
        }
        _ => invalid(msg!("cas.seriesVariable")),
    }
}

/// `Sum(6n − 5; n, 1, n)`: en grense med samme navn som løpevariabelen er den ytre variabelen, slik
/// Giac og SymPy leser det. Løpevariabelen får et nytt navn i leddet (KR12; før ga det en feilkode).
fn free_bounds(var: String, body: Expr, from: &Expr, to: &Expr) -> (String, Expr) {
    if !from.mentions(&var) && !to.mentions(&var) {
        return (var, body);
    }
    let mut fresh = format!("{var}_0");
    while body.mentions(&fresh) || from.mentions(&fresh) || to.mentions(&fresh) {
        fresh.push('0');
    }
    let renamed = convert::replace(
        &body,
        &|x| matches!(x, Expr::Symbol(s) if *s == var),
        &Expr::symbol(fresh.clone()),
    );
    (fresh, renamed)
}

enum Bound {
    Whole(i64),
    Symbolic(Node),
    Infinite,
}

fn bound(e: &Expr) -> Result<Bound> {
    let n = simplify(&convert::from_expr(e)?)?;
    if n == node::inf() {
        return Ok(Bound::Infinite);
    }
    if n.has_symbols() {
        return Ok(Bound::Symbolic(n));
    }
    match n.as_num().filter(|r| r.is_integer()).and_then(|r| r.numer().to_i64()) {
        Some(k) if k.unsigned_abs() <= 1_000_000_000_000 => Ok(Bound::Whole(k)),
        _ if n.as_num().is_some_and(BigRational::is_integer) => {
            invalid(msg!("cas.seriesBoundsSize"))
        }
        _ => invalid(msg!("cas.seriesBoundsInteger")),
    }
}

fn run(kind: Kind, term: &Expr, index: &Expr, from: &Expr, to: &Expr) -> Result<Expr> {
    let (var, body) = index_of(term, index)?;
    let (var, body) = free_bounds(var, body, from, to);
    if matches!(
        body,
        Expr::Equation { .. } | Expr::Relation { .. } | Expr::List(_) | Expr::Assign { .. }
    ) || solve::has_unreal_constant(&body)
    {
        return invalid(msg!("cas.seriesTerm"));
    }
    let (from, to) = (bound(from)?, bound(to)?);
    if let (Bound::Whole(a), Bound::Whole(b)) = (&from, &to) {
        let (a, b) = (*a, *b);
        if b < a {
            return Ok(Expr::int(if kind == Kind::Sum { 0 } else { 1 }));
        }
        let count = b - a + 1;
        if kind == Kind::Sum
            && let Some(closed) = closed(&body, &var, &node::n(a), &node::n(b), Some(a))?
        {
            // Få ledd skrevet ut gjelder for alle verdier, uten betingelsen `r ≠ 1`.
            let conditional = matches!(&closed, Expr::Call { name, .. } if name == condition::WHEN);
            if !conditional || count > SYMBOLIC_TERMS {
                return Ok(closed);
            }
        }
        return term_by_term(kind, &body, &var, a, count);
    }
    if kind == Kind::Product {
        if let (Bound::Whole(a), Bound::Symbolic(b)) = (&from, &to)
            && let Some(v) = symbolic_product(&body, &var, *a, b)?
        {
            return convert::to_expr(&v);
        }
        return unsupported(msg!("cas.productIntegers"));
    }
    let (lower, a) = match from {
        Bound::Whole(a) => (node::n(a), Some(a)),
        Bound::Symbolic(n) => (n, None),
        Bound::Infinite => return unsupported(msg!("cas.lowerInfinite")),
    };
    let upper = match to {
        Bound::Whole(b) => node::n(b),
        Bound::Symbolic(n) => n,
        Bound::Infinite => node::inf(),
    };
    if let Some(v) = closed(&body, &var, &lower, &upper, a)? {
        return Ok(v);
    }
    if let Some(v) = known(&body, &var, &lower, &upper, a)? {
        return Ok(v);
    }
    if let Some(v) = rational(&body, &var, &upper, a)? {
        return Ok(v);
    }
    unsupported(msg!("cas.noClosedForm"))
}

/// `∏ c·(k + s)^m` fra `k = from` til `k = to`: `c^antall·((to + s)!/(from + s − 1)!)^m`.
/// `None` når leddet har andre faktorer, eller når en faktor kan bli null.
fn symbolic_product(body: &Expr, var: &str, from: i64, to: &Node) -> Result<Option<Node>> {
    // `(k² - 1)/(k - 1)` er ikke `k + 1` når `k` starter i 1.
    if denominator_vanishes(body, var, from) {
        return Err(CasError::Undefined);
    }
    let body = simplify(&convert::from_expr(body)?)?;
    let count = node::add(vec![to.clone(), node::n(1 - from)]);
    let factors = if let Node::Mul(f) = body { f } else { vec![body] };
    let mut out = Vec::new();
    for factor in factors {
        if !factor.symbols().contains(var) {
            out.push(node::pow(factor, count.clone()));
            continue;
        }
        let (base, power) = match &factor {
            Node::Pow(b, m) => match m.as_num().filter(|m| m.is_integer()) {
                Some(_) => ((**b).clone(), (**m).clone()),
                None => return Ok(None),
            },
            other => (other.clone(), node::n(1)),
        };
        let shift = simplify::expand(&node::sub(base, node::sym(var)))?;
        let shift = shift.as_num().filter(|s| s.is_integer()).and_then(|s| s.numer().to_i64());
        let Some(shift) = shift.filter(|s| from.saturating_add(*s) >= 1) else { return Ok(None) };
        let factorial = |of: Node| node::func("factorial", vec![of]);
        let last = factorial(node::add(vec![to.clone(), node::n(shift)]));
        out.push(node::pow(node::div(last, factorial(node::n(from + shift - 1))), power));
    }
    // `∏ (k + 1)/k` er `(n + 1)!/n! = n + 1`.
    Ok(Some(simplify(&node::mul(out))?))
}

/// Rasjonale ledd: `Σ 1/n²` er `π²/6`, og `Σ 1/(n(n + 1))` teleskoperer. Se [`crate::rational_series`].
fn rational(body: &Expr, var: &str, upper: &Node, from: Option<i64>) -> Result<Option<Expr>> {
    let Some(from) = from else { return Ok(None) };
    let Ok(node) = convert::from_expr(body) else { return Ok(None) };
    // Nullpunktene i nevneren kontrolleres mot nedre grense i `rational_series`, men en faktor som
    // forkortes bort i `simplify` (`(n - 1)/(n^3 - n^2)`) gjør leddet udefinert der den er null.
    if denominator_vanishes(body, var, from) {
        return Err(CasError::Undefined);
    }
    let node = simplify(&node)?;
    let value = if *upper == node::inf() {
        crate::rational_series::infinite(&node, var, from)?
    } else {
        crate::rational_series::finite_symbolic(&node, var, from, upper)?
    };
    value.map(|v| convert::to_expr(&v)).transpose()
}

/// Er en nevner slik den er skrevet null for et heltall `≥ from`? Bare polynomer i `var` sjekkes.
fn denominator_vanishes(body: &Expr, var: &str, from: i64) -> bool {
    fn collect<'a>(e: &'a Expr, out: &mut Vec<&'a Expr>) {
        use setika_expr::BinaryOp::{Add, Div, Mul, Sub};
        match e {
            Expr::Binary { op: Div, lhs, rhs } => {
                out.push(rhs);
                collect(lhs, out);
                collect(rhs, out);
            }
            Expr::Binary { op: Add | Sub | Mul, lhs, rhs } => {
                collect(lhs, out);
                collect(rhs, out);
            }
            Expr::Unary { expr, .. } => collect(expr, out),
            _ => {}
        }
    }
    let mut denominators = Vec::new();
    collect(body, &mut denominators);
    let x = node::sym(var);
    denominators.into_iter().any(|d| {
        let Ok(node) = convert::from_expr(d).and_then(|n| simplify::expand(&n)) else {
            return false;
        };
        let Some(poly) = UPoly::of(&node, &x) else { return false };
        let (_, factors) = poly.factor();
        factors.iter().any(|(f, _)| {
            f.degree() == 1 && {
                let root = -f.coeff(0) / f.coeff(1);
                root.is_integer() && root >= BigRational::from_integer(from.into())
            }
        })
    })
}

/// En faktor `c·qᵏ`, som `(q, c)`: `b^(αk + β)`, eller en heltallspotens av en slik (`1/xᵏ` er
/// `(xᵏ)⁻¹`), også av et produkt av dem. `None` når faktoren ikke har den formen.
fn geometric_factor(factor: &Node, var: &str) -> Option<(Node, Node)> {
    if !factor.depends_on(var) {
        return Some((node::n(1), factor.clone()));
    }
    if let Node::Mul(factors) = factor {
        let parts = factors.iter().map(|f| geometric_factor(f, var)).collect::<Option<Vec<_>>>()?;
        let (ratios, constants) = parts.into_iter().unzip();
        return Some((node::mul(ratios), node::mul(constants)));
    }
    let Node::Pow(b, x) = factor else { return None };
    if b.depends_on(var) {
        let whole = x.as_num().filter(|r| r.is_integer())?;
        let (q, c) = geometric_factor(b, var)?;
        let raised = |n| node::pow(n, node::num(whole.clone()));
        return Some((raised(q), raised(c)));
    }
    // Ikke-heltallig `α` eller `β` krever positiv `b`.
    let positive = sign::positive(b, &Assumptions::default());
    let integral = |n: &Node| n.as_num().is_some_and(BigRational::is_integer);
    let alpha = simplify(&calculus::differentiate(x, var).ok()?).ok()?;
    let beta = simplify(&x.subs(var, &node::n(0))).ok()?;
    if alpha.depends_on(var) || !(positive || integral(&alpha) && integral(&beta)) {
        return None;
    }
    let power = |n| node::pow((**b).clone(), n);
    Some((power(alpha), power(beta)))
}

/// De kjente potensrekkene `Σ c·zⁿ/n` (fra `n ≥ 1`) og `Σ c·zⁿ/n!` (fra `n ≥ 0`), og delsummer
/// av logaritmer som teleskoperer. `lower` er `Some` bare når nedre grense er et helt tall.
fn known(
    body: &Expr,
    var: &str,
    lower: &Node,
    upper: &Node,
    from: Option<i64>,
) -> Result<Option<Expr>> {
    let Ok(node) = convert::from_expr(body) else { return Ok(None) };
    let node = simplify(&node)?;
    if *upper != node::inf() {
        return telescoping_ln(&node, var, lower, upper, from);
    }
    let Some(from) = from.filter(|a| (0..=SYMBOLIC_TERMS).contains(a)) else { return Ok(None) };
    let factors = match &node {
        Node::Mul(f) => f.clone(),
        other => vec![other.clone()],
    };
    let (mut coefficient, mut ratio) = (Vec::new(), Vec::new());
    let (mut inverse, mut factorial) = (false, false);
    for f in factors {
        if !f.depends_on(var) {
            coefficient.push(f);
            continue;
        }
        let is_var = |n: &Node| matches!(n, Node::Sym(s) if s == var);
        let minus_one = |x: &Node| x.as_num().is_some_and(|r| *r == -BigRational::one());
        match &f {
            Node::Pow(b, x) if is_var(b) && minus_one(x) => inverse = true,
            Node::Pow(b, x)
                if minus_one(x)
                    && matches!(&**b, Node::Func(name, a) if name == "factorial" && a.len() == 1 && is_var(&a[0])) =>
            {
                factorial = true;
            }
            f => {
                let Some((q, c)) = geometric_factor(f, var) else { return Ok(None) };
                ratio.push(q);
                coefficient.push(c);
            }
        }
    }
    if inverse == factorial {
        return Ok(None);
    }
    let c = node::mul(coefficient);
    let z = simplify(&node::mul(ratio))?;
    let none = Assumptions::default();
    let mut conditions = Vec::new();
    let head =
        |term: &dyn Fn(i64) -> Node, stop: i64| node::add((0..stop).map(term).collect::<Vec<_>>());
    let value = if factorial {
        // Σ zⁿ/n! = e^z for alle z.
        let missing = head(
            &|n| node::div(node::pow(z.clone(), node::n(n)), node::n((1..=n).product::<i64>())),
            from,
        );
        node::sub(node::pow(node::e(), z), missing)
    } else {
        if from < 1 {
            return Ok(None);
        }
        let diverges = if z.has_symbols() {
            sign::nonneg(&node::sub(node::func1("abs", z.clone()), node::n(1)), &none)
        } else {
            numeric::value(&z).is_none_or(|v| v >= 1.0 - 1e-12 || v < -1.0 - 1e-12)
        };
        if diverges {
            return unsupported(msg!("cas.seriesDiverges"));
        }
        if z.has_symbols() {
            let size = node::func1("abs", z.clone());
            conditions.push(Expr::relation(RelOp::Lt, convert::to_expr(&size)?, Expr::int(1)));
        }
        let missing = head(
            &|n| {
                if n == 0 {
                    node::n(0)
                } else {
                    node::div(node::pow(z.clone(), node::n(n)), node::n(n))
                }
            },
            from,
        );
        // Σ_{n≥1} zⁿ/n = −ln(1 − z).
        let whole = if z.has_symbols() {
            node::neg(node::ln(node::sub(node::n(1), z)))
        } else {
            node::ln(node::pow(node::sub(node::n(1), z), node::n(-1)))
        };
        node::sub(whole, missing)
    };
    let value = simplify(&node::mul(vec![c, value]))?;
    if value == Node::Undefined {
        return Ok(None);
    }
    let shown = convert::to_expr(&value)?;
    if conditions.is_empty() {
        return Ok(Some(shown));
    }
    conditions.insert(0, shown);
    Ok(Some(Expr::call(condition::WHEN, conditions)))
}

/// `Σ_{k=a}^{b} c·ln R(k)` når `R(k) = u(k+1)/u(k)` for et produkt `u` av potenser av `k + s`
/// med heltallig `s`: summen er `c·(ln u(b+1) − ln u(a))`.
fn telescoping_ln(
    term: &Node,
    var: &str,
    lower: &Node,
    upper: &Node,
    from: Option<i64>,
) -> Result<Option<Expr>> {
    let Some(from) = from else { return Ok(None) };
    let (c, arg) = match term {
        Node::Func(name, a) if name == "ln" && a.len() == 1 => (node::n(1), a[0].clone()),
        Node::Mul(f) => {
            let logs: Vec<&Node> = f
                .iter()
                .filter(|x| matches!(x, Node::Func(name, a) if name == "ln" && a.len() == 1))
                .collect();
            let [Node::Func(_, a)] = logs.as_slice() else { return Ok(None) };
            let rest: Vec<Node> =
                f.iter().filter(|x| !matches!(x, Node::Func(n, _) if n == "ln")).cloned().collect();
            (node::mul(rest), a[0].clone())
        }
        _ => return Ok(None),
    };
    if c.depends_on(var) || arg.any(&|x| matches!(x, Node::Func(n, _) if n == "ln")) {
        return Ok(None);
    }
    let x = node::sym(var);
    let Some((top, bottom)) = UPoly::fraction_of(&arg, &x)? else { return Ok(None) };
    // Eksponent per heltallig forskyvning `s` i faktoren `k + s`.
    let mut exponents = std::collections::BTreeMap::<i64, i64>::new();
    let mut constant = BigRational::one();
    for (poly, sign) in [(&top, 1i64), (&bottom, -1)] {
        let (k, factors) = poly.factor();
        constant *= if sign > 0 { k } else { k.recip() };
        for (f, m) in factors {
            if f.degree() != 1 {
                return Ok(None);
            }
            let (alpha, beta) = (f.coeff(1), f.coeff(0));
            let shift = beta / &alpha;
            let Some(s) = shift.is_integer().then(|| shift.numer().to_i64()).flatten() else {
                return Ok(None);
            };
            if s.abs() > 50 {
                return Ok(None);
            }
            let power = i64::from(m) * sign;
            for _ in 0..m {
                constant *= if sign > 0 { alpha.clone() } else { alpha.recip() };
            }
            *exponents.entry(s).or_insert(0) += power;
        }
    }
    exponents.retain(|_, e| *e != 0);
    if !constant.is_one() || exponents.is_empty() || exponents.values().sum::<i64>() != 0 {
        return Ok(None);
    }
    // Alle faktorene må være positive for k ≥ a, så ln av produktet er summen av ln.
    let (min, max) =
        (*exponents.keys().next().unwrap_or(&0), *exponents.keys().last().unwrap_or(&0));
    if from + min < 1 {
        return Ok(None);
    }
    // u(k) = Π (k + s)^f_s med f_s = −Σ_{t ≤ s} e_t.
    let mut running = 0i64;
    let mut at_top = Vec::new();
    let mut at_low = Vec::new();
    for s in min..=max {
        running -= exponents.get(&s).copied().unwrap_or(0);
        if running == 0 {
            continue;
        }
        let f = node::n(running);
        let top_arg = node::add(vec![upper.clone(), node::n(1 + s)]);
        at_top.push(node::mul(vec![f.clone(), node::ln(top_arg)]));
        at_low.push(node::mul(vec![f, node::ln(node::n(from + s))]));
    }
    let _ = lower;
    let total = node::mul(vec![c, node::sub(node::add(at_top), node::add(at_low))]);
    let value = simplify(&total)?;
    if value == Node::Undefined {
        return Ok(None);
    }
    Ok(Some(convert::to_expr(&value)?))
}

/// Leddet `c·kᵈ` eller `c·rᵏ`.
enum Term {
    Power(Node, usize),
    Geometric(Node, Node),
    /// `c·kᵈ·rᵏ` med `d > 0` (aritmetisk-geometrisk).
    Mixed(Node, usize, Node),
}

fn classify(term: &Node, var: &str) -> Option<Term> {
    let factors = match term {
        Node::Mul(f) => f.clone(),
        other => vec![other.clone()],
    };
    let mut coefficient = Vec::new();
    let mut ratio = Vec::new();
    let mut degree = 0usize;
    for f in factors {
        if !f.depends_on(var) {
            coefficient.push(f);
            continue;
        }
        match &f {
            Node::Sym(_) => degree += 1,
            Node::Pow(b, x) if matches!(&**b, Node::Sym(s) if s == var) => {
                degree += x.as_num().filter(|r| r.is_integer())?.numer().to_usize()?;
            }
            f => {
                let (q, c) = geometric_factor(f, var)?;
                ratio.push(q);
                coefficient.push(c);
            }
        }
    }
    let coefficient = node::mul(coefficient);
    if ratio.is_empty() {
        return (degree <= MAX_DEGREE).then_some(Term::Power(coefficient, degree));
    }
    let ratio = node::mul(ratio);
    Some(if degree == 0 {
        Term::Geometric(coefficient, ratio)
    } else {
        Term::Mixed(coefficient, degree, ratio)
    })
}

/// `Σ_{n=0}^{∞} nᵈ·rⁿ` som funksjon av `r`: `1/(1 − r)` for `d = 0`, og `r·g'` for neste grad.
fn arithmetic_geometric(degree: usize, r: &Node) -> Result<Node> {
    let rho = placeholder::RATIO;
    let mut g = node::div(node::n(1), node::sub(node::n(1), node::sym(rho)));
    for _ in 0..degree {
        let d = calculus::differentiate(&g, rho)?;
        g = simplify(&node::mul(vec![node::sym(rho), d]))?;
    }
    simplify(&g.subs(rho, r))
}

/// `G_d(m) = Σ_{n=0}^{m} nᵈ·rⁿ` for `r ≠ 1`, med `rᵐ` som symbolet `power`: `(1 − r·T)/(1 − r)`
/// for `d = 0`, og `r·dG/dr` for neste grad, der `dT/dr = m·T/r`. Med `T` som eget symbol slås
/// `r^(m+1)` og `r^(m+2)` sammen, og svaret blir `2 − (N + 2)·(1/2)^N`, ikke en rekke potenser.
/// Med `m = −1` er summen tom og formelen `0`.
fn finite_arithmetic_geometric(degree: usize, r: &Node, m: &Node, power: &str) -> Result<Node> {
    let (rho, t) = (node::sym(placeholder::RATIO), node::sym(power));
    let past = node::mul(vec![rho.clone(), t.clone()]);
    let mut g = node::div(node::sub(node::n(1), past), node::sub(node::n(1), rho.clone()));
    for _ in 0..degree {
        let along = calculus::differentiate(&g, placeholder::RATIO)?;
        let through = calculus::differentiate(&g, power)?;
        g = simplify(&node::add(vec![
            node::mul(vec![rho.clone(), along]),
            node::mul(vec![m.clone(), t.clone(), through]),
        ]))?;
    }
    simplify(&g.subs(placeholder::RATIO, r))
}

/// `F_d(n) = 1^d + … + n^d` for `d = 0..=degree`, som polynomer i `n`.
fn power_sums(degree: usize) -> Vec<UPoly> {
    let mut out: Vec<UPoly> = Vec::new();
    for d in 0..=degree {
        // (n + 1)^(d+1) - 1 = Σ_{j ≤ d} C(d+1, j) F_j(n)
        let step = UPoly::from_ints(&[1, 1]);
        let mut total = UPoly::from_ints(&[1]);
        for _ in 0..=d {
            total = total.mul(&step);
        }
        total = total.sub(&UPoly::from_ints(&[1]));
        let mut binomial = BigInt::one();
        for (j, lower) in out.iter().enumerate() {
            total = total.sub(&lower.scale(&BigRational::from_integer(binomial.clone())));
            binomial = binomial * BigInt::from(d + 1 - j) / BigInt::from(j + 1);
        }
        out.push(total.scale(&BigRational::new(BigInt::one(), BigInt::from(d + 1))));
    }
    out
}

/// Lukket form av `Σ_{k=a}^{b} body`, når leddet er et polynom pluss geometriske ledd.
fn closed(body: &Expr, var: &str, a: &Node, b: &Node, lower: Option<i64>) -> Result<Option<Expr>> {
    let Ok(node) = convert::from_expr(body) else { return Ok(None) };
    // Hull i definisjonsmengden (`(k² - 1)/(k - 1)`) ville forsvunnet i forenklingen.
    let mut constraints = Vec::new();
    constraint::as_written(body, var, &mut constraints);
    let none = Assumptions::default();
    // Nevneren `xᵏ` er null bare når kvotienten ikke har noen verdi, og da gjelder formelen ikke.
    let geometric_denominator =
        |c: &Constraint| matches!(c, Constraint::NonZero(g) if geometric_factor(g, var).is_some());
    let defined = constraints.iter().all(|c| c.proven(&none) || geometric_denominator(c));
    if !defined {
        return Ok(None);
    }
    let spread = simplify::expand(&simplify(&node)?)?;
    let terms = match &spread {
        Node::Add(t) => t.clone(),
        other => vec![other.clone()],
    };
    let mut powers = Vec::new();
    let mut geometric: Vec<(Node, Node)> = Vec::new();
    let mut mixed: Vec<(Node, usize, Node)> = Vec::new();
    for t in &terms {
        if t.any(&|x| matches!(x, Node::Const(Cn::I | Cn::Inf))) {
            return Ok(None);
        }
        match classify(t, var) {
            Some(Term::Power(c, d)) => powers.push((c, d)),
            Some(Term::Geometric(c, r)) => {
                let r = simplify(&r)?;
                if simplify::is_zero(&node::sub(r.clone(), node::n(1))) {
                    powers.push((c, 0));
                } else if let Some(g) = geometric.iter_mut().find(|(_, q)| *q == r) {
                    g.0 = node::add(vec![g.0.clone(), c]);
                } else {
                    geometric.push((c, r));
                }
            }
            Some(Term::Mixed(c, d, r)) => mixed.push((c, d, simplify(&r)?)),
            None => return Ok(None),
        }
    }
    let infinite = *b == node::inf();
    // `Σ k·rᵏ` mot uendelig har lukket form med kjent startverdi; en endelig sum har det alltid
    // (E63 (4)).
    if !mixed.is_empty() && infinite && lower.is_none_or(|k| !(0..=SYMBOLIC_TERMS).contains(&k)) {
        return Ok(None);
    }
    let mut total = Vec::new();
    let mut conditions = Vec::new();
    if !powers.is_empty() {
        if infinite {
            if powers.iter().all(|(c, _)| simplify::is_zero(c)) {
                return Ok(Some(Expr::int(0)));
            }
            return unsupported(msg!("cas.seriesDiverges"));
        }
        let degree = powers.iter().map(|(_, d)| *d).max().unwrap_or(0);
        let sums = power_sums(degree);
        let before = node::sub(a.clone(), node::n(1));
        for (c, d) in &powers {
            // 0^0 = 1, så konstante ledd telles som ellers.
            let range = node::sub(sums[*d].to_node(b), sums[*d].to_node(&before));
            total.push(node::mul(vec![c.clone(), range]));
        }
    }
    let converges = |r: &Node, conditions: &mut Vec<Expr>| -> Result<()> {
        let small = !r.has_symbols() && numeric::value(r).is_some_and(|v| v.abs() < 1.0 - 1e-12);
        if r.has_symbols() {
            let size = node::func1("abs", r.clone());
            if sign::nonneg(&node::sub(size.clone(), node::n(1)), &none) {
                return unsupported(msg!("cas.geometricDiverges"));
            }
            conditions.push(Expr::relation(RelOp::Lt, convert::to_expr(&size)?, Expr::int(1)));
            // `r^k` med negativ k krever `r ≠ 0`.
            if lower.is_none_or(|k| k < 0) && !sign::nonzero(r, &none) {
                conditions.push(Expr::relation(RelOp::Ne, convert::to_expr(r)?, Expr::int(0)));
            }
        } else if !small {
            return unsupported(msg!("cas.geometricQuotient"));
        }
        Ok(())
    };
    for (c, d, r) in mixed.iter().filter(|_| !infinite) {
        // `Σ_{k=a}^{b} kᵈ·rᵏ = G_d(b) − G_d(a − 1)`; `r = 1` er en potenssum og regnes over.
        if r.has_symbols() {
            conditions.push(Expr::relation(RelOp::Ne, convert::to_expr(r)?, Expr::int(1)));
            if lower.is_none_or(|k| k < 0) && !sign::nonzero(r, &none) {
                conditions.push(Expr::relation(RelOp::Ne, convert::to_expr(r)?, Expr::int(0)));
            }
        }
        let before = node::sub(a.clone(), node::n(1));
        let (top, low) = (placeholder::TOP_POWER, placeholder::LOW_POWER);
        let range = node::sub(
            finite_arithmetic_geometric(*d, r, b, top)?,
            finite_arithmetic_geometric(*d, r, &before, low)?,
        );
        let range = simplify::expand(&simplify(&range)?)?;
        let range = range
            .subs(top, &node::pow(r.clone(), b.clone()))
            .subs(low, &node::pow(r.clone(), before));
        total.push(node::mul(vec![c.clone(), range]));
    }
    for (c, d, r) in mixed.iter().filter(|_| infinite) {
        converges(r, &mut conditions)?;
        // Fra `n = 0` minus leddene før startverdien.
        let from = lower.unwrap_or(0);
        let before: Vec<Node> = (0..from)
            .map(|k| {
                node::mul(vec![
                    node::pow(node::n(k), node::n(*d as i64)),
                    node::pow(r.clone(), node::n(k)),
                ])
            })
            .collect();
        let whole = arithmetic_geometric(*d, r)?;
        total.push(node::mul(vec![c.clone(), node::sub(whole, node::add(before))]));
    }
    for (c, r) in &geometric {
        let one_minus = node::sub(node::n(1), r.clone());
        if infinite {
            converges(r, &mut conditions)?;
            total.push(node::div(
                node::mul(vec![c.clone(), node::pow(r.clone(), a.clone())]),
                one_minus,
            ));
            continue;
        }
        if r.has_symbols() {
            conditions.push(Expr::relation(RelOp::Ne, convert::to_expr(r)?, Expr::int(1)));
            if lower.is_none_or(|k| k < 0) && !sign::nonzero(r, &none) {
                conditions.push(Expr::relation(RelOp::Ne, convert::to_expr(r)?, Expr::int(0)));
            }
        }
        let first = node::pow(r.clone(), a.clone());
        let past = node::pow(r.clone(), node::add(vec![b.clone(), node::n(1)]));
        let top = node::mul(vec![c.clone(), node::sub(first, past)]);
        total.push(node::div(top, one_minus));
    }
    let value = simplify(&node::add(total))?;
    if value == Node::Undefined {
        return Ok(None);
    }
    let shown = if geometric.is_empty() && value.has_symbols() {
        crate::factor::factor(&value).or_else(|_| convert::to_expr(&value))?
    } else {
        convert::to_expr(&value)?
    };
    // `aᵏ/aᵏ` er 1 bare når `a ≠ 0`.
    for c in constraints.iter().filter(|c| geometric_denominator(c)) {
        let Some((q, k)) = geometric_factor(c.argument(), var) else { continue };
        let written = convert::to_expr(&node::mul(vec![q, k]))?;
        // `|1/x| < 1` sier alt at `x ≠ 0`.
        let answer =
            Expr::List(std::iter::once(&shown).chain(&conditions).cloned().collect::<Vec<_>>());
        conditions.extend(constraint::lost_conditions(
            &Expr::binary(setika_expr::BinaryOp::Div, Expr::int(1), written),
            &answer,
            None,
        ));
    }
    if conditions.is_empty() {
        return Ok(Some(shown));
    }
    conditions.insert(0, shown);
    Ok(Some(Expr::call(condition::WHEN, conditions)))
}

/// Hele tall under denne er nøyaktige som flyttall (`2^53`).
const WHOLE_FLOATS: f64 = 9_007_199_254_740_992.0;

fn term_by_term(kind: Kind, body: &Expr, var: &str, from: i64, count: i64) -> Result<Expr> {
    let symbolic = body.free_symbols().iter().any(|s| s != var);
    if count <= EXACT_TERMS
        && let Some(v) = exact(kind, body, var, from, count, symbolic)?
    {
        return Ok(v);
    }
    if symbolic {
        return unsupported(msg!("cas.tooManyTerms"));
    }
    if count > NUMERIC_TERMS {
        return Err(CasError::TooLarge);
    }
    let (mut total, mut lost) = (if kind == Kind::Sum { 0.0 } else { 1.0 }, 0.0f64);
    let mut size = 0.0f64;
    let mut whole = true;
    for k in from..from + count {
        if crate::budget::charge(50) {
            return Err(CasError::TooLarge);
        }
        let env = BindVar { name: var, value: k as f64, parent: &EmptyEnv };
        let v = eval_f64(body, &env)?;
        if !v.is_finite() {
            return Err(CasError::Undefined);
        }
        whole &= v.fract() == 0.0;
        match kind {
            Kind::Sum => {
                // Kahan-summering.
                let next = total + (v - lost);
                lost = (next - total) - (v - lost);
                total = next;
                size += v.abs();
            }
            Kind::Product => {
                total *= v;
                if !total.is_finite() || (total != 0.0 && total.abs() < f64::MIN_POSITIVE) {
                    return Err(CasError::TooLarge);
                }
                if total == 0.0 && v != 0.0 {
                    return Err(CasError::TooLarge);
                }
            }
        }
    }
    if kind == Kind::Sum && size * 1e-15 > 1e-10 * total.abs() {
        return unsupported(msg!("cas.unreliableSum"));
    }
    // Flyttall ledd for ledd: sifrene står, men svaret er avrundet. Hele tall er regnet eksakt.
    if !whole || size.max(total.abs()) >= WHOLE_FLOATS {
        crate::budget::mark_rounded();
    }
    decimal::decimal_expr(total, DIGITS)
}

/// Eksakt svar, eller `None` når leddene ikke egner seg (da regnes det numerisk).
fn exact(
    kind: Kind,
    body: &Expr,
    var: &str,
    from: i64,
    count: i64,
    symbolic: bool,
) -> Result<Option<Expr>> {
    let mut constraints = Vec::new();
    constraint::as_written(body, var, &mut constraints);
    let mut terms = Vec::new();
    for k in from..from + count {
        if crate::budget::charge(200) {
            return Err(CasError::TooLarge);
        }
        let number = convert::rational_expr(&BigRational::from_integer(k.into()));
        let term = convert::rename(body, var, &number);
        if solve::has_unreal_constant(&term) {
            return Err(CasError::Undefined);
        }
        let at = solve::Root::exact(node::n(k));
        if !constraints.iter().all(|c| c.holds(var, &at)) {
            return Err(CasError::Undefined);
        }
        let value = simplify(&convert::from_expr(&term)?)?;
        if value == Node::Undefined || solve::is_unreal(&value) {
            return Err(CasError::Undefined);
        }
        if count > SYMBOLIC_TERMS && value.as_num().is_none() {
            return Ok(None);
        }
        terms.push(value);
    }
    let combined = match kind {
        Kind::Sum => node::add(terms),
        Kind::Product => node::mul(terms),
    };
    let value = simplify(&combined)?;
    // Brøker med enorme nevnere sier mindre enn et desimaltall.
    if !symbolic && value.as_num().is_some_and(Huge::is_signed_huge) {
        return Ok(None);
    }
    Ok(Some(convert::to_expr(&value)?))
}

trait Huge {
    fn is_signed_huge(&self) -> bool;
}

impl Huge for BigRational {
    fn is_signed_huge(&self) -> bool {
        !self.is_integer() && self.abs().denom().bits() > 200
    }
}
