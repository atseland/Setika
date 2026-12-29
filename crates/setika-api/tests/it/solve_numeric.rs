//! `NLøs` er et annet navn på `Løs` (B24, brukerens valg 2026-12-15): eksakt svar går foran, `Løs`
//! søker numerisk når det mangler, og et søk uten treff er ikke et bevis for en tom løsningsmengde.
//! Også definisjonsmengden i `Løs` (N1), `Deriver(f(t))` (N2) og flere ulikheter i `Løs` (N5).

use serde_json::to_value;
use setika_api::{CasMode, CasResult, Session};

/// Svaret på en rad: teksten, eller `ERR kode`; og beskjeden under (`note`).
fn eval(session: &mut Session, row: usize, text: &str, mode: CasMode) -> (String, Option<String>) {
    let row = match session.cas_eval(row, text, mode) {
        CasResult::Ok { row } => row,
        CasResult::Error { error, .. } => {
            let code = to_value(error).unwrap()["code"].as_str().unwrap().to_owned();
            return (format!("ERR {code}"), None);
        }
    };
    let row = to_value(row).unwrap();
    let note = row["note"]["code"].as_str().map(str::to_owned);
    let text = match row["error"]["code"].as_str() {
        Some(code) => format!("ERR {code}"),
        None => row["output"]["text"].as_str().unwrap_or("").to_owned(),
    };
    (text, note)
}

/// Radene i rekkefølge i én økt; svaret på den siste.
fn run(rows: &[&str]) -> (String, Option<String>) {
    let mut session = crate::common::ten_digits();
    let mut last = (String::new(), None);
    for (i, text) in rows.iter().enumerate() {
        last = eval(&mut session, i + 1, text, CasMode::Exact);
    }
    last
}

fn answer(rows: &[&str]) -> String {
    run(rows).0
}

#[test]
fn nsolve_is_another_name_for_solve() {
    for argument in [
        "x^2 = 2",
        "x^2 = 4, 0 <= x <= 5; x",
        "cos(x) = x",
        "x^3 - 3x + 1 = 0, 0 <= x <= 2; x",
        "sin(x) = 0.5, 6 <= x <= 12",
        "{x + y = 5, x - y = 1}; x, y",
        "x^2 > 4",
        "e^x = x",
    ] {
        let solve = run(&[&format!("Løs({argument})")]);
        for name in ["NLøs", "NSolve", "nløs", "Solve"] {
            assert_eq!(run(&[&format!("{name}({argument})")]), solve, "{name}({argument})");
        }
    }
}

#[test]
fn an_exact_answer_stays_exact() {
    assert_eq!(answer(&["Løs(x^2 = 2)"]), "x = -sqrt(2) ∨ x = sqrt(2)");
    assert_eq!(answer(&["NLøs(x^2 = 2)"]), "x = -sqrt(2) ∨ x = sqrt(2)");
    assert_eq!(run(&["NLøs(x^2 = 2)"]).1, None);
    // Familier og betingelser er eksakte svar, ikke tall.
    assert_eq!(answer(&["NLøs(sin(x) = 0)"]), "x = k·π (k ∈ ℤ)");
    assert!(answer(&["NLøs(a x^2 = 8; x)"]).contains("når a > 0"));
    assert_eq!(answer(&["NLøs(sin(x) = 1/2, 0 <= x <= 2pi)"]), "x = π/6 ∨ x = 5*π/6");
}

#[test]
fn a_solution_set_proven_empty_stays_empty() {
    assert_eq!(run(&["Løs(x^2 + 1 = 0)"]), ("{}".into(), Some("solve.noRealComplex".into())));
    assert_eq!(answer(&["NLøs(x^2 + 1 = 0)"]), "{}");
    assert_eq!(answer(&["Løs((x-1)^2 + 10^(-12) = 0)"]), "{}");
    assert_eq!(answer(&["Løs(sqrt(x - 1) + 10^(-13) = 0, 0 <= x <= 3; x)"]), "{}");
}

