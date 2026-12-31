//! Figurkommandoer skrevet rett inn i en annen, og det de er bygget av: svaret er det samme som med
//! navn, eksakt når tallene er det, eller en feil som sier hva som mangler (#272).

use crate::common::{after, code, id, put, put_at, session_on, ten_digits};
use setika_api::{CasRowDto, Param, ResultSign, Session, SurfaceKind};

fn rows(texts: &[&str]) -> Session {
    let mut s = ten_digits();
    for text in texts {
        put(&mut s, text);
    }
    s
}

/// Linjene raden viser, med `=` eller `≈`, skilt med ` | `.
fn lines(row: &CasRowDto) -> String {
    let line = |l: &setika_api::ResultLine| {
        let sign = if l.sign == ResultSign::Approx { "≈" } else { "=" };
        format!("{sign} {}", l.value.text)
    };
    row.result.iter().map(line).collect::<Vec<_>>().join(" | ")
}

fn reopened(s: &Session) -> Session {
    let mut opened = ten_digits();
    opened.load_document(&s.to_document().expect("lagres")).expect("åpnes");
    opened
}

/// Kommandoen raden sier kan ha flere løsninger.
fn several(row: &CasRowDto) -> Option<&str> {
    let Param::Message(reason) = row.error.as_ref()?.params.get("reason")? else { return None };
    let Param::Text(name) = reason.params.get("name")? else { return None };
    (reason.code == "geo.nestedAmbiguous").then_some(name)
}

const CIRCLE: [&str; 2] = ["c := Sirkel((0, 0), 5)", "P := (4, 3)"];

#[test]
fn a_named_sector_shows_its_area() {
    let sector = "S := Sektor((0, 0), (5, 0), (0, 5))";
    let mut s = rows(&[sector, "Areal(S)", "S + 1"]);
    assert_eq!(lines(&s.cas_rows()[0]), "= S = 25*π/4 | = S ≈ 19.63495408");
    assert_eq!(lines(&s.cas_rows()[1]), "= 25*π/4");
    put_at(&mut s, 1, "S := Sektor((0, 0), (2, 0), (0, 2))");
    assert_eq!(lines(&s.cas_rows()[0]), "= S = π | = S ≈ 3.141592654");
    assert_eq!(lines(&reopened(&s).cas_rows()[0]), "= S = π | = S ≈ 3.141592654");
    assert!(s.undo());
    assert_eq!(lines(&s.cas_rows()[1]), "= 25*π/4");
    assert!(s.cas_delete(1));
    assert_eq!(code(&s.cas_rows()[0]), Some("unknownName"));
}

/// Vinkelen mellom linjestykker og stråler er ikke entydig, på begge flatene og skrevet rett inn.
#[test]
fn the_angle_between_pieces_says_what_to_write() {
    let before = ["s := Linjestykke((0, 0), (4, 0))", "t := Linjestykke((0, 0), (3, 3))"];
    for row in [
        "Vinkel(s, t)",
        "v := Vinkel(s, t)",
        "Vinkel(Linjestykke((0, 0), (4, 0)), t)",
        "Vinkel(Stråle((0, 0), (4, 0)), s)",
    ] {
        assert_eq!(code(&after(&before, row)), Some("geo.angleOfPieces"), "{row}");
    }
    let mut s = session_on(SurfaceKind::Space);
    for text in ["s := Linjestykke((0, 0, 0), (4, 0, 0))", "t := Linjestykke((0, 0, 0), (0, 3, 3))"]
    {
        put(&mut s, text);
    }
    assert_eq!(code(&put(&mut s, "Vinkel(s, t)")), Some("geo.angleOfPieces"));
    // Når den ene blir en hel linje, svarer raden.
    let mut s = rows(&[before[0], before[1], "Vinkel(s, t)"]);
    put_at(&mut s, 1, "s := Linje((0, 0), (4, 0))");
    assert_eq!(lines(&s.cas_rows()[2]), "= α = 45°");
}

