//! N7: `Asymptote` for funksjoner, `Standardform`, `Typetall`, trappesummer og trapesmetoden.
//! Navnene er forslag fra implementereren, ikke brukerens valg. Tallene her er egne.

use crate::common::run_rows;
use serde_json::to_value;
use setika_api::{CasMode, Session};

fn all(cases: &[(&[&str], &str)]) {
    for (rows, expected) in cases {
        assert_eq!(run_rows(rows), *expected, "{rows:?}");
    }
}

#[test]
fn asymptotes_of_rational_functions() {
    all(&[
        (&["Asymptote((2x + 1)/(x - 3))"], "{x = 3, y = 2}"),
        (&["f(x) := (2x + 1)/(x - 3)", "Asymptote(f)"], "{x = 3, y = 2}"),
        (&["Asymptote((x^2 + 1)/x)"], "{x = 0, y = x}"),
        (&["Asymptote(1/(x^2 - 4); x)"], "{x = -2, x = 2, y = 0}"),
        // Den forkortede faktoren er et hull, ikke en asymptote.
        (&["Asymptote((x^2 - 1)/(x - 1))"], "y = x + 1"),
        (&["Asymptote(x^2)"], "{}"),
    ]);
}

#[test]
fn unknown_numbers_in_the_function_point_to_the_limit_command() {
    // T2-C-6 / E38 (5): feilen sa «Ukjent navn a» uten å vise veien som virker.
    all(&[
        (&["g(x) := (2x + a)/(x - 3)", "Asymptote(g)"], "ERR cas.asymptoteParameters"),
        (&["Asymptote(a/(x - 1))"], "ERR cas.asymptoteParameters"),
        (&["a := 2", "Asymptote(a/(x - 1))"], "{x = 1, y = 0}"),
        // Der utregningen lykkes, svarer `Asymptote` som før (F3).
        (&["Asymptote(a + 1/(x^2 + 1))"], "y = a"),
    ]);
}

#[test]
fn a_tangent_point_with_unknown_numbers_is_still_the_point() {
    // Svaret var `y = b`: funksjonen ble lest som punktet.
    all(&[
        (&["f(x) := x^2", "Tangent(b, f)"], "y = 2*b*x - b^2"),
        (&["f(x) := a x e^(-k x), x >= 0", "Tangent(2/k, f(x))"], "y = -a*x/e^2 + 4*a/(e^2*k)"),
    ]);
}

#[test]
fn asymptotes_of_exponentials_and_logarithms() {
    all(&[
        (&["Asymptote(e^x)"], "y = 0"),
        (&["Asymptote(3 + 2e^(-x))"], "y = 3"),
        (&["Asymptote(ln(x))"], "x = 0"),
        // F6 i kontrollen: `lg` har samme loddrette asymptote som `ln`.
        (&["Asymptote(lg(x))"], "x = 0"),
        (&["f(x) := lg(x), 0 < x <= 10", "Asymptote(f)"], "x = 0"),
    ]);
}

#[test]
fn the_domain_of_the_function_is_respected() {
    let f = |domain: &str| format!("f(x) := (x - 1)/(x - 2), {domain}");
    all(&[
        (&[&f("0 <= x <= 5"), "Asymptote(f)"], "x = 2"),
        (&[&f("3 <= x <= 5"), "Asymptote(f)"], "{}"),
        (&[&f("x >= 3"), "Asymptote(f)"], "y = 1"),
    ]);
}

#[test]
fn asymptote_errors_are_codes() {
    all(&[(&["Asymptote(1/x; x, 2)"], "ERR cas.usage")]);
}

#[test]
fn standard_form_of_exact_numbers() {
    all(&[
        (&["Standardform(4500000)"], "4.5*10^6"),
        (&["Standardform(0.00072)"], "7.2*10^-4"),
        (&["Standardform(0)"], "0"),
        (&["Standardform(1/8)"], "1.25*10^-1"),
        // Et desimaltall inn skal ikke skrives ut som desimaltall igjen.
        (&["Standardform(0.000000678)"], "6.78*10^-7"),
        (&["Standardform(2.5*10^9)"], "2.5*10^9"),
    ]);
}

#[test]
fn standard_form_rounds_to_the_digits_asked_for() {
    all(&[
        (&["Standardform(123456; 3)"], "1.23*10^5"),
        (&["Standardform(1/3; 4)"], "3.333*10^-1"),
        (&["Standardform(-0.0042; 1)"], "-4*10^-3"),
        (&["Standardform(9.96; 2)"], "1*10^1"),
        (&["Standardform((9.19*10^8*1000)/158.99; 2)"], "5.8*10^9"),
    ]);
}

#[test]
fn standard_form_errors_are_codes() {
    all(&[
        (&["Standardform(1/3)"], "ERR cas.standardFormDigits"),
        (&["Standardform(sqrt(2))"], "ERR cas.standardFormDigits"),
        (&["Standardform(x)"], "ERR cas.expectedNumber"),
        (&["Standardform(5; 0)"], "ERR cas.standardFormDigitsRange"),
        (&["Standardform(5; 20)"], "ERR cas.standardFormDigitsRange"),
        (&["Standardform(0; 0)"], "ERR cas.standardFormDigitsRange"),
        (&["Standardform(0; 20)"], "ERR cas.standardFormDigitsRange"),
    ]);
}

#[test]
fn mode_of_a_list() {
    all(&[
        (&["Typetall({1, 2, 2, 3})"], "{2}"),
        (&["Typetall({1, 1, 2, 2, 3})"], "{1, 2}"),
        // Forekommer alle verdiene like ofte, er det ingen typetall (E62 (1), PLs valg).
        (&["Typetall({1, 1, 2, 2})"], "{}"),
        (&["Typetall({1, 2, 3})"], "{}"),
        (&["Typetall({5})"], "{5}"),
        (&["Typetall({5, 5})"], "{5}"),
        (&["Mode({4, 7, 7})"], "{7}"),
        (&["Typetall(3)"], "ERR list.required"),
        (&["Typetall({1, 2}, {3})"], "ERR list.equalLength"),
        (&["Typetall({a, b})"], "ERR list.numbersOnly"),
        // Store hele tall som ligger tett, er ulike verdier (E62 (6)); avrundingsstøy er det ikke.
        (&["Typetall({1000000000000, 1000000000001, 2, 2})"], "{2}"),
        (&["Typetall({1000000000000, 1000000000001, 1000000000001})"], "{1000000000001}"),
        (&["Typetall({0.1 + 0.2, 0.3, 5})"], "{0.3}"),
    ]);
}

