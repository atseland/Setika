//! Om en CAS-rad `navn = høyreside` er en definisjon eller en likning: reglene, valget som
//! lagres, og filer uten valget.

use crate::common::{after, put_at};
use setika_api::{CasMode, CasReading, CasResult, CasRowDto, Session};
use setika_doc::{Interpretation, from_bytes, to_bytes};

fn reading(row: &CasRowDto) -> Option<CasReading> {
    row.interpretation.as_ref().map(|i| i.reading)
}

fn text(row: &CasRowDto) -> &str {
    &row.output.as_ref().expect("svar").text
}

#[test]
fn a_new_name_with_a_scalar_value_asks_and_is_drawn_as_a_definition_meanwhile() {
    // Q11 + Q12 (brukerens valg 2026-12-09): `a = 5` med nytt a spør, og regnes som definisjon til
    // eleven har valgt (orkestratorens valg), så radene under ser a.
    for typed in ["a = 3", "k = 2a", "b = sqrt(4)", "c = 1/3 + pi"] {
        let row = after(&[], typed);
        assert_eq!(reading(&row), Some(CasReading::Ask), "{typed}");
        assert!(row.defines.is_some(), "{typed} regnes som definisjon mens raden spør");
    }
    let mut s = Session::new();
    put_at(&mut s, 1, "a = 5");
    assert_eq!(reading(&s.cas_rows()[0]), Some(CasReading::Ask));
    assert_eq!(text(&put_at(&mut s, 2, "a + 1")), "6");
}

#[test]
fn a_function_form_or_a_non_scalar_value_is_a_definition_without_asking() {
    for typed in ["f(x) = 2x + 1", "A = (1, 2)", "L = {1, 2, 3}", "t = \"hei\""] {
        let row = after(&[], typed);
        assert_eq!(reading(&row), Some(CasReading::Definition), "{typed}");
        assert!(row.defines.is_some(), "{typed} definerer");
    }
}

#[test]
fn a_saved_choice_wins_over_the_question_for_a_new_name() {
    let mut s = Session::new();
    put_at(&mut s, 1, "a = 5");
    s.cas_interpret(1, Some(Interpretation::Equation));
    assert_eq!(reading(&s.cas_rows()[0]), Some(CasReading::Equation));
    assert!(s.cas_rows()[0].defines.is_none());
    s.cas_interpret(1, Some(Interpretation::Definition));
    assert_eq!(reading(&s.cas_rows()[0]), Some(CasReading::Definition));
    let document = s.to_document().unwrap();
    let mut loaded = Session::new();
    loaded.load_document(&document).unwrap();
    assert_eq!(reading(&loaded.cas_rows()[0]), Some(CasReading::Definition));
    // En fil lagret før Q11 (`a = 5` uten lagret valg) åpnes med samme verdier, og spør nå.
    let mut old = document;
    old.tasks[0].plane.cas_rows[0].interpretation = None;
    let mut plain = Session::new();
    plain.load_document(&old).unwrap();
    assert_eq!(reading(&plain.cas_rows()[0]), Some(CasReading::Ask));
    assert_eq!(plain.cas_rows()[0].defines.as_deref(), Some("a"));
}

/// D367: x, y og z er koordinater og kan ikke defineres, så raden er en likning uten valg, også
/// når en fil har valget «Definisjon» lagret.
#[test]
fn a_coordinate_is_always_an_equation() {
    for typed in ["x = 5", "y = 2x + 1"] {
        let row = after(&[], typed);
        assert_eq!(reading(&row), None, "{typed}");
        // `y = 2x + 1` er linjen `l`, ikke en definisjon av y.
        assert!(!matches!(row.defines.as_deref(), Some("x" | "y")), "{typed}");
    }
    let mut s = Session::new();
    put_at(&mut s, 1, "b = 3");
    s.cas_interpret(1, Some(Interpretation::Definition));
    let mut document = s.to_document().unwrap();
    document.tasks[0].plane.cas_rows[0].input = "x = 3".to_owned();
    let mut loaded = Session::new();
    loaded.load_document(&document).unwrap();
    assert_eq!(reading(&loaded.cas_rows()[0]), None);
    assert!(loaded.cas_rows()[0].defines.is_none());
    assert_eq!(text(&put_at(&mut loaded, 2, "x + 1")), "x + 1");
}

