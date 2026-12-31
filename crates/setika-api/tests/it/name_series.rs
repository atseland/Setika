//! Navnene motoren gir (D363, #275): de følger radene slik de står, viker for elevens, og en rad som
//! skrives om til noe med en annen navnerekke, gir alltid et svar.

use setika_api::{CasMode, CasRowDto, ObjectPatch, Session, SurfaceKind};

use crate::edited_as_fresh::{differences, fresh, reopened};
use SurfaceKind::{Plane, Space};

fn put(s: &mut Session, row: usize, text: &str) {
    let _ = s.cas_eval(row, text, CasMode::Exact);
}

/// Navnene på objektene i figuren, sortert.
fn names(s: &Session) -> Vec<String> {
    let mut names: Vec<String> = s.objects().into_iter().filter_map(|o| o.name).collect();
    names.sort();
    names
}

/// Punktene radene bygger på, og rader uten navn, ett eller flere for hver navnerekke.
const PLANE: (&[&str], &[&str]) = (
    &["A := (0, 0)", "B := (4, 0)", "C := (4, 3)", "D := (0, 5)", "F := (-1, 2)"],
    &[
        "Mangekant(A, B, C)",
        "Mangekant(A, B, C, D)",
        "Mangekant(A, B, C, D, F)",
        "Mangekant(A, B, F)",
        "RegulærMangekant(A, B, 3)",
        "RegulærMangekant(A, B, 5)",
        "(1, 2)",
        "Linjestykke(A, C)",
        "Linje(A, C)",
        "Sirkel(A, 2)",
        "x^2 + y^2 = 5",
        "y > x + 1",
        "x*y = 1 + y^3",
        "Vektor(A, B)",
        "Sirkelbue(A, B, C)",
        "Sektor(A, B, C)",
        "Kurve((t, t^2), t, 0, 1)",
        "Polylinje(A, B, C)",
        "Histogram({0, 10, 20}; {3, 4})",
        "Boksplott(1, 1, {1, 2, 3, 4})",
        "Speil(A, y = x)",
        "Skjæring(Sirkel(A, 2), y = x)",
        "3",
        "q*A",
    ],
);

const SPACE: (&[&str], &[&str]) = (
    &["A := (0, 0, 0)", "B := (4, 0, 0)", "C := (4, 3, 0)", "D := (0, 5, 0)"],
    &[
        "Mangekant(A, B, C)",
        "Mangekant(A, B, C, D)",
        "(1, 2, 3)",
        "Linjestykke(A, C)",
        "Linje(A, C)",
        "Kule(A, 2)",
        "x + y + z = 1",
        "Sirkel(A, 2, [0, 0, 1])",
        "Vektor(A, B)",
        "Sylinder(A, (0, 0, 2), 1)",
        "Kurve((t, t^2, t), t, 0, 1)",
        "Skjæring(Kule(A, 2), z = 1)",
        "3",
    ],
);

/// Hver rad skrevet om til hver av de andre og tilbake, med et objekt til av samme slag under, gir
/// navnene et nytt dokument gir, også etter angre og gjør om. Før sluttet søket etter et navn aldri
/// når en trekant ble en firkant (#275).
fn every_change(surface: SurfaceKind, (points, texts): (&[&str], &[&str]), part: usize) {
    let rows = |text| points.iter().copied().chain([text]).collect::<Vec<&str>>();
    let at = points.len() + 1;
    let new: Vec<Session> = texts.iter().map(|t| fresh(surface, &rows(t))).collect();
    let mut found = Vec::new();
    for (i, from) in texts.iter().enumerate().filter(|(i, _)| i % 3 == part) {
        let mut s = fresh(surface, &rows(from));
        for (j, to) in texts.iter().enumerate().filter(|(j, _)| *j != i) {
            put(&mut s, at, to);
            found.extend(differences(&format!("{from} til {to}"), &s, &new[j]));
            put(&mut s, at, from);
            found.extend(differences(&format!("{from} til {to} og tilbake"), &s, &new[i]));
            assert!(s.undo());
            found.extend(differences(&format!("{from} til {to}, angret"), &s, &new[j]));
            assert!(s.redo());
            found.extend(differences(&format!("{from} til {to}, gjort om"), &s, &new[i]));
        }
    }
    assert!(found.is_empty(), "{} forskjeller:\n{}", found.len(), found.join("\n"));
}

#[test]
fn every_change_in_the_plane_gives_the_names_of_a_new_document() {
    every_change(Plane, PLANE, 0);
}

#[test]
fn every_change_in_the_plane_gives_the_names_of_a_new_document_2() {
    every_change(Plane, PLANE, 1);
}

#[test]
fn every_change_in_the_plane_gives_the_names_of_a_new_document_3() {
    every_change(Plane, PLANE, 2);
}

#[test]
fn every_change_in_space_gives_the_names_of_a_new_document() {
    (0..3).for_each(|part| every_change(Space, SPACE, part));
}

const TRIANGLE: [&str; 4] = ["A := (0, 0)", "B := (4, 0)", "C := (0, 3)", "Mangekant(A, B, C)"];

