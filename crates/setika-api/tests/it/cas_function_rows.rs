//! En CAS-rad som lager noe som kan tegnes (en funksjon av én variabel, et punkt, en kurve),
//! vises i grafikken med en gang den lagres.

use crate::common::names;
use setika_api::{CasMode, CasResult, Session};

fn eval(s: &mut Session, row: usize, text: &str) -> setika_api::CasRowDto {
    match s.cas_eval(row, text, CasMode::Exact) {
        CasResult::Ok { row } => *row,
        other => panic!("{other:?}"),
    }
}

#[test]
fn a_function_is_shown_at_once() {
    let mut s = Session::new();
    let row = eval(&mut s, 1, "f(x) := x^2 - 3x");
    assert!(row.shown, "{row:?}");
    assert_eq!(names(&s), ["f"]);
}

#[test]
fn saving_the_row_and_showing_it_is_one_undo_step() {
    let mut s = Session::new();
    eval(&mut s, 1, "f(x) := x^2");
    assert!(s.undo());
    assert!(names(&s).is_empty());
    assert!(s.cas_rows().is_empty());
    assert!(s.redo());
    assert_eq!(names(&s), ["f"]);
    assert!(s.cas_rows()[0].shown);
}

#[test]
fn hiding_is_remembered_when_the_row_is_edited() {
    let mut s = Session::new();
    eval(&mut s, 1, "f(x) := x^2");
    let row = match s.cas_show(1, false) {
        CasResult::Ok { row } => *row,
        other => panic!("{other:?}"),
    };
    assert!(!row.shown);
    let row = eval(&mut s, 1, "f(x) := x^3");
    assert!(!row.shown, "{row:?}");
    assert!(names(&s).is_empty());
}

#[test]
fn a_row_that_becomes_a_function_is_shown() {
    let mut s = Session::new();
    assert!(!eval(&mut s, 1, "3 + 4").shown);
    assert!(eval(&mut s, 1, "f(x) := x + 1").shown);
}

#[test]
fn a_function_needing_new_sliders_stays_unshown() {
    let mut s = Session::new();
    let row = eval(&mut s, 1, "f(x) := a x + 1");
    assert!(!row.shown && row.error.is_none(), "{row:?}");
    assert!(names(&s).is_empty(), "{:?}", names(&s));
    // Eleven kan fortsatt bruke øyet; det lager glidere.
    assert!(matches!(s.cas_show_with(1, true, setika_geo::Sliders::Create), CasResult::Ok { .. }));
}

#[test]
fn other_rows_are_not_shown() {
    let mut s = Session::new();
    assert!(!eval(&mut s, 1, "a := 3").shown);
    assert!(!eval(&mut s, 2, "g(x, y) := x + y").shown);
    assert!(names(&s).is_empty());
}

/// Å1: alt som kan tegnes, vises ved Enter, hver rad som ett angresteg.
#[test]
fn everything_that_can_be_drawn_is_shown_at_once() {
    let mut s = Session::new();
    let drawn = ["A := (1, 2)", "Sirkel(A, 2)", "x^2 + y^2 = 4", "y = 2x + 1", "{(1, 1), (2, 2)}"];
    for (i, text) in drawn.iter().enumerate() {
        let row = eval(&mut s, i + 1, text);
        assert!(row.shown && row.error.is_none(), "{text}: {row:?}");
    }
    assert_eq!(names(&s).len(), drawn.len(), "{:?}", names(&s));
    for _ in drawn {
        assert!(s.undo());
    }
    assert!(names(&s).is_empty() && s.cas_rows().is_empty());
}

