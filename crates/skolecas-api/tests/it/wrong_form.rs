//! E38 (7) og U9: en feil i skilletegn eller ledd viser raden slik eleven skrev den, i den formen
//! parseren godtar. Hvert eksempel i meldingen kjøres også, så det aldri viser en form som feiler.

use serde_json::{Value, to_value};
use skolecas_api::{CasMode, CasResult, Session};

/// Feilen (kode, parametere og tekst) fra siste rad, enten raden ikke lot seg lese eller motoren
/// feilet. `Null` når raden gikk bra.
fn diagnosis(rows: &[&str]) -> Value {
    let mut session = Session::new();
    let mut last = Value::Null;
    for (i, text) in rows.iter().enumerate() {
        last = match session.cas_eval(i + 1, text, CasMode::Exact) {
            CasResult::Ok { row } => to_value(row).unwrap()["error"].clone(),
            CasResult::Error { error, .. } => to_value(error).unwrap(),
        };
    }
    last
}

/// Eksempelet fra meldingen gir et svar (ingen feil) når det kjøres etter de samme radene.
fn example_runs(setup: &[&str], example: &str) {
    let mut rows = setup.to_vec();
    rows.push(example);
    let error = diagnosis(&rows);
    assert!(error.is_null(), "eksempelet «{example}» feiler selv: {error}");
}