#[test]
fn a_numeric_answer_is_marked_as_approximate() {
    let (text, note) = run(&["Løs(cos(x) = x)"]);
    assert_eq!(text, "x ≈ 0.7390851332");
    // Funnet ved søk, som kan overse røtter (E20a).
    assert_eq!(note.as_deref(), Some("cas.searchedSolutions"));
    let (text, note) = run(&["NLøs(x^5 - x - 1 = 0)"]);
    assert_eq!(text, "x ≈ 1.167303978");
    assert_eq!(note.as_deref(), Some("solve.approximate"));
    // Et søk innenfor grenser: bare røttene i intervallet.
    assert_eq!(answer(&["Løs(tan(x) = x, 0 < x < 10)"]), "x ≈ 4.493409458 ∨ x ≈ 7.725251837");
}

#[test]
fn a_search_that_finds_nothing_is_not_an_empty_set() {
    for input in ["Løs(e^x = x)", "NLøs(e^x = x)", "Løs(e^x = 2x, 0 <= x <= 5; x)"] {
        let (text, note) = run(&[input]);
        assert!(text.starts_with("ERR cas.noSolution"), "{input}: {text}");
        assert_eq!(note, None, "{input}");
        assert_ne!(text, "{}", "{input}");
    }
    // Trappefunksjoner har hele stykker med løsninger som et søk ikke ser.
    assert_eq!(answer(&["Løs(floor(x) = 2)"]), "ERR cas.cannotSolve");
    // Eksakt svar finnes ikke og søket gir ingenting: feilen er den samme for begge navnene.
    assert_eq!(answer(&["NLøs(x^2 + e^x = -1)"]), answer(&["Løs(x^2 + e^x = -1)"]));
}

#[test]
fn a_root_next_to_a_pole_is_not_written_as_the_pole() {
    let text = answer(&["Løs(ln(x - 1) + 27 + x = 0, 0 <= x <= 3; x)"]);
    assert_eq!(text, "x ≈ 1.0000000000006914");
    // Ligger roten utenfor intervallet, er svaret en feil og ikke polen.
    let text = answer(&["Løs(ln(x - 1) + 27 + x = 0, 0 <= x <= 1; x)"]);
    assert!(text.starts_with("ERR cas.noSolution"), "{text}");
}

/// En feilmelding skal ikke be eleven prøve `NLøs`: det er samme kommando som `Løs`.
#[test]
fn no_message_sends_the_student_to_nsolve() {
    for language in ["nb", "nn", "en"] {
        let path =
            format!("{}/../../ui/src/i18n/errors/{language}.json", env!("CARGO_MANIFEST_DIR"));
        let messages: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
        for (code, text) in messages.as_object().unwrap() {
            let text = text.as_str().unwrap();
            // `NLøsODE` er en annen kommando.
            let stripped = text.replace("NLøsODE", "").replace("NSolveODE", "");
            assert!(
                !stripped.contains("NLøs") && !stripped.contains("NSolve"),
                "{language} {code}: {text}"
            );
        }
    }
}

/// E54: `NLøs` på en funksjon med definisjonsmengde ga også roten utenfor mengden.
#[test]
fn both_names_keep_to_the_domain_of_the_function() {
    for name in ["NLøs", "Løs", "Solve", "NSolve"] {
        let call = format!("{name}(T(x) = 20)");
        assert_eq!(answer(&["T(x) := 0.5x^2 - 4x + 25, x >= 5", &call]), "x ≈ 6.449489743");
    }
    // Rediger funksjonen: uten mengden kommer den andre roten med igjen.
    let mut s = crate::common::ten_digits();
    eval(&mut s, 1, "T(x) := 0.5x^2 - 4x + 25, x >= 5", CasMode::Exact);
    assert_eq!(eval(&mut s, 2, "NLøs(T(x) = 20)", CasMode::Exact).0, "x ≈ 6.449489743");
    eval(&mut s, 1, "T(x) := 0.5x^2 - 4x + 25", CasMode::Exact);
    let both = eval(&mut s, 2, "NLøs(T(x) = 20)", CasMode::Exact).0;
    assert!(both.contains("1.550510257") && both.contains("6.449489743"), "{both}");
    // Slett funksjonen: raden som bruker den er ikke lenger en funksjon.
    assert!(s.cas_delete(1));
    assert!(eval(&mut s, 2, "NLøs(T(x) = 20)", CasMode::Exact).0.starts_with("ERR"));
}