/// E62 (1): en frekvenstabell skrives `Kommando(verdier, frekvenser)` for oppsummeringene av én
/// liste med tall (PLs valg). Svaret er det samme som for listen med hver verdi gjentatt.
#[test]
fn summaries_of_a_frequency_table() {
    all(&[
        (&["Typetall({1, 2, 3}, {2, 5, 1})"], "{2}"),
        (&["Typetall({1, 2, 3}, {4, 1, 4})"], "{1, 3}"),
        (&["Typetall({1, 2, 3}, {2, 2, 2})"], "{}"),
        (&["Mode({4, 7}, {3, 1})"], "{4}"),
        (&["Gjennomsnitt({1, 2, 3}, {2, 3, 1})"], "11/6"),
        (&["Snitt({a, b}, {1, 3})"], "a/4 + 3*b/4"),
        (&["Median({1, 2, 3}, {1, 1, 4})"], "3"),
        (&["Median({1, 2, 3}, {2, 0, 2})"], "2"),
        (&["Varians({0, 2}, {1, 1})"], "1"),
        (&["Standardavvik({0, 2}, {3, 3})"], "1"),
        (&["VariansUtvalg({0, 2}, {1, 1})"], "2"),
        (&["Kvartil1({1, 2, 3, 4}, {1, 1, 1, 1})"], "3/2"),
        (&["Kvartil3({1, 2, 3, 4}, {1, 1, 1, 1})"], "7/2"),
        (&["Variasjonsbredde({1, 5, 9}, {2, 3, 0})"], "4"),
        (&["Variasjonsbredde({1, 2}, {1.5, 1})"], "ERR list.frequencies"),
        (&["l := {1, 2, 3}", "n := {2, 3, 1}", "Gjennomsnitt(l, n)"], "11/6"),
        // Frekvensene er antall: hele tall som ikke er negative, ett for hver verdi.
        (&["Gjennomsnitt({1, 2, 3}, {2, 3})"], "ERR list.equalLength"),
        (&["Gjennomsnitt({1, 2}, {2, -1})"], "ERR list.frequencies"),
        (&["Median({1, 2}, {1.5, 1})"], "ERR list.frequencies"),
        // Heltallskravet sjekkes eksakt, ikke i flyttall (C7).
        (&["Snitt({10, 20}, {1 + 10^(-17), 1})"], "ERR list.frequencies"),
        (&["Snitt({10, 20}, {2^2, 6/3})"], "40/3"),
        (&["Snitt({10, 20}, {2.0, 1})"], "13.33333333"),
        (&["Typetall({1, 2}, {a, 1})"], "ERR list.frequencies"),
        (&["Sum({1, 2, 3}, {2, 3, 1})"], "11"),
        (&["Produkt({2, 3}, {3, 1})"], "24"),
        (&["Min({1, 2, 3}, {0, 3, 1})"], "2"),
        (&["Maks({1, 2, 3}, {2, 3, 0})"], "2"),
        // `Antall` er summen av frekvensene, også når verdiene ikke er tall (D401).
        (&["Antall({5, 6, 7}, {4, 5, 6})"], "15"),
        (&["l := {5, 6, 7}", "n := {4, 5, 6}", "1 + Antall(l, 2n)"], "31"),
        (&["A := (1, 2)", "B := (3, 4)", "Antall({A, B}, {2, 3})"], "5"),
        (&["Antall({5, 6}, {0, 0})"], "0"),
        (&["Antall({5, 6}, {1, 2, 3})"], "ERR list.equalLength"),
        (&["Antall({5, 6}, {1, -2})"], "ERR list.frequencies"),
        (&["Antall({5, 6}, {1, 2.5})"], "ERR list.frequencies"),
        (&["Antall({5, 6}, {a, 1})"], "ERR list.frequencies"),
        // Én liste, og ledd skilt med komma, telles som før.
        (&["Antall({3, 8, 12})"], "3"),
        (&["Antall(3, 8, 12)"], "3"),
        (&["Antall((1, 2), (3, 4))"], "2"),
    ]);
}

#[test]
fn step_sums_and_the_trapezoidal_rule() {
    all(&[
        (&["NedreTrappesum(x^2; 0, 4, 4)"], "14"),
        (&["ØvreTrappesum(x^2; 0, 4, 4)"], "30"),
        (&["Trapesmetoden(x^2; 0, 4, 4)"], "22"),
        (&["Trapessum(x^2; 0, 4, 4)"], "22"),
        (&["LowerSum(x^2; 0, 4, 4)"], "14"),
        (&["UpperSum(x^2; 0, 4, 4)"], "30"),
        (&["TrapezoidalRule(x^2; 0, 4, 4)"], "22"),
        (&["NedreTrappesum(x^2; x, 0, 4, 4)"], "14"),
        (&["f(x) := x^2", "NedreTrappesum(f; 0, 4, 4)"], "14"),
        // En funksjon som synker og så stiger: minste og største verdi ligger inne i delen.
        (&["ØvreTrappesum((x - 2)^2; 0, 4, 4)"], "10"),
        (&["NedreTrappesum((x - 2)^2; 0, 4, 4)"], "2"),
        (&["ØvreTrappesum(sin(x); 0, pi, 4)"], "sqrt(2)*π/4 + π/2"),
        (&["NedreTrappesum(sin(x); 0, pi, 4)"], "sqrt(2)*π/4"),
    ]);
}

/// `SumUnder` er et nytt navn på nedre trappesum, med de samme argumentene (#20).
#[test]
fn sum_under_is_the_lower_step_sum() {
    all(&[
        (&["SumUnder(x^2; 0, 4, 4)"], "14"),
        (&["SumUnder(x^2; x, 0, 4, 4)"], "14"),
        (&["f(x) := x^2", "SumUnder(f; 0, 4, 4)"], "14"),
        (&["SumUnder(sin(x); 0, pi, 4)"], "sqrt(2)*π/4"),
        (&["SumUnder(x^2; 0, 4)"], "ERR cas.usageOptions"),
        (&["SumUnder()"], "ERR cas.usageOptions"),
        (&["SumUnder(x^2; 4, 0, 4)"], "ERR cas.stepSumInterval"),
    ]);
}

#[test]
fn step_sum_errors_are_codes() {
    all(&[
        (&["NedreTrappesum(x^2; 4, 0, 4)"], "ERR cas.stepSumInterval"),
        (&["NedreTrappesum(x^2; 0, 4, 0)"], "ERR cas.stepSumParts"),
        (&["NedreTrappesum(x^2; 0, 4, 1.5)"], "ERR cas.stepSumParts"),
        (&["NedreTrappesum(x^2; 0, 4, 5000)"], "ERR cas.stepSumParts"),
        (&["Trapesmetoden(1/x; -1, 1, 4)"], "ERR cas.stepSumPole"),
        (&["Trapesmetoden(sqrt(x); -1, 1, 4)"], "ERR cas.stepSumDomain"),
        (&["Trapesmetoden(x^2; 0, 4)"], "ERR cas.usageOptions"),
    ]);
}

/// Arealet mellom to grafer kan også skrives som et integral av differansen.
#[test]
fn the_area_between_two_graphs_is_an_integral_of_the_difference() {
    all(&[(&["f(x) := x^2", "Integral(abs(f(x) - (x + 2)); x, -1, 2)"], "9/2")]);
}