#[test]
fn a_named_point_at_a_distance_is_exact() {
    let mut s = rows(&["A := (1, 1)", "B := PunktIAvstand(A, 2, 30°)", "x(B)", "Avstand(A, B)"]);
    assert_eq!(lines(&s.cas_rows()[1]), "= (1 + sqrt(3), 2)");
    assert_eq!(lines(&s.cas_rows()[2]), "= 1 + sqrt(3)");
    assert_eq!(lines(&s.cas_rows()[3]), "= 2");
    assert_eq!(lines(&reopened(&s).cas_rows()[2]), "= 1 + sqrt(3)");
    put_at(&mut s, 2, "B := PunktIAvstand(A, 2, 90°)");
    assert_eq!(lines(&s.cas_rows()[2]), "= 1");
    put_at(&mut s, 2, "B := PunktIAvstand(A, 2, 22.5°)");
    assert!(lines(&s.cas_rows()[1]).starts_with('≈'), "{}", lines(&s.cas_rows()[1]));
    assert!(s.undo());
    assert_eq!(lines(&s.cas_rows()[1]), "= (1, 3)");
    // Et punkt som er dratt til en annen vinkel, står aldri med den gamle.
    s.drag_object(id(&s, "B"), 1.0, -0.7, 1);
    let shown = lines(&s.cas_rows()[2]);
    assert!(shown.starts_with('≈'), "{shown}");
}

#[test]
fn a_tangent_written_inline_answers_as_with_a_name() {
    for (row, answer) in [
        ("Stigning(Tangent(P, c))", "= -4/3"),
        ("Skjæring(Tangent(P, c), y = 0)", "= A = (25/4, 0)"),
        ("Skjæring(Tangent((7, 1), c, 1), c)", "= A = (4, -3)"),
    ] {
        assert_eq!(lines(&after(&CIRCLE, row)), answer, "{row}");
    }
    // To tangenter: raden sier at den ene må velges.
    for row in [
        "Stigning(Tangent((7, 1), c))",
        "2*Stigning(Tangent((7, 1), c))",
        "Skjæring(Tangent((7, 1), c), c)",
        "Parallell((0, 0), Tangent((7, 1), c))",
        "Midtpunkt((0, 0), Skjæring(Tangent((7, 1), c), y = 0))",
        "Avstand((0, 0), Tangent((7, 1), c))",
        "x(Skjæring(Tangent((7, 1), c), y = 0))",
    ] {
        assert_eq!(several(&after(&CIRCLE, row)), Some("Tangent"), "{row}");
    }
    // Til en graf blir punktet stående uten verdi, og får den når det bare er én tangent.
    let mut s = rows(&["f(x) := x^2", "Q := (1, -3)", "Skjæring(Tangent(Q, f), y = 0)"]);
    let note = |s: &Session| s.cas_rows()[2].note.clone().map(|n| n.code);
    assert_eq!(note(&s).as_deref(), Some("geo.invalidExpression"));
    put_at(&mut s, 2, "Q := (1, 1)");
    assert_eq!((note(&s), lines(&s.cas_rows()[2])), (None, "= A = (0.5, 0)".to_owned()));

    let mut s = rows(&[CIRCLE[0], CIRCLE[1], "Stigning(Tangent(P, c))"]);
    put_at(&mut s, 2, "P := (7, 1)");
    assert_eq!(several(&s.cas_rows()[2]), Some("Tangent"));
    put_at(&mut s, 2, "P := (0, 5)");
    assert_eq!(lines(&s.cas_rows()[2]), "= 0");
}

#[test]
fn a_point_on_a_written_graph_is_exact() {
    for (row, answer) in [
        ("PunktPå(x^2, 3)", "= A = (3, 9)"),
        ("PunktPå(x^3 - x, 0)", "= A = (0, 0)"),
        ("P := PunktPå(x^2 + 1, 1/3)", "= (1/3, 10/9)"),
    ] {
        assert_eq!(lines(&after(&[], row)), answer, "{row}");
    }
    let mut s = rows(&["f(x) := x^3 + x^2 + 2/9", "P := PunktPå(f, 1/3)", "y(P)"]);
    assert_eq!(lines(&s.cas_rows()[1]), "= (1/3, 10/27)");
    assert_eq!(lines(&reopened(&s).cas_rows()[2]), "= 10/27");
    put_at(&mut s, 1, "f(x) := x^2");
    assert_eq!(lines(&s.cas_rows()[2]), "= 1/9");
    put_at(&mut s, 1, "f(x) := sin(x)");
    assert!(lines(&s.cas_rows()[1]).starts_with('≈'));
    put_at(&mut s, 1, "f(x) := x^2");
    // Et dratt punkt er ikke lenger det skrevne.
    s.drag_object(id(&s, "P"), 2.0, 0.0, 1);
    assert_eq!(lines(&s.cas_rows()[2]), "≈ 5.444444444");
}
