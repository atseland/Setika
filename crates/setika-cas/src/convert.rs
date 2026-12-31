//! Oversettelse mellom [`Expr`] og intern kanonisk form.

use std::borrow::Cow;
use std::cmp::Ordering;
use std::collections::BTreeMap;

use num_bigint::BigInt;
use num_integer::Integer;
use num_rational::BigRational;
use num_traits::{One, Signed, ToPrimitive, Zero};
use setika_expr::{BinaryOp, Constant, Expr, Number, Piece, RelOp, UnaryOp, msg};

use crate::error::{CasError, Result, invalid, unsupported};
use crate::node::{self, Cn, Node};
use crate::simplify;

/// Oversett et algebraisk uttrykk (ikke likninger eller lister) til kanonisk form.
pub(crate) fn from_expr(expr: &Expr) -> Result<Node> {
    let node = build(expr)?;
    if node == Node::Undefined { Err(CasError::Undefined) } else { Ok(node) }
}

fn build(expr: &Expr) -> Result<Node> {
    Ok(match expr {
        Expr::Number(v) => match v.to_rational() {
            Some(r) => node::num(r),
            None => return invalid(msg!("cas.invalidNumber")),
        },
        Expr::Symbol(s) => Node::Sym(s.clone()),
        Expr::Constant(c) => Node::Const(match c {
            Constant::Pi => Cn::Pi,
            Constant::E => Cn::E,
            Constant::I => Cn::I,
            Constant::Infinity => Cn::Inf,
        }),
        Expr::Unary { op, expr } => {
            let v = build(expr)?;
            match op {
                UnaryOp::Neg => node::neg(v),
                UnaryOp::Factorial => node::func1("factorial", v),
                UnaryOp::Percent => node::mul(vec![node::ratio(1, 100), v]),
                UnaryOp::Degree => node::mul(vec![node::ratio(1, 180), node::pi(), v]),
                UnaryOp::Not => return unsupported(msg!("cas.logic")),
            }
        }
        Expr::Binary { op, lhs, rhs } => {
            let (a, b) = (build(lhs)?, build(rhs)?);
            match op {
                BinaryOp::Add => node::add(vec![a, b]),
                BinaryOp::Sub => node::sub(a, b),
                BinaryOp::Mul => node::mul(vec![a, b]),
                BinaryOp::Cross => return invalid(msg!("cas.crossProduct")),
                BinaryOp::Div => node::div(a, b),
                BinaryOp::Pow => node::pow(a, b),
                BinaryOp::And | BinaryOp::Or => {
                    return unsupported(msg!("cas.logic"));
                }
            }
        }
        Expr::Call { name, args } if name == "If" && args.len() >= 2 => conditional(args)?,
        // En vektor regningen ikke kan bruke (`sin(w)`, `1/w`): meldingen sier vektor, ikke punkt.
        vector if vector.vector_items().is_some() => return invalid(msg!("cas.notVector")),
        Expr::Call { name, args } => {
            let args = args.iter().map(build).collect::<Result<Vec<_>>>()?;
            node::func(name, args)
        }
        Expr::Assign { name, pieces, .. } => match Piece::only(name, pieces) {
            Ok(piece) => build(&piece.value)?,
            Err(message) => return invalid(message),
        },
        Expr::List(_) => return invalid(msg!("cas.notList")),
        Expr::Tuple(_) => return invalid(msg!("cas.notPoint")),
        Expr::Equation { .. } | Expr::Relation { .. } => {
            return invalid(msg!("cas.notRelation"));
        }
        Expr::Matrix(_) => return unsupported(msg!("cas.noMatrices")),
        Expr::Interval { .. } => return invalid(msg!("cas.notInterval")),
        Expr::Text(_) => return invalid(msg!("cas.notText")),
    })
}

/// `If(vilkår, verdi, …, ellers)`: verdien av grenen som gjelder. Motoren har ingen stykkevise
/// svar, så vilkårene må kunne avgjøres. Bare grenen som velges, oversettes.
fn conditional(args: &[Expr]) -> Result<Node> {
    let (pairs, rest) = args.as_chunks::<2>();
    for [test, value] in pairs {
        match truth(test)? {
            Some(true) => return build(value),
            Some(false) => {}
            None => return unsupported(msg!("cas.ifUndecided")),
        }
    }
    match rest {
        [otherwise] => build(otherwise),
        _ => Ok(Node::Undefined),
    }
}

