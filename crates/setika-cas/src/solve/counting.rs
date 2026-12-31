//! Likninger med `nCr(n, 2)` og `nPr(n, 2)`: for et fast antall valgte er de polynomer i den ukjente,
//! så løsningene finnes eksakt og prøves mot at tallene er hele og ikke negative (#267).

use super::*;

/// Største antall valgte som skrives ut som et produkt.
const MAX_CHOSEN: i64 = 20;

/// `n` med de tellende funksjonene av `var` skrevet som produkter. `counts` blir sann når
/// det er noen. `None` når en av dem ikke er et polynom.
fn as_products(n: &Node, var: &str, counts: &mut bool) -> Option<Node> {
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
        *counts = true;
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
        n.children().iter().map(|c| as_products(c, var, counts)).collect();
    let mut children = children?.into_iter();
    match n {
        Node::Sym(_) => Some(n.clone()),
        Node::Add(_) => Some(node::add(children.collect())),
        Node::Mul(_) => Some(node::mul(children.collect())),
        Node::Pow(..) => Some(node::pow(children.next()?, children.next()?)),
        _ => None,
    }
}

/// Argumentene som må være hele tall fra null (`n` i `nCr(n, k)`), og de som må være hele tall (`k`),
/// i likningen slik den er skrevet: et ledd som er forkortet bort, krever dem fortsatt (#271).
#[derive(Default)]
pub(super) struct Counted {
    from: Vec<Node>,
    chosen: Vec<Node>,
}

impl Counted {
    pub(super) fn of(expr: &Expr, var: &str) -> Result<Self> {
        let mut found = Counted::default();
        found.collect(expr, var)?;
        Ok(found)
    }

    fn collect(&mut self, e: &Expr, var: &str) -> Result<()> {
        if let Expr::Call { name, args } = e
            && matches!(name.as_str(), "nCr" | "nPr" | "binom")
            && let [from, chosen] = args.as_slice()
        {
            for (list, argument) in [(&mut self.from, from), (&mut self.chosen, chosen)] {
                let argument = convert::from_expr(argument)?;
                if argument.depends_on(var) {
                    list.push(argument);
                }
            }
        }
        if let Expr::Call { name, args } = e
            && matches!(name.as_str(), "gcd" | "lcm")
        {
            for argument in args {
                let argument = convert::from_expr(argument)?;
                if argument.depends_on(var) {
                    self.chosen.push(argument);
                }
            }
        }
        e.children().into_iter().try_for_each(|child| self.collect(child, var))
    }

    pub(super) fn is_empty(&self) -> bool {
        self.from.is_empty() && self.chosen.is_empty()
    }

    /// Likningen stemmer overalt der begge sidene er definert, og det er bare i hele tall.
    pub(super) fn holds_everywhere(var: &str) -> CasError {
        CasError::Unsupported(msg!("cas.holdsWhereCounted", name = var))
    }

    /// Oppfyller en løsning skrevet som uttrykk kravene? `None` når det ikke er avgjort.
    fn holds(&self, values: &[(String, Expr)]) -> Result<Option<bool>> {
        let mut decided = Some(true);
        for (list, least) in [(&self.from, true), (&self.chosen, false)] {
            for n in list {
                let mut at = n.clone();
                for (name, value) in values {
                    at = at.subs(name, &convert::from_expr(value)?);
                }
                match countable(&at, least) {
                    Some(true) => {}
                    Some(false) => return Ok(Some(false)),
                    None => decided = None,
                }
            }
        }
        Ok(decided)
    }

    /// Løsningene der tallene kan telles. `None` når en av dem ikke er avgjort.
    pub(super) fn admits(&self, roots: Vec<Root>, var: &str) -> Option<Vec<Root>> {
        let mut kept = Vec::new();
        for root in roots {
            let at = |n: &Node, least: bool| countable(&n.subs(var, &root.value), least);
            let from = self.from.iter().map(|n| at(n, true));
            let counts: Vec<_> = from.chain(self.chosen.iter().map(|n| at(n, false))).collect();
            // Er ett av tallene avgjort som umulig, er roten ute, uansett de andre.
            if counts.contains(&Some(false)) {
                continue;
            }
            if counts.contains(&None) || root.param.is_some() && !self.is_empty() {
                return None;
            }
            kept.push(root);
        }
        Some(kept)
    }
}

