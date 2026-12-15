//! Bølge 6, W16 (E33): antallet ledd i en sum leses også når summen står i en definisjon eller en
//! tidligere rad, ikke bare når den står i `Løs` selv.

use skolecas_api::{CasMode, CasResult, Session};

/// Svaret (`output.text`) eller feilkoden på siste rad, radene kjørt i rekkefølge i én økt.
fn last(rows: &[&str]) -> String {
    let mut session = Session::new();
    let mut out = String::new();
    for (i, text) in rows.iter().enumerate() {
        let CasResult::Ok { row } = session.cas_eval(i + 1, text, CasMode::Exact) else {
            panic!("{text}: kunne ikke leses")
        };
        let row = serde_json::to_value(row).unwrap();
        out = match row["error"]["code"].as_str() {
            Some(code) => format!("ERR {code}"),
            None => row["output"]["text"].as_str().unwrap_or_default().to_owned(),
        };
    }
    out
}

#[test]
fn a_sum_in_a_definition_counts_whole_terms() {
    let define = "S(n) := Sum(2k; k, 1, n)";
    assert_eq!(last(&[define, "Løs(S(n) = 110)"]), "n = 10");
    assert_eq!(last(&[define, "Løs(S(n) = 110; n)"]), "n = 10");
    assert_eq!(last(&[define, "Løs(S(2m) = 110)"]), "m = 5");
    assert_eq!(last(&[define, "Løs(S(m) + S(2) = 116)"]), "m = 10");
    assert_eq!(last(&[define, "Løs(S(n) = 111)"]), "ERR cas.countNotWhole");
    // Definisjonen svarer og regner som før.
    assert_eq!(last(&[define]), "S(n) = n*(n + 1)");
    assert_eq!(last(&[define, "S(10)"]), "110");
    assert_eq!(last(&[define, "S(n) + 1"]), "n^2 + n + 1");
    assert_eq!(last(&[define, "Deriver(S(n))"]), "2*n + 1");
}

#[test]
fn a_reference_to_a_sum_counts_whole_terms() {
    let sum = "Sum(2k; k, 1, n)";
    assert_eq!(last(&[sum, "Løs($1 = 110)"]), "n = 10");
    // Selve referansen gir det samme som før.
    assert_eq!(last(&[sum, "$1 + 3"]), "n^2 + n + 3");
    assert_eq!(last(&[sum]), "n*(n + 1)");
}

#[test]
fn a_system_with_a_count_drops_the_negative_root() {
    let system = "Løs({S(n) = a, a = 110}; n, a)";
    assert_eq!(last(&["S(n) := Sum(2k; k, 1, n)", system]), "n = 10, a = 110");
    assert_eq!(last(&["Sum(2k; k, 1, n)", "Løs({$1 = a, a = 110}; n, a)"]), "n = 10, a = 110");
}

/// `$n` får summen slik den står bare i vanlig utregning; `#n` kopierer alltid svaret.
#[test]
fn a_reference_follows_the_sum_only_in_plain_rows() {
    // Radverktøyet Deriver har endret verdien: `$1` er den deriverte, ikke summen.
    let mut session = Session::new();
    let CasResult::Ok { .. } = session.cas_eval(1, "Sum(2k; k, 1, n)", CasMode::Derivative) else {
        panic!("rad 1")
    };
    let CasResult::Ok { row } = session.cas_eval(2, "$1", CasMode::Exact) else { panic!("rad 2") };
    let row = serde_json::to_value(row).unwrap();
    assert_eq!(row["output"]["text"], "2*n + 1");
}

/// `#n` kopierer svaret slik det er, ikke summen med navn i (som kunne endret seg).
#[test]
fn a_copy_is_the_answer_not_the_written_sum() {
    // En kopi med `#` er svaret slik det var, ikke summen med `a` (som kunne endret seg).
    let mut session = Session::new();
    for (i, text) in ["a := 2", "Sum(a*k; k, 1, n)"].iter().enumerate() {
        session.cas_eval(i + 1, text, CasMode::Exact);
    }
    let CasResult::Ok { row } = session.cas_eval(3, "#2", CasMode::Exact) else { panic!("rad 3") };
    assert_eq!(serde_json::to_value(row).unwrap()["input"], "(n*(n + 1))");
}
