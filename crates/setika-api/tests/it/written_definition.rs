//! D345: en definisjon vises og regner videre med uttrykket slik det er skrevet (H1), og ingen
//! rad får en merknad om krav forenklingen tok bort (B1). En verdi der uttrykket ikke er definert,
//! gir «Ikke definert for x = …».

use serde_json::{Value, to_value};
use setika_api::{CasMode, CasResult};

/// Radene i én økt; merknaden (koden og teksten) og svaret eller feilkoden på hver rad.
fn rows(texts: &[&str]) -> Vec<(Option<String>, String)> {
    rows_in(setika_doc::AngleUnit::Radians, texts)
}

fn rows_in(unit: setika_doc::AngleUnit, texts: &[&str]) -> Vec<(Option<String>, String)> {
    let mut session = crate::common::ten_digits();
    let mut settings = session.settings();
    settings.angle_unit = unit;
    session.set_settings(settings);
    for (i, text) in texts.iter().enumerate() {
        let CasResult::Ok { .. } = session.cas_eval(i + 1, text, CasMode::Exact) else {
            panic!("{text}: kunne ikke leses")
        };
    }
    to_value(session.cas_rows())
        .unwrap()
        .as_array()
        .unwrap()
        .iter()
        .map(|r: &Value| {
            let note = r["note"]["code"]
                .as_str()
                .map(|code| format!("{code}: {}", r["note"]["message"].as_str().unwrap_or("")));
            let answer = match r["error"]["code"].as_str() {
                Some(code) => format!("ERR {code}"),
                None => r["output"]["text"].as_str().unwrap_or("").to_owned(),
            };
            (note, answer)
        })
        .collect()
}

#[test]
fn a_simplification_that_removes_a_requirement_has_no_note() {
    let got = rows(&[
        "Forenkle(sqrt(x)^2)",
        "e^(ln(x))",
        "Faktoriser((x^2 - 1)/(x - 1))",
        "Utvid((x^2 - 1)/(x - 1))",
        "x/x",
        "f(x) := (x+1)/(x^2-1)",
        "Forenkle(f(x))",
    ]);
    for (note, answer) in &got {
        assert_eq!(note, &None, "{answer}");
    }
}

#[test]
fn a_definition_is_shown_as_written_and_keeps_its_requirement() {
    let got = rows(&["h(x) := x/x", "h(0)", "h(2)", "5/0"]);
    assert_eq!(got[0].1, "h(x) = x/x", "{got:?}");
    assert_eq!(got[1].1, "ERR cas.undefinedAt", "{got:?}");
    assert_eq!(got[2].1, "1", "{got:?}");
    assert_eq!(got[3].1, "ERR cas.undefined", "{got:?}");
    let got = rows(&["f(x) := (x+1)/(x^2-1)", "m(x) := f(x) + 1", "m(-1)", "g(x) := (-3)/4*x"]);
    assert_eq!(got[0].1, "f(x) = (x + 1)/(x^2 - 1)", "{got:?}");
    assert_eq!(got[2].1, "ERR cas.undefinedAt", "{got:?}");
    assert_eq!(got[3].1, "g(x) = -3/4*x", "{got:?}");
}

/// #285: en kommando i definisjonen skjuler ikke kravet resten av den stiller. Kommandoen regnes ut,
/// og resten står som skrevet.
#[test]
fn a_command_beside_a_fraction_does_not_hide_the_requirement() {
    for (written, shown, at_two) in [
        ("g(x) := x^2/x + Deriver(x^2)", "g(x) = x^2/x + 2*x", "6"),
        ("g(x) := Deriver(x^2) - x^2/x", "g(x) = 2*x - x^2/x", "2"),
        ("g(x) := x^2/x + Integral(2t; t, 0, 1)", "g(x) = x^2/x + 1", "3"),
        ("g(x) := x^2/x*Deriver(x^2)", "g(x) = x^2/x*(2*x)", "8"),
    ] {
        let got =
            rows(&[written, "g(0)", "g(2)", "h(x) := g(x) + 1", "h(0)", "k(x) := $1", "k(0)"]);
        assert_eq!(got[0], (None, shown.to_owned()), "{got:?}");
        assert_eq!(got[2].1, at_two, "{got:?}");
        for row in [1, 4, 6] {
            assert_eq!(got[row].1, "ERR cas.undefinedAt", "rad {}: {got:?}", row + 1);
        }
    }
    // Uten tapt krav er svaret som før, også for en derivert av en brøk.
    let got = rows(&["g(x) := x^2 + Deriver(x^2)", "h(x) := Deriver(x^3)", "x^2/x + Deriver(x^2)"]);
    let answers: Vec<&str> = got.iter().map(|(_, a)| a.as_str()).collect();
    assert_eq!(answers, ["g(x) = x^2 + 2*x", "h(x) = 3*x^2", "f(x) = 3*x"]);
}

