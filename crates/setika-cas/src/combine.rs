//! Omskrivinger `Forenkle` og `Utvid` gjør til slutt, utover det kjernen i `simplify` gjør:
//! logaritmer av tall slås sammen (`ln(2) + ln(3)` blir `ln(6)`), og sinus og cosinus av en sum
//! skrives ut (`sin(x + y)`). De ligger her og ikke i `simplify`, så svar andre kommandoer gir
//! (som `Løs`) ikke endrer form.

use num_bigint::BigInt;
use num_rational::BigRational;
use num_traits::{One, Signed, ToPrimitive, Zero};
use setika_expr::{BinaryOp, Expr, Number, UnaryOp};

use crate::error::Result;

/// Største eksponent og antall sifre i tallet inni en sammenslått logaritme.
const MAX_FACTOR: i64 = 30;
const MAX_BITS: u64 = 256;

const LOGS: [&str; 2] = ["ln", "lg"];

/// `ln(a) + ln(b)` til `ln(a b)` og `ln(a) - ln(b)` til `ln(a/b)`, for positive tall `a` og `b`
/// og hele tall foran logaritmene. Bare når minst to logaritmer med samme grunntall står i samme
/// sum; ukjente i argumentet slås ikke sammen, for da vet motoren ikke at de er positive.
pub(crate) fn combine_logs(expr: &Expr) -> Result<Expr> {
    let rebuilt = expr.map_children(|e| combine_logs(e).unwrap_or_else(|_| e.clone()));
    // En sammenslått logaritme lenger inne kan gi noe å forkorte her (`(ln(80) − ln(5))/ln(2)`
    // blir `4 ln(2)/ln(2)`; #82), så det som endret seg, forenkles på nytt.
    let rebuilt = if rebuilt == *expr { rebuilt } else { crate::simplify(&rebuilt)? };
    let mut terms = Vec::new();
    flatten(&rebuilt, true, &mut terms);
    if terms.len() < 2 {
        return Ok(rebuilt);
    }
    let mut out = Vec::new();
    let mut changed = false;
    for base in LOGS {
        let found: Vec<&Term> =
            terms.iter().filter(|t| t.log.as_ref().is_some_and(|l| l.0 == base)).collect();
        if found.len() < 2 {
            continue;
        }
        let Some(product) = product(&found) else { continue };
        out.push((base, product));
        changed = true;
    }
    if !changed {
        return Ok(rebuilt);
    }
    let mut parts: Vec<Expr> = terms
        .iter()
        .filter(|t| !t.log.as_ref().is_some_and(|l| out.iter().any(|(b, _)| *b == l.0)))
        .map(Term::signed)
        .collect();
    for (base, value) in out {
        parts.push(Expr::call(base, vec![Expr::Number(Number::rational(&value))]));
    }
    let sum = parts
        .into_iter()
        .reduce(|a, b| Expr::binary(BinaryOp::Add, a, b))
        .unwrap_or_else(|| Expr::int(0));
    crate::simplify(&sum)
}

/// `lg(p)` med `p` en potens av et tall skrevet som `k·lg(q)`, slik `ln` alltid skrives, men bare
/// når svaret blir kortere: `lg(16)/lg(2)` blir `4` (#82), mens `lg(16)` står som det er.
pub(crate) fn shorter_with_lg_powers(expr: &Expr) -> Result<Expr> {
    fn split(e: &Expr) -> Expr {
        if let Expr::Call { name, args } = e
            && name == "lg"
            && let [Expr::Number(n)] = args.as_slice()
            && let Some(p) = n.to_rational()
            && let Some((q, k)) = crate::arith::perfect_power(&p)
        {
            return Expr::binary(
                BinaryOp::Mul,
                Expr::int(k),
                Expr::call("lg", vec![Expr::Number(Number::rational(&q))]),
            );
        }
        e.map_children(split)
    }
    let split = split(expr);
    if split == *expr {
        return Ok(expr.clone());
    }
    let size = |e: &Expr| crate::convert::from_expr(e).map(|n| n.size());
    let candidate = crate::simplify(&split)?;
    Ok(if size(&candidate)? < size(expr)? { candidate } else { expr.clone() })
}

