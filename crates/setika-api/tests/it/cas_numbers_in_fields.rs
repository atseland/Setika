//! Tall fra CAS (`a := 2`) i verdifeltet til verktøyene og i feltene i Sannsynlighet (D400): feltet
//! leses slik en ny CAS-rad leser det, og det som lages, følger tallet når raden endres.

use crate::common::{answer, id, inputs, put, put_at, row_of, session_on, ten_digits};
use setika_api::hypothesis::TestSettings;
use setika_api::probability::{Mode, Settings};
use setika_api::{Session, SpaceToolClick, SurfaceKind, ToolClick, ToolResult, ToolStatus};
use std::collections::BTreeMap;

fn click(s: &mut Session, tool: &str, at: &[(f64, f64)]) {
    for &(x, y) in at {
        let click = ToolClick {
            tool: tool.into(),
            view: "graphics".into(),
            x,
            y,
            units_per_px: 0.02,
            object: None,
            x_range: None,
        };
        s.tool_click(&click);
    }
}

fn with(s: &mut Session, tool: &str, at: &[(f64, f64)], value: &str) -> ToolResult {
    click(s, tool, at);
    s.tool_value(value)
}

fn last(s: &Session) -> String {
    inputs(s).pop().unwrap()
}

/// Svaret på raden som viser `name`.
fn shown(s: &Session, name: &str) -> String {
    let row = row_of(s, id(s, name));
    answer(&s.cas_rows()[row - 1])
}

/// Verdien som skrives, og raden den gir.
#[test]
fn a_tool_value_can_name_a_number_from_the_rows() {
    let mut s = ten_digits();
    for text in ["a := 2", "n := 4", "v := 90°"] {
        put(&mut s, text);
    }
    for (tool, at, value, row) in [
        ("circleRadius", vec![(3.0, 3.0)], "a", "c := Sirkel(A, a)"),
        ("segmentFixed", vec![(5.0, 5.0)], "2a + 1", "b := LinjestykkeMedLengde(B, 2*a + 1)"),
        (
            "regularPolygon",
            vec![(0.0, 0.0), (1.0, 0.0)],
            "n",
            "mangekant1 := RegulærMangekant(C, D, n)",
        ),
        ("rotate", vec![(3.0, 3.0), (0.0, 0.0)], "v", "A' := Roter(A, C, v)"),
        ("dilate", vec![(3.0, 3.0), (0.0, 0.0)], "a", "G := Skaler(A, C, a)"),
    ] {
        let result = with(&mut s, tool, &at, value);
        assert_eq!(result.status, ToolStatus::Created, "{tool}: {:?}", result.error);
        assert_eq!(last(&s), row, "{tool}");
        assert!(s.cas_rows().last().unwrap().error.is_none(), "{tool}");
    }
}

#[test]
fn the_figure_follows_the_number() {
    let mut s = ten_digits();
    put(&mut s, "a := 2");
    with(&mut s, "circleRadius", &[(0.0, 0.0)], "a");
    let answers = |s: &Session| shown(s, "c");
    let (two, five) = ("x^2 + y^2 = 4", "x^2 + y^2 = 25");
    assert_eq!(answers(&s), two);
    put_at(&mut s, 1, "a := 5");
    assert_eq!(answers(&s), five);
    // Raden, objektet og angringen hører sammen.
    s.undo();
    assert_eq!(answers(&s), two);
    s.undo();
    assert_eq!(inputs(&s), ["a := 2"]);
    s.redo();
    s.redo();
    assert_eq!(answers(&s), five);
    // Lagret og åpnet, og med tallet borte og tilbake.
    let mut opened = Session::new();
    opened.load_document(&s.to_document().unwrap()).unwrap();
    assert_eq!(answers(&opened), five);
    put_at(&mut opened, 1, "a := 1");
    assert_eq!(answers(&opened), "x^2 + y^2 = 1");
    assert!(opened.cas_delete(1));
    assert_eq!(inputs(&opened).last().unwrap(), "c := Sirkel(A, a)");
    opened.undo();
    assert_eq!(answers(&opened), "x^2 + y^2 = 1");
}

/// Et tall bare CAS-en regner ut, og et tall en rad ikke kan skrive som antall hjørner (#185),
/// står i raden som tallet.
#[test]
fn a_number_the_row_cannot_name_is_written_out() {
    let mut s = ten_digits();
    put(&mut s, "s := Integral(x; 0, 2)");
    with(&mut s, "circleRadius", &[(0.0, 0.0)], "s");
    assert_eq!(last(&s), "c := Sirkel(A, 2)");
    put(&mut s, "m := Snitt({4, 5, 6})");
    with(&mut s, "regularPolygon", &[(2.0, 0.0), (3.0, 0.0)], "m");
    assert_eq!(last(&s), "mangekant1 := RegulærMangekant(B, C, 5)");
    assert!(s.cas_rows().last().unwrap().error.is_none());
}

