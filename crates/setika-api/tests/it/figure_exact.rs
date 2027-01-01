//! #8 (d) og #7: figurkommandoer av punkter skrevet med hele tall og brøker gir eksakte svar, og et tall
//! figuren har målt og rundet av, står med ≈, ikke med →. Tallene er laget til testen.

use crate::common::{id, put_at};
use setika_api::{CasMode, ObjectPatch, ResultSign, Session, SurfaceKind};

/// Svarlinjene til den siste raden etter `rows`, med tegnet foran: `→ A = (-3, 0)`.
fn lines_on(kind: SurfaceKind, rows: &[&str]) -> Vec<String> {
    let mut s = Session::new();
    s.set_surface(kind);
    for (i, text) in rows.iter().enumerate() {
        put_at(&mut s, i + 1, text);
    }
    shown(&s, rows.len())
}

fn lines(rows: &[&str]) -> Vec<String> {
    lines_on(SurfaceKind::Plane, rows)
}

/// Svarlinjene til rad nummer `n`.
fn shown(s: &Session, n: usize) -> Vec<String> {
    s.cas_rows()[n - 1]
        .result
        .iter()
        .map(|l| {
            let sign = match l.sign {
                ResultSign::Equals => "=",
                ResultSign::Approx => "≈",
                ResultSign::Gives => "→",
                ResultSign::Check => "✓",
            };
            format!("{sign} {}", l.value.text)
        })
        .collect()
}

const ELLIPSE: [&str; 3] = ["F = (-3, 0)", "G = (3, 0)", "k = Ellipse(F, G, 5)"];

fn with(before: &[&str], row: &str) -> Vec<String> {
    let mut rows = before.to_vec();
    rows.push(row);
    lines(&rows)
}

/// Viser linjen et avrundet svar? `≈` foran (`≈ 1.667`) eller i svaret (`→ a ≈ 1.667`, D374).
fn approx(line: &str) -> bool {
    line.starts_with('≈') || line.contains(" ≈ ")
}

#[test]
fn every_focus_vertex_and_axis_of_a_conic_given_by_its_foci_is_exact() {
    assert_eq!(with(&ELLIPSE, "Brennpunkt(k)"), ["→ A = (-3, 0)", "→ B = (3, 0)"]);
    assert_eq!(
        with(&ELLIPSE, "Aksepunkt(k)"),
        ["→ A = (-5, 0)", "→ B = (5, 0)", "→ C = (0, -4)", "→ D = (0, 4)"]
    );
    assert_eq!(with(&ELLIPSE, "Akse(k)"), ["→ l: y = 0", "→ m: x = 0"]);
    // Skrå akser og røtter: aksepunktene står med røttene, uten ≈ under (D383).
    let tilted = ["F = (0, 0)", "G = (2, 2)", "k = Ellipse(F, G, 2)"];
    let vertices = with(&tilted, "Aksepunkt(k)");
    assert_eq!(vertices[0], "→ A = (1 - sqrt(2), 1 - sqrt(2))", "{vertices:?}");
    assert!(vertices.contains(&"→ B = (1 + sqrt(2), 1 + sqrt(2))".to_owned()), "{vertices:?}");
    assert!(vertices.contains(&"→ C = (2, 0)".to_owned()), "{vertices:?}");
    assert_eq!(vertices.len(), 4, "{vertices:?}");
    assert_eq!(with(&tilted, "Akse(k)"), ["→ l: y = x", "→ m: y = 2 - x"]);
    // Hyperbelen gjennom et punkt: halvaksen regnes av avstandene.
    let hyperbola = ["F = (-5, 0)", "G = (5, 0)", "P = (3, 0)", "h = Hyperbel(F, G, P)"];
    assert_eq!(with(&hyperbola, "Aksepunkt(h)"), ["→ A = (-3, 0)", "→ B = (3, 0)"]);
}

/// Et desimaltall er et eksakt tall: aksepunktene står eksakt der ingen siffer er avrundet bort.
#[test]
fn a_conic_with_decimal_foci_is_exact_where_no_digit_is_rounded() {
    let rows = ["F = (-3.3, 0)", "G = (3.3, 0)", "k = Ellipse(F, G, 5)", "Aksepunkt(k)"];
    let shown = lines(&rows);
    assert_eq!(shown[..2], ["→ A = (-5, 0)", "→ B = (5, 0)"], "{shown:?}");
    assert!(shown[2..].iter().all(|l| approx(l)), "{shown:?}");
}

#[test]
fn moving_a_focus_updates_the_exact_answers() {
    let mut s = Session::new();
    for (i, text) in ELLIPSE.iter().chain(&["Brennpunkt(k)"]).enumerate() {
        put_at(&mut s, i + 1, text);
    }
    put_at(&mut s, 1, "F = (-1, 0)");
    assert_eq!(shown(&s, 4), ["→ A = (-1, 0)", "→ B = (3, 0)"]);
    // Et brennpunkt med desimaler: tallene står med ≈, ikke som brøker gjettet av flyttallene.
    put_at(&mut s, 1, "F = (-1.5, 0)");
    let lines = shown(&s, 4);
    assert!(!lines.iter().any(|l| l.contains('/')), "{lines:?}");
}

/// Et punkt dratt med musa får koordinater rundet til pikseldesimaler, og et svar regnet fra det,
/// er eksakt i hver posisjon.
#[test]
fn a_dragged_point_keeps_exact_answers() {
    let mut s = Session::new();
    for (i, text) in ["A = (1, 2)", "B = (3, 0)", "Midtpunkt(A, B)"].iter().enumerate() {
        put_at(&mut s, i + 1, text);
    }
    let a = s.cas_rows()[0].object.expect("raden eier A");
    for units_per_px in [0.1, 0.02, 0.01, 0.001] {
        for k in -40..40 {
            let (x, y) = (f64::from(k) * 0.0107, 2.0 - f64::from(k) * 0.0031);
            assert!(s.move_point(a, x, y, units_per_px, None));
            let lines = shown(&s, 3);
            assert!(lines.len() == 1 && lines[0].starts_with("→ C = ("), "{x}, {y}: {lines:?}");
        }
    }
}

#[test]
fn a_centroid_and_a_circumcenter_of_written_points_are_exact() {
    let triangle = ["A = (0, 0)", "B = (4, 0)", "C = (0, 2)"];
    assert_eq!(with(&triangle, "Tyngdepunkt(A, B, C)"), ["→ D = (4/3, 2/3)"]);
    assert_eq!(with(&triangle, "Tyngdepunkt(Mangekant(A, B, C))"), ["→ D = (4/3, 2/3)"]);
    // Tyngdepunktet i en firkant er ikke snittet av hjørnene.
    let square =
        ["A = (0, 0)", "B = (3, 0)", "C = (3, 1)", "D = (0, 3)", "t = Mangekant(A, B, C, D)"];
    assert_eq!(with(&square, "Tyngdepunkt(t)"), ["→ E = (5/4, 13/12)"]);
}

#[test]
fn a_circle_through_three_points_and_a_compass_circle_are_exact() {
    let triangle = ["A = (0, 0)", "B = (4, 0)", "C = (0, 2)"];
    let circle = "(x - 2)^2 + (y - 1)^2 = 5";
    assert_eq!(with(&triangle, "c := Sirkel(A, B, C)"), [format!("→ {circle}")]);
    assert_eq!(with(&triangle, "d := OmskrevetSirkel(A, B, C)"), [format!("→ {circle}")]);
    assert_eq!(with(&triangle, "p := Passer(A, B, C)"), ["→ x^2 + (y - 2)^2 = 16"]);
    // Punkter på en linje gir ingen sirkel.
    let line = ["A = (0, 0)", "B = (1, 1)", "C = (2, 2)"];
    assert!(!with(&line, "c := Sirkel(A, B, C)").iter().any(|l| l.starts_with("→ (")));
}

