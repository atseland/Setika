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

/// Svaret skal være det oppgitte, eller en feilmelding.
fn right_or_refused(table: &[(&str, &str)]) {
    let failures: Vec<String> = table
        .iter()
        .filter_map(|(input, expected)| {
            let got = run_mode(input, Mode::Exact).ok()?;
            (got != *expected)
                .then(|| format!("{input}\n    ventet: {expected}\n    fikk:   {got}"))
        })
        .collect();
    assert!(failures.is_empty(), "{} avvik:\n{}", failures.len(), failures.join("\n"));
}

/// L2-G-2: en potens med grunntall nær 1 og stor eksponent regnes eksakt, ikke i flyttall.
#[test]
fn powers_near_one_keep_their_digits() {
    exact(&[
        ("Numerisk((1 + 10^-12)^(10^12))", "2.718281828"),
        ("Numerisk((1 + 10^-15)^(10^15))", "2.718281828"),
        ("Numerisk((1 + 10^-16)^(10^16))", "2.718281828"),
        ("Numerisk((1 + 10^-9)^(10^9))", "2.718281827"),
        ("Numerisk((1 - 10^-15)^(10^15))", "0.3678794412"),
        // Uendret: vanlige tall har alle sifrene.
        ("Numerisk(1.05^30)", "4.321942375"),
        ("Numerisk((1 + 1/1000)^1000)", "2.716923932"),
        ("Numerisk((1 + 10^-6)^(10^6))", "2.718280469"),
        ("Numerisk(sin(1))", "0.8414709848"),
        ("Numerisk(sin(3.14159))", "0.000002653589793"),
        ("Numerisk(ln(2))", "0.6931471806"),
        ("Numerisk(sqrt(2) + 1)", "2.414213562"),
    ]);
}

/// L2-G-3: der flyttallene mister sifrene i en funksjon (sinus nær π, ln nær 1), gis riktig svar
/// eller en melding, aldri et galt tall med tilnærmingstegn.
#[test]
fn sensitive_functions_are_not_guessed() {
    right_or_refused(&[
        ("Numerisk((sin(π + 10^-16) - sin(π))/10^-16)", "-1"),
        ("Numerisk(ln(1 + 10^-15)/10^-15)", "1"),
        ("Numerisk((e^(10^-15) - 1)/10^-15)", "1"),
        ("Numerisk((1 - cos(10^-8))/10^-16)", "0.5"),
        ("Numerisk(sin(π + 10^-16))", "-1.0·10^-16"),
    ]);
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
