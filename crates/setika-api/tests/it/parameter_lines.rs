//! Parameterframstillingen til en linje, skrevet som likning eller som `P + t*v` (D402): linjen den
//! gir, og det som ikke er en linje.

use crate::common::{code, put, put_at, session_on};
use SurfaceKind::{Plane, Space};
use setika_api::{CasRowDto, ObjectKind, ResultSign, Session, SurfaceKind, ValueDto};

fn with(surface: SurfaceKind, rows: &[&str]) -> Session {
    let mut s = session_on(surface);
    for text in rows {
        put(&mut s, text);
    }
    s
}

/// Feilen, eller det raden svarer med tegnet foran.
fn told(row: &CasRowDto) -> String {
    if let Some(code) = code(row) {
        return code.to_owned();
    }
    let line = row.result.first().expect("et svar");
    let sign = match line.sign {
        ResultSign::Approx => "≈",
        ResultSign::Equals => "=",
        _ => "→",
    };
    format!("{sign} {}", line.value.text)
}

fn note(row: &CasRowDto) -> Option<&str> {
    row.note.as_ref().map(|n| n.code.as_str())
}

fn lines(s: &Session) -> usize {
    let is_line = |k: ObjectKind| matches!(k, ObjectKind::Line | ObjectKind::Line3);
    s.objects().iter().filter(|o| is_line(o.kind)).count()
}

/// Feilen når raden ikke kan leses, med det rettede forslaget.
fn refused(surface: SurfaceKind, text: &str) -> (String, String) {
    use setika_api::{CasMode, CasResult};
    match session_on(surface).cas_eval(1, text, CasMode::Exact) {
        CasResult::Error { error, .. } => {
            let suggestion = match error.params.get("suggestion") {
                Some(setika_expr::Param::Text(text)) => text.clone(),
                _ => String::new(),
            };
            (error.code, suggestion)
        }
        CasResult::Ok { .. } => panic!("{text} ga ingen feil"),
    }
}

#[test]
fn every_way_to_write_the_line_in_space_gives_the_same_line() {
    for text in [
        "l: (1,2,3) + t*[1,3,1]",
        "l: (x,y,z) = (1,2,3) + t*[1,3,1]",
        "l: [x,y,z] = [1,2,3] + t*[1,3,1]",
        "l: X = (1,2,3) + t*[1,3,1]",
        "l: (x,y,z) = (1+t, 2+3t, 3+t)",
        "l: {x=1+t, y=2+3t, z=3+t}",
        "l: {z=3+t, x=1+t, y=2+3t}",
        "l := {x=1+t, y=2+3t, z=3+t}",
        "l := (x,y,z) = (1,2,3) + t*[1,3,1]",
        // Uten navn får linjen et navn av appen.
        "(x,y,z) = (1,2,3) + t*[1,3,1]",
        "{x=1+t, y=2+3t, z=3+t}",
    ] {
        let mut s = session_on(Space);
        let row = put(&mut s, text);
        assert_eq!(told(&row), "→ l = (1, 2, 3) + t·[1, 3, 1]", "{text}");
        assert!(row.shown, "{text}");
        assert_eq!(lines(&s), 1, "{text}");
        assert_eq!(told(&put(&mut s, "Skjæring(l, z = 5)")), "→ A = (3, 8, 5)", "{text}");
        assert_eq!(told(&put(&mut s, "Avstand((0,0,0), l)")), "= 3*sqrt(66)/11", "{text}");
        assert_eq!(told(&put(&mut s, "Vinkel(l, z = 0)")), "→ α ≈ 17.548°", "{text}");
    }
}

#[test]
fn every_way_to_write_the_line_in_the_plane_gives_the_same_line() {
    for text in [
        "l: (1,2) + t*[1,3]",
        "l: (x,y) = (1,2) + t*[1,3]",
        "l: [x,y] = [1,2] + t*[1,3]",
        "l: X = (1,2) + t*[1,3]",
        "l: {x=1+t, y=2+3t}",
        "l := {y=2+3t, x=1+t}",
        "(x,y) = (1+t, 2+3t)",
        "{x=1+t, y=2+3t}",
    ] {
        let mut s = session_on(Plane);
        let row = put(&mut s, text);
        assert_eq!(told(&row), "→ l: y = 3*x - 1", "{text}");
        assert!(row.shown, "{text}");
        assert_eq!(lines(&s), 1, "{text}");
        assert_eq!(told(&put(&mut s, "Skjæring(l, y = 0)")), "→ A = (1/3, 0)", "{text}");
        assert_eq!(told(&put(&mut s, "Avstand((0,0), l)")), "= sqrt(10)/10", "{text}");
    }
    // Loddrett og vannrett.
    let mut s = session_on(Plane);
    assert_eq!(told(&put(&mut s, "l: (x,y) = (1,2) + t*[0,3]")), "→ l: x = 1");
    assert_eq!(told(&put(&mut s, "m: {x=1+t, y=2}")), "→ m: y = 2");
}