#[test]
fn a_measured_length_has_its_exact_form_first_and_approx_when_rounded() {
    let points = ["A = (0, 0)", "B = (4, 2)", "C = (1, 3)"];
    assert_eq!(with(&points, "Linjestykke(A, B)"), ["→ a = 2*sqrt(5)", "→ a ≈ 4.472"]);
    assert_eq!(with(&points, "Medianlinje(A, B, C)"), ["→ a = 5*sqrt(2)/2", "→ a ≈ 3.536"]);
    let half = with(&points, "Halvsirkel(A, B)");
    assert_eq!(half[0], "→ c = sqrt(5)*π", "{half:?}");
    assert!(half.len() == 2 && half[1].starts_with("→ c ≈ 7.02"), "{half:?}");
    // En hel lengde står med →, uten ≈-linje.
    assert_eq!(with(&["A = (0, 0)"], "Linjestykke(A, (3, 4))"), ["→ a = 5"]);
    assert_eq!(with(&points, "Sirkelbue(A, B, (-2, 4))"), ["→ c = sqrt(5)*π", "→ c ≈ 7.025"]);
    // En bue uten eksakt form står med ≈, ikke med → på det avrundede tallet, og ikke med `atan`,
    // som gir et annet tall i grader.
    let arc = with(&points, "Sirkelbue(A, B, (3, 4))");
    assert!(arc.len() == 1 && arc[0].starts_with("→ c ≈ 2.07"), "{arc:?}");
    assert_eq!(
        lines(&["A = (0, 0)", "B = (1, 1)", "s := Linjestykke(A, B)", "Lengde(s)"]),
        ["= sqrt(2)"]
    );
}

#[test]
fn the_area_and_perimeter_of_a_circle_are_exact() {
    assert_eq!(lines(&["c := Sirkel((0, 0), 2)", "Areal(c)"]), ["= 4*π"]);
    assert_eq!(lines(&["c := Sirkel((1, 1), 3)", "Omkrets(c)"]), ["= 6*π"]);
    assert_eq!(lines(&["A = (0, 0)", "B = (1, 2)", "c := Sirkel(A, B)", "Areal(c)"]), ["= 5*π"]);
}

#[test]
fn the_volume_of_a_sphere_cylinder_and_cone_is_exact() {
    let space = |rows: &[&str]| lines_on(SurfaceKind::Space, rows);
    assert_eq!(space(&["k := Kule((0, 0, 0), 2)", "Volum(k)"]), ["= 32*π/3"]);
    assert_eq!(space(&["s := Sylinder((0, 0, 0), (0, 0, 3), 2)", "Volum(s)"]), ["= 12*π"]);
    assert_eq!(space(&["j := Kjegle((0, 0, 0), (0, 0, 3), 2)", "Volum(j)"]), ["= 4*π"]);
    let solid = space(&["A = (0, 0, 0)", "B = (0, 0, 3)", "Sylinder(A, B, 1)"]);
    assert_eq!(solid[0], "→ figur1 = 3*π", "{solid:?}");
    assert!(solid[1].starts_with("→ figur1 ≈ 9.42"), "{solid:?}");
    // Kuben har ingen π; volumet står som før.
    assert_eq!(space(&["terning := Kube((0, 0, 1), 2)", "Volum(terning)"]), ["= 8"]);
}

#[test]
fn a_vector_written_with_three_numbers_is_exact_in_space() {
    let space = |rows: &[&str]| lines_on(SurfaceKind::Space, rows);
    assert_eq!(space(&["Vektor(1, 2, 3)"]), ["→ u = [1, 2, 3]"]);
    assert_eq!(space(&["u = Vektor(1, 2, 3)", "2u"]), ["→ v = [2, 4, 6]"]);
}

/// #7: skjæringer med en ellipse eller hyperbel gitt ved brennpunktene er eksakte når dataene er
/// det, som for samme kurve skrevet som likning.
#[test]
fn crossings_with_a_conic_given_by_its_foci_are_exact() {
    let hyperbola = ["F = (-5, 0)", "G = (5, 0)", "h = Hyperbel(F, G, 3)"];
    let crossing = with(&hyperbola, "Skjæring(h, y = x)");
    assert_eq!(crossing[0], "→ A = (-12*sqrt(7)/7, -12*sqrt(7)/7)", "{crossing:?}");
    assert!(crossing.contains(&"→ B = (12*sqrt(7)/7, 12*sqrt(7)/7)".to_owned()), "{crossing:?}");
    assert_eq!(crossing.len(), 2, "{crossing:?}");
    let inline = lines(&["Skjæring(Hyperbel((-5, 0), (5, 0), 3), y = 2)"]);
    assert_eq!(inline[0], "→ A = (-3*sqrt(5)/2, 2)", "{inline:?}");
    let ellipse = lines(&["k = Ellipse((-1, 0), (1, 0), (0, sqrt(3)))", "Skjæring(k, x = 1)"]);
    assert_eq!(ellipse[0], "→ A = (1, -3/2)", "{ellipse:?}");
    // Med desimaltall står punktene som grafikken fant dem.
    let decimal = lines(&["h = Hyperbel((-5, 0), (5, 0), 3.5)", "Skjæring(h, y = 1)"]);
    assert!(decimal.iter().all(|l| approx(l)), "{decimal:?}");
}

/// #7: glideren `a` endres, og svaret følger. Et `a` som ikke gir noe kjeglesnitt, gir ingen punkter.
#[test]
fn a_crossing_with_a_conic_follows_the_slider() {
    let mut s = Session::new();
    for (i, text) in
        ["a = 3", "h = Hyperbel((-5, 0), (5, 0), a)", "Skjæring(h, y = 1)"].iter().enumerate()
    {
        put_at(&mut s, i + 1, text);
    }
    assert_eq!(shown(&s, 3)[0], "→ A = (-3*sqrt(17)/4, 1)");
    put_at(&mut s, 1, "a = 4");
    assert_eq!(shown(&s, 3)[0], "→ A = (-4*sqrt(10)/3, 1)");
    put_at(&mut s, 1, "a = 6");
    assert!(shown(&s, 3).iter().all(|l| !l.starts_with('→') || approx(l)), "{:?}", shown(&s, 3));
}

/// To aksepunkter så tett i forhold til koordinatene at begge kandidatene passer med tallene: vi vet
/// ikke hvilken figuren har, så svaret står med ≈, aldri med en eksakt form som kan være feil.
#[test]
fn candidates_too_close_to_tell_apart_give_approx() {
    let far = ["F = (1000000000, 0)", "G = (1000000001, 0)", "h = Hyperbel(F, G, 1/4)"];
    for row in ["Aksepunkt(h)", "Brennpunkt(h)"] {
        let shown = with(&far, row);
        assert!(shown.iter().all(|l| approx(l)), "{row}: {shown:?}");
    }
    // Begge røttene der linjen går gjennom kula, passer med tallene ved 10^10.
    let sphere = ["k := Kule((10000000000, 0, 0), 1)", "l := Linje((0, 0, 0), (1, 0, 0))"];
    let mut rows = sphere.to_vec();
    rows.push("Skjæring(k, l)");
    let shown = lines_on(SurfaceKind::Space, &rows);
    assert!(shown.iter().all(|l| approx(l)), "{shown:?}");
}

/// Et mål regnet med flyttall står med → bare når motoren har vist at det er den eksakte formen;
/// et tall innenfor en toleranse er ikke nok.
#[test]
fn a_measure_is_exact_only_when_it_is_the_exact_form() {
    let points = ["A = (0, 0)", "B = (1000000, 1)"];
    assert_eq!(with(&points, "Linjestykke(A, B)"), ["→ a = sqrt(1000000000001)", "→ a ≈ 1·10^6"]);
    assert_eq!(with(&["A = (1, 2)"], "LinjestykkeMedLengde(A, 3)"), ["→ a = 3"]);
    assert_eq!(with(&["A = (1, 2)"], "LinjestykkeMedLengde(A, 1/3)")[0], "→ a = 1/3");
    let space = |rows: &[&str]| lines_on(SurfaceKind::Space, rows);
    assert_eq!(space(&["M = (0, 0, 0)", "Kube(M, 2)"]), ["→ figur1 = 8"]);
}

