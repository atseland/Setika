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

/// Navnet på en linje i rommet, og `$n` for raden, viser linjen (#272), også når raden er skjult.
#[test]
fn the_name_of_a_line_in_space_shows_the_line() {
    space(&[
        ("l := Linje((0, 0, 0), (1, 1, 1)) ;; l", "→ (0, 0, 0) + t·[1, 1, 1]"),
        ("l := Linje((0, 0, 0), (1, 1, 1)) ;; $1", "→ (0, 0, 0) + t·[1, 1, 1]"),
        ("l := Linje((0, 0, 0), (1, 1, 1)) ;; $1 ;; $2", "→ (0, 0, 0) + t·[1, 1, 1]"),
        ("l := Linje((0, 0, 0), (1/3, 1, 1)) ;; l", "→ (0, 0, 0) + t·[1/3, 1, 1]"),
        ("Linje((0, 0, 0), (1, 1, 1)) ;; $1", "→ (0, 0, 0) + t·[1, 1, 1]"),
    ]);
    let mut s = space_session();
    let line = "l := Linje((0, 0, 0), (1, 1, 1))";
    eval(&mut s, 1, line);
    let shown = eval(&mut s, 2, "l");
    s.cas_show(1, false);
    assert_eq!(s.cas_rows()[1].output.as_ref().map(|o| o.text.clone()), Some(shown.clone()));
    // Linjen er ikke noe tall å regne med.
    assert_eq!(eval(&mut s, 3, "l + 1"), "!fn.unusable");
    // Raden følger linjen, og sier fra når den er borte.
    eval(&mut s, 1, "l := Linje((0, 0, 0), (0, 0, 2))");
    assert_ne!(s.cas_rows()[1].output.as_ref().map(|o| o.text.clone()), Some(shown));
    s.cas_delete(1);
    assert!(s.cas_rows()[0].output.as_ref().is_none_or(|o| o.text == "l"));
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

/// En dreid, speilet, forskjøvet eller skalert figur er eksakt når figuren den er laget av er det,
/// og `cos` og `sin` av vinkelen er det (#251).
#[test]
fn moved_figures_are_exact() {
    let c = "c := Sirkel((1, 2), 3)";
    let l = "l := Linje((0, 1), (1, 3))";
    plane(&[
        ("Roter([3, 4], (0, 0), 90°)", "→ u = [-4, 3]"),
        ("Roter([3, 4], (1, 1), 45°)", "→ u = [-sqrt(2)/2, 7*sqrt(2)/2]"),
        ("Speil([3, 4], x = 0)", "→ u = [-3, 4]"),
        ("Skaler([3, 4], (0, 0), 1/3)", "→ u = [1, 4/3]"),
        ("Skaler([3, 4], (0, 0), 0)", "→ u = [0, 0]"),
        (&format!("{c} ;; d := Roter(c, (0, 0), 90°)"), "→ (x + 2)^2 + (y - 1)^2 = 9"),
        (&format!("{c} ;; d := Roter(c, (0, 0), 90°) ;; Sentrum(d)"), "→ A = (-2, 1)"),
        (&format!("{c} ;; d := Roter(c, (0, 0), 90°) ;; Areal(d)"), "= 9*π"),
        (&format!("{c} ;; d := Skaler(c, (0, 0), 1/3)"), "→ (x - 1/3)^2 + (y - 2/3)^2 = 1"),
        (&format!("{c} ;; d := Speil(c, y = x)"), "→ (x - 2)^2 + (y - 1)^2 = 9"),
        (&format!("{c} ;; d := Forskyv(c, [1/2, 0])"), "→ (x - 3/2)^2 + (y - 2)^2 = 9"),
        (&format!("{l} ;; m := Roter(l, (0, 0), 90°)"), "→ y = -x/2 - 1/2"),
        (&format!("{l} ;; m := Roter(l, (0, 0), 90°) ;; Stigning(m)"), "= -1/2"),
        (
            "s := Linjestykke((0, 0), (1, 2)) ;; t := Roter(s, (0, 0), 90°) ;; Lengde(t)",
            "= sqrt(5)",
        ),
        (
            "s := Linjestykke((0, 0), (1, 2)) ;; t := Skaler(s, (0, 0), 1/2) ;; Midtpunkt(t)",
            "→ A = (1/4, 1/2)",
        ),
        (
            "T := Mangekant((0, 0), (1, 0), (0, 1)) ;; U := Roter(T, (0, 0), 45°) ;; Areal(U)",
            "= 1/2",
        ),
        // Lengden er den samme etter en rotasjon, også når koordinatene får røtter.
        (
            "s := Linjestykke((0, 0), (6, 3)) ;; t := Roter(s, (1, 2), 30°) ;; Lengde(t)",
            "= 3*sqrt(5)",
        ),
        // En vinkel uten eksakt cosinus gir ≈, ikke en likning med `cos(2*π/9)`.
        ("Roter([1, 0], (0, 0), 40°)", "→ u ≈ [0.7660444431, 0.6427876097]"),
        ("p: y = (x - 1)^2 + 2 ;; Eksentrisitet(p)", "→ 1"),
        // Desimaltall i figuren gir desimaltall i svaret (D45).
        ("Roter([0.5, 1], (0, 0), 90°)", "→ u = [-1, 0.5]"),
    ]);
    // Et tall uten gradtegn er radianer i et nytt dokument.
    let mut s = Session::new();
    assert_eq!(eval(&mut s, 1, "u := Roter([3, 4], (0, 0), π/2)"), "[-4, 3]");
    eval(&mut s, 2, "c := Sirkel((1, 2), 3)");
    eval(&mut s, 3, "d := Roter(c, (0, 0), π/2)");
    assert_eq!(eval(&mut s, 4, "Sentrum(d)"), "A = (-2, 1)");
    // Med grader i dokumentet er et tall uten ° også grader, og det figuren bygger på, kan endres.
    let mut s = Session::new();
    let mut settings = s.settings();
    settings.angle_unit = setika_doc::AngleUnit::Degrees;
    s.set_settings(settings);
    eval(&mut s, 1, "v := [2, 0]");
    assert_eq!(eval(&mut s, 2, "w := Roter(v, (0, 0), 30)"), "[sqrt(3), 1]");
    eval(&mut s, 1, "v := [0, 0]");
    assert_eq!(eval(&mut s, 3, "w"), "[0, 0]");
    assert!(s.undo() && s.undo());
    assert_eq!(eval(&mut s, 3, "w"), "[sqrt(3), 1]");
}

#[test]
fn measures_in_the_plane_are_exact() {
    plane(&[
        ("v := [1/2, 1/3] ;; Skalarprodukt(v, v)", "= 13/36"),
        ("v := [1/2, 1/3] ;; Lengde(v)", "= sqrt(13)/6"),
        ("Stigning(Linjestykke((0, 0), (3, 1)))", "= 1/3"),
        ("s := Linjestykke((0, 0), (3, 1)) ;; Stigning(s)", "= 1/3"),
        ("Stigning(Stråle((0, 0), (3, 2)))", "= 2/3"),
        ("Stigning(Linjestykke((0, 0), (0.5, 1)))", "= 2"),
        (
            "f(x) := x^2 ;; P := PunktPå(f, 1) ;; Linjestykke(P, (3, 2))",
            "→ a = sqrt(5) | → a ≈ 2.236067977",
        ),
        ("A := (1, 2) ;; v := [1, 3] ;; Sirkel(A + v, 2)", "→ c: (x - 2)^2 + (y - 5)^2 = 4"),
    ]);
}

/// En bue er lengden sin og en sektor arealet, eksakt når vinkelen er en brøkdel av π. Radien er
/// ikke 2, så lengden og arealet er ulike tall.
#[test]
fn arcs_and_sectors_are_exact() {
    plane(&[
        ("b := Sirkelbue((0, 0), (3, 0), (0, 1)) ;; Lengde(b)", "= 3*π/2"),
        ("Sirkelbue((0, 0), (3, 0), (0, 1))", "→ c = 3*π/2 | → c ≈ 4.71238898"),
        ("Sektor((0, 0), (3, 0), (0, 1))", "→ sektor1 = 9*π/4 | → sektor1 ≈ 7.068583471"),
        ("S := Sektor((0, 0), (3, 0), (0, 1)) ;; Areal(S)", "= 9*π/4"),
        ("S := Sektor((0, 0), (3, 0), (0, 1)) ;; Omkrets(S)", "= 6 + 3*π/2"),
        // Tre kvarte omdreininger.
        ("Sirkelbue((0, 0), (1, 0), (0, -1))", "→ c = 3*π/2 | → c ≈ 4.71238898"),
        ("Sirkelbue((0, 0), (1, 0), (1, 3))", "→ c ≈ 1.249045772"),
        // Midtpunktet av en bue ligger på buen; sentrum er sentrum.
        ("Midtpunkt(Halvsirkel((0, 0), (2, 0)))", "→ A = (1, 1)"),
        ("b := Sirkelbue((0, 0), (1, 0), (0, 1)) ;; Midtpunkt(b)", "→ A = (sqrt(2)/2, sqrt(2)/2)"),
        ("b := Halvsirkel((0, 0), (2, 0)) ;; Sentrum(b)", "→ A = (1, 0)"),
    ]);
}

/// Avstanden til en mangekant, en bue og en sektor er den til figuren slik den er tegnet, som for en
/// sirkel, i begge rekkefølger.
#[test]
fn distances_to_drawn_figures_are_exact() {
    let t = "T := Mangekant((0, 0), (1, 0), (0, 1))";
    let b = "b := Halvsirkel((0, 0), (2, 0))";
    plane(&[
        (&format!("{t} ;; Avstand((3, 0), T)"), "= 2"),
        (&format!("{t} ;; Avstand(T, (3, 3))"), "= 5*sqrt(2)/2"),
        (&format!("{t} ;; Avstand((1/4, 1/4), T)"), "= 1/4"),
        (&format!("{t} ;; Avstand((0, 0), T)"), "= 0"),
        (&format!("{b} ;; Avstand((0, 3), b)"), "= sqrt(10) - 1"),
        // Buen har bare den øvre halvdelen: det nærmeste punktet er en ende.
        (&format!("{b} ;; Avstand((1, -1), b)"), "= sqrt(2)"),
        ("Avstand((0, 0), Linjestykke((1, 0), (2, 0)))", "= 1"),
    ]);
    let mut s = Session::new();
    eval(&mut s, 1, t);
    assert_eq!(eval(&mut s, 2, "d := Avstand((3, 0), T)"), "d = 2");
    eval(&mut s, 1, "T := Mangekant((0, 0), (2, 0), (0, 1))");
    assert_eq!(eval(&mut s, 3, "d"), "1");
}

/// Kjeglesnittet gjennom fem punkter regnes eksakt, uten rester som `-5.55·10^-17` (#251).
#[test]
fn a_conic_through_five_points_has_no_residue() {
    let circle = "w := Kjeglesnitt((1, 0), (0, 1), (-1, 0), (0, -1), (3/5, 4/5))";
    let ellipse = "w := Kjeglesnitt((2, 0), (-2, 0), (0, 1), (0, -1), (6/5, 4/5))";
    plane(&[
        (&format!("{circle} ;; Sentrum(w)"), "→ A = (0, 0)"),
        (&format!("{ellipse} ;; Sentrum(w)"), "→ A = (0, 0)"),
        (&format!("{ellipse} ;; Brennpunkt(w)"), "→ A = (-sqrt(3), 0) | → B = (sqrt(3), 0)"),
        (&format!("{ellipse} ;; Akse(w)"), "→ l: y = 0 | → m: x = 0"),
    ]);
}

/// Svaret til en figurrad står når raden skjules med øyet, og er det samme når den vises igjen
/// (#258).
#[test]
fn a_hidden_figure_row_keeps_its_answer() {
    let in_plane = [
        "Sirkel((0, 0), 2)",
        "c := Sirkel((1/2, 0), 2)",
        "Linjestykke((0, 0), (1, 2))",
        "s := Linjestykke((0, 0), (1, 1))",
        "Linje((0, 1), (1, 3))",
        "Halvsirkel((0, 0), (2, 0))",
        "Ellipse((-3, 0), (3, 0), 5)",
        "Midtpunkt((0, 0), (1, 1))",
        "Skjæring(y = x, y = 2)",
        "Skjæring(c, x = 1)",
        "g(x) := x^2 - 1",
        "h(x) := x + 1",
        "Skjæring(g, h)",
    ];
    let in_space = [
        "Kule((0, 0, 0), 2)",
        "Plan((1, 0, 0), (0, 2, 0), (0, 0, 1))",
        "l := Linje((0, 0, 0), (1, 2, 1))",
        "Linjestykke((0, 0, 0), (1, 2, 2))",
        "Kube((0, 0, 0), (1, 0, 0))",
        "x^2 + y^2 + z^2 = 9",
        "Midtpunkt((0, 0, 0), (1, 1, 1))",
    ];
    let surfaces = [(SurfaceKind::Plane, &in_plane[..]), (SurfaceKind::Space, &in_space[..])];
    for (surface, rows) in surfaces {
        let mut s = Session::new();
        s.set_surface(surface);
        for (i, text) in rows.iter().enumerate() {
            let answer = eval(&mut s, i + 1, text);
            assert!(!answer.is_empty() && !answer.starts_with('!'), "{text}: {answer}");
        }
        let answers = |s: &Session| -> Vec<Vec<String>> {
            let lines = |r: setika_api::CasRowDto| r.result.into_iter().map(|l| l.value.text);
            s.cas_rows().into_iter().map(|r| lines(r).collect()).collect()
        };
        let before = answers(&s);
        for row in 1..=rows.len() {
            assert!(matches!(s.cas_show(row, false), CasResult::Ok { .. }), "{}", rows[row - 1]);
        }
        assert!(s.cas_rows().iter().all(|r| !r.shown));
        assert_eq!(answers(&s), before, "skjult");
        // Også fra fil.
        let file = s.to_document().unwrap();
        let mut opened = Session::new();
        opened.load_document(&file).unwrap();
        opened.set_surface(surface);
        assert_eq!(answers(&opened), before, "åpnet");
        assert!(opened.cas_rows().iter().all(|r| !r.shown));
        for row in 1..=rows.len() {
            assert!(matches!(s.cas_show(row, true), CasResult::Ok { .. }), "{}", rows[row - 1]);
        }
        assert!(s.cas_rows().iter().all(|r| r.shown));
        assert_eq!(answers(&s), before, "vist igjen");
    }
    // En skjult rad som endres, får det nye svaret og er fortsatt skjult; slettes den, er navnet
    // ledig.
    let mut s = Session::new();
    eval(&mut s, 1, "c := Sirkel((0, 0), 2)");
    s.cas_show(1, false);
    assert_eq!(eval(&mut s, 1, "c := Sirkel((0, 0), 3)"), "x^2 + y^2 = 9");
    assert!(!s.cas_rows()[0].shown);
    assert_eq!(eval(&mut s, 2, "Areal(c)"), "9*π");
    assert!(s.cas_delete(1));
    assert_eq!(s.construction().objects().count(), 0);
    assert!(s.undo());
    assert!(!s.cas_rows()[0].shown);
    assert_eq!(s.cas_rows()[1].result[0].value.text, "9*π");
}

/// Punkter og vektorer med ulikt antall koordinater kan ikke være like.
#[test]
fn an_equation_of_unequal_sizes_is_an_error() {
    space(&[
        ("(1, 2, 3) = (1, 2)", "!cas.vectorDimension"),
        ("[1, 2] = [1, 2, 3]", "!cas.vectorDimension"),
        ("(1, 2, 3) = (1, 2, 3)", "→ (1, 2, 3) = (1, 2, 3)"),
    ]);
}

/// Planet har ikke noe søk etter punktene der en parameterkurve møter en linje: feilen sier hva
/// eleven kan gjøre.
#[test]
fn a_curve_in_the_plane_is_not_intersected() {
    let mut s = Session::new();
    eval(&mut s, 1, "r(t) := (t, t^2)");
    assert_eq!(eval(&mut s, 2, "Skjæring(r, y = 3)"), "!geo.curveIntersection");
    assert_eq!(eval(&mut s, 3, "Løs(y(r(t)) = 4)"), "t = -2 ∨ t = 2");
    let mut s = space_session();
    assert_eq!(
        eval(&mut s, 1, "Q := Skjæring(Kurve((t, t^2, t), t, 0, 3), z = 1)"),
        "Q = (1, 1, 1)"
    );
    assert_eq!(eval(&mut s, 2, "x(Q)"), "1");
}

/// Codex-funnene på S71 (F3, F5): en nesten halv bue er ikke en halvsirkel, og en speilet bue har
/// radien sin, også når det tredje punktet bare gir retningen til enden.
#[test]
fn arcs_follow_their_exact_ends() {
    let last = |rows: &[&str]| {
        let (text, above) = rows.split_last().expect("en rad");
        crate::common::after(above, text).result[0].value.text.clone()
    };
    for (rows, wanted) in [
        (vec!["b := Sirkelbue((0,0),(1,0),(-1,1/10^10))", "Midtpunkt(b)"], "A ≈ "),
        (vec!["b := Sirkelbue((0,0),(1,0),(-1,0))", "Midtpunkt(b)"], "A = (0, 1)"),
        (vec!["b := Sirkelbue((0,0),(1,0),(-3,0))", "Lengde(b)"], "π"),
        (vec!["b := Sirkelbue((0,0),(3,0),(0,1))", "d := Speil(b, x = 0)"], "d = 3*π/2"),
        (
            vec!["b := Sirkelbue((0,0),(3,0),(0,1))", "d := Speil(b, x = 0)", "Midtpunkt(d)"],
            "A = (-3*sqrt(2)/2, 3*sqrt(2)/2)",
        ),
        (vec!["b := Sirkelbue((0,0),(3,0),(0,1))", "d := Roter(b, (0,0), 90°)"], "d = 3*π/2"),
        (vec!["b := Sirkelbue((0,0),(3,0),(0,1))", "d := Speil(b, x = 0)", "Lengde(d)"], "3*π/2"),
    ] {
        let found = last(&rows);
        assert!(found.contains(wanted), "{rows:?}: {found}");
    }
}
