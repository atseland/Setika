//! Definisjonsmengden som funksjonen eier: `f(x) := x^2, 0 <= x < 5`. Alle skrivemåter leses til
//! samme form her, så resten av systemet bare ser ulikheter om parameteren.
//!
//! - ulikheter: `0 <= x < 5`, `x > 3`, `3 < x`
//! - intervall: `x ∈ [0, 5⟩` (`[` `]` er lukket, `⟨` `⟩` er åpen)
//! - navn: `D_f = [0, 5⟩`
//!
//! Den lagrede formen ([`normalize`]) er `a <= x < b` med to grenser (en kjede av to ulikheter) eller
//! `x >= a` / `x <= b` med én. [`bounds`] leser den (og de andre skrivemåtene av ulikheter) tilbake.
//! `x != 2` lagres som to biter med samme formel, og vises som skrevet ([`shown_pieces`]).
//!
//! En følge er bare definert for hele tall. Kravet står i mengden som et ledd for seg ([`whole`]), så
//! det følger med til alt som bygger på følgen (`b(n) := a(n)^2`), slik grensene gjør.

use std::borrow::Cow;

use crate::{BinaryOp, BindVar, Constant, Env, Expr, Piece, RelOp, UnaryOp, eval_f64};

/// Avrundingen et leddnummer regnet med flyttall kan ha, relativt til størrelsen.
const WHOLE_TOLERANCE: f64 = 1e-9;

/// Én ende av definisjonsmengden. Grensen er et uttrykk (`e`, `sqrt(2)`, `pi/2` eller et navn).
#[derive(Debug, Clone, PartialEq)]
pub struct Bound {
    pub value: Expr,
    pub closed: bool,
}

/// Endene av definisjonsmengden. En ende som mangler, er uendelig.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Bounds {
    pub lower: Option<Bound>,
    pub upper: Option<Bound>,
    /// Uttrykkene i parameteren som må være hele tall (`n` i en følge). Tom for en vanlig funksjon.
    pub whole: Vec<Whole>,
}

/// Et uttrykk i parameteren som må være et helt tall.
#[derive(Debug, Clone, PartialEq)]
pub struct Whole {
    pub param: String,
    pub value: Expr,
}

/// Uttrykkene som må være hele tall i minst én av de to mengdene: i snittet gjelder alle kravene.
pub fn both_whole(a: &Bounds, b: &Bounds) -> Vec<Whole> {
    let new = b.whole.iter().filter(|w| !a.whole.contains(w));
    a.whole.iter().chain(new).cloned().collect()
}

/// Kravet om at `value` er et helt tall, som ledd i en definisjonsmengde. `floor(n) >= n` gjelder
/// for de hele tallene og ingen andre, så leddet kan settes inn i og avgjøres som en ulikhet.
pub fn whole(value: Expr) -> Expr {
    Expr::relation(RelOp::Ge, Expr::call("floor", vec![value.clone()]), value)
}

/// Uttrykket som må være et helt tall, når `leaf` er et krav fra [`whole`].
pub fn as_whole(leaf: &Expr) -> Option<&Expr> {
    match leaf {
        Expr::Relation { op: RelOp::Ge, lhs, rhs } => match &**lhs {
            Expr::Call { name, args }
                if name == "floor" && args.as_slice() == [(**rhs).clone()] =>
            {
                Some(rhs)
            }
            _ => None,
        },
        _ => None,
    }
}

/// Mengden delt i ulikhetene (`None` uten noen) og uttrykkene som må være hele tall.
pub fn split_whole(domain: &Expr) -> (Option<Expr>, Vec<Expr>) {
    let mut all = Vec::new();
    leaves(domain, &mut all);
    let found: Vec<Expr> = all.iter().filter_map(|l| as_whole(l).cloned()).collect();
    if found.is_empty() {
        return (Some(domain.clone()), found);
    }
    let rest = all.into_iter().filter(|l| as_whole(l).is_none()).cloned();
    (rest.reduce(|a, b| Expr::binary(BinaryOp::And, a, b)), found)
}

/// Mengden slik den vises: at variabelen i en følge er et helt tall, er underforstått. Gjelder
/// kravet et uttrykk (`2n` i `a(2n)`), står det. `None` når det ikke er noe igjen å vise.
pub fn visible(domain: &Expr) -> Option<Expr> {
    let (rest, found) = split_whole(domain);
    let told = found.into_iter().filter(|v| !matches!(v, Expr::Symbol(_))).map(whole);
    rest.into_iter().chain(told).reduce(|a, b| Expr::binary(BinaryOp::And, a, b))
}

/// Er mengden bare hele tall, som i en følge?
pub fn needs_whole(domain: &Expr) -> bool {
    let mut all = Vec::new();
    leaves(domain, &mut all);
    all.iter().any(|l| as_whole(l).is_some())
}