/// Et punkt regnet ut med flyttall uten eksakt form står med ≈, også når tallene ser runde ut:
/// et punkt skrevet med flere siffer enn de tolv figuren regner tallet til, er ikke det runde
/// tallet.
#[test]
fn a_computed_point_without_exact_form_has_approx() {
    let near = |a: &str, row: &str| with(&[a], row);
    assert_eq!(near("A = (2.4999999999996, 1)", "Midtpunkt(A, (0.5, 0))"), ["→ B ≈ (1.5, 0.5)"]);
    assert_eq!(near("A = (1.9999999999996, 1)", "Midtpunkt(A, (0, 0))"), ["→ B ≈ (1, 0.5)"]);
    let rounded = lines(&["Tyngdepunkt((0.5, 0), (1, 0), (0, 1))"]);
    assert_eq!(rounded, ["→ A ≈ (0.5, 0.333)"]);
    assert_eq!(lines(&["Vektor((0, 0), (1, 2))"]), ["→ u = [1, 2]"]);
}

/// Et innskrevet desimaltall er et eksakt tall (`docs/ARCHITECTURE.md`, «Desimaltall i en CAS-rad
/// gir desimalsvar»): svaret skrives med desimaler og står med → når ingen siffer er avrundet bort.
#[test]
fn a_written_decimal_is_an_exact_number() {
    let cases: [(&[&str], &str, &[&str]); 12] = [
        (&[], "Midtpunkt((2.5, 1), (3, 2))", &["→ A = (2.75, 1.5)"]),
        (&[], "Speil((2.5, 1), (0, 0))", &["→ A = (-2.5, -1)"]),
        (&[], "Skjæring(Linje((2.5, 0), (2.5, 2)), Linje((0, 1), (4, 1)))", &["→ A = (2.5, 1)"]),
        (&["f(x) := 0.5x + 1"], "Skjæring(f, y = 2)", &["→ A = (2, 2)"]),
        (
            &["f(x) := x^2 - 1", "g(x) := 0.5x + 0.5"],
            "Skjæring(f, g)",
            &["→ A = (-1, 0)", "→ B = (1.5, 1.25)"],
        ),
        (&["A = (2, 1)", "B = (4.5, 1)"], "Roter(B, A, 90°)", &["→ B' = (2, 3.5)"]),
        (&["B = (4, 1)"], "Speil(B, y = 0.5x)", &["→ B' = (3.2, 2.6)"]),
        (
            &["A = (2, 1)", "C = (0.5, 1)", "M = Midtpunkt(A, C)"],
            "Vektor(A, M)",
            &["→ u = [-0.75, 0]"],
        ),
        (&[], "Linjestykke((0, 0), (2.5, 0))", &["→ a = 2.5"]),
        (&["A = (2.5, 1)", "B = (3, 2)"], "Linjestykke(A, B)", &["→ a ≈ 1.118"]),
        (&["A = (0, 0)"], "PunktIAvstand(A, 3, π/2)", &["→ B = (0, 3)"]),
        (&[], "Sentrum(Ellipse((0, 0), (4, 0), 3))", &["→ A = (2, 0)"]),
    ];
    for (before, row, want) in cases {
        assert_eq!(with(before, row), want, "{row}");
    }
    let space = |rows: &[&str]| lines_on(SurfaceKind::Space, rows);
    assert_eq!(space(&["Linjestykke((0, 0, 0), (3, 4, 0))"]), ["→ a = 5"]);
    assert_eq!(space(&["Linjestykke((0, 0, 0), (2.5, 0, 0))"]), ["→ a = 2.5"]);
    let root = space(&["Linjestykke((0, 0, 0), (1, 1, 1))"]);
    assert_eq!(root, ["→ a = sqrt(3)", "→ a ≈ 1.732"]);
    // Også når raden regnes numerisk.
    let mut s = Session::new();
    s.cas_eval(1, "Midtpunkt((0, 0), (3, 0))", CasMode::Numeric);
    s.cas_eval(2, "Tyngdepunkt((0, 0), (1, 0), (0, 1))", CasMode::Numeric);
    assert_eq!(shown(&s, 1), ["→ A = (1.5, 0)"]);
    assert!(shown(&s, 2)[0].starts_with("→ B ≈ (0.33"), "{:?}", shown(&s, 2));
}

/// Aksepunktene til et kjeglesnitt skrevet som likning uten `xy`-ledd er eksakte, også for en
/// parabel, med desimaltall og for et dreid kjeglesnitt med pene akser.
#[test]
fn the_vertices_of_a_conic_given_by_an_equation_are_exact() {
    let cases: [(&str, &[&str]); 4] = [
        (
            "d: x^2/9 + y^2/4 = 1",
            &["→ A = (-3, 0)", "→ B = (3, 0)", "→ C = (0, -2)", "→ D = (0, 2)"],
        ),
        (
            "d: 0.25x^2 + y^2 = 0.25",
            &["→ A = (-1, 0)", "→ B = (1, 0)", "→ C = (0, -0.5)", "→ D = (0, 0.5)"],
        ),
        ("d: y = 2x^2 - 4x + 1", &["→ A = (1, -1)"]),
        ("d: x = (y - 1)^2 + 2", &["→ A = (2, 1)"]),
    ];
    for (conic, want) in cases {
        assert_eq!(with(&[conic], "Aksepunkt(d)"), want, "{conic}");
    }
    let turned = with(&["d: x^2 + x*y + y^2 = 3"], "Aksepunkt(d)");
    assert_eq!(
        turned,
        [
            "→ A = (-sqrt(3), sqrt(3))",
            "→ B = (sqrt(3), -sqrt(3))",
            "→ C = (-1, -1)",
            "→ D = (1, 1)"
        ]
    );
}

/// Innsenter, hjørnene i en regulær mangekant, brennpunktet og toppunktet i en parabel, aksepunktene
/// i et kjeglesnitt skrevet i kallet og medianen er eksakte, med punktene skrevet med navn eller i
/// kallet.
#[test]
fn more_figure_points_of_written_points_are_exact() {
    let abc = ["A = (0, 0)", "B = (2, 0)", "C = (0, 2)"];
    let square = ["A = (1, 2)", "B = (3, 0)"];
    let parabola = ["F = (1, 2)", "p = Parabel(F, y = 0)"];
    let hexagon = ["A = (0, 0)", "B = (2, 0)", "m = RegulærMangekant(A, B, 6)"];
    let cases: [(&[&str], &str, &[&str]); 10] = [
        (&[], "Innsenter((0, 0), (4, 0), (0, 3))", &["→ A = (1, 1)"]),
        (&hexagon, "Hjørne(m, 3)", &["→ G = (3, sqrt(3))"]),
        (&abc, "Innsenter(A, B, C)", &["→ D = (2 - sqrt(2), 2 - sqrt(2))"]),
        (&[], "Hjørne(RegulærMangekant((1.5, 2), (2.5, 0), 4), 3)", &["→ A = (4.5, 1)"]),
        (
            &square,
            "RegulærMangekant(A, B, 4)",
            &["→ mangekant1 = 8", "→ C = (5, 2)", "→ D = (3, 4)"],
        ),
        (&parabola, "Brennpunkt(p)", &["→ A = (1, 2)"]),
        (&parabola, "Aksepunkt(p)", &["→ A = (1, 1)"]),
        (&[], "Aksepunkt(Parabel((1.5, 2), y = 0))", &["→ A = (1.5, 1)"]),
        (&[], "Medianlinje((0.5, 0), (1, 0), (0, 1))", &["→ a = 0.5"]),
        (&[], "Medianlinje((0, 0), (4, 0), (0, 6))", &["→ a = sqrt(13)", "→ a ≈ 3.606"]),
    ];
    for (before, row, want) in cases {
        assert_eq!(with(before, row), want, "{row}");
    }
    let ellipse = with(&[], "Aksepunkt(Ellipse((1.5, 2), (4.5, 6), 4))");
    assert_eq!(ellipse[..2], ["→ A = (0.6, 0.8)", "→ B = (5.4, 7.2)"], "{ellipse:?}");
    assert!(ellipse[2..].iter().all(|l| approx(l)), "{ellipse:?}");
}