/// Desimalsvar av en løsning fås med `Numerisk` (Ctrl+Enter) på en `Løs`-rad, eller på svaret
/// til `Løs`-knappen. En bar likning i numerisk modus løses ikke.
#[test]
fn numeric_gives_the_solutions_as_decimals() {
    let mut s = crate::common::ten_digits();
    let decimals = "x ≈ -1.414213562 ∨ x ≈ 1.414213562";
    assert_eq!(eval(&mut s, 1, "Løs(x^2 = 2)", CasMode::Numeric).0, decimals);
    eval(&mut s, 2, "x^2 = 2", CasMode::Solve);
    assert_eq!(eval(&mut s, 3, "$2", CasMode::Numeric).0, decimals);
    assert!(!eval(&mut s, 4, "x^2 = 2", CasMode::Numeric).0.contains("1.414"));
}

#[test]
fn the_domain_belongs_to_solve_with_a_parameter_and_to_derived_functions() {
    let f = "f(x) := x^2 + 2x, x >= -1";
    // N1: bare grenen i definisjonsmengden.
    assert_eq!(answer(&[f, "Løs(f(x) = y; x)"]), "{x = sqrt(4*y + 4)/2 - 1 når y ≥ -1}");
    assert_eq!(answer(&[f, "Løs(f(x) = 3; x)"]), "x = 1");
    let g = "g(x) := x^3 + 3x^2, -1 <= x <= 4";
    assert_eq!(answer(&[g, "Løs(g'(x) > 0; x)"]), "0 < x <= 4");
    assert_eq!(answer(&[g, "Løs(g'(x) = 0; x)"]), "x = 0");
    // Utenfor mengden er den deriverte ikke definert, som funksjonen selv.
    assert_eq!(answer(&[g, "g'(5)"]), "ERR cas.undefinedAt");
    assert_eq!(answer(&[g, "g'(2)"]), "24");
    // Uten mengde er alt som før.
    assert_eq!(answer(&["h(x) := x^3 + 3x^2", "Løs(h'(x) > 0; x)"]), "x < -2 ∨ x > 0");
    // Redigert og slettet etterpå.
    let mut s = crate::common::ten_digits();
    eval(&mut s, 1, f, CasMode::Exact);
    let one = "{x = sqrt(4*y + 4)/2 - 1 når y ≥ -1}";
    assert_eq!(eval(&mut s, 2, "Løs(f(x) = y; x)", CasMode::Exact).0, one);
    eval(&mut s, 1, "f(x) := x^2 + 2x", CasMode::Exact);
    let both = eval(&mut s, 2, "Løs(f(x) = y; x)", CasMode::Exact).0;
    assert!(
        both.contains("-sqrt(4*y + 4)/2 - 1") && both.contains("sqrt(4*y + 4)/2 - 1"),
        "{both}"
    );
    assert!(s.cas_delete(1));
}

#[test]
fn derivative_of_a_call_is_taken_with_respect_to_its_argument() {
    // N2: variabelen er den funksjonen kalles med.
    assert_eq!(answer(&["g(s) := 5x^2 + s^3 - 2s", "Deriver(g(s))"]), "3*s^2 - 2");
    assert_eq!(answer(&["g(s) := 5x^2 + s^3 - 2s", "Deriver(g(s); x)"]), "10*x");
    assert_eq!(answer(&["k(x) := 7c", "Deriver(k(x))"]), "0");
    assert_eq!(answer(&["h(t) := a t^2 + b", "Deriver(h(t))"]), "2*t*a");
    // Uendret: funksjonen kalt med et tall, en funksjon med én bokstav og navnet alene.
    assert_eq!(answer(&["f(x) := x^3", "Deriver(f(x))"]), "3*x^2");
    assert_eq!(answer(&["f(x) := x^3", "Deriver(f)"]), "3*x^2");
    // Redigert: `k` avhenger nå av x.
    let mut s = crate::common::ten_digits();
    eval(&mut s, 1, "k(x) := 7c", CasMode::Exact);
    assert_eq!(eval(&mut s, 2, "Deriver(k(x))", CasMode::Exact).0, "0");
    eval(&mut s, 1, "k(x) := 7x", CasMode::Exact);
    assert_eq!(eval(&mut s, 2, "Deriver(k(x))", CasMode::Exact).0, "7");
    assert!(s.cas_delete(1));
}