/// Løsningene av `written`, som er en likning, en ulikhet eller flere, prøvd mot kravet om hele tall
/// slik det er skrevet, også når leddet er forkortet bort på veien. Et svar som gjelder for alle tall
/// i et intervall, og et ledd med ukjent antall, lar seg ikke gi: da blir det en feil.
pub(crate) fn counted(written: &Expr, found: Vec<Solution>) -> Result<Vec<Solution>> {
    let unknowns: BTreeSet<String> = found
        .iter()
        .flat_map(|s| match s {
            Solution::Values { values, .. } => values.iter().map(|(v, _)| v.clone()).collect(),
            Solution::Interval { var, .. } => vec![var.clone()],
            Solution::All { vars } => vars.clone(),
        })
        .collect();
    let mut counted = Counted::default();
    for var in &unknowns {
        counted.collect(written, var)?;
    }
    if counted.is_empty() {
        return Ok(found);
    }
    let mut kept = Vec::new();
    for solution in found {
        let Solution::Values { values, .. } = &solution else {
            return match (written, unknowns.first()) {
                (Expr::Equation { .. }, Some(var)) => Err(Counted::holds_everywhere(var)),
                _ => unsupported(msg!("cas.countedSpan")),
            };
        };
        match counted.holds(values)? {
            Some(true) => kept.push(solution),
            // I `a eller b` gjelder kravet bare den siden det står på.
            Some(false) if !has_or(written) => {}
            Some(false) | None => return Err(CasError::CannotSolve),
        }
    }
    Ok(kept)
}

/// Nullpunktene til `written`, prøvd som i [`counted`].
pub(crate) fn counted_roots(written: &Expr, var: &str, found: Vec<Root>) -> Result<Vec<Root>> {
    Counted::of(written, var)?.admits(found, var).ok_or(CasError::CannotSolve)
}

/// Gir `values` et tall `written` ikke kan telle, som 5/2 i `nCr(n, 2)`?
pub(crate) fn uncountable(written: &Expr, values: &[(String, Expr)]) -> bool {
    let mut counted = Counted::default();
    values.iter().all(|(var, _)| counted.collect(written, var).is_ok())
        && matches!(counted.holds(values), Ok(Some(false)))
}

/// Krever `written` hele tall et sted `answer` ikke gjør det? `nCr(n, 2) - nCr(n, 2) + n` er bare
/// definert for hele tall, men forenkles til `n`.
pub fn loses_count(written: &Expr, answer: &Expr) -> bool {
    written.free_symbols().iter().any(|var| {
        let (Ok(before), Ok(after)) = (Counted::of(written, var), Counted::of(answer, var)) else {
            return false;
        };
        let missing = |a: &[Node], b: &[Node]| a.iter().any(|n| !b.contains(n));
        missing(&before.from, &after.from) || missing(&before.chosen, &after.chosen)
    })
}

fn has_or(e: &Expr) -> bool {
    matches!(e, Expr::Binary { op: BinaryOp::Or, .. }) || e.children().into_iter().any(has_or)
}

/// Er verdien et helt tall, og fra null når `least` er sant? `None` når det ikke er avgjort.
fn countable(value: &Node, least: bool) -> Option<bool> {
    let value = simplify(value).ok()?;
    if let Some(r) = value.as_num() {
        return Some(r.is_integer() && !(least && r.is_negative()));
    }
    let v = numeric::value(&value)?;
    (least && v < -1e-6 || (v - v.round()).abs() > 1e-6).then_some(false)
}

/// Løsningene av `p` når den har slike funksjoner av `var` og ellers er rasjonal. `None` når den
/// andre veien får prøve.
pub(super) fn solved(p: &Prepared, counted: &Counted, var: &str) -> Option<Result<Roots>> {
    let mut counts = false;
    let f = as_products(&p.f, var, &mut counts)?;
    if !counts || !rational_in(&f, var) || p.f.symbols().iter().any(|s| s != var) {
        return None;
    }
    if simplify::is_zero(&f) {
        return Some(Err(Counted::holds_everywhere(var)));
    }
    let found = equation(&convert::to_expr(&f).ok()?, var, Domain::Real).ok()?;
    if found.all {
        return None;
    }
    let mut list = counted.admits(found.list, var)?;
    list.retain(|root| p.conditions.iter().all(|c| c.holds(var, root)));
    Some(Ok(Roots::of(list)))
}