/// Speil, Roter, Forskyv, Skaler, Hjørne og Sentrum av punkter skrevet med hele tall og brøker gir
/// eksakte svar, også når speilet, sentrumet eller vektoren står i kallet.
#[test]
fn transformations_of_written_points_are_exact() {
    let ab = ["A = (2, 1)", "B = (4, 1)", "P = (1, 3)"];
    let cases = [
        ("g: y = x - 1", "Speil(P, g)", "(4, 0)"),
        ("h: 2x + 3y = 6", "Speil(B, h)", "(32/13, -17/13)"),
        ("Q = (0, 0)", "Speil(P, (0, 0))", "(-1, -3)"),
        ("Q = (0, 0)", "Speil(P, Linje((0, 0), (1, 2)))", "(9/5, 13/5)"),
        ("Q = (0, 0)", "Roter(B, A, 30°)", "(2 + sqrt(3), 2)"),
        ("Q = (0, 0)", "Roter(B, A, π/3)", "(3, 1 + sqrt(3))"),
        ("Q = (0, 0)", "Skaler(B, A, 1/3)", "(8/3, 1)"),
        ("u = Vektor(A, B)", "Forskyv(P, u)", "(3, 3)"),
        ("Q = (0, 0)", "Forskyv(P, Vektor((1, 1)))", "(2, 4)"),
        ("q := Mangekant((0, 0), (4, 0), (0, 3))", "Hjørne(q, 3)", "(0, 3)"),
        ("Q = (0, 0)", "Hjørne(Mangekant((5, 5), (6, 5), (5, 6)), 1)", "(5, 5)"),
        ("k = Ellipse((-3, 0), (3, 0), 5)", "Sentrum(k)", "(0, 0)"),
    ];
    for (before, row, want) in cases {
        let mut rows = ab.to_vec();
        rows.push(before);
        // Navnet på punktet avhenger av raden; tegnet og verdien er det testen gjelder.
        let shown = with(&rows, row);
        let exact = shown.len() == 1 && shown[0].starts_with("→ ") && !approx(&shown[0]);
        assert!(exact && shown[0].ends_with(&format!(" = {want}")), "{row}: {shown:?}");
    }
}

/// I grader er en vinkel uten ° grader, som i figuren.
#[test]
fn a_rotation_reads_the_angle_in_the_angle_unit() {
    let mut s = Session::new();
    let mut settings = s.settings();
    settings.angle_unit = setika_doc::AngleUnit::Degrees;
    s.set_settings(settings);
    for (i, text) in
        ["A = (2, 1)", "B = (4, 1)", "Roter(B, A, 90)", "Roter(B, (0, 0), 30)"].iter().enumerate()
    {
        put_at(&mut s, i + 1, text);
    }
    assert_eq!(shown(&s, 3), ["→ B' = (2, 3)"]);
    assert_eq!(shown(&s, 4), ["→ C = (2*sqrt(3) - 1/2, 2 + sqrt(3)/2)"]);
}

/// En vinkel eller lengde målt i figuren går eksakt inn i `Roter`, `Skaler` og `PunktIAvstand`, eller
/// svaret står med ≈: aldri figurens flyttall som brøk (`cos(463647609001/500000000000)`, G15).
#[test]
fn a_measured_number_in_a_transformation_is_exact_or_approximate() {
    let figure = ["P = (0, 0)", "Q = (3, 0)", "S = (0, 4)", "T = (1, 1)", "f(x) = x^3 - x - 1"];
    let cases: &[(&str, &str, &str)] = &[
        ("α = Vinkel(P, Q, S)", "Roter(P, Q, α)", "= (6/5, -12/5)"),
        ("α = Vinkel(P, Q, S)", "Roter(P, Q, -α)", "= (6/5, 12/5)"),
        ("α = Vinkel(P, Q, S)", "PunktIAvstand(P, 2, α)", "= (6/5, 8/5)"),
        ("α = Vinkel(Q, P, S)", "Roter(Q, P, α)", "= (0, 3)"),
        ("α = Vinkel(Q, P, S)", "Roter(Q, P, α/3)", "= (3*sqrt(3)/2, 3/2)"),
        ("α = Vinkel((1, 0), P, (1, 1))", "Roter(Q, P, α)", "= (3*sqrt(2)/2, 3*sqrt(2)/2)"),
        ("α = Vinkel(Linje(P, Q), Linje(P, S))", "Roter(Q, P, α)", "= (0, 3)"),
        ("k = 2", "Roter(P, Q, Vinkel(P, Q, S))", "= (6/5, -12/5)"),
        ("s = Linjestykke(P, S)", "Skaler(Q, P, s)", "= (12, 0)"),
        ("s = Linjestykke(P, T)", "Skaler(Q, P, s)", "= (3*sqrt(2), 0)"),
        ("d = Avstand(P, T)", "Skaler(Q, P, d)", "= (3*sqrt(2), 0)"),
        ("k = 2", "PunktIAvstand(P, Avstand(P, S), 0)", "= (4, 0)"),
        ("d = Avstand(P, (0, 2.5))", "Skaler(T, P, d)", "= (2.5, 2.5)"),
        ("k = 2", "Skaler(T, P, Avstand(P, (0, 2.5)))", "= (2.5, 2.5)"),
        // Et punkt funnet numerisk har ingen eksakt avstand eller vinkel.
        ("N = Nullpunkt(f)", "Skaler(Q, P, Avstand(P, N))", "≈ (3.974, 0)"),
        ("N = Nullpunkt(f)", "Roter(Q, P, Vinkel(P, S, N))", "≈ (2.848, 0.943)"),
    ];
    for (before, row, want) in cases {
        let mut rows = figure.to_vec();
        rows.push(before);
        let shown = with(&rows, row);
        assert!(shown.len() == 1 && shown[0].ends_with(want), "{before}, {row}: {shown:?}");
    }
}

/// I grader er en målt vinkel et antall grader, og dreiningen er den samme.
#[test]
fn a_measured_angle_turns_the_same_in_degrees() {
    let mut s = Session::new();
    let mut settings = s.settings();
    settings.angle_unit = setika_doc::AngleUnit::Degrees;
    s.set_settings(settings);
    let rows = [
        "P = (0, 0)",
        "Q = (3, 0)",
        "S = (0, 4)",
        "α = Vinkel(P, Q, S)",
        "β = Vinkel(Q, P, S)",
        "Roter(P, Q, α)",
        "Roter(P, Q, Vinkel(P, Q, S))",
        "Roter(Q, P, β - 60)",
        "PunktIAvstand(P, 2, α)",
    ];
    for (i, text) in rows.iter().enumerate() {
        put_at(&mut s, i + 1, text);
    }
    assert_eq!(shown(&s, 6), ["→ P' = (6/5, -12/5)"]);
    assert_eq!(shown(&s, 7), ["→ A = (6/5, -12/5)"]);
    assert_eq!(shown(&s, 8), ["→ Q' = (3*sqrt(3)/2, 3/2)"]);
    assert_eq!(shown(&s, 9), ["→ B = (6/5, 8/5)"]);
}

