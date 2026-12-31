//! Figurene svarer med de eksakte tallene sine, enten de har navn, er skrevet rett inn eller er
//! laget av en annen kommando, i planet og i rommet (#251, #252 og #258).

use super::geometry_answers::{plane, space};
use setika_api::{CasMode, CasResult, Session, SurfaceKind};

fn space_session() -> Session {
    let mut s = Session::new();
    s.set_surface(SurfaceKind::Space);
    s
}

/// Linjene i raden, eller feilkoden med `!` foran.
fn eval(s: &mut Session, row: usize, text: &str) -> String {
    match s.cas_eval(row, text, CasMode::Exact) {
        CasResult::Ok { row } if row.error.is_some() => {
            format!("!{}", row.error.expect("raden har en feil").code)
        }
        CasResult::Ok { row } => {
            let lines: Vec<String> = row.result.into_iter().map(|l| l.value.text).collect();
            lines.join(" | ")
        }
        CasResult::Error { error, .. } => format!("!{}", error.code),
    }
}

#[test]
fn intersections_in_space_are_exact() {
    let l = "l := Linje((0, 0, 0), (1, 2, 3))";
    space(&[
        ("Skjæring(Linje((0, 0, 0), (1, 2, 3)), x + y + z = 4)", "→ A = (2/3, 4/3, 2)"),
        (&format!("{l} ;; Skjæring(l, z = 5)"), "→ A = (5/3, 10/3, 5)"),
        (&format!("{l} ;; P := Skjæring(l, z = 5) ;; P"), "= (5/3, 10/3, 5)"),
        (&format!("{l} ;; P := Skjæring(l, z = 5) ;; x(P)"), "= 5/3"),
        (&format!("{l} ;; P := Skjæring(l, z = 5) ;; Avstand(P, x + y + z = 1)"), "= 3*sqrt(3)"),
        (&format!("{l} ;; P := Skjæring(l, z = 5) ;; Avstand(P, l)"), "= 0"),
        (&format!("{l} ;; P := Skjæring(l, z = 5) ;; Avstand(P, (0, 0, 0))"), "= 5*sqrt(14)/3"),
        (
            &format!("{l} ;; P := Skjæring(l, z = 5) ;; Q := (1, 1, 1) ;; Avstand(P, Q)"),
            "= sqrt(197)/3",
        ),
        ("Skjæring(x + y + z = 1, y = 0, z = 0)", "→ A = (1, 0, 0)"),
        // Desimaltall gir desimalsvar (D45), og `≈` når siffer faller bort.
        ("Skjæring(Linje((0, 0, 0), (1, 2, 4)), z = 0.5)", "→ A = (0.125, 0.25, 0.5)"),
        (
            "Skjæring(Linje((0, 0, 0), (1, 2, 3)), z = 0.5)",
            "→ A ≈ (0.1666666667, 0.3333333333, 0.5)",
        ),
    ]);
}

#[test]
fn distances_take_a_name_and_a_written_point() {
    space(&[
        ("A := (1, 2, 3) ;; Avstand(A, (0, 0, 0))", "= sqrt(14)"),
        ("A := (1, 2, 3) ;; Avstand((0, 0, 0), A)", "= sqrt(14)"),
        ("A := (1/7, 0, 0) ;; x(A)", "= 1/7"),
    ]);
}

#[test]
fn solids_have_exact_volumes() {
    space(&[
        ("Volum(Pyramide((0, 0, 0), (1, 0, 0), (0, 1, 0), (0, 0, 1)))", "= 1/6"),
        ("P := Pyramide((0, 0, 0), (1, 0, 0), (0, 1, 0), (0, 0, 1)) ;; Volum(P)", "= 1/6"),
        (
            "P := Pyramide((0, 0, 0), (1, 0, 0), (0, 1, 0), (0, 0, 1)) ;; Overflate(P)",
            "= 3/2 + sqrt(3)/2",
        ),
        ("Kube((0, 0, 0), (1, 0, 0))", "→ figur1 = 1"),
        ("Volum(Tetraeder((0, 0, 0), (1, 0, 0)))", "= sqrt(2)/12"),
        // Punktene ligger i ett plan: volumet er null, ikke udefinert.
        ("Volum(Pyramide((0, 0, 0), (1, 0, 0), (0, 1, 0), (1, 1, 0)))", "= 0"),
        ("Volum(Prisme((0, 0, 0), (1, 0, 0), (0, 1, 0), 0))", "= 0"),
        // Et linjestykke står for lengden sin, som radien i `Sirkel(P, s)`.
        (
            "s := Linjestykke((0, 0, 0), (3, 4, 0)) ;; Kule((0, 0, 0), s)",
            "→ kule1: x^2 + y^2 + z^2 = 25",
        ),
        (
            "s := Linjestykke((0, 0, 0), (3, 4, 0)) ;; V := Sylinder((0, 0, 0), (0, 0, 3), s) ;; Volum(V)",
            "= 75*π",
        ),
    ]);
}