impl Bounds {
    /// Det lukkede intervallet `[from, to]`.
    pub fn closed(from: Expr, to: Expr) -> Self {
        let end = |value| Some(Bound { value, closed: true });
        Bounds { lower: end(from), upper: end(to), whole: Vec::new() }
    }
}

/// Hvorfor en definisjonsmengde ikke kan leses.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Problem {
    /// Ulikheten handler om dette symbolet i stedet for parameteren.
    Variable(String),
    /// Formen er ikke en nedre og/eller øvre grense på parameteren.
    Shape,
}

fn flip(op: RelOp) -> RelOp {
    match op {
        RelOp::Lt => RelOp::Gt,
        RelOp::Le => RelOp::Ge,
        RelOp::Gt => RelOp::Lt,
        RelOp::Ge => RelOp::Le,
        RelOp::Ne => RelOp::Ne,
    }
}

fn leaves<'a>(e: &'a Expr, out: &mut Vec<&'a Expr>) {
    match e {
        Expr::Binary { op: BinaryOp::And, lhs, rhs } => {
            leaves(lhs, out);
            leaves(rhs, out);
        }
        other => out.push(other),
    }
}

/// Er uttrykket (en ulikhet eller en kjede av dem) en betingelse om et symbol? Brukes til å avgjøre
/// om teksten etter kommaet er ment som en definisjonsmengde.
pub fn is_relations(e: &Expr) -> bool {
    let mut all = Vec::new();
    leaves(e, &mut all);
    all.iter().all(|l| matches!(l, Expr::Relation { .. }))
}

fn is_infinite(e: &Expr) -> Option<bool> {
    match e {
        Expr::Constant(Constant::Infinity) => Some(true),
        Expr::Unary { op: UnaryOp::Neg, expr } => match **expr {
            Expr::Constant(Constant::Infinity) => Some(false),
            _ => None,
        },
        _ => None,
    }
}

/// Endene i `domain` for parameteren `param`.
pub fn bounds(domain: &Expr, param: &str) -> Result<Bounds, Problem> {
    let mut found = Bounds::default();
    let mut all = Vec::new();
    leaves(domain, &mut all);
    for leaf in all {
        if let Some(value) = as_whole(leaf) {
            if let Some(other) = value.free_symbols().iter().find(|s| *s != param) {
                return Err(Problem::Variable(other.clone()));
            }
            let new = Whole { param: param.to_owned(), value: value.clone() };
            if !found.whole.contains(&new) {
                found.whole.push(new);
            }
            continue;
        }
        let Expr::Relation { op, lhs, rhs } = leaf else { return Err(Problem::Shape) };
        let (symbol, op, other) = match (&**lhs, &**rhs) {
            (Expr::Symbol(s), o) => (s, *op, o),
            (o, Expr::Symbol(s)) => (s, flip(*op), o),
            _ => return Err(Problem::Shape),
        };
        if symbol != param {
            return Err(Problem::Variable(symbol.clone()));
        }
        if other.mentions(param) || op == RelOp::Ne {
            return Err(Problem::Shape);
        }
        let lower = matches!(op, RelOp::Gt | RelOp::Ge);
        let closed = matches!(op, RelOp::Ge | RelOp::Le);
        // `x < ∞` og `x > -∞` sier ingenting.
        match (is_infinite(other), lower) {
            (Some(true), false) | (Some(false), true) => continue,
            (Some(_), _) => return Err(Problem::Shape),
            (None, _) => {}
        }
        let slot = if lower { &mut found.lower } else { &mut found.upper };
        if slot.is_some() {
            return Err(Problem::Shape);
        }
        *slot = Some(Bound { value: other.clone(), closed });
    }
    Ok(found)
}

impl Bounds {
    /// Ulikhetene i lagret form, og så kravene om hele tall. `None` når det ikke er noen av delene.
    pub fn to_expr(&self, param: &str) -> Option<Expr> {
        let whole = self.whole.iter().map(|w| whole(w.value.clone()));
        self.interval(param)
            .into_iter()
            .chain(whole)
            .reduce(|a, b| Expr::binary(BinaryOp::And, a, b))
    }

    fn interval(&self, param: &str) -> Option<Expr> {
        let x = || Expr::symbol(param);
        let rel = |op, lhs, rhs| Expr::relation(op, lhs, rhs);
        let low_op = |b: &Bound| if b.closed { RelOp::Le } else { RelOp::Lt };
        match (&self.lower, &self.upper) {
            (None, None) => None,
            (Some(l), None) => Some(rel(flip(low_op(l)), x(), l.value.clone())),
            (None, Some(u)) => Some(rel(low_op(u), x(), u.value.clone())),
            (Some(l), Some(u)) => Some(Expr::binary(
                BinaryOp::And,
                rel(low_op(l), l.value.clone(), x()),
                rel(low_op(u), x(), u.value.clone()),
            )),
        }
    }