#[test]
fn a_constructed_point_used_further_keeps_exact_answers() {
    let abc = ["A = (0, 0)", "B = (4, 0)", "C = (0, 3)"];
    let then = |source: &[&str], row: &str| {
        let mut rows = abc.to_vec();
        rows.extend_from_slice(source);
        with(&rows, row)
    };
    let mirrored = ["M = Speil(C, Linje(A, B))"];
    assert_eq!(then(&mirrored, "Midtpunkt(M, C)"), ["→ D = (0, 0)"]);
    assert_eq!(then(&mirrored, "Linjestykke(M, A)"), ["→ a = 3"]);
    assert_eq!(then(&["M = Roter(B, A, 90°)"], "Midtpunkt(M, C)"), ["→ D = (0, 7/2)"]);
    let crossing = ["M = Skjæring(Linje(A, C), Linje(B, (0, 0)))"];
    assert_eq!(then(&crossing, "Speil(M, (1, 1))"), ["→ M' = (2, 2)"]);
    let square = ["q = RegulærMangekant(A, B, 4)", "M = Hjørne(q, 3)"];
    assert_eq!(then(&square, "Midtpunkt(M, C)"), ["→ F = (2, 7/2)"]);
    assert_eq!(
        then(&["M = Tyngdepunkt(A, B, C)"], "Linjestykke(M, A)"),
        ["→ a = 5/3", "→ a ≈ 1.667"]
    );
    // Lengden har en rot: den står eksakt, med ≈ under.
    assert_eq!(
        then(&["M = Innsenter(A, B, C)"], "Linjestykke(M, A)"),
        ["→ a = sqrt(2)", "→ a ≈ 1.414"]
    );
    let conic = ["d: x^2/9 + y^2/4 = 1", "Aksepunkt(d)"];
    assert_eq!(with(&conic, "Midtpunkt(A, C)"), ["→ E = (-3/2, -1)"]);
    // Desimaltall: svaret står med desimaler, eksakt bare når ingenting er avrundet.
    let decimal =
        |source: &str, row: &str| with(&["A = (0, 0)", "B = (2.5, 0)", "C = (0, 6)", source], row);
    assert_eq!(decimal("M = Roter(B, A, 90°)", "Midtpunkt(M, C)"), ["→ D = (0, 4.25)"]);
    assert_eq!(decimal("M = Omsenter(A, B, C)", "Linjestykke(M, A)"), ["→ a = 3.25"]);
    assert_eq!(decimal("M = Tyngdepunkt(A, B, C)", "Linjestykke(M, A)"), ["→ a ≈ 2.167"]);
    // En kjede av konstruerte punkter.
    let chain = [
        "B = (4, 0)",
        "P = Speil(B, (1, 1))",
        "Q = Speil(P, (2, 3))",
        "R = Speil(Q, (0, 5))",
        "T = Speil(R, (1, 1))",
        "U = Speil(T, (1, 2))",
    ];
    assert_eq!(with(&chain, "Midtpunkt(U, (0, 0))"), ["→ A = (-3, 4)"]);
    // Punkter med røtter bygger videre: midtpunktet mellom nullpunktene er eksakt.
    let zeros = ["f(x) := x^2 - 2", "Nullpunkt(f)"];
    assert_eq!(with(&zeros, "Midtpunkt(A, B)"), ["→ C = (0, 0)"]);
}

#[test]
fn a_constructed_point_follows_when_a_point_it_builds_on_is_moved() {
    let mut s = Session::new();
    let rows =
        ["A = (0, 0)", "B = (4, 0)", "C = (0, 3)", "M = Speil(C, Linje(A, B))", "Midtpunkt(M, C)"];
    for (i, text) in rows.iter().enumerate() {
        put_at(&mut s, i + 1, text);
    }
    assert_eq!(shown(&s, 5), ["→ D = (0, 0)"]);
    put_at(&mut s, 3, "C = (2, 5)");
    assert_eq!(shown(&s, 5), ["→ D = (2, 0)"]);
    put_at(&mut s, 3, "C = (2.5, 5)");
    assert_eq!(shown(&s, 5), ["→ D = (2.5, 0)"]);
}

/// Med desimalsvar står et eksakt skjæringspunkt med desimaler og →, og med ≈ når det er avrundet.
#[test]
fn an_exact_crossing_has_gives_with_decimal_answers() {
    let mut s = Session::new();
    let mut settings = s.settings();
    settings.answer_form = setika_doc::AnswerForm::Decimal;
    s.set_settings(settings);
    let rows =
        ["f(x) := x^2 - 4", "g(x) := x + 2", "Skjæring(f, g)", "h(x) := x^2 - 2", "Nullpunkt(h)"];
    for (i, text) in rows.iter().enumerate() {
        put_at(&mut s, i + 1, text);
    }
    assert_eq!(shown(&s, 3), ["→ A = (-2, 0)", "→ B = (3, 5)"]);
    let zeros = shown(&s, 5);
    assert!(zeros.contains(&"→ D ≈ (1.414, 0)".to_owned()), "{zeros:?}");
}

/// Et punkt regnet ut fra desimaltall står med desimaler videre i kjeden, også når koordinatene
/// blir hele tall underveis (`M = (1, 7)`).
#[test]
fn a_point_built_from_decimals_gives_decimals_further() {
    let mirrored = ["A = (0, 0)", "B = (0.5, 3.5)", "M = Speil(A, B)"];
    assert_eq!(with(&mirrored, "Midtpunkt(M, A)"), ["→ C = (0.5, 3.5)"]);
    let twice = ["A = (0, 0)", "B = (0.5, 3.5)", "M = Speil(A, B)", "N = Speil(A, M)"];
    assert_eq!(with(&twice, "Midtpunkt(N, (1, 0))"), ["→ C = (1.5, 7)"]);
    let crossing = ["f(x) = 0.5x + 1", "g(x) = -0.5x + 3", "S = Skjæring(f, g)"];
    assert_eq!(with(&crossing, "Midtpunkt(S, (1, 0))"), ["→ A = (1.5, 1)"]);
    // Raden som lager punktet, gir det videre med desimaler, også til mål.
    let measured = ["A = (0, 0)", "C = (0, 3)", "M = Speil(A, (0.5, 1.5))"];
    assert_eq!(with(&measured, "x(M)/2"), ["= 0.5"]);
    let area = with(&measured, "Areal(Mangekant(M, A, C))");
    assert!(area.len() == 1 && area[0].ends_with(" 1.5"), "{area:?}");
    // Uten desimaltall står svaret med brøk.
    let whole = ["A = (0, 0)", "B = (1, 7)", "M = Speil(A, B)"];
    assert_eq!(with(&whole, "Midtpunkt(M, (1, 0))"), ["→ C = (3/2, 7)"]);
}

/// Rader med en kjede av konstruerte punkter, der svaret i rad 5 er `2B`.
const CHAIN: [&str; 5] =
    ["A = (0, 0)", "B = (1, 3)", "M = Speil(A, B)", "N = Speil(A, M)", "Midtpunkt(N, A)"];

fn chain(s: &mut Session, b: &str) {
    for (i, text) in CHAIN.iter().enumerate() {
        put_at(s, i + 1, if i == 1 { b } else { text });
    }
}

// Svarene for konstruerte punkter huskes bare mens én verdi regnes ut, så de følger alt som endrer
// figuren. Hver test regner svaret først, så minnet ville hatt det gamle punktet.

#[test]
fn a_constructed_point_follows_a_dragged_point() {
    let mut s = Session::new();
    chain(&mut s, "B = (1, 3)");
    assert_eq!(shown(&s, 5), ["→ C = (2, 6)"]);
    assert!(s.move_point(id(&s, "B"), 2.0, 1.0, 0.01, None));
    assert_eq!(shown(&s, 5), ["→ C = (4, 2)"]);
}

#[test]
fn a_constructed_point_follows_an_edited_row() {
    let mut s = Session::new();
    chain(&mut s, "B = (1, 3)");
    assert_eq!(shown(&s, 5), ["→ C = (2, 6)"]);
    put_at(&mut s, 2, "B = (0.5, 3.5)");
    assert_eq!(shown(&s, 5), ["→ C = (1, 7)"]);
    put_at(&mut s, 2, "B = (1/3, 1)");
    assert_eq!(shown(&s, 5), ["→ C = (2/3, 2)"]);
}

#[test]
fn a_constructed_point_follows_a_slider() {
    let mut s = Session::new();
    let rows = [
        "a = 3",
        "h = Hyperbel((-5, 0), (5, 0), a)",
        "S = Skjæring(h, y = 1)",
        "Midtpunkt(S, (0, 1))",
    ];
    for (i, text) in rows.iter().enumerate() {
        put_at(&mut s, i + 1, text);
    }
    assert!(matches!(s.cas_show(1, true), setika_api::CasResult::Ok { .. }));
    assert_eq!(shown(&s, 4), ["→ B = (-3*sqrt(17)/8, 1)"]);
    assert!(s.set_slider(id(&s, "a"), 4.0, None));
    assert_eq!(shown(&s, 4), ["→ B = (-2*sqrt(10)/3, 1)"]);
}

