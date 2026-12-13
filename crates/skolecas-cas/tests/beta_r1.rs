//! Regresjonstester for beta-review runde 1, gruppen R-CAS
//! (docs/review/2026-12-13/beta/runde1/funn.md). Et galt svar er aldri lov; der motoren ikke
//! klarer oppgaven, godtas en ærlig feilmelding.

use skolecas_cas::{CasError, Mode, eval_command};
use skolecas_expr::{Expr, parse, to_text};

fn run_mode(input: &str, mode: Mode) -> Result<String, CasError> {
    let expr = parse(input).unwrap_or_else(|e| panic!("{input}: {e}"));
    let Expr::Call { name, args } = expr else { panic!("ikke en kommando: {input}") };
    eval_command(&name, &args, mode).map(|e| to_text(&e))
}

fn shown(input: &str) -> String {
    run_mode(input, Mode::Exact).unwrap_or_else(|e| format!("FEIL: {e}"))
}

/// Krev nøyaktig disse svarene; alle avvik rapporteres samlet.
fn exact(table: &[(&str, &str)]) {
    let failures: Vec<String> = table
        .iter()
        .filter(|(input, expected)| shown(input) != *expected)
        .map(|(input, expected)| {
            format!("{input}\n    ventet: {expected}\n    fikk:   {}", shown(input))
        })
        .collect();
    assert!(failures.is_empty(), "{} avvik:\n{}", failures.len(), failures.join("\n"));
}

/// L2-G-1: en identitet gjelder bare der uttrykket er definert, også med grenser på den ukjente.
#[test]
fn identity_keeps_the_domain() {
    exact(&[
        ("Løs(sqrt(x)^2 = x, x < 0; x)", "{}"),
        ("Løs((x^2 - 1)/(x - 1) = x + 1, 0 <= x <= 2; x)", "{0 <= x and x < 1, 1 < x and x <= 2}"),
        ("Løs(ln(x^2) = 2 ln(x), -2 <= x <= -1; x)", "{}"),
        ("Løs(x/x = 1, 0 <= x <= 2; x)", "{0 < x and x <= 2}"),
        ("Løs(tan(x) = sin(x)/cos(x), 0 <= x <= 2; x)", "{0 <= x and x < π/2, π/2 < x and x <= 2}"),
        ("Løs(tan(x) = sin(x)/cos(x), 0 <= x <= 1; x)", "{0 <= x and x <= 1}"),
        ("Løs(sin(x)^2 + cos(x)^2 = 1, 0 <= x <= 2; x)", "{0 <= x and x <= 2}"),
        // Uten grenser: definisjonsmengden når den er et endelig antall intervaller.
        ("Løs(x/x = 1; x)", "{x < 0, x > 0}"),
        ("Løs((x^2 - 1)/(x + 1) = x - 1)", "{x < -1, x > -1}"),
        ("Løs(sqrt(x)^2 = x)", "{x >= 0}"),
        ("Løs(ln(x^2) = 2 ln(x))", "{x > 0}"),
        ("Løs(2x = x + x)", "{Alle(x)}"),
        ("Løs(sin(x)^2 + cos(x)^2 = 1)", "{Alle(x)}"),
        // Like sider i en ulikhet avgjøres ikke av avrunding.
        ("Løs((x^2 - 1)/(x + 1) <= x - 1)", "{x < -1, x > -1}"),
        ("Løs((x^2 - 1)/(x + 1) < x - 1)", "{}"),
    ]);
}
