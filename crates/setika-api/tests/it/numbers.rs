//! Tall, vinkler og resultatform gjennom kommandotolken, slik grensesnittet ser dem: desimalpunktum
//! overalt, én vinkelenhet per dokument og én regel for når `≈` vises i tillegg til eksakt svar.

use crate::common::eval_json;
use crate::common::{calculate, rpc};
use serde_json::{Value, json};
use setika_api::Host;

fn host() -> Host {
    crate::common::ten_digits_host()
}

fn input(host: &mut Host, text: &str) -> Value {
    eval_json(host, text)
}

fn object(host: &mut Host, text: &str) -> Value {
    let reply = input(host, text);
    assert_eq!(reply["status"], "ok", "{text}: {reply}");
    reply["object"].clone()
}

fn cas(host: &mut Host, row: usize, text: &str) -> Value {
    rpc(host, "cas_eval", json!({ "row": row, "text": text, "mode": "exact" }))
}

fn degrees(host: &mut Host, unit: &str) {
    let mut settings = rpc(host, "view_state", json!({}))["settings"].clone();
    settings["angleUnit"] = json!(unit);
    rpc(host, "set_settings", json!({ "settings": settings }));
}

/// Linjene som vises under et objekt, en CAS-rad eller et kalkulatorsvar: `= 1/3`, `≈ 0.5`.
fn lines(result: &Value) -> Vec<String> {
    result
        .as_array()
        .unwrap_or_else(|| panic!("ingen resultatlinjer: {result}"))
        .iter()
        .map(|line| {
            let sign = match line["sign"].as_str().unwrap() {
                "equals" => "=",
                "approx" => "≈",
                "gives" => "→",
                "check" => "✓",
                other => panic!("ukjent tegn {other}"),
            };
            format!("{sign} {}", line["value"]["text"].as_str().unwrap())
        })
        .collect()
}

fn calculated(host: &mut Host, text: &str) -> Vec<String> {
    let reply = calculate(host, text);
    assert_eq!(reply["status"], "ok", "{text}: {reply}");
    lines(&reply["answer"]["result"])
}

#[track_caller]
fn comma(reply: &Value, corrected: &str) {
    let error = if reply["error"].is_object() { &reply["error"] } else { reply };
    assert_eq!(error["code"], "decimalComma", "{reply}");
    assert_eq!(error["params"]["name"], corrected, "{reply}");
}

#[test]
fn a_decimal_comma_is_explained_wherever_it_is_typed() {
    let mut h = host();
    for (text, corrected) in [
        ("f(x) = x^2,5", "2.5"),
        ("K(x) = 100*1,03^x", "1.03"),
        ("p = 0,3", "0.3"),
        ("sin(2,5)", "2.5"),
    ] {
        comma(&input(&mut h, text), corrected);
    }
    comma(&cas(&mut h, 1, "2x+5,5=10"), "5.5");
    comma(&calculate(&mut h, "2,5*4"), "2.5");
    comma(&calculate(&mut h, "sqrt(2,25)"), "2.25");
}

#[test]
fn commas_between_arguments_and_elements_still_work() {
    let mut h = host();
    for text in ["A = (2,5)", "L = {1,5}", "n = max(2,5)", "m = nCr(5,2)"] {
        object(&mut h, text);
    }
    assert_eq!(calculated(&mut h, "max(2,5)"), ["= 5"]);
}

