//! Antiderivasjon (tabell, linearitet, substitusjon, delvis integrasjon og delbrøk) og bestemte
//! integraler.

use setika_expr::msg;
use std::cell::Cell;

use num_rational::BigRational;
use num_traits::{One, Signed, ToPrimitive, Zero};

use crate::arith;
use crate::calculus::{self, differentiate};
use crate::constraint::{self, Constraint};
use crate::convert;
use crate::error::{CasError, Result, unsupported};
use crate::node::{self, Node, func1};
use crate::numeric::{self, Fun};
use crate::partial;
use crate::placeholder::SUBSTITUTE;
use crate::simplify::{self, simplify};
use crate::solve::{self, Domain};
use crate::upoly::UPoly;
use setika_num::quadrature;

mod abs;
pub(crate) mod definite;
mod gaussian;
mod methods;
mod peaks;
mod radical;
mod rational;
pub(crate) mod reach;
mod table;
mod trig;

pub(crate) use definite::definite;
use methods::{by_parts, expanded, linear_change, substitution};
use rational::rational;
use table::table;
use trig::{
    double_angle, exponential_trig, odd_trig_power, product_to_sum, tangent_power, without_tangent,
};

const MAX_DEPTH: u32 = 6;

/// Et nytt navn på substitusjonsvariabelen for integralet i `x`. Hvert nivå må ha sitt eget,
/// ellers blandes variablene når substitusjoner nøstes.
fn fresh(x: &str) -> String {
    if x.starts_with(SUBSTITUTE) { format!("{x}'") } else { SUBSTITUTE.to_owned() }
}

/// En antiderivert av `f` (uten integrasjonskonstant).
pub(crate) fn antiderivative(f: &Node, x: &str) -> Result<Node> {
    let mut f = simplify(f)?;
    // `sqrt(h^2)` er `abs(h)`.
    if let Some(rewritten) = radical::square_roots(&f, x) {
        f = simplify(&rewritten)?;
    }
    if let Some(rewritten) = radical::root_powers(&f, x) {
        f = simplify(&rewritten)?;
    }
    let result = match attempt(&f, x, 0)
        .or_else(|| by_square_factor(&f, x))
        .or_else(|| by_secant_square(&f, x))
    {
        Some(found) => found,
        None => match abs::indefinite(&f, x) {
            Some(answer) => answer?,
            None => return Err(CasError::CannotIntegrate),
        },
    };
    // Et komplekst svar til en reell integrand er galt: en omskriving (`abs(x)·sqrt(x − 1)`) kan
    // ha lagt et knekkpunkt utenfor definisjonsmengden.
    let complex = |n: &Node| n.any(&|m| matches!(m, Node::Const(node::Cn::I)));
    if result == Node::Undefined || (complex(&result) && !complex(&f)) {
        Err(CasError::CannotIntegrate)
    } else {
        Ok(result)
    }
}

/// Siste utvei for en rot med kvadratfaktor under: `sqrt(x² − 3x⁴)` er `abs(x)·sqrt(1 − 3x²)`.
fn by_square_factor(f: &Node, x: &str) -> Option<Node> {
    let rewritten = simplify(&radical::square_factors(f, x)?).ok()?;
    let result = attempt(&rewritten, x, 0).or_else(|| abs::indefinite(&rewritten, x)?.ok())?;
    defined_at_breaks(&result, x).then_some(result)
}

/// Siste utvei for `1 + tan(u)^2`: det er `1/cos(u)^2`, den deriverte av `tan(u)`, og skrevet slik
/// finner substitusjonen `tan(u)` (`(1 + tan(x)^2)/tan(x)` gir `ln(abs(tan(x)))`).
fn by_secant_square(f: &Node, x: &str) -> Option<Node> {
    let rewritten = secant_squares(f);
    if rewritten == *f {
        return None;
    }
    attempt(&simplify(&rewritten).ok()?, x, 0)
}