/// Å1: tall, tallister, likninger i x, løsninger og tekst blir ikke objekter, og CAS regner
/// fortsatt eksakt.
#[test]
fn numbers_solutions_and_text_are_not_drawn() {
    let mut s = Session::new();
    let rows = [
        ("k := 3", "k = 3"),
        ("{1, 2, 3}", "{1, 2, 3}"),
        ("x^2 = 4", "x^2 = 4"),
        ("Nullpunkt(x^2 - 1)", "x = -1 ∨ x = 1"),
        ("\"hei\"", "\"hei\""),
        ("sin(30)", "sin(30)"),
        ("Deriver(x^2)", "2*x"),
    ];
    for (i, (text, answer)) in rows.iter().enumerate() {
        let row = eval(&mut s, i + 1, text);
        assert!(!row.shown, "{text}: {row:?}");
        assert_eq!(row.output.map(|o| o.text).as_deref(), Some(*answer), "{text}");
    }
    assert!(names(&s).is_empty(), "{:?}", names(&s));
}

/// Å7: et objekt uten navn får navn når raden lagres.
#[test]
fn an_unnamed_point_gets_a_name() {
    let mut s = Session::new();
    assert!(eval(&mut s, 1, "(3, 4)").shown);
    assert_eq!(names(&s), ["A"]);
    // Navnet kan brukes i neste rad.
    assert!(eval(&mut s, 2, "Sirkel(A, 1)").shown);
}

#[test]
fn a_hidden_point_stays_hidden_when_edited() {
    let mut s = Session::new();
    eval(&mut s, 1, "A := (1, 2)");
    assert!(matches!(s.cas_show(1, false), CasResult::Ok { .. }));
    assert!(!eval(&mut s, 1, "A := (2, 2)").shown);
    assert!(names(&s).is_empty());
}

/// T35: en funksjon definert med en kommando som gir en linjelikning (`Tangent`, også gjennom
/// `$n`), er funksjonen på høyre side, med graf og verdier.
#[test]
fn a_line_equation_defines_the_function_on_its_right_side() {
    let mut s = Session::new();
    eval(&mut s, 1, "f(x) := x^2 - 4x + 3");
    let row = eval(&mut s, 2, "t(x) := Tangent(4, f)");
    assert_eq!(row.output.as_ref().map(|o| o.text.as_str()), Some("t(x) = 4*x - 13"));
    assert!(row.shown, "{row:?}");
    let t = s.construction().find("t").expect("t finnes");
    assert_eq!(s.construction().eval_function(t, &[1.0]), Some(-9.0));
    assert_eq!(eval(&mut s, 3, "t(1)").output.map(|o| o.text), Some("-9".into()));
    eval(&mut s, 4, "Tangent(1, f)");
    let row = eval(&mut s, 5, "u(x) := $4");
    assert_eq!(row.output.as_ref().map(|o| o.text.as_str()), Some("u(x) = 2 - 2*x"));
    let u = s.construction().find("u").expect("u finnes");
    assert_eq!(s.construction().eval_function(u, &[0.0]), Some(2.0));
}

/// R2: en definisjon med en linjelikning skrevet ut (`g(x) := y = 2x + 1`) er funksjonen på høyre
/// side, med graf og verdier, som T35.
#[test]
fn a_written_line_equation_defines_the_function_on_its_right_side() {
    let mut s = Session::new();
    let row = eval(&mut s, 1, "g(x) := y = 2x + 1");
    assert_eq!(row.output.as_ref().map(|o| o.text.as_str()), Some("g(x) = 2*x + 1"));
    assert!(row.shown, "{row:?}");
    let g = s.construction().find("g").expect("g finnes");
    assert_eq!(s.construction().eval_function(g, &[1.0]), Some(3.0));
    assert_eq!(eval(&mut s, 2, "g(1)").output.map(|o| o.text), Some("3".into()));
}

