//! Kalkulatoren og CAS-raden gir samme svar: samme linjer, samme tegn (`=`, `≈`, `→`), samme sann
//! eller usann og samme feil. Regnestykker som lager et objekt med navn i CAS, er ikke med; de har
//! ikke noe objekt i kalkulatoren.

use crate::common::rpc;
use serde_json::{Value, json};
use setika_api::Host;

const ASKED: &[&str] = &[
    // Eksakte tall, og desimaltall eleven skrev.
    "2+3",
    "1/3+1/4",
    "0.5+0.25",
    "2/3*1.5",
    "1.5/7",
    "sqrt(8)",
    "2π",
    "10^20",
    "2^100",
    "0.0001",
    "123456.789*2",
    "3^50/7^40",
    "1001!",
    "nCr(5, 2)",
    "sin(30)",
    "sin(π/6)",
    "asin(1/2)",
    "a*e^(0.2b)",
    // Tilnærmede svar.
    "Numerisk(1/3)",
    "Numerisk(1/3; 2)",
    "Numerisk(sqrt(2); 15)",
    "Normalfordeling(100, 15, 120)",
    "1 - Normalfordeling(100, 15, 120)",
    "InversNormal(100, 15, 9/10)",
    "Poisson(4, 2)",
    "TFordeling(5, 1)",
    "Kjikvadrat(3, 2)",
    "Binomisk(10, 1/2, 3)",
    "Hypergeometrisk(30, 12, 5, 2)",
    "Integral(e^(-x^2); 0, 1)",
    "Forklaringsgrad(RegLin((1, 2), (2, 3), (3, 5)))",
    "Standardform(123456)",
    "Standardform(123456; 3)",
    // Tall flyttall ikke rekker til.
    "(1+10^-12)^(10^12)",
    "sin(10^30)",
    "0.5^2000",
    // Utenfor definisjonsmengden og udefinert.
    "sqrt(-4)",
    "sqrt(3-5)",
    "(-2)^0.5",
    "(-8)^(1/3)",
    "sqrt(-1)*sqrt(-1)",
    "ln(-1)",
    "ln(0)",
    "asin(2)",
    "1/0",
    "0/0",
    "2+3i",
    // Ukjente kommandoer og feil bruk.
    "Avrund(3.456, 2)",
    "1+Tull(2)",
    "Faktorisr(x^2 - 9)",
    "Radius(1)",
    // Sammenligninger.
    "2>3",
    "3>2",
    "5==6",
    "5=5",
    "3=4",
    "1/3+1/4==7/12",
    "2>1 og 3<2",
    "sin(π)==0",
    "ErParallell([1, 0], [2, 0])",
    "x == 2",
    // Uttrykk, likninger og lister.
    "Faktoriser(360)",
    "Faktoriser(3x^2 - 12)",
    "Delbrøk(1/(x^2 - 1))",
    "Taylor(sin(x); x, 0, 5)",
    "Deriver(x^3)",
    "Integral(1/x^2; x, 1, a)",
    "Sum(k^2; k, 1, n)",
    "Rekke(r^k; k, 0, ∞)",
    "Løs(x^2 = 2)",
    "Løs(x^2 = -1)",
    "Løs(x^2 < 4)",
    "Løs(x^2 >= 4)",
    "Løs(cos(x) = x)",
    "Løs(sin(x) = 1/2)",
    "KLøs(x^2 = -4)",
    "Grense(1/x; x, 0)",
    "Snitt({1, 2, 4})",
    "Median({1, 2, 4})",
    "{1/3, 2}",
    "{}",
];

/// Regnestykker som bygger på svaret før. `#` er `ans` i kalkulatoren og `$n` i CAS.
const CHAINS: &[&[&str]] = &[
    &["Numerisk(1/3; 2)", "#", "#+1", "2*#", "#^2"],
    &["Normalfordeling(100, 15, 120)", "1-#", "#*100"],
    // En sammenligning med en fordeling bruker sifrene som vises.
    &["Binomisk(20, 0.25, 4, sann)", "#==0.4148415025"],
    &["Normalfordeling(0, 1, 1)", "#>0.5"],
    &["1/3", "#", "3*#", "sqrt(#)"],
    &["2>3", "#"],
    &["Løs(x^2 = 2)", "#"],
    &["Løs(sin(x) = 1/2)", "#"],
    &["Løs(sin(x) > 1/2, 0 <= x <= 6)", "#"],
    &["Løs(x^2 > 4)", "#"],
    &["{x > 0, x < 1}", "#"],
    &["-4", "ln(#)"],
    // Et avrundet svar med desimaltall regnes videre med eksakt (eierens valg 2026-12-31).
    &["1.5/7", "#", "#+1", "2*#"],
    &["1.5/7", "#*7"],
    &["0.1/3", "#*3", "#+1"],
    &["sqrt(2)*0.1", "#^2"],
    &["sin(0.3)", "asin(#)"],
];

fn host(degrees: bool) -> Host {
    let mut host = Host::new(None);
    if degrees {
        let mut settings = rpc(&mut host, "view_state", json!({}))["settings"].clone();
        settings["angleUnit"] = json!("degrees");
        rpc(&mut host, "set_settings", json!({ "settings": settings }));
    }
    host
}

/// Linjene med tegn og vilkår, sann eller usann, eller feilkoden.
fn told(answer: &Value) -> String {
    if let Some(truth) = answer["boolean"].as_bool() {
        return truth.to_string();
    }
    let lines = answer["result"].as_array().into_iter().flatten().map(|line| {
        let condition = line["condition"]["text"].as_str().unwrap_or_default();
        format!("{} {} {condition}", line["sign"], line["value"]["text"])
    });
    lines.collect::<Vec<_>>().join(" | ")
}