/// Parameteren kan hete hva som helst, og svaret bruker navnet eleven skrev.
#[test]
fn the_parameter_has_the_name_the_student_gave_it() {
    let mut s = session_on(Space);
    assert_eq!(told(&put(&mut s, "l: X = (1,2,3) + λ*[1,3,1]")), "→ l = (1, 2, 3) + λ·[1, 3, 1]");
    // `X` er punktene på linjen og ikke et navn, så den kan stå i flere rader.
    assert_eq!(told(&put(&mut s, "m: X = (0,0,0) + s*[1,3,1]")), "→ m = (0, 0, 0) + s·[1, 3, 1]");
    // Uten kolon er det første navnet navnet på linjen, som i `a = (1,2) + t*[1,1]`.
    assert_eq!(told(&put(&mut s, "X = (0,1,0) + s*[1,0,1]")), "→ X = (0, 1, 0) + s·[1, 0, 1]");
}

#[test]
fn the_point_and_the_direction_are_exact_and_written_decimals_stay_decimals() {
    let points = ["A := (1/3,2,sqrt(2))", "B := (0,1,1/7)", "v := [1,3,1]", "a := 1/3"];
    for (text, want) in [
        ("l: X = A + t/2*v", "→ l = (1/3, 2, sqrt(2)) + t·[1/2, 3/2, 1/2]"),
        ("l: X = A - t*v", "→ l = (1/3, 2, sqrt(2)) + t·[-1, -3, -1]"),
        ("l: X = A + 2t*Vektor(A,B)", "→ l = (1/3, 2, sqrt(2)) + t·[-2/3, -2, 2/7 - 2*sqrt(2)]"),
        ("l: X = B + t*(v + [1,0,0])", "→ l = (0, 1, 1/7) + t·[2, 3, 1]"),
        ("l: {x=a+t, y=2a, z=-t}", "→ l = (1/3, 2/3, 0) + t·[1, 0, -1]"),
        ("l: {x=0.5+t, y=1/3-2t, z=t}", "≈ l = (0.5, 0.333, 0) + t·[1, -2, 1]"),
        ("l: (x,y,z) = (0.5,1,0) + t*[1,1,1]", "→ l = (0.5, 1, 0) + t·[1, 1, 1]"),
    ] {
        assert_eq!(told(&put(&mut with(Space, &points), text)), want, "{text}");
    }
    // Koordinatene til et navngitt punkt er like eksakte i `Linje(…)`.
    let mut s = with(Space, &points);
    let row = put(&mut s, "Linje((x(A)/2,y(A),0), [x(v)/3,1,0])");
    assert_eq!(told(&row), "→ l = (1/6, 2, 0) + t·[1/3, 1, 0]");
    let mut s = with(Plane, &["A := (1/3,2)", "v := [1,3]"]);
    assert_eq!(told(&put(&mut s, "l: X = A + t/2*v")), "→ l: y = 3x + 1");
    assert_eq!(told(&put(&mut s, "m: (x,y) = (0.5,1/3) + t*[1,1]")), "≈ m: y = x - 0.167");
}