/// Er vilkåret sant? Regnes eksakt (`0.1 + 0.2 > 0.3` er usant). `None` når det ikke kan avgjøres.
pub(crate) fn truth(test: &Expr) -> Result<Option<bool>> {
    let compared = |lhs: &Expr, rhs: &Expr| -> Result<Option<i8>> {
        let difference = simplify::simplify(&node::sub(build(lhs)?, build(rhs)?))?;
        Ok(simplify::sign_proven(&difference))
    };
    Ok(match test {
        Expr::Relation { op, lhs, rhs } => compared(lhs, rhs)?.map(|s| match op {
            RelOp::Lt => s < 0,
            RelOp::Le => s <= 0,
            RelOp::Gt => s > 0,
            RelOp::Ge => s >= 0,
            RelOp::Ne => s != 0,
        }),
        Expr::Equation { lhs, rhs } => compared(lhs, rhs)?.map(|s| s == 0),
        Expr::Unary { op: UnaryOp::Not, expr } => truth(expr)?.map(|t| !t),
        Expr::Binary { op: op @ (BinaryOp::And | BinaryOp::Or), lhs, rhs } => {
            // Den ene siden avgjør alene når den er usann for «og», sann for «eller».
            let decisive = *op == BinaryOp::Or;
            // Avgjør den første, regnes den andre ikke ut: `x > 0 og 1/x > 2` er usant i 0.
            let first = truth(lhs)?;
            if first == Some(decisive) {
                return Ok(first);
            }
            match (first, truth(rhs)?) {
                (_, Some(b)) if b == decisive => Some(decisive),
                (Some(_), Some(_)) => Some(!decisive),
                _ => None,
            }
        }
        // Sannhetsverdiene (`falsk` leses som `usann`).
        Expr::Symbol(s) if matches!(s.as_str(), "sann" | "true") => Some(true),
        Expr::Symbol(s) if matches!(s.as_str(), "usann" | "false") => Some(false),
        // Et tall er sant når det ikke er null.
        other => simplify::sign(&simplify::simplify(&build(other)?)?).map(|s| s != 0),
    })
}

/// Likning eller uttrykk som `venstre - høyre`.
pub(crate) fn difference(expr: &Expr) -> Result<Node> {
    match expr {
        Expr::Equation { lhs, rhs } => Ok(node::sub(from_expr(lhs)?, from_expr(rhs)?)),
        Expr::Assign { name, params: None, .. } => Ok(node::sub(
            Node::Sym(name.clone()),
            from_expr(expr.assigned_value().unwrap_or(expr))?,
        )),
        other => from_expr(other),
    }
}

fn integer_expr(i: &BigInt) -> Expr {
    if i.is_negative() {
        Expr::negate(Expr::Number(Number::integer(&-i)))
    } else {
        Expr::Number(Number::integer(i))
    }
}

/// Brøktall som uttrykk på samme form som parseren lager.
pub(crate) fn rational_expr(r: &BigRational) -> Expr {
    if r.is_integer() {
        return integer_expr(r.numer());
    }
    // `-1/2` leses av parseren som `(-1)/2`.
    Expr::binary(BinaryOp::Div, integer_expr(r.numer()), integer_expr(r.denom()))
}