fn in_row(host: &mut Host, row: usize, text: &str) -> String {
    let answer = rpc(host, "cas_eval", json!({ "row": row, "text": text, "mode": "exact" }));
    let error = [&answer["error"]["code"], &answer["row"]["error"]["code"]];
    match error.into_iter().find_map(Value::as_str) {
        Some(code) => format!("feil: {code}"),
        None => told(&answer["row"]),
    }
}

fn in_calculator(host: &mut Host, text: &str) -> String {
    let answer = rpc(host, "calc_run", json!({ "text": text }));
    match answer["code"].as_str() {
        Some(code) => format!("feil: {code}"),
        None => told(&answer["answer"]),
    }
}

fn compare(degrees: bool) -> Vec<String> {
    let mut different = Vec::new();
    for text in ASKED {
        let mut host = host(degrees);
        let (row, calculator) = (in_row(&mut host, 1, text), in_calculator(&mut host, text));
        if row != calculator {
            different.push(format!("{text}\n  CAS        {row}\n  Kalkulator {calculator}"));
        }
    }
    for chain in CHAINS {
        let mut host = host(degrees);
        for (i, step) in chain.iter().enumerate() {
            let row = in_row(&mut host, i + 1, &step.replace('#', &format!("${i}")));
            let calculator = in_calculator(&mut host, &step.replace('#', "ans"));
            if row != calculator {
                different.push(format!(
                    "{chain:?} ledd {}\n  CAS        {row}\n  Kalkulator {calculator}",
                    i + 1
                ));
            }
        }
    }
    different
}

#[test]
fn the_calculator_answers_like_a_row() {
    let different = compare(false);
    assert!(different.is_empty(), "{}", different.join("\n"));
}

#[test]
fn the_calculator_answers_like_a_row_in_degrees() {
    let different = compare(true);
    assert!(different.is_empty(), "{}", different.join("\n"));
}

/// Meningen med svarene, så to like feil ikke går gjennom.
#[test]
fn the_calculator_marks_and_refuses() {
    for (text, expected) in [
        ("Normalfordeling(100, 15, 120)", r#""approx" "0.909" "#),
        ("sqrt(-4)", "feil: cas.outsideDomain"),
        ("Avrund(3.456, 2)", "feil: cas.unknownCommand"),
        ("2>3", "false"),
        ("5=5", "feil: cas.equalsIsNotACheck"),
        ("(1+10^-12)^(10^12)", r#""approx" "2.718" "#),
    ] {
        let answer = in_calculator(&mut host(false), text);
        assert!(answer.ends_with(expected), "{text}: {answer}");
    }
    let mut chain = host(false);
    in_calculator(&mut chain, "Numerisk(1/3; 2)");
    assert_eq!(in_calculator(&mut chain, "ans+1"), r#""approx" "1.33" "#);
}

/// `f'(2)` med `f` i dokumentet er ikke regnet ut: kalkulatoren sier fra, som for `f(2)` (D358).
#[test]
fn a_derivative_from_the_document_is_refused() {
    let mut host = host(false);
    in_row(&mut host, 1, "f(x) := x^2");
    assert_eq!(in_calculator(&mut host, "f'(2)"), "feil: calc.documentName");
    assert_eq!(in_calculator(&mut host, "1 + f''(2)"), "feil: calc.documentName");
}

/// En tom liste med navn har ingen annen desimalform; den ble skrevet som `E ≈ `.
#[test]
fn an_empty_list_is_the_same_as_decimals() {
    let mut host = host(false);
    let answer =
        rpc(&mut host, "cas_eval", json!({ "row": 1, "text": "E := {}", "mode": "exact" }));
    assert_ne!(answer["row"]["form"]["next"], "decimal", "{}", answer["row"]["form"]);
    let answer = rpc(&mut host, "calc_run", json!({ "text": "E = {}" }));
    assert_eq!(answer["answer"]["decimalResult"][0]["value"]["text"], "E = {}");
}

/// Det som ikke vises av et avrundet svar, går ikke tapt i raden under, og et eksakt tall får ikke
/// `≈` fordi raden over var avrundet. Svaret skrives fortsatt med desimaler (D45).
#[test]
fn a_rounded_answer_is_exact_in_the_row_below() {
    for (chain, want) in [
        (&["1.5/7", "#*7"][..], "= 1.5"),
        (&["0.1/3", "#*3"], "= 0.1"),
        (&["sqrt(2)*0.1", "#^2"], "= 0.02"),
        (&["1.5/7", "#"], "≈ 0.214"),
        (&["1.0*π", "#"], "≈ 3.142"),
        (&["1.0*π", "#/π/4"], "= 0.25"),
        (&["Numerisk(1/3; 2)", "#*3"], "≈ 0.99"),
    ] {
        let mut host = host(false);
        let (mut row, mut calculator) = (String::new(), String::new());
        for (i, text) in chain.iter().enumerate() {
            row = in_row(&mut host, i + 1, &text.replace('#', &format!("${i}")));
            calculator = in_calculator(&mut host, &text.replace('#', "ans"));
        }
        for told in [row, calculator] {
            let told = told.trim().replace("equals", "=").replace("approx", "≈").replace('"', "");
            assert_eq!(told, want, "{chain:?}");
        }
    }
}