#[test]
fn number_fields_do_not_accept_a_comma() {
    let mut h = host();
    let mut settings =
        rpc(&mut h, "probability_settings", json!({}))["tabs"][0]["settings"].clone();
    settings["params"] = json!({ "binomial": { "n": "10", "p": "0,3" } });
    let computed = rpc(&mut h, "probability_compute", json!({ "settings": settings }));
    assert_eq!(computed["error"]["field"], "p", "{computed}");
    comma(&computed, "0.3");

    let test = json!({ "kind": "zMean", "alpha": "0.05", "alternative": "two",
        "fields": { "mu0": "2,5", "sigma": "1", "mean": "2", "n": "10" } });
    comma(&rpc(&mut h, "probability_test", json!({ "test": test })), "2.5");
    let data = json!({ "kind": "tMean", "alpha": "0.05", "alternative": "two",
        "fields": { "mu0": "2", "data": "1,5 2,5 3" } });
    comma(&rpc(&mut h, "probability_test", json!({ "test": data })), "1.5");
    let listed = json!({ "kind": "tMean", "alpha": "0.05", "alternative": "two",
        "fields": { "mu0": "2", "data": "1.5, 2.5, 3" } });
    assert!(rpc(&mut h, "probability_test", json!({ "test": listed }))["result"].is_object());

    let table = rpc(&mut h, "table_manual_set", json!({ "id": null, "rows": [["2,5", "1"]] }));
    comma(&table, "2.5");
    object(&mut h, "f(x) = x");
    let id = rpc(&mut h, "table_functions", json!({}))[0]["id"].clone();
    let values = json!({ "ids": [id], "start": "0", "end": "1", "step": "0,5" });
    comma(&rpc(&mut h, "table_values", values), "0.5");

    comma(&rpc(&mut h, "number_fields", json!({ "texts": ["1.5", "−2,5"] })), "2.5");
    let read = rpc(&mut h, "number_fields", json!({ "texts": ["-1.5", "1/4"] }));
    assert_eq!(read["values"], json!([-1.5, 0.25]));
}

/// Alle tallfelt leser et datatall slik cellene gjør: `2e-3` var 0.002 i tabellen, men `2·e − 3`
/// i sannsynlighetsfeltene.
#[test]
fn every_number_field_reads_data_numbers_alike() {
    let mut h = host();
    let read = rpc(&mut h, "number_fields", json!({ "texts": ["2e-3", "1.5E1"] }));
    assert_eq!(read["values"], json!([0.002, 15.0]));

    let mut settings =
        rpc(&mut h, "probability_settings", json!({}))["tabs"][0]["settings"].clone();
    settings["params"] = json!({ "binomial": { "n": "1e1", "p": "2e-1" } });
    let computed = rpc(&mut h, "probability_compute", json!({ "settings": settings }));
    assert!(computed["error"].is_null(), "{computed}");
    assert_eq!(computed["moments"]["mean"], "2", "{computed}");

    let test = |mu0: &str, data: &str| {
        json!({ "test": { "kind": "tMean", "alpha": "5e-2", "alternative": "two",
            "fields": { "mu0": mu0, "data": data } } })
    };
    let written = rpc(&mut h, "probability_test", test("2e-3", "1e-3 2e-3 4e-3"));
    let plain = rpc(&mut h, "probability_test", test("0.002", "0.001 0.002 0.004"));
    assert!(written["result"].is_object(), "{written}");
    assert_eq!(written["result"], plain["result"]);
}

/// B18 (brukerens valg 2026-12-13): tierpotens skrives som `10^n`, og e-notasjon leses som
/// tierpotens også i uttrykk, som datatall (celler, tabeller og tallfelt) alltid har gjort. Svaret
/// skrives aldri med `e`. Regelen står i `setika-expr/src/lexer/literals.rs`.
#[test]
fn expressions_read_exponent_notation() {
    let mut h = host();
    rpc(&mut h, "sheet_set", json!({ "cell": "A1", "text": "2e3" }));
    assert_eq!(rpc(&mut h, "sheet_cell", json!({ "cell": "A1" }))["text"], "2000");
    assert_eq!(calculated(&mut h, "2e3"), ["= 2000"]);
    assert_eq!(calculated(&mut h, "2*10^3"), ["= 2000"]);
    assert_eq!(calculated(&mut h, "1e-8 * 1e8"), ["= 1"]);
    // Samme svar som tierpotensen skrevet ut.
    assert_eq!(calculated(&mut h, "2e-3"), calculated(&mut h, "2*10^(-3)"));
    // CAS-raden viser og redigerer inndataen som tierpotens.
    let row = &cas(&mut h, 1, "1.5e10")["row"];
    assert_eq!(row["inputViewLatex"], r"1.5 \cdot 10^{10}", "{row}");
    assert_eq!(row["inputLatex"], r"1.5\cdot 10^{10}", "{row}");
    assert_eq!(row["output"]["text"], "15000000000", "{row}");
    // `e` alene og `2e` er fortsatt Eulers tall.
    assert_eq!(calculated(&mut h, "2e"), ["= 2*e"]);
    assert_eq!(calculated(&mut h, "2e3x + 1"), calculated(&mut h, "2*e3*x + 1"));
}

