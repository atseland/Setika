//! `If`/`Hvis` i Kalkulator og CAS: grenen velges når vilkåret kan avgjøres, ellers sies det.

use crate::common::{answer, calculate, code, put, rpc};
use serde_json::{Value, json};
use setika_api::{Host, Session};

fn row(host: &mut Host, text: &str) -> Value {
    rpc(host, "cas_eval", json!({ "row": 1, "text": text, "mode": "exact" }))["row"].clone()
}

#[test]
fn the_branch_is_chosen_when_the_condition_can_be_decided() {
    for (text, expected) in [
        ("If(1 > 0, 2, 3)", "2"),
        ("Hvis(1 > 0, 2, 3)", "2"),
        ("if(1 < 0, 2, 3)", "3"),
        ("1 + If(1 > 0, 2, 3)", "3"),
        // Vilkåret regnes eksakt.
        ("If(0.1 + 0.2 > 0.3, 1, 2)", "2"),
        ("If(0.1 + 0.2 >= 0.3, 1, 2)", "1"),
        ("If(sqrt(2)*sqrt(2) != 2, 1, 2)", "2"),
        ("If(1 > 2, 1, 2 > 1, 5, 7)", "5"),
        ("If(1 < 0 or 2 > 1 and 3 > 2, 1, 2)", "1"),
        ("If(not (1 < 0), 1, 2)", "1"),
        // Grenen som ikke velges, regnes ikke ut.
        ("If(1 > 0, 2, 1/0)", "2"),
    ] {
        let mut host = Host::new(None);
        let reply = calculate(&mut host, text);
        assert_eq!(reply["status"], "ok", "{text}: {reply}");
        assert_eq!(reply["answer"]["exact"]["text"], expected, "{text}");
        assert_eq!(row(&mut host, text)["output"]["text"], expected, "{text} i CAS");
    }
}

#[test]
fn definitions_in_the_document_decide_the_condition_in_cas_but_not_in_the_calculator() {
    let mut host = Host::new(None);
    rpc(&mut host, "cas_eval", json!({ "row": 1, "text": "a := -4", "mode": "exact" }));
    rpc(
        &mut host,
        "cas_eval",
        json!({ "row": 2, "text": "f(x) = If(x > 0, x, -x)", "mode": "exact" }),
    );
    for (text, expected) in [("If(a > 0, a, -a)", "4"), ("f(-3) + f(2)", "5"), ("f(a)", "4")] {
        let reply = rpc(&mut host, "cas_eval", json!({ "row": 3, "text": text, "mode": "exact" }));
        assert_eq!(reply["row"]["output"]["text"], expected, "{text} i CAS");
    }
    // Kalkulatoren ser ikke figuren: `a` er et navn uten verdi, så begge grenene står i svaret.
    let reply = calculate(&mut host, "If(a > 0, a, -a)");
    assert_eq!(reply["answer"]["exact"]["text"], "a, a > 0; -a, a <= 0", "{reply}");
    let reply = calculate(&mut host, "f(a)");
    assert_eq!(reply["code"], "calc.documentName", "{reply}");
}

#[test]
fn an_undecided_condition_gives_a_message_that_says_why() {
    let mut host = Host::new(None);
    for text in ["If(sin(x) > 0, x, -x)", "Hvis(x > y, x, -x)", "Deriver(If(sin(x) > 0, x, -x))"] {
        let reply = calculate(&mut host, text);
        assert_eq!(reply["code"], "cas.ifUndecided", "{text}: {reply}");
        assert_eq!(row(&mut host, text)["error"]["code"], "cas.ifUndecided", "{text} i CAS");
    }
}

/// En funksjon skrevet med `Hvis` er den samme som med delt forskrift: punktene i figuren, svarene
/// og den deriverte er like, også med flere vilkår og `Hvis` i `ellers`.
#[test]
fn a_function_with_if_is_a_piecewise_function() {
    for (with_if, pieces) in [
        ("Hvis(x < 1, x^2 - 1, 3 - x)", "x^2 - 1, x < 1; 3 - x, x >= 1"),
        ("Hvis(x < 2, x^2 - 1, x < 4, 3, 7 - x)", "x^2 - 1, x < 2; 3, 2 <= x < 4; 7 - x, x >= 4"),
        ("Hvis(x < 0, -x, Hvis(x < 2, x, 4 - x))", "-x, x < 0; x, 0 <= x < 2; 4 - x, x >= 2"),
        ("Hvis(x > 3, 1, x > 1, 2, 3)", "1, x > 3; 2, 1 < x <= 3; 3, x <= 1"),
    ] {
        for ask in [
            "Nullpunkt(f)",
            "Ekstremalpunkt(f)",
            "Bunnpunkt(f)",
            "Vendepunkt(f)",
            "Deriver(f)",
            "f(2)",
            "Løs(f(x) = 1)",
        ] {
            let answer = |definition: &str| {
                let mut s = crate::common::session_on(setika_api::SurfaceKind::Plane);
                crate::common::put(&mut s, &format!("f(x) := {definition}"));
                let r = crate::common::put(&mut s, ask);
                (r.result.iter().map(|l| l.value.text.clone()).collect::<Vec<_>>(), r.status)
            };
            assert_eq!(answer(with_if), answer(pieces), "{with_if}: {ask}");
        }
    }
}

#[test]
fn without_a_branch_that_applies_there_is_no_value() {
    let mut host = Host::new(None);
    let reply = calculate(&mut host, "If(1 < 0, 2)");
    assert_eq!(reply["code"], "cas.undefined", "{reply}");
}

/// #256: er vilkåret avgjort av den første delen, regnes ikke den andre ut, som i grafen.
#[test]
fn the_first_part_of_a_condition_decides_alone() {
    let mut s = Session::new();
    put(&mut s, "f(x) := Hvis(x>0 && 1/x>2, 1, 5)");
    put(&mut s, "g(x) := Hvis(x<=0 eller 1/x>2, 1, 5)");
    for (row, want) in [
        ("f(0)", "5"),
        ("f(-1)", "5"),
        ("f(1/4)", "1"),
        ("f(1)", "5"),
        ("g(0)", "1"),
        ("g(1)", "5"),
        ("Hvis(0>0 && 1/0>2, 1, 5)", "5"),
        ("Hvis(1>0 eller 1/0>2, 1, 5)", "1"),
    ] {
        assert_eq!(answer(&put(&mut s, row)), want, "{row}");
    }
    // Den første delen avgjør ikke, eller har selv ingen verdi.
    for row in ["Hvis(1>0 && 1/0>2, 1, 5)", "Hvis(1/0>2 && 0>1, 1, 5)"] {
        assert_eq!(code(&put(&mut s, row)), Some("cas.undefined"), "{row}");
    }
}
