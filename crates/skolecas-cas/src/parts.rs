//! Kvotient og rest, og koordinatene til et komplekst tall.
use crate::{
    convert,
    error::{CasError, Result},
    mpoly::{Gens, MPoly, Rat, to_rat},
    node::{self, Cn, Node},
    upoly::UPoly,
};
use num_rational::BigRational;
use num_traits::{One, ToPrimitive, Zero};
use skolecas_expr::{Expr, commands::CasOp, msg};

type Pair = (Node, Node);

fn product((a, b): Pair, (c, d): Pair) -> Result<Pair> {
    let size = a.size() + b.size() + c.size() + d.size();
    if size > 10000 || crate::budget::charge(size as u64) {
        return Err(CasError::TooLarge);
    }
    let mul = |x: &Node, y: &Node| node::mul(vec![x.clone(), y.clone()]);
    Ok((node::sub(mul(&a, &c), mul(&b, &d)), node::add(vec![mul(&a, &d), mul(&b, &c)])))
}

pub(crate) fn split(value: &Node) -> Result<Pair> {
    let imaginary = Node::Const(Cn::I);
    if !value.any(&|v| v == &imaginary) {
        if value.any(&|n| {
            matches!(n, Node::Undefined)
                || (!n.has_symbols()
                    && matches!(n, Node::Pow(..) | Node::Func(..))
                    && crate::numeric::raw_value(n).is_none_or(|x| !x.is_finite()))
        }) {
            return Err(CasError::CannotSolve);
        }
        return Ok((value.clone(), node::n(0)));
    }
    match value {
        Node::Const(Cn::I) => Ok((node::n(0), node::n(1))),
        Node::Add(terms) => terms.iter().try_fold((node::n(0), node::n(0)), |(a, b), v| {
            let (c, d) = split(v)?;
            Ok((node::add(vec![a, c]), node::add(vec![b, d])))
        }),
        Node::Mul(terms) => {
            terms.iter().try_fold((node::n(1), node::n(0)), |p, v| product(p, split(v)?))
        }
        Node::Pow(base, exp)
            if let Some(k) =
                exp.as_num().filter(|n| n.is_integer()).and_then(ToPrimitive::to_i32) =>
        {
            let mut power = k.unsigned_abs();
            if power > 128 {
                return Err(CasError::TooLarge);
            }
            let mut p = split(base)?;
            let mut out = (node::n(1), node::n(0));
            while power > 0 {
                if power % 2 == 1 {
                    out = product(out, p.clone())?;
                }
                power /= 2;
                if power > 0 {
                    p = product(p.clone(), p)?;
                }
            }
            if k >= 0 {
                return Ok(out);
            }
            let (a, b) = out;
            let norm =
                node::add(vec![node::pow(a.clone(), node::n(2)), node::pow(b.clone(), node::n(2))]);
            if norm.is_zero() {
                return Err(CasError::Undefined);
            }
            Ok((node::div(a, norm.clone()), node::div(node::neg(b), norm)))
        }
        _ => Err(CasError::CannotSolve),
    }
}