/// `IntegralMellom(f, g; a, b)` er `Integral(f - g; a, b)` med fortegn (#20): hvilken graf som
/// ligger øverst, avgjør eleven (D368). Hver rad sammenlignes med svaret `Integral` gir, også der
/// `Integral` ikke tar hensyn til en avgrenset definisjonsmengde.
#[test]
fn integral_between_is_the_integral_of_the_difference() {
    let defined: &[&str] = &["f(x) := x^2", "g(x) := x + 2"];
    let restricted: &[&str] = &["f(x) := x^2", "g(x) := x + 2, 0 <= x <= 1"];
    let piecewise: &[&str] = &["h(x) := x, x < 1; 2 - x, x >= 1"];
    let pairs: &[(&[&str], &str, &str)] = &[
        (defined, "IntegralMellom(g, f; -1, 2)", "Integral(g - f; -1, 2)"),
        (defined, "IntegralMellom(f, g; -1, 2)", "Integral(f - g; -1, 2)"),
        (defined, "IntegralMellom(g(x), f(x); -1, 2)", "Integral(g(x) - f(x); -1, 2)"),
        (defined, "IntegralMellom(g(t), f(t); t, -1, 2)", "Integral(g(t) - f(t); t, -1, 2)"),
        (defined, "IntegralMellom(x + 2, f; -1, 2)", "Integral(x + 2 - f; -1, 2)"),
        (defined, "IntegralMellom(g, f; x, -1, 2)", "Integral(g - f; x, -1, 2)"),
        (&[], "IntegralMellom(x + 2, x^2; -1, 2)", "Integral(x + 2 - x^2; -1, 2)"),
        (&[], "IntegralMellom(e^x, 1; 0, 1)", "Integral(e^x - 1; 0, 1)"),
        (&[], "IntegralMellom(k x, x^2; 0, k)", "Integral(k x - x^2; 0, k)"),
        (restricted, "IntegralMellom(g, f; 0, 1)", "Integral(g - f; 0, 1)"),
        (restricted, "IntegralMellom(g, f; -1, 2)", "Integral(g - f; -1, 2)"),
        (piecewise, "IntegralMellom(1, h; 0, 2)", "Integral(1 - h; 0, 2)"),
        (piecewise, "IntegralMellom(h, 1; 0, 2)", "Integral(h - 1; 0, 2)"),
    ];
    for (setup, between, integral) in pairs {
        let with = |last: &str| run_rows(&[setup, &[last][..]].concat());
        assert_eq!(with(between), with(integral), "{between}");
    }
    // Svarene der de er kjent.
    all(&[
        (&["f(x) := x^2", "g(x) := x + 2", "IntegralMellom(g, f; -1, 2)"], "9/2"),
        (&["f(x) := x^2", "g(x) := x + 2", "IntegralMellom(f, g; -1, 2)"], "-9/2"),
        (&["IntegralBetween(x + 2, x^2; -1, 2)"], "9/2"),
        (&["IntegralMellom(sin(x), 0; 0, pi)"], "2"),
        (&["h(x) := x, x < 1; 2 - x, x >= 1", "IntegralMellom(1, h; 0, 2)"], "1"),
        // I en funksjonsdefinisjon er øvre grense variabelen.
        (&["f(x) := x^2", "g(x) := x + 2", "A(t) := IntegralMellom(g, f; -1, t)", "A(2)"], "9/2"),
    ]);
}

/// Feilfunksjonen `erf` (#20): eksakt i 0, odde, med derivert og grenser. Integral uttrykker
/// ikke svar med erf, så de svarene er som før.
#[test]
fn the_error_function() {
    all(&[
        (&["erf(0)"], "0"),
        (&["erf(-x)"], "-erf(x)"),
        (&["erf(1)"], "erf(1)"),
        (&["Numerisk(erf(1); 15)"], "0.842700792949715"),
        (&["Numerisk(erf(-1/2); 15)"], "-0.520499877813047"),
        (&["Deriver(erf(x))"], "2*e^-x^2/sqrt(π)"),
        (&["Deriver(erf(2x))"], "4*e^(-4*x^2)/sqrt(π)"),
        (&["Grense(erf(x); inf)"], "1"),
        (&["Grense(erf(x); -inf)"], "-1"),
        (&["Grense(erf(x^2); inf)"], "1"),
        (&["Løs(erf(x) = 0)"], "x = 0"),
        (&["f(x) := erf(x)", "Deriver(f)"], "2*e^-x^2/sqrt(π)"),
        (&["Integral(e^(-x^2))"], "ERR cas.cannotIntegrate"),
        (&["Integral(e^(-x^2); -inf, inf)"], "sqrt(π)"),
    ]);
    let mut session = Session::new();
    for text in ["erf()", "erf(1, 2)"] {
        let result = to_value(session.cas_eval(1, text, CasMode::Exact)).unwrap();
        assert_eq!(result["code"], "arity", "{text}: {result}");
    }
}

#[test]
fn integral_between_with_the_wrong_arguments_is_an_error() {
    all(&[
        (&["IntegralMellom()"], "ERR cas.usageOptions"),
        (&["IntegralMellom(x, x^2)"], "ERR cas.usageOptions"),
        (&["IntegralMellom(x, x^2; 0)"], "ERR cas.usageOptions"),
        (&["IntegralMellom(x, x^2; 1, 2, 3)"], "ERR cas.usageOptions"),
        (&["IntegralMellom(x, x^2; x, 1, 2, 3)"], "ERR cas.usageOptions"),
        (&["IntegralMellom(1/x, 0; -1, 1)"], "ERR cas.divergentIntegral"),
    ]);
    let mut session = Session::new();
    // Bruksmeldingen nevner kommandoen eleven skrev, ikke `Integral`.
    for text in ["IntegralMellom(x, x^2; 1, 2, 3)", "IntegralMellom(x, x^2)"] {
        let result = to_value(session.cas_eval(1, text, CasMode::Exact)).unwrap();
        assert_eq!(result["row"]["error"]["params"]["name"], "IntegralMellom", "{text}: {result}");
    }
    for (text, code) in [
        ("IntegralMellom(x, x^2, 0, 1)", "parse.optionsSemicolon"),
        ("IntegralMellom(x; 0, 1)", "parse.optionsMain"),
        ("IntegralMellom(x, x^2; )", "parse.optionsEmpty"),
    ] {
        let result = to_value(session.cas_eval(1, text, CasMode::Exact)).unwrap();
        assert_eq!(result["code"], code, "{text}: {result}");
    }
}

/// Valgene står etter semikolon: et komma foran dem er en feil med riktig skrivemåte.
#[test]
fn options_after_a_comma_are_refused_with_the_semicolon_form() {
    let mut session = Session::new();
    for text in [
        "Standardform(5, 2)",
        "NedreTrappesum(x^2, 0, 4, 4)",
        "SumUnder(x^2, 0, 4, 4)",
        "Trapesmetoden(x^2, 0, 4, 4)",
    ] {
        let result = to_value(session.cas_eval(1, text, CasMode::Exact)).unwrap();
        assert_eq!(result["code"], "parse.optionsSemicolon", "{text}: {result}");
    }
}

/// Navnet deles med kjeglesnittet: `Asymptote(h, 1)` er fortsatt den ene asymptoten til en hyperbel.
#[test]
fn asymptote_of_a_conic_is_still_a_figure() {
    use crate::common::eval;
    use setika_api::InputResult;
    let mut s = Session::new();
    for t in
        ["F = (-3, 0)", "G = (3, 0)", "h = Hyperbel(F, G, 2)", "Asymptote(h)", "Asymptote(h, 1)"]
    {
        assert!(matches!(eval(&mut s, t), InputResult::Ok { .. }), "{t}");
    }
}

fn sign(text: &str) -> String {
    let mut s = Session::new();
    let row = to_value(crate::common::put(&mut s, text)).unwrap();
    row["result"][0]["sign"].as_str().unwrap_or("").to_owned()
}

/// Et avrundet svar er tilnærmet (som `Numerisk`), så radene som bruker det får `≈`. Et tall som
/// ikke ble avrundet, står som eksakt.
#[test]
fn standard_form_marks_a_rounded_answer_as_approximate() {
    for text in ["Standardform(1/3; 3)", "Standardform(123456; 3)", "Standardform(sqrt(2)*10^8; 4)"]
    {
        assert_eq!(sign(text), "approx", "{text}");
    }
    for text in ["Standardform(1200000; 3)", "Standardform(4500000)", "Standardform(0.00072; 5)"] {
        assert_eq!(sign(text), "equals", "{text}");
    }
}

