//! En følge har bare verdier for hele leddnumre (D398): et ledd nummer 1.5 finnes ikke, `Løs` gir bare hele `n`, og
//! kommandoer som trenger en funksjon på tallinja, sier det.

use setika_api::{CasMode, CasResult, DrawItem, Session, Viewport};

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

const ODD: &str = "a(n) := Følge(2n + 1)";
const NOT_INTEGER: &str = "ERR sequence.notInteger";
const NOT_WHOLE: &str = "ERR cas.indexNotWhole";
const NEEDS_FUNCTION: &str = "ERR sequence.needsFunction";

#[test]
fn a_term_needs_a_whole_index() {
    assert_eq!(last(&[ODD, "a(10)"]), "21");
    assert_eq!(last(&[ODD, "a(4/2)"]), "5");
    for text in ["a(1.5)", "a(1/2 + 1)", "a(pi)", "a(sqrt(2))"] {
        assert_eq!(last(&[ODD, text]), NOT_INTEGER, "{text}");
    }
    assert_eq!(last(&[ODD, "a(0)"]), "ERR cas.undefinedAt");
    // Uten `Følge` er det en vanlig funksjon (D85).
    assert_eq!(last(&["f(n) := 2n + 1, n >= 1", "f(1.5)"]), "4");
}

#[test]
fn what_is_built_on_a_sequence_has_whole_indices_too() {
    for define in ["b(n) := a(n)^2", "b(n) := 3a(n) + n", "b(k) := a(k + 1)"] {
        assert_eq!(last(&[ODD, define, "b(1.5)"]), NOT_INTEGER, "{define}");
    }
    // Her er det `2n` som må være helt.
    assert_eq!(last(&[ODD, "b(n) := a(2n)", "b(1.5)"]), "7");
    assert_eq!(last(&[ODD, "b(n) := a(2n)", "b(1.25)"]), NOT_INTEGER);
    // Biten der `n >= 3` er ikke et ledd i følgen.
    let pieces = "c(n) := Hvis(n < 3, a(n), n)";
    assert_eq!(last(&[ODD, pieces, "c(3.5)"]), "3.5");
    assert!(last(&[ODD, pieces, "c(2.5)"]).starts_with("ERR"));
}

#[test]
fn solve_gives_only_whole_indices() {
    assert_eq!(last(&[ODD, "Løs(a(n) = 21)"]), "n = 10");
    assert_eq!(last(&[ODD, "NLøs(a(n) = 21)"]), "n = 10");
    assert_eq!(last(&[ODD, "Løs(a(n) = 22)"]), NOT_WHOLE);
    assert_eq!(last(&[ODD, "NLøs(a(n) = 22)"]), NOT_WHOLE);
    // Eleven avgjør selv hvilket ledd som er det første (D368).
    assert_eq!(last(&[ODD, "Løs(a(n) > 22)"]), "n > 21/2");
    assert_eq!(last(&[ODD, "Løs(10 < a(n) < 11)"]), "{}");
}

/// I `a(2n)` er det `2n` som må være helt, så intervallet har andre løsninger enn hele `n`.
#[test]
fn an_interval_of_solutions_tells_what_must_be_whole() {
    assert_eq!(last(&[ODD, "Løs(3 < a(2n) < 5)"]), "{}");
    assert_eq!(last(&[ODD, "Løs(8 < a(5 - 2n) < 9)"]), "{}");
    assert_eq!(last(&[ODD, "Løs(3 < a(2n) < 9)"]), "{1/2 < n < 2} når 2*n ∈ ℤ");
    assert_eq!(last(&[ODD, "Løs(3 < a(n + 1) < 7)"]), "0 < n < 2");
    assert_eq!(last(&[ODD, "Løs(a(2n) = 7)"]), "n = 3/2");
}

#[test]
fn solve_with_a_negative_base() {
    let g = "g(n) := Følge(2*(-3)^(n - 1))";
    assert_eq!(last(&[g, "Løs(g(n) = -54)"]), "n = 4");
    assert_eq!(last(&[g, "Løs(g(n) = 54)"]), NOT_WHOLE);
    assert_eq!(last(&[g, "Løs(g(2n) = -54)"]), "n = 2");
    // Her er eksponenten bare hel for hvert tredje ledd, men `(-8)^(1/3)` er også et tall.
    let root = "h(n) := Følge((-8)^(n/3))";
    assert_eq!(last(&[root, "Løs(h(n) = -2)"]), "n = 1");
    assert_eq!(last(&[root, "Løs(h(n) = 4)"]), "n = 2");
}

#[test]
fn systems_choose_the_index_among_the_unknowns() {
    let b = "b(n) := Følge(3n)";
    assert_eq!(last(&[ODD, "Løs(a(n) = y, y = 5)"]), "n = 2, y = 5");
    assert_eq!(last(&[ODD, "Løs(a(n) = y, y = 4)"]), NOT_WHOLE);
    assert_eq!(last(&[ODD, b, "Løs(a(n) = y, b(m) = y, n + m = 11)"]), NOT_WHOLE);
    // Rekkefølgen og måten likningene er slått sammen på, har ikke noe å si.
    for text in [
        "Løs(a(n) = 4, y = n + 1)",
        "Løs(y = n + 1, a(n) = 4)",
        "Løs(y = n + 1, a(n) = 4; n, y)",
        "Løs(a(n) = 4 og y = n + 1)",
        "NLøs(y = n + 1, a(n) = 4)",
        "Løs(a(n) = 7, a(m) = 8)",
    ] {
        assert_eq!(last(&[ODD, text]), NOT_WHOLE, "{text}");
    }
    assert_eq!(last(&[ODD, "Løs(y = n + 1, a(n) = 5)"]), "n = 2, y = 3");
    assert_eq!(last(&[ODD, "Løs(a(n) = 7, a(m) = 9)"]), "m = 4, n = 3");
    // Antallet ledd i en sum følger samme regel, også uten oppgitte ukjente.
    let sum = "S(n) := Sum(2k; k, 1, n)";
    assert_eq!(last(&[sum, "Løs(S(n) = y, y = 110)"]), "n = 10, y = 110");
}

