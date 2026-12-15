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

/// Feilkoden, eller svaret som tekst.
fn code(input: &str) -> String {
    match run_mode(input, Mode::Exact) {
        Ok(text) => text,
        Err(e) => e.message().code.to_string(),
    }
}

/// L2-C-1: antall ledd er et helt tall, minst så stort at summen er tom.
#[test]
fn sum_equations_give_whole_counts() {
    let table = [
        ("Løs(Sum(2k; k, 1, n) = 110; n)", "{n = 10}"),
        ("Løs(Sum(k; k, 1, n) = 55; n)", "{n = 10}"),
        ("Løs(Sum(k; k, 0, n) = 55)", "{n = 10}"),
        ("Løs(AritmetiskSum(3, 4, n) = 210; n)", "{n = 10}"),
        ("Løs(Sum(3k + 2; k, 1, n) = 670; n)", "{n = 20}"),
        ("Løs(GeometriskSum(2, 3, n) = 242; n)", "{n = 5}"),
        ("Løs(AritmetiskLedd(3, 4, n) = 39; n)", "{n = 10}"),
        ("Løs(Sum(k; k, 1, n) = 0; n)", "{n = 0}"),
        ("Løs(Sum(k; k, 1, n) > 100; n)", "{n > 3*sqrt(89)/2 - 1/2}"),
        // Ingen hele tall passer: en melding som viser til ulikheten.
        ("Løs(Sum(k; k, 1, n) = 56; n)", "cas.countNotWhole"),
        ("Løs(AritmetiskLedd(3, 4, n) = 40; n)", "cas.countNotWhole"),
        ("Løs(Sum(5*1.03^(k-1); k, 1, n) = 100; n)", "cas.countNotWhole"),
        // Røtter med bokstaver kan ikke sjekkes mot grensen: ærlig nei, ikke en negativ rot.
        ("Løs(Sum(k; k, 1, n) = a; n)", "cas.boundUndecided"),
        // `NLøs` tar ikke grensen som betingelse; røttene sjekkes etterpå.
        ("NLøs(Sum(2k; k, 1, n) = 110; n)", "{n = 10}"),
        ("NLøs(GeometriskSum(2, 3, n) = 242)", "{n = 5}"),
        ("NLøs(Sum(k; k, 1, n) = 56; n)", "cas.countNotWhole"),
    ];
    let failures: Vec<String> = table
        .iter()
        .filter(|(input, expected)| code(input) != *expected)
        .map(|(input, expected)| {
            format!("{input}\n    ventet: {expected}\n    fikk:   {}", code(input))
        })
        .collect();
    assert!(failures.is_empty(), "{} avvik:\n{}", failures.len(), failures.join("\n"));
}

/// L2-C-6: en gren der betingelsen blir et usant tallutsagn etter `Bytt`, faller bort.
#[test]
fn substituted_false_conditions_drop_the_branch() {
    let cases = [
        ("{Når(x = -sqrt(a), a >= 0), Når(x = sqrt(a), a >= 0)}", "a", "-4", "{}"),
        ("{Når(x = a^2, a >= 0)}", "a", "-2", "{}"),
        ("{Når(x = ln(k), k > 0)}", "k", "-1", "{}"),
        ("{Når(x = -sqrt(a), a >= 0), Når(x = sqrt(a), a >= 0)}", "a", "4", "{x = -2, x = 2}"),
        ("{Når(x = 1, a > 0), Når(x = 2, a < 0)}", "a", "3", "{x = 1}"),
    ];
    let failures: Vec<String> = cases
        .iter()
        .filter_map(|(expr, var, value, expected)| {
            let got = skolecas_cas::substitute(&parse(expr).unwrap(), var, &parse(value).unwrap())
                .map(|e| to_text(&e))
                .unwrap_or_else(|e| format!("FEIL: {e}"));
            (got != *expected).then(|| {
                format!("{expr}, {var} = {value}\n    ventet: {expected}\n    fikk:   {got}")
            })
        })
        .collect();
    assert!(failures.is_empty(), "{} avvik:\n{}", failures.len(), failures.join("\n"));
}

/// L2-C-13: en ulikhet der sidene er like på et helt intervall, løses med fortegnsskjema.
#[test]
fn abs_sums_equal_on_an_interval() {
    exact(&[
        ("Løs(abs(x - 1) + abs(x + 1) < 2)", "{}"),
        ("Løs(abs(x - 1) + abs(x + 1) >= 2)", "{Alle(x)}"),
        ("Løs(abs(x - 1) + abs(x + 1) <= 2)", "{-1 <= x and x <= 1}"),
        ("Løs(abs(x - 1) + abs(x + 1) > 2)", "{x < -1, x > 1}"),
        ("Løs(abs(x - 3) - abs(x + 1) < 4)", "{x > -1}"),
        ("Løs(abs(x - 1) + abs(x + 1) < 2, -5 <= x <= 5)", "{}"),
        // Uendret.
        ("Løs(abs(x - 1) + abs(x + 1) <= 4)", "{-2 <= x and x <= 2}"),
        ("Løs(abs(x) > x)", "{x < 0}"),
    ]);
}

