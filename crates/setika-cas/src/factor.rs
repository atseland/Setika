//! Faktorisering av polynomer og rasjonale uttrykk.

use std::cmp::Ordering;

use num_rational::BigRational;
use num_traits::{One, Signed, ToPrimitive};
use setika_expr::{BinaryOp, Expr};

use crate::arith;
use crate::convert;
use crate::error::{CasError, Result};
use crate::mpoly::{self, Gens, MPoly};
use crate::node::{self, Node};
use crate::upoly::UPoly;

const MAX_DEGREE: u32 = 100;
const MAX_RECURSION: u32 = 40;

/// Tallfaktor og primitive faktorer med multiplisitet.
pub(crate) type Factors = Vec<(MPoly, u32)>;

pub(crate) fn factor_mpoly(p: &MPoly) -> Result<(BigRational, Factors)> {
    decompose(p, false, &mut true)
}

// Utvidet faktorsøk er for Faktoriser. Likningsløsing og forenkling
// må beholde budsjettet til å finne og kontrollere røttene. `proven` blir `false` når en faktor
// som står, ikke er vist irredusibel (søket ga opp eller prøver ikke alt, E20b).
fn decompose(p: &MPoly, extended: bool, proven: &mut bool) -> Result<(BigRational, Factors)> {
    if p.total_degree() > MAX_DEGREE {
        return Err(CasError::TooLarge);
    }
    if p.is_zero() {
        return Ok((BigRational::from_integer(0.into()), Vec::new()));
    }
    let (unit, prim) = p.primitive();
    let mut list = Vec::new();
    let mut search = Search { extended, proven: true };
    split(&prim, 1, 0, &mut list, &mut search)?;
    *proven &= search.proven;
    let mut merged: Factors = Vec::new();
    for (f, m) in list {
        match merged.iter_mut().find(|(g, _)| *g == f) {
            Some((_, k)) => *k += m,
            None => merged.push((f, m)),
        }
    }
    // Tallfaktoren justeres slik at produktet stemmer nøyaktig.
    let mut product = MPoly::one();
    for (f, m) in &merged {
        product = product.mul(&f.pow(*m)?)?;
    }
    match prim.exact_div(&product).and_then(|q| q.as_constant()) {
        Some(c) => Ok((unit * c, merged)),
        None => {
            *proven = false;
            Ok((unit, vec![(prim, 1)]))
        }
    }
}

/// Hvordan faktorene søkes, og om det som står, er vist irredusibelt.
struct Search {
    extended: bool,
    proven: bool,
}

fn push(out: &mut Factors, f: MPoly, mult: u32) {
    let (_, f) = f.primitive();
    if f.as_constant().is_none() {
        out.push((f, mult));
    }
}

fn split(p: &MPoly, mult: u32, depth: u32, out: &mut Factors, search: &mut Search) -> Result<()> {
    if p.as_constant().is_some() {
        return Ok(());
    }
    if depth > MAX_RECURSION {
        search.proven = false;
        push(out, p.clone(), mult);
        return Ok(());
    }
    let vars: Vec<usize> = p.vars().into_iter().collect();
    // Felles potens av en variabel i alle ledd.
    for &v in &vars {
        let low = p.0.keys().map(|m| m.get(v).copied().unwrap_or(0)).min().unwrap_or(0);
        if low > 0 {
            let x = MPoly::var(v, 1);
            if *p == x {
                break;
            }
            let rest = p.exact_div(&MPoly::var(v, low)).ok_or(CasError::TooLarge)?;
            out.push((x, low * mult));
            return split(&rest, mult, depth + 1, out, search);
        }
    }
    if let [v] = vars.as_slice() {
        let coeffs: Vec<BigRational> =
            p.coeffs(*v).iter().map(|c| c.as_constant().unwrap_or_else(|| arith::int(0))).collect();
        let (_, factors, proven) = UPoly::new(coeffs).factor_checked(search.extended);
        search.proven &= proven;
        for (f, m) in factors {
            push(out, from_upoly(&f, *v)?, m * mult);
        }
        return Ok(());
    }
    // Felles faktor i koeffisientene.
    for &v in &vars {
        let c = mpoly::content(p, v);
        if c.as_constant().is_none()
            && let Some(rest) = p.exact_div(&c)
        {
            split(&c, mult, depth + 1, out, search)?;
            return split(&rest, mult, depth + 1, out, search);
        }
    }
    // Gjentatte faktorer.
    for &v in &vars {
        let g = mpoly::gcd(p, &p.derivative(v));
        if g.as_constant().is_none()
            && let Some(rest) = p.exact_div(&g)
        {
            split(&g, mult, depth + 1, out, search)?;
            return split(&rest, mult, depth + 1, out, search);
        }
    }
    if let Some(parts) = homogeneous(p, &vars, search)? {
        for (f, m) in parts {
            push(out, f, m * mult);
        }
        return Ok(());
    }
    for &v in &vars {
        if let Some((a, b)) = quadratic_split(p, v)? {
            split(&a, mult, depth + 1, out, search)?;
            return split(&b, mult, depth + 1, out, search);
        }
    }
    // Uten felles faktor er et polynom av første grad i en variabel irredusibelt, og et av andre
    // grad også når diskriminanten ikke er et kvadrat (`quadratic_split` over). Ellers er det
    // ikke vist: `x^3 y^3 + 1` = (xy + 1)(x^2 y^2 - xy + 1) finnes ikke av metodene her (E20b).
    if !vars.iter().any(|&v| p.degree(v) <= 2) {
        search.proven = false;
    }
    push(out, p.clone(), mult);
    Ok(())
}

