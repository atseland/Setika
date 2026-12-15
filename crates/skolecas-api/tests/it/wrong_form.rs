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
        // F1: en dobbel ulikhet beholdes, ellers kommer røttene eleven utelukket tilbake.
        (
            vec![],
            "Løs(x^2 = 4, 0 <= x <= 3, x)",
            "cas.solveUnknowns",
            "example",
            "Løs(x^2 = 4, 0 <= x <= 3; x)",
        ),
        // F2: søkegrenser etter semikolonet beholdes.
        (
            vec![],
            "NLøs(x^2 = 4; x, 0, 3)",
            "cas.usageSolve",
            "example",
            "NLøs(x^2 = 4, 0 <= x <= 3; x)",
        ),
        (
            vec![],
            "Løs(x^2 = 4; x; x > 0)",
            "parse.semicolonTwice",
            "example",
            "Løs(x^2 = 4, x > 0; x)",
        ),
        (
            vec![],
            "Løs(x^2 = 4; x; 0; 3)",
            "parse.semicolonTwice",
            "example",
            "Løs(x^2 = 4, 0 <= x <= 3; x)",
        ),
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
    // Med flere likninger nevnes likningssettet, også når raden ikke kan skrives om uten å gjette.
    let several = diagnosis(&["Løs(x + y = 5, 2x = 1; x, 1)"]);
    assert_eq!(several["code"], "cas.usageSolveSystemPlain");
    assert!(several["message"].as_str().unwrap().contains("likningssett"), "{several}");
    assert!(several["params"]["example"].is_null(), "{several}");
    // Kan raden skrives om uten å miste noe, vises også den (motoren avgjør ikke dette settet, så
    // eksempelet kjøres ikke her).
    let rewritten = diagnosis(&["Løs(x + y = 5, x - y = 1; x, 0, 3)"]);
    assert_eq!(rewritten["code"], "cas.usageSolveSystem");
    assert_eq!(rewritten["params"]["example"], "Løs(x + y = 5, x - y = 1, 0 <= x <= 3; x)");
    // Med én likning nevnes ikke likningssettet.
    let one = diagnosis(&["Løs(x^2 = 4, x; 1)"]);
    assert_eq!(one["code"], "cas.usageOptions");
    assert!(!one["message"].as_str().unwrap().contains("likningssett"), "{one}");
}

/// Svaret på den siste raden, eller `FEIL <kode>`.
fn answer(rows: &[&str]) -> String {
    let mut session = Session::new();
    let mut last = String::new();
    for (i, text) in rows.iter().enumerate() {
        last = match session.cas_eval(i + 1, text, CasMode::Exact) {
            CasResult::Ok { row } => {
                let row = to_value(row).unwrap();
                match row["error"]["code"].as_str() {
                    Some(code) => format!("FEIL {code}"),
                    None => row["output"]["text"].as_str().unwrap_or("").to_owned(),
                }
            }
            CasResult::Error { error, .. } => format!("FEIL {}", error.code),
        };
    }
    last
}

/// F1: forslaget gir det samme svaret som raden eleven mente, ikke også røttene hen utelukket.
#[test]
fn f1_a_double_inequality_is_kept_in_the_suggestion() {
    let error = diagnosis(&["Løs(x^2 = 4, 0 <= x <= 3, x)"]);
    let example = error["params"]["example"].as_str().unwrap();
    assert_eq!(example, "Løs(x^2 = 4, 0 <= x <= 3; x)");
    assert_eq!(answer(&[example]), "x = 2");
    assert_eq!(answer(&["Løs(x^2 = 4, 0 <= x <= 3)"]), "x = 2");
    // En ulikhet i en liste og en ulikhet med og-tegn beholdes også.
    let error = diagnosis(&["Løs(x^2 = 4, x > 0, x)"]);
    assert_eq!(error["params"]["example"], "Løs(x^2 = 4, x > 0; x)");
}