/// L2-C-2: store tall får ikke oppdiktede sifre som ser eksakte ut.
#[test]
fn large_decimals_use_standard_form() {
    exact(&[
        ("Numerisk(123456789012345678)", "1.23456789*10^17"),
        ("Numerisk(2^60)", "1.152921505*10^18"),
        ("Numerisk(-2^60)", "-1.152921505*10^18"),
        ("Numerisk(10^17 + 1)", "1*10^17"),
        ("Numerisk(2^40)", "1.099511628*10^12"),
        // Uendret: tall der alle sifrene er med.
        ("Numerisk(10^12)", "1000000000000"),
        ("Numerisk(1234567890)", "1234567890"),
        ("Numerisk(1/7)", "0.1428571429"),
    ]);
}

/// L2-C-5: polynomdivisjon i x med bokstaver som koeffisienter.
#[test]
fn polynomial_division_with_parameters() {
    let table = [
        ("Polynomdivisjon(x^3 + k x - 6, x - 2)", "{x^2 + k + 2*x + 4, 2*k + 2}"),
        ("Polynomdivisjon(a x^2 + b, x - 1)", "{a*x + a, a + b}"),
        ("Polynomdivisjon(x^2 + 2a x + a^2, x + a)", "{a + x, 0}"),
        ("Polynomdivisjon(x^2 + 1/k, x - 1)", "{x + 1, (k + 1)/k}"),
        ("Polynomdivisjon(x^3 + k x - 6, a x - 2)", "cas.polynomialDivisionLeading"),
        ("Polynomdivisjon(t^3 + k*t, t - 1)", "cas.polynomialDivisionVariable"),
        // Uendret.
        ("Polynomdivisjon(x^3 - 6, x - 2)", "{x^2 + 2*x + 4, 2}"),
    ];
    let failures: Vec<String> = table
        .iter()
        .filter(|(input, expected)| code(input) != *expected)
        .map(|(input, expected)| {
            format!("{input}\n    ventet: {expected}\n    fikk:   {}", code(input))
        })
        .collect();
    assert!(failures.is_empty(), "{} avvik:\n{}", failures.len(), failures.join("\n"));
}

/// L2-C-4: dobbel vinkel og familier der bare noen medlemmer er definert, i et intervall.
#[test]
fn double_angles_on_an_interval() {
    exact(&[
        (
            "Løs(2sin(x)cos(x) = 1/2, 0 <= x <= 2π; x)",
            "{x = π/12, x = 5*π/12, x = 13*π/12, x = 17*π/12}",
        ),
        ("Løs(cos(x)/(1 + sin(x)) = 0, 0 <= x <= 2π; x)", "{x = π/2}"),
        ("Løs(sin(x)/(1 + cos(x)) = 0, 0 <= x <= 2π; x)", "{x = 0, x = 2*π}"),
        ("Løs(sin(x)/(1 + cos(x)) = 0, -π <= x <= π; x)", "{x = 0}"),
        // Uendret.
        ("Løs(sin(x)cos(x) = 0, 0 <= x <= 2π; x)", "{x = 0, x = π/2, x = π, x = 3*π/2, x = 2*π}"),
    ]);
}

/// L2-C-12: en logaritme med grunntall som ikke er positivt, eller er 1, finnes ikke.
#[test]
fn logarithm_needs_a_proper_base() {
    let table = [
        ("Løs(log(-2, x) = 2; x)", "cas.undefined"),
        ("Løs(log(1, x) = 2; x)", "cas.undefined"),
        ("Forenkle(log(1, 1))", "cas.undefined"),
        ("Forenkle(log(0, 5))", "cas.undefined"),
        ("Forenkle(log(-π, x))", "cas.undefined"),
        // Uendret: vanlige grunntall.
        ("Løs(log(2, x) = 3; x)", "{x = 8}"),
        ("Løs(log(b, 8) = 3; b)", "{b = 2}"),
        ("Forenkle(log(1/2, 8))", "-3"),
        ("Løs(log(b, 1) = 0; b)", "{0 < b and b < 1, b > 1}"),
    ];
    let failures: Vec<String> = table
        .iter()
        .filter(|(input, expected)| code(input) != *expected)
        .map(|(input, expected)| {
            format!("{input}\n    ventet: {expected}\n    fikk:   {}", code(input))
        })
        .collect();
    assert!(failures.is_empty(), "{} avvik:\n{}", failures.len(), failures.join("\n"));
}

