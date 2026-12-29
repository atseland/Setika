//! Et tall utenfor definisjonsmengden til en funksjon gir en feilmelding, ikke et komplekst eller
//! uregnet svar (D358 Q1, E142, E141): `sqrt(-4)`, `f(-4)` med `f(x) := sqrt(x)`, `ln(-1)` og
//! `asin(2)`. CAS-radene regner med reelle tall, slik `Løs` gjør. En rad som selv skriver `i`
//! eller bruker en kommando for komplekse tall (`KLøs`, `Re`, `Konjugert` …), regnes som før. Det
//! gjelder også en rad som bruker en slik definisjon (`z + 1` med `z := 2 + i`). I `Hvis` sjekkes
//! bare grenen som velges, og en avrundingsrest ved grensen (`sqrt(-sin(π))`) er ikke et brudd.

use std::collections::BTreeSet;

use crate::cas::engine::{self, Definitions};
use setika_expr::commands::{self, CasOp, Op, Owner};
use setika_expr::{BinaryOp, Constant, EmptyEnv, Expr, Message, UnaryOp, eval_f64, msg};

/// Feilen for en rad der et tall ligger utenfor definisjonsmengden, eller `None`. `asked` er raden
/// slik den ble skrevet (med kommandoen fra knappen), `inserted` den samme med definisjonene satt
/// inn, og `result` svaret.
pub(super) fn outside_domain(
    asked: &Expr,
    inserted: &Expr,
    result: &Expr,
    definitions: &Definitions,
) -> Option<Message> {
    let mut seen = BTreeSet::new();
    if complex(asked) || uses_complex(inserted, bound(inserted), definitions, &mut seen) {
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
    matches!(expr, Expr::Constant(Constant::I)) || visited(expr).into_iter().any(has_i)
}

/// Barna sjekken går gjennom. I `Hvis` bare vilkårene som regnes ut og grenen som velges; er et
/// vilkår ukjent, avvises ingen gren (`Hvis(1 > 0, 2, sqrt(-1))` er 2).
fn visited(expr: &Expr) -> Vec<&Expr> {
    let Expr::Call { name, args } = expr else { return expr.children() };
    if !is_if(name) {
        return expr.children();
    }
    let (pairs, rest) = args.as_chunks::<2>();
    let mut out = Vec::new();
    for [test, value] in pairs {
        out.push(test);
        // Avgjort eksakt, som motoren gjør (`sin(π) > 0` er usann).
        match setika_cas::decide(test) {
            Some(true) => {
                out.push(value);
                return out;
            }
            Some(false) => {}
            None => return out,
        }
    }
    out.extend(rest);
    out
}

fn is_if(name: &str) -> bool {
    name == "If"
}

/// Det innerste kallet eller den innerste potensen av endelige tall som ikke har en reell verdi:
/// `sqrt(-4)`, `ln(-1)`, `asin(2)`, `(-4)^(1/2)`. Kommandoer har ingen tallverdi og tas ikke med,
/// heller ikke uttrykk der et ledd alt er uendelig (`∞ - ∞` er en grense, ikke et kall).
fn outside(expr: &Expr) -> Option<&Expr> {
    if let Some(inner) = visited(expr).into_iter().find_map(outside) {
        return Some(inner);
    }
    let applies = match expr {
        Expr::Call { name, .. } => !is_if(name),
        Expr::Binary { op: BinaryOp::Pow, .. } => true,
        _ => false,
    };
    if !applies || !expr.free_symbols().is_empty() {
        return None;
    }
    let finite =
        expr.children().into_iter().all(|c| eval_f64(c, &EmptyEnv).is_ok_and(f64::is_finite));
    let nan = |e: &Expr| eval_f64(e, &EmptyEnv).is_ok_and(f64::is_nan);
    // Heltallsfunksjonene har ingen verdi med flyttall over 2^53, men motoren regner dem eksakt
    // (`gcd(10^18, 6)`).
    let counted = || {
        matches!(expr, Expr::Call { name, .. } if setika_expr::combinatorics::is_whole(name))
            && setika_cas::simplify(expr).is_ok_and(|e| rational(&e))
    };
    (finite && nan(expr) && nan(&exact_arguments(expr)) && !counted()).then_some(expr)
}

/// Uttrykket med argumentene regnet eksakt, så en avrundingsrest ikke gir et brudd: `-sin(π)` er
/// `-1.2·10⁻¹⁶` med flyttall, men eksakt 0. Et argument motoren ikke gjør til et rasjonalt tall,
/// settes lik grensen det ligger en avrundingsrest fra. Grensene er `0` (`sqrt`, `ln`, potenser)
/// og `±1` (`asin`, `acos`); motorens eksakte svar avgjør da, og et komplekst svar gir fortsatt
/// `cas.notReal`.
fn exact_arguments(expr: &Expr) -> Expr {
    expr.map_children(|c| match setika_cas::simplify(c) {
        Ok(exact) if rational(&exact) => exact,
        _ => match eval_f64(c, &EmptyEnv) {
            Ok(v) if v.round().abs() <= 1.0 && (v - v.round()).abs() <= 1e-12 => {
                Expr::int(v.round() as i64)
            }
            _ => c.clone(),
        },
    })
}

/// Et tall regnet med de fire regneartene, uten røtter, konstanter og funksjoner.
fn rational(expr: &Expr) -> bool {
    match expr {
        Expr::Number(_) => true,
        Expr::Unary { op: UnaryOp::Neg, expr } => rational(expr),
        Expr::Binary {
            op: BinaryOp::Add | BinaryOp::Sub | BinaryOp::Mul | BinaryOp::Div,
            lhs,
            rhs,
        } => rational(lhs) && rational(rhs),
        _ => false,
    }
}

/// Det innerste kallet `f(a)` til en funksjon fra dokumentet med én variabel og et tall som
/// argument, der funksjonen ikke har en reell verdi: «Ikke definert for x = -4.»
fn user_call(expr: &Expr, definitions: &Definitions) -> Option<Message> {
    if let Some(inner) = visited(expr).into_iter().find_map(|c| user_call(c, definitions)) {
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
