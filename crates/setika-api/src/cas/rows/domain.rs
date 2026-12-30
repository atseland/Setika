//! Et tall utenfor definisjonsmengden til en funksjon gir en feilmelding, ikke et komplekst eller
//! uregnet svar (D358 Q1, E142, E141): `sqrt(-4)`, `f(-4)` med `f(x) := sqrt(x)`, `ln(-1)` og
//! `asin(2)`. CAS-radene regner med reelle tall, slik `Løs` gjør. En rad som selv skriver `i`
//! eller bruker en kommando for komplekse tall (`KLøs`, `Re`, `Konjugert` …), regnes som før. Det
//! gjelder også en rad som bruker en slik definisjon (`z + 1` med `z := 2 + i`). I `Hvis` sjekkes
//! bare grenen som velges, og en avrundingsrest ved grensen (`sqrt(-sin(π))`) er ikke et brudd.

use std::collections::BTreeSet;

use crate::cas::engine::Definitions;
use setika_expr::commands::{self, CasOp, Op, Owner};
use setika_expr::{Constant, Expr, Message, msg};
use setika_geo::symbolic;

/// Feilen for en rad der et tall ligger utenfor definisjonsmengden, eller `None`. `asked` er raden
/// slik den ble skrevet (med kommandoen fra knappen), `inserted` den samme med definisjonene satt
/// inn, `result` svaret og `found` bruddet motoren fant mens tallene ble satt inn
/// ([`symbolic::watched`]).
pub(super) fn outside_domain(
    asked: &Expr,
    inserted: &Expr,
    result: &Expr,
    found: Option<Message>,
    definitions: &Definitions,
) -> Option<Message> {
    let mut seen = BTreeSet::new();
    if complex(asked) || uses_complex(inserted, bound(inserted), definitions, &mut seen) {
        return None;
    }
    if found.is_some() {
        return found;
    }
    if let Some(at) = setika_cas::undefined_part(result) {
        return Some(symbolic::outside_domain(&at));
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

/// Er uttrykket, eller en definisjon det bruker (også gjennom andre definisjoner og `$n`),
/// komplekst? `inserted` har bare funksjonene satt inn; tallene står med navn. `bound` er
/// parametrene til funksjonen uttrykket står i: `z` i `f(z) := sqrt(z)` er ikke tallet `z`.
fn uses_complex(
    expr: &Expr,
    bound: &[String],
    definitions: &Definitions,
    seen: &mut BTreeSet<String>,
) -> bool {
    if complex(expr) {
        return true;
    }
    let mut names = expr.free_symbols();
    names.extend(called(expr));
    names.into_iter().filter(|name| !bound.contains(name)).any(|name| {
        let Some(definition) = definitions.get(&name) else { return false };
        let params = definition.params.as_deref().unwrap_or_default();
        seen.insert(name)
            && definition.pieces.iter().any(|p| {
                uses_complex(&p.value, params, definitions, seen)
                    || p.condition
                        .as_ref()
                        .is_some_and(|c| uses_complex(c, params, definitions, seen))
            })
    })
}

/// Parametrene når raden selv er en funksjonsdefinisjon.
fn bound(expr: &Expr) -> &[String] {
    match expr {
        Expr::Assign { params: Some(params), .. } => params,
        _ => &[],
    }
}

fn called(expr: &Expr) -> Vec<String> {
    let mut out: Vec<String> = expr.children().into_iter().flat_map(called).collect();
    if let Expr::Call { name, .. } = expr {
        out.push(name.clone());
    }
    out
}

fn has_i(expr: &Expr) -> bool {
    matches!(expr, Expr::Constant(Constant::I))
        || setika_cas::computed_parts(expr).into_iter().any(has_i)
}