    /// Deler de to mengdene noen verdi? `None` når en grense ikke er et tall under `env`
    /// (en ukjent som `k` i `x < k`): da kan det ikke avgjøres.
    #[expect(clippy::float_cmp, reason = "like endepunkter")]
    pub fn overlaps(&self, other: &Bounds, env: &dyn Env) -> Option<bool> {
        let value = |b: &Option<Bound>| match b {
            None => Some(None),
            Some(b) => {
                eval_f64(&b.value, env).ok().filter(|v| !v.is_nan()).map(|v| Some((v, b.closed)))
            }
        };
        // Av to nedre grenser gjelder den største, av to øvre den minste; er de like, er punktet med
        // bare hvis begge er lukket.
        let merge = |a: Option<(f64, bool)>, b: Option<(f64, bool)>, lower: bool| match (a, b) {
            (Some((x, cx)), Some((y, cy))) => Some(if x == y {
                (x, cx && cy)
            } else if (x > y) == lower {
                (x, cx)
            } else {
                (y, cy)
            }),
            (one, None) | (None, one) => one,
        };
        let lower = merge(value(&self.lower)?, value(&other.lower)?, true);
        let upper = merge(value(&self.upper)?, value(&other.upper)?, false);
        Some(match (lower, upper) {
            (Some((l, lc)), Some((u, uc))) => l < u || (l == u && lc && uc),
            _ => true,
        })
    }

    /// Er `x` i mengden? Grenser som ikke kan regnes ut under `env`, gir `None`.
    pub fn admits(&self, x: f64, env: &dyn Env) -> Option<bool> {
        let value = |b: &Bound| eval_f64(&b.value, env).ok().filter(|v| !v.is_nan());
        let mut inside = true;
        if let Some(l) = &self.lower {
            let v = value(l)?;
            inside &= if l.closed { x >= v } else { x > v };
        }
        if let Some(u) = &self.upper {
            let v = value(u)?;
            inside &= if u.closed { x <= v } else { x < v };
        }
        for w in &self.whole {
            let at = BindVar { name: &w.param, value: x, parent: env };
            let v = eval_f64(&w.value, &at).ok().filter(|v| !v.is_nan())?;
            inside &= (v - v.round()).abs() <= WHOLE_TOLERANCE * v.abs().max(1.0);
        }
        Some(inside)
    }
}

/// Betingelsen som bare ett punkt oppfyller (`1 <= x <= 1`), vist `x = 1`: parameteren og verdien.
pub(crate) fn single_point(domain: &Expr) -> Option<(&Expr, &Expr)> {
    let Expr::Binary { op: BinaryOp::And, lhs, rhs } = domain else { return None };
    match (&**lhs, &**rhs) {
        (
            Expr::Relation { op: RelOp::Le, lhs: from, rhs: x },
            Expr::Relation { op: RelOp::Le, lhs: again, rhs: to },
        ) if x == again && from == to => Some((x, to)),
        _ => None,
    }
}

/// Bitene slik de vises: samme verdi like under og like over et punkt er én bit, `x ≠ 2`.
pub(crate) fn shown_pieces(pieces: &[Piece]) -> Cow<'_, [Piece]> {
    if pieces.len() < 2 {
        return Cow::Borrowed(pieces);
    }
    let mut out: Vec<Piece> = Vec::with_capacity(pieces.len());
    for piece in pieces {
        match out.last_mut() {
            Some(last) if last.value == piece.value => match beside(last, piece) {
                Some(condition) => last.condition = Some(condition),
                None => out.push(piece.clone()),
            },
            _ => out.push(piece.clone()),
        }
    }
    Cow::Owned(out)
}

/// Bitene med vilkårene som et utsagn om én verdi: `x = 1` for `1 <= x <= 1`, og `x ≠ 2` for bitene
/// på hver side av 2.
pub fn statement_pieces(pieces: &[Piece]) -> Vec<Piece> {
    let shown = shown_pieces(pieces);
    let one = |p: &Piece| match p.condition.as_ref().and_then(single_point) {
        Some((x, at)) => Piece::new(p.value.clone(), Some(Expr::equation(x.clone(), at.clone()))),
        None => p.clone(),
    };
    shown.iter().map(one).collect()
}