#[test]
fn a_constructed_point_follows_a_deleted_object() {
    // Raden etter, som bygger på objektet, går med. Et nytt objekt får samme navn, men en ny id:
    // id-er brukes aldri om igjen i et dokument, så minnet (etter id) kan ikke gi det slettede
    // punktet. Et annet dokument kan ha samme id-er; det dekker testene for nytt dokument og to økter.
    let mut s = Session::new();
    chain(&mut s, "B = (1, 3)");
    assert_eq!(shown(&s, 5), ["→ C = (2, 6)"]);
    let old = id(&s, "N");
    assert!(s.cas_delete(4));
    assert_eq!(s.cas_rows().len(), 3);
    put_at(&mut s, 4, "N = Speil(A, (5, 5))");
    put_at(&mut s, 5, "Midtpunkt(N, A)");
    assert_ne!(id(&s, "N"), old);
    assert_eq!(shown(&s, 5), ["→ C = (5, 5)"]);
}

#[test]
fn a_constructed_point_follows_a_new_document() {
    let mut s = Session::new();
    chain(&mut s, "B = (1, 3)");
    assert_eq!(shown(&s, 5), ["→ C = (2, 6)"]);
    s.new_document();
    chain(&mut s, "B = (3, 1)");
    assert_eq!(shown(&s, 5), ["→ C = (6, 2)"]);
}

/// I webappen kan flere dokumenter dele tråd. To økter med de samme objektene og ulike tall gir
/// hver sine svar, også når de regnes vekselvis.
#[test]
fn two_documents_on_one_thread_keep_their_own_answers() {
    let (mut s, mut t) = (Session::new(), Session::new());
    chain(&mut s, "B = (1, 3)");
    chain(&mut t, "B = (3, 1)");
    for k in 1..=4 {
        let x = f64::from(k);
        assert!(s.move_point(id(&s, "B"), x, 3.0, 0.01, None));
        assert!(t.move_point(id(&t, "B"), 3.0, x, 0.01, None));
        assert_eq!(shown(&s, 5), [format!("→ C = ({}, 6)", 2 * k)]);
        assert_eq!(shown(&t, 5), [format!("→ C = (6, {})", 2 * k)]);
    }
}

/// Med desimalsvar i dokumentet står et eksakt figursvar med desimaler: med → når ingen siffer er
/// avrundet bort, ellers med ≈. En linje står eksakt, som før.
#[test]
fn exact_figure_answers_follow_the_decimal_answer_form() {
    let shown_decimal = |row: &str| {
        let mut s = Session::new();
        let mut settings = s.settings();
        settings.answer_form = setika_doc::AnswerForm::Decimal;
        s.set_settings(settings);
        put_at(&mut s, 1, row);
        shown(&s, 1)
    };
    assert_eq!(shown_decimal("Omsenter((0, 0), (4, 0), (0, 3))"), ["→ A = (2, 1.5)"]);
    assert_eq!(shown_decimal("Midtpunkt((0, 0), (3, 1))"), ["→ A = (1.5, 0.5)"]);
    assert_eq!(shown_decimal("Tyngdepunkt((0, 0), (4, 0), (0, 2))"), ["→ A ≈ (1.333, 0.667)"]);
    assert_eq!(
        shown_decimal("Sirkel((0, 0), (4, 0), (0, 3))"),
        ["→ c: (x - 2)^2 + (y - 1.5)^2 = 6.25"]
    );
    assert_eq!(shown_decimal("Sirkel((0, 0), (1, 0), (1/2, 3/10))")[0].chars().next(), Some('≈'));
    assert_eq!(shown_decimal("Linje((1, 2), (4, 6))"), ["→ l: y = 4*x/3 + 2/3"]);
}

/// #87: punktene en rad lager står med svarrundingen, ikke med de ti sifrene Egenskaper viser,
/// både i numerisk modus og når punktet bare finnes som desimaltall.
#[test]
fn the_points_a_row_makes_follow_the_answer_rounding() {
    let mut s = Session::new();
    put_at(&mut s, 1, "g(x) := x^3 - 6x");
    s.cas_eval(2, "Ekstremalpunkt(g)", CasMode::Numeric);
    s.cas_eval(3, "Nullpunkt(g)", CasMode::Numeric);
    put_at(&mut s, 4, "Skjæring(g, y = 1)");
    assert_eq!(
        shown(&s, 2),
        [
            "≈ {Toppunkt = (-1.414, 5.657), Bunnpunkt = (1.414, -5.657)}",
            "→ A ≈ (-1.414, 5.657)",
            "→ B ≈ (1.414, -5.657)"
        ]
    );
    assert!(shown(&s, 3).contains(&"→ C ≈ (-2.449, 0)".to_owned()), "{:?}", shown(&s, 3));
    assert_eq!(shown(&s, 4), ["→ F ≈ (-2.361, 1)", "→ G ≈ (-0.167, 1)", "→ H ≈ (2.529, 1)"]);
}

/// #52: et punkt funnet numerisk står med ≈ også når en senere rad bruker det, i koordinaten, med
/// navnet alene og i en linje gjennom det. Et punkt med eksakt form gir koordinaten eksakt, ikke
/// flyttallet i figuren.
#[test]
fn a_point_found_numerically_stays_approximate_in_later_rows() {
    let mut s = Session::new();
    put_at(&mut s, 1, "f(x) := e^(x+1) + x");
    put_at(&mut s, 2, "g(x) := 0");
    put_at(&mut s, 3, "D = Skjæring(f, g)");
    put_at(&mut s, 4, "x(D)");
    put_at(&mut s, 5, "Linje(D, (1, 1))");
    put_at(&mut s, 6, "h(x) := x^5 + x - 1");
    put_at(&mut s, 7, "N = Skjæring(h, g)");
    put_at(&mut s, 8, "Linje(N, (0, 0))");
    put_at(&mut s, 9, "k(x) := e^(x - 1 - 1/10^17) - 1");
    put_at(&mut s, 10, "E = Skjæring(k, g)");
    put_at(&mut s, 11, "x(E)");
    put_at(&mut s, 12, "A = (1/3, 2)");
    put_at(&mut s, 13, "x(A) + y(A)");
    assert_eq!(shown(&s, 4), ["≈ -1"]);
    assert!(shown(&s, 5).iter().all(|l| approx(l)), "{:?}", shown(&s, 5));
    assert!(shown(&s, 8).iter().all(|l| approx(l)), "{:?}", shown(&s, 8));
    assert_eq!(shown(&s, 11)[0], "= 100000000000000001/100000000000000000");
    assert_eq!(shown(&s, 13), ["= 7/3"]);
}

/// #46: brøkene i likningen til et kjeglesnitt er funnet fra flyttall. En likning eleven skrev, med
/// et tall som ligger nær en enkel brøk, står med ≈ og ikke som den enkle brøken med →, og det
/// samme gjelder en ellipse fra brennpunktene.
#[test]
fn a_conic_equation_near_a_simple_fraction_is_not_shown_as_that_fraction() {
    let mut s = Session::new();
    put_at(&mut s, 1, "c: x^2 + y^2 = 1 + 1/10^13");
    put_at(&mut s, 2, "e1: x^2/4 + y^2 = 1 + sqrt(2)/10^12");
    put_at(&mut s, 3, "d: x^2 + y^2 = cos(1/10^7)");
    put_at(&mut s, 4, "m: x^2 + 3y^2 = 7/3");
    put_at(&mut s, 5, "Ellipse((-1, 0), (1, 0), 2 + 1/10^13)");
    put_at(&mut s, 6, "Ellipse((-1, 0), (1, 0), 2)");
    assert_eq!(shown(&s, 6), ["→ g: x^2/4 + y^2/3 = 1"]);
    for n in [1, 2, 3, 5] {
        assert!(shown(&s, n).iter().all(|l| approx(l)), "{n}: {:?}", shown(&s, n));
    }
    assert_eq!(shown(&s, 4), ["→ m: x^2/(7/3) + y^2/(7/9) = 1"]);
    // Objektlista viser heller ikke brøkformen som eksakt verdi.
    let exact = |name: &str| {
        let o = s.objects().into_iter().find(|o| o.name.as_deref() == Some(name)).expect("objekt");
        o.exact_value.map(|v| v.text)
    };
    assert_eq!(exact("c"), None);
    assert!(exact("m").is_some());
}

