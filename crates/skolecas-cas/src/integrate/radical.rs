//! `sqrt(g)` der `g` er kvadratet av en rasjonal funksjon blir `abs(h)`. Det gjør buelengde og
//! rotasjonsflater eksakte når `1 + f'(x)^2` er et fullstendig kvadrat. Fortegnet på `h` avgjøres
//! senere av `abs::split` (bestemt integral); uten kjent fortegn blir `abs(h)` stående.

use super::*;
use crate::mpoly::{self, Gens};
use num_traits::One;

/// `h` slik at `g = h^2`, med `h` som brøk av polynomer. `None` når `g` ikke er et fullstendig
/// kvadrat av en rasjonal funksjon.
fn root_of(g: &Node) -> Option<Node> {
    let mut gens = Gens::new(false);
    gens.seed(g);
    let rat = mpoly::to_rat(g, &mut gens).ok()?.cancel().ok()?;
    let n = rat.n.sqrt()?;
    let d = rat.d.sqrt()?;
    Some(node::mul(vec![n.to_node(&gens), node::pow(d.to_node(&gens), node::n(-1))]))
}

/// `f` med hvert `sqrt(g)` der `g` avhenger av `x` og er et fullstendig kvadrat erstattet med
/// `abs(h)`. `None` når ingenting ble endret.
pub(super) fn square_roots(f: &Node, x: &str) -> Option<Node> {
    fn walk(f: &Node, x: &str, changed: &mut bool) -> Node {
        let f = f.map(&mut |c| walk(c, x, changed));
        if let Node::Pow(b, e) = &f
            && **e == node::ratio(1, 2)
            && b.depends_on(x)
            && !matches!(**b, Node::Num(_))
            && b.size() <= 200
            && let Some(h) = root_of(b)
        {
            *changed = true;
            return func1("abs", h);
        }
        f
    }
    let mut changed = false;
    let out = walk(f, x, &mut changed);
    changed.then_some(out)
}

/// Rottegn som potens, slik at tabellen tar dem: `sqrt(x^3)` er `x^(3/2)` (begge er definert
/// for `x ≥ 0`), `(x^2)^(1/3)` er `x^(2/3)` (reell tredjerot) og `abs(x)^(2/3)` er `x^(2/3)`
/// (partall i telleren). `None` når ingenting ble endret.
pub(super) fn root_powers(f: &Node, x: &str) -> Option<Node> {
    fn walk(f: &Node, x: &str, changed: &mut bool) -> Node {
        let f = f.map(&mut |c| walk(c, x, changed));
        if let Node::Pow(b, e) = &f
            && let Some(r) = e.as_num()
            && !r.is_integer()
            && b.depends_on(x)
        {
            let odd_denominator = r.denom().bit(0);
            // `(c^n)^r`: odde `n` med nevner 2, eller en hvilken som helst `n` med odde nevner.
            if let Node::Pow(c, n) = &**b
                && let Some(n) = n.as_num().filter(|n| n.is_integer())
                && (odd_denominator || n.numer().bit(0))
            {
                *changed = true;
                return node::pow((**c).clone(), node::num(n * r));
            }
            // `abs(c)^(p/q)` med `p` partall og `q` odde er `c^(p/q)`.
            if let Node::Func(name, args) = &**b
                && name == "abs"
                && let [c] = args.as_slice()
                && odd_denominator
                && !r.numer().bit(0)
            {
                *changed = true;
                return node::pow(c.clone(), node::num(r.clone()));
            }
        }
        f
    }
    let mut changed = false;
    let out = walk(f, x, &mut changed);
    changed.then_some(out)
}

/// `sqrt(g)` der `g` er et polynom i `x` med en kvadratfaktor: `sqrt(h²·k)` blir `abs(h)·sqrt(k)`
/// (`sqrt(x² − 3x⁴)` blir `abs(x)·sqrt(1 − 3x²)`). `None` når ingenting ble endret.
pub(super) fn square_factors(f: &Node, x: &str) -> Option<Node> {
    fn walk(f: &Node, xs: &Node, x: &str, changed: &mut bool) -> Node {
        let f = f.map(&mut |c| walk(c, xs, x, changed));
        if let Node::Pow(b, e) = &f
            && **e == node::ratio(1, 2)
            && b.depends_on(x)
            && b.size() <= 200
            && let Some(g) = UPoly::of(b, xs)
            && g.degree() >= 2
        {
            let mut h = UPoly::constant(BigRational::one());
            for (factor, multiplicity) in g.square_free() {
                for _ in 0..multiplicity / 2 {
                    h = h.mul(&factor);
                }
            }
            if h.degree() > 0
                && let Some(k) = g.exact_div(&h.mul(&h))
            {
                *changed = true;
                return node::mul(vec![func1("abs", h.to_node(xs)), node::sqrt(k.to_node(xs))]);
            }
        }
        f
    }
    let mut changed = false;
    let out = walk(f, &node::sym(x), x, &mut changed);
    changed.then_some(out)
}