fn from_upoly(f: &UPoly, v: usize) -> Result<MPoly> {
    let mut out = MPoly::zero();
    for (k, c) in f.0.iter().enumerate() {
        let power = if k == 0 { MPoly::one() } else { MPoly::var(v, k as u32) };
        out = out.add(&power.scale(c));
    }
    Ok(out)
}

/// Homogene polynomer i to variabler faktoriseres via ett polynom i én variabel. Er det polynomet
/// vist irredusibelt, er `p` det også, og står som én faktor.
fn homogeneous(p: &MPoly, vars: &[usize], search: &mut Search) -> Result<Option<Factors>> {
    let [x, y] = vars else { return Ok(None) };
    let degree = p.total_degree();
    if p.0.keys().any(|m| m.iter().sum::<u32>() != degree) {
        return Ok(None);
    }
    let mut coeffs = vec![arith::int(0); degree as usize + 1];
    for (m, c) in &p.0 {
        coeffs[m.get(*x).copied().unwrap_or(0) as usize] = c.clone();
    }
    let (_, factors, proven) = UPoly::new(coeffs).factor_checked(search.extended);
    if factors.len() == 1 && factors[0].1 == 1 {
        // Graden i `x` kan være lavere enn totalgraden (en faktor `y`, tatt ut før), men den
        // tallfaktoren er alt delt bort: `p` er irredusibel når polynomet i `x` er det.
        return Ok(proven.then(|| vec![(p.clone(), 1)]));
    }
    search.proven &= proven;
    let mut out = Vec::new();
    for (f, m) in factors {
        let d = f.degree();
        let mut h = MPoly::zero();
        for (k, c) in f.0.iter().enumerate() {
            let mut t = MPoly::constant(c.clone());
            if k > 0 {
                t = t.mul(&MPoly::var(*x, k as u32))?;
            }
            if d > k {
                t = t.mul(&MPoly::var(*y, (d - k) as u32))?;
            }
            h = h.add(&t);
        }
        out.push((h, m));
    }
    Ok(Some(out))
}

/// Andregradsuttrykk i `v` der diskriminanten er et kvadrat (bl.a. konjugatsetningen).
fn quadratic_split(p: &MPoly, v: usize) -> Result<Option<(MPoly, MPoly)>> {
    if p.degree(v) != 2 {
        return Ok(None);
    }
    let c = p.coeffs(v);
    let (c0, b, a) = (&c[0], &c[1], &c[2]);
    let disc = b.mul(b)?.sub(&a.mul(c0)?.scale(&arith::int(4)));
    let Some(root) = disc.sqrt() else { return Ok(None) };
    let linear = a.mul(&MPoly::var(v, 1))?.scale(&arith::int(2)).add(b);
    let first = linear.sub(&root);
    let content = mpoly::content(&first, v);
    let Some(first) = first.exact_div(&content) else { return Ok(None) };
    let first = first.primitive().1;
    if first.degree(v) != 1 {
        return Ok(None);
    }
    Ok(p.exact_div(&first).filter(|q| q.as_constant().is_none()).map(|q| (first, q)))
}