/// Oversett tilbake til [`Expr`].
pub(crate) fn to_expr(node: &Node) -> Result<Expr> {
    Ok(match node {
        Node::Undefined => return Err(CasError::Undefined),
        Node::Num(r) => rational_expr(r),
        Node::Const(c) => Expr::Constant(match c {
            Cn::Pi => Constant::Pi,
            Cn::E => Constant::E,
            Cn::I => Constant::I,
            Cn::Inf => Constant::Infinity,
        }),
        Node::Sym(s) => Expr::symbol(s.clone()),
        Node::Func(name, args) => {
            let turned = args.first().filter(|a| name == "abs" && backwards(a)).map(turned);
            let args = turned.as_ref().map_or(args.as_slice(), std::slice::from_ref);
            let mut args = args.iter().map(to_expr).collect::<Result<Vec<_>>>()?;
            if name == "factorial" && args.len() == 1 {
                Expr::unary(UnaryOp::Factorial, args.remove(0))
            } else {
                Expr::call(name.clone(), args)
            }
        }
        Node::Pow(..) | Node::Mul(_) => product_expr(node)?,
        Node::Add(terms) => {
            let mut acc: Option<Expr> = None;
            let mut ordered = ordered_terms(terms);
            // To ledd der det første er negativt og det andre positivt: det positive først
            // (`2 − y`, ikke `−y + 2`). Summer med flere ledd beholder rekkefølgen.
            if let [first, second] = ordered.as_slice()
                && node::split_coeff(first).0.is_negative()
                && !node::split_coeff(second).0.is_negative()
            {
                ordered.swap(0, 1);
            }
            for t in ordered {
                let (c, rest) = node::split_coeff(t);
                let negative = c.is_negative();
                acc = Some(match acc {
                    None => to_expr(t)?,
                    Some(a) => {
                        let positive = if negative {
                            to_expr(&node::mul(vec![node::num(-c), rest]))?
                        } else {
                            to_expr(t)?
                        };
                        let op = if negative { BinaryOp::Sub } else { BinaryOp::Add };
                        Expr::binary(op, a, positive)
                    }
                });
            }
            acc.unwrap_or_else(|| Expr::int(0))
        }
    })
}

/// Eksponentene til symbolene i et ledd, brukt til å sortere polynomer.
fn degrees(term: &Node) -> (f64, BTreeMap<String, f64>) {
    let mut map = BTreeMap::new();
    let factors: Vec<&Node> = match term {
        Node::Mul(f) => f.iter().collect(),
        other => vec![other],
    };
    for f in factors {
        match f {
            Node::Sym(s) => *map.entry(s.clone()).or_insert(0.0) += 1.0,
            Node::Pow(b, x) => {
                if let (Node::Sym(s), Some(k)) = (&**b, x.as_num()) {
                    *map.entry(s.clone()).or_insert(0.0) += k.to_f64().unwrap_or(0.0);
                }
            }
            _ => {}
        }
    }
    (map.values().sum(), map)
}

fn compare_terms(a: &Node, b: &Node) -> Ordering {
    let (da, ma) = degrees(a);
    let (db, mb) = degrees(b);
    if let Some(o) = db.partial_cmp(&da)
        && o != Ordering::Equal
    {
        return o;
    }
    // Alfabetisk første variabel med høyest eksponent kommer først.
    // Symbolene i den rekkefølgen eleven skrev dem; de som ikke står i inndata, alfabetisk etter.
    let mut names: Vec<&String> = ma.keys().chain(mb.keys()).collect();
    names.sort_by(|a, b| crate::order::rank(a).cmp(&crate::order::rank(b)).then_with(|| a.cmp(b)));
    names.dedup();
    for name in names {
        let x = ma.get(name).copied().unwrap_or(0.0);
        let y = mb.get(name).copied().unwrap_or(0.0);
        if let Some(o) = y.partial_cmp(&x)
            && o != Ordering::Equal
        {
            return o;
        }
    }
    let number = |n: &Node| n.as_num().is_some();
    let functions = |n: &Node| n.any(&|x| matches!(x, Node::Func(..) | Node::Pow(..)));
    let negative = |n: &Node| node::split_coeff(n).0.is_negative();
    number(a)
        .cmp(&number(b))
        .then_with(|| functions(b).cmp(&functions(a)))
        .then_with(|| negative(a).cmp(&negative(b)))
        .then_with(|| a.cmp(b))
}

pub(crate) fn ordered_terms(terms: &[Node]) -> Vec<&Node> {
    let mut out: Vec<&Node> = terms.iter().collect();
    if terms.iter().all(|t| !t.has_symbols()) {
        // Rene tallsummer skrives med tallet først og imaginærdelen sist: 1 - √2, 2 + 3i.
        let rank = |t: &Node| {
            if t.any(&|x| *x == Node::Const(Cn::I)) { 2 } else { u8::from(t.as_num().is_none()) }
        };
        out.sort_by(|a, b| rank(a).cmp(&rank(b)).then_with(|| a.cmp(b)));
        // Heller √2 − 1 enn −1 + √2.
        let negative = |t: &Node| node::split_coeff(t).0.is_negative();
        if out.first().is_some_and(|t| negative(t))
            && let Some(i) = out.iter().position(|t| !negative(t) && rank(t) < 2)
        {
            let positive = out.remove(i);
            out.insert(0, positive);
        }
    } else {
        out.sort_by(|a, b| compare_terms(a, b));
    }
    out
}