/// En definert parameter gir ett punkt. Raden sier det, og blir linjen når navnet er ledig igjen.
#[test]
fn a_defined_parameter_gives_a_point_and_says_so() {
    for (surface, text) in [
        (Space, "l: (1,2,3) + t*[1,3,1]"),
        (Space, "l: (x,y,z) = (1,2,3) + t*[1,3,1]"),
        (Space, "l: {x=1+t, y=2+3t, z=3+t}"),
        (Plane, "l: X = (1,2) + t*[1,3]"),
        (Plane, "l: {x=1+t, y=2+3t}"),
    ] {
        let mut s = with(surface, &["t := 2"]);
        let row = put(&mut s, text);
        assert_eq!((code(&row), note(&row)), (None, Some("row.parameterDefined")), "{text}");
        assert_eq!(lines(&s), 0, "{text}");
        assert!(s.cas_delete(1));
        assert_eq!((lines(&s), note(&s.cas_rows()[0])), (1, None), "{text}");
        // Definert under raden eller med et annet navn: fortsatt en linje.
        put(&mut s, "t := 2");
        assert_eq!((lines(&s), note(&s.cas_rows()[0])), (1, None), "{text}");
    }
    // `P := A + t*v` med en glider er et punkt eleven flytter, og trenger ingen beskjed.
    let mut s = with(Space, &["t := 2"]);
    let row = put(&mut s, "P := (1,2,3) + t*[1,3,1]");
    assert_eq!((told(&row).as_str(), note(&row)), ("→ P = (3, 8, 5)", None));
}

/// To parametre er et plan, og en koordinat som mangler, er ikke null. Ingen av dem blir en linje.
#[test]
fn what_is_not_a_line_does_not_become_one() {
    for (surface, text) in [
        (Space, "l: (x,y,z) = (1,2,3) + s*[1,0,0] + t*[0,1,0]"),
        (Space, "l: {x=1+s, y=2+t, z=3}"),
        (Space, "l: {x=1+t, y=2+3t}"),
        (Space, "l: {x=1+t^2, y=2, z=t}"),
        (Space, "l: {x=t^2/t, y=2, z=t}"),
        (Space, "l: {x=t-t, y=2, z=3}"),
        (Space, "l: {x=1, y=2, z=3}"),
        (Space, "l: {x=1+t, x=2, z=3}"),
        (Space, "l: {x=1+t, y=x, z=3}"),
        (Space, "(1,2,3) = (1,2,3) + t*[1,1,1]"),
        (Plane, "l: (x,y) = (1,2) + s*[1,0] + t*[0,1]"),
        (Plane, "{x=cos(t), y=sin(t)}"),
        (Plane, "(x,y) = (1+t^2, t)"),
        (Plane, "l: {x=1+t, y=2, z=3-t}"),
        (Plane, "Løs({x=1+t, y=2+3t, x+y=9})"),
        (Plane, "{x+y=3, x-y=1}"),
        (Plane, "y = 2t + 1"),
    ] {
        let mut s = session_on(surface);
        let row = put(&mut s, text);
        assert_eq!(lines(&s), 0, "{text}: {row:?}");
        assert_eq!(note(&row), None, "{text}");
    }
}

#[test]
fn the_two_sides_must_have_the_same_number_of_coordinates() {
    for (surface, text) in [
        (Space, "l: (x,y,z) = (1,2) + t*[1,3]"),
        (Space, "(x,y) = (1,2,3) + t*[1,3,1]"),
        (Plane, "l: (x,y) = (1,2,3) + t*[1,3,1]"),
    ] {
        assert_eq!(refused(surface, text).0, "row.coordinateCount", "{text}");
    }
}

/// Uten klammer, eller med en definisjonsmengde: feilen har hele raden rettet, og den virker.
#[test]
fn a_comma_that_does_not_fit_shows_what_to_write() {
    for (surface, text, want, suggestion) in [
        (Space, "x=1+t, y=2, z=3-t", "row.parameterBraces", "{x=1+t, y=2, z=3-t}"),
        (Space, "l: x=1+t, y=2, z=3-t", "row.parameterBraces", "l: {x=1+t, y=2, z=3-t}"),
        (Plane, "l: x=1+t, y=2", "row.parameterBraces", "l: {x=1+t, y=2}"),
        (
            Plane,
            "l: (x,y) = (1,2) + t*[1,3], 0<=t<=2",
            "row.parameterDomain",
            "l(t) := (1,2) + t*[1,3], 0<=t<=2",
        ),
        (
            Space,
            "l: {z=3-t, y=2, x=1+t}, t>=0",
            "row.parameterDomain",
            "l(t) := (1+t, 2, 3-t), t>=0",
        ),
        (
            Plane,
            "(1,2) + s*[1,3], 0<=s<=2",
            "row.parameterDomain",
            "r(s) := (1,2) + s*[1,3], 0<=s<=2",
        ),
    ] {
        assert_eq!(refused(surface, text), (want.to_owned(), suggestion.to_owned()), "{text}");
        let mut s = session_on(surface);
        let row = put(&mut s, suggestion);
        assert_eq!(code(&row), None, "{suggestion}");
        assert!(row.shown, "{suggestion}");
    }
    // Annet med komma er en syntaksfeil som før.
    for text in ["x=1, y=2", "(1,2), (3,4)", "x=1+t, y=2, z=3-t"] {
        assert_eq!(refused(Plane, text).0, "parse.unexpected", "{text}");
    }
}