/// D345 (Q1a): en likning står som skrevet når forkortingen tar bort et krav, også uten navn, og
/// `$1` er det raden viser.
#[test]
fn an_equation_is_not_cancelled_when_a_requirement_goes() {
    for (written, shown, solved) in [
        ("(x^2-4)/(x-2) = 4", "(x^2 - 4)/(x - 2) = 4", "{}"),
        ("x^2/x = 0", "x^2/x = 0", "{}"),
        ("(x^3-x)/x = 0", "(x^3 - x)/x = 0", "x = -1 ∨ x = 1"),
        ("(x^2-4)/(x-2) < 5", "(x^2 - 4)/(x - 2) < 5", "x < 2 ∨ 2 < x < 3"),
        // Kravet i den ene grenen er ikke kravet den andre mister.
        ("x^2/x = 0 eller 1/x = 1", "ul1: x^2/x = 0 ∨ 1/x = 1", "x = 1"),
        // En kommando i likningen skjuler ikke kravet resten av den mister.
        ("x^2/x = Deriver(x^2)", "x^2/x = 2*x", "{}"),
        ("x^3/x + Deriver(x) = 1", "x^3/x + 1 = 1", "{}"),
        ("(x^2-4)/(x-2) = 4 og x > 0", "ul1: (x^2 - 4)/(x - 2) = 4 ∧ x > 0", "{}"),
    ] {
        let direct = format!("Løs({written})");
        let got = rows(&[written, "$1", "Løs($1)", &direct]);
        assert_eq!(got[0].1, shown, "{got:?}");
        assert_eq!(got[1].1, shown.trim_start_matches("ul1: "), "{got:?}");
        assert_eq!(got[2].1, got[3].1, "{got:?}");
        assert_eq!(got[2].1, solved, "{got:?}");
    }
    // Uten tapt krav er likningen som før, og et uttrykk uten navn forkortes (Q1b).
    let got = rows(&["2x + 4 = x + 1", "(2x+4)/2 = 3", "(x^2-1)/(x-1)", "$3 = 2", "Løs($4)"]);
    let answers: Vec<&str> = got.iter().map(|(_, a)| a.as_str()).collect();
    assert_eq!(answers, ["2*x + 4 = x + 1", "x + 2 = 3", "x + 1", "x + 1 = 2", "x = 1"]);
}

/// Med desimalsvar har en slik likning ingen desimalform: den er regnet ut på nytt, uten kravet.
#[test]
fn the_decimal_form_does_not_lose_a_requirement() {
    let mut s = crate::common::ten_digits();
    let mut settings = s.settings();
    settings.answer_form = setika_doc::AnswerForm::Decimal;
    s.set_settings(settings);
    for (at, (text, shown)) in [
        ("x^2/x = sqrt(2)*x", "x^2/x = sqrt(2)*x"),
        ("Løs($1)", "{}"),
        ("u := x^2/x = sqrt(2)*x", "u: x^2/x = sqrt(2)*x"),
        ("a*x = 1/4", "a*x = 0.25"),
    ]
    .into_iter()
    .enumerate()
    {
        s.cas_eval(at + 1, text, CasMode::Exact);
        assert_eq!(s.cas_rows().remove(at).output.unwrap().text, shown, "{text}");
    }
}

/// R4: en brøk i en definisjon forkortes ikke, heller ikke når ingen krav forsvinner. Kjente
/// verdier settes inn og ledd samles som før; en brøk forenklingen lar stå, står som før.
#[test]
fn a_fraction_in_a_definition_is_not_cancelled() {
    let got = rows(&[
        "f(x) := (x^2+1)/(x^2+1)",
        "g(x) := (2x+4)/2",
        "a := 3",
        "p(x) := (a x + 3)/3",
        "k(x) := 6/(2x)",
        "S(t) := 2500000/(1 + 2500 e^(-0.08 t))",
        "g(5)",
    ]);
    assert_eq!(got[0].1, "f(x) = (x^2 + 1)/(x^2 + 1)", "{got:?}");
    assert_eq!(got[1].1, "g(x) = (2*x + 4)/2", "{got:?}");
    assert_eq!(got[3].1, "p(x) = (3*x + 3)/3", "{got:?}");
    assert_eq!(got[4].1, "k(x) = 6/(2*x)", "{got:?}");
    assert_eq!(got[5].1, "S(t) = 2500000/(1 + 2500*e^(-0.08*t))", "{got:?}");
    assert_eq!(got[6].1, "7", "{got:?}");
}