#[test]
fn spreadsheet_cells_do_not_read_a_comma_as_decimal_separator() {
    let mut h = host();
    rpc(&mut h, "sheet_set", json!({ "cell": "A1", "text": "4" }));
    comma(&rpc(&mut h, "sheet_set", json!({ "cell": "A1", "text": "2,5" })), "2.5");
    assert_eq!(rpc(&mut h, "sheet_cell", json!({ "cell": "A1" }))["input"], "4");
    comma(&rpc(&mut h, "sheet_set", json!({ "cell": "B1", "text": "=A1*2,5" })), "2.5");
    let sum = rpc(&mut h, "sheet_set", json!({ "cell": "C1", "text": "=Sum(1,5)" }));
    assert!(sum["error"].is_null(), "{sum}");

    // Innliming beholder feltene som tekst og sier fra.
    let pasted = rpc(&mut h, "sheet_paste", json!({ "cell": "A3", "text": "1,5\t2\n3,25\t4" }));
    assert_eq!(pasted["error"]["code"], "sheet.numbersAsText", "{pasted}");
    assert_eq!(pasted["error"]["params"]["count"], "2", "{pasted}");
    assert_eq!(rpc(&mut h, "sheet_cell", json!({ "cell": "A3" }))["kind"], "text");
    assert_eq!(rpc(&mut h, "sheet_cell", json!({ "cell": "B3" }))["kind"], "number");
    // Brukeren kan be om punktum i stedet.
    rpc(&mut h, "sheet_use_points", json!({ "range": "A3:B4" }));
    assert_eq!(rpc(&mut h, "sheet_cell", json!({ "cell": "A3" }))["input"], "1.5");
    assert_eq!(rpc(&mut h, "sheet_cell", json!({ "cell": "A4" }))["kind"], "number");

    let csv = h.session.sheet_csv();
    assert!(csv.contains("1.5,2"), "{csv}");
}

#[test]
fn spreadsheet_statistics_and_table_follow_the_documents_rounding() {
    let mut h = host();
    rpc(&mut h, "sheet_set", json!({ "cell": "A1", "text": "=1/3" }));
    rpc(&mut h, "sheet_set", json!({ "cell": "A2", "text": "=2.5*10^-12" }));
    let cell = |h: &mut Host, at: &str| rpc(h, "sheet_cell", json!({ "cell": at }))["text"].clone();
    assert_eq!(cell(&mut h, "A2"), "2.5·10^-12");
    let mut settings = rpc(&mut h, "view_state", json!({}))["settings"].clone();
    settings["rounding"] = json!({ "mode": "decimals", "digits": 2 });
    rpc(&mut h, "set_settings", json!({ "settings": settings }));
    // Celler uten eget format følger avrundingen, som resten av appen (D331); statistikk og
    // tabeller under gjør det samme.
    assert_eq!(cell(&mut h, "A1"), "0.33");
    let view = rpc(&mut h, "sheet_view", json!({ "row": 0, "rows": 3, "col": 0, "cols": 1 }));
    assert_eq!(view["cells"][0]["text"], "0.33", "{view}");
    // Verdiene som kopieres, beholder presisjonen og kan leses tilbake.
    let copied = rpc(&mut h, "sheet_copy", json!({ "range": "A1:A2", "inputs": false }));
    assert_eq!(copied, "0.3333333333\n2.5e-12");
    let stats = rpc(&mut h, "stats_one", json!({ "range": "A1:A1" }));
    assert_eq!(stats["result"]["rows"][1]["value"], "0.33", "{stats}");
    object(&mut h, "f(x) = x/3");
    let id = rpc(&mut h, "table_functions", json!({}))[0]["id"].clone();
    let table =
        rpc(&mut h, "table_values", json!({ "ids": [id], "start": 1, "end": 1, "step": 1 }));
    assert_eq!(table["table"]["rows"][0]["values"][0], "0.33", "{table}");
}

