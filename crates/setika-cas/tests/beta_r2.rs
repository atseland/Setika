//! Regresjonstester for beta-review runde 2, gruppen R2-CAS
//! (docs/review/2026-12-13/beta/runde2/funn.md). Et galt svar er aldri lov; der motoren ikke
//! klarer oppgaven, godtas en ærlig feilmelding.

use setika_cas::{Mode, eval_command};
use setika_expr::{Expr, parse, to_text};

fn code_mode(input: &str, mode: Mode) -> String {
    let expr = parse(input).unwrap_or_else(|e| panic!("{input}: {e}"));
    let Expr::Call { name, args } = expr else { panic!("ikke en kommando: {input}") };
    match eval_command(&name, &args, mode) {
        Ok(e) => to_text(&e),
        Err(e) => e.message().code.to_string(),
    }
}

fn code(input: &str) -> String {
    code_mode(input, Mode::Exact)
}

/// Krev nøyaktig disse svarene (eller feilkodene); alle avvik rapporteres samlet.
fn table(cases: &[(&str, &str)]) {
    let failures: Vec<String> = cases
        .iter()
        .filter(|(input, expected)| code(input) != *expected)
        .map(|(input, expected)| {
            format!("{input}\n    ventet: {expected}\n    fikk:   {}", code(input))
        })
        .collect();
    assert!(failures.is_empty(), "{} avvik:\n{}", failures.len(), failures.join("\n"));
}

/// L2-C-1 = L2-G-1: grensen er et uttrykk i n (`2n`, `n + 1`, `n − 1`). Grensen må være et helt
/// tall, minst så stor at summen er tom; n selv trenger ikke være det (rettingsrunde 1: ledd
/// nummer 2n = 11 gir n = 11/2).
#[test]
fn counts_with_expression_bounds() {
    table(&[
        ("Løs(Sum(k; k, 1, 2n) = 55; n)", "{n = 5}"),
        ("Løs(Sum(2k; k, 1, 2n) = 110; n)", "{n = 5}"),
        ("Løs(Sum(k; k, 1, 3n) = 45; n)", "{n = 3}"),
        ("Løs(Sum(2k - 1; k, 1, n + 1) = 36; n)", "{n = 5}"),
        ("Løs(AritmetiskSum(1, 2, 2n) = 100)", "{n = 5}"),
        ("Løs(AritmetiskSum(3, 4, n - 1) = 210)", "{n = 11}"),
        ("Løs(AritmetiskLedd(3, 4, 2n) = 43)", "{n = 11/2}"),
        ("Løs(AritmetiskLedd(3, 4, 2n) = 41)", "cas.countNotWhole"),
        // To gyldige grenser, 2n = 3 og 2n = 6: ingen av dem faller bort.
        ("Løs(Sum(k - 5; k, 1, 2n) = -9; n)", "{n = 3/2, n = 3}"),
        ("Løs(AritmetiskLedd(3, 4, 2n) = 43; n)", "{n = 11/2}"),
        ("Løs(Sum(k - 5; k, 1, 2n) = -9; n)", "{n = 3/2, n = 3}"),
        // Rettingsrunde 2: av de eksakte kandidatene ±10^-7 gjelder den nærmeste roten innenfor
        // søkeintervallet, ikke den første.
        ("Løs(AritmetiskLedd(1, 1, (10000000n)^2) = 1, 0 <= n <= 1; n)", "{n = 1/10000000}"),
        ("Løs(AritmetiskLedd(1, 1, (10000000n)^2) = 1, -1 <= n <= 0; n)", "{n = -1/10000000}"),
        ("Løs(Sum(k; k, 0, n - 1) = 10; n)", "{n = 5}"),
        ("Løs(Sum(k; k, 0, n - 1) = 15; n)", "{n = 6}"),
        ("Løs(Sum(2^k; k, 0, n - 1) = 30; n)", "cas.countNotWhole"),
        ("Løs(Sum(2^k; k, 0, n - 1) = 31; n)", "{n = 5}"),
        ("Løs(Sum(k; k, 1, 2n) = 55; n)", "{n = 5}"),
        ("Løs(Sum(k; k, 0, n - 1) = 10; n)", "{n = 5}"),
    ]);
}

/// L2-G-2: et intervall uten hele antall ledd er ingen løsning.
#[test]
fn count_intervals_without_whole_numbers() {
    table(&[
        ("Løs(100 < Sum(2k; k, 1, n) < 110; n)", "{}"),
        ("Løs(100 < GeometriskSum(1, 2, n) < 120; n)", "{}"),
        // Uendret: intervaller med hele tall står som før.
        ("Løs(Sum(k; k, 1, n) > 100; n)", "{n > 3*sqrt(89)/2 - 1/2}"),
    ]);
}