/// «Ikke definert for x = -1», uten forklaring, også utenfor en oppgitt definisjonsmengde.
#[test]
fn an_undefined_value_says_where() {
    let mut s = crate::common::ten_digits();
    for (i, text) in
        ["f(x) := (x+1)/(x^2-1)", "f(-1)", "g(t) := t^2, t >= 0", "g(-4)", "5/0"].iter().enumerate()
    {
        let _ = s.cas_eval(i + 1, text, CasMode::Exact);
    }
    let message = |row: usize| s.cas_rows()[row - 1].error.as_ref().map(|e| e.message.clone());
    assert_eq!(message(2).as_deref(), Some("Ikke definert for x = \u{2212}1."));
    assert_eq!(message(4).as_deref(), Some("Ikke definert for t = \u{2212}4."));
    assert_eq!(message(5).as_deref(), Some("Ikke definert."));
}

/// Definisjonen som regnes videre med, er motorens form (radianer), ikke gradformen som vises:
/// `sin(x)` blir ikke `sin(180 x/π)` i noen av vinkelmodusene.
#[test]
fn a_definition_kept_as_written_keeps_its_angles() {
    use setika_doc::AngleUnit;
    for (unit, at) in [(AngleUnit::Radians, "π/2"), (AngleUnit::Degrees, "90")] {
        let got = rows_in(
            unit,
            &[
                "f(x) := sin(x) + x/x",
                &format!("f({at})"),
                "g(x) := f(x) + x/x",
                &format!("g({at})"),
                "f(0)",
            ],
        );
        // Visningen er gradformen i gradmodus (K2).
        assert_eq!(got[0].1, "f(x) = sin(x) + x/x", "{unit:?}: {got:?}");
        assert_eq!(got[1].1, "2", "{unit:?}: {got:?}");
        assert_eq!(got[3].1, "3", "{unit:?}: {got:?}");
        assert_eq!(got[4].1, "ERR cas.undefinedAt", "{unit:?}: {got:?}");
    }
}

/// K2: `atan` i gradmodus vises som skrevet, uten motorens faktor `180/π`, og regner i grader.
#[test]
fn an_inverse_function_in_degrees_is_shown_as_written() {
    let got = rows_in(setika_doc::AngleUnit::Degrees, &["f(x) := atan(x) + x/x", "f(1)"]);
    assert_eq!(got[0].1, "f(x) = atan(x) + x/x", "{got:?}");
    assert_eq!(got[1].1, "46", "{got:?}");
}

/// K1: en kjent verdi i et krav settes inn før kravet sjekkes, så visningen og regningen er
/// enige: `f(x) := (x - a)/(x - a)` med `a := 2` er ikke definert i 2. Også med en glider.
#[test]
fn a_known_value_in_a_requirement_is_inserted_first() {
    let got =
        rows(&["a := 2", "f(x) := (x-a)/(x-a)", "f(2)", "g(x) := (x^2-a^2)/(x-a)", "g(a)", "g(3)"]);
    assert_eq!(got[1].1, "f(x) = (x - 2)/(x - 2)", "{got:?}");
    assert_eq!(got[2].1, "ERR cas.undefinedAt", "{got:?}");
    assert_eq!(got[4].1, "ERR cas.undefinedAt", "{got:?}");
    assert_eq!(got[5].1, "5", "{got:?}");
    let got = rows(&["a = 2", "g(x) := (x^2-a^2)/(x-a)", "g(a)"]);
    assert_eq!(got[2].1, "ERR cas.undefinedAt", "{got:?}");
}

/// B2: betingelser som er en del av svaret, blir; forkortingen gir ingen falsk løsning.
#[test]
fn conditions_in_the_answer_stay() {
    let got = rows(&["Løs((x^2-1)/(x+1)=0; x)", "Løs(a*x=b; x)", "q(x) := 2x+3x"]);
    assert_eq!(got[0].1, "x = 1", "{got:?}");
    assert!(got[1].1.contains("når a ≠ 0"), "{got:?}");
    // Leddene slås ikke sammen: definisjonen står slik den er skrevet (#71, D345).
    assert_eq!(got[2].1, "q(x) = 2*x + 3*x", "{got:?}");
}