#[test]
fn inequalities_after_each_other_are_one_system() {
    // N5: som med mengdeklammer.
    for (comma, braces, want) in [
        ("Løs(6/x <= 2, x > 0; x)", "Løs({6/x <= 2, x > 0}; x)", "x >= 3"),
        ("Løs(x + 1 > 0, x - 3 > 0; x)", "Løs({x + 1 > 0, x - 3 > 0}; x)", "x > 3"),
    ] {
        assert_eq!(answer(&[comma]), want, "{comma}");
        assert_eq!(answer(&[braces]), want, "{braces}");
    }
    assert_eq!(answer(&["Løs(x^2 > 4, x > 0; x)"]), "x > 2");
    // Fortegnsantakelser på en likning er uendret.
    assert_eq!(answer(&["Løs(x^2 = 4, x > 0; x)"]), "x = 2");
}

/// Tegnet på første resultatlinje (`gives`, `approx` …) til raden `row` etter at radene er kjørt.
fn sign(session: &mut Session, row: usize, text: &str, mode: CasMode) -> String {
    let CasResult::Ok { row } = session.cas_eval(row, text, mode) else { panic!("{text}") };
    to_value(row).unwrap()["result"][0]["sign"].as_str().unwrap_or("").to_owned()
}

/// F2: et vist desimalsvar som er avrundet, har alltid `≈`, også når raden under arver det
/// eksakte svaret.
#[test]
fn a_rounded_solution_is_marked_approximate() {
    for name in ["Løs", "NLøs"] {
        let mut s = crate::common::ten_digits();
        eval(&mut s, 1, "T(x) := 0.5x^2 - 4x + 25, x >= 5", CasMode::Exact);
        let call = format!("{name}(T(x) = 20)");
        assert_eq!(eval(&mut s, 2, &call, CasMode::Exact).0, "x ≈ 6.449489743");
        // D374: `≈` står i svaret, bak pilen.
        assert_eq!(sign(&mut s, 2, &call, CasMode::Exact), "gives", "{call}");
    }
    let mut s = crate::common::ten_digits();
    assert_eq!(
        eval(&mut s, 1, "Løs(x^2 = 2.5)", CasMode::Exact).0,
        "x ≈ -1.58113883 ∨ x ≈ 1.58113883"
    );
    // Desimaltall som er eksakte, står uten `≈`.
    assert_eq!(eval(&mut s, 2, "Løs(x^2 = 0.25)", CasMode::Exact).0, "x = -0.5 ∨ x = 0.5");
    assert_eq!(sign(&mut s, 2, "Løs(x^2 = 0.25)", CasMode::Exact), "gives");
    // `Numerisk` på en `Løs`-rad.
    assert_eq!(
        eval(&mut s, 3, "Løs(x^2 = 2)", CasMode::Numeric).0,
        "x ≈ -1.414213562 ∨ x ≈ 1.414213562"
    );
    assert_eq!(sign(&mut s, 4, "Løs(x^2 = 2)", CasMode::Exact), "gives");
    // Redigert: uten desimaltall i definisjonen er svaret eksakt og uten `≈`.
    let mut s = crate::common::ten_digits();
    eval(&mut s, 1, "T(x) := 0.5x^2 - 4x + 25, x >= 5", CasMode::Exact);
    eval(&mut s, 2, "Løs(T(x) = 20)", CasMode::Exact);
    eval(&mut s, 1, "T(x) := x^2/2 - 4x + 25, x >= 5", CasMode::Exact);
    let (text, _) = eval(&mut s, 2, "Løs(T(x) = 20)", CasMode::Exact);
    assert!(text.contains("sqrt"), "{text}");
    assert_eq!(sign(&mut s, 2, "Løs(T(x) = 20)", CasMode::Exact), "gives");
}