/// #77 (eierens valg 2026-12-24): `x = c` er en loddrett linje med navn og øyet på, som `y = c`
/// er en vannrett. Brukt som likning (`Løs`, `$n`) er den fortsatt en likning (D36).
#[test]
fn x_equals_a_number_is_a_vertical_line_like_y_equals_a_number() {
    let line = |s: &Session, name: &str| {
        s.objects()
            .into_iter()
            .find(|o| o.name.as_deref() == Some(name))
            .map(|o| (o.text, o.visible))
    };
    let mut s = Session::new();
    let row = put_at(&mut s, 1, "x = 5");
    assert!(row.shown, "{row:?}");
    assert_eq!((text(&row), row.defines.as_deref()), ("l: x = 5", Some("l")));
    assert_eq!(line(&s, "l"), Some(("x = 5".to_owned(), true)));
    let row = put_at(&mut s, 2, "y = 4");
    assert_eq!((text(&row), row.shown), ("m: y = 4", true));
    assert_eq!(text(&put_at(&mut s, 3, "Løs(x = 5)")), "x = 5");
    assert_eq!(text(&put_at(&mut s, 4, "Løs($1)")), "x = 5");
    assert!(!s.cas_rows()[2].shown && !s.cas_rows()[3].shown);
    // Et uttrykk og et tall definert over er også en konstant.
    let mut t = Session::new();
    put_at(&mut t, 1, "b := 2");
    assert_eq!(text(&put_at(&mut t, 2, "x = 3b + 1")), "l: x = 7");
    // Andre likninger i x løses som før.
    for typed in ["2x + 1 = 7", "x^2 = 4", "x == 3"] {
        let row = after(&[], typed);
        assert!(!row.shown && row.defines.is_none(), "{typed}: {row:?}");
    }
    // Redigert: linjen følger raden og beholder navnet.
    assert_eq!(text(&put_at(&mut s, 1, "x = 6")), "l: x = 6");
    assert_eq!(line(&s, "l"), Some(("x = 6".to_owned(), true)));
    assert_eq!(text(&s.cas_rows()[3]), "x = 6");
    // Med y er den en skrå linje, som en annen likning i x og y.
    assert_eq!(text(&put_at(&mut s, 1, "x = 5 + y")), "l: x = y + 5");
    assert_eq!(line(&s, "l"), Some(("x = 5 + y".to_owned(), true)));
    put_at(&mut s, 1, "x = 5");
    // Skjult med øyet, som `y = 4`, og vist igjen.
    for row in [1, 2] {
        let CasResult::Ok { row } = s.cas_show(row, false) else { panic!() };
        assert!(!row.shown);
    }
    assert_eq!(line(&s, "l").map(|l| l.1), line(&s, "m").map(|m| m.1));
    assert_ne!(line(&s, "l").map(|l| l.1), Some(true));
    let CasResult::Ok { row } = s.cas_show(1, true) else { panic!() };
    assert_eq!((text(&row), row.shown), ("l: x = 5", true));
    // Slettet: linjen går, og navnet er ledig igjen.
    assert!(s.cas_delete(1));
    assert_eq!(line(&s, "l"), None);
    let row = put_at(&mut s, 4, "x = 2");
    assert_eq!(text(&row), "l: x = 2");
}

#[test]
fn a_definition_is_used_by_later_rows() {
    let mut s = Session::new();
    put_at(&mut s, 1, "a = 3");
    assert_eq!(text(&put_at(&mut s, 2, "a + 1")), "4");
}

#[test]
fn a_left_side_that_is_no_name_or_a_right_side_with_the_name_is_an_equation() {
    for typed in ["2x + 1 = 7", "x = 2x - 3", "a = a + 1"] {
        let row = after(&[], typed);
        assert!(row.defines.is_none(), "{typed}");
        assert_ne!(reading(&row), Some(CasReading::Definition), "{typed}");
    }
    assert_eq!(reading(&after(&[], "2x + 1 = 7")), None, "ingen valg uten navn");
    assert_eq!(reading(&after(&[], "x = 2x - 3")), None, "sirkulær definisjon kan ikke velges");
}