/// D345: hullet i grafen er en åpen ring i funksjonens farge i tegnelista (som både grafikkfeltet
/// og PDF-figuren tegner); polen har ingen ring og ingen asymptote.
#[test]
fn the_graph_has_an_open_ring_in_the_hole() {
    use setika_api::DrawItem;
    let mut s = crate::common::ten_digits();
    s.cas_eval(1, "f(x) := (x+1)/(x^2-1)", CasMode::Exact);
    let vp = setika_api::Viewport {
        xmin: -4.0,
        xmax: 4.0,
        ymin: -4.0,
        ymax: 4.0,
        width_px: 800.0,
        height_px: 800.0,
    };
    let items = s.draw_list("graphics", &vp).items;
    let color = items.iter().find_map(|i| match i {
        DrawItem::Polyline { style, object: Some(_), .. } => Some(style.color.clone()),
        _ => None,
    });
    let rings: Vec<_> = items
        .iter()
        .filter_map(|i| match i {
            DrawItem::Marker { pos, shape: setika_geo::PointStyle::Ring, style, .. } => {
                Some((*pos, style.color.clone()))
            }
            _ => None,
        })
        .collect();
    assert_eq!(rings.len(), 1, "{rings:?}");
    let ([x, y], ring_color) = &rings[0];
    assert!((x + 1.0).abs() < 1e-9 && (y + 0.5).abs() < 1e-9, "{rings:?}");
    assert_eq!(Some(ring_color.clone()), color);
}

/// #71 (D345): en funksjonsdefinisjon skrevet som et rent uttrykk står slik eleven skrev den, med
/// alle sifrene og uten at leddene slås sammen, også med dokumentets tre desimaler. En kommando
/// (`Deriver`, `RegLin`) og `$n` gir svaret som før.
#[test]
fn a_plain_definition_keeps_the_numbers_and_terms_as_written() {
    let mut s = setika_api::Session::new();
    let texts = [
        "q(x) := 1.2345x + 2",
        "q(10)",
        "w(x) := 2/(x + 1) + 1",
        "r(x) := 3(x + 5)/(x - 1)",
        "h(x) := Deriver(x^3 + x^3)",
        "k(x) := $1",
        "f(x) := RegLin({(1, 1.11111), (2, 2.2), (3, 3.4)})",
    ];
    for (i, text) in texts.iter().enumerate() {
        s.cas_eval(i + 1, text, CasMode::Exact);
    }
    let out: Vec<String> = s
        .cas_rows()
        .iter()
        .map(|r| r.output.as_ref().map(|o| o.text.clone()).unwrap_or_default())
        .collect();
    assert_eq!(out[0], "q(x) = 1.2345*x + 2", "{out:?}");
    assert_eq!(out[1], "14.345", "{out:?}");
    assert_eq!(out[2], "w(x) = 2/(x + 1) + 1", "{out:?}");
    assert_eq!(out[3], "r(x) = 3*(x + 5)/(x - 1)", "{out:?}");
    assert_eq!(out[4], "h(x) = 6*x^2", "{out:?}");
    // `$1` står for rad 1 slik den er, uten avrunding (#71, eierens valg 2026-12-23).
    assert_eq!(out[5], "k(x) = 1.2345*x + 2", "{out:?}");
    assert!(!out[6].contains("1.11111"), "{out:?}");
}