#[test]
fn planes_and_spheres_keep_their_fractions() {
    space(&[
        ("Plan((1/2, 0, 0), (0, 1/3, 0), (0, 0, 1))", "→ plan1: 2x + 3y + z = 1"),
        ("Plan(x/2 + y/3 + z = 1)", "→ plan1: 3x + 2y + 6z = 6"),
        ("Kule((1/3, -2, 0), 1/2)", "→ kule1: (x - 1/3)^2 + (y + 2)^2 + z^2 = 1/4"),
    ]);
}

#[test]
fn calculated_vectors_build_lines_in_space() {
    let ab = "A := (1, 2, 3) ;; v := [1, 0, 2]";
    space(&[
        (&format!("{ab} ;; Linje(A, 2*v)"), "→ l = (1, 2, 3) + t·[2, 0, 4]"),
        (&format!("{ab} ;; Linje(A, v/2)"), "→ l = (1, 2, 3) + t·[1/2, 0, 1]"),
        (&format!("{ab} ;; Linje(A + v, v)"), "→ l = (2, 2, 5) + t·[1, 0, 2]"),
        (&format!("{ab} ;; Linjestykke(A, A + v)"), "→ a = sqrt(5) | → a ≈ 2.236067977"),
    ]);
}

/// En linje, en kule og et linjestykke er ikke funksjoner: `l(2)` er en feil, ikke en tom rad.
#[test]
fn a_figure_is_not_a_function() {
    let mut s = space_session();
    eval(&mut s, 1, "l := Linje((0, 0, 0), (1, 2, 3))");
    assert_eq!(eval(&mut s, 2, "l(2)"), "!parse.notAFunction");
    eval(&mut s, 3, "K := Kule((0, 0, 0), 1)");
    assert_eq!(eval(&mut s, 4, "K(1)"), "!parse.notAFunction");
    let mut s = Session::new();
    eval(&mut s, 1, "s := Linjestykke((0, 0), (3, 4))");
    assert_eq!(eval(&mut s, 2, "s(2)"), "!parse.notAFunction");
    assert_eq!(eval(&mut s, 3, "s*(2)"), "10");
}

/// Et tangentplan har ett punkt felles med kula. Flyttes planet, er snittet en sirkel igjen, og
/// punktet er borte når planet ikke treffer.
#[test]
fn a_tangent_plane_touches_in_a_point() {
    space(&[("Skjæring(Kule((0, 0, 0), 1), z = 1)", "→ c = (0, 0, 1)")]);
    let mut s = space_session();
    assert_eq!(eval(&mut s, 1, "K := Kule((0, 0, 0), 2)"), "x^2 + y^2 + z^2 = 4");
    eval(&mut s, 2, "h := 2");
    assert_eq!(eval(&mut s, 3, "C := Skjæring(K, z = h)"), "C = (0, 0, 2)");
    eval(&mut s, 2, "h := 1");
    let shown = |s: &Session| s.cas_rows()[2].result[0].value.text.clone();
    assert_eq!(shown(&s), "C = M = (0, 0, 1), r = sqrt(3)");
    eval(&mut s, 2, "h := 2");
    assert_eq!(shown(&s), "C = (0, 0, 2)");
}

/// En kulelikning står på standardform, som sirkelen i planet, og uten løsninger er den tom.
#[test]
fn a_typed_sphere_keeps_the_standard_form() {
    space(&[
        ("(x-1)^2 + (y+2)^2 + z^2 = 7", "→ flate1: (x - 1)^2 + (y + 2)^2 + z^2 = 7"),
        ("x^2 - 2x + y^2 + z^2 = 9", "→ flate1: (x - 1)^2 + y^2 + z^2 = 10"),
        ("k: (x-1)^2 + y^2 + z^2 = 7", "→ k: (x - 1)^2 + y^2 + z^2 = 7"),
        ("k: x^2 + y^2 + z^2 = -1", "→ k: ∅"),
        ("k: x^2 + y^2 + z^2 + 2x = -1", "→ k: (x + 1)^2 + y^2 + z^2 = 0 | [cas.undrawnSolutions]"),
        // Ikke kuler.
        ("k: x^2 + y^2 - z^2 = -1", "→ k: x^2 + y^2 - z^2 = -1"),
    ]);
    // Rettes likningen, følger svaret.
    let mut s = space_session();
    assert_eq!(eval(&mut s, 1, "k: x^2 + y^2 + z^2 = -1"), "k: ∅");
    assert_eq!(eval(&mut s, 1, "k: x^2 + y^2 + z^2 = 4"), "k: x^2 + y^2 + z^2 = 4");
    assert_eq!(eval(&mut s, 2, "Volum(k)"), "32*π/3");
}