#[test]
fn the_app_asks_for_names_defined_only_below() {
    // z er en koordinat i rommet: i 2D er `z = 1` et romuttrykk, ikke et valg (to flater).
    let row = after(&[], "z = 1");
    assert_eq!(reading(&row), None);
    assert_eq!(row.error.as_ref().map(|e| e.code.as_str()), Some("plane.spaceValue"));
    // Q10 + Q13 (2026-12-09): et navn definert ovenfor gir ikke noe valg, og raden er nektet.
    for above in ["a = 3", "a := 3"] {
        let row = after(&[above], "a = 5");
        assert_eq!(reading(&row), None, "{above}");
        assert_eq!(row.defined_in, Some(1), "{above}");
        assert_eq!(row.error.as_ref().map(|e| e.code.as_str()), Some("cas.nameTaken"));
    }
    // Et navn som bare er definert lenger ned, spør som før.
    let mut s = Session::new();
    put_at(&mut s, 1, "b = 5");
    put_at(&mut s, 2, "b := 3");
    assert_eq!(reading(&s.cas_rows()[0]), Some(CasReading::Ask));
}

#[test]
fn a_second_definition_of_a_name_is_an_error_naming_the_first_row() {
    for (above, typed) in [("a := 3", "a := 5"), ("f(x) = x", "f(x) := 2"), ("a = 3", "a := 5")] {
        let mut s = Session::new();
        put_at(&mut s, 1, above);
        let CasResult::Ok { row } = s.cas_eval(2, typed, CasMode::Exact) else {
            panic!("{above} / {typed}: raden skal finnes med feil")
        };
        let code = row.error.as_ref().map(|e| e.code.as_str());
        assert_eq!(code, Some("cas.alreadyDefined"), "{above} / {typed}");
        assert_eq!(row.defined_in, Some(1), "{above} / {typed}");
    }
}

#[test]
fn walrus_always_defines_and_never_asks() {
    let row = after(&[], "a := 5");
    assert!(row.interpretation.is_none());
    assert_eq!(row.defines.as_deref(), Some("a"));
}

#[test]
fn the_choice_decides_and_is_a_single_undo_step() {
    let mut s = Session::new();
    put_at(&mut s, 1, "b = 3");
    put_at(&mut s, 2, "b + 1");
    assert_eq!(reading(&s.cas_rows()[0]), Some(CasReading::Ask));
    let CasResult::Ok { row } = s.cas_interpret(1, Some(Interpretation::Definition)) else {
        panic!("valget feilet")
    };
    assert_eq!(reading(&row), Some(CasReading::Definition));
    assert_eq!(row.defines.as_deref(), Some("b"));
    assert_eq!(row.input, "b = 3", "inntastingen er uendret");
    assert_eq!(text(&s.cas_rows()[1]), "4");
    s.cas_interpret(1, Some(Interpretation::Equation));
    // `b + 1` er nå et uttrykk i b: ingen funksjon og ikke noe navn (D344 K1).
    assert_eq!(text(&s.cas_rows()[1]), "b + 1");
    assert!(s.undo());
    assert_eq!(reading(&s.cas_rows()[0]), Some(CasReading::Definition));
    assert_eq!(text(&s.cas_rows()[1]), "4");
    s.cas_interpret(1, None);
    assert_eq!(reading(&s.cas_rows()[0]), Some(CasReading::Ask));
}

#[test]
fn choosing_definition_above_a_later_definition_gives_the_later_one_the_error() {
    let mut s = Session::new();
    put_at(&mut s, 1, "a = 5");
    put_at(&mut s, 2, "a := 3");
    s.cas_interpret(1, Some(Interpretation::Definition));
    let rows = s.cas_rows();
    assert_eq!(rows[0].defines.as_deref(), Some("a"));
    assert_eq!(rows[1].error.as_ref().map(|e| e.code.as_str()), Some("cas.alreadyDefined"));
    assert_eq!(rows[1].defined_in, Some(1));
}