/// Likningen er fortsatt med: `Bytt` setter inn en verdi for parameteren, og `Løs` løser den.
#[test]
fn a_value_for_the_parameter_gives_the_point() {
    let mut s = with(Space, &["l: (x,y,z) = (1,2,3) + t*[1,3,1]"]);
    assert_eq!(told(&put(&mut s, "Bytt(l; t = 2)")), "→ (x, y, z) = (3, 8, 5)");
    assert_eq!(told(&put(&mut s, "Bytt($1; t = 0)")), "→ (x, y, z) = (1, 2, 3)");
    let mut s = with(Plane, &["l: {x=1+t, y=2+3t}"]);
    assert_eq!(told(&put(&mut s, "Bytt(l; t = 2)")), "→ {x = 3, y = 8}");
    // Når raden skrives om, følger radene under.
    put_at(&mut s, 1, "l: {x=t, y=t}");
    assert_eq!(told(&s.cas_rows()[1]), "→ {x = 2, y = 2}");
}

/// Navnet er tatt når en rad over definerer det, også når raden er skrevet med kolon.
#[test]
fn a_name_that_is_taken_is_refused_with_a_colon_too() {
    let mut s = with(Space, &["l := Linje((0,0,0), (1,3,1))"]);
    for text in [
        "l: (1,2,0) + t*[1,1,1]",
        "l: X = (1,2,0) + t*[1,1,1]",
        "l: {x=1+t, y=t, z=0}",
        "l: Kule((0,0,0), 1)",
    ] {
        assert_eq!(told(&put_at(&mut s, 2, text)), "cas.nameTaken", "{text}");
    }
    // Navnet motoren har gitt en rad, viker (D363).
    let mut s = with(Space, &["Linje((0,0,0), (1,3,1))"]);
    assert_eq!(told(&put(&mut s, "l: (1,2,0) + t*[1,1,1]")), "→ l = (1, 2, 0) + t·[1, 1, 1]");
    assert!(told(&s.cas_rows()[0]).starts_with("→ m"), "{}", told(&s.cas_rows()[0]));
    let mut s = with(Plane, &["a := 3"]);
    let row = put(&mut s, "a: 5");
    // «Sjekk i stedet» bytter `=` med `==`, og her er det ingen `=`.
    assert_eq!((told(&row).as_str(), row.can_check), ("cas.nameTaken", false));
    assert_eq!(told(&put(&mut s, "b: 5")), "→ b = 5");
}

/// `==` spør om noe stemmer, og lager aldri en linje.
#[test]
fn a_check_is_not_a_line() {
    for (surface, text, answer) in [
        (Plane, "(x,y) == (1+t,2+3t)", "→ (x, y) = (t + 1, 3*t + 2)"),
        (Plane, "X == (1,2)+t*[1,3]", "→ X == (t + 1, 3*t + 2)"),
        (Plane, "{x == 1+t, y == 2}", "→ {x = t + 1, y = 2}"),
        (Space, "(x,y,z) == (1+t,2,3)", "→ (x, y, z) = (t + 1, 2, 3)"),
    ] {
        let s = with(surface, &[text]);
        assert_eq!((told(&s.cas_rows()[0]).as_str(), lines(&s)), (answer, 0), "{text}");
    }
}

#[test]
fn a_file_with_the_line_opens_with_the_same_answers() {
    for (surface, text, below) in [
        (Space, "l: {x=1+t, y=1/3, z=3+t}", "Skjæring(l, z = 5)"),
        (Plane, "l: X = (1/3,2) + t*[1,3]", "Bytt(l; t = 2)"),
    ] {
        let s = with(surface, &[text, below]);
        let mut opened = session_on(surface);
        opened.load_document(&s.to_document().expect("lagres")).expect("åpnes");
        opened.set_surface(surface);
        let shown = |s: &Session| -> Vec<Option<ValueDto>> {
            s.cas_rows().iter().map(|r| r.output.clone()).collect()
        };
        assert_eq!(shown(&opened), shown(&s), "{text}");
        assert_eq!(lines(&opened), 1, "{text}");
    }
}
