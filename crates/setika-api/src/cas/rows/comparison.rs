//! Hvilke tall en sammenligning avgjøres med: de eksakte, eller tallene slik de vises når de bare
//! finnes som sifre. Hvert delutsagn avgjøres for seg ([`Checked`]), så en fordeling i det ene ikke
//! runder av tallene i det andre, og regelen er den samme for et tall skrevet inn, et navn og `$n`.
//! Eier ikke utregningen (`run`) eller hvilke rader som er tilnærmet (`compute`).

use super::references::placeholder;
use crate::cas::engine;
use setika_expr::{BinaryOp, Expr, RelOp, UnaryOp};

/// Sifrene ulikhetene leses med når tallet er tilnærmet: støyen i utregningen er bak dem, og
/// forskjeller eleven kan se, foran.
const RELIABLE_DIGITS: u8 = 12;

/// Hva tallene i et utsagn bygger på. Ordnet: det svakeste gjelder.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Basis {
    #[default]
    Exact,
    /// En fordeling: tallet finnes bare som sifre, men alle sifrene er riktige. Likhet leses med
    /// sifrene som vises, ulikhet med alle, så `p < 1` er sann når `p` bare vises som 1.
    Digits,
    /// Regnet tilnærmet av motoren: de siste sifrene er støy, så ulikheter leses uten dem.
    Computed,
    /// Et tall som er rundet av (`Numerisk(1/3)`) eller målt i figuren: bare sifrene som vises.
    Rounded,
}

/// Et utsagn uten ukjente, avgjort.
pub(super) enum Checked {
    Not(Box<Checked>),
    Both(BinaryOp, Box<Checked>, Box<Checked>),
    One(Leaf),
}

pub(super) struct Leaf {
    /// Sann eller usann med tallene fra hver [`Basis`].
    truths: [bool; 4],
    /// To tall er funnet like, noe tilnærmede tall aldri kan vise helt.
    meets: bool,
    /// Det som er tilnærmet i det som er skrevet i utsagnet selv.
    own: Basis,
    /// Navnene utsagnet leser.
    used: Vec<String>,
    /// Radene det viser til. `None`: ikke kjent, så alle radene raden viser til, teller.
    refs: Option<Vec<usize>>,
    /// Utsagnet er bare dette navnet (`t`, `$1`), som alt kan være avgjort i raden sin.
    name: Option<String>,
}

/// Et utsagn regnet ut av motoren: svaret, hva det bygger på, og navnene det leser.
pub(super) struct Computed {
    pub(super) answer: Expr,
    pub(super) own: Basis,
    pub(super) used: Vec<String>,
}

impl Checked {
    /// `question` avgjort. `compute` regner ut et delutsagn, og `written` er det samme utsagnet med
    /// `$n` som plassholdere. `None` når noe i det ikke kan avgjøres.
    pub(super) fn new(
        question: &Expr,
        written: Option<&Expr>,
        compute: &dyn Fn(&Expr) -> Option<Computed>,
    ) -> Option<Checked> {
        match (question, written) {
            (Expr::Unary { op: UnaryOp::Not, expr }, _) => {
                let written = match written {
                    Some(Expr::Unary { op: UnaryOp::Not, expr }) => Some(&**expr),
                    _ => None,
                };
                Some(Checked::Not(Box::new(Checked::new(expr, written, compute)?)))
            }
            (Expr::Binary { op: op @ (BinaryOp::And | BinaryOp::Or), lhs, rhs }, _) => {
                let (left, right) = match written {
                    Some(Expr::Binary { op: same, lhs, rhs }) if same == op => {
                        (Some(&**lhs), Some(&**rhs))
                    }
                    // `$1` der svaret selv er et utsagn med flere deler.
                    Some(Expr::Symbol(_)) => return leaf(question, written, compute(question)?),
                    _ => (None, None),
                };
                Some(Checked::Both(
                    *op,
                    Box::new(Checked::new(lhs, left, compute)?),
                    Box::new(Checked::new(rhs, right, compute)?),
                ))
            }
            _ => leaf(question, written, compute(question)?),
        }
    }