/// Oppsett, raden eleven skrev, feilkoden, parameteren med eksempelet og eksempelet.
type Case = (Vec<&'static str>, &'static str, &'static str, &'static str, &'static str);

fn cases() -> Vec<Case> {
    let f = vec!["f(x) := x^2"];
    let points = vec!["A := (0, 0)", "B := (2, 2)"];
    vec![
        // E38 (7) og U9: de nevnte radene.
        (vec![], "Løs(x^2=4, x)", "cas.solveUnknowns", "example", "Løs(x^2 = 4; x)"),
        (
            f.clone(),
            "Integral(f; x; 0; 1)",
            "parse.semicolonTwice",
            "example",
            "Integral(f; x, 0, 1)",
        ),
        (
            vec![],
            "Løs({x + y = 5, 2x = 1}; {x, y})",
            "parse.solveSystem",
            "example",
            "Løs(x + y = 5, 2*x = 1; x, y)",
        ),
        // Likningssett med klammer og komma, og flere likninger med en ukjent som ikke er en variabel.
        (
            vec![],
            "Løs({x + y = 5, 2x = 1}, {x, y})",
            "cas.solveUnknowns",
            "example",
            "Løs(x + y = 5, 2*x = 1; x, y)",
        ),
        (
            vec![],
            "Løs(x + y = 5, 2x = 1; x, 1)",
            "cas.usageSolveSystem",
            "example",
            "Løs(x + y = 5, 2*x = 1; x)",
        ),
        (vec![], "Løs(x^2 = 4, x; 1)", "cas.usageSolve", "example", "Løs(x^2 = 4; x)"),
        (vec![], "Løs(x^2 = 4; x; 1)", "parse.semicolonTwice", "example", "Løs(x^2 = 4; x)"),
        (
            vec![],
            "Løs(cos(x) = 1/2, x, 0, 2pi)",
            "cas.solveUnknowns",
            "example",
            "Løs(cos(x) = 1/2, 0 <= x <= 2*π; x)",
        ),
        (
            vec![],
            "NLøs(sin(x) = 0.5, x, 6, 12)",
            "cas.solveUnknowns",
            "example",
            "NLøs(sin(x) = 0.5, 6 <= x <= 12; x)",
        ),
        // Startverdien: raden slik den ble skrevet (`f(x)`), og navnet som ble brukt.
        (f.clone(), "NLøs(f(x) = 0, x = 2)", "cas.solveStart", "example", "NLøs(f(x) = 0)"),
        (
            f.clone(),
            "NLøs(f(x) = 0, x = 2)",
            "cas.solveStart",
            "range",
            "NLøs(f(x) = 0, 1 <= x <= 3)",
        ),
        (vec![], "Løs(x^3 - 2 = 0, x = 2)", "cas.solveStart", "example", "Løs(x^3 - 2 = 0)"),
        // Andre kommandoer med samme mønster: for mange semikolon.
        (vec![], "Deriver(x^2; x; 2)", "parse.semicolonTwice", "example", "Deriver(x^2; x, 2)"),
        (vec![], "Grense(x; x; 0)", "parse.semicolonTwice", "example", "Grense(x; x, 0)"),
        (vec![], "Sum(k; k; 1; 5)", "parse.semicolonTwice", "example", "Sum(k; k, 1, 5)"),
        (
            vec![],
            "Taylor(sin(x); x; 0; 3)",
            "parse.semicolonTwice",
            "example",
            "Taylor(sin(x); x, 0, 3)",
        ),
        // Feil antall ledd foran semikolonet.
        (vec![], "Deriver(x^2, x; 2)", "parse.optionsMainExample", "example", "Deriver(x^2; x, 2)"),
        (
            f.clone(),
            "Integral(f, x; 0, 1)",
            "parse.optionsMainExample",
            "example",
            "Integral(f; x, 0, 1)",
        ),
        // Semikolon i en kommando uten valg.
        (f, "Tangent(f; 1)", "parse.noOptionsExample", "example", "Tangent(f, 1)"),
        (points, "Midtpunkt(A; B)", "parse.noOptionsExample", "example", "Midtpunkt(A, B)"),
    ]
}

#[test]
fn the_message_shows_the_row_in_the_form_the_parser_accepts() {
    for (setup, row, code, key, example) in cases() {
        let mut rows = setup.clone();
        rows.push(row);
        let error = diagnosis(&rows);
        assert_eq!(error["code"], code, "{row}: {error}");
        assert_eq!(error["params"][key], example, "{row}: {error}");
        assert!(
            error["message"].as_str().unwrap().contains(example),
            "{row}: teksten viser ikke eksempelet: {error}"
        );
        // `range` er en annen form enn `example`, og begge skal kjøre.
        example_runs(&setup, example);
    }
}

#[test]
fn the_start_value_message_names_the_start_and_the_typed_command() {
    let error = diagnosis(&["f(x) := x^2 - 2", "NLøs(f(x) = 0, x = 2)"]);
    assert_eq!(error["code"], "cas.solveStart");
    assert_eq!(error["params"]["command"], "NLøs");
    assert_eq!(error["params"]["start"], "x = 2");
    let text = error["message"].as_str().unwrap();
    assert!(text.starts_with("«NLøs» søker selv"), "{text}");
    assert!(text.contains("«x = 2» trengs ikke som startverdi"), "{text}");
}

#[test]
fn a_set_of_equations_is_named_when_several_equations_were_given() {
    let several = diagnosis(&["Løs(x + y = 5, 2x = 1; x, 1)"]);
    assert_eq!(several["code"], "cas.usageSolveSystem");
    assert!(several["message"].as_str().unwrap().contains("likningssett"), "{several}");
    // Med én likning nevnes ikke likningssettet.
    let one = diagnosis(&["Løs(x^2 = 4, x; 1)"]);
    assert_eq!(one["code"], "cas.usageSolve");
    assert!(!one["message"].as_str().unwrap().contains("likningssett"), "{one}");
}

#[test]
fn rows_that_already_work_give_the_same_answers() {
    let run = |input: &str| {
        let mut session = Session::new();
        let CasResult::Ok { row } = session.cas_eval(1, input, CasMode::Exact) else {
            panic!("{input}: kunne ikke leses")
        };
        let row = to_value(row).unwrap();
        assert!(row["error"].is_null(), "{input}: {}", row["error"]);
        row["output"]["text"].as_str().unwrap().to_owned()
    };
    assert_eq!(run("Løs(x^2 = 4; x)"), "x = -2 ∨ x = 2");
    assert_eq!(run("Løs(x + y = 5, x - y = 1; x, y)"), "x = 3, y = 2");
    assert_eq!(run("Løs(x + y = 5, x - y = 1)"), "x = 3, y = 2");
    assert_eq!(run("Løs(x^2 = 4, x = 2; x)"), "x = 2");
    assert_eq!(run("Integral(x^2; x, 0, 1)"), "1/3");
    assert_eq!(run("Deriver(x^2; x)"), "2*x");
}