#[test]
fn spoken_numbers_use_a_decimal_point() {
    let mut h = host();
    let said = rpc(&mut h, "a11y_speech", json!({ "texts": ["(1.5, 2)"], "language": "nb" }));
    let said = said[0].as_str().unwrap();
    assert!(said.contains("1.5") && !said.contains("1,5"), "{said}");
}

#[test]
fn an_unwieldy_exact_answer_also_gets_a_decimal_value() {
    let mut h = host();
    for (text, expected) in [
        ("1000*1.03^10", vec!["≈ 1343.916379"]),
        ("sin(30)", vec!["= sin(30)", "≈ -0.9880316241"]),
        // Overkommelige eksakte svar står alene.
        ("1/3", vec!["= 1/3"]),
        ("sqrt(2)", vec!["= sqrt(2)"]),
        ("2π", vec!["= 2*π"]),
        ("355/113", vec!["= 355/113"]),
        ("2+2", vec!["= 4"]),
    ] {
        assert_eq!(calculated(&mut h, text), expected, "{text}");
    }
    let factorial = calculated(&mut h, "25!");
    assert_eq!(factorial.len(), 2, "{factorial:?}");
    assert_eq!(factorial[1], "≈ 1.551121004·10^25");

    let a = object(&mut h, "a = 1000*1.03^10");
    assert_eq!(
        lines(&a["result"]),
        ["= 134391637934412192049/100000000000000000", "≈ 1343.916379"]
    );
    // Står det eksakte svaret alt i definisjonen, kommer desimalverdien under.
    let third = object(&mut h, "b = 1/3");
    assert_eq!(lines(&third["result"]), ["≈ 0.3333333333"]);
    let sine = object(&mut h, "c = sin(30)");
    assert_eq!(lines(&sine["result"]), ["≈ -0.9880316241"]);

    // En CAS-rad med desimaltall svarer med desimaltall (brukerens valg 2026-12-07).
    let row = cas(&mut h, 11, "1000*1.03^10");
    assert_eq!(lines(&row["row"]["result"]), ["≈ 1343.916379"]);
    // Løsninger og svar med ukjente står etter en pil, uten tillegg når de er overkommelige.
    let solved = cas(&mut h, 12, "Løs(x^2 = 2)");
    assert_eq!(lines(&solved["row"]["result"]).len(), 1, "{solved}");
    let derivative = cas(&mut h, 13, "Deriver(sin(x))");
    assert_eq!(lines(&derivative["row"]["result"]), ["= cos(x)"]);
}

#[test]
fn the_decimal_form_of_a_row_is_marked_by_rust() {
    let mut h = host();
    let third = object(&mut h, "a = 1/3");
    let id = third["id"].clone();
    let turned = rpc(&mut h, "update_object", json!({ "ids": [id], "patch": { "exact": false } }));
    assert_eq!(lines(&turned["object"]["result"]), ["≈ 0.3333333333"]);
    // En desimalverdi som er lik den eksakte, er ikke tilnærmet.
    let four = object(&mut h, "b = 2 + 2");
    let turned =
        rpc(&mut h, "update_object", json!({ "ids": [four["id"]], "patch": { "exact": false } }));
    assert_eq!(lines(&turned["object"]["result"]), ["= 4"]);
    let reply = calculate(&mut h, "2+2");
    assert_eq!(lines(&reply["answer"]["decimalResult"]), ["= 4"]);
    // Samme regel i kalkulatoren: `=` når desimaltallet er eksakt (1/2 = 0.5), ellers `≈`.
    let half = calculate(&mut h, "1/2");
    assert_eq!(lines(&half["answer"]["decimalResult"]), ["= 0.5"]);
    let third = calculate(&mut h, "1/3");
    assert_eq!(lines(&third["answer"]["decimalResult"]), ["≈ 0.3333333333"]);
}