/// #8 (a): asymptotene og eksentrisiteten til et kjeglesnitt gitt ved brennpunktene er eksakte, og
/// tallene er kontrollert mot figuren.
#[test]
fn asymptotes_and_eccentricity_from_the_foci_are_exact() {
    let mut s = Session::new();
    put_at(&mut s, 1, "h: Hyperbel((-5, 0), (5, 0), 3)");
    put_at(&mut s, 2, "Asymptote(h)");
    put_at(&mut s, 3, "Eksentrisitet(h)");
    put_at(&mut s, 4, "k: Ellipse((-3, 0), (3, 0), 5)");
    put_at(&mut s, 5, "E2 = Eksentrisitet(k)");
    put_at(&mut s, 6, "E2 + 1");
    put_at(&mut s, 7, "Eksentrisitet(Ellipse((0, 0), (1, 1), 2))");
    put_at(&mut s, 8, "q: Hyperbel((1, 1), (4, 5), 2)");
    put_at(&mut s, 9, "Asymptote(q)");
    let lines = shown(&s, 2);
    assert!(lines.contains(&"→ l: y = -4*x/3".to_owned()), "{lines:?}");
    assert!(lines.contains(&"→ m: y = 4*x/3".to_owned()), "{lines:?}");
    assert_eq!(shown(&s, 3), ["→ 5/3", "≈ 1.667"]);
    assert_eq!(shown(&s, 5), ["→ E2 = 3/5"]);
    assert_eq!(shown(&s, 6), ["= 8/5"]);
    assert_eq!(shown(&s, 7), ["→ sqrt(2)/4", "≈ 0.354"]);
    let lines = shown(&s, 9);
    assert!(lines.iter().any(|l| l.ends_with("y = 7*x/24 + 109/48")), "{lines:?}");
    assert!(lines.iter().any(|l| l.ends_with("x = 5/2")), "{lines:?}");
}

/// #94: et figurpunkt med eksakt form som står med desimaler fordi raden er satt til det
/// (dokumentets svarform eller byttet), sier ikke «Svaret finnes bare som desimaltall». Et punkt
/// som bare er funnet numerisk, sier det fortsatt.
#[test]
fn a_figure_point_shown_as_decimals_by_choice_is_not_only_a_decimal() {
    let form_of = |rows: &[&str], decimal: bool| {
        let mut s = Session::new();
        if decimal {
            let mut settings = s.settings();
            settings.answer_form = setika_doc::AnswerForm::Decimal;
            s.set_settings(settings);
        }
        for (i, row) in rows.iter().enumerate() {
            put_at(&mut s, i + 1, row);
        }
        let row = s.cas_rows().last().cloned().expect("raden");
        let form = row.form.expect("svarformen");
        (form.approximate, form.reason.map(|r| r.code))
    };
    // Punktet har begge former og bytter med knappen (D383), så det trengs ingen begrunnelse.
    let chosen = form_of(&["Tyngdepunkt((0, 0), (4, 0), (1, 3))"], true);
    assert_eq!(chosen, (false, None));
    // Et skjult punkt står med det samme svaret og bytter form på samme måte (#258).
    let mut s = Session::new();
    let mut settings = s.settings();
    settings.answer_form = setika_doc::AnswerForm::Decimal;
    s.set_settings(settings);
    put_at(&mut s, 1, "Tyngdepunkt((0, 0), (4, 0), (1, 3))");
    let id = s.construction().find("A").expect("punktet").0;
    s.update_objects(&[id], &ObjectPatch { visible: Some(false), ..Default::default() });
    let form = s.cas_rows()[0].form.clone().expect("svarformen");
    assert_eq!((form.approximate, form.reason.map(|r| r.code)), (false, None));
    // Roten er funnet numerisk og er nøyaktig -1, så punktet står med `→` (D374); begrunnelsen
    // sier fortsatt at den er funnet numerisk.
    let searched = ["f(x) := x + e^(x + 1)", "Skjæring(f, y = 0)"];
    assert_eq!(form_of(&searched, true).1.as_deref(), Some("cas.searchedPoints"));
    // Med eksakt svarform står punktet eksakt, uten begrunnelse.
    assert_eq!(form_of(&["Tyngdepunkt((0, 0), (4, 0), (1, 3))"], false), (false, None));
}

/// #63: skjæringen av to linjer der eleven skrev et desimaltall, er tilnærmet fordi tallene er
/// det (D45), som `Løs` med de samme linjene: begrunnelsen er den samme.
#[test]
fn a_crossing_of_lines_with_decimals_is_approximate_like_solve() {
    let mut s = Session::new();
    let rows = [
        "p(x) = 0.5x + 1",
        "r(x) = 3 - 0.25x",
        "Skjæring(p, r)",
        "Løs(p(x) = r(x))",
        // Også med linjene skrevet rett inn i kallet.
        "Skjæring(y = 0.5x + 1, y = 3 - 0.25x)",
    ];
    for (i, row) in rows.iter().enumerate() {
        put_at(&mut s, i + 1, row);
    }
    let reason = |n: usize| {
        s.cas_rows()[n - 1].form.as_ref().and_then(|f| f.reason.as_ref()).map(|r| r.code.clone())
    };
    assert_eq!(reason(3).as_deref(), Some("cas.onlyApproximate"));
    assert_eq!(reason(3), reason(4));
    assert_eq!(reason(5).as_deref(), Some("cas.onlyApproximate"));
}

/// #7: punktene fra en rad som lager flere punkter, er eksakte også når navnet brukes senere,
/// som punktet fra en rad med nummer. Et punkt som bare er funnet numerisk, gir fortsatt ≈.
#[test]
fn points_from_a_row_with_several_points_stay_exact_later() {
    let mut s = Session::new();
    put_at(&mut s, 1, "k: x^2 + y^2 = 4");
    put_at(&mut s, 2, "Skjæring(k, y = x)");
    put_at(&mut s, 3, "x(A)");
    put_at(&mut s, 4, "y(B)");
    put_at(&mut s, 5, "A");
    put_at(&mut s, 6, "f(x) := x^2 - 2");
    put_at(&mut s, 7, "g(x) := 0");
    put_at(&mut s, 8, "Skjæring(f, g)");
    put_at(&mut s, 9, "x(C)");
    put_at(&mut s, 10, "Nullpunkt(f)");
    put_at(&mut s, 11, "x(F)");
    put_at(&mut s, 12, "h(x) := x + e^(x + 1)");
    put_at(&mut s, 13, "Skjæring(h, g)");
    put_at(&mut s, 14, "x(G)");
    put_at(&mut s, 15, "G");
    assert_eq!(shown(&s, 3), ["= -sqrt(2)"]);
    assert_eq!(shown(&s, 4), ["= sqrt(2)"]);
    assert!(shown(&s, 5)[0].starts_with("= (-sqrt(2)"), "{:?}", shown(&s, 5));
    assert_eq!(shown(&s, 9), ["= -sqrt(2)"]);
    assert_eq!(shown(&s, 11)[0], "= sqrt(2)");
    // Bare funnet numerisk: fortsatt ≈.
    assert!(shown(&s, 13)[0].starts_with("→ G ≈"), "{:?}", shown(&s, 13));
    assert!(approx(&shown(&s, 14)[0]), "{:?}", shown(&s, 14));
    assert!(approx(&shown(&s, 15)[0]), "{:?}", shown(&s, 15));
    // Sirkelen endres: punktene og radene under følger med, fortsatt eksakt.
    put_at(&mut s, 1, "k: x^2 + y^2 = 8");
    assert_eq!(shown(&s, 3), ["= -2"]);
    assert_eq!(shown(&s, 5), ["= (-2, -2)"]);
}