#[test]
fn a_decided_row_can_be_switched_to_an_equation() {
    let mut s = Session::new();
    put_at(&mut s, 1, "a = 3");
    s.cas_interpret(1, Some(Interpretation::Equation));
    let rows = s.cas_rows();
    assert_eq!(reading(&rows[0]), Some(CasReading::Equation));
    assert!(rows[0].defines.is_none());
}

#[test]
fn editing_the_text_drops_the_choice() {
    let mut s = Session::new();
    put_at(&mut s, 1, "b = 3");
    s.cas_interpret(1, Some(Interpretation::Definition));
    assert_eq!(reading(&put_at(&mut s, 1, "b = 3")), Some(CasReading::Definition));
    assert_eq!(reading(&put_at(&mut s, 1, "b = 4")), Some(CasReading::Ask));
}

#[test]
fn the_choice_is_saved_and_a_file_without_it_opens_as_before() {
    let mut s = Session::new();
    put_at(&mut s, 1, "b = 3");
    s.cas_interpret(1, Some(Interpretation::Definition));
    let document = s.to_document().unwrap();
    assert_eq!(
        document.tasks[0].plane.cas_rows[0].interpretation,
        Some(Interpretation::Definition)
    );
    let reopened = from_bytes(&to_bytes(&document).unwrap()).unwrap();
    let mut loaded = Session::new();
    loaded.load_document(&reopened).unwrap();
    assert_eq!(reading(&loaded.cas_rows()[0]), Some(CasReading::Definition));
    assert_eq!(text(&put_at(&mut loaded, 2, "b + 1")), "4");

    let mut old = document;
    old.tasks[0].plane.cas_rows[0].interpretation = None;
    let mut plain = Session::new();
    plain.load_document(&old).unwrap();
    assert_eq!(reading(&plain.cas_rows()[0]), Some(CasReading::Ask), "reglene gjelder igjen");
}

#[test]
fn a_built_in_name_cannot_be_given_a_value_with_equals() {
    // `sqrt = 4` ble en definisjon av `sqrt`, og `sqrt(9)` ga så 36 uten varsel.
    let mut s = Session::new();
    for typed in ["sqrt = 4", "ln = 2", "sin = 3", "e = 3", "pi = 3"] {
        match s.cas_eval(1, typed, CasMode::Exact) {
            CasResult::Error { error, .. } => {
                assert_eq!(error.code, "parse.reservedName", "{typed}");
            }
            CasResult::Ok { .. } => panic!("{typed} ble godtatt"),
        }
    }
    assert_eq!(text(&put_at(&mut s, 1, "sqrt(9)")), "3");
}

/// Review F3: en rad med `x = 5` eller `y = 4` som skrives om til en likning som ikke er en linje
/// (`2x + 1 = 7`), tegnes ikke lenger og har ikke navnet, som en ny rad med den likningen.
#[test]
fn a_line_rewritten_to_an_equation_in_x_is_no_longer_drawn() {
    for first in ["x = 5", "y = 4"] {
        let mut s = Session::new();
        let fresh = {
            let mut f = Session::new();
            put_at(&mut f, 1, "2x + 1 = 7")
        };
        assert!(!fresh.shown && fresh.defines.is_none(), "{fresh:?}");
        assert!(put_at(&mut s, 1, first).shown, "{first}");
        let row = put_at(&mut s, 1, "2x + 1 = 7");
        assert_eq!(
            (text(&row), row.shown, row.defines.as_deref()),
            (text(&fresh), false, None),
            "{first}"
        );
        assert!(s.objects().iter().all(|o| o.name.as_deref() != Some("l")), "{first}");
        // Navnet er ledig: en ny linje får l.
        assert_eq!(text(&put_at(&mut s, 2, "y = 3")), "l: y = 3", "{first}");
        // Skrevet tilbake til en linje tegnes raden igjen, med navnene en ny fil gir (#258).
        let row = put_at(&mut s, 1, first);
        assert!(row.shown && row.defines.as_deref() == Some("l"), "{first}: {row:?}");
        assert_eq!(text(&s.cas_rows()[1]), "m: y = 3", "{first}");
    }
}

