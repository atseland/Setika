//! Bølge 5, W14: store heltall med tierpotens (B18), `RegLin` uten `+ 0`, `Forklaringsgrad(f)`
//! etter `f := RegLin(…)` og `Bytt` på en løsningsmengde der røttene faller sammen.

use serde_json::to_value;
use setika_api::{CasMode, CasResult};

/// Radene kjørt i rekkefølge i én økt, alle i `mode`; den siste raden som `tegn verdi | …`, eller
/// feilkoden.
fn last(rows: &[&str], mode: CasMode) -> String {
    let mut session = crate::common::ten_digits();
    let mut row = serde_json::Value::Null;
    for (i, text) in rows.iter().enumerate() {
        let CasResult::Ok { row: r } = session.cas_eval(i + 1, text, mode) else {
            panic!("{text}: kunne ikke leses")
        };
        row = to_value(r).unwrap();
    }
    if let Some(code) = row["error"]["code"].as_str() {
        return format!("ERR {code}");
    }
    row["result"]
        .as_array()
        .unwrap()
        .iter()
        .map(|l| {
            format!("{} {}", l["sign"].as_str().unwrap(), l["value"]["text"].as_str().unwrap())
        })
        .collect::<Vec<_>>()
        .join(" | ")
}

fn exact(rows: &[&str]) -> String {
    last(rows, CasMode::Exact)
}

fn numeric(rows: &[&str]) -> String {
    last(rows, CasMode::Numeric)
}

/// B18: heltall fra 10^15 skrives med tierpotens i hele svaret. Eksakt modus gjør det bare når
/// tierpotensen sier det samme (høyst ti gjeldende siffer); numerisk modus avrunder, og et tall
/// som vises som det er, har `=` (D374).
#[test]
fn large_whole_numbers_use_powers_of_ten() {
    assert_eq!(exact(&["6.02*10^23*5"]), "equals 3.01*10^24");
    assert_eq!(numeric(&["6.02*10^23*5"]), "equals 3.01*10^24");
    assert_eq!(exact(&["3*10^20"]), "equals 3*10^20");
    assert_eq!(exact(&["-3*10^20"]), "equals -3*10^20");
    assert_eq!(exact(&["10^15"]), "equals 1*10^15");
    // Under 10^15 står sifrene som før.
    assert_eq!(exact(&["10^14"]), "equals 100000000000000");
    assert_eq!(exact(&["999999999999999"]), "equals 999999999999999");
    // Flere enn ti gjeldende siffer: eksakt modus beholder sifrene, med desimalverdien under.
    assert_eq!(exact(&["2^60"]), "equals 1152921504606846976 | approx 1.152921505·10^18");
    assert_eq!(numeric(&["2^60"]), "approx 1.152921505*10^18");
    // Et tall i en liste, og et navn med verdien.
    assert_eq!(exact(&["{10^20, 7}"]), "equals {1*10^20, 7}");
    assert_eq!(exact(&["a := 3*10^20"]), "gives a = 3*10^20");
}

/// E38 (17) og E37 (6): ingen `+ 0` eller `1*` i en tilpasset funksjon.
#[test]
fn regression_has_no_empty_terms() {
    assert_eq!(numeric(&["RegLin({(1,1.9),(2,3.8),(3,5.7)})"]), "approx f(x) = 1.9*x");
    assert_eq!(exact(&["RegPoly({(1,1),(2,4),(3,9),(4,16)}; 2)"]), "gives f(x) = x^2");
}

/// E50: `Forklaringsgrad(f)` etter `f := RegLin(…)` gir forklaringsgraden mot dataene modellen
/// ble laget av, ikke et uregnet kall.
#[test]
fn r_squared_of_a_defined_regression() {
    let data = "f := RegLin({(1,2),(2,3.9),(3,6)})";
    let r2 = |text: String| text.starts_with("approx 0.99916736").then_some(()).ok_or(text);
    assert_eq!(r2(numeric(&[data, "Forklaringsgrad(f)"])), Ok(()));
    let list = ["l := {(1,2),(2,3.9),(3,6)}", "f := RegLin(l)", "Forklaringsgrad(f)"];
    assert_eq!(r2(numeric(&list)), Ok(()));
    // Samme svar som med regresjonen skrevet inn.
    let written = "Forklaringsgrad(RegLin({(1,2),(2,3.9),(3,6)}))";
    assert_eq!(r2(numeric(&[written])), Ok(()));
}

/// E33: røttene som faller sammen når en parameter får en verdi, står én gang.
#[test]
fn substituted_roots_that_coincide_stand_once() {
    let solve = "Løs(x^2 + b x + 4 = 0; x)";
    assert_eq!(exact(&[solve, "Bytt($1; b=4)"]), "gives x = -2");
    assert_eq!(numeric(&[solve, "Bytt($1; b=4)"]), "gives x = -2");
    assert_eq!(exact(&[solve, "Bytt($1; b=5)"]), "gives x = -4 ∨ x = -1");
    // Regresjon fra grenen: en vanlig liste av likninger er ikke alternative løsninger, så
    // `x = 2` to ganger beholdes.
    assert_eq!(exact(&["Bytt({x = a, x = 2, y = 3}; a=2)"]), "gives {x = 2, x = 2, y = 3}");
    // En liste som ikke er løsninger, beholder gjentakelsene.
    assert_eq!(exact(&["Bytt({1, 1, 2}; a=3)"]), "equals {1, 1, 2}");
}