/// E120: `l(x) := Linje(A, B)`, `Parallell` og `Vinkelrett` er funksjonen linjen er grafen til,
/// som `t(x) := Tangent(…)`: med graf og verdier, og funksjonen følger punktet når det dras.
#[test]
fn a_line_command_defines_the_function_whose_graph_it_is() {
    let mut s = Session::new();
    let text = |row: &setika_api::CasRowDto| row.output.as_ref().map(|o| o.text.clone());
    eval(&mut s, 1, "A := (1, 2)");
    eval(&mut s, 2, "B := (3, 6)");
    let row = eval(&mut s, 3, "l(x) := Linje(A, B)");
    assert_eq!(text(&row).as_deref(), Some("l(x) = 2*x"));
    assert!(row.shown, "{row:?}");
    assert_eq!(text(&eval(&mut s, 4, "l(5)")).as_deref(), Some("10"));
    eval(&mut s, 5, "g := Linje((0, 0), (1, 3))");
    let row = eval(&mut s, 6, "p(x) := Parallell(g, A)");
    assert_eq!(text(&row).as_deref(), Some("p(x) = 3*x - 1"));
    let row = eval(&mut s, 7, "q(x) := Vinkelrett((0, 1), Linje(A, B))");
    assert_eq!(text(&row).as_deref(), Some("q(x) = 1 - x/2"));
    let a = s.cas_rows()[0].object.expect("raden eier A");
    assert!(s.move_point(a, 1.0, 4.0, 0.01, None));
    assert_eq!(text(&s.cas_rows()[2]).as_deref(), Some("l(x) = x + 3"));
    let l = s.construction().find("l").expect("l finnes");
    assert_eq!(s.construction().eval_function(l, &[5.0]), Some(8.0));
    assert_eq!(text(&s.cas_rows()[5]).as_deref(), Some("p(x) = 3*x + 1"));
}

/// E120: en loddrett linje er ingen funksjon av x, og to like punkter gir ingen linje.
#[test]
fn a_line_function_that_is_no_function_says_why() {
    let mut s = Session::new();
    eval(&mut s, 1, "A := (1, 2)");
    eval(&mut s, 2, "C := (1, 5)");
    let error = |row: setika_api::CasRowDto| row.error.map(|e| e.code);
    assert_eq!(error(eval(&mut s, 3, "m(x) := Linje(A, C)")).as_deref(), Some("row.verticalLine"));
    assert_eq!(error(eval(&mut s, 4, "n(x) := Linje(A, A)")).as_deref(), Some("space.linePoints"));
    eval(&mut s, 5, "g := Linje((0, 2), (4, 2))");
    assert_eq!(
        error(eval(&mut s, 6, "v(x) := Vinkelrett(g, A)")).as_deref(),
        Some("row.verticalLine")
    );
    assert_eq!(error(eval(&mut s, 7, "u(x) := Linje(Q, A)")).as_deref(), Some("unknownName"));
}

/// #12 (a): `m(x) := x = 3` er en loddrett linje og ingen funksjon av x. Raden sier det i stedet for
/// å lage en likningsfunksjon (`m(1)` ga «1 = 3»). Andre likningsfunksjoner står som før.
#[test]
fn a_vertical_line_written_as_a_function_says_so() {
    let mut s = Session::new();
    let error = |row: setika_api::CasRowDto| row.error.map(|e| e.code);
    let text = |row: &setika_api::CasRowDto| row.output.as_ref().map(|o| o.text.clone());
    let vertical = |s: &mut Session, row: usize, input: &str| {
        let error = eval(s, row, input).error.expect(input);
        assert_eq!(error.code, "row.verticalLineEquation", "{input}");
        error.message
    };
    assert_eq!(
        vertical(&mut s, 1, "m(x) := x = 3"),
        "«x = 3» er en loddrett linje, så den er ikke en funksjon av x. Skriv raden uten (x), som m: x = 3, og vis den i Grafikk (øyet)."
    );
    vertical(&mut s, 2, "k(x) := 3 = x");
    eval(&mut s, 3, "a := 2");
    vertical(&mut s, 4, "r(x) := x = a");
    // Omskrevet til en funksjon regner raden som vanlig, og tilbake gir den meldingen igjen.
    assert_eq!(text(&eval(&mut s, 1, "m(x) := 3x")).as_deref(), Some("m(x) = 3*x"));
    assert!(s.cas_rows()[0].shown);
    vertical(&mut s, 1, "m(x) := x = 3");
    assert!(names(&s).iter().all(|n| n != "m"), "{:?}", names(&s));
    // Likninger i x og y og likninger der x står på begge sider, er ikke loddrette linjer.
    assert_eq!(text(&eval(&mut s, 5, "n(x) := y = 2x + 1")).as_deref(), Some("n(x) = 2*x + 1"));
    assert_eq!(error(eval(&mut s, 6, "p(x) := x^2 = 4")), None);
    assert_eq!(error(eval(&mut s, 7, "q(x) := x = 2x - 1")), None);
    assert_eq!(error(eval(&mut s, 8, "w(t) := t = 3")), None);
    // Rådet i meldingen virker: raden uten (x), vist med øyet, er linjen.
    eval(&mut s, 9, "l: x = 3");
    assert!(matches!(s.cas_show(9, true), CasResult::Ok { .. }));
    assert!(s.cas_rows()[8].shown && s.cas_rows()[8].object.is_some());
    // I rommet er x = 3 et plan, ingen loddrett linje: raden står som før.
    let mut space = Session::new();
    space.set_surface(setika_api::SurfaceKind::Space);
    assert_eq!(error(eval(&mut space, 1, "m(x) := x = 3")), None);
}