/// Definisjonsmengden kan ha et hull mellom endene: ingen sum av en funksjon som ikke finnes der.
#[test]
fn step_sums_refuse_a_gap_in_the_domain() {
    for command in ["Trapesmetoden", "NedreTrappesum", "ØvreTrappesum"] {
        let text = format!("{command}(sqrt(x^2 - 1); -2, 2, 1)");
        assert_eq!(run_rows(&[&text]), "ERR cas.stepSumDomain", "{text}");
    }
    // Hele intervallet i definisjonsmengden gir fortsatt svar.
    assert!(!run_rows(&["Trapesmetoden(sqrt(x^2 - 1); 1, 3, 2)"]).starts_with("ERR"));
}

/// `tan` og de andre periodiske funksjonene gir asymptotene i en avgrenset definisjonsmengde.
#[test]
fn periodic_asymptotes_inside_a_bounded_domain() {
    all(&[
        (&["f(x) := tan(x), 0 <= x <= pi", "Asymptote(f)"], "x = π/2"),
        (&["f(x) := cot(x), 1 <= x <= 4", "Asymptote(f)"], "x = π"),
        (&["f(x) := tan(x), 0 <= x <= 1", "Asymptote(f)"], "{}"),
        (&["f(x) := tan(x), x >= 0", "Asymptote(f)"], "ERR cas.asymptotePeriodic"),
    ]);
}

/// E62 (2): uten avgrenset definisjonsmengde er polene en familie med heltallsparameter. Hevede
/// poler (`tan(x)·cos(x)`) er ingen asymptoter, og et blandet tilfelle (`x/sin(x)`, hevet i 0)
/// gir fortsatt feilen.
#[test]
fn periodic_asymptotes_are_families() {
    all(&[
        (&["Asymptote(tan(x))"], "x = π/2 + k·π (k ∈ ℤ)"),
        (&["Asymptote(1/cos(2x))"], "x = π/4 + k·π/2 (k ∈ ℤ)"),
        (&["Asymptote(1/(1 + sin(x)))"], "x = -π/2 + k·2π (k ∈ ℤ)"),
        (&["Asymptote(tan(x) + 1/x)"], "x = 0 ∨ x = π/2 + k·π (k ∈ ℤ)"),
        (&["Asymptote(tan(x)*cos(x))"], "{}"),
        (&["Asymptote(1/(x + sin(x)))"], "{x = 0, y = 0}"),
    ]);
}

/// F1 (rettingsrunden for E62 (2)): et medlem av familien der en faktor uten `sin` og `cos` er
/// null, er ingen asymptote og står som unntak. Fem prøvemedlemmer avgjør ikke familien alene.
#[test]
fn periodic_asymptote_families_list_their_exceptions() {
    all(&[
        (&["Asymptote((x - 3pi)/sin(x))"], "x = k·π (k ∈ ℤ, k ≠ 3)"),
        (&["Asymptote(x/sin(x))"], "x = k·π (k ∈ ℤ, k ≠ 0)"),
        (&["Asymptote((x - 1)(x + 2)/sin(pi x))"], "x = k (k ∈ ℤ, k ≠ -2, k ≠ 1)"),
        (&["Asymptote((x^2 + 1)/sin(x))"], "x = k·π (k ∈ ℤ)"),
        (&["Asymptote(x^2 tan(x))"], "x = π/2 + k·π (k ∈ ℤ)"),
        (&["Asymptote(ln(cos(x)))"], "x = π/2 + k·π (k ∈ ℤ)"),
        (&["Asymptote(tan(x) + x)"], "x = π/2 + k·π (k ∈ ℤ)"),
        // Det som ikke kan avgjøres for hver k, gir feilkoden med råd om et intervall.
        (&["Asymptote(x/sin(x) - 3pi/sin(x))"], "ERR cas.asymptotePeriodic"),
        (&["Asymptote(x tan(x) - 3pi tan(x))"], "ERR cas.asymptotePeriodic"),
        (&["Asymptote(ln(x) tan(x))"], "ERR cas.asymptotePeriodic"),
        (&["f(x) := x/sin(x), -1 <= x <= 4", "Asymptote(f)"], "x = π"),
    ]);
}

/// Et tall delt på en nevner med dobbel rot går mot ∞ med fortegnet fra den første deriverte som
/// ikke er null; før ga det «ingen grense» (E62 (2)).
#[test]
fn a_double_pole_has_a_signed_infinite_limit() {
    all(&[
        (&["Grense(1/(1 + sin(x)); x, -π/2)"], "∞"),
        (&["Grense(-1/(1 - cos(x)); x, 0)"], "-∞"),
        (&["Grense(1/x; x, 0)"], "ERR cas.noLimit"),
    ]);
}

/// E63 (6): en innebygd funksjon av en liste regnes ledd for ledd, som regning med lister.
#[test]
fn builtin_functions_of_a_list_act_on_each_item() {
    all(&[
        (&["ln({1, 2})"], "{0, ln(2)}"),
        (&["sqrt({4, 9})"], "{2, 3}"),
        (&["abs({-1, 2})"], "{1, 2}"),
    ]);
}

/// E21 (2): tangenten til en kurve gitt ved en likning i x og y, med gradienten i punktet.
#[test]
fn tangents_to_implicit_curves() {
    let folium = "c: x^3 + y^3 = 3x y";
    all(&[
        (&[folium, "Tangent((3/2, 3/2), c)"], "l: y = 3 - x"),
        (&[folium, "Tangent((0, 0), c)"], "ERR cas.tangentSingular"),
        (&[folium, "Tangent((1, 1), c)"], "ERR cas.tangentOffCurve"),
        (&["Tangent((3, 4), x^2 + y^2 = 25)"], "l: y = 25/4 - 3*x/4"),
        (&["Tangent((5, 0), x^2 + y^2 = 25)"], "l: x = 5"),
        (&["k: x^2 + y^2 = 25", "Tangent((3, 4), k)"], "l: y = 25/4 - 3*x/4"),
        // F3: en svært liten, men eksakt ikke-null F_y gir ikke en loddrett linje.
        (&["Tangent((0, 0), x + y/10000000000 = 0)"], "l: y = -10000000000*x"),
    ]);
}

/// E94: et punkt utenfor kurven gir tangentene gjennom punktet, som for grafer. Inne i sirkelen
/// finnes ingen, og raden sier det i stedet for å stå som skrevet (figuren kan ikke lage linjen).
#[test]
fn tangents_to_implicit_curves_through_a_point() {
    all(&[
        (&["Tangent((0, 0), x^2 + y^2 = 1)"], "ERR cas.noTangentFromPoint"),
        (&["k: x^2 + y^2 = 1", "Tangent((0, 0), k)"], "ERR cas.noTangentFromPoint"),
        (&["Tangent((0, 0), x^2/4 + y^2 = 1)"], "ERR cas.noTangentFromPoint"),
        (
            &["Tangent((2, 0), x^2 + y^2 = 1)"],
            "y = sqrt(3)*x/3 - 2*sqrt(3)/3 ∨ y = 2*sqrt(3)/3 - sqrt(3)*x/3",
        ),
        (&["Tangent((0, 3), x^2 - y^2 = 1)"], "y = sqrt(10)*x + 3 ∨ y = 3 - sqrt(10)*x"),
        (&["Tangent((5, 5), x^2 + y^2 = 25)"], "{y = 5, x = 5}"),
        // U2: en sirkel skrevet som `Sirkel(…)` svarer som likningen.
        (&["Tangent((0, 0), Sirkel((0, 0), 1))"], "ERR cas.noTangentFromPoint"),
        (&["c := Sirkel((0, 0), 1)", "Tangent((0, 0), c)"], "ERR cas.noTangentFromPoint"),
        (&["Tangent((1/2, 0), Sirkel((0, 0), (1, 0)))"], "ERR cas.noTangentFromPoint"),
        (
            &["Tangent((2, 0), Sirkel((0, 0), 1))"],
            "y = sqrt(3)*x/3 - 2*sqrt(3)/3 ∨ y = 2*sqrt(3)/3 - sqrt(3)*x/3",
        ),
    ]);
}

