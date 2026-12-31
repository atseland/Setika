//! D363: et navn eleven skriver, går foran et navn motoren har valgt. Objektet uten navn får et
//! nytt ledig navn, og radene som viste til det, følger med. Et navn eleven har skrevet eller
//! gitt, nektes fortsatt med `cas.alreadyDefined`.

use setika_api::{CasMode, InputResult, ObjectPatch, Session, ToolClick, ToolStatus};

use crate::common::{answer, code, id, inputs, names, put, put_at, ten_digits};

fn point_value(s: &Session, name: &str) -> String {
    let object = s.construction().objects().find(|o| o.name == name).expect(name);
    format!("{:?}", object.value)
}

fn reopened(s: &Session) -> Session {
    let document = s.to_document().unwrap();
    let mut loaded = ten_digits();
    loaded.load_document(&document).unwrap();
    loaded
}

#[test]
fn a_point_gives_way_to_the_name_the_pupil_writes() {
    let mut s = ten_digits();
    put(&mut s, "(1, 2)");
    let r = put(&mut s, "A := (5, 5)");
    assert!(code(&r).is_none(), "{:?}", r.error);
    assert_eq!(answer(&r), "A = (5, 5)");
    let mut all = names(&s);
    all.sort();
    assert_eq!(all, ["A", "B"]);
    assert!(point_value(&s, "A").contains("5.0"));
    assert!(point_value(&s, "B").contains("2.0"));
    // Raden uten navn står uten navn, og viser punktet med det nye navnet.
    assert_eq!(inputs(&s), ["(1, 2)", "A := (5, 5)"]);
    assert_eq!(answer(&s.cas_rows()[0]), "B = (1, 2)");
}

#[test]
fn a_row_with_equals_over_the_automatic_name_is_read_as_before() {
    // Q13: `A = (5, 5)` der `A` er definert over, er en påstand, ikke en definisjon.
    let mut s = ten_digits();
    put(&mut s, "(1, 2)");
    let r = put(&mut s, "A = (5, 5)");
    assert_eq!(code(&r), Some("cas.nameTaken"));
    assert_eq!(names(&s), ["A"]);
}

#[test]
fn a_check_takes_no_name() {
    // `==` definerer aldri noe (D38).
    let mut s = ten_digits();
    put(&mut s, "(1, 2)");
    let r = put(&mut s, "A == (1, 2)");
    assert!(code(&r).is_none(), "{:?}", r.error);
    assert_eq!(names(&s), ["A"]);
    assert_eq!(answer(&s.cas_rows()[0]), "A = (1, 2)");
}

#[test]
fn a_check_above_follows_the_point_when_the_name_is_taken() {
    // Kontrollen av S9: sjekken `A == (1, 2)` viser til punktet og følger det til `B`.
    let mut s = ten_digits();
    put(&mut s, "(1, 2)");
    put(&mut s, "A == (1, 2)");
    put(&mut s, "A := (5, 5)");
    assert_eq!(inputs(&s), ["(1, 2)", "B == (1, 2)", "A := (5, 5)"]);
}

#[test]
fn a_name_defined_with_a_reference_is_not_given_to_the_point() {
    // Kontrollen av S9: `B := $1` holder av `B`, så punktet får `C`.
    let mut s = ten_digits();
    put(&mut s, "5");
    put(&mut s, "B := $1");
    put(&mut s, "(1, 2)");
    put(&mut s, "x(A)");
    put(&mut s, "A := (5, 5)");
    assert_eq!(inputs(&s), ["5", "B := $1", "(1, 2)", "x(C)", "A := (5, 5)"]);
    assert_eq!(answer(&s.cas_rows()[2]), "C = (1, 2)");
}

#[test]
fn an_equation_with_the_automatic_function_stays_an_equation() {
    // H2: `f(x) = 4` med grafen `f` over (`x^2 + 1` vist med øyet) er likningen med funksjonen, ikke
    // en ny `f`.
    for text in ["f(x) = 4", "f(x) = x^3"] {
        let mut s = ten_digits();
        put(&mut s, "x^2 + 1");
        s.cas_show(1, true);
        assert_eq!(names(&s), ["f"]);
        let r = s.cas_eval(2, text, CasMode::Exact);
        assert_eq!(names(&s), ["f"], "{text}: {r:?}");
        assert_eq!(answer(&s.cas_rows()[0]), "f(x) = x^2 + 1", "{text}");
    }
}

#[test]
fn a_row_with_a_reference_takes_the_name() {
    let mut s = ten_digits();
    put(&mut s, "5");
    put(&mut s, "(1, 2)");
    let r = put(&mut s, "A := ($1, 5)");
    assert!(code(&r).is_none(), "{:?}", r.error);
    assert!(point_value(&s, "A").contains("5.0"));
    assert!(point_value(&s, "B").contains("2.0"));
    // Og en rad skrevet om med navnet og en referanse er elevens.
    let mut s = ten_digits();
    put(&mut s, "5");
    put(&mut s, "(1, 2)");
    put_at(&mut s, 2, "A := ($1, 2)");
    let r = put(&mut s, "A := (7, 7)");
    assert_eq!(code(&r), Some("cas.alreadyDefined"));
}