/// #12 (b): `Midtnormal(A, B)` er en linjefunksjon som `Linje(A, B)`, eksakt og fulgt når punktene
/// flyttes. `Parallell` og `Vinkelrett` med en funksjon, og en linje i rommet, sier hva som er galt
/// i stedet for `cas.notPoint`.
#[test]
fn a_perpendicular_bisector_is_a_line_function() {
    let mut s = Session::new();
    let error = |row: setika_api::CasRowDto| row.error.map(|e| e.code);
    let text = |row: &setika_api::CasRowDto| row.output.as_ref().map(|o| o.text.clone());
    eval(&mut s, 1, "A := (1, 2)");
    eval(&mut s, 2, "B := (3, 6)");
    eval(&mut s, 3, "D := (0, 4)");
    assert_eq!(
        text(&eval(&mut s, 4, "h(x) := Midtnormal(A, B)")).as_deref(),
        Some("h(x) = 5 - x/2")
    );
    assert_eq!(text(&eval(&mut s, 5, "h(1)")).as_deref(), Some("9/2"));
    let function = eval(&mut s, 6, "w(x) := Parallell(h, D)").error.expect("w er ingen linje");
    assert_eq!(function.code, "row.lineOfFunction");
    assert_eq!(
        function.message,
        "«h» er en funksjon, ikke en linje. Parallell trenger en linje, som l := Linje(A, B)."
    );
    assert_eq!(
        error(eval(&mut s, 7, "u(x) := Vinkelrett(h, D)")).as_deref(),
        Some("row.lineOfFunction")
    );
    // Et linjeobjekt laget som midtnormal gir eksakt stigning.
    eval(&mut s, 8, "g := Midtnormal(A, B)");
    assert_eq!(
        text(&eval(&mut s, 9, "v(x) := Parallell(g, D)")).as_deref(),
        Some("v(x) = 4 - x/2")
    );
    assert_eq!(
        text(&eval(&mut s, 10, "t(x) := Vinkelrett(g, D)")).as_deref(),
        Some("t(x) = 2*x + 4")
    );
    // Funksjonene følger punktene.
    let b = s.cas_rows()[1].object.expect("raden eier B");
    assert!(s.move_point(b, 1.0, 6.0, 0.01, None));
    assert_eq!(text(&s.cas_rows()[3]).as_deref(), Some("h(x) = 4"));
    assert_eq!(text(&s.cas_rows()[8]).as_deref(), Some("v(x) = 4"));
    // Vannrett AB gir en loddrett midtnormal, og like punkter ingen linje.
    assert_eq!(
        error(eval(&mut s, 11, "k(x) := Midtnormal((0, 0), (2, 0))")).as_deref(),
        Some("row.verticalLine")
    );
    assert_eq!(
        error(eval(&mut s, 12, "n(x) := Midtnormal(A, A)")).as_deref(),
        Some("space.linePoints")
    );
    // Omskrevet til en linje svarer w, og slettet h gir w som ukjent navn.
    assert_eq!(text(&eval(&mut s, 6, "w(x) := Parallell(g, D)")).as_deref(), Some("w(x) = 4"));
    assert!(s.cas_delete(4));
    let u = s.cas_rows()[5].clone();
    assert_eq!(u.input, "u(x) := Vinkelrett(h, D)");
    assert_eq!(error(u).as_deref(), Some("unknownName"));
}