/// Skriver eleven selv `floor(x) >= x`, er det en ulikhet i oppgaven og ikke kravet fra en følge.
#[test]
fn a_rounding_inequality_the_student_wrote_is_not_dropped() {
    for text in [
        "Løs(floor(x) >= x; x)",
        "Løs(floor(x) >= x, x > 2; x)",
        "Løs(x > 2 og floor(x) >= x)",
        "Løs(x = 3, floor(k) >= k; x)",
        "NLøs(floor(x) >= x; x)",
    ] {
        assert_eq!(last(&[text]), "ERR cas.inequalitySteps", "{text}");
    }
}

#[test]
fn commands_on_the_number_line_ask_for_a_function() {
    let recursive = "a(n) := Følge(2a(n - 1), a(1) = 3)";
    for define in [ODD, recursive] {
        for text in [
            "Deriver(a(n))",
            "a'(2)",
            "Integral(a(n); 1, 4)",
            "Nullpunkt(a)",
            "Ekstremalpunkt(a)",
            "Tangent(2, a)",
            "Invers(a)",
            "Maks(a)",
            "Min(a(n))",
            "Grense(a(n); n, 2)",
        ] {
            assert_eq!(last(&[define, text]), NEEDS_FUNCTION, "{define}: {text}");
        }
    }
    assert_eq!(last(&["u(n) := Følge(5)", "Deriver(u(n))"]), NEEDS_FUNCTION);
    assert_eq!(last(&[ODD, "b(n) := Følge(3n)", "Skjæring(a, b)"]), NEEDS_FUNCTION);
    // Når variabelen er en annen, er leddet et tall.
    assert_eq!(last(&[ODD, "Deriver(a(3)*x)"]), "7");
    assert_eq!(last(&[recursive, "Deriver(a(k)*x; x)"]), "a(k)");
}

#[test]
fn sums_and_limits_use_the_formula() {
    assert_eq!(last(&[ODD, "Sum(a(n); n, 1, 20)"]), "440");
    assert_eq!(last(&[ODD, "Sum(a(n); n, 1, k)"]), "k*(k + 2)");
    // Ledd nummer 0 finnes ikke.
    assert_eq!(last(&[ODD, "Sum(a(n); n, 0, k)"]), "ERR cas.undefinedAt");
    let falling = "h(n) := Følge(1/2^n)";
    assert_eq!(last(&[falling, "Grense(h(n); n, ∞)"]), "0");
    assert_eq!(last(&[falling, "Sum(h(n); n, 1, ∞)"]), "1");
}

/// Teksten i raden kan settes inn og leses igjen som den samme følgen.
#[test]
fn the_answer_can_be_written_back() {
    let shown = last(&[ODD]);
    assert_eq!(last(&[&shown]), shown);
    assert_eq!(last(&[&shown, "a(1.5)"]), NOT_INTEGER);
}

/// Leddene er punkter i grafikken, også i en følge som bygger på en annen, og etter at fila er
/// lagret og åpnet.
#[test]
fn the_terms_are_points_in_the_graphics_also_after_saving() {
    let mut session = Session::new();
    for (i, text) in [ODD, "b(n) := a(n) - 5"].iter().enumerate() {
        assert!(matches!(session.cas_eval(i + 1, text, CasMode::Exact), CasResult::Ok { .. }));
    }
    let view = Viewport {
        xmin: -4.0,
        xmax: 3.5,
        ymin: -9.0,
        ymax: 9.0,
        width_px: 400.0,
        height_px: 400.0,
    };
    let points = |session: &Session, name: &str| -> Vec<[f64; 2]> {
        let id =
            session.objects().into_iter().find(|o| o.name.as_deref() == Some(name)).unwrap().id;
        let items = session.draw_list("graphics", &view).items;
        let mine = |item: DrawItem| match item {
            DrawItem::Point { pos, object, draggable, .. } if object == Some(id) => {
                assert!(!draggable);
                Some(pos)
            }
            DrawItem::Polyline { object, .. } => {
                assert_ne!(object, Some(id), "en følge har ingen strek");
                None
            }
            _ => None,
        };
        items.into_iter().filter_map(mine).collect()
    };
    let mut loaded = Session::new();
    loaded.load_document(&session.to_document().unwrap()).unwrap();
    for session in [&session, &loaded] {
        assert_eq!(points(session, "a"), [[1.0, 3.0], [2.0, 5.0], [3.0, 7.0]]);
        assert_eq!(points(session, "b"), [[1.0, -2.0], [2.0, 0.0], [3.0, 2.0]]);
    }
    assert!(matches!(loaded.cas_eval(3, "b(1.5)", CasMode::Exact),
        CasResult::Ok { row } if row.error.as_ref().is_some_and(|e| e.code == "sequence.notInteger")));
}