/// Review F4: en likning eleven selv har vist med øyet (`2x + 1 = 7`), står og følger raden når
/// den skrives om til en annen likning; bare en linje raden tegnet selv, slippes (F3).
#[test]
fn an_equation_shown_with_the_eye_follows_the_rewritten_row() {
    let mut s = Session::new();
    put_at(&mut s, 1, "2x + 1 = 7");
    let CasResult::Ok { row } = s.cas_show(1, true) else { panic!("øyet") };
    assert!(row.shown, "{row:?}");
    let before = s.cas_rows()[0].object.expect("objektet");
    let row = put_at(&mut s, 1, "2x + 1 = 9");
    assert!(row.shown, "{row:?}");
    assert_eq!(row.object, Some(before), "samme objekt");
    let object = s.objects().into_iter().find(|o| Some(o.id) == row.object).expect("står");
    assert!(object.visible && object.text.contains('9'), "{object:?}");
}

/// #143: sjekken `==` (Q13) definerer aldri, så den tegnes ikke og får ikke navn, med eller uten y,
/// i planet og i rommet, som `x == 3`. Skrevet om fra en linje slipper raden linjen.
#[test]
fn a_check_with_double_equals_is_never_drawn_like_x_equals_equals_3() {
    use crate::common::session_on;
    use setika_api::SurfaceKind;
    for kind in [SurfaceKind::Plane, SurfaceKind::Space] {
        for typed in ["y == 3", "y == 2x + 1", "2y == 4", "x == 3", "z == 2"] {
            let mut s = session_on(kind);
            let row = put_at(&mut s, 1, typed);
            assert!(!row.shown && row.defines.is_none(), "{kind:?} {typed}: {row:?}");
            assert!(s.objects().is_empty(), "{kind:?} {typed}");
        }
    }
    // Svaret er det samme som før: sjekken gir likningen tilbake.
    assert_eq!(text(&after(&[], "y == 3")), "y = 3");
    // Øyet gjør det samme med `y == 3` som med `x == 3`.
    let eye = |typed: &str| {
        let mut s = Session::new();
        put_at(&mut s, 1, typed);
        let shown = matches!(s.cas_show(1, true), CasResult::Ok { row } if row.shown);
        (shown, s.objects().len())
    };
    assert_eq!(eye("y == 3"), eye("x == 3"));
    // Linjen `y = 3` skrevet om til `y == 3` går, og tilbake tegnes den igjen.
    let mut s = Session::new();
    assert_eq!(text(&put_at(&mut s, 1, "y = 3")), "l: y = 3");
    let row = put_at(&mut s, 1, "y == 3");
    assert!(!row.shown && row.defines.is_none(), "{row:?}");
    assert!(s.objects().is_empty());
    let row = put_at(&mut s, 1, "y = 3");
    assert_eq!((text(&row), row.shown), ("l: y = 3", true));
}

