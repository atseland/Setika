//! #8 (d) og #7: figurkommandoer av punkter skrevet med hele tall og brøker gir eksakte svar, og et tall
//! figuren har målt og rundet av, står med ≈, ikke med →. Tallene er laget til testen.

use crate::common::put_at;
use setika_api::{ResultSign, Session, SurfaceKind};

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

#[test]
fn every_focus_vertex_and_axis_of_a_conic_given_by_its_foci_is_exact() {
    assert_eq!(with(&ELLIPSE, "Brennpunkt(k)"), ["→ A = (-3, 0)", "→ B = (3, 0)"]);
    assert_eq!(
        with(&ELLIPSE, "Aksepunkt(k)"),
        ["→ A = (-5, 0)", "→ B = (5, 0)", "→ C = (0, -4)", "→ D = (0, 4)"]
    );
    assert_eq!(with(&ELLIPSE, "Akse(k)"), ["→ l: y = 0", "→ m: x = 0"]);
    // Skrå akser og røtter: aksepunktene står med røttene, og ≈ under.
    let tilted = ["F = (0, 0)", "G = (2, 2)", "k = Ellipse(F, G, 2)"];
    let vertices = with(&tilted, "Aksepunkt(k)");
    assert_eq!(vertices[0], "→ A = (1 - sqrt(2), 1 - sqrt(2))", "{vertices:?}");
    assert!(vertices.contains(&"→ B = (1 + sqrt(2), 1 + sqrt(2))".to_owned()), "{vertices:?}");
    assert!(vertices.contains(&"→ C = (2, 0)".to_owned()), "{vertices:?}");
    assert!(vertices.iter().any(|l| l.starts_with("≈ B = (2.414")), "{vertices:?}");
    assert_eq!(with(&tilted, "Akse(k)"), ["→ l: y = x", "→ m: y = 2 - x"]);
    // Hyperbelen gjennom et punkt: halvaksen regnes av avstandene.
    let hyperbola = ["F = (-5, 0)", "G = (5, 0)", "P = (3, 0)", "h = Hyperbel(F, G, P)"];
    assert_eq!(with(&hyperbola, "Aksepunkt(h)"), ["→ A = (-3, 0)", "→ B = (3, 0)"]);
}

#[test]
fn a_conic_with_decimal_foci_keeps_the_decimals_with_approx() {
    let rows = ["F = (-3.3, 0)", "G = (3.3, 0)", "k = Ellipse(F, G, 5)", "Aksepunkt(k)"];
    let shown = lines(&rows);
    assert!(shown[1..].iter().all(|l| l.starts_with("≈ ")), "{shown:?}");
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
    assert_eq!(with(&points, "Linjestykke(A, B)"), ["→ a = 2*sqrt(5)", "≈ a = 4.472"]);
    assert_eq!(with(&points, "Medianlinje(A, B, C)"), ["→ a = 5*sqrt(2)/2", "≈ a = 3.536"]);
    let half = with(&points, "Halvsirkel(A, B)");
    assert_eq!(half[0], "→ c = sqrt(5)*π", "{half:?}");
    assert!(half.len() == 2 && half[1].starts_with("≈ c = 7.02"), "{half:?}");
    // En hel lengde står med →, uten ≈-linje.
    assert_eq!(with(&["A = (0, 0)"], "Linjestykke(A, (3, 4))"), ["→ a = 5"]);
    // En bue uten eksakt form står med ≈, ikke med → på det avrundede tallet.
    let arc = with(&points, "Sirkelbue(A, B, C)");
    assert!(arc.len() == 1 && arc[0].starts_with("≈ c = 3.51"), "{arc:?}");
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
    assert!(solid[1].starts_with("≈ figur1 = 9.42"), "{solid:?}");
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
    assert!(crossing.iter().any(|l| l.starts_with("≈ B = (4.53557")), "{crossing:?}");
    let inline = lines(&["Skjæring(Hyperbel((-5, 0), (5, 0), 3), y = 2)"]);
    assert_eq!(inline[0], "→ A = (-3*sqrt(5)/2, 2)", "{inline:?}");
    let ellipse = lines(&["k = Ellipse((-1, 0), (1, 0), (0, sqrt(3)))", "Skjæring(k, x = 1)"]);
    assert_eq!(ellipse[0], "→ A = (1, -3/2)", "{ellipse:?}");
    // Med desimaltall står punktene som grafikken fant dem.
    let decimal = lines(&["h = Hyperbel((-5, 0), (5, 0), 3.5)", "Skjæring(h, y = 1)"]);
    assert!(decimal.iter().all(|l| l.starts_with('≈')), "{decimal:?}");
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
    assert!(shown(&s, 3).iter().all(|l| !l.starts_with('→')), "{:?}", shown(&s, 3));
}