fn is_monomial(f: &MPoly) -> bool {
    f.0.len() == 1
}

/// Rekkefølgen faktorene skrives i: enkeltvariabler først, så etter grad, så største rot først.
fn order(a: &MPoly, b: &MPoly) -> Ordering {
    let root = |f: &MPoly| -> f64 {
        let vars = f.vars();
        let Some(v) = vars.iter().next().copied() else { return 0.0 };
        if vars.len() != 1 || f.degree(v) != 1 {
            return 0.0;
        }
        let c = f.coeffs(v);
        let value = |p: &MPoly| p.as_constant().and_then(|r| r.to_f64()).unwrap_or(0.0);
        -value(&c[0]) / value(&c[1])
    };
    is_monomial(b)
        .cmp(&is_monomial(a))
        .then_with(|| a.total_degree().cmp(&b.total_degree()))
        .then_with(|| root(b).partial_cmp(&root(a)).unwrap_or(Ordering::Equal))
        .then_with(|| b.0.keys().rev().cmp(a.0.keys().rev()))
}

fn factor_list(factors: &Factors, gens: &Gens, domain: crate::Domain) -> Result<Vec<Expr>> {
    let mut sorted = factors.clone();
    // Tall (`sqrt(2)`) står foran bokstavene.
    sorted.sort_by_cached_key(|(f, _)| f.to_node(gens).has_symbols());
    let numbers = sorted.partition_point(|(f, _)| !f.to_node(gens).has_symbols());
    sorted[..numbers].sort_by(|a, b| order(&a.0, &b.0));
    sorted[numbers..].sort_by(|a, b| order(&a.0, &b.0));
    let mut out = Vec::new();
    for (f, m) in sorted {
        let mut push = |base| {
            out.push(if m == 1 {
                base
            } else {
                Expr::binary(BinaryOp::Pow, base, Expr::int(i64::from(m)))
            });
        };
        let vars = f.vars();
        if vars.len() == 1
            && let Some(&v) = vars.iter().next()
            && f.degree(v) == 2
        {
            let c = f.coeffs(v);
            let a = c[2].to_node(gens);
            let roots = crate::solve::polynomials::quadratic(
                &a,
                &c[1].to_node(gens),
                &c[0].to_node(gens),
                domain,
            )?;
            if roots.len() == 2 {
                if a != node::n(1) {
                    push(convert::to_expr(&a)?);
                }
                for root in roots.into_iter().rev() {
                    push(convert::to_expr(&node::sub(gens.list[v].clone(), root.value))?);
                }
                continue;
            }
        }
        push(convert::to_expr(&f.to_node(gens))?);
    }
    Ok(out)
}

fn multiply(items: Vec<Expr>) -> Option<Expr> {
    items.into_iter().reduce(|a, b| Expr::binary(BinaryOp::Mul, a, b))
}

fn integer_factorisation(r: &BigRational) -> Result<Option<Expr>> {
    if !r.is_integer() {
        return Ok(None);
    }
    if r.numer().bits() > 200 {
        return Err(CasError::TooLarge);
    }
    let primes = arith::factor_integer(r.numer());
    // Et sammensatt tall må aldri vises som om det var en primfaktor.
    if !primes.iter().all(|(p, _)| arith::is_prime(p)) {
        return Err(CasError::TooLarge);
    }
    let parts: Vec<Expr> = primes
        .into_iter()
        .map(|(p, k)| {
            let base = convert::rational_expr(&BigRational::from_integer(p));
            if k == 1 { base } else { Expr::binary(BinaryOp::Pow, base, Expr::int(i64::from(k))) }
        })
        .collect();
    Ok((!parts.is_empty()).then(|| convert::signed_product(parts, r.is_negative())))
}

/// Faktorisert form av et uttrykk. Heltall primtallsfaktoriseres.
pub(crate) fn factor(node: &Node) -> Result<Expr> {
    over(node, crate::Domain::Real)
}

pub(crate) fn over(node: &Node, domain: crate::Domain) -> Result<Expr> {
    Ok(over_checked(node, domain)?.0)
}