/// #71 (eierens valg 2026-12-23): en definisjon som bruker et navn definert som et tall over, eller
/// `$n` for et tall, viser tallet slik det er skrevet, uten avrunding. Er tallet selv regnet ut og
/// avrundet, står definisjonen avrundet med ≈ som før. En vist glider vises på samme måte (D15).
#[test]
fn a_definition_with_a_number_from_above_shows_the_number_as_written() {
    let out = |s: &setika_api::Session, n: usize| {
        let row = &s.cas_rows()[n - 1];
        let sign = row.result.first().map(|l| l.sign);
        (row.output.as_ref().map(|o| o.text.clone()).unwrap_or_default(), sign)
    };
    let gives = Some(setika_api::ResultSign::Gives);
    let mut s = setika_api::Session::new();
    for (i, text) in
        ["a := 1.23456", "m(x) := a x + 1", "1.23456", "k(x) := $3*x", "b := 1/3", "n(x) := b x"]
            .iter()
            .enumerate()
    {
        s.cas_eval(i + 1, text, CasMode::Exact);
    }
    assert_eq!(out(&s, 2), ("m(x) = 1.23456*x + 1".to_owned(), gives));
    assert_eq!(out(&s, 4), ("k(x) = 1.23456*x".to_owned(), gives));
    assert_eq!(out(&s, 6), ("n(x) = 1/3*x".to_owned(), gives));
    // Tallet redigeres.
    s.cas_eval(1, "a := -0.98765", CasMode::Exact);
    assert_eq!(out(&s, 2).0, "m(x) = -0.98765*x + 1");
    // Et tall regnet ut og avrundet: som før, avrundet og med ≈.
    s.cas_eval(1, "a := 10/3*1.0", CasMode::Exact);
    let (text, sign) = out(&s, 2);
    assert_eq!(text, "m(x) = 3.333*x + 1");
    assert_eq!(sign, Some(setika_api::ResultSign::Approx));
    // Navnet slettes: definisjonen står med navnet.
    s.cas_delete(1);
    assert_eq!(out(&s, 1).0, "m(x) = a*x + 1");
}

/// Navnet en kommando binder selv (`t` i `Deriver(t; t)`), er ikke tallet fra raden over, og en
/// parameter er heller ikke det. Kravet `x ≠ 0` står når verdiene settes inn.
#[test]
fn a_name_bound_by_a_command_is_not_the_number_above() {
    let got = rows(&[
        "t := 3",
        "g(x) := x^2/x + Deriver(t; t)",
        "g(2)",
        "h(x) := x^2/x + Integral(t; t, 0, 1)",
        "h(0)",
        "q(x) := x^2/x + Sum(t*x; t, 1, 2) + t",
        "q(2)",
        "q(0)",
        "p(t) := t^2/t + Deriver(x^2; x)*0 + 1",
        "p(5)",
    ]);
    assert_eq!(got[1].1, "g(x) = x^2/x + 1");
    assert_eq!(got[2].1, "3");
    assert_eq!(got[4].1, "ERR cas.undefinedAt");
    assert_eq!(got[6].1, "11");
    assert_eq!(got[7].1, "ERR cas.undefinedAt");
    assert_eq!(got[9].1, "6");
}

/// D345 (eierens valg 2027-01-02): i en definert funksjon og i det som løses, gjelder kravene i
/// uttrykket også når en kommando har skrevet det om. Svaret er det samme som uten kommandoen.
#[test]
fn a_rewriting_command_keeps_the_requirement_in_functions_and_equations() {
    for command in ["Forenkle", "Faktoriser", "Utvid", "Delbrøk", "Numerisk"] {
        let asked = |e: &str| {
            let g = format!("g(x) := {e}");
            let b = format!("b := {e}");
            let solve = format!("Løs({e} = 4)");
            let inequality = format!("Løs({e} > 4)");
            let roots = format!("Nullpunkt({e} - 4)");
            let crossing = format!("Skjæring({e}, 4)");
            let line = format!("Skjæring(y = {e}, y = 4)");
            let others = ["g(2)", "g(3)", "Løs(g(x) = 4)", "h(x) := g(x) + 1", "h(2)"];
            let more = ["Skjæring(g, 4)", "Løs(b = 4)", "Tangent(2, g)", "Grense(g(x); x, 2)"];
            let written = [&g, &b, &solve, &inequality, &roots, &crossing, &line];
            let texts: Vec<&str> =
                written.into_iter().map(String::as_str).chain(others).chain(more).collect();
            let found = rows_in(setika_doc::AngleUnit::Radians, &texts);
            // Definisjonene selv vises slik de er skrevet.
            texts
                .iter()
                .zip(found)
                .filter(|(t, _)| !t.contains(":="))
                .map(|(t, (_, answer))| (t.replace(e, "…"), answer))
                .collect::<Vec<_>>()
        };
        let bare = "(x^2 - 4)/(x - 2)";
        let want = asked(bare);
        assert_eq!(want[0], ("Løs(… = 4)".to_owned(), "{}".to_owned()));
        assert_eq!(asked(&format!("{command}({bare})")), want, "{command}");
    }
}