/// Et navn ingen rad gir et tall, avvises som før, og ingenting blir laget.
#[test]
fn a_value_without_a_number_is_refused() {
    let mut s = ten_digits();
    for text in ["L := {1, 2}", "t := 2k", "a := 2"] {
        put(&mut s, text);
    }
    click(&mut s, "circleRadius", &[(0.0, 0.0)]);
    let rows = inputs(&s);
    for (value, code) in [
        ("u", "unknownName"),
        ("L", "geo.invalidExpression"),
        ("t", "unknownName"),
        ("a = 3", "geo.invalidExpression"),
        ("$3", "parse.unknownCharacter"),
        ("2,5", "decimalComma"),
        ("", "parse.empty"),
    ] {
        let result = s.tool_value(value);
        assert_eq!(result.error.map(|e| e.code).as_deref(), Some(code), "{value}");
        assert_eq!(inputs(&s), rows, "{value}");
    }
    // Verktøyet venter fortsatt på en verdi.
    assert_eq!(s.tool_value("a").status, ToolStatus::Created);
}

#[test]
fn the_height_in_space_can_name_a_number() {
    let mut s = session_on(SurfaceKind::Space);
    put(&mut s, "h := 3");
    for [x, y] in [[0.0, 0.0], [2.0, 0.0], [0.0, 2.0], [0.0, 0.0]] {
        let tool = "prism".into();
        let ground = Some([x, y]);
        s.space_tool_click(&SpaceToolClick { tool, object: None, ground, units_per_px: 0.01 });
    }
    assert_eq!(s.tool_value("2h").status, ToolStatus::Created);
    assert!(last(&s).ends_with(", 2*h)"), "{}", last(&s));
    let volume = |s: &mut Session, text: &str| {
        let name = last(s).split(" :=").next().unwrap().to_owned();
        let n = s.cas_rows().len() + 1;
        let answer = answer(&put_at(s, n, &format!("Volum({name})")));
        s.undo();
        assert_eq!(answer, text);
    };
    volume(&mut s, "12");
    put_at(&mut s, 1, "h := 4");
    volume(&mut s, "16");
}

fn fields(pairs: &[(&str, &str)]) -> BTreeMap<String, String> {
    pairs.iter().map(|(k, v)| ((*k).to_owned(), (*v).to_owned())).collect()
}

fn normal(a: &str, b: &str) -> Settings {
    Settings {
        distribution: "normal".into(),
        params: BTreeMap::from([("normal".into(), fields(&[("mu", "m"), ("sigma", "s")]))]),
        mode: Mode::Between,
        a: a.into(),
        b: b.into(),
        ..Settings::default()
    }
}

/// Feltene i Sannsynlighet beholder navnet, så svaret og kommandoen til CAS følger raden.
#[test]
fn the_fields_in_probability_read_numbers_from_the_rows() {
    let mut s = ten_digits();
    for text in ["m := 170", "s := 7", "p := Integral(x; 0, 0.5)"] {
        put(&mut s, text);
    }
    let first = s.probability(&normal("m - s", "m + s"), None).result.unwrap();
    assert!((first.probability - 0.682_689_492).abs() < 1e-8, "{first:?}");
    assert_eq!((first.a.value, first.b.value), (Some(163.0), Some(177.0)));
    let command = first.command.unwrap();
    assert_eq!(command, "Normal(m, s, 177, sann) - Normal(m, s, 163, sann)");
    assert_eq!(answer(&put(&mut s, &command)), "0.6826894921");
    put_at(&mut s, 1, "m := 180");
    let moved = s.probability(&normal("170", "m + s"), None).result.unwrap();
    assert_eq!(moved.b.value, Some(187.0));
    // Sannsynligheten grensene løses ut fra. `p` er 0.125.
    let mut left = normal("", "");
    left.mode = Mode::Left;
    let solved = s.probability(&left, Some("p")).result.unwrap();
    assert!((solved.probability - 0.125).abs() < 1e-5, "{solved:?}");
    // En liste, et ukjent navn og et slettet tall er fortsatt ikke tall.
    put(&mut s, "L := {1, 2}");
    for text in ["L", "u", "2,5"] {
        assert_eq!(s.probability(&normal("170", text), None).error.unwrap().field, "b", "{text}");
    }
    assert!(s.cas_delete(1));
    assert_eq!(s.probability(&normal("170", "180"), None).error.unwrap().field, "mu");
}

#[test]
fn the_fields_of_a_test_read_numbers_from_the_rows() {
    let mut s = ten_digits();
    for text in ["m := 50", "k := 2", "q := 0.05"] {
        put(&mut s, text);
    }
    let run = |pairs: &[(&str, &str)], alpha: &str| {
        let settings = TestSettings {
            kind: "zMean".into(),
            fields: fields(pairs),
            alternative: "two".into(),
            alpha: alpha.into(),
        };
        s.hypothesis_test(&settings)
    };
    let named = run(&[("mu0", "m"), ("sigma", "5k"), ("mean", "m + k"), ("n", "25")], "q");
    let plain = run(&[("mu0", "50"), ("sigma", "10"), ("mean", "52"), ("n", "25")], "0.05");
    assert_eq!(named.result.as_ref().unwrap().p_value, plain.result.unwrap().p_value);
}
