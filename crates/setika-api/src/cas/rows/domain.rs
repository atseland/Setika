//! Et tall utenfor definisjonsmengden til en funksjon gir en feilmelding, ikke et komplekst eller
//! uregnet svar (D358 Q1, E142, E141): `sqrt(-4)`, `f(-4)` med `f(x) := sqrt(x)`, `ln(-1)` og
//! `asin(2)`. CAS-radene regner med reelle tall, slik `Løs` gjør. En rad som selv skriver `i`
//! eller bruker en kommando for komplekse tall (`KLøs`, `Re`, `Konjugert` …), regnes som før.

use crate::cas::engine::{self, Definitions};
use setika_expr::commands::{self, CasOp, Op, Owner};
use setika_expr::{BinaryOp, Constant, EmptyEnv, Expr, Message, eval_f64, msg};

/// Feilen for en rad der et tall ligger utenfor definisjonsmengden, eller `None`. `asked` er raden
/// slik den ble skrevet (med kommandoen fra knappen), `inserted` den samme med definisjonene satt
/// inn, og `result` svaret.
pub(super) fn outside_domain(
    asked: &Expr,
    inserted: &Expr,
    result: &Expr,
    definitions: &Definitions,
) -> Option<Message> {
    if complex(asked) || complex(inserted) {
        return None;
    }
    // `f(-4)` med `f(x) := sqrt(x)`: meldingen sier hvor, som for et brudd (D345).
    if let Some(message) = user_call(asked, definitions) {
        return Some(message);
    }
    if let Some(at) = outside(inserted).or_else(|| outside(result)) {
        return Some(msg!("cas.outsideDomain", expr = setika_expr::display_text(at)));
    }
    has_i(result).then(|| msg!("cas.notReal"))
}

/// Skriver raden selv `i`, eller bruker den en kommando for komplekse tall?
fn complex(expr: &Expr) -> bool {
    let complex_op = |name: &str| {
        commands::find_any_case(Owner::Cas, name).is_some_and(|c| {
            matches!(
                c.op,
                Op::Cas(
                    CasOp::ComplexSolve
                        | CasOp::ComplexFactor
                        | CasOp::RealPart
                        | CasOp::ImaginaryPart
                        | CasOp::Conjugate
                        | CasOp::Argument
                )
            )
        })
    };
    match expr {
        Expr::Constant(Constant::I) => true,
        Expr::Call { name, .. } if complex_op(name) => true,
        _ => expr.children().into_iter().any(complex),
    }
}

fn has_i(expr: &Expr) -> bool {
    matches!(expr, Expr::Constant(Constant::I)) || expr.children().into_iter().any(has_i)
}

/// Det innerste kallet eller den innerste potensen av endelige tall som ikke har en reell verdi:
/// `sqrt(-4)`, `ln(-1)`, `asin(2)`, `(-4)^(1/2)`. Kommandoer har ingen tallverdi og tas ikke med,
/// heller ikke uttrykk der et ledd alt er uendelig (`∞ - ∞` er en grense, ikke et kall).
fn outside(expr: &Expr) -> Option<&Expr> {
    if let Some(inner) = expr.children().into_iter().find_map(outside) {
        return Some(inner);
    }
    let applies = matches!(expr, Expr::Call { .. } | Expr::Binary { op: BinaryOp::Pow, .. });
    if !applies || !expr.free_symbols().is_empty() {
        return None;
    }
    let finite =
        expr.children().into_iter().all(|c| eval_f64(c, &EmptyEnv).is_ok_and(f64::is_finite));
    (finite && eval_f64(expr, &EmptyEnv).is_ok_and(f64::is_nan)).then_some(expr)
}

/// Det innerste kallet `f(a)` til en funksjon fra dokumentet med én variabel og et tall som
/// argument, der funksjonen ikke har en reell verdi: «Ikke definert for x = -4.»
fn user_call(expr: &Expr, definitions: &Definitions) -> Option<Message> {
    if let Some(inner) = expr.children().into_iter().find_map(|c| user_call(c, definitions)) {
        return Some(inner);
    }
    let Expr::Call { name, args } = expr else { return None };
    let [argument] = args.as_slice() else { return None };
    let definition = definitions.get(name)?;
    let [param] = definition.params.as_deref()? else { return None };
    if !argument.free_symbols().is_empty() {
        return None;
    }
    let value = engine::inserted(expr, definitions);
    outside(&value).map(|_| {
        msg!("cas.undefinedAt", variable = param, value = setika_expr::display_text(argument))
    })
}
