//! Forklaringen under svaret på en likning: hva en tom løsningsmengde betyr, og om en likning bare
//! er regnet ut uten å bli løst. Meldingene er koder som andre feil og beskjeder.

use setika_expr::commands::{self, CasOp, Op};
use setika_expr::{Expr, Message, msg};

use crate::{CasMode, ValueDto};

pub(crate) fn operation(question: &Expr) -> Option<CasOp> {
    let Expr::Call { name, .. } = command(question)? else { return None };
    setika_cas::command_op(name)
}

/// Kommandokallet i spørsmålet. `L := Løs(…)` er det samme spørsmålet, og `Numerisk(Løs(…))` er
/// `Løs`: merknadene ser gjennom `Numerisk`.
fn command(question: &Expr) -> Option<&Expr> {
    let q = match question {
        Expr::Assign { pieces, .. } => &pieces.first()?.value,
        other => other,
    };
    match q {
        Expr::Call { name, args } if setika_cas::command_op(name) == Some(CasOp::Numeric) => {
            match args.as_slice() {
                [inner] => command(inner).or(Some(q)),
                _ => Some(q),
            }
        }
        other => Some(other),
    }
}

/// `Løs`-kallet raden stiller, når svaret er løsningene slik de er (`L := Løs(…)`, `Numerisk(Løs(…))`).
pub(crate) fn solved(question: &Expr) -> Option<&Expr> {
    let call = command(question)?;
    matches!(operation(call), Some(CasOp::Solve | CasOp::ComplexSolve)).then_some(call)
}

/// Er svaret på raden løsninger skrevet som likninger: alternativer, ikke et likningssett?
pub(crate) fn gives_solutions(question: &Expr) -> bool {
    matches!(
        command(question).and_then(operation),
        Some(CasOp::Solve | CasOp::ComplexSolve | CasOp::Roots)
    )
}

/// Navnet eller `$n` raden gjentar svaret til (`$1`, `m := $1`, `Numerisk($1)`), og ikke noe mer.
pub(crate) fn repeated(question: &Expr) -> Option<&str> {
    match question {
        Expr::Assign { params: None, pieces, .. } if pieces.len() == 1 => {
            repeated(&pieces[0].value)
        }
        Expr::Symbol(name) => Some(name),
        Expr::Call { name, args } if setika_cas::command_op(name) == Some(CasOp::Numeric) => {
            repeated(args.first()?)
        }
        _ => None,
    }
}

/// Merknaden om hvor sikkert svaret er: røtter funnet ved søk kan mangle (E20a), en faktorisering
/// som ga opp kan ha flere faktorer (E20b), og et numerisk svar på `Løs` er tilnærmet. Den går
/// foran de andre merknadene: den sier noe om hele svaret.
pub(crate) fn caveat(
    op: Option<CasOp>,
    caveat: setika_cas::Caveat,
    approximate: bool,
) -> Option<Message> {
    let op = op?;
    let solving = matches!(op, CasOp::Solve | CasOp::ComplexSolve);
    let points = matches!(
        op,
        CasOp::Roots
            | CasOp::Extremum
            | CasOp::LocalMaximum
            | CasOp::LocalMinimum
            | CasOp::Inflection
            | CasOp::StationaryInflection
            | CasOp::Tangent
            | CasOp::FunctionAsymptote
    );
    match op {
        CasOp::Factor | CasOp::ComplexFactor if caveat.factor_unproven => {
            Some(msg!("cas.factorUnproven"))
        }
        _ if caveat.searched && solving => Some(msg!("cas.searchedSolutions")),
        _ if caveat.searched && points => Some(msg!("cas.searchedPoints")),
        _ if approximate && solving => Some(msg!("solve.approximate")),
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
    // `{}` fra `Typetall`: ingen verdi forekommer oftere enn de andre (C8).
    if commands::find(commands::Owner::List, name)
        .is_some_and(|row| row.op == Op::List(commands::ListOp::Mode))
    {
        return Some(msg!("cas.noMode"));
    }
    match setika_cas::command_op(name)? {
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