#[test]
fn a_row_entered_again_unchanged_keeps_the_name_automatic() {
    // Enter på verktøyraden uten å endre teksten (som når ✓ bytter svarform med `write_row`) gjør
    // ikke navnet til elevens.
    let mut s = ten_digits();
    tool_point(&mut s);
    s.cas_eval(1, "A := (1, 1)", CasMode::Exact);
    let r = put(&mut s, "A := (5, 5)");
    assert!(code(&r).is_none(), "{:?}", r.error);
    assert_eq!(inputs(&s)[1], "A := (5, 5)");
}

#[test]
fn a_line_gives_way_to_a_number() {
    let mut s = ten_digits();
    for line in ["y = 2x + 1", "y = 3x", "y = -x + 4"] {
        put(&mut s, line);
    }
    let r = put(&mut s, "n := 5");
    assert!(code(&r).is_none(), "{:?}", r.error);
    assert_eq!(answer(&put(&mut s, "n^2")), "25");
    assert_eq!(answer(&s.cas_rows()[2]), "p: y = 4 - x");
    assert_eq!(inputs(&s)[..3], ["y = 2x + 1", "y = 3x", "y = -x + 4"]);
}

#[test]
fn the_rows_that_used_the_automatic_name_follow_the_object() {
    let mut s = ten_digits();
    put(&mut s, "(1, 2)");
    put(&mut s, "x(A)");
    put(&mut s, "Linje(A, (3, 4))");
    let r = put(&mut s, "A := (5, 5)");
    assert!(code(&r).is_none(), "{:?}", r.error);
    assert_eq!(inputs(&s), ["(1, 2)", "x(B)", "Linje(B, (3, 4))", "A := (5, 5)"]);
    let rows = s.cas_rows();
    assert_eq!(answer(&rows[1]), "1");
    assert_eq!(answer(&rows[2]), "l: y = x + 1");
}

#[test]
fn undo_takes_back_the_whole_swap_in_one_step() {
    let mut s = ten_digits();
    put(&mut s, "(1, 2)");
    put(&mut s, "x(A)");
    put(&mut s, "A := (5, 5)");
    assert_eq!(inputs(&s), ["(1, 2)", "x(B)", "A := (5, 5)"]);
    assert!(s.undo());
    assert_eq!(names(&s), ["A"]);
    assert!(point_value(&s, "A").contains("2.0"));
    assert_eq!(inputs(&s), ["(1, 2)", "x(A)"]);
    assert_eq!(answer(&s.cas_rows()[0]), "A = (1, 2)");
}

#[test]
fn a_row_that_defines_nothing_takes_no_name() {
    // `n = 5` med Løs eller Forenkle er en kommando på likningen og definerer ikke `n`.
    for mode in [CasMode::Solve, CasMode::Simplify] {
        let mut s = ten_digits();
        for line in ["y = 2x + 1", "y = 3x", "y = -x + 4"] {
            put(&mut s, line);
        }
        s.cas_eval(4, "n = 5", mode);
        assert_eq!(names(&s), ["l", "m", "n"], "{mode:?}");
    }
}

#[test]
fn a_name_the_pupil_wrote_is_still_refused() {
    for first in ["A := (1, 2)", "A = (1, 2)"] {
        let mut s = ten_digits();
        put(&mut s, first);
        let r = put(&mut s, "A := (5, 5)");
        assert_eq!(code(&r), Some("cas.alreadyDefined"), "{first}");
        assert_eq!(names(&s), ["A"], "{first}");
    }
}

#[test]
fn a_row_rewritten_with_the_name_keeps_it() {
    let mut s = ten_digits();
    put(&mut s, "(1, 2)");
    put_at(&mut s, 1, "A := (1, 2)");
    let r = put(&mut s, "A := (5, 5)");
    assert_eq!(code(&r), Some("cas.alreadyDefined"));
    assert_eq!(names(&s), ["A"]);
    assert_eq!(inputs(&s)[0], "A := (1, 2)");
}

#[test]
fn a_name_given_with_rename_is_still_refused() {
    let mut s = ten_digits();
    put(&mut s, "(1, 2)");
    let patch = ObjectPatch { name: Some("P".into()), ..Default::default() };
    assert!(matches!(s.update_objects(&[id(&s, "A")], &patch), InputResult::Ok { .. }));
    let r = put(&mut s, "P := (5, 5)");
    assert_eq!(code(&r), Some("cas.alreadyDefined"));
    assert_eq!(names(&s), ["P"]);
    assert_eq!(inputs(&s)[0], "P := (1, 2)");
    // Også etter lagring og åpning.
    let mut loaded = reopened(&s);
    let r = put_at(&mut loaded, 2, "P := (5, 5)");
    assert_eq!(code(&r), Some("cas.alreadyDefined"));
    assert_eq!(names(&loaded), ["P"]);
}