#[test]
fn one_angle_unit_applies_to_graph_cas_and_calculator() {
    let mut h = host();
    degrees(&mut h, "degrees");
    assert_eq!(calculated(&mut h, "sin(30)"), ["= 1/2"]);
    let p = object(&mut h, "p = sin(30)");
    assert_eq!(p["result"][0]["value"]["text"], "1/2", "{p}");
    assert_eq!(cas(&mut h, 1, "sin(30)")["row"]["output"]["text"], "1/2");
    // atan2 svarer i grader uten omregningsfaktorer i svaret.
    for text in [
        calculated(&mut h, "atan2(1, 1)").join(" "),
        cas(&mut h, 2, "atan2(1, 1)")["row"]["output"]["text"].as_str().unwrap().to_owned(),
    ] {
        assert!(!text.contains('π') && !text.contains("180"), "{text}");
    }
    degrees(&mut h, "standard");
    let sine = calculated(&mut h, "sin(30)");
    assert_eq!(sine[0], "= sin(30)");
}

/// Faktoren `180/π` strykes også når motoren har regnet videre på vinkelen.
#[test]
fn inverse_functions_leave_no_conversion_factors_in_degrees() {
    let mut h = host();
    degrees(&mut h, "degrees");
    for (row, (text, value)) in [
        // atan2 med kjent retning regnes eksakt.
        ("2*atan2(1, 1)", "= 90°"),
        ("atan2(1, 1)/2", "= (45/2)°"),
        ("atan2(1, 1) + 1", "= 46"),
        ("asin(0.3)*2", "≈ 34.91520625°"),
        ("acos(1/3) + 1", "≈ 71.52877937"),
        ("{atan2(1, 2), 3}", "≈ {26.56505118, 3}"),
        // E33: eksakt nå.
        ("asin(sin(40))", "= 40°"),
    ]
    .into_iter()
    .enumerate()
    {
        for shown in [calculated(&mut h, text), lines(&cas(&mut h, row + 1, text)["row"]["result"])]
        {
            assert!(!shown[0].contains('π') && !shown[0].contains("180/"), "{text}: {shown:?}");
            assert_eq!(shown.last().unwrap(), value, "{text}: {shown:?}");
        }
    }
    // I den deriverte hører 180/π med: d/dx atan(x) i grader. Verdien viser at den står rett.
    object(&mut h, "f(x) = Deriver(x*atan(x))");
    let slope = object(&mut h, "k = f(1)");
    assert_eq!(slope["decimalValue"]["text"], "73.64788976", "{slope}");
}

/// `ans` er svaret slik det ble vist, og betyr det samme når det regnes videre med.
#[test]
fn earlier_answers_keep_their_value_in_degrees() {
    let mut h = host();
    degrees(&mut h, "degrees");
    for (first, then, value) in [
        ("atan2(1, 1)", "ans*2", "90°"),
        ("asin(1/3)", "sin(ans)", "0.3333333333"),
        ("30", "sin(ans)", "0.5"),
    ] {
        calculate(&mut h, first);
        let next = calculate(&mut h, then);
        assert_eq!(next["answer"]["decimal"]["text"], value, "{first} → {then}: {next}");
    }
}