/// #144: en rad som tegnet seg selv (`y = 2x`, `f(x) := x^2`, `Tangent(2, x^2)`, `A := (1, 2)`) og
/// skrives om til et uttrykk i x, oppfører seg som en ny rad med den teksten: ingen navn og ingen
/// graf (D344 K1). Skrevet tilbake tegnes den igjen. En graf eleven har vist med øyet, står.
#[test]
fn a_drawn_row_rewritten_to_an_expression_is_no_longer_drawn() {
    for (first, expression) in [
        ("y = 2x", "2x + 3"),
        ("f(x) := x^2", "x^2 + 1"),
        ("Tangent(2, x^2)", "2x + 3"),
        ("A := (1, 2)", "x + 1"),
    ] {
        let fresh = after(&[], expression);
        assert!(!fresh.shown && fresh.defines.is_none(), "{fresh:?}");
        let mut s = Session::new();
        assert!(put_at(&mut s, 1, first).shown, "{first}");
        let row = put_at(&mut s, 1, expression);
        assert_eq!(
            (text(&row), row.shown, row.defines.as_deref(), row.object),
            (text(&fresh), false, None, None),
            "{first} → {expression}"
        );
        assert!(s.objects().is_empty(), "{first} → {expression}: {:?}", s.objects());
        // Skrevet tilbake tegnes raden igjen, som en ny rad.
        let row = put_at(&mut s, 1, first);
        let again = after(&[], first);
        assert_eq!((text(&row), row.shown), (text(&again), true), "{first} tilbake");
        // Angre gir uttrykket uten graf, og angre igjen linjen med grafen.
        assert!(s.undo());
        assert!(!s.cas_rows()[0].shown && s.objects().is_empty(), "{first} angret");
        assert!(s.undo());
        assert!(s.cas_rows()[0].shown, "{first} angret to ganger");
    }
    // Det som bygger på linjen, går med den, som for en likning (F3).
    let mut s = Session::new();
    put_at(&mut s, 1, "y = 2x");
    put_at(&mut s, 2, "Skjæring(l, y = 1)");
    put_at(&mut s, 1, "2x + 3");
    assert!(s.objects().is_empty(), "{:?}", s.objects());
    // Gliderne raden laget med «Lag glidere» (G1), går med grafen, og angre gir dem tilbake.
    let mut s = Session::new();
    put_at(&mut s, 1, "f(x) := a x^2");
    let CasResult::Ok { row } = s.cas_show_with(1, true, setika_geo::Sliders::Create) else {
        panic!("Lag glidere")
    };
    assert_eq!((row.shown, row.row_sliders.len()), (true, 1), "{row:?}");
    let row = put_at(&mut s, 1, "a x^2 + 1");
    assert_eq!((row.shown, row.row_sliders.len()), (false, 0), "{row:?}");
    assert!(s.objects().is_empty(), "{:?}", s.objects());
    assert!(s.undo());
    let row = &s.cas_rows()[0];
    assert_eq!((row.shown, row.row_sliders.len()), (true, 1), "angret: {row:?}");
    // Et uttrykk vist med øyet (for `Nullpunkt`) står og følger raden når det skrives om.
    let mut s = Session::new();
    put_at(&mut s, 1, "x^2 - 4");
    let CasResult::Ok { row } = s.cas_show(1, true) else { panic!("øyet") };
    let before = row.object.expect("objektet");
    let row = put_at(&mut s, 1, "x^2 - 9");
    assert_eq!((row.shown, row.object), (true, Some(before)), "{row:?}");
    let object = s.objects().into_iter().find(|o| Some(o.id) == row.object).expect("står");
    assert!(object.visible && object.text.contains('9'), "{object:?}");
}

/// Review S24 F1: det som bygger på en linje eller funksjon, går når raden skrives om til et
/// uttrykk (#144), og kommer tilbake når eleven skriver raden tilbake for hånd, som i et nytt
/// dokument. Også en rad med glidere fra «Lag glidere».
#[test]
fn what_builds_on_a_line_comes_back_when_the_line_is_written_back() {
    let build = |first: &str, below: &str, sliders: bool| {
        let mut s = Session::new();
        put_at(&mut s, 1, first);
        put_at(&mut s, 2, below);
        if sliders {
            let CasResult::Ok { row } = s.cas_show_with(2, true, setika_geo::Sliders::Create)
            else {
                panic!("Lag glidere")
            };
            assert!(row.shown && !row.row_sliders.is_empty(), "{row:?}");
        }
        s
    };
    for (first, below, sliders) in [
        ("y = 2x", "Skjæring(l, y = 1)", false),
        ("y = 2x", "P := Punkt(l)", false),
        ("f(x) := x^2", "Tangent(1, f)", false),
        ("f(x) := x^2", "g(x) := f(x) + 1", false),
        ("f(x) := x^2", "g(x) := f(x) + a", true),
    ] {
        let fresh = build(first, below, sliders);
        let mut s = build(first, below, sliders);
        put_at(&mut s, 1, "2x + 3");
        assert!(!s.cas_rows()[1].shown, "{first} / {below}");
        put_at(&mut s, 1, first);
        let (row, want) = (&s.cas_rows()[1], &fresh.cas_rows()[1]);
        assert_eq!((text(row), row.shown), (text(want), true), "{first} / {below} tilbake");
        let names = |s: &Session| {
            let mut names: Vec<_> = s.objects().into_iter().map(|o| (o.name, o.visible)).collect();
            names.sort();
            names
        };
        assert_eq!(names(&s), names(&fresh), "{first} / {below}");
    }
}
