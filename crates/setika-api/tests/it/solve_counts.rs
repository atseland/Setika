//! Bølge 6, W16 (E33): antallet ledd i en sum leses også når summen står i en definisjon eller en
//! tidligere rad, ikke bare når den står i `Løs` selv.

use setika_api::{CasMode, CasResult, Session};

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

/// #274: kravet om hele tall står i definisjonen selv om leddet som stiller det, forkortes bort. Det
/// gjelder i `Løs`, `Nullpunkt`, verdien i et tall og `Bytt`, som når uttrykket er skrevet rett inn.
#[test]
fn a_cancelled_count_still_needs_whole_numbers() {
    let half = "f(n) := nCr(n, 2) - nCr(n, 2) + n - 5/2";
    for (rows, expected) in [
        (&[half, "Løs(f(n) = 0)"][..], "{}"),
        (&[half, "Løs(f(x) = 0; x)"], "{}"),
        (&[half, "Nullpunkt(f)"], "{}"),
        (&[half, "f(5/2)"], "ERR cas.undefinedAt"),
        (&[half, "f(-1)"], "ERR cas.undefinedAt"),
        (&[half, "f(0)"], "-5/2"),
        (&[half, "Løs(f(n) + 1/2 = 0)"], "n = 2"),
        (&[half, "g(x) := f(x) + 1/2", "Løs(g(x) = 0)"], "x = 2"),
        (&[half, "g(x) := f(x) + 1", "Løs(g(x) = 0)"], "{}"),
        (&[half, "Bytt(f(n); n, 5/2)"], "ERR cas.undefinedAt"),
        (&["Nullpunkt(nCr(x, 2) - nCr(x, 2) + x - 5/2)"], "{}"),
        (&["Nullpunkt(nCr(x, 2) - nCr(x, 2) + x - 2)"], "x = 2"),
        (&["Nullpunkt(gcd(x, 2) - gcd(x, 2) + x - 5/2)"], "{}"),
        (&["Nullpunkt(nCr(x, 2) - 6)"], "x = 4"),
        (&["Bytt(nCr(x, 2) - nCr(x, 2) + x; x, 5/2)"], "ERR cas.undefinedAt"),
        (&["Bytt(nCr(x, 2) - nCr(x, 2) + x; x, 3)"], "3"),
        // Tallet som telles, er `2n`, og det er helt for `n = 5/2`.
        (&["f(n) := nCr(2n, 2) - nCr(2n, 2) + n - 5/2", "Løs(f(n) = 0)"], "n = 5/2"),
        (&["f(n, k) := nCr(n, k) - nCr(n, k) + n", "f(5/2, 1)"], "ERR cas.undefinedAt"),
        (&["f(n, k) := nCr(n, k) - nCr(n, k) + n", "f(5, 1)"], "5"),
        (&["f(n) := nCr(n, 2) - nCr(n, 2)", "Løs(f(n) = 0)"], "ERR cas.holdsWhereCounted"),
    ] {
        assert_eq!(last(rows), expected, "{rows:?}");
    }
}

/// Kravet følger definisjonen når raden endres.
#[test]
fn an_edited_definition_drops_the_count() {
    let mut session = Session::new();
    let mut run = |row: usize, text: &str| {
        let CasResult::Ok { row } = session.cas_eval(row, text, CasMode::Exact) else {
            panic!("{text}: kunne ikke leses")
        };
        serde_json::to_value(row).unwrap()["output"]["text"].as_str().unwrap_or("-").to_owned()
    };
    run(1, "f(n) := nCr(n, 2) - nCr(n, 2) + n - 5/2");
    assert_eq!(run(2, "Løs(f(n) = 0)"), "{}");
    run(1, "f(n) := n - 5/2");
    assert_eq!(run(2, "Løs(f(n) = 0)"), "n = 5/2");
    run(1, "f(n) := nPr(n, 1) - nPr(n, 1) + n - 5/2");
    assert_eq!(run(2, "Løs(f(n) = 0)"), "{}");
}

/// #277: kravet følger et navn uten parameter som det følger `f(n)`, også et navn for en likning,
/// et punkt eller et navn bygget av navnet.
#[test]
fn a_name_without_a_parameter_keeps_its_requirements() {
    let u = "u := x/x + x";
    let count = "T := nCr(n, 2) - nCr(n, 2) + n - 5/2";
    for (rows, expected) in [
        (&[u][..], "u = x/x + x"),
        (&[u, "u"], "x + 1"),
        (&[u, "Løs(u = 1)"], "{}"),
        (&[u, "Løs(u = 2)"], "x = 1"),
        (&[u, "Nullpunkt(u - 1)"], "{}"),
        (&[u, "Bytt(u; x = 0)"], "ERR cas.undefinedAt"),
        (&[u, "Løs($1 = 1)"], "{}"),
        (&[u, "w := 3u + 1", "Løs(w = 4)"], "{}"),
        (&[u, "f(x) := u", "f(0)"], "ERR cas.undefinedAt"),
        (&["a := 2", "u := (x - a)/(x - a) + x", "Løs(u = 3)"], "{}"),
        (&["u := sqrt(x)^2", "Løs(u = -1)"], "{}"),
        (&["u := x^2/x = 0", "Løs(u)"], "{}"),
        (&["P := (x/x, x)", "Løs(x(P) = 1)"], "x < 0 ∨ x > 0"),
        (&[count, "Løs(T = 0)"], "{}"),
        (&[count, "Løs(T + 1/2 = 0)"], "n = 2"),
        (&[count, "Bytt(T; n = 5/2)"], "ERR cas.undefinedAt"),
        // Uten tapte krav vises navnet forenklet som før.
        (&["u := 2x + 3x"], "u = 5*x"),
        (&["u := (2x + 4)/2"], "u = x + 2"),
        (&["a := sqrt(2)^2"], "a = 2"),
    ] {
        assert_eq!(last(rows), expected, "{rows:?}");
    }
    let mut session = Session::new();
    let mut run = |row: usize, text: &str| {
        let CasResult::Ok { row } = session.cas_eval(row, text, CasMode::Exact) else {
            panic!("{text}: kunne ikke leses")
        };
        serde_json::to_value(row).unwrap()["output"]["text"].as_str().unwrap_or("-").to_owned()
    };
    run(1, u);
    assert_eq!(run(2, "Løs(u = 1)"), "{}");
    run(1, "u := x + 1");
    assert_eq!(run(2, "Løs(u = 1)"), "x = 0");
    run(1, u);
    assert_eq!(run(2, "Løs(u = 1)"), "{}");
}