/// Uten dokumentvalg regnes det i radianer i alle felt.
#[test]
fn solutions_follow_the_angle_unit_in_the_calculator() {
    let mut h = host();
    degrees(&mut h, "degrees");
    let solved = calculated(&mut h, "Løs(sin(x) = 1/2, 0° <= x <= 360°; x)");
    assert_eq!(solved[0], "→ x = 30° ∨ x = 150°");
    degrees(&mut h, "radians");
    let solved = calculated(&mut h, "Løs(sin(x) = 1/2, 0 <= x <= 2π; x)");
    assert!(solved[0].contains("π/6"), "{solved:?}");
}

#[test]
fn extrema_say_whether_they_are_maxima_or_minima() {
    let mut h = host();
    object(&mut h, "f(x) = x^3 - 3x");
    let reply = input(&mut h, "Ekstremalpunkt(f)");
    assert_eq!(reply["status"], "ok", "{reply}");
    let kinds: Vec<Value> = serde_json::to_value(h.session.objects())
        .unwrap()
        .as_array()
        .unwrap()
        .iter()
        .filter(|o| o["kind"] == "point")
        .map(|o| o["extremum"].clone())
        .collect();
    assert_eq!(kinds, [json!("max"), json!("min")]);
}

/// Verktøyveiledningen spør om tallet; svaret leses etter samme regel som annen inntasting.
#[test]
fn a_decimal_comma_is_explained_when_a_tool_asks_for_a_number() {
    let mut h = host();
    let click = json!({ "click": { "tool": "circleRadius", "view": "graphics",
        "x": 0.0, "y": 0.0, "unitsPerPx": 0.02, "object": null } });
    assert_eq!(rpc(&mut h, "tool_click", click)["status"], "needsValue");
    let answer = rpc(&mut h, "tool_value", json!({ "text": "2,5" }));
    comma(&answer, "2.5");
    assert_eq!(rpc(&mut h, "tool_value", json!({ "text": "2.5" }))["status"], "created");
}

/// Raden til et grafpunkt viser kommandoen med argumentene. Søkeområdet er aldri en del av raden:
/// definisjonsmengden står på funksjonen, og utsnittet hører ikke til dokumentet.
#[test]
fn graph_points_keep_their_arguments_in_the_row() {
    let mut h = host();
    object(&mut h, "f(x) = x^2 - 4");
    object(&mut h, "g(x) = x - 2");
    for (text, shown) in [
        ("E = Skjæring(f, g, 1)", r"(f, g, 1)"),
        ("F = GrafSkjæring(f, g, 2, -20, 20)", r"(f, g, 2)"),
        ("G = Skjæring(x^2, x + 2, 1)", r"(x^{2}, x + 2, 1)"),
    ] {
        let latex = object(&mut h, text)["latex"].as_str().unwrap().to_owned();
        assert!(latex.ends_with(shown), "{text}: {latex}");
    }
}

/// Funn (E40): `Nullpunkt(f, 1)` og `Ekstremalpunkt(f, 1)` med nummer gir `cas.usage` i CAS, mens
/// `Skjæring(f, g, 1)` tar nummeret. Forslaget fra 0M er ikke vedtatt.
#[test]
#[ignore = "E40: Nullpunkt(f, n) og Ekstremalpunkt(f, n) finnes ikke i CAS"]
fn zero_and_extreme_points_keep_their_index_in_the_row() {
    let mut h = host();
    object(&mut h, "f(x) = x^2 - 4");
    for (text, shown) in [
        ("A = Nullpunkt(f, 1)", r"(f, 1)"),
        ("B = Nullpunkt(f, 2)", r"(f, 2)"),
        ("C = Ekstremalpunkt(f, 1)", r"(f, 1)"),
    ] {
        let latex = object(&mut h, text)["latex"].as_str().unwrap().to_owned();
        assert!(latex.ends_with(shown), "{text}: {latex}");
    }
}