/// Kvotient og rest for polynomer i `var` der koeffisientene kan inneholde andre bokstaver.
/// Divisoren må ha et tall som høyeste koeffisient, ellers avhenger svaret av om den er null.
fn with_parameters(p: &Node, q: &Node, var: &str) -> Result<Expr> {
    let bad = || CasError::InvalidInput(msg!("cas.polynomialDivision"));
    let mut gens = Gens::new(false);
    gens.seed(p);
    gens.seed(q);
    let (rp, rq) = (to_rat(p, &mut gens)?.cancel()?, to_rat(q, &mut gens)?.cancel()?);
    let x = node::sym(var);
    let v = gens.list.iter().position(|g| *g == x).ok_or_else(bad)?;
    // Andre generatorer (`sqrt(x)`, `sin(x)`) med x i er ikke koeffisienter.
    if gens.list.iter().enumerate().any(|(i, g)| i != v && g.depends_on(var)) {
        return Err(bad());
    }
    // Nevnere uten x (`x/k + 1`) settes til side: med p = n_p/d_p og q = n_q/d_q er
    // kvotienten d_q·Q/d_p og resten R/d_p, der Q og R er kvotient og rest for n_p og n_q.
    let coefficients = |r: &Rat| -> Result<Vec<MPoly>> {
        if r.d.is_zero() || r.d.degree(v) > 0 {
            return Err(bad());
        }
        Ok(r.n.coeffs(v))
    };
    let (mut rest, divisor) = (coefficients(&rp)?, coefficients(&rq)?);
    let (below, above) = (rp.d.to_node(&gens), rq.d.to_node(&gens));
    let Some((lead, lower)) = divisor.split_last() else { return Err(CasError::Undefined) };
    let Some(lead) = lead.as_constant().filter(|c| !c.is_zero()) else {
        return Err(CasError::InvalidInput(msg!("cas.polynomialDivisionLeading")));
    };
    let m = lower.len();
    let mut quotient = vec![MPoly::zero(); rest.len().saturating_sub(m).max(1)];
    for i in (m..rest.len()).rev() {
        let t = rest[i].scale(&(BigRational::one() / &lead));
        for (j, d) in lower.iter().enumerate() {
            rest[i - m + j] = rest[i - m + j].sub(&t.mul(d)?).reduce(&gens);
        }
        rest[i] = MPoly::zero();
        quotient[i - m] = t;
    }
    let polynomial = |cs: &[MPoly], factor: Node| {
        let terms = cs
            .iter()
            .enumerate()
            .map(|(k, c)| {
                node::mul(vec![c.to_node(&gens), node::pow(x.clone(), node::n(k as i64))])
            })
            .collect();
        let sum = node::mul(vec![node::add(terms), factor]);
        convert::to_expr(&crate::simplify::simplify(&sum)?)
    };
    let quotient = polynomial(&quotient, node::div(above, below.clone()))?;
    let rest = polynomial(&rest[..m.min(rest.len())], node::div(node::n(1), below))?;
    Ok(Expr::List(vec![quotient, rest]))
}

pub(crate) fn evaluate(op: CasOp, args: &[Expr], wrong: &dyn Fn() -> CasError) -> Result<Expr> {
    if op == CasOp::PolynomialDivision {
        let [p, q] = args else { return Err(wrong()) };
        return crate::budget::run(&[p, q], || {
            let p = convert::from_expr(crate::function::body(p)?)?;
            let q = convert::from_expr(crate::function::body(q)?)?;
            let mut vars = p.symbols();
            vars.extend(q.symbols());
            let bad = || CasError::InvalidInput(msg!("cas.polynomialDivision"));
            // `x^3 + k x - 6` delt på `x - 2`: polynomer i x med bokstaver som koeffisienter (L2-C-5).
            if vars.len() > 1 {
                if !vars.iter().any(|v| v == "x") {
                    return Err(CasError::InvalidInput(msg!("cas.polynomialDivisionVariable")));
                }
                return with_parameters(&p, &q, "x");
            }
            let x = node::sym(vars.first().map_or("x", String::as_str));
            let p = UPoly::of(&p, &x).ok_or_else(bad)?;
            let q = UPoly::of(&q, &x).ok_or_else(bad)?;
            if q.is_zero() {
                return Err(CasError::Undefined);
            }
            let (d, r) = p.divrem(&q);
            Ok(Expr::List(vec![
                convert::to_expr(&d.to_node(&x))?,
                convert::to_expr(&r.to_node(&x))?,
            ]))
        });
    }
    let [arg] = args else { return Err(wrong()) };
    crate::budget::run(&[arg], || {
        let (x, y) = split(&convert::from_expr(crate::function::body(arg)?)?)?;
        convert::to_expr(&match op {
            CasOp::RealPart => x,
            CasOp::ImaginaryPart => y,
            CasOp::Conjugate => node::sub(x, node::mul(vec![y, Node::Const(Cn::I)])),
            CasOp::Argument if x.is_zero() && y.is_zero() => return Err(CasError::Undefined),
            CasOp::Argument => node::func("atan2", vec![y, x]),
            _ => return Err(CasError::CannotSolve),
        })
    })
}