#[test]
fn a_point_from_the_point_tool_gives_way_and_its_row_follows() {
    // Verktøyet skriver raden `A := (1, 1)`, men navnet er motorens.
    let mut s = ten_digits();
    tool_point(&mut s);
    assert_eq!(inputs(&s), ["A := (1, 1)"]);
    let r = put(&mut s, "A := (5, 5)");
    assert!(code(&r).is_none(), "{:?}", r.error);
    assert_eq!(inputs(&s), ["B := (1, 1)", "A := (5, 5)"]);
}

fn tool_point(s: &mut Session) {
    let click = ToolClick {
        tool: "point".into(),
        view: "graphics".into(),
        x: 1.0,
        y: 1.0,
        units_per_px: 0.02,
        object: None,
        x_range: None,
    };
    assert_eq!(s.tool_click(&click).status, ToolStatus::Created);
}

#[test]
fn a_renamed_solution_in_a_row_without_a_name_is_still_refused() {
    // Raden `Nullpunkt(…)` står uten navn også når eleven har gitt en av løsningene navn.
    let mut s = ten_digits();
    put(&mut s, "f(x) := x^2 - 1");
    put(&mut s, "Nullpunkt(f)");
    let solution = s.construction().objects().find(|o| o.name == "A").map(|o| o.id.0);
    let patch = ObjectPatch { name: Some("Q".into()), ..Default::default() };
    assert!(matches!(s.update_objects(&[solution.unwrap()], &patch), InputResult::Ok { .. }));
    let r = put(&mut s, "Q := (5, 5)");
    assert_eq!(code(&r), Some("cas.alreadyDefined"));
    assert!(names(&s).contains(&"Q".to_owned()), "{:?}", names(&s));
}

#[test]
fn the_automatic_name_still_gives_way_after_save_and_open() {
    let mut s = ten_digits();
    put(&mut s, "(1, 2)");
    put(&mut s, "x(A)");
    let mut loaded = reopened(&s);
    let r = put(&mut loaded, "A := (5, 5)");
    assert!(code(&r).is_none(), "{:?}", r.error);
    assert_eq!(inputs(&loaded), ["(1, 2)", "x(B)", "A := (5, 5)"]);
    // Og et skrevet navn nektes fortsatt etter åpning.
    let mut written = ten_digits();
    put(&mut written, "A := (1, 2)");
    let mut loaded = reopened(&written);
    let r = put(&mut loaded, "A := (5, 5)");
    assert_eq!(code(&r), Some("cas.alreadyDefined"));
}

#[test]
fn the_new_name_is_not_one_a_row_already_uses() {
    // `B` er ukjent i rad 2. Fikk punktet det navnet, ble raden `Avstand(B, B)` med svaret 0.
    for (row, renamed) in [
        ("Avstand(A, B)", "Avstand(C, B)"),
        ("v := Vektor(A, B)", "v := Vektor(C, B)"),
        ("Avstand($1, B)", "Avstand($1, B)"),
    ] {
        let mut s = ten_digits();
        put(&mut s, "(3, 1)");
        put(&mut s, row);
        put(&mut s, "A := (1, 2)");
        assert_eq!(inputs(&s), ["(3, 1)", renamed, "A := (1, 2)"]);
        assert_eq!(answer(&s.cas_rows()[0]), "C = (3, 1)");
        assert_eq!(code(&s.cas_rows()[1]), Some("unknownName"), "{row}");
    }
    // `2B` ved siden av `$1` er også navnet `B`.
    let mut s = ten_digits();
    for row in ["(3, 1)", "Avstand($1, (1, 0) + 2B)", "A := (1, 2)"] {
        put(&mut s, row);
    }
    assert_eq!(answer(&s.cas_rows()[0]), "C = (3, 1)");
    // En linje som skrives om til et punkt, får et nytt navn på samme måte.
    let mut s = ten_digits();
    put(&mut s, "y = 2x");
    put(&mut s, "Avstand(A, l)");
    put_at(&mut s, 1, "(3, 1)");
    assert_ne!(inputs(&s)[1], "Avstand(A, A)");
    assert!(code(&s.cas_rows()[1]).is_some());
}

#[test]
fn a_rewritten_row_gets_the_name_of_its_new_kind() {
    for (first, second, name) in [
        ("y = 2x", "Sirkel((0, 0), 2)", "c"),
        ("y = 2x", "Vektor((0, 0), (1, 2))", "u"),
        ("Sirkel((0, 0), 2)", "y = 2x", "l"),
        ("Sirkel((0, 0), 2)", "Sirkel((1, 0), 3)", "c"),
    ] {
        let mut s = ten_digits();
        put(&mut s, first);
        put_at(&mut s, 1, second);
        assert_eq!(names(&s), [name], "{first} til {second}");
    }
}