    /// Hele utsagnet avgjort under ett.
    pub(super) fn whole(question: &Expr, written: Option<&Expr>, found: Computed) -> Option<Self> {
        leaf(question, written, found)
    }

    /// Sann eller usann med tallene slik de er.
    pub(super) fn exact(&self) -> bool {
        self.truth(&|_| (Basis::Exact, None)).0
    }

    /// Er to tall i utsagnet funnet like?
    pub(super) fn meets(&self) -> bool {
        match self {
            Checked::Not(inner) => inner.meets(),
            Checked::Both(_, left, right) => left.meets() || right.meets(),
            Checked::One(leaf) => leaf.meets,
        }
    }

    /// Navnene utsagnet leser, lagt til i `names`.
    pub(super) fn read(&self, names: &mut Vec<String>) {
        match self {
            Checked::Not(inner) => inner.read(names),
            Checked::Both(_, left, right) => {
                left.read(names);
                right.read(names);
            }
            Checked::One(leaf) => names.extend(leaf.used.iter().cloned()),
        }
    }

    /// Sann eller usann, og hva utsagnet bygger på. `basis` gir det for navnene og radene et
    /// delutsagn leser, og sannheten når delutsagnet er et navn som alt er avgjort.
    pub(super) fn truth(&self, basis: &dyn Fn(&Leaf) -> (Basis, Option<bool>)) -> (bool, Basis) {
        match self {
            Checked::Not(inner) => {
                let (truth, on) = inner.truth(basis);
                (!truth, on)
            }
            Checked::Both(op, left, right) => {
                let ((a, x), (b, y)) = (left.truth(basis), right.truth(basis));
                (if *op == BinaryOp::And { a && b } else { a || b }, x.max(y))
            }
            Checked::One(leaf) => {
                let (above, known) = basis(leaf);
                let on = leaf.own.max(above);
                (known.unwrap_or(leaf.truths[on as usize]), on)
            }
        }
    }
}

impl Leaf {
    pub(super) fn used(&self) -> &[String] {
        &self.used
    }

    /// Radene utsagnet viser til; `all` er alle radene raden viser til.
    pub(super) fn refs<'a>(&'a self, all: &'a [usize]) -> &'a [usize] {
        self.refs.as_deref().unwrap_or(all)
    }

    pub(super) fn name(&self) -> Option<&str> {
        self.name.as_deref()
    }
}

fn leaf(question: &Expr, written: Option<&Expr>, found: Computed) -> Option<Checked> {
    let Computed { answer, own, used } = found;
    let exact = setika_cas::decide(&answer)?;
    let with = |basis| setika_cas::decide(&rounded_sides(&answer, basis)).unwrap_or(exact);
    let refs = written.map(|w| w.free_symbols().iter().filter_map(|n| placeholder(n)).collect());
    let name = match written.unwrap_or(question) {
        Expr::Symbol(name) => Some(name.clone()),
        _ => None,
    };
    let truths = [exact, with(Basis::Digits), with(Basis::Computed), with(Basis::Rounded)];
    let meets = match answer {
        Expr::Equation { .. } => truths.contains(&true),
        Expr::Relation { op: RelOp::Ne, .. } => truths.contains(&false),
        _ => false,
    };
    Some(Checked::One(Leaf { truths, meets, own, used, refs, name }))
}

/// Sammenligningene i `statement` med tallene rundet av for et tall av slaget `basis`, også inne i
/// `og` og `eller`: likhet som i visningen, og ulikhet med sifrene som er til å stole på.
fn rounded_sides(statement: &Expr, basis: Basis) -> Expr {
    let round = |digits| {
        statement.map_children(|e| setika_cas::numeric(e, digits).unwrap_or_else(|_| e.clone()))
    };
    match statement {
        Expr::Equation { .. } | Expr::Relation { op: RelOp::Ne, .. } => round(engine::DIGITS),
        Expr::Relation { .. } if basis == Basis::Computed => round(RELIABLE_DIGITS),
        Expr::Relation { .. } if basis == Basis::Rounded => round(engine::DIGITS),
        e if engine::is_statement(e) => e.map_children(|e| rounded_sides(e, basis)),
        e => e.clone(),
    }
}