/// F2: søkegrenser etter semikolonet er en del av raden. Kan de ikke beholdes, står det intet
/// eksempel.
#[test]
fn f2_search_bounds_after_the_semicolon_are_kept_or_the_example_is_left_out() {
    let error = diagnosis(&["NLøs(x^2 = 4; x, 0, 3)"]);
    let example = error["params"]["example"].as_str().unwrap();
    assert_eq!(example, "NLøs(x^2 = 4, 0 <= x <= 3; x)");
    assert_eq!(answer(&[example]), "x = 2");
    // Tre tall, eller tall uten ukjent: ingenting å bevare, så ingen omskriving.
    for row in ["NLøs(x^2 = 4; x, 0, 3, 5)", "Løs(x^2 = 4; 0, 3)", "Løs(x^2 = 4; x, y, 3)"] {
        let error = diagnosis(&[row]);
        assert!(error["params"]["example"].is_null(), "{row}: {error}");
    }
    // Ulikheter etter semikolonet er betingelser, ikke tallgrenser (kontroll W31, F5).
    let error = diagnosis(&["NLøs(x^2 = 4; x, x < 3, x > 0)"]);
    if let Some(example) = error["params"]["example"].as_str() {
        assert!(!example.contains("3 <= x"), "{example}");
        assert_eq!(answer(&[example]), "x = 2", "{example}");
    }
}

/// F3: formen for et søkeområde har ingen tall eleven ikke ga, og forslaget beholder løsningene.
#[test]
fn f3_the_start_value_message_invents_no_numbers() {
    let error = diagnosis(&["NLøs(x^2 = 100, x = 10)"]);
    assert_eq!(error["code"], "cas.solveStart");
    assert_eq!(error["params"]["example"], "NLøs(x^2 = 100)");
    assert_eq!(error["params"]["range"], "NLøs(x^2 = 100, a <= x <= b)");
    // Forslaget (uten startverdi) gir de samme røttene som en vanlig løsning av likningen.
    let setup = "f(x) := x^2 - 4";
    let error = diagnosis(&[setup, "NLøs(f(x) = 0, x = 2)"]);
    let example = error["params"]["example"].as_str().unwrap();
    assert_eq!(example, "NLøs(f(x) = 0)");
    assert_eq!(answer(&[setup, example]), answer(&["Løs(x^2 - 4 = 0)"]));
    assert_eq!(answer(&[setup, example]), "x = -2 ∨ x = 2");
    // Formen for søkeområdet er med de bokstavene som ikke er ukjent.
    let error = diagnosis(&["NLøs(a^2 = 4, a = 1)"]);
    assert_eq!(error["params"]["range"], "NLøs(a^2 = 4, p <= a <= q)");
}

/// F4: et forslag skal selv gå gjennom, så bare rekkefølger kommandoen tar vises.
#[test]
fn f4_a_suggestion_the_command_would_refuse_is_left_out() {
    let error = diagnosis(&["Deriver(x^3, 2; x)"]);
    assert_eq!(error["code"], "parse.optionsMain");
    assert!(error["params"]["example"].is_null(), "{error}");
    // Rekkefølgen som går gjennom, vises og gir svaret eleven mente.
    let error = diagnosis(&["Deriver(x^3, x; 2)"]);
    let example = error["params"]["example"].as_str().unwrap();
    assert_eq!(example, "Deriver(x^3; x, 2)");
    assert_eq!(answer(&[example]), "6*x");
    // Det samme for for mange semikolon: `2` står der variabelen skal stå.
    let error = diagnosis(&["Deriver(x^3; 2; x)"]);
    assert_eq!(error["code"], "parse.semicolonOnce");
    assert!(error["params"]["example"].is_null(), "{error}");
    let error = diagnosis(&["Taylor(sin(x); 0; x; 3)"]);
    assert!(error["params"]["example"].is_null(), "{error}");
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