/// Kontrollen av riktighet R2.1: en kvartomdreining fjernet `acos` også utenfor definisjonsmengden,
/// så `sin(90 - acos(1.3))` i grader ga det eksakte svaret 1.3. Gjelder grader og radianer. Utenfor
/// definisjonsmengden gir raden nå en feilmelding (D358 Q1).
#[test]
fn a_quarter_turn_keeps_arcus_outside_its_domain() {
    let mut h = host();
    degrees(&mut h, "degrees");
    let code = |v: &Value| v["row"]["error"]["code"].clone();
    assert_eq!(code(&cas(&mut h, 1, "sin(90 - acos(1.3))")), "cas.outsideDomain");
    assert_eq!(cas(&mut h, 2, "sin(90 - acos(0.3))")["row"]["output"]["text"], "0.3");
    degrees(&mut h, "radians");
    assert_eq!(code(&cas(&mut h, 3, "sin(pi/2 - acos(1.3))")), "cas.outsideDomain");
}

/// #91 (eierens valg 2026-12-24): et valgt «Antall desimaler» n gir n desimaler også fra 100 000,
/// også n = 3. Standarden (D5) har fortsatt standardform der. Et tall som ville vist flere
/// gjeldende siffer enn regningen bærer, står på standardform med minst tre gjeldende siffer (PLs
/// valg 2026-12-24), så ingen falske siffer vises.
#[test]
fn chosen_decimals_give_that_many_decimals_also_above_100000() {
    let shown = |mode: &str, digits: u8, text: &str| {
        let mut h = Host::new(None);
        let mut settings = rpc(&mut h, "view_state", json!({}))["settings"].clone();
        settings["rounding"] = json!({ "mode": mode, "digits": digits });
        rpc(&mut h, "set_settings", json!({ "settings": settings }));
        lines(&cas(&mut h, 1, text)["row"]["result"])
    };
    let rounded = |digits: u8, text: &str| shown("decimals", digits, text);
    assert_eq!(rounded(0, "123456.7*2"), ["≈ 246913"]);
    // Et svar som ikke er avrundet, får `=`.
    assert_eq!(rounded(1, "123456.7*2"), ["= 246913.4"]);
    assert_eq!(rounded(4, "-123456.789*2"), ["= -246913.578"]);
    assert_eq!(rounded(1, "123456.789*2"), ["≈ 246913.6"]);
    // Tre valgte desimaler er ikke standarden.
    assert_eq!(rounded(3, "123456.789*2"), ["= 246913.578"]);
    assert_eq!(shown("standard", 3, "123456.789*2"), ["≈ 2.47*10^5"]);
    // Det som rundes til 0, står som før på standardform.
    assert_eq!(rounded(0, "0.4*1"), ["= 4*10^-1"]);
    assert_eq!(rounded(1, "12345678.9*1"), ["= 12345678.9"]);
}

fn with_decimals(digits: u8, text: &str) -> Vec<String> {
    let mut h = Host::new(None);
    let mut settings = rpc(&mut h, "view_state", json!({}))["settings"].clone();
    settings["rounding"] = json!({ "mode": "decimals", "digits": digits });
    rpc(&mut h, "set_settings", json!({ "settings": settings }));
    lines(&cas(&mut h, 1, text)["row"]["result"])
}

/// PLs valg 2026-12-24 (S18): CAS regner desimalsvar med ti gjeldende siffer, så et tall med flere
/// siffer foran desimalpunktet står på standardform. Der har det minst tre gjeldende siffer, som
/// D5, og flere når valget gir flere og regningen bærer dem. Før: `1*10^11` med 0 desimaler.
#[test]
fn above_the_carried_digits_standard_form_has_at_least_three_digits() {
    assert_eq!(with_decimals(0, "123456789012.3*1"), ["≈ 1.23*10^11"]);
    assert_eq!(with_decimals(1, "-123456789012.3*1"), ["≈ -1.23*10^11"]);
    assert_eq!(with_decimals(5, "123456789012.3*1"), ["≈ 1.2346*10^11"]);
    assert_eq!(with_decimals(12, "123456789012.3*1"), ["≈ 1.23456789*10^11"]);
}