/// E21 (3): tangentene til en graf gjennom et punkt utenfor den, etter stigende røringspunkt, og
/// `Tangent(P, f, n)` for tangent nr. n.
#[test]
fn tangents_through_a_point_off_the_graph() {
    all(&[
        (&["Tangent((0, -1), x^2)"], "y = -2*x - 1 ∨ y = 2*x - 1"),
        (&["Tangent((1, 0), x^2)"], "y = 0 ∨ y = 4*x - 4"),
        (&["Tangent((3, 2), sqrt(x))"], "y = x/2 + 1/2 ∨ y = x/6 + 3/2"),
        (&["Tangent((0, 0), ln(x))"], "l: y = x/e"),
        (&["f(x) := x^2", "Tangent((0, -1), f, 2)"], "l: y = 2*x - 1"),
        (&["f(x) := x^2", "Tangent((0, -1), f, 3)"], "ERR cas.tangentNumber"),
        (&["Tangent((0, 1), x^2)"], "ERR cas.noTangentFromPoint"),
        (&["Tangent((0, 2), sin(x))"], "ERR cas.tangentsFromPoint"),
        // F4: to røringspunkter med samme linje gir én tangent, og nummereringen følger den.
        (&["Tangent((0, 0), (x^2 - 1)^2)"], "l: y = 0"),
        (&["Tangent((0, 0), (x^2 - 1)^2, 2)"], "ERR cas.tangentNumber"),
        // På grafen er det tangenten i punktet, som før.
        (&["Tangent((1, 1), x^2)"], "l: y = 2*x - 1"),
    ]);
}

/// Alle svarlinjene i siste rad: tegnet (`gir`, `≈`, `=`) og teksten.
fn result_lines(rows: &[&str]) -> Vec<String> {
    let mut session = crate::common::ten_digits();
    let mut last = Vec::new();
    for (i, text) in rows.iter().enumerate() {
        let setika_api::CasResult::Ok { row } = session.cas_eval(i + 1, text, CasMode::Exact)
        else {
            panic!("{text}: kunne ikke leses")
        };
        last = row.result.iter().map(|l| format!("{:?} {}", l.sign, l.value.text)).collect();
    }
    last
}

/// E100: tangentene figuren lager fra et punkt til en sirkel, står eksakt på raden, som svaret
/// motoren ga. Et tall regnet med flyttall står aldri med «gir».
#[test]
fn named_tangents_from_the_figure_are_exact() {
    let lines = result_lines(&["A := (2, 0)", "c := Sirkel((0, 0), 1)", "Tangent(A, c)"]);
    assert_eq!(
        lines[..3],
        [
            "Gives y = sqrt(3)*x/3 - 2*sqrt(3)/3 ∨ y = 2*sqrt(3)/3 - sqrt(3)*x/3",
            "Gives l: y = 2*sqrt(3)/3 - sqrt(3)*x/3",
            "Approx l: y = -0.5773502692x + 1.154700538",
        ],
        "{lines:?}"
    );
    assert!(lines.iter().all(|l| !(l.starts_with("Gives") && l.contains('.'))), "{lines:?}");
    let lines = result_lines(&["Tangent((5, 5), Sirkel((0, 0), 5))"]);
    assert!(lines.iter().any(|l| l == "Gives l: y = 5" || l == "Gives m: y = 5"), "{lines:?}");
    assert!(lines.iter().all(|l| !(l.starts_with("Gives") && l.contains('.'))), "{lines:?}");
    // C6: langt ute får hver linje sin egen likning, aldri den andre tangentens.
    let lines = result_lines(&[
        "A := (10000000002, 0)",
        "c := Sirkel((10000000000, 0), 1)",
        "Tangent(A, c)",
    ]);
    for name in ["f", "g"] {
        let approx = lines.iter().find(|l| l.starts_with(&format!("Approx {name}: y = ")));
        let exact = lines.iter().find(|l| l.starts_with(&format!("Gives {name}: y = ")));
        if let (Some(approx), Some(exact)) = (approx, exact) {
            let falling = approx.contains("y = -");
            assert_eq!(exact.contains("- sqrt(3)*x/3"), falling, "{lines:?}");
        }
    }
}

/// C8: `{}` fra `Typetall` fordi alle verdiene forekommer like ofte, har en merknad på raden og i
/// Kalkulator, så eleven ser at det ikke er et tomt søk.
#[test]
fn no_mode_is_explained() {
    use setika_api::{CalcResult, CasResult};
    let note = |text: &str| {
        let mut s = Session::new();
        match s.cas_eval(1, text, CasMode::Exact) {
            CasResult::Ok { row } => row.note.map(|n| n.code),
            other => panic!("{text}: {other:?}"),
        }
    };
    assert_eq!(note("Typetall({1, 2, 3})").as_deref(), Some("cas.noMode"));
    assert_eq!(note("Typetall({1, 2}, {3, 3})").as_deref(), Some("cas.noMode"));
    assert_eq!(note("t := Typetall({4, 7})").as_deref(), Some("cas.noMode"));
    assert_eq!(note("Typetall({1, 1, 2})"), None);
    let s = Session::new();
    match s.calculate("Typetall({1, 2, 3})", &[]) {
        CalcResult::Ok { answer } => {
            assert_eq!(answer.note.map(|n| n.code).as_deref(), Some("cas.noMode"));
        }
        CalcResult::Error { error, .. } => panic!("{}", error.message),
    }
}

/// Maks og Min med flere ledd tar ikke med definisjonsmengden til en funksjon i leddene, så de
/// gir en feil i stedet for verdien utenfor mengden (review F1).
#[test]
fn extremes_of_several_terms_with_a_restricted_function_are_an_error() {
    let f = "f(x) := 2x, 0 <= x <= 1";
    for row in [
        "Bytt(Maks(f(x), x); x, 3)",
        "Bytt(Min(f(x), x); x, 3)",
        "Bytt(max(f(x), x); x, 3)",
        "Bytt(min(f(x), x); x, 3)",
        "Maks(f(x), x)",
        "g(x) := Maks(f(x), x)",
        "g(x) := max(f(x), x)",
        "Bytt(Maks({f(x), x}); x, 3)",
        "Bytt(max({f(x), x}); x, 3)",
    ] {
        let got = run_rows(&[f, row]);
        assert!(got.starts_with("ERR "), "{row}: {got}");
    }
    // Uten mengde og med ett ledd er svarene som før.
    all(&[
        (&["f(x) := 2x", "Bytt(Maks(f(x), x); x, 3)"], "6"),
        (&[f, "Maks(f)"], "2"),
        (&["Maks(3, 5)"], "5"),
    ]);
}