/// `c + tan(u)^2` skrevet som `c − 1 + 1/cos(u)^2`, i hele uttrykket.
fn secant_squares(f: &Node) -> Node {
    let f = f.map(&mut secant_squares);
    let Node::Add(terms) = &f else { return f };
    let tangent = |t: &Node| match t {
        Node::Pow(base, exponent) if **exponent == node::n(2) => match &**base {
            Node::Func(name, args) if name == "tan" && args.len() == 1 => Some(args[0].clone()),
            _ => None,
        },
        _ => None,
    };
    let (Some(square), Some(constant)) = (
        terms.iter().position(|t| tangent(t).is_some()),
        terms.iter().position(|t| matches!(t, Node::Num(_))),
    ) else {
        return f;
    };
    let Some(u) = tangent(&terms[square]) else { return f };
    let mut rest: Vec<Node> = terms
        .iter()
        .enumerate()
        .filter(|(i, _)| *i != square && *i != constant)
        .map(|(_, t)| t.clone())
        .collect();
    rest.push(node::add(vec![terms[constant].clone(), node::n(-1)]));
    rest.push(node::pow(func1("cos", u), node::n(-2)));
    node::add(rest)
}

/// Er svaret definert der en `abs(u)` bytter fortegn? `abs(x)·(…)/x` er null over null i `x = 0`
/// selv om integranden er kontinuerlig der, og et slikt svar gis ikke som antiderivert. Et bestemt
/// integral over punktet går om en delt regning (`definite.rs`).
fn defined_at_breaks(result: &Node, x: &str) -> bool {
    let arguments = std::cell::RefCell::new(Vec::new());
    result.any(&|m| {
        if let Node::Func(name, args) = m
            && name == "abs"
            && args.iter().any(|a| a.depends_on(x))
        {
            arguments.borrow_mut().extend(args.iter().cloned());
        }
        false
    });
    let arguments = arguments.into_inner();
    arguments.iter().all(|u| {
        // En kontroll, ikke en del av svaret: et søk her gir ingen merknad.
        let roots = crate::budget::unmarked(|| {
            convert::to_expr(u).and_then(|e| solve::equation(&e, x, Domain::Real))
        });
        let Ok(roots) = roots else {
            return false;
        };
        roots.list.iter().all(|r| {
            simplify(&result.subs(x, &r.value)).is_ok_and(|v| {
                v != Node::Undefined && (v.has_symbols() || numeric::value(&v).is_some())
            })
        })
    })
}

/// Den deriverte av `u` når den er konstant, altså når `u` er lineær i `x`.
fn slope(u: &Node, x: &str) -> Option<Node> {
    let d = simplify(&differentiate(u, x).ok()?).ok()?;
    (!d.depends_on(x) && !d.is_zero()).then_some(d)
}

fn attempt(f: &Node, x: &str, depth: u32) -> Option<Node> {
    if depth > MAX_DEPTH || f.size() > 400 {
        return None;
    }
    if !f.depends_on(x) {
        return Some(node::mul(vec![f.clone(), node::sym(x)]));
    }
    if let Node::Add(terms) = f {
        let each: Option<Vec<Node>> = terms.iter().map(|t| attempt(t, x, depth)).collect();
        if let Some(v) = each {
            return Some(node::add(v));
        }
    }
    if let Node::Mul(factors) = f {
        let (inside, outside): (Vec<Node>, Vec<Node>) =
            factors.iter().cloned().partition(|g| g.depends_on(x));
        if !outside.is_empty() {
            let rest = node::mul(inside);
            let inner = attempt(&rest, x, depth)?;
            return Some(node::mul(vec![node::mul(outside), inner]));
        }
    }
    table(f, x)
        .or_else(|| rational(f, x))
        .or_else(|| expanded(f, x, depth))
        .or_else(|| odd_trig_power(f, x, depth))
        .or_else(|| substitution(f, x, depth))
        .or_else(|| linear_change(f, x, depth))
        .or_else(|| by_parts(f, x, depth))
        .or_else(|| exponential_trig(f, x))
        .or_else(|| tangent_power(f, x))
        .or_else(|| without_tangent(f, x, depth))
        .or_else(|| double_angle(f, x, depth))
        .or_else(|| product_to_sum(f, x, depth))
}