/// #8: et kjeglesnitt skrevet som likning uten `xy`-ledd har eksakte brennpunkter, asymptoter og
/// styrelinjer, som et kjeglesnitt gitt ved brennpunktene. Desimaltall i likningen gir ≈ som før.
#[test]
fn a_conic_written_as_an_equation_has_exact_parts() {
    let h = "h: x^2/4 - y^2/9 = 1";
    assert_eq!(lines(&[h, "Asymptote(h)"]), ["→ l: y = -3*x/2", "→ m: y = 3*x/2"]);
    assert_eq!(
        lines(&[h, "Styrelinje(h)"]),
        ["→ l: x = -4*sqrt(13)/13", "→ m: x = 4*sqrt(13)/13", "≈ m: x = 1.109"]
    );
    assert_eq!(lines(&[h, "Brennpunkt(h)"]), ["→ A = (-sqrt(13), 0)", "→ B = (sqrt(13), 0)"]);
    // Sentrum utenfor origo, og hovedaksen loddrett.
    let k = "k: 4x^2 + y^2 - 8x + 2y = 11";
    assert_eq!(
        lines(&[k, "Brennpunkt(k)"])[..2],
        ["→ A = (1, -1 - 2*sqrt(3))", "→ B = (1, 2*sqrt(3) - 1)"]
    );
    assert_eq!(lines(&[k, "Eksentrisitet(k)"]), ["→ sqrt(3)/2", "≈ 0.866"]);
    let o = "o: (x - 1)^2/4 - (y + 2)^2/5 = 1";
    assert_eq!(lines(&[o, "Styrelinje(o)"])[..2], ["→ l: x = -1/3", "→ m: x = 7/3"]);
    assert_eq!(lines(&[o, "Akse(o)"]), ["→ l: y = -2", "→ m: x = 1"]);
    // Parabelen har ett kvadrat.
    assert_eq!(lines(&["q: y^2 = 8x", "Brennpunkt(q)"]), ["→ A = (2, 0)"]);
    assert_eq!(lines(&["q: x^2 + 4y - 2x = 3", "Brennpunkt(q)"]), ["→ A = (1, 0)"]);
    assert_eq!(
        lines(&["q: x^2/4.5 - y^2/9 = 1", "Brennpunkt(q)"]),
        ["→ A ≈ (-3.674, 0)", "→ B ≈ (3.674, 0)"]
    );
}

/// #8 (d): med desimalsvar står en linje med samme likning i desimalform med →, ikke ≈.
#[test]
fn an_exact_line_has_gives_with_decimal_answers() {
    let mut s = Session::new();
    let mut settings = s.settings();
    settings.answer_form = setika_doc::AnswerForm::Decimal;
    s.set_settings(settings);
    for (i, text) in ["h: x^2/4 - y^2/9 = 1", "Asymptote(h)", "Akse(h)"].iter().enumerate() {
        put_at(&mut s, i + 1, text);
    }
    assert_eq!(shown(&s, 2), ["→ l: y = -3*x/2", "→ m: y = 1.5*x"]);
    assert_eq!(shown(&s, 3), ["→ n: y = 0", "→ p: x = 0"]);
}

/// #8 (F4): aksen og styrelinjen til en parabel skrevet som likning står eksakt, også med
/// forskjøvet toppunkt og med kvadratet i x.
#[test]
fn a_parabola_written_as_an_equation_has_an_exact_axis_and_directrix() {
    for (q, axis, directrix) in [
        ("q: y^2 = 8x", "→ l: y = 0", "→ l: x = -2"),
        ("q: (y - 1)^2 = 6(x + 2)", "→ l: y = 1", "→ l: x = -7/2"),
        ("q: y = x^2/3 + 1", "→ l: x = 0", "→ l: y = 1/4"),
    ] {
        assert_eq!(lines(&[q, "Akse(q)"]), [axis], "{q}");
        assert_eq!(lines(&[q, "Styrelinje(q)"]), [directrix], "{q}");
    }
}

/// #260: raden `c` viser likningen slik raden som laget figuren gjør.
#[test]
fn the_name_of_a_circle_shows_the_equation_as_defined() {
    for (made, expected) in [
        ("c := Sirkel((1, 2), 3)", "→ (x - 1)^2 + (y - 2)^2 = 9"),
        ("c := Sirkel((1.5, 2), 3)", "→ (x - 1.5)^2 + (y - 2)^2 = 9"),
        ("c := Sirkel((0, 0), (3, 4), (5, 0))", "→ (x - 5/2)^2 + (y - 5/4)^2 = 125/16"),
        ("c: x^2 + y^2 - 2x = 3", "→ (x - 1)^2 + y^2 = 4"),
        ("c: (x-1)^2/4 + (y-2)^2/9 = 1", "→ (x - 1)^2/4 + (y - 2)^2/9 = 1"),
    ] {
        let mut s = Session::new();
        put_at(&mut s, 1, made);
        put_at(&mut s, 2, "c");
        put_at(&mut s, 3, "Løs($2; y)");
        assert_eq!(shown(&s, 2), [expected], "{made}");
        assert!(shown(&s, 3).iter().all(|l| l.contains("y =")), "{made}: {:?}", shown(&s, 3));
        // Etter at figuren er endret, følger raden med.
        put_at(&mut s, 1, "c := Sirkel((0, 1), 2)");
        assert_eq!(shown(&s, 2), ["→ x^2 + (y - 1)^2 = 4"], "{made}");
    }
}

/// #261: målene til sirkelen gjennom tre punkter er eksakte, både skrevet rett inn og med navn.
#[test]
fn the_circle_through_three_points_has_exact_measures() {
    let call = "Sirkel((0, 0), (3, 4), (5, 0))";
    for (measure, expected) in
        [("Radius", "5*sqrt(5)/4"), ("Areal", "125*π/16"), ("Omkrets", "5*sqrt(5)*π/2")]
    {
        let mut s = Session::new();
        put_at(&mut s, 1, &format!("c := {call}"));
        put_at(&mut s, 2, &format!("{measure}(c)"));
        put_at(&mut s, 3, &format!("{measure}({call})"));
        for row in [2, 3] {
            assert!(shown(&s, row)[0].contains(expected), "{measure} {row}: {:?}", shown(&s, row));
        }
    }
    // Punkter på linje har ingen sirkel.
    let mut s = Session::new();
    put_at(&mut s, 1, "Radius(Sirkel((0, 0), (1, 1), (2, 2)))");
    assert_eq!(shown(&s, 1), Vec::<String>::new());
}

/// #263: en svært liten koordinat eleven skrev, er ikke flyttallsstøy.
#[test]
fn a_tiny_written_coordinate_is_not_shown_as_zero() {
    for (made, expected) in [
        ("A := (1000, 10^-11)", "(1000, 1·10^-11)"),
        ("A := (1000, 1/100000000000)", "(1000, 1·10^-11)"),
        ("A := [1000, 10^-11]", "[1000, 1·10^-11]"),
        ("A := (cos(90°), 1)", "(0, 1)"),
    ] {
        let mut s = Session::new();
        put_at(&mut s, 1, made);
        let o = s.objects().into_iter().next().expect("objekt");
        assert_eq!(o.decimal_value.map(|v| v.text).as_deref(), Some(expected), "{made}");
        let said = &s.a11y_describe(&[o.id], setika_api::Language::Nb)[0];
        assert_eq!(said.contains("minus 11"), expected.contains("-11"), "{made}: {said}");
    }
    // I rommet også.
    for (made, expected) in [
        ("A := (1000, 10^-11, 1)", "(1000, 1·10^-11, 1)"),
        ("v := [1000, 10^-11, 1]", "[1000, 1·10^-11, 1]"),
        ("B := (cos(90°), 1, 2)", "(0, 1, 2)"),
    ] {
        let mut s = Session::new();
        s.set_surface(SurfaceKind::Space);
        put_at(&mut s, 1, made);
        let o = s.objects().into_iter().next().expect("objekt");
        assert_eq!(o.decimal_value.map(|v| v.text).as_deref(), Some(expected), "{made}");
    }
}
