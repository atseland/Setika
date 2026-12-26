//! Et navn på en figur i regningen under (#176, orkestratorens valg 2026-12-26): navnet gir det
//! raden som lager figuren, viste, eller en feil. Et linjestykke er lengden sin, en sirkel og en
//! linje er likningen, og en mangekant eller stråle kan ikke regnes med.

use crate::common::{answer, code, put, put_at, ten_digits};
use setika_api::Session;

fn rows(texts: &[&str]) -> Session {
    let mut s = ten_digits();
    for text in texts {
        put(&mut s, text);
    }
    s
}

fn answer_of(s: &mut Session, text: &str) -> String {
    answer(&put(s, text))
}

#[test]
fn a_named_segment_is_its_length_in_arithmetic() {
    let mut s = rows(&["A = (0, 0)", "B = (3, 4)", "s = Linjestykke(A, B)"]);
    assert_eq!(answer_of(&mut s, "s"), "5");
    assert_eq!(answer_of(&mut s, "s + 1"), "6");
    assert_eq!(answer_of(&mut s, "2s"), "10");
    assert_eq!(answer_of(&mut s, "Lengde(s) + s"), "10");
    // I geometriske kommandoer er navnet fortsatt figuren.
    assert_eq!(answer_of(&mut s, "Midtpunkt(s)"), "C = (3/2, 2)");
    // Også med `:=`.
    let mut s = rows(&["A = (0, 0)", "B = (3, 4)", "s := Linjestykke(A, B)"]);
    assert_eq!(answer_of(&mut s, "s + 1"), "6");
}

#[test]
fn the_length_is_exact_where_the_row_shows_it_exact() {
    let mut s = rows(&["A = (0, 0)", "B = (1, 1)", "s = Linjestykke(A, B)"]);
    assert_eq!(answer_of(&mut s, "s + 1"), "1 + sqrt(2)");
    assert_eq!(answer_of(&mut s, "s^2"), "2");
    // Uten navn får linjestykket et navn fra figuren, som står for det samme.
    let mut s = rows(&["Linjestykke((0, 0), (1, 1))"]);
    assert_eq!(answer_of(&mut s, "a + 1"), "1 + sqrt(2)");
    // Desimaltall i endepunktet gir desimalsvar (D45).
    let mut s = rows(&["A = (0, 0)", "B = (1.5, 2)", "s = Linjestykke(A, B)"]);
    assert_eq!(answer_of(&mut s, "s + 1"), "3.5");
}

#[test]
fn the_length_follows_an_edited_end_point_and_goes_with_the_row() {
    let mut s = rows(&["A = (0, 0)", "B = (3, 4)", "s = Linjestykke(A, B)", "s + 1"]);
    put_at(&mut s, 2, "B = (6, 8)");
    assert_eq!(answer(&s.cas_rows()[3]), "11");
    assert!(s.cas_delete(3));
    // Raden som definerte `s`, er borte: `s` er en ukjent igjen.
    assert_eq!(answer(&s.cas_rows()[2]), "s + 1");
}

#[test]
fn a_circle_and_a_line_are_their_equations() {
    let mut s = rows(&["A = (0, 0)", "B = (3, 4)", "k = Sirkel(A, 2)", "l = Linje(A, B)"]);
    assert_eq!(answer_of(&mut s, "k"), "x^2 + y^2 = 4");
    assert_eq!(code(&put(&mut s, "k + 1")), Some("cas.notRelation"));
    assert_eq!(answer_of(&mut s, "l"), "y = 4*x/3");
    assert_eq!(code(&put(&mut s, "l + 1")), Some("cas.notRelation"));
    // Uten navn i raden har figuren gitt navnet, med samme svar.
    let mut s = rows(&["A = (0, 0)", "Sirkel(A, 2)"]);
    assert_eq!(answer_of(&mut s, "c"), "x^2 + y^2 = 4");
    assert_eq!(code(&put(&mut s, "c + 1")), Some("cas.notRelation"));
}

#[test]
fn a_figure_without_one_number_cannot_be_used_in_arithmetic() {
    let mut s =
        rows(&["A = (0, 0)", "B = (3, 0)", "m = Mangekant(A, B, (0, 4))", "r = Stråle(A, B)"]);
    for text in ["m", "m + 1", "r", "2r"] {
        assert_eq!(code(&put(&mut s, text)), Some("fn.unusable"), "{text}");
    }
    // Målene velger eleven selv (D368).
    assert_eq!(answer_of(&mut s, "Areal(m)"), "6");
    assert_eq!(answer_of(&mut s, "Omkrets(m)"), "12");
}

#[test]
fn the_coordinate_of_a_name_for_all_solutions_is_an_error() {
    // V1 (#174): navnet står for løsningene, ikke for punktet utsnittet valgte.
    let mut s = rows(&["f(x) := sin(x)", "N := Nullpunkt(f)"]);
    for text in ["x(N)", "y(N)", "x(N) + 1"] {
        assert_eq!(code(&put(&mut s, text)), Some("cas.coordinateOfSolutions"), "{text}");
    }
    let mut s = rows(&["f(x) := sin(x)", "E = Ekstremalpunkt(f)"]);
    assert_eq!(code(&put(&mut s, "x(E)")), Some("cas.coordinateOfSolutions"));
    // Med endelig mange løsninger er navnet det første punktet.
    let mut s = rows(&["f(x) := x^2 - 4", "N := Nullpunkt(f)"]);
    assert_eq!(answer_of(&mut s, "x(N)"), "-2");
}

#[test]
fn the_length_follows_a_slider_and_a_segment_in_space_is_its_length() {
    let mut s = rows(&["a = 2", "A = (a, 0)", "B = (0, 1)", "s = Linjestykke(A, B)"]);
    assert_eq!(answer_of(&mut s, "s + 1"), "1 + sqrt(5)");
    put_at(&mut s, 1, "a = 3");
    assert_eq!(answer(&s.cas_rows()[4]), "1 + sqrt(10)");

    let mut s = Session::new();
    s.set_surface(setika_api::SurfaceKind::Space);
    put(&mut s, "s = Linjestykke((0, 0, 0), (1, 2, 2))");
    assert_eq!(answer_of(&mut s, "s + 1"), "4");
}