/// Som [`over`], og om faktorene som står, er vist irredusible. `Faktoriser` merker svaret når de
/// ikke er det (E20b); andre kommandoer bruker faktoriseringen bare til å vise et svar.
pub(crate) fn over_checked(node: &Node, domain: crate::Domain) -> Result<(Expr, bool)> {
    if let Some(r) = node.as_num() {
        return match integer_factorisation(r)? {
            Some(e) => Ok((e, true)),
            None => Ok((convert::to_expr(node)?, true)),
        };
    }
    // Faktoriser inne i funksjonsargumenter hver for seg.
    let node = node.map(&mut |c| factor_arguments(c));
    let (rat, gens) = mpoly::rational_form(&node, false)?;
    if rat.n.is_zero() {
        return Ok((Expr::int(0), true));
    }
    let mut proven = !gens.whole_powers;
    let (nu, mut nf) = decompose(&rat.n, true, &mut proven)?;
    let (du, mut df) = decompose(&rat.d, true, &mut proven)?;
    // En rot er sin egen variabel her, så en faktor kan være et tall: `sqrt(x + 1)^2 - x` er 1.
    let mut coeff = nu / du * constants(&mut nf, &gens) / constants(&mut df, &gens);
    let signs: Vec<(bool, bool)> = nf
        .iter()
        .chain(&df)
        .map(|(f, m)| (convert::backwards(&f.to_node(&gens)), m % 2 == 1))
        .collect();
    let (turn, changes) = convert::turns(&signs, coeff.is_negative());
    for ((f, _), _) in nf.iter_mut().chain(&mut df).zip(turn).filter(|(_, turn)| *turn) {
        *f = f.neg();
    }
    if changes {
        coeff = -coeff;
    }
    // Et minustegn foran flere ukjente går inn i en faktor der minst halvparten av leddene er
    // negative: `−(a² − x²)` er `(x − a)(a + x)`, ikke `−(a − x)(a + x)`.
    if coeff.is_negative()
        && let Some((f, _)) = nf.iter_mut().find(|(f, m)| {
            let negative = f.0.values().filter(|c| c.is_negative()).count();
            m % 2 == 1 && f.vars().len() > 1 && 2 * negative >= f.0.len()
        })
    {
        *f = f.neg();
        coeff = -coeff;
    }
    let mut top = factor_list(&nf, &gens, domain)?;
    let mut bottom = factor_list(&df, &gens, domain)?;
    let negative = coeff.is_negative();
    let coeff = coeff.abs();
    if !coeff.numer().is_one() {
        top.insert(0, convert::rational_expr(&BigRational::from_integer(coeff.numer().clone())));
    }
    if !coeff.denom().is_one() {
        bottom.insert(0, convert::rational_expr(&BigRational::from_integer(coeff.denom().clone())));
    }
    let numerator = convert::signed_product(top, negative);
    let factored = match multiply(bottom) {
        Some(d) => Expr::binary(BinaryOp::Div, numerator, d),
        None => numerator,
    };
    Ok((factored, proven))
}

/// Tar faktorene som er tall, ut av `factors` og gir produktet av dem.
fn constants(factors: &mut Factors, gens: &Gens) -> BigRational {
    let mut product = BigRational::one();
    factors.retain(|(f, m)| match f.to_node(gens).as_num() {
        Some(r) if r.numer().sign() != num_bigint::Sign::NoSign => {
            product *= num_traits::pow(r.clone(), *m as usize);
            false
        }
        _ => true,
    });
    product
}

fn factor_arguments(node: &Node) -> Node {
    match node {
        Node::Func(..) => node.clone(),
        _ => node.map(&mut |c| factor_arguments(c)),
    }
}

/// Faktorene i telleren (uten multiplisitet), brukt av likningsløseren.
pub(crate) fn numerator_factors(node: &Node) -> Result<(Vec<Node>, bool)> {
    let (rat, gens) = mpoly::rational_form(node, true)?;
    if rat.n.is_zero() {
        return Ok((Vec::new(), true));
    }
    let (_, factors) = factor_mpoly(&rat.n)?;
    Ok((factors.into_iter().map(|(f, _)| f.to_node(&gens)).collect(), false))
}

/// Nevneren i brøkformen av uttrykket.
pub(crate) fn denominator(node: &Node) -> Result<Node> {
    let (rat, gens) = mpoly::rational_form(node, true)?;
    Ok(if rat.d == MPoly::one() { node::n(1) } else { rat.d.to_node(&gens) })
}