/// Et ledd i en sum: fortegn og uttrykk, og når det er `k·ln(p)`, grunntallet, `k` og `p`.
struct Term {
    negative: bool,
    expr: Expr,
    log: Option<(&'static str, BigInt, BigRational)>,
}

impl Term {
    fn signed(&self) -> Expr {
        if self.negative { Expr::negate(self.expr.clone()) } else { self.expr.clone() }
    }
}

fn flatten(e: &Expr, positive: bool, out: &mut Vec<Term>) {
    match e {
        Expr::Binary { op: BinaryOp::Add, lhs, rhs } => {
            flatten(lhs, positive, out);
            flatten(rhs, positive, out);
        }
        Expr::Binary { op: BinaryOp::Sub, lhs, rhs } => {
            flatten(lhs, positive, out);
            flatten(rhs, !positive, out);
        }
        Expr::Unary { op: UnaryOp::Neg, expr } => flatten(expr, !positive, out),
        other => out.push(Term { negative: !positive, expr: other.clone(), log: log_term(other) }),
    }
}

/// Grunntallet, hele tallet foran og tallet inni for `ln(p)`, `k*ln(p)` og `ln(p)*k`.
fn log_term(e: &Expr) -> Option<(&'static str, BigInt, BigRational)> {
    let log = |e: &Expr| -> Option<(&'static str, BigRational)> {
        let Expr::Call { name, args } = e else { return None };
        let base = LOGS.into_iter().find(|b| b == name)?;
        let [arg] = args.as_slice() else { return None };
        let value = match crate::simplify(arg).ok()? {
            Expr::Number(n) => n.to_rational()?,
            _ => return None,
        };
        value.is_positive().then_some((base, value))
    };
    if let Some((base, p)) = log(e) {
        return Some((base, BigInt::one(), p));
    }
    let Expr::Binary { op: BinaryOp::Mul, lhs, rhs } = e else { return None };
    let whole = |e: &Expr| match e {
        Expr::Number(Number::Integer(s)) => s.parse::<BigInt>().ok(),
        _ => None,
    };
    match (whole(lhs), log(rhs), log(lhs), whole(rhs)) {
        (Some(k), Some((base, p)), ..) | (_, _, Some((base, p)), Some(k)) => Some((base, k, p)),
        _ => None,
    }
}

/// Tallet inni den sammenslåtte logaritmen: `p₁^±k₁ · p₂^±k₂ ⋯`. `None` når det blir for stort.
fn product(terms: &[&Term]) -> Option<BigRational> {
    let mut total = BigRational::one();
    for t in terms {
        let (_, k, p) = t.log.as_ref()?;
        let k = if t.negative { -k.clone() } else { k.clone() };
        let k = k.to_i64().filter(|k| k.abs() <= MAX_FACTOR)?;
        let power = (0..k.abs()).fold(BigRational::one(), |acc, _| acc * p);
        total *= if k < 0 { power.recip() } else { power };
        if total.is_zero() || total.numer().bits().max(total.denom().bits()) > MAX_BITS {
            return None;
        }
    }
    Some(total)
}

/// `sin(a + b)` til `sin(a) cos(b) + cos(a) sin(b)` og `cos(a + b)` til `cos(a) cos(b) - sin(a)
/// sin(b)`, også med differanse og flere ledd. Tallene i leddene regnes ut til slutt.
pub(crate) fn expand_trig_sums(expr: &Expr) -> Result<Expr> {
    let rebuilt = expr.map_children(|e| expand_trig_sums(e).unwrap_or_else(|_| e.clone()));
    if let Expr::Call { name, args } = &rebuilt
        && let ("sin" | "cos", [arg]) = (name.as_str(), args.as_slice())
    {
        // I gradmodus står vinkelen som `(x + 30)°`; hvert ledd får gradtegnet (E64 (4)).
        let (inner, degrees) = match arg {
            Expr::Unary { op: UnaryOp::Degree, expr } => (&**expr, true),
            other => (other, false),
        };
        let mut terms = Vec::new();
        flatten(inner, true, &mut terms);
        if (2..=4).contains(&terms.len()) {
            let parts: Vec<Expr> = terms
                .iter()
                .map(Term::signed)
                .map(|t| if degrees { Expr::unary(UnaryOp::Degree, t) } else { t })
                .collect();
            return Ok(split(name == "sin", &parts));
        }
    }
    Ok(rebuilt)
}

fn split(sine: bool, parts: &[Expr]) -> Expr {
    let call = |name: &str, e: &Expr| Expr::call(name, vec![e.clone()]);
    let mul = |a: Expr, b: Expr| Expr::binary(BinaryOp::Mul, a, b);
    let [first, rest @ ..] = parts else { return Expr::int(0) };
    if rest.is_empty() {
        return call(if sine { "sin" } else { "cos" }, first);
    }
    let (s_a, c_a) = (call("sin", first), call("cos", first));
    let (s_b, c_b) = (split(true, rest), split(false, rest));
    if sine {
        Expr::binary(BinaryOp::Add, mul(s_a, c_b), mul(c_a, s_b))
    } else {
        Expr::binary(BinaryOp::Sub, mul(c_a, c_b), mul(s_a, s_b))
    }
}