fn factor_rank(f: &Node) -> u8 {
    let base = match f {
        Node::Pow(b, x) if x.as_num().is_some() => b,
        other => other,
    };
    match base {
        Node::Num(_) => 1,
        Node::Const(Cn::I) => 3,
        Node::Const(_) if matches!(f, Node::Pow(_, x) if x.as_num().is_none()) => 5,
        Node::Const(_) => 2,
        Node::Sym(_) => 4,
        Node::Pow(..) => 5,
        Node::Func(..) => 6,
        _ => 7,
    }
}

fn chain(op: BinaryOp, items: Vec<Expr>) -> Option<Expr> {
    items.into_iter().reduce(|a, b| Expr::binary(op, a, b))
}

fn power_expr(base: &Node, exp: &Node) -> Result<Expr> {
    if let Some(r) = exp.as_num() {
        if r.is_one() {
            return to_expr(base);
        }
        if *r.numer() == BigInt::one() {
            if *r.denom() == BigInt::from(2) {
                return Ok(Expr::call("sqrt", vec![to_expr(base)?]));
            }
            if *r.denom() == BigInt::from(3) {
                return Ok(Expr::call("cbrt", vec![to_expr(base)?]));
            }
        }
    }
    Ok(Expr::binary(BinaryOp::Pow, to_expr(base)?, to_expr(exp)?))
}

/// Står summen baklengs: `a − x` når eleven skrev `x − a`? Motoren velger fortegnet alfabetisk, så
/// `1/(x − a)` er lagret som `−1/(a − x)`. Med én bokstav er det valgt etter graden, og da står bare
/// en sum med minus overalt baklengs.
pub(crate) fn backwards(sum: &Node) -> bool {
    let Node::Add(terms) = sum else { return false };
    if !sum.has_symbols() {
        return false;
    }
    let negative = |t: &Node| node::split_coeff(t).0.is_negative();
    match sum.symbols().len() {
        1 => terms.iter().all(negative),
        _ => ordered_terms(terms).first().is_some_and(|t| negative(t)),
    }
}

/// Summen med motsatt fortegn, ledd for ledd.
fn turned(sum: &Node) -> Node {
    let Node::Add(terms) = sum else { return node::neg(sum.clone()) };
    node::add(terms.iter().map(|t| node::mul(vec![node::n(-1), t.clone()])).collect())
}

/// Hvilke faktorer i et produkt som skal snus når de står baklengs ([`backwards`]), og om fortegnet
/// foran produktet skifter. Hver faktor er om den står baklengs, og om eksponenten er odde. Det
/// blir aldri et nytt minustegn foran: da får den siste stå.
pub(crate) fn turns(factors: &[(bool, bool)], negative: bool) -> (Vec<bool>, bool) {
    let mut turn: Vec<bool> = factors.iter().map(|(backwards, _)| *backwards).collect();
    let changes = factors.iter().filter(|(backwards, odd)| *backwards && *odd).count() % 2 == 1;
    if changes
        && !negative
        && let Some(last) = factors.iter().rposition(|(backwards, odd)| *backwards && *odd)
    {
        turn[last] = false;
    }
    (turn, changes && negative)
}

