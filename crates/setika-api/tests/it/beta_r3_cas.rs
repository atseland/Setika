//! Beta-review runde 3, gruppen R3-CAS (e6019582:docs/review/2026-12-13/beta/runde3/funn.md): det som
//! skjer i CAS-radene.

use crate::common::eval;
use serde_json::{Value, to_value};
use setika_api::{CasMode, CasResult, InputResult, Session};

/// Svaret på hver rad som `tegn verdi`-linjer, eller `ERR kode`.
fn answer(row: &Value) -> String {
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

/// Radene kjørt i rekkefølge i `session`; svaret på hver rad.
fn run_in(session: &mut Session, rows: &[&str]) -> Vec<String> {
    let mut out = Vec::new();
    // Radene skrives under dem som alt står der.
    let first = session.cas_rows().len() + 1;
    for (i, text) in rows.iter().enumerate() {
        match session.cas_eval(first + i, text, CasMode::Exact) {
            CasResult::Ok { row } => out.push(answer(&to_value(row).unwrap())),
            CasResult::Error { error, .. } => out.push(format!("ERR {}", error.code)),
        }
    }
    out
}

/// Svaret på siste rad.
fn last(rows: &[&str]) -> String {
    run_in(&mut crate::common::ten_digits(), rows).pop().unwrap()
}

/// Sjekk hver sak; alle avvik vises samlet.
fn check(cases: &[(&[&str], &str)]) {
    let failures: Vec<String> = cases
        .iter()
        .filter_map(|(rows, want)| {
            let got = last(rows);
            (got != *want).then(|| format!("{rows:?}\n    ventet: {want}\n    fikk:   {got}"))
        })
        .collect();
    assert!(failures.is_empty(), "{} avvik:\n{}", failures.len(), failures.join("\n"));
}

/// T2-C-1: et navn definert som et uttrykk (`g := Deriver(f)`) og skrevet `g(…)` kalles, i
/// stedet for å ganges. Et navn som holder et tall, krever `*` foran en parentes (G4).
#[test]
fn a_name_holding_an_expression_is_called() {
    let derived = ["f(x) := x^3", "g := Deriver(f)"];
    let with = |row: &'static str| -> Vec<&str> { [&derived[..], &[row]].concat() };
    let regression = "p := RegEksp({(0,1200),(2,1450),(4,1760),(6,2110)})";
    check(&[
        (&with("Løs(g(x) = 12)"), "gives x = -2 ∨ x = 2"),
        (&with("g(2)"), "equals 12"),
        (&with("2g(x)"), "equals 6*x^2"),
        (&[&derived[..], &["h(x) := g(x) + 1", "h(1)"]].concat(), "equals 4"),
        (&["f(x) := x^3", "g := f'(x)", "Løs(g(x) = 12)"], "gives x = -2 ∨ x = 2"),
        (&["f := x^2 + 1", "f(3)"], "equals 10"),
        (&["f := x^2 + 1", "Løs(f(x) = 10)"], "gives x = -3 ∨ x = 3"),
        (&[regression, "Løs(p(x) = 3000)"], "approx x = 9.700487733"),
        (&["A := π r^2", "A(3)"], "equals 9*π"),
        (&["k := a x", "k(2)"], "equals 2*a"),
        // To frie symboler uten x: ikke et kall, og ikke et produkt.
        (&["k := a*b", "k(2)"], "ERR fn.notFunction"),
        // Et navn som holder et tall, er ingen funksjon: raden krever `*` (G4).
        (&["a := 3", "a(2)"], "ERR parse.notAFunction"),
        (&["a := 3", "a*(2)"], "equals 6"),
        (&["a := 3", "a(x + 1)"], "ERR parse.notAFunction"),
        (&["a := 3", "a*(x + 1)"], "equals 3*x + 3"),
        (&["K := 5000", "K(1 + 0.05)^2"], "ERR parse.notAFunction"),
        (&["K := 5000", "K*(1 + 0.05)^2"], "equals 5512.5"),
        (&["r := 2", "A := π r^2", "A(3)"], "ERR parse.notAFunction"),
        // Et navn som holder en kommando, kalles; er verdien et tall, krever raden `*`, også i en
        // potens: `s*(2)^2` er `s·2²`.
        (&["s := Sum(k; k, 1, 10)", "s(2)"], "ERR parse.notAFunction"),
        (&["s := Sum(k; k, 1, 10)", "s*(2)"], "equals 110"),
        (&["s := Sum(k; k, 1, 10)", "s*(2)^2"], "equals 220"),
    ]);
}

/// T2-C-1: raden `g(2)` er et tall, ikke en funksjon som tegnes. Objektet leses fra teksten
/// uten å regne den ut, og må lese `g(` som kall, som svaret gjør.
#[test]
fn a_called_name_is_not_drawn_as_a_product() {
    let mut session = crate::common::ten_digits();
    let rows = ["f(x) := x^3", "g := Deriver(f)", "g(2)"];
    let mut last = None;
    for (i, text) in rows.iter().enumerate() {
        let CasResult::Ok { row } = session.cas_eval(i + 1, text, CasMode::Exact) else {
            panic!("{text}")
        };
        last = Some(to_value(row).unwrap());
    }
    let row = last.unwrap();
    assert_eq!(answer(&row), "equals 12");
    assert!(row.get("object").is_none_or(Value::is_null), "{row}");
    // Mattefeltet leser `g(2)` med de samme navnene: som kall. `a(2)` med `a := 3` kan ikke
    // leses (G4), og `a*(2)` er produktet.
    assert_eq!(session.edit_latex("g(2)").as_deref(), Some("g(2)"));
    let mut product = crate::common::ten_digits();
    run_in(&mut product, &["a := 3"]);
    assert_eq!(product.edit_latex("a(2)"), None);
    assert_eq!(product.edit_latex("a*(2)").as_deref(), Some(r"a\cdot 2"));
}

/// T2-C-1: et navn som holder et tall regnet fra en funksjon (`k := f'(1)`), ganges:
/// ettpunktsformelen `k*(x - 1) + 1` er `2*x - 1`; uten `*` gir raden en feil (G4). Uten navn er den et uttrykk og tegnes ikke
/// (D344 K1).
#[test]
fn a_number_from_a_function_is_still_a_product() {
    for (definition, want) in [("k := f'(1)", "2*x - 1"), ("k := f(1)", "x")] {
        let mut session = crate::common::ten_digits();
        let rows = ["f(x) := x^2", definition, "k*(x - 1) + 1"];
        let mut last = None;
        for (i, text) in rows.iter().enumerate() {
            let CasResult::Ok { row } = session.cas_eval(i + 1, text, CasMode::Exact) else {
                panic!("{text}")
            };
            last = Some(to_value(row).unwrap());
        }
        let row = last.unwrap();
        assert_eq!(row["output"]["text"], want, "{definition}: {row}");
        assert!(row.get("object").is_none_or(Value::is_null), "{definition}: {row}");
    }
    check(&[
        (&["s := Sum(k; k, 1, 10)", "s*(3)!"], "equals 330"),
        (&["f(x) := x^2", "k := f'(1)", "k(x - 1) + 1"], "ERR parse.notAFunction"),
    ]);
}

/// T2-C-1: også når en rad over endres og radene regnes ut på nytt.
#[test]
fn a_called_name_survives_recomputation() {
    let mut session = crate::common::ten_digits();
    let rows = ["f(x) := x^3", "g := Deriver(f)", "a := 1", "g(2)"];
    assert_eq!(run_in(&mut session, &rows).pop().unwrap(), "equals 12");
    let CasResult::Ok { .. } = session.cas_eval(3, "a := 2", CasMode::Exact) else { panic!() };
    let CasResult::Ok { row } = session.cas_eval(4, "g(2)", CasMode::Exact) else { panic!() };
    assert_eq!(answer(&to_value(row).unwrap()), "equals 12");
}

/// T4-C-1: `Bytt` med verdien der formelen fra `Løs` ikke gjelder, er ingen «ingen løsning». E38
/// (20): raden løser da likningen på nytt med verdien satt inn, uten forenkling, så en nevner som
/// blir null, står (`x^2/(x - 0) = 0` har ingen løsning).
#[test]
fn substitution_outside_the_formula_is_not_an_empty_set() {
    check(&[
        (&["Løs(k*x^2+4x+k=0; x)", "Bytt($1; k=0)"], "gives x = 0"),
        (&["Løs(a*x^2+2x+1=0; x)", "Bytt($1; a=0)"], "gives x = -1/2"),
        (&["Løs(k*x^2-2x+1=0; x)", "Bytt($1; k=0)"], "gives x = 1/2"),
        (&["Løs(a*x=b; x)", "Bytt($1; {a=0, b=0})"], "gives {x ∈ ℝ}"),
        (&["Løs(a*x=b; x)", "Bytt($1; a=0, b=1)"], "equals {}"),
        (&["Løs(x/(x-a)=0; x)", "Bytt($1; a=0)"], "equals {}"),
        (&["Løs(x^2/(x-a)=0; x)", "Bytt($1; a=0)"], "equals {}"),
        (&["Løs((x-1)/(x-a)=0; x)", "Bytt($1; a=1)"], "equals {}"),
        (&["Løs(x/(x-a)=0; x)", "Bytt($1; a=1)"], "gives x = 0"),
        // Uendret: ingen løsning når grenen for verdien sier det, eller et annet vilkår feiler.
        (&["Løs(a*x=1; x)", "Bytt($1; a=0)"], "equals {}"),
        (&["Løs(k*x^2+4x+k=0; x)", "Bytt($1; k=3)"], "equals {}"),
        (&["Løs(k*x^2+4x+k=0; x)", "Bytt($1; k=1)"], "gives x = -2 - sqrt(3) ∨ x = sqrt(3) - 2"),
        (&["Løs(a x^2 + x = 0; x)", "Bytt($1; a=0)"], "gives x = 0"),
    ]);
}

/// E38 (20) med en definert funksjon i likningen: funksjonen settes inn før verdien, så `k` finnes.
#[test]
fn substitution_into_a_solved_function_finds_the_parameter() {
    check(&[
        (&["f(x) := k*x^2 + 4x + k", "Løs(f(x) = 0; x)", "Bytt($2; k = 0)"], "gives x = 0"),
        (&["f(x) := a*x - b", "Løs(f(x) = 0; x)", "Bytt($2; a = 0, b = 0)"], "gives {x ∈ ℝ}"),
    ]);
}

/// T4-G-3: en kjent verdi i grensen til en sum settes inn før grensen kontrolleres.
#[test]
fn known_values_in_sum_bounds() {
    check(&[
        (&["m := 12", "Løs(Sum(k; k, 1, m*n) = 300; n)"], "gives n = 2"),
        (&["m := 12", "NLøs(Sum(k; k, 1, m*n) = 300; n)"], "gives n = 2"),
        (&["Løs(Sum(k; k, 1, 12n) = 300; n)"], "gives n = 2"),
    ]);
}

/// T2-C-5: en ukjent eller feilstavet kommando gir en melding, ikke et ekko med `=`.
#[test]
fn unknown_commands_are_errors() {
    let f = "f(x) := x^3 - 3x";
    check(&[
        // Begynner navnet med et kommandonavn, foreslås det (#72).
        (&[f, "Nullpunkter(f)"], "ERR cas.unknownCommandNear"),
        (&[f, "Funksjon(f, 0, 2)"], "ERR cas.unknownCommand"),
        (&["Tull(x, 2)"], "ERR cas.unknownCommand"),
        // Uendret: kjente kommandoer og egne funksjoner. Et navn som ikke er en funksjon,
        // krever `*` foran en parentes (G4).
        (&[f, "Derivert(f)"], "equals 3*x^2 - 3"),
        (&["Kost(x) := 2x + 3", "Kost(2)"], "equals 7"),
        (&["Kost(x) = 2x + 3", "Kost(2)"], "equals 7"),
        (&["Saldo(1) := 100", "Saldo(n) := Saldo(n-1)*1.05", "Saldo(3)"], "equals 441/4"),
        (&["g(a)"], "ERR parse.notAFunction"),
        // Den deriverte av en egen funksjon (GPT-kontrollen F2).
        (&["Kost(x) := 2x + 3", "Kost'(2)"], "equals 2"),
        (&["Kost(x) = 2x + 3", "Kost'(2)"], "equals 2"),
        (&["Tull'(2)"], "ERR cas.unknownCommand"),
    ]);
}

/// T2-C-5: et navn fra figuren med form som en kommando virker fortsatt.
#[test]
fn figure_names_shaped_like_commands_still_work() {
    let mut session = crate::common::ten_digits();
    let made = eval(&mut session, "Pris(x) = 3x");
    assert!(matches!(made, InputResult::Ok { .. }), "{:?}", to_value(&made).unwrap());
    assert_eq!(run_in(&mut session, &["Pris(2)", "Pris'(2)"]), ["equals 6", "equals 3"]);
}

/// Svaret og om raden tegnes (`object`), for siste rad.
fn drawn(rows: &[&str]) -> (String, bool) {
    let mut session = crate::common::ten_digits();
    let mut last = None;
    for (i, text) in rows.iter().enumerate() {
        let CasResult::Ok { row } = session.cas_eval(i + 1, text, CasMode::Exact) else {
            panic!("{text}")
        };
        last = Some(to_value(row).unwrap());
    }
    let row = last.unwrap();
    (answer(&row), row.get("object").is_some_and(|o| !o.is_null()))
}

/// GPT-kontrollen F1 og F3: et navn som holder et tall fra `$n` eller en kommando, leses som
/// produkt, som på main: i svaret, med parenteser og potenser, og i objektet som tegnes. Fasiten
/// er `a := 3`, som alltid er et produkt.
#[test]
fn a_number_from_a_row_reference_or_command_is_a_product() {
    let tails = [
        "(a*(2))^2",
        "a*(2)^2",
        "(a*(2))!",
        "a*(2)!",
        "6/(a*(2))",
        "2^(a*(2))",
        "a*(x+1)",
        "a*(x+1)^2",
    ];
    for tail in tails {
        let want = drawn(&["a := 3", tail]);
        assert_eq!(drawn(&["3", "a := $1", tail]), want, "a := $1, {tail}");
    }
    let s = "s := Sum(k; k, 1, 10)";
    for (tail, want) in [("(s*(2))^2", "equals 12100"), ("s*(2)^2", "equals 220")] {
        assert_eq!(drawn(&[s, tail]).0, want, "{tail}");
    }
    // Et uttrykk i x uten navn tegnes ikke (D344 K1).
    let (answer, object) = drawn(&[s, "s*(x+1)"]);
    assert!(answer == "equals 55*x + 55" && !object, "s*(x+1): {answer}, {object}");
}

/// GPT-kontrollen F1: når raden `$n` viser til endres, leses navnet på nytt.
#[test]
fn a_row_reference_changing_kind_is_read_again() {
    for (first, then, before, after) in [
        ("x^2", "3", "equals 4", "ERR parse.notAFunction"),
        ("3", "x^2", "ERR parse.notAFunction", "equals 4"),
    ] {
        let mut session = crate::common::ten_digits();
        let rows = [first, "a := $1", "a(2)"];
        assert_eq!(run_in(&mut session, &rows).pop().unwrap(), before, "{first}");
        let CasResult::Ok { .. } = session.cas_eval(1, then, CasMode::Exact) else { panic!() };
        let rows = session.cas_rows();
        let row = to_value(&rows[2]).unwrap();
        assert_eq!(answer(&row), after, "{first} -> {then}");
    }
}

/// T2-C-4: en vektor laget med `Vektor((a, b))` brukes i skalarprodukt og lengde.
#[test]
fn position_vectors_in_arithmetic() {
    let u = "u := Vektor((3,4))";
    let v = "v := Vektor((4,-3))";
    check(&[
        (&[u, v, "u*v"], "equals 0"),
        (&[u, "abs(u)"], "equals 5"),
        (&["abs(Vektor((3,4)))"], "equals 5"),
        (&["Vektor((3,4))*Vektor((1,2))"], "equals 11"),
    ]);
}

/// E38 (23): om `s(2)` er et kall eller et produkt, avgjøres av den samme regelen (`holding`) for
/// svaret og visningen av raden, og mattefeltet leser teksten tilbake med de samme navnene.
#[test]
fn a_name_holding_a_value_is_read_the_same_in_the_field_the_view_and_the_answer() {
    for (first, product, answer) in [
        ("s := Sum({1, 2, 3})", true, "12"),
        ("s := Sum(k; k, 1, 3)", true, "12"),
        ("s := Sum(k x; k, 1, 3)", false, "12"),
        ("s := Deriver(x^3)", false, "12"),
        ("s := Sum({x, 2})", false, "4"),
    ] {
        let mut s = Session::new();
        s.cas_eval(1, first, CasMode::Exact);
        assert_eq!(s.edit_latex("s(2)").as_deref(), Some("s(2)"), "{first}");
        let CasResult::Ok { row } = s.cas_eval(2, "s(2)", CasMode::Exact) else { panic!() };
        // Holder navnet et tall, er `s(2)` ingen funksjon (G4).
        if product {
            assert_eq!(row.error.map(|e| e.code).as_deref(), Some("parse.notAFunction"), "{first}");
            continue;
        }
        assert_eq!(row.input_view_latex, "s(2)", "{first}");
        assert_eq!(row.output.map(|o| o.text).as_deref(), Some(answer), "{first}");
    }
}
