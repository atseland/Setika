//! Langkjøringen 2026-12-19, sporet `riktighet` (KR12): galne svar som så riktige ut i
//! eksamens- og NDLA-benken. Tallene og uttrykkene er egne, ikke oppgavenes.

use setika_cas::{Mode, eval_command};
use setika_expr::{Expr, parse, to_text};

fn answer(input: &str) -> String {
    let expr = parse(input).unwrap_or_else(|e| panic!("{input}: {e}"));
    let Expr::Call { name, args } = expr else { panic!("ikke en kommando: {input}") };
    match eval_command(&name, &args, Mode::Exact) {
        Ok(e) => to_text(&e),
        Err(e) => e.message().code.to_string(),
    }
}

fn table(cases: &[(&str, &str)]) {
    let failures: Vec<String> = cases
        .iter()
        .filter(|(input, expected)| answer(input) != *expected)
        .map(|(input, expected)| {
            format!("{input}\n    ventet: {expected}\n    fikk:   {}", answer(input))
        })
        .collect();
    assert!(failures.is_empty(), "{} avvik:\n{}", failures.len(), failures.join("\n"));
}

/// G2: en pol der nevneren har irrasjonale koeffisienter (`ln 10`) ble regnet ut med flyttall,
/// ga et stort endelig tall og kom med som endepunkt (`x ≤ −3`).
#[test]
fn pole_with_irrational_coefficients_is_never_an_endpoint() {
    table(&[
        ("Løs(Deriver(lg((1-x)/(x+3)))>0;x)", "{x < -3, x > 1}"),
        ("Løs(Deriver(lg((1-x)/(x+3)))>=0;x)", "{x < -3, x > 1}"),
        ("Løs(Deriver(lg((1-x)/(x+3)))<0;x)", "{-3 < x and x < 1}"),
        ("Løs(Deriver(log(3,(1-x)/(x+4)))>0;x)", "{x < -4, x > 1}"),
        ("Løs(Deriver(ln((1-x)/(x+5))/ln(7))>0;x)", "{x < -5, x > 1}"),
    ]);
}

/// G3: svaret fra `Deriver` inni `Løs` mistet definisjonsmengden, så `x = 0` kom med der `ln x`
/// ikke er definert.
#[test]
fn a_derivative_inside_solve_keeps_its_domain() {
    table(&[
        ("Løs(Deriver(x^3*ln(x);x)=0;x)", "{x = 1/cbrt(e)}"),
        ("Løs(Deriver(x^2*ln(x))=0;x)", "{x = 1/sqrt(e)}"),
        ("Løs(Deriver(x*ln(x)^2;x)=0;x)", "{x = 1/e^2, x = 1}"),
        ("Løs(3*x^2*ln(x)+x^2=0;x)", "{x = 1/cbrt(e)}"),
    ]);
}