/// Et bestemt integral over et intervall som ikke ligger i definisjonsmengden, er en feil, både
/// for Integral og IntegralMellom (review F2). Innenfor mengden er svaret som før.
#[test]
fn a_definite_integral_outside_the_domain_is_an_error() {
    let f = "f(x) := 2x, 0 <= x <= 1";
    for row in [
        "Integral(f; 0, 2)",
        "Integral(f; -1, 1)",
        "Integral(f(x); x, 0, 2)",
        "Integral(f(x) + 1; 0, 2)",
        "Integral(f; 2, 0)",
        "IntegralMellom(f, 0; 0, 2)",
        "IntegralMellom(0, f; 0, 2)",
        "Integral(f(2x); 0, 1)",
        "Integral(f; 0, inf)",
    ] {
        let got = run_rows(&[f, row]);
        assert!(got.starts_with("ERR "), "{row}: {got}");
    }
    all(&[
        (&[f, "Integral(f; 0, 1)"], "1"),
        (&[f, "Integral(f; 1/2, 1)"], "3/4"),
        (&[f, "Integral(f; 1, 0)"], "-1"),
        (&[f, "IntegralMellom(f, 0; 0, 1)"], "1"),
        (&[f, "Integral(f)"], "x^2, 0 <= x <= 1"),
        (&["h(x) := x, x < 1; 2 - x, x >= 1", "Integral(h; 0, 2)"], "1"),
        (&["q(x) := sqrt(x)", "Integral(q; 0, 4)"], "16/3"),
        // Mengden til `f(2x)` er `0 <= 2x <= 1`.
        (&[f, "Integral(f(2x); 0, 1/2)"], "1/2"),
        (&[f, "Integral(f(x - 1); 1, 2)"], "1"),
        (&["u(x) := 1/x^2, x >= 1", "Integral(u; 1, inf)"], "1"),
        (&["u(x) := 1/x^2, x >= 1", "Integral(u; 0, inf)"], "ERR cas.integralOutsideDomain"),
        // Med en bokstav som grense arver svaret mengden (#152).
        (&[f, "A(t) := Integral(f; 0, t)"], "A(t) = t^2, 0 <= t <= 1"),
        (&[f, "Integral(f; 0, k)"], "k^2, 0 <= k <= 1"),
        (&["A(t) := Integral(2x; 0, t)", "A(3)"], "9"),
    ]);
}

/// To funksjoner med ulike parameternavn integreres i samme variabel (review F3).
#[test]
fn functions_with_different_parameter_names_are_integrated_in_one_variable() {
    let setup: &[&str] = &["f(x) := x", "g(t) := t"];
    for row in ["IntegralMellom(f, g; 0, 1)", "Integral(f - g; 0, 1)", "Integral(f - g; x, 0, 1)"] {
        assert_eq!(run_rows(&[setup, &[row][..]].concat()), "0", "{row}");
    }
    all(&[
        (&["f(x) := x", "g(t) := t", "Integral(f(x) - g; 0, 1)"], "0"),
        (&["f(x) := x", "g(t) := t", "Integral(f - g; t, 0, 1)"], "0"),
        (&["f(x) := x", "g(t) := t", "Integral(f + g)"], "x^2"),
        (&["p(s) := s^2", "q(t) := t", "Integral(p - q; 0, 1)"], "-1/6"),
        // Med en annen bokstav og ingen av funksjonene i x er variabelen ikke gitt.
        (&["p(s) := s^2", "q(t) := t", "Integral(k*p - q; 0, 1)"], "ERR cas.ambiguousVariable"),
        (&["p(s) := s^2", "q(t) := t", "Integral(k*p - q; s, 0, 1)"], "k/3 - 1/2"),
        // En fri `x` er variabelen også for funksjonen i `t`.
        (&["g(t) := t", "Integral(g - x; 0, 1)"], "0"),
        (&["g(t) := t", "IntegralMellom(g, x; 0, 1)"], "0"),
        (&["g(t) := t", "Integral(k*g; 0, 1)"], "k/2"),
        // Samme regel for de andre kommandoene som tar en funksjon.
        (&["f(x) := x", "g(t) := t", "Deriver(f - g)"], "0"),
        (&["f(x) := x", "g(t) := t", "Deriver(f + g)"], "2"),
    ]);
}

/// `Løs(f = g)` med ulike parameternavn løses i én felles variabel, som Integral og Deriver (#151).
#[test]
fn an_equation_of_functions_with_different_parameter_names_is_solved_in_one_variable() {
    let g: &str = "g(t) := 2t + 3";
    all(&[
        (&["f(x) := x", "g(t) := t", "Løs(f = g)"], "{x ∈ ℝ}"),
        (&["f(x) := x", "g(t) := t", "Løs(f = 2g - 3)"], "x = 3"),
        (&["f(x) := x^2", g, "Løs(f = g)"], "x = -1 ∨ x = 3"),
        (&["f(s) := s^2", g, "Løs(f = g)"], "s = -1 ∨ s = 3"),
        // En variabel eleven har skrevet, styrer, og et navn med verdi blir ikke variabelen.
        (&["f(s) := s^2", g, "Løs(f = g; t)"], "t = -1 ∨ t = 3"),
        (&["s := 5", "f(s) := s^2", g, "Løs(f = g)"], "t = -1 ∨ t = 3"),
        // En bokstav som står fritt i en av funksjonene, er en parameter (kontroll S23 F6).
        (&["f(s) := s", "g(t) := t + s", "Løs(f = g)"], "{t ∈ ℝ når s = 0, {} når s ≠ 0}"),
        (&["f(s) := s", "g(t) := t + s", "Løs(f = g; s)"], "ERR cas.ambiguousVariable"),
        // En kommando inni har sin egen variabel (review S23b F1).
        (&["f(t) := 2t", "Løs(Deriver(f; t) = x; x)"], "x = 2"),
        (&["f(t) := t^2", "Løs(Integral(f; 0, 1) = x; x)"], "x = 1/3"),
        (&["f(t) := t^2", "Løs(Integral(f) = x; x)"], "x = t^3/3"),
        (&["f(t) := 2t", "g(x) := x^2", "Løs(Deriver(f; t) = g)"], "x = -sqrt(2) ∨ x = sqrt(2)"),
        // Mengden på hver side gjelder.
        (&["f(x) := x^2, 0 <= x <= 2", g, "Løs(f = g)"], "{}"),
        (&["f(x) := x^2, 0 <= x <= 4", g, "Løs(f = g)"], "x = 3"),
        (&["f(x) := x^2", "g(t) := 2t + 3, 0 <= t <= 2", "Løs(f = g)"], "{}"),
        (&["f(x) := x^2", "g(t) := 2t + 3, -2 <= t <= 2", "Løs(f = g)"], "x = -1"),
        // En parameter i funksjonen er ingen variabel.
        (&["f(x) := x^2", "g(t) := a t", "Løs(f = g)"], "x = 0 ∨ x = a"),
        // Én funksjon er som før.
        (&["f(t) := t^2", "Løs(f = 4)"], "t = -2 ∨ t = 2"),
    ]);
}

/// Har alle funksjonene argumenter, skrives ingenting om, og en variabel eleven har skrevet,
/// styrer (kontroll S17 F1).
#[test]
fn a_written_variable_and_called_functions_keep_their_meaning() {
    let f: &[&str] = &["f(x) := x^2"];
    all(&[
        (&[f, &["Deriver(f(x) - f(a); x)"][..]].concat(), "2*x"),
        (&[f, &["Integral(f(x) - f(a); x)"][..]].concat(), "x^3/3 - a^2*x"),
        (&[f, &["Deriver(f(x) + a)"][..]].concat(), "2*x"),
        (&[f, &["Deriver(f - f(a); x)"][..]].concat(), "2*x"),
        (&["f(x) := x", "g(t) := t", "Deriver(f - g; x)"], "0"),
    ]);
}

