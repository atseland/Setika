//! Likninger med `nCr(n, 2)` og `nPr(n, 2)`: for et fast antall valgte er de polynomer i den ukjente,
//! så løsningene finnes eksakt og prøves mot at tallene er hele og ikke negative (#267).

use super::*;

/// Største antall valgte som skrives ut som et produkt.
const MAX_CHOSEN: i64 = 20;

/// `n` med de tellende funksjonene av `var` skrevet som produkter. Argumentene som må være hele tall
/// fra null, samles i `whole`. `None` når en av dem ikke er et polynom.
fn as_products(n: &Node, var: &str, whole: &mut Vec<Node>) -> Option<Node> {
    if !n.depends_on(var) {
        return Some(n.clone());
    }
    if let Node::Func(name, args) = n {
        let [from, chosen] = args.as_slice() else { return None };
        let ordered = name == "nPr";
        if !ordered && !matches!(name.as_str(), "nCr" | "binom") {
            return None;
        }
        let k = chosen.as_num().filter(|k| k.is_integer())?.to_i64()?;
        if k > MAX_CHOSEN || !rational_in(from, var) {
            return None;
        }
        whole.push(from.clone());
        if k < 0 {
            return Some(node::n(0));
        }
        let factors = (0..k).map(|i| {
            let factor = node::add(vec![from.clone(), node::n(-i)]);
            if ordered { factor } else { node::div(factor, node::n(i + 1)) }
        });
        return Some(node::mul(factors.collect()));
    }
    let children: Option<Vec<Node>> =
        n.children().iter().map(|c| as_products(c, var, whole)).collect();
    let mut children = children?.into_iter();
    match n {
        Node::Sym(_) => Some(n.clone()),
        Node::Add(_) => Some(node::add(children.collect())),
        Node::Mul(_) => Some(node::mul(children.collect())),
        Node::Pow(..) => Some(node::pow(children.next()?, children.next()?)),
        _ => None,
    }
}

/// Er verdien et helt tall fra null? `None` når det ikke er avgjort.
fn countable(value: &Node) -> Option<bool> {
    let value = simplify(value).ok()?;
    if let Some(r) = value.as_num() {
        return Some(r.is_integer() && !r.is_negative());
    }
    let v = numeric::value(&value)?;
    (v < -1e-6 || (v - v.round()).abs() > 1e-6).then_some(false)
}

/// Løsningene av `p` når den har slike funksjoner av `var` og ellers er rasjonal. `None` når den
/// andre veien får prøve.
pub(super) fn counted(p: &Prepared, var: &str) -> Option<Result<Roots>> {
    let mut whole = Vec::new();
    let f = as_products(&p.f, var, &mut whole)?;
    if whole.is_empty() || !rational_in(&f, var) || p.f.symbols().iter().any(|s| s != var) {
        return None;
    }
    let found = match simplify::is_zero(&f) {
        true => return Some(unsupported(msg!("cas.holdsWhereCounted", name = var))),
        false => equation(&convert::to_expr(&f).ok()?, var, Domain::Real).ok()?,
    };
    if found.all {
        return None;
    }
    let mut list = Vec::new();
    for root in found.list {
        let counts = whole.iter().map(|n| countable(&n.subs(var, &root.value)));
        // Er ett av tallene avgjort som umulig, er roten ute, uansett de andre.
        let counts: Vec<Option<bool>> = counts.collect();
        if counts.contains(&Some(false)) {
            continue;
        }
        if counts.contains(&None) || root.param.is_some() {
            return None;
        }
        if p.conditions.iter().all(|c| c.holds(var, &root)) {
            list.push(root);
        }
    }
    Some(Ok(Roots::of(list)))
}