/// #12 (b): en linje i rommet er ingen funksjon av x.
#[test]
fn a_line_in_space_is_no_function() {
    let mut s = Session::new();
    s.set_surface(setika_api::SurfaceKind::Space);
    eval(&mut s, 1, "A := (1, 2, 3)");
    eval(&mut s, 2, "B := (3, 6, 1)");
    let error = eval(&mut s, 3, "l(x) := Linje(A, B)").error.expect("ingen funksjon");
    assert_eq!(error.code, "row.spaceLineFunction");
    assert!(error.message.contains("l := Linje(A, B)"), "{}", error.message);
    assert!(eval(&mut s, 3, "l := Linje(A, B)").error.is_none());
}

/// Vinkelrett på en loddrett linje er vannrett, også når linjen ikke har endelig stigning,
/// og funksjonen følger punktene linjen går gjennom. Parallell med en loddrett linje er loddrett.
#[test]
fn a_line_perpendicular_to_a_vertical_line_is_horizontal() {
    let mut s = Session::new();
    let text = |row: &setika_api::CasRowDto| row.output.as_ref().map(|o| o.text.clone());
    let error = |row: setika_api::CasRowDto| row.error.map(|e| e.code);
    eval(&mut s, 1, "g := Linje((1, 0), (1, 3))");
    assert_eq!(
        text(&eval(&mut s, 2, "p(x) := Vinkelrett(g, (2, 4))")).as_deref(),
        Some("p(x) = 4")
    );
    eval(&mut s, 3, "A := (1, 0)");
    eval(&mut s, 4, "B := (1, 3)");
    eval(&mut s, 5, "h := Linje(A, B)");
    assert_eq!(
        text(&eval(&mut s, 6, "r(x) := Vinkelrett(h, (2, 4))")).as_deref(),
        Some("r(x) = 4")
    );
    assert_eq!(
        error(eval(&mut s, 7, "q(x) := Parallell(h, (2, 4))")).as_deref(),
        Some("row.verticalLine")
    );
    let b = s.cas_rows()[3].object.expect("raden eier B");
    assert!(s.move_point(b, 3.0, 2.0, 0.01, None));
    assert_eq!(text(&s.cas_rows()[5]).as_deref(), Some("r(x) = 6 - x"));
    // En loddrett linje som ikke er laget av to punkter, har ingen stigning å regne med.
    eval(&mut s, 8, "C := (0, 1)");
    eval(&mut s, 9, "D := (2, 1)");
    eval(&mut s, 10, "m := Midtnormal(C, D)");
    assert_eq!(
        text(&eval(&mut s, 11, "t(x) := Vinkelrett(m, (2, 4))")).as_deref(),
        Some("t(x) = 4")
    );
    assert_eq!(
        error(eval(&mut s, 12, "u(x) := Parallell(m, (2, 4))")).as_deref(),
        Some("row.verticalLine")
    );
    let d = s.cas_rows()[8].object.expect("raden eier D");
    assert!(s.move_point(d, 2.0, 3.0, 0.01, None));
    assert_eq!(text(&s.cas_rows()[10]).as_deref(), Some("t(x) = x + 2"));
}

