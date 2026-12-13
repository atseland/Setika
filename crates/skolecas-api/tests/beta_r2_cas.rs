//! Beta-review runde 2, gruppen R2-CAS (docs/review/2026-12-13/beta/runde2/funn.md): det som
//! skjer i CAS-radene, ikke i motoren alene (tegnet foran svaret, svar som brukes videre).

use serde_json::{Value, to_value};
use skolecas_api::{CasMode, CasResult, Session};

/// Radene kjørt i rekkefølge i én økt; linjene i svaret på den siste som `tegn verdi`, eller
/// feilkoden.
fn lines(rows: &[(&str, CasMode)]) -> Vec<String> {
    let mut session = Session::new();
    let mut last = Value::Null;
    for (i, (text, mode)) in rows.iter().enumerate() {
        let CasResult::Ok { row } = session.cas_eval(i + 1, text, *mode) else {
            panic!("{text}: kunne ikke leses")
        };
        last = to_value(row).unwrap();
    }
    if let Some(code) = last["error"]["code"].as_str() {
        return vec![format!("ERR {code}")];
    }
    last["result"]
        .as_array()
        .unwrap()
        .iter()
        .map(|l| {
            format!("{} {}", l["sign"].as_str().unwrap(), l["value"]["text"].as_str().unwrap())
        })
        .collect()
}

fn exact(rows: &[&str]) -> Vec<String> {
    lines(&rows.iter().map(|r| (*r, CasMode::Exact)).collect::<Vec<_>>())
}

fn first(rows: &[&str]) -> String {
    exact(rows).remove(0)
}

/// L2-C-4: et avrundet svar som brukes videre, gir `≈` og ikke `=` i radene som bruker det.
#[test]
fn rounded_answers_stay_approximate() {
    let failures: Vec<String> = [
        (&["N := 8*10^9*1.01^100", "N/8"][..], "approx"),
        (&["N := 8*10^9*1.01^100", "N"][..], "approx"),
        (&["8*10^9*1.01^100", "$1/8"][..], "approx"),
        (&["Numerisk(2^64)", "2*$1"][..], "approx"),
        (&["Numerisk(2^60) + 1"][..], "approx"),
        (&["Numerisk(20!)", "$1 - 20!"][..], "approx"),
        (&["a := 1/3 + 0.5", "6a"][..], "approx"),
        // Uendret: et desimaltall som er eksakt, og regning uten avrunding.
        (&["a := 0.1", "3a"][..], "equals"),
        (&["a := 1.5", "a*2"][..], "equals"),
        (&["Numerisk(1/4)", "4*$1"][..], "equals"),
        (&["2^64", "$1 + 1"][..], "equals"),
    ]
    .iter()
    .filter_map(|(rows, sign)| {
        let got = first(rows);
        (!got.starts_with(sign))
            .then(|| format!("{rows:?}\n    ventet: {sign} …\n    fikk:   {got}"))
    })
    .collect();
    assert!(failures.is_empty(), "{} avvik:\n{}", failures.len(), failures.join("\n"));
}

/// L2-C-4: også når radene spilles av etter en endring i en annen rad, beholdes `≈`.
#[test]
fn rounded_answers_stay_approximate_after_an_edit() {
    let mut session = Session::new();
    for (i, text) in ["N := 8*10^9*1.01^100", "x := 2", "N/8"].iter().enumerate() {
        let CasResult::Ok { .. } = session.cas_eval(i + 1, text, CasMode::Exact) else {
            panic!("{text}")
        };
    }
    let CasResult::Ok { .. } = session.cas_eval(2, "x := 3", CasMode::Exact) else { panic!() };
    let CasResult::Ok { row } = session.cas_eval(3, "N/8", CasMode::Exact) else { panic!() };
    let row = to_value(row).unwrap();
    assert_eq!(row["result"][0]["sign"], "approx", "{row}");
}