/// Siden i en trekant fikk bokstaven av motoren, så et navn eleven skriver, går foran (D363, #275).
/// Siden får neste navn i sin egen rekke, som når trekanten er skrevet etterpå.
#[test]
fn a_side_gives_way_to_a_name_the_student_writes() {
    for (text, value) in [("a := 3", "a + 1"), ("a(x) := 3x", "a(1) + 1"), ("a := {4}", "a")] {
        let mut s = fresh(Plane, &TRIANGLE);
        let side = s.objects().into_iter().find(|o| o.name.as_deref() == Some("a")).unwrap().id;
        put(&mut s, 5, text);
        put(&mut s, 6, value);
        let rows = s.cas_rows();
        assert!(rows[4].error.is_none() && rows[5].error.is_none(), "{text}: {:?}", rows[4]);
        let named = s.objects().into_iter().find(|o| o.id == side).unwrap().name;
        assert_eq!(named.as_deref(), Some("a_1"), "{text}");
        let before = [text, TRIANGLE[0], TRIANGLE[1], TRIANGLE[2], TRIANGLE[3]];
        assert!(names(&fresh(Plane, &before)).contains(&"a_1".to_owned()), "{text}");
        // Angre gir siden navnet tilbake, og lagring tar med at det er motorens.
        assert!(s.undo() && s.undo());
        assert_eq!(names(&s), names(&fresh(Plane, &TRIANGLE)), "{text}, angret");
        let mut s = reopened(&s, Plane);
        put(&mut s, 5, text);
        assert!(s.cas_rows()[4].error.is_none(), "{text}, åpnet");
    }
    // Alle sidene og trekanten selv.
    let mut s = fresh(Plane, &TRIANGLE);
    for (i, text) in ["a := 3", "b := 4", "c := 5", "trekant1 := 6"].iter().enumerate() {
        put(&mut s, 5 + i, text);
        assert!(s.cas_rows()[4 + i].error.is_none(), "{text}");
    }
    assert_eq!(names(&s), ["A", "B", "C", "a_1", "b_1", "c_1", "trekant2"]);
    // Skrives raden om, er navnet sidens igjen.
    let mut s = fresh(Plane, &TRIANGLE);
    put(&mut s, 5, "a := 3");
    put(&mut s, 5, "q := 3");
    assert!(names(&s).contains(&"a".to_owned()), "{:?}", names(&s));
}

/// Bruker en annen rad siden, står navnet: den raden ville ellers byttet betydning uten at eleven
/// gjorde noe med den. Feilen sier at navnet er sidens, og i hvilken rad (#275).
#[test]
fn a_side_another_row_uses_keeps_its_name() {
    for used in ["a + 1", "Lengde(a)", "Midtpunkt(a)", "M := Midtpunkt(a)"] {
        let mut s = fresh(Plane, &TRIANGLE);
        put(&mut s, 5, used);
        let before: Vec<CasRowDto> = s.cas_rows();
        put(&mut s, 6, "a := 3");
        let rows = s.cas_rows();
        let error = rows[5].error.as_ref().unwrap();
        assert_eq!(error.code, "cas.sideName", "{used}");
        assert_eq!(serde_json::to_value(error).unwrap()["params"]["row"], "4", "{used}");
        assert_eq!(rows[4], before[4], "{used}");
        // Er raden som bruker siden borte, viker navnet.
        assert!(s.cas_delete(5));
        put(&mut s, 5, "a := 3");
        assert!(s.cas_rows()[4].error.is_none(), "{used}, slettet");
    }
}

/// Tar en rad over navnet til et objekt andre rader bygger på, følger de den nye raden, men fargen
/// hører til raden som mistet navnet: den nye får fargen til et nytt objekt, og den gamle raden sin
/// egen tilbake når navnet er ledig (#275).
#[test]
fn the_colour_stays_with_the_row_that_lost_the_name() {
    const OWN: &str = "#123456";
    let colour = |s: &Session, row: usize| {
        let id = s.cas_rows()[row - 1].object?;
        s.objects().into_iter().find(|o| o.id == id).map(|o| (o.color, o.visible))
    };
    for (surface, over, own, users) in [
        (Plane, "A := (5, 5)", "A := (1, 2)", ["B := (3, 4)", "Linje(A, B)"]),
        (Plane, "f(x) := x^2", "f(x) := x^3", ["k := 2", "g(x) := f(x) + k"]),
        (Plane, "c := Sirkel((0, 0), 1)", "c := Sirkel((0, 0), 2)", ["1", "Sentrum(c)"]),
        (Space, "A := (5, 5, 1)", "A := (1, 2, 3)", ["B := (3, 4, 0)", "Linje(A, B)"]),
    ] {
        for visible in [true, false] {
            for save in [false, true] {
                let mut s = fresh(surface, &["1", own, users[0], users[1]]);
                let id = s.cas_rows()[1].object.expect(own);
                let patch = ObjectPatch {
                    color: Some(OWN.into()),
                    visible: Some(visible),
                    ..ObjectPatch::default()
                };
                s.update_objects(&[id], &patch);
                put(&mut s, 1, over);
                let want = colour(&fresh(surface, &[over, own, users[0], users[1]]), 1);
                assert_eq!(colour(&s, 1), want, "{over}");
                assert_eq!(s.cas_rows()[1].object, None, "{own}");
                if save {
                    s = reopened(&s, surface);
                }
                put(&mut s, 1, "1");
                assert_eq!(colour(&s, 2), Some((OWN.into(), visible)), "{own}, lagret: {save}");
                assert!(s.cas_rows()[3].error.is_none(), "{:?}", s.cas_rows()[3]);
                assert!(s.undo());
                assert_eq!(colour(&s, 1), want, "{over}, angret");
                // Slettet i stedet for skrevet om.
                assert!(s.cas_delete(1));
                assert_eq!(colour(&s, 1), Some((OWN.into(), visible)), "{own}, slettet");
            }
        }
    }
}