/// F3: antakelser om de andre bokstavene gjør ikke at definisjonsmengden faller bort.
#[test]
fn an_assumption_keeps_the_domain_of_the_function() {
    let f = "f(x) := x^2 + 2x, x >= -1";
    assert_eq!(answer(&[f, "Løs(f(x) = y, y > 0; x)"]), "x = sqrt(4*y + 4)/2 - 1");
    assert_eq!(answer(&[f, "NLøs(f(x) = y, y > 0; x)"]), "x = sqrt(4*y + 4)/2 - 1");
    // Antakelsen om y avgjør grensen mot definisjonsmengden (`y/2 >= 0`).
    assert_eq!(answer(&["f(x) := 2x, x >= 0", "Løs(f(x) = y, y > 0; x)"]), "x = y/2");
    assert_eq!(answer(&["f(x) := 2x, x >= 0", "Løs(f(x) = y, y < 0; x)"]), "{}");
    // Navnet i antakelsen må finnes i likningen.
    assert_eq!(answer(&[f, "Løs(f(x) = y, z > 0; x)"]), "ERR cas.assumptionOtherName");
    // Redigert og slettet: uten mengden kommer begge grenene, og uten funksjonen er det en feil.
    let mut s = crate::common::ten_digits();
    eval(&mut s, 1, f, CasMode::Exact);
    eval(&mut s, 2, "Løs(f(x) = y, y > 0; x)", CasMode::Exact);
    eval(&mut s, 1, "f(x) := x^2 + 2x", CasMode::Exact);
    let both = eval(&mut s, 2, "Løs(f(x) = y, y > 0; x)", CasMode::Exact).0;
    assert!(both.contains('∨'), "{both}");
    assert!(s.cas_delete(1));
    assert!(eval(&mut s, 2, "Løs(f(x) = y, y > 0; x)", CasMode::Exact).0.starts_with("ERR"));
    // Desimaltall og en grense som avhenger av y: grensen er et vilkår på y.
    assert_eq!(
        answer(&["T(x) := 0.5x^2 - 4x + 25, x >= 5", "Løs(T(x) = y; x)"]),
        "{x = 0.5*sqrt(8*y - 136) + 4 når y ≥ 17.5}"
    );
}

/// F5: `Løs`-rad i numerisk modus er `Numerisk(Løs(…))`, og merknadene ser gjennom `Numerisk`.
#[test]
fn numeric_keeps_the_notes_of_solve() {
    let mut s = crate::common::ten_digits();
    let (text, note) = eval(&mut s, 1, "Løs(cos(x) = x)", CasMode::Numeric);
    assert_eq!(text, "x ≈ 0.7390851332");
    assert_eq!(note.as_deref(), Some("cas.searchedSolutions"));
    assert_eq!(sign(&mut s, 1, "Løs(cos(x) = x)", CasMode::Numeric), "gives");
    let (text, note) = eval(&mut s, 2, "Løs(x^2 = -1)", CasMode::Numeric);
    assert_eq!(text, "{}");
    assert_eq!(note.as_deref(), Some("solve.noRealComplex"));
    // Skrevet som kommando gir det samme.
    assert_eq!(
        run(&["Numerisk(Løs(x^2 = -1))"]),
        ("{}".into(), Some("solve.noRealComplex".into()))
    );
    assert_eq!(run(&["Numerisk(Løs(cos(x) = x))"]).1.as_deref(), Some("cas.searchedSolutions"));
    // Rediger raden til en annen likning: merknaden følger den nye likningen.
    let (text, note) = eval(&mut s, 2, "Løs(x^2 = 2)", CasMode::Numeric);
    assert_eq!(text, "x ≈ -1.414213562 ∨ x ≈ 1.414213562");
    assert_eq!(note, None);
    assert!(s.cas_delete(2));
}