/// Navnet på et plan eller en kule viser likningen, som en linje og en sirkel i planet.
#[test]
fn the_name_of_a_plane_or_a_sphere_shows_the_equation() {
    space(&[
        ("p := Plan((1, 0, 0), (0, 1/2, 0), (0, 0, 1)) ;; p", "→ x + 2y + z = 1"),
        ("K := Kule((1/3, 0, 0), 2) ;; K", "→ (x - 1/3)^2 + y^2 + z^2 = 4"),
        ("k: (x-1)^2 + y^2 + z^2 = 7 ;; k", "→ (x - 1)^2 + y^2 + z^2 = 7"),
        ("q: x + 2y = 4 ;; q", "→ x + 2*y = 4"),
    ]);
    let mut s = space_session();
    eval(&mut s, 1, "p := Plan((1, 0, 0), (0, 1, 0), (0, 0, 1))");
    assert_eq!(eval(&mut s, 2, "Løs({p, y = 0, z = 0}; x, y, z)"), "x = 1, y = 0, z = 0");
    assert_eq!(eval(&mut s, 3, "p + 1"), "!cas.notRelation");
    // En sirkel i rommet har ikke én likning.
    eval(&mut s, 4, "C := Skjæring(Kule((0, 0, 0), 2), z = 1)");
    assert_eq!(eval(&mut s, 5, "C"), "!fn.unusable");
}

/// En vektor og et punkt med en ukjent koordinat regnes med som andre, også når figuren ikke kan
/// tegne dem.
#[test]
fn unknown_coordinates_are_kept() {
    plane(&[
        ("Vektor((0, 0), (1, a))", "= [1, a]"),
        ("Vektor((1, b), (a, 2))", "= [a - 1, 2 - b]"),
        ("B := (3, k) ;; x(B)", "= 3"),
        ("B := (3, k) ;; y(B)", "= k"),
        ("A := (1, 2) ;; B := (3, k) ;; v := Vektor(A, B) ;; v * [1, 1]", "= k"),
        ("A := (1, 2) ;; B := (3, k) ;; M := Midtpunkt(A, B) ;; y(M)", "= k/2 + 1"),
        ("w := [1, c] ;; y(w)", "= c"),
    ]);
    space(&[
        ("v := Vektor((0, 0, 0), (1, a, 2)) ;; v", "= [1, a, 2]"),
        ("P := (1, 2, a) ;; z(P)", "= a"),
    ]);
    // Får den ukjente en verdi, gjelder den; slettes den, er den ukjent igjen.
    let mut s = Session::new();
    let b_and_v = |s: &mut Session| {
        eval(s, 2, "B := (3, k)");
        eval(s, 3, "v := Vektor((1, 2), B)");
        eval(s, 4, "v")
    };
    assert_eq!(b_and_v(&mut s), "[2, k - 2]");
    assert_eq!(eval(&mut s, 5, "x(v)"), "2");
    eval(&mut s, 1, "k := 5");
    assert_eq!(b_and_v(&mut s), "[2, 3]");
    assert!(s.cas_delete(1));
    assert_eq!(eval(&mut s, 3, "v"), "[2, k - 2]");
    // Navnet kan bli et tall igjen.
    assert_eq!(eval(&mut s, 1, "B := 4"), "B = 4");
    assert_eq!(eval(&mut s, 2, "2B"), "8");
}

/// Tre plan møtes i et punkt, i en linje, ingen steder eller overalt.
#[test]
fn three_planes_meet_in_a_point_or_a_line() {
    space(&[
        ("Skjæring(x = 1, y = 2, z = 1/3)", "→ A = (1, 2, 1/3)"),
        // To av planene er det samme: rekkefølgen er likegyldig.
        ("Skjæring(z = 0, 2z = 0, x = 1)", "→ A = (1, 0, 0) + t·[0, 1, 0]"),
        ("Skjæring(x + y = 1, x - y = 0, 2x = 1)", "→ A = (1/2, 1/2, 0) + t·[0, 0, -1]"),
        ("Skjæring(x + y + z = 1, x + y + z = 2, z = 0)", "[row.noCrossing]"),
        ("Skjæring(z = 1, 2z = 2, 3z = 3)", "[row.coincide]"),
    ]);
    // Punktet blir en linje når et plan flyttes, og et punkt igjen.
    let mut s = space_session();
    eval(&mut s, 1, "a := 1");
    assert_eq!(eval(&mut s, 2, "P := Skjæring(x = 1, y = 2, a*z = 0)"), "P = (1, 2, 0)");
    let mut s = space_session();
    eval(&mut s, 1, "a := 0");
    assert_eq!(
        eval(&mut s, 2, "P := Skjæring(x = 1, y = 2, x + a*z = 1)"),
        "P = (1, 2, 0) + t·[0, 0, 1]"
    );
    eval(&mut s, 1, "a := 1");
    assert_eq!(eval(&mut s, 3, "P"), "(1, 2, 0)");
}