/// T36: en likningsrad for et kjeglesnitt svarer på standardform (sentrum og radius) til eleven
/// velger generell form, med navnet foran når raden har et.
#[test]
fn a_conic_row_answers_in_standard_form_until_general_is_chosen() {
    let mut s = Session::new();
    let text = |row: &setika_api::CasRowDto| row.output.as_ref().map(|o| o.text.clone());
    let row = eval(&mut s, 1, "c: (x-2)^2+(y+1)^2=9");
    assert_eq!(text(&row).as_deref(), Some("c: (x - 2)^2 + (y + 1)^2 = 9"));
    let row = eval(&mut s, 2, "x^2 + y^2 - 4x + 2y = 4");
    assert_eq!(text(&row).as_deref(), Some("d: (x - 2)^2 + (y + 1)^2 = 9"));
    let row = eval(&mut s, 3, "e1: 4x^2 + 9y^2 - 16x + 18y - 11 = 0");
    assert_eq!(text(&row).as_deref(), Some("e1: (x - 2)^2/9 + (y + 1)^2/4 = 1"));
    let id = s.cas_rows()[0].object.expect("raden eier kjeglesnittet");
    assert!(s.conic_form(id, true));
    assert_eq!(text(&s.cas_rows()[0]).as_deref(), Some("c: x^2 + y^2 - 4x + 2y - 4 = 0"));
    // Desimaltall i raden gir desimaltall, med ≈ når avrundingen endrer et tall; uten eksakt form
    // står desimalformen med ≈ på den valgte formen (R1, R5).
    let row = eval(&mut s, 4, "a2: (x-1.5)^2 + (y+0.25)^2 = 2");
    assert_eq!(text(&row).as_deref(), Some("a2: (x - 1.5)^2 + (y + 0.25)^2 = 2"));
    assert_eq!(row.result[0].sign, setika_api::ResultSign::Gives);
    let row = eval(&mut s, 6, "b1: 3.0x^2 + 3y^2 = 1");
    assert_eq!(text(&row).as_deref(), Some("b1: x^2 + y^2 = 0.3333333333"));
    assert_eq!(row.result[0].sign, setika_api::ResultSign::Approx);
    let row = eval(&mut s, 7, "x^2 + y^2 - 2sqrt(2)x = 7");
    assert_eq!(row.result[0].sign, setika_api::ResultSign::Approx);
    assert!(text(&row).is_some_and(|t| t.contains("(x - 1.414213562)^2 + y^2 = 9")), "{row:?}");
    let row = eval(&mut s, 5, "a1: (x - sqrt(2))^2 + (y+1)^2 = 9");
    assert_eq!(row.result[0].sign, setika_api::ResultSign::Approx);
    assert_eq!(text(&row).as_deref(), Some("a1: (x - 1.414213562)^2 + (y + 1)^2 = 9"));
    assert!(s.conic_form(row.object.expect("objekt"), true));
    let line = &s.cas_rows()[4].result[0];
    assert_eq!(line.sign, setika_api::ResultSign::Approx, "{line:?}");
    assert!(line.value.text.starts_with("a1: x^2 + y^2 - 2.828"), "{line:?}");
}

/// T34: `$1` til et deloppgavemerke sier at raden er et merke uten verdi.
#[test]
fn a_reference_to_a_subtask_marker_says_so() {
    let mut s = Session::new();
    assert!(matches!(s.cas_eval(1, "a)", CasMode::Exact), CasResult::Ok { .. }));
    let row = match s.cas_eval(2, "Løs($1)", CasMode::Exact) {
        CasResult::Ok { row } => *row,
        other => panic!("{other:?}"),
    };
    let error = row.error.expect("feil");
    assert_eq!(error.code, "cas.rowIsSubtaskMarker");
    assert_eq!(error.message, "Rad 1 er deloppgavemerket a) og har ingen verdi.");
    let code = match s.cas_eval(3, "#1 + 1", CasMode::Exact) {
        CasResult::Error { error, .. } => Some(error.code),
        CasResult::Ok { row } => row.error.map(|e| e.code),
    };
    assert_eq!(code.as_deref(), Some("cas.rowIsSubtaskMarker"));
}