fn product_expr(node: &Node) -> Result<Expr> {
    let factors: Vec<&Node> = match node {
        Node::Mul(f) => f.iter().collect(),
        other => vec![other],
    };
    let mut coeff = BigRational::one();
    let mut top: Vec<(Cow<Node>, Node)> = Vec::new();
    let mut bottom: Vec<(Cow<Node>, Node)> = Vec::new();
    for f in factors {
        match f {
            Node::Num(r) => coeff *= r,
            Node::Pow(b, x) => match x.as_num() {
                Some(r) if r.is_negative() => bottom.push((Cow::Borrowed(b), node::num(-r))),
                _ => top.push((Cow::Borrowed(b), (**x).clone())),
            },
            other => top.push((Cow::Borrowed(other), node::n(1))),
        }
    }
    let mut negative = coeff.is_negative();
    let mut factors: Vec<_> = top.iter_mut().chain(&mut bottom).collect();
    let signs: Vec<(bool, bool)> = factors
        .iter()
        .map(|(base, exponent)| {
            let k = exponent.as_num().filter(|k| k.is_integer());
            (k.is_some() && backwards(base), k.is_some_and(|k| k.numer().is_odd()))
        })
        .collect();
    let (turn, changes) = turns(&signs, negative);
    for (factor, _) in factors.iter_mut().zip(turn).filter(|(_, turn)| *turn) {
        factor.0 = Cow::Owned(turned(&factor.0));
    }
    negative ^= changes;
    let coeff = coeff.abs();
    let render = |list: &mut Vec<(Cow<Node>, Node)>, number: &BigInt| -> Result<Vec<Expr>> {
        list.sort_by_cached_key(|(b, x)| {
            let b = b.as_ref();
            let full = Node::Pow(Box::new(b.clone()), Box::new(x.clone()));
            let plain = if x.is_one() { b.clone() } else { full };
            let shown = match b {
                Node::Sym(s) => (crate::order::is_variable(s), crate::order::rank(s)),
                _ => (true, usize::MAX),
            };
            (factor_rank(&plain), shown, b.clone(), x.clone())
        });
        let mut out = Vec::new();
        if !number.is_one() {
            out.push(integer_expr(number));
        }
        for (b, x) in list.iter() {
            out.push(power_expr(b, x)?);
        }
        Ok(out)
    };
    let numerator = render(&mut top, coeff.numer())?;
    let denominator = render(&mut bottom, coeff.denom())?;
    let numerator = signed_product(numerator, negative && !coeff.is_zero());
    Ok(match chain(BinaryOp::Mul, denominator) {
        Some(d) => Expr::binary(BinaryOp::Div, numerator, d),
        None => numerator,
    })
}

/// Produktet av faktorene, med eventuelt minustegn på den første.
pub(crate) fn signed_product(mut factors: Vec<Expr>, negative: bool) -> Expr {
    if factors.is_empty() {
        factors.push(Expr::int(1));
    }
    if negative {
        let first = factors.remove(0);
        factors.insert(0, Expr::negate(first));
    }
    chain(BinaryOp::Mul, factors).unwrap_or_else(|| Expr::int(1))
}

/// Bytt ut hvert deluttrykk `wanted` godtar med `with`.
pub(crate) fn replace(e: &Expr, wanted: &dyn Fn(&Expr) -> bool, with: &Expr) -> Expr {
    if wanted(e) {
        return with.clone();
    }
    e.map_children(|x| replace(x, wanted, with))
}

/// Bytt ut symbolet `name` med `with`.
pub(crate) fn rename(e: &Expr, name: &str, with: &Expr) -> Expr {
    replace(e, &|x| matches!(x, Expr::Symbol(s) if s == name), with)
}

#[cfg(test)]
mod tests {
    use super::*;
    use setika_expr::parse;

    /// `If(vilkår, 1, 2)` med vilkåret bygd direkte: uten dokumentet kjenner ikke leseren
    /// `sann` og `usann` (det er geodelen som definerer dem).
    fn choose(test: Expr) -> Result<Node> {
        conditional(&[test, parse("1").unwrap(), parse("2").unwrap()])
    }

    fn flag(name: &str) -> Expr {
        Expr::Symbol(name.into())
    }

    #[test]
    fn truth_values_choose_the_branch() {
        assert_eq!(truth(&flag("sann")).unwrap(), Some(true));
        assert_eq!(truth(&flag("true")).unwrap(), Some(true));
        assert_eq!(truth(&flag("usann")).unwrap(), Some(false));
        assert_eq!(truth(&flag("false")).unwrap(), Some(false));
        let not_false = Expr::Unary { op: UnaryOp::Not, expr: Box::new(flag("usann")) };
        assert_eq!(truth(&not_false).unwrap(), Some(true));
        let either = Expr::Binary {
            op: BinaryOp::Or,
            lhs: Box::new(flag("usann")),
            rhs: Box::new(parse("2 > 1").unwrap()),
        };
        assert_eq!(truth(&either).unwrap(), Some(true));
        assert_eq!(choose(flag("sann")).unwrap(), build(&parse("1").unwrap()).unwrap());
        assert_eq!(choose(flag("usann")).unwrap(), build(&parse("2").unwrap()).unwrap());
        // Et ukjent navn avgjøres fortsatt ikke.
        assert!(choose(flag("x")).is_err());
    }
}