/// Ren algebra mister ikke noe: svaret er det forenklede uttrykket, også når det settes inn i
/// eller hentes inn i en annen rad.
#[test]
fn a_rewritten_expression_alone_is_plain_algebra() {
    let got = rows(&[
        "Forenkle((x^2 - 4)/(x - 2))",
        "Bytt(Forenkle((x^2 - 4)/(x - 2)); x, 2)",
        "Løs($1 = 4)",
        "h(x) := $1",
        "h(2)",
        "Skjæring(h, 4)",
        "Skjæring($1, 4)",
    ]);
    let answers: Vec<&str> = got.iter().map(|(_, a)| a.as_str()).collect();
    assert_eq!(answers, ["x + 2", "4", "x = 2", "h(x) = x + 2", "4", "A = (2, 4)", "B = (2, 4)"]);
    // Uten kommando viser raden det samme svaret, og `$1` er det.
    let got = rows(&["sqrt(x)^2", "h(x) := $1", "h(-1)", "Skjæring(h, -1)"]);
    let answers: Vec<&str> = got.iter().map(|(_, a)| a.as_str()).collect();
    assert_eq!(answers, ["x", "h(x) = x", "-1", "A = (-1, -1)"]);
}

/// Kravet følger også en kommando som står rett i en figurkommando.
#[test]
fn a_derivative_in_a_figure_command_keeps_its_requirement() {
    let got = rows(&[
        "f(x) := ln(x)",
        "Skjæring(Deriver(ln(x)), -1)",
        "Skjæring(Deriver(f), -1)",
        "Skjæring(f'(x), -1)",
        "Skjæring(Deriver(f), 1)",
    ]);
    let none = &got[1].1;
    assert!(none.starts_with("ERR"), "{none}");
    assert_eq!((&got[2].1, &got[3].1), (none, none));
    assert_eq!(got[4].1, "A = (1, 1)");
}

/// Kravet gjelder biten kommandoen står i, i svaret og i figuren.
#[test]
fn a_rewriting_command_keeps_the_requirement_in_each_piece() {
    for f in [
        "f(x) := Hvis(x > -3, Forenkle(x^2/x), 1)",
        "f(x) := Forenkle(Hvis(x > -3, x^2/x, 1))",
        "f(x) := Forenkle(x^2/x), x > -3; 1, x <= -3",
    ] {
        let got = rows(&[f, "f(0)", "Løs(f(x) = 0)", "Skjæring(f, 0)", "g(x) := f(x) + 1", "g(0)"]);
        assert!(got[1].1.starts_with("ERR"), "{f}: {:?}", got[1]);
        assert_eq!(got[2].1, "{}", "{f}");
        assert!(got[3].1.starts_with("ERR"), "{f}: {:?}", got[3]);
        assert!(got[5].1.starts_with("ERR"), "{f}: {:?}", got[5]);
        let got = rows(&[f, "g(x) := f(x) + 1", "Skjæring(g, 1)", "Skjæring(g, 3)", "f(-4)"]);
        assert!(got[2].1.starts_with("ERR"), "{f}: {:?}", got[2]);
        assert_eq!((got[3].1.as_str(), got[4].1.as_str()), ("A = (2, 3)", "1"), "{f}");
    }
    for f in
        ["f(x) := Hvis(x > -3, Deriver(ln(x)), 5)", "f(x) := Deriver(ln(x)), x > -3; 5, x <= -3"]
    {
        let got =
            rows(&[f, "f(-1)", "Løs(f(x) = -1)", "Skjæring(f, -1)", "Skjæring(f, 1)", "f(-4)"]);
        assert!(got[1].1.starts_with("ERR"), "{f}: {:?}", got[1]);
        assert_eq!(got[2].1, "{}", "{f}");
        assert!(got[3].1.starts_with("ERR"), "{f}: {:?}", got[3]);
        assert_eq!((got[4].1.as_str(), got[5].1.as_str()), ("A = (1, 1)", "5"), "{f}");
    }
}

/// `Forenkle(x/x)` er ikke tallet 1 i figuren.
#[test]
fn a_rewriting_to_a_number_keeps_the_requirement_in_a_figure() {
    let got = rows(&["Skjæring(Forenkle(x/x), x + 1)", "Skjæring(Forenkle(x/x), x - 1)"]);
    assert!(got[0].1.starts_with("ERR"), "{:?}", got[0]);
    assert_eq!(got[1].1, "A = (2, 1)");
}