/// Sjekken av mengden gjelder bare integraler: Taylor er i samme familie, men grensene er et punkt
/// og en grad (kontroll S17 F2).
#[test]
fn taylor_of_a_restricted_function_is_not_an_integral() {
    let f = "f(x) := x^2, -1 <= x <= 1";
    all(&[
        (&[f, "Taylor(f; 0, 3)"], "x^2"),
        (&[f, "Taylor(f(x); x, 0, 3)"], "x^2"),
        (&[f, "Integral(f; 0, 2)"], "ERR cas.integralOutsideDomain"),
        (&[f, "IntegralMellom(f, 0; 0, 2)"], "ERR cas.integralOutsideDomain"),
    ]);
}

/// En betingelse som ikke er lineær (`0 <= x^2 <= 1` fra `f(x^2)`), avgjøres med største og
/// minste verdi på intervallet. «Utenfor» bare når et punkt utenfor er funnet; ellers en egen
/// kode (kontroll S17 F3).
#[test]
fn a_nonlinear_domain_condition_is_decided_or_named_undecided() {
    let f = "f(x) := x^2, 0 <= x <= 1";
    all(&[
        (&[f, "Integral(f(x^2); 0, 1)"], "1/5"),
        (&[f, "Integral(f(x^2); -1, 1)"], "2/5"),
        (&[f, "Integral(f(sqrt(x)); 0, 1)"], "1/2"),
        (&[f, "Integral(f(x^2); 0, 2)"], "ERR cas.integralOutsideDomain"),
        (&[f, "Integral(f(sin(x)); 0, 2pi)"], "ERR cas.integralOutsideDomain"),
        (&[f, "Integral(f(x^2); 0, inf)"], "ERR cas.integralOutsideDomain"),
        // Minste verdi av ln-argumentet nås ikke i 0, så det kan ikke avgjøres her.
        (&["g(x) := ln(x), x > 0", "Integral(g(x^2); 1, 2)"], "4*ln(2) - 2"),
        (&["g(x) := ln(x), x > 0", "Integral(g(x^2); 0, 1)"], "ERR cas.integralDomainUnknown"),
    ]);
}

/// `Invers(f)` er den omvendte funksjonen. Definisjonsmengden er verdimengden til f; er f ikke
/// én-til-én, eller kan det ikke avgjøres, er svaret en feil (#20, eierens valg O2).
#[test]
fn the_inverse_of_a_function_lives_on_the_range() {
    all(&[
        (&["f(x) := 2x + 3", "Invers(f)"], "x/2 - 3/2"),
        (&["f(x) := 2x + 3, 0 <= x <= 1", "Invers(f)"], "x/2 - 3/2, 3 <= x <= 5"),
        (&["f(x) := e^x", "Invers(f)"], "ln(x), x > 0"),
        (&["f(x) := ln(x)", "Invers(f)"], "e^x"),
        (&["f(x) := x^3, 1 <= x <= 2", "Invers(f)"], "cbrt(x), 1 <= x <= 8"),
        (&["Invers(2x + 3)"], "x/2 - 3/2"),
        // Den omvendte kan defineres og brukes, og gjelder bare på verdimengden.
        (&["f(x) := 2x + 3, 0 <= x <= 1", "g(x) := Invers(f)", "g(4)"], "1/2"),
        (&["f(x) := 2x + 3, 0 <= x <= 1", "g(x) := Invers(f)", "g(6)"], "ERR cas.undefinedAt"),
        // Inni en annen kommando følger verdimengden med.
        (&["f(x) := 2x + 3, 0 <= x <= 1", "Løs(Invers(f) = 2)"], "{}"),
        (&["f(x) := 2x + 3, 0 <= x <= 1", "Løs(Invers(f) = 1/2)"], "x = 4"),
        // Ikke én-til-én: to x-verdier med samme funksjonsverdi.
        (&["f(x) := x^2", "Invers(f)"], "ERR fn.notOneToOne"),
        (&["f(x) := abs(x)", "Invers(f)"], "ERR fn.notOneToOne"),
        (&["f(x) := tan(x)", "Invers(f)"], "ERR fn.notOneToOne"),
        (&["f(x) := sin(x)", "Invers(f)"], "ERR fn.notOneToOne"),
        // Vilkår som følger av hverandre, er ett vilkår, og to vilkår er ett intervall (#199).
        (&["Invers(sqrt(x) - 1)"], "x^2 + 2*x + 1, x >= -1"),
        (&["Invers(x^(3/2))"], "x^(2/3), x >= 0"),
        (&["f(x) := atan(x)", "Invers(f)"], "tan(x), -π/2 < x < π/2"),
        (&["f(x) := 1000/(1 + 9*e^(-x))", "g(x) := Invers(f)", "g(1000)"], "ERR cas.undefinedAt"),
        // Kan ikke avgjøres sikkert: en feil, aldri en gjetning.
        (&["f(x) := x^3 + x", "Invers(f)"], "ERR fn.inverseUnknown"),
        (&["f(x, y) := x + y", "Invers(f)"], "ERR fn.notOneVariable"),
        (&["Invers(a x + b)"], "ERR fn.notOneVariable"),
        (&["Invers()"], "ERR cas.usage"),
        (&["f(x) := x", "g(x) := 2x", "Invers(f, g)"], "ERR cas.usage"),
        // Matriseinversen er den samme kommandoen og virker som før.
        (&["Invers([[1, 2], [3, 4]])"], "[[-2, 1], [3/2, -1/2]]"),
        (&["A := [[2, 0], [0, 4]]", "Invers(A)"], "[[1/2, 0], [0, 1/4]]"),
        (&["Invers(5)"], "ERR cas.expectedMatrix"),
    ]);
}

/// #164: på et lukket intervall der `Løs` med mengden ikke kan avgjøre betingelsene, gir
/// `Invers` grenen fra `Løs` uten mengden når den er bevist omvendt: definert på hele
/// verdimengden og med nøyaktig intervallet som verdier. Ikke én-til-én på intervallet gir en feil.
#[test]
fn the_inverse_on_a_closed_interval_picks_the_proven_branch() {
    all(&[
        (&["f(x) := x^2, 0 <= x <= 1", "Invers(f)"], "sqrt(x), 0 <= x <= 1"),
        (&["f(x) := x^2, 0 <= x <= 1", "Invers(f(x))"], "sqrt(x), 0 <= x <= 1"),
        (&["f(x) := x^2, 0 <= x <= 2", "Invers(f)"], "sqrt(x), 0 <= x <= 4"),
        (&["f(x) := x^2, -1 <= x <= 0", "Invers(f)"], "-sqrt(x), 0 <= x <= 1"),
        (&["f(x) := (x - 1)^2, 0 <= x <= 1", "Invers(f)"], "1 - sqrt(x), 0 <= x <= 1"),
        (&["f(x) := sqrt(x), 0 <= x <= 4", "Invers(f)"], "x^2, 0 <= x <= 2"),
        (&["f(x) := 1/x, 1 <= x <= 2", "Invers(f)"], "1/x, 1/2 <= x <= 1"),
        (&["f(x) := x^2, 0 <= x <= 1", "g(x) := Invers(f)", "g(1/4)"], "1/2"),
        (&["f(x) := x^2, 0 <= x <= 1", "g(x) := Invers(f)", "g(2)"], "ERR cas.undefinedAt"),
        (&["f(x) := x^2, 0 <= x <= 1", "g(x) := Invers(f)", "Invers(g)"], "x^2, 0 <= x <= 1"),
        (&["f(x) := x^2, -1 <= x <= 1", "Invers(f)"], "ERR fn.inverseUnknown"),
        (&["f(x) := x^2 - 2x, 0 <= x <= 3", "Invers(f)"], "ERR fn.inverseUnknown"),
    ]);
}

