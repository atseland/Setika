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
    // Nevneren kommer fra et kommandosvar, som `Løs` ikke leser betingelser ut av, så bare
    // fortegnsskjemaet kan se at nullpunktet er en pol.
    table(&[
        ("Løs(Forenkle(4/(x^2*ln(10)+2*x*ln(10)-3*ln(10)))>0;x)", "{x < -3, x > 1}"),
        ("Løs(Forenkle(4/(x^2*ln(10)+2*x*ln(10)-3*ln(10)))>=0;x)", "{x < -3, x > 1}"),
        ("Løs(Utvid(4/(x^2*ln(10)+2*x*ln(10)-3*ln(10)))>0;x)", "{x < -3, x > 1}"),
        ("Løs(Forenkle(4/(x^2*ln(10)+2*x*ln(10)-3*ln(10)))<0;x)", "{-3 < x and x < 1}"),
        ("Løs(Forenkle(5/(x^2*ln(3)+3*x*ln(3)-4*ln(3)))>0;x)", "{x < -4, x > 1}"),
        ("Løs(Forenkle(6/(x^2*ln(7)+4*x*ln(7)-5*ln(7)))>0;x)", "{x < -5, x > 1}"),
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

/// G3: betingelsene leses også fra funksjonen før derivasjonen. `1/x` er definert i `x = -1`, men
/// `ln x` er ikke, og `lg` av en brøk er bare definert der brøken er positiv.
#[test]
fn a_derivative_inside_solve_keeps_the_domain_of_its_function() {
    table(&[
        ("Løs(Deriver(ln(x);x)=-1;x)", "{}"),
        ("Løs(Deriver(ln(t);t)=-1;t)", "{}"),
        ("Løs(Deriver(ln(x);x,2)=-1;x)", "{x = 1}"),
        ("Løs(Deriver(lg((1-x)/(x+3)))>0;x)", "{}"),
        ("Løs(Deriver(lg((1-x)/(x+3)))<0;x)", "{-3 < x and x < 1}"),
        ("Løs(Deriver(x^3-3x;x)=0;x)", "{x = -1, x = 1}"),
        // Den deriverte er lik funksjonen: betingelsene leses én gang, uten å gå i ring.
        ("Løs(Deriver(e^x;x)=2;x)", "{x = ln(2)}"),
        ("Løs(Deriver(Deriver(e^x;x);x)=2;x)", "{x = ln(2)}"),
    ]);
}