/// `x ≠ a` når `under` gjelder for `x < a` og `over` for `x > a`.
fn beside(under: &Piece, over: &Piece) -> Option<Expr> {
    match (under.condition.as_ref()?, over.condition.as_ref()?) {
        (
            Expr::Relation { op: RelOp::Lt, lhs: x, rhs: a },
            Expr::Relation { op: RelOp::Gt, lhs: again, rhs: b },
        ) if x == again && a == b => Some(Expr::relation(RelOp::Ne, (**x).clone(), (**a).clone())),
        _ => None,
    }
}

/// Definisjonsmengden som tekst, `0 <= x < 5`.
pub fn text(domain: &Expr) -> String {
    crate::text::domain_text(domain)
}

/// Ulikhetene i `domain` skrevet i den lagrede formen.
pub fn normalize(domain: &Expr, param: &str) -> Result<Expr, Problem> {
    bounds(domain, param)?.to_expr(param).ok_or(Problem::Shape)
}

/// `x ∈ I` og `D_f = I` for et intervall `I`: ulikhetene om `param`.
pub fn from_interval(interval: &Expr, param: &str) -> Result<Expr, Problem> {
    let Expr::Interval { start, end, start_closed, end_closed } = interval else {
        return Err(Problem::Shape);
    };
    let mut found = Bounds::default();
    if is_infinite(start) != Some(false) {
        found.lower = Some(Bound { value: (**start).clone(), closed: *start_closed });
    }
    if is_infinite(end) != Some(true) {
        found.upper = Some(Bound { value: (**end).clone(), closed: *end_closed });
    }
    // Hele tallinja er ingen begrensning, men er likevel en skrivemåte som skal leses.
    found.to_expr(param).ok_or(Problem::Shape)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{EmptyEnv, parse};

    fn read(text: &str) -> Bounds {
        bounds(&parse(text).unwrap(), "x").unwrap()
    }

    #[test]
    fn inequalities_in_both_orders_are_the_same_domain() {
        assert_eq!(read("0 <= x < 5"), read("x >= 0 and x < 5"));
        assert_eq!(read("x > 3"), read("3 < x"));
        let b = read("0 < x < e");
        assert!(!b.lower.as_ref().unwrap().closed && !b.upper.as_ref().unwrap().closed);
        assert_eq!(b.admits(2.0, &EmptyEnv), Some(true));
        assert_eq!(b.admits(0.0, &EmptyEnv), Some(false));
        assert_eq!(b.admits(3.0, &EmptyEnv), Some(false));
    }

    #[test]
    fn closed_ends_are_admitted_and_open_ends_are_not() {
        let b = read("0 <= x < 5");
        assert_eq!(b.admits(0.0, &EmptyEnv), Some(true));
        assert_eq!(b.admits(5.0, &EmptyEnv), Some(false));
    }

    #[test]
    fn other_symbols_and_shapes_are_problems() {
        assert_eq!(bounds(&parse("y > 3").unwrap(), "x"), Err(Problem::Variable("y".into())));
        assert_eq!(bounds(&parse("x != 3").unwrap(), "x"), Err(Problem::Shape));
        assert_eq!(bounds(&parse("x > 1 and x > 2").unwrap(), "x"), Err(Problem::Shape));
    }

    #[test]
    fn whole_numbers_are_a_part_of_the_domain() {
        let n = || Expr::symbol("x");
        let domain = Expr::binary(BinaryOp::And, parse("x >= 1").unwrap(), whole(n()));
        let b = bounds(&domain, "x").unwrap();
        assert_eq!(b.admits(3.0, &EmptyEnv), Some(true));
        assert_eq!(b.admits(3.0 + 1e-12, &EmptyEnv), Some(true));
        assert_eq!(b.admits(3.5, &EmptyEnv), Some(false));
        assert_eq!(b.admits(0.0, &EmptyEnv), Some(false));
        assert_eq!(b.to_expr("x"), Some(domain.clone()));
        assert_eq!(split_whole(&domain), (parse("x >= 1").ok(), vec![n()]));
        assert!(needs_whole(&domain) && !needs_whole(&parse("x >= 1").unwrap()));
        // Kravet kan gjelde et uttrykk i parameteren: `a(2x)` har hele tall for x = 1/2.
        let twice = bounds(&whole(parse("2*x").unwrap()), "x").unwrap();
        assert_eq!(twice.admits(1.5, &EmptyEnv), Some(true));
        assert_eq!(twice.admits(1.25, &EmptyEnv), Some(false));
        assert_eq!(bounds(&whole(Expr::symbol("k")), "x"), Err(Problem::Variable("k".into())));
    }

    #[test]
    fn the_stored_form_reads_back_to_itself() {
        for text in ["0 <= x < 5", "x >= 3", "x < 2", "0 < x < e"] {
            let stored = normalize(&parse(text).unwrap(), "x").unwrap();
            assert_eq!(normalize(&stored, "x").unwrap(), stored, "{text}");
        }
    }
}