/// #164: en åpen ende der funksjonen er definert, bevises som den lukkede, og verdien i enden står
/// utenfor verdimengden, på riktig side for en avtakende funksjon (D372). Er funksjonen ikke
/// definert i den åpne enden, eller er enden uendelig, står feilen.
#[test]
fn the_inverse_on_an_interval_with_an_open_end_leaves_out_its_value() {
    all(&[
        (&["f(x) := x^2, 0 < x <= 1", "Invers(f)"], "sqrt(x), 0 < x <= 1"),
        (&["f(x) := x^2, 0 < x <= 1", "Invers(f(x))"], "sqrt(x), 0 < x <= 1"),
        (&["f(x) := x^2, 0 < x <= 2", "Invers(f)"], "sqrt(x), 0 < x <= 4"),
        (&["f(x) := x^2, 0 <= x < 1", "Invers(f)"], "sqrt(x), 0 <= x < 1"),
        (&["f(x) := x^2, 0 < x < 1", "Invers(f)"], "sqrt(x), 0 < x < 1"),
        (&["f(x) := 2 - x, 0 < x <= 1", "Invers(f)"], "2 - x, 1 <= x < 2"),
        (&["f(x) := 1/x, 1 < x <= 2", "Invers(f)"], "1/x, 1/2 <= x < 1"),
        (&["f(x) := sqrt(x), -1 < x <= 4", "Invers(f)"], "x^2, 0 <= x <= 2"),
        (&["f(x) := x^2, x > 0", "Invers(f)"], "sqrt(x), x > 0"),
        (&["f(x) := x^2, -1 < x <= 1", "Invers(f)"], "ERR fn.inverseUnknown"),
    ]);
}

/// Bokstaven for funksjonsverdien i `Invers` velges utenom alle navn i funksjonskroppen og
/// mengden, ikke bare i kallet `f(x)` (review Invers F1).
#[test]
fn the_inverse_keeps_the_parameters_of_the_function() {
    all(&[
        (&["f(x) := x - y", "Invers(f)"], "x + y"),
        (&["f(x) := a x + k", "Invers(f)"], "(x - k)/a, a != 0"),
        (&["g(x) := x - y", "f(x) := g(x) + 1", "Invers(f)"], "x + y - 1"),
        // En bokstav med verdi (som en glider) er en konstant i funksjonen.
        (&["b := 3", "f(x) := x - b", "g(x) := Invers(f)", "g(1)"], "4"),
    ]);
}

/// Den omvendte er en funksjon av variabelen også uten mengde, så en definisjon med en annen
/// variabel bytter den (review Invers F2).
#[test]
fn the_inverse_takes_the_variable_of_the_definition() {
    all(&[
        (&["f(t) := 2t + 3", "g(x) := Invers(f)", "g(4)"], "1/2"),
        (&["f(t) := 2t + 3", "g(x) := Invers(f)"], "g(x) = x/2 - 3/2"),
    ]);
}

/// `Invers(Invers(f))` er f igjen, også med mengde; bare en matrise inni gjør Invers til
/// matriseinversen (review Invers F3).
#[test]
fn the_inverse_of_the_inverse_is_the_function() {
    all(&[
        (&["f(x) := 2x + 3", "Invers(Invers(f))"], "2*x + 3"),
        (&["f(x) := 2x + 3, 0 <= x <= 1", "Invers(Invers(f))"], "2*x + 3, 0 <= x <= 1"),
        (&["f(x) := 2x + 3, 0 <= x <= 1", "Løs(Invers(Invers(f)) = 6)"], "{}"),
        (&["A := [[2, 0], [0, 4]]", "Invers(Invers(A))"], "[[2, 0], [0, 4]]"),
        (&["A := [[2, 0], [0, 4]]", "Invers(A) * A"], "[[1, 0], [0, 1]]"),
    ]);
}

/// `g(x) := Invers(2x + 3)`: variabelen til definisjonen er variabelen til uttrykket
/// (review Invers F4).
#[test]
fn the_inverse_of_an_expression_can_be_defined() {
    all(&[
        (&["g(x) := Invers(2x + 3)", "g(4)"], "1/2"),
        (&["g(x) := Invers(2x + 3)"], "g(x) = x/2 - 3/2"),
    ]);
}

/// `Invers(f(x))` med f avgrenset: mengden fra kallet er definisjonsmengden til f, så den
/// omvendte gjelder på verdimengden, som `Invers(f)` (kontroll Invers F1).
#[test]
fn the_inverse_of_a_restricted_call_keeps_the_domain() {
    let f = "f(x) := 2x + 3, 0 <= x <= 1";
    all(&[
        (&[f, "Invers(f(x))"], "x/2 - 3/2, 3 <= x <= 5"),
        (&[f, "Invers(f)"], "x/2 - 3/2, 3 <= x <= 5"),
        (&[f, "g(x) := Invers(f(x))"], "g(x) = x/2 - 3/2, 3 <= x <= 5"),
        (&[f, "g(x) := Invers(f(x))", "g(6)"], "ERR cas.undefinedAt"),
        (&[f, "Invers(f(x) + 1)"], "x/2 - 2, 4 <= x <= 6"),
        (&[f, "Løs(Invers(f(x)) = 2)"], "{}"),
    ]);
}

/// `2^53 + 1` og `2^53` er samme flyttall, så rekkefølgen må avgjøres eksakt.
#[test]
fn order_statistics_separate_numbers_floats_cannot() {
    all(&[
        (&["Variasjonsbredde({9007199254740993, 9007199254740992})"], "1"),
        (&["Variasjonsbredde({9007199254740992, 9007199254740993})"], "1"),
        (&["Variasjonsbredde({10^20 + sqrt(2), 10^20})"], "sqrt(2)"),
        (&["Min({9007199254740993, 9007199254740992})"], "9007199254740992"),
        (&["Maks({9007199254740993, 9007199254740992})"], "9007199254740993"),
        (&["Median({9007199254740994, 9007199254740993, 9007199254740992})"], "9007199254740993"),
        (&["Kvartil1({9007199254740993, 9007199254740992})"], "9007199254740992"),
        (&["Kvartil3({9007199254740993, 9007199254740992})"], "9007199254740993"),
        (&["Maks({-9007199254740993, -9007199254740992})"], "-9007199254740992"),
        (&["Median({1/3 + 10^(-20), 1/3, 1/3 - 10^(-20)})"], "1/3"),
    ]);
}

/// #57: `Variasjonsbredde` (engelsk `Range`) regner eksakt og tar det `Median` tar.
#[test]
fn variation_width_takes_what_the_median_takes() {
    all(&[
        (&["Variasjonsbredde(4, 7, 13)"], "9"),
        (&["Range({4, 7, 13})"], "9"),
        (&["l := {1/3, -2, sqrt(2)}", "Variasjonsbredde(l)"], "2 + sqrt(2)"),
        (&["Variasjonsbredde({5})"], "0"),
        (&["l := {1, 9}", "Variasjonsbredde(l) + 1"], "9"),
    ]);
    // Det som er galt for `Median`, er galt på samme måte her.
    for call in ["X()", "X({})", "X({a, 2})", "X(a, 2)", "X(x^2)", "X({1, 2}, {3})", "X(5)"] {
        let [median, width] = ["Median", "Variasjonsbredde"]
            .map(|name| crate::common::run_one(&call.replace('X', name)));
        if call == "X(5)" {
            assert_eq!((median.as_str(), width.as_str()), ("5", "0"));
        } else {
            assert_eq!(median.replace("Median", "Variasjonsbredde"), width, "{call}");
            assert!(width.starts_with("FEIL"), "{call}: {width}");
        }
    }
}