/// L2-C-7: absoluttverdien av et komplekst tall er lengden sqrt(a² + b²).
#[test]
fn abs_of_complex_numbers() {
    exact(&[
        ("Forenkle(abs(3 + 4i))", "5"),
        ("Forenkle(abs(1 + i))", "sqrt(2)"),
        ("Forenkle(abs((1 + i)^3))", "2*sqrt(2)"),
        ("Forenkle(abs(1/(1 + i)))", "sqrt(2)/2"),
        // Uendret: med bokstaver vet vi ikke om delene er reelle.
        ("Forenkle(abs(x + i))", "abs(x + i)"),
        // Fantes på main: `sqrt(i)` ble regnet som et ikke-negativt tall.
        ("Forenkle(abs(sqrt(i)))", "abs(sqrt(i))"),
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

/// Review runde 1, F1: nullpunktene fra de andre faktorene forsvinner ikke når en
/// absoluttverdifaktor er null på et helt intervall.
#[test]
fn abs_factor_keeps_other_zeros() {
    exact(&[
        ("Løs((x - 100)*(abs(x - 1) + abs(x + 1) - 2) > 0)", "{x > 100}"),
        ("Løs((x - 100)*(abs(x - 1) + abs(x + 1) - 2) < 0)", "{x < -1, 1 < x and x < 100}"),
        ("Løs((x - 100)*(abs(x - 1) + abs(x + 1) - 2) >= 0)", "{-1 <= x and x <= 1, x >= 100}"),
        ("Løs((x - 100)*(abs(x - 1) + abs(x + 1) - 2) <= 0)", "{x <= 100}"),
        (
            "Løs((x - 100)*(abs(x - 1) + abs(x + 1) - 2) > 0, -5 <= x <= 200)",
            "{100 < x and x <= 200}",
        ),
        (
            "Løs((x^2 - 4)*(abs(x - 1) + abs(x + 1) - 2) >= 0)",
            "{x <= -2, -1 <= x and x <= 1, x >= 2}",
        ),
        ("Løs((x - 0.5)*(abs(x - 1) + abs(x + 1) - 2) >= 0)", "{x >= -1}"),
        // Nullpunktet ligger mellom knekkpunktene uten å være en faktor (x ≈ 50,01).
        ("Løs(abs(x - 1) + abs(x + 1) - 2 > 1/(x - 50))", "{x < 50, x > 51/2 + 3*sqrt(267)/2}"),
        ("Løs(abs(abs(x) - 1) + abs(x) - 1 > 0)", "{x < -1, x > 1}"),
        ("Løs(abs(1/x - 1) + abs(1/x + 1) - 2 > 0)", "{-1 < x and x < 0, 0 < x and x < 1}"),
    ]);
}

/// Review runde 1, F1 der nullintervallet er utenfor definisjonsmengden (nevner, logaritme).
#[test]
fn abs_zero_interval_outside_the_domain() {
    exact(&[
        ("Løs(1/(abs(x - 1) + abs(x + 1) - 2) > 0)", "{x < -1, x > 1}"),
        ("Løs((x - 100)/(abs(x - 1) + abs(x + 1) - 2) < 0)", "{x < -1, 1 < x and x < 100}"),
        (
            "Løs(ln(abs(x - 1) + abs(x + 1) - 2) < 5)",
            "{-1 - e^5/2 < x and x < -1, 1 < x and x < 1 + e^5/2}",
        ),
        ("Løs(sqrt(abs(x - 1) + abs(x + 1) - 2) >= 0)", "{Alle(x)}"),
    ]);
}

/// Review runde 2, P1: et knekkpunkt der uttrykket er lite, men ikke null (2·10^-7 i x = −1),
/// er ikke et nullpunkt.
#[test]
fn small_values_at_kinks_are_not_zeros() {
    exact(&[
        ("Løs((abs(x) - x)*(abs(x + 1) + 1)/10000000 > 0)", "{x < 0}"),
        ("Løs((abs(x) - x)*(abs(x + 1) + 1)/10000000 >= 0)", "{Alle(x)}"),
        ("Løs((abs(x) - x)*(abs(x + 1) + 1)/10000000 <= 0)", "{x >= 0}"),
        ("Løs((abs(x) - x)*(abs(x + 1) + 1)/10000000 < 0)", "{}"),
        ("Løs((abs(x) - x)*(abs(x - 1/1000) + 1/10^9) > 0)", "{x < 0}"),
        // Sidene er like i flyttall i knekkpunktet x = −1 (10^17 + 2 og 10^17).
        ("Løs((abs(x) - x)*(abs(x + 1) + 1) + 10^17 > 10^17)", "{x < 0}"),
    ]);
    // Knekkpunkter som er samme flyttall, gir en feilmelding, ikke et gjettet svar.
    right_or_refused(&[(
        "Løs(abs(x - 10^17) + abs(x - 10^17 - 1) - 1 > 0)",
        "{x < 100000000000000000, x > 100000000000000001}",
    )]);
}

/// Samme mønster som F2: grenser som er like i flyttall (`10^17 + 4` og `10^17 + 5`), gjør ikke
/// intervallet tomt. Det finnes en løsning `π/2 + 2kπ ≈ 10^17 + 4.23` der.
#[test]
fn float_equal_bounds_are_not_an_empty_interval() {
    let failures: Vec<String> = [
        "Løs(cos(x)/(1 + sin(x)) = 0, 100000000000000004 < x < 100000000000000005)",
        "Løs(cos(x) = 0, 100000000000000004 < x < 100000000000000005)",
    ]
    .iter()
    .filter_map(|input| {
        let got = run_mode(input, Mode::Exact).ok()?;
        (got == "{}").then(|| format!("{input}\n    fikk tomt svar"))
    })
    .collect();
    assert!(failures.is_empty(), "{} avvik:\n{}", failures.len(), failures.join("\n"));
    exact(&[
        ("Løs(x = 1, 10^17 < x < 10^17 + 1)", "{}"),
        ("Løs(cos(x)/(1 + sin(x)) = 0, 0 < x < 2)", "{x = π/2}"),
    ]);
}

/// Review runde 1, F2: sider som skiller seg i siste siffer, er ikke like.
#[test]
fn nearly_equal_sides_are_not_equal() {
    exact(&[
        ("Løs(x + 2000000000001 > x + 2000000000000; x)", "{Alle(x)}"),
        ("Løs(x + 2000000000001 <= x + 2000000000000; x)", "{}"),
        ("Løs(abs(x) + 2000000000001 > abs(x) + 2000000000000; x)", "{Alle(x)}"),
        // Like flyttall: 2^53 + 1 kan ikke skrives som et flyttall.
        ("Løs(x + 2^53 + 1 > x + 2^53)", "{Alle(x)}"),
        // Like sider med røtter: likheten bevises, ellers gir vi opp.
        ("Løs((sqrt(x) + 1)^2 >= x + 2 sqrt(x) + 1)", "{x >= 0}"),
        ("Løs((sqrt(x) + 1)^2 > x + 2 sqrt(x) + 1)", "{}"),
        ("Løs(sin(2x) < 2 sin(x) cos(x), 0 <= x <= 3)", "{}"),
    ]);
}

/// Review runde 1, F3: et vilkår som bare nesten er usant i flyttall, sletter ikke grenen.
#[test]
fn nearly_false_conditions_keep_the_branch() {
    let cases = [
        ("{Når(x = 1, a ≠ 1000000000000)}", "a", "1000000000001", "{x = 1}"),
        ("{Når(x = 1, a > 1000000000000)}", "a", "1000000000001", "{x = 1}"),
        ("{Når(x = 1, a = 1000000000000)}", "a", "1000000000001", "{}"),
        // Et usant `≠`-vilkår er utenfor formelen, ikke «ingen løsning» (T4-C-1).
        (
            "{Når(x = 1, a ≠ 1000000000000)}",
            "a",
            "1000000000000",
            "FEIL: Svaret gjelder bare når a ≠ 1000000000000. Sett verdien inn i likningen, og løs \
             den på nytt.",
        ),
        // Et vilkår som bare er sant i flyttall, faller ikke bort som oppfylt.
        ("{Når(x = 1, a >= 10^17 + 1)}", "a", "10^17", "{}"),
        ("{Når(x = 1, a = 10^16)}", "a", "10^16 + 1", "{}"),
        ("{Når(x = 1, a >= 10^17 + 1)}", "a", "10^17 + 1", "{x = 1}"),
    ];
    let failures: Vec<String> = cases
        .iter()
        .filter_map(|(expr, var, value, expected)| {
            let got = skolecas_cas::substitute(&parse(expr).unwrap(), var, &parse(value).unwrap())
                .map(|e| to_text(&e))
                .unwrap_or_else(|e| format!("FEIL: {e}"));
            (got != *expected).then(|| {
                format!("{expr}, {var} = {value}\n    ventet: {expected}\n    fikk:   {got}")
            })
        })
        .collect();
    assert!(failures.is_empty(), "{} avvik:\n{}", failures.len(), failures.join("\n"));
}
