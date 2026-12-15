//! Forklaringen under svaret på en likning: hva en tom løsningsmengde betyr, og om en likning bare
//! er regnet ut uten å bli løst. Meldingene er koder som andre feil og beskjeder.

use skolecas_expr::commands::{self, CasOp, Op};
use skolecas_expr::{Expr, Message, msg};

use crate::{CasMode, ValueDto};

pub(crate) fn operation(question: &Expr) -> Option<CasOp> {
    let Expr::Call { name, .. } = command(question)? else { return None };
    skolecas_cas::command_op(name)
}

/// Kommandokallet i spørsmålet. `L := Løs(…)` er det samme spørsmålet, og `Numerisk(Løs(…))`, som
/// `NLøs`-knappen lager, er `Løs`: merknadene ser gjennom `Numerisk`.
fn command(question: &Expr) -> Option<&Expr> {
    let q = match question {
        Expr::Assign { pieces, .. } => &pieces.first()?.value,
        other => other,
    };
    match q {
        Expr::Call { name, args } if skolecas_cas::command_op(name) == Some(CasOp::Numeric) => {
            match args.as_slice() {
                [inner] => command(inner).or(Some(q)),
                _ => Some(q),
            }
        }
        other => Some(other),
    }
}

pub(crate) fn approximation(op: Option<CasOp>) -> Option<Message> {
    match op {
        Some(CasOp::Solve | CasOp::ComplexSolve) => Some(msg!("solve.approximate")),
        _ => None,
    }
}

/// Lengste tekst for de komplekse løsningene i selve beskjeden.
const LENGTH: usize = 60;

/// Beskjeden under et tomt svar på `Løs` (også skrevet `NLøs`) eller `KLøs`. `complex` regner ut det komplekse
/// spørsmålet den får, og kalles bare når de reelle løsningene er tomme.
pub(crate) fn empty_solution(
    question: &Expr,
    answer: &Expr,
    complex: impl FnOnce(Expr) -> Option<Expr>,
) -> Option<Message> {
    let answer = match answer {
        Expr::Assign { pieces, .. } => &pieces[0].value,
        other => other,
    };
    if !matches!(answer, Expr::List(items) if items.is_empty()) {
        return None;
    }
    let Expr::Call { name, args } = command(question)? else { return None };
    match skolecas_cas::command_op(name)? {
        CasOp::Solve => {
            let asked = commands::norwegian(Op::Cas(CasOp::ComplexSolve));
            let found = complex(Expr::call(asked, args.clone()));
            Some(match found {
                Some(found @ Expr::List(_)) if !matches!(&found, Expr::List(v) if v.is_empty()) => {
                    let solutions = crate::cas::engine::shown(&found);
                    if solutions.text.chars().count() > LENGTH {
                        msg!("solve.noRealUseComplex")
                    } else {
                        msg!("solve.noRealComplex", solutions = math(solutions))
                    }
                }
                _ => msg!("solve.noReal"),
            })
        }
        CasOp::ComplexSolve => Some(msg!("solve.none")),
        _ => None,
    }
}

/// Et uttrykk inne i en beskjed. Teksten er reserven; grensesnittet setter `latex` som formel,
/// slik svar settes.
fn math(value: ValueDto) -> Message {
    msg!("math.value", text = value.text).with("latex", value.latex)
}

/// Er raden en likning som er regnet ut uten å bli løst? Grensesnittet merker den «Likning».
pub(crate) fn unsolved(mode: CasMode, typed: &Expr) -> bool {
    let computed = matches!(mode, CasMode::Exact | CasMode::Numeric | CasMode::Keep);
    computed && matches!(typed, Expr::Equation { .. }) && !typed.free_symbols().is_empty()
}