/// L2-G-4: en antakelse om antallet (`n > 0`) går sammen med grensen.
#[test]
fn count_with_assumption() {
    table(&[
        ("Løs(Sum(2k; k, 1, n) = 110, n > 0; n)", "{n = 10}"),
        ("Løs(Sum(2k; k, 1, n) = 110, n >= 0; n)", "{n = 10}"),
        ("Løs(Sum(3k + 1; k, 1, n) = 144, n > 0; n)", "{n = 9}"),
        ("Løs(AritmetiskSum(3, 4, n) = 210, n > 0)", "{n = 10}"),
        ("Løs(Sum(2k; k, 1, n) = 110, n > 20; n)", "{}"),
        // En ulikhet med betingelse beholder grensen n ≥ 0.
        ("Løs(Sum(k; k, 1, n) < 10, n < 20; n)", "{0 <= n and n < 4}"),
        ("Løs(Sum(k; k, 1, n) > 100, n < 20; n)", "{3*sqrt(89)/2 - 1/2 < n and n < 20}"),
    ]);
}

/// L2-C-10: et system med uendelig mange løsninger beholder definisjonsmengden til likningene.
#[test]
fn systems_keep_the_domain() {
    table(&[
        ("Løs({y = (x^2 - 1)/(x - 1), y = x + 1}; x, y)", "{Når(x = y - 1, y != 2)}"),
        ("Løs({x/x = 1, x + y = 2}; x, y)", "{Når(x = 2 - y, y != 2)}"),
        // Uendret: enkeltløsninger sjekkes mot definisjonsmengden som før.
        ("Løs({y = (x^2 - 1)/(x - 1), y = 3}; x, y)", "{{x = 2, y = 3}}"),
        ("Løs({y = (x^2 - 1)/(x - 1), y = 2}; x, y)", "{}"),
        ("Løs({x + y = 2, x - y = 0}; x, y)", "{{x = 1, y = 1}}"),
        ("Løs({x + y = 2, 2x + 2y = 4}; x, y)", "{x = 2 - y}"),
    ]);
}

/// L2-G-6: `NLøs` godtar bare et helt antall som passer eksakt i likningen.
#[test]
fn numeric_counts_are_checked_exactly() {
    table(&[
        ("Løs(GeometriskSum(1, 2, n) = 2^30; n)", "cas.countNotWhole"),
        ("Løs(GeometriskSum(1, 2, n) = 2^30 - 1; n)", "{n = 30}"),
    ]);
}

/// L2-G-3: en eksakt kandidat fra det vanlige nullpunktsøket avgjøres eksakt, ikke med toleranse.
/// L2-C-2: et smalt intervall der abs-summen er lik høyre side, avgjøres eksakt (SymPy).
#[test]
fn abs_inequalities_decide_exactly() {
    table(&[
        ("Løs((abs(x-1)+abs(x+1))/1000000<=1/1000000)", "{}"),
        ("Løs(abs(x-1)+abs(x+1)<=1.999999)", "{}"),
        ("Løs(abs(x-100)+abs(x-100.001)<=0.001)", "{100 <= x and x <= 100001/1000}"),
        ("Løs(abs(x-2.5)+abs(x-2.5001)<=0.0001)", "{5/2 <= x and x <= 25001/10000}"),
        ("Løs(abs(x-1)+abs(x-1-10^-9)<=10^-9)", "{1 <= x and x <= 1000000001/1000000000}"),
        ("Løs(abs(x-1)+abs(x-1-10^-9)>10^-9)", "{x < 1, x > 1000000001/1000000000}"),
        ("Løs(abs(x-100)+abs(x-100.001)<0.001)", "{}"),
        ("Løs((x-200)*(abs(x-100)+abs(x-100.001)-0.001)<=0)", "{x <= 200}"),
        ("Løs(abs(x-1)+abs(x+1)<=2)", "{-1 <= x and x <= 1}"),
    ]);
}

/// L2-C-5 = L2-G-5: nær en pol eller kanten av definisjonsmengden vises bare sifrene som holder
/// (fasit fra SymPy: 10^10, 147169273.65, 1.41427642·10^-6).
#[test]
fn decimals_near_poles_keep_only_true_digits() {
    table(&[
        ("Numerisk(tan(pi/2 - 10^-10))", "1*10^10"),
        ("Numerisk(tan(1.57079632))", "1.4716927*10^8"),
        ("Numerisk(acos(1 - 10^-12))", "0.000001414"),
        ("Numerisk(tan(1.5))", "14.10141995"),
        // L2-C-9: cos(10^-8) er 1 i flyttall; sifrene er borte, tallet er ikke for stort.
        ("Numerisk(acos(cos(10^-8) + 10^-30))", "cas.unreliableDecimal"),
        // E33: `acos(cos(u))` forenkles eksakt for tall, så sifrene går ikke tapt.
        ("Numerisk(acos(cos(10^-8)))", "0.00000001"),
    ]);
}
