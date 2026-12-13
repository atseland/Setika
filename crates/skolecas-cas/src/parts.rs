//! Kvotient og rest, og koordinatene til et komplekst tall.
use crate::{
    convert,
    error::{CasError, Result},
    node::{self, Cn, Node},
    upoly::UPoly,
};
use num_traits::ToPrimitive;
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

fn split(value: &Node) -> Result<Pair> {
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

pub(crate) fn evaluate(op: CasOp, args: &[Expr], wrong: &dyn Fn() -> CasError) -> Result<Expr> {
    if op == CasOp::PolynomialDivision {
        let [p, q] = args else { return Err(wrong()) };
        return crate::budget::run(&[p, q], || {
            let p = convert::from_expr(crate::body(p)?)?;
            let q = convert::from_expr(crate::body(q)?)?;
            let mut vars = p.symbols();
            vars.extend(q.symbols());
            let bad = || CasError::InvalidInput(msg!("cas.polynomialDivision"));
            if vars.len() > 1 {
                return Err(bad());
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
        let (x, y) = split(&convert::from_expr(crate::body(arg)?)?)?;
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
