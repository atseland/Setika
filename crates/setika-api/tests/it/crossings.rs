//! `Skjæring` mellom to objekter slik CAS-raden og figuren viser den: buer, implisitte kurver og
//! berøringer, også etter at objektene er endret, og hjørnene i en mangekant.

use crate::common::{after, code, put, put_at, ten_digits};
use setika_api::{CasRowDto, Session};
use setika_geo::GeoValue;

/// Linjene raden viser, skilt med ` | `.
fn shown(row: &CasRowDto) -> String {
    row.result.iter().map(|l| l.value.text.as_str()).collect::<Vec<_>>().join(" | ")
}

fn rows(texts: &[&str]) -> Session {
    let mut s = ten_digits();
    for text in texts {
        put(&mut s, text);
    }
    s
}

/// Navnene og stedene til punktene figuren viser.
fn visible(s: &Session) -> Vec<(String, f64, f64)> {
    let round = |v: f64| (v * 1e6).round() / 1e6 + 0.0;
    s.construction()
        .objects()
        .filter_map(|o| match o.value {
            GeoValue::Point(p) if o.definition.free_point().is_none() => {
                Some((o.name.clone(), round(p.x), round(p.y)))
            }
            _ => None,
        })
        .collect()
}

fn at(name: &str, x: f64, y: f64) -> (String, f64, f64) {
    (name.to_owned(), x, y)
}

/// #268: går skjæringen fra to punkter til ett, er det ett punkt i raden og i figuren, og begge er
/// der igjen når kurvene skilles fra berøringen.
#[test]
fn a_touch_is_one_point_also_after_the_circle_has_moved() {
    for (curves, line) in [
        (["P := (0.5, 0)", "c := Sirkel(P, 1)"], "Skjæring(c, x = 0)"),
        (["P := (-0.5, 0)", "c := Sirkel(P, 1)"], "Skjæring(x = 0, c)"),
        (["P := (0.5, 0)", "c := Sirkel(P, 1)"], "Skjæring(c, Sirkel((-2, 0), 2))"),
    ] {
        let mut s = rows(&curves);
        put(&mut s, line);
        let two = visible(&s);
        assert_eq!(two.len(), 2, "{line}");
        let side = if curves[0].contains('-') { -1.0 } else { 1.0 };
        put_at(&mut s, 1, &format!("P := ({side}, 0)"));
        assert_eq!(visible(&s), [at("A", 0.0, 0.0)], "{line}");
        assert_eq!(shown(&s.cas_rows()[2]), "A = (0, 0)", "{line}");
        assert!(s.undo());
        assert_eq!(visible(&s), two, "{line}");
        assert!(s.redo());
        assert_eq!(visible(&s), [at("A", 0.0, 0.0)], "{line}");
        put_at(&mut s, 1, curves[0]);
        assert_eq!(visible(&s), two, "{line}");
    }
}

/// #268: også når punktet dras i figuren, og når raden er skrevet mens kurvene berører hverandre.
#[test]
fn dragging_to_a_touch_leaves_one_point() {
    let mut s = rows(&["P := (0.5, 0)", "c := Sirkel(P, 1)", "Skjæring(c, x = 0)"]);
    let p = s.construction().find("P").unwrap().0;
    assert!(s.drag_object(p, 0.5, 0.0, 1));
    assert!(s.undo() && s.redo());
    assert_eq!(visible(&s), [at("A", 0.0, 0.0)]);

    let mut s = rows(&["P := (1, 0)", "c := Sirkel(P, 1)", "S := Skjæring(c, x = 0)"]);
    assert_eq!(visible(&s), [at("S", 0.0, 0.0)]);
    put_at(&mut s, 1, "P := (0, 0)");
    assert_eq!(visible(&s), [at("S", 0.0, -1.0), at("A", 0.0, 1.0)]);
}

/// #268: fra et punkt på sirkelen er det én tangent.
#[test]
fn a_point_moved_onto_the_circle_has_one_tangent() {
    let mut s = rows(&["P := (5, 0)", "c := Sirkel((0, 0), 3)", "Tangent(P, c)"]);
    let lines = |s: &Session| {
        s.construction().objects().filter(|o| matches!(o.value, GeoValue::Line(_))).count()
    };
    assert_eq!(lines(&s), 2);
    put_at(&mut s, 1, "P := (3, 0)");
    assert_eq!(lines(&s), 1);
    assert_eq!(shown(&s.cas_rows()[2]), "l: x = 3");
    put_at(&mut s, 1, "P := (0, 5)");
    assert_eq!(lines(&s), 2);
}

/// #251: en bue møter en graf der sirkelen dens gjør det, når punktet ligger på buen.
#[test]
fn an_arc_meets_a_graph() {
    let b = "b := Sirkelbue((0, 0), (4, 0), (0, 4))";
    let f = "f(x) := x^2/4 - 3";
    assert_eq!(
        shown(&after(&[b, f], "Skjæring(b, f)")),
        "A = (sqrt(4 + 8*sqrt(2)), 2*sqrt(2) - 2)"
    );
    assert_eq!(
        shown(&after(&[b, f], "Skjæring(f, b)")),
        "A = (sqrt(4 + 8*sqrt(2)), 2*sqrt(2) - 2)"
    );
    let half = "h := Halvsirkel((-2, 0), (2, 0))";
    assert_eq!(shown(&after(&[half], "Skjæring(h, x + 2)")), "A = (-2, 0) | B = (0, 2)");
    assert_eq!(code(&after(&[b], "Skjæring(b, x^2 + 9)")), Some("row.noCrossing"));

    // Når buen endres, følger punktene med.
    let mut s = rows(&[b, "Skjæring(b, x^2/4 - 3)"]);
    put_at(&mut s, 1, "b := Sirkelbue((0, 0), (0, 4), (-4, 0))");
    let [(name, x, y)] = &visible(&s)[..] else { panic!("{:?}", visible(&s)) };
    assert_eq!(name, "A");
    assert!(*x < 0.0 && *y > 0.0 && (x * x + y * y - 16.0).abs() < 1e-4);
    assert!(s.cas_delete(2));
    assert_eq!(visible(&s), []);
}

/// #251: det første punktet som finnes, får navnet eleven skrev, eller det første ledige (D382),
/// også når det er det andre på sirkelen, og når buen er snudd siden.
#[test]
fn the_point_on_the_arc_gets_the_first_name() {
    let b = "b := Sirkelbue((0, 0), (2, 0), (0, 2))";
    let root = 2f64.sqrt();
    let (x, y) = ((root * 1e6).round() / 1e6, (root * 1e6).round() / 1e6);
    for (row, name) in [("Skjæring(y = x, b)", "A"), ("S := Skjæring(b, y = x)", "S")] {
        let mut s = rows(&[b, row]);
        assert_eq!(visible(&s), [at(name, x, y)]);
        put_at(&mut s, 1, "b := Sirkelbue((0, 0), (-2, 0), (0, -2))");
        assert_eq!(visible(&s), [at(name, -x, -y)]);
        put_at(&mut s, 1, "b := Sirkel((0, 0), 2)");
        assert_eq!(visible(&s).len(), 2);
        put_at(&mut s, 1, b);
        assert_eq!(visible(&s), [at(name, x, y)]);
    }
}

/// #251: `Hjørne(T)` gir alle hjørnene, og et nummer mangekanten ikke har, er en feil.
#[test]
fn all_the_corners_of_a_polygon() {
    let t = "T := Mangekant((0, 0), (4, 0), (4, 3), (0, 3))";
    let mut s = rows(&[t, "Hjørne(T)"]);
    assert_eq!(shown(&s.cas_rows()[1]), "A = (0, 0) | B = (4, 0) | C = (4, 3) | D = (0, 3)");
    put_at(&mut s, 1, "T := Mangekant((0, 0), (4, 0), (0, 3))");
    assert_eq!(shown(&s.cas_rows()[1]), "A = (0, 0) | B = (4, 0) | C = (0, 3)");
    assert_eq!(visible(&s).len(), 3);
    put_at(&mut s, 1, t);
    assert_eq!(visible(&s).len(), 4);
    assert_eq!(shown(&after(&[t], "Hjørne(T, 4)")), "A = (0, 3)");
    assert_eq!(code(&after(&[t], "Hjørne(T, 5)")), Some("geo.noSuchCorner"));
}

/// #239: en kurve gitt med en likning møter en linje eller en graf. Alle punktene finnes, eksakt når
/// motoren løser likningen.
#[test]
fn an_implicit_curve_meets_lines_and_graphs() {
    for (curve, other, expected) in [
        ("x^3 + y^3 = 1", "y = x", "A = (cbrt(4)/2, cbrt(4)/2)"),
        ("x^3 + y^3 = 1", "x", "A = (cbrt(4)/2, cbrt(4)/2)"),
        ("x^3 + y^3 = 1", "x = 0", "A = (0, 1)"),
        ("x^3 + y^3 = 1", "Linje((0, 1), (1, 0))", "A = (0, 1) | B = (1, 0)"),
        ("x^3 + y^3 = 3x*y", "y = x", "A = (0, 0) | B = (3/2, 3/2)"),
        ("y^2 = x^3 - x", "x = 2", "A = (2, -sqrt(6)) | B = (2, sqrt(6))"),
        ("y^2 = x^3 - x", "x = -1", "A = (-1, 0)"),
        ("y^2 = x^3 - x", "Linjestykke((0, 0), (1, 1))", "A = (0, 0)"),
        ("x*y^3 = x", "y = 2", "A = (0, 2)"),
        // Linjen berører kurven.
        ("y^2 = x^3 - 3x + 2", "y = 2", "A = (-1, 2) | B = (2, 2)"),
        ("y^3 = x^4", "y = 0", "A = (0, 0)"),
    ] {
        let k = format!("k: {curve}");
        for call in [format!("Skjæring(k, {other})"), format!("Skjæring({other}, k)")] {
            assert_eq!(shown(&after(&[&k], &call)), expected, "{k}, {call}");
        }
        let written = after(&[], &format!("Skjæring({curve}, {other})"));
        assert_eq!(shown(&written), expected, "{curve} og {other}");
    }
    // En delt funksjon møter kurven bare der den er definert.
    let g = "g(x) := x^2, x > 0";
    assert_eq!(shown(&after(&["k: x^3 + y^3 = 2", g], "Skjæring(k, g)")), "A = (1, 1)");
}

/// #239: det raden ikke kan svare på, sier den.
#[test]
fn an_implicit_curve_says_what_it_cannot_do() {
    let k = "k: x^3 + y^3 = 1";
    for (call, expected) in [
        ("Skjæring(k, x^4 + y^4 = 2)", "geo.implicitCrossing"),
        ("Skjæring(k, Sirkel((0, 0), 1))", "geo.implicitCrossing"),
        ("Skjæring(x = y^2, k)", "geo.implicitCrossing"),
        ("Skjæring(k, Halvsirkel((-2, 0), (2, 0)))", "geo.implicitCrossing"),
        ("Skjæring(k, k)", "geo.sameGraphs"),
        ("Skjæring(k, (1, 2))", "geo.arguments"),
        ("Skjæring(k, y = -x)", "row.noCrossing"),
        ("Skjæring(k, y = x, 2)", "geo.noSuchSolution"),
        ("Skjæring(x*y^3 = x, x = 0)", "geo.graphsOverlap"),
    ] {
        assert_eq!(code(&after(&[k], call)), Some(expected), "{call}");
    }
    // Uendelig mange punkter: raden sier at den viser dem i utsnittet.
    let mut s = ten_digits();
    s.set_settings(setika_api::DocSettings {
        angle_unit: setika_doc::AngleUnit::Radians,
        ..s.settings()
    });
    put(&mut s, "k: sin(x*y) = 1/2");
    let endless = put(&mut s, "Skjæring(k, x = 1)");
    assert_eq!(endless.note.map(|n| n.code).as_deref(), Some("cas.periodicPoints"));
}

/// #239: punktene følger når linjen, kurven og glideren endres, og når linjen blir loddrett.
#[test]
fn points_on_an_implicit_curve_follow_the_line() {
    let mut s = rows(&["P := (0, 0)", "a := 1", "k: x^3 + y^3 = a", "l := Linje(P, (1, 1))"]);
    put(&mut s, "Skjæring(l, k)");
    assert_eq!(shown(&s.cas_rows()[4]), "A = (cbrt(4)/2, cbrt(4)/2)");
    put_at(&mut s, 1, "P := (1, 0)");
    assert_eq!(visible(&s), [at("A", 1.0, 0.0)]);
    put_at(&mut s, 1, "P := (0, 1)");
    assert_eq!(visible(&s), [at("A", 0.0, 1.0)]);
    put_at(&mut s, 2, "a := 2");
    assert_eq!(visible(&s), [at("A", 1.0, 1.0)]);
    put_at(&mut s, 2, "a := 0");
    put_at(&mut s, 1, "P := (0, 0)");
    assert_eq!(visible(&s), [at("A", 0.0, 0.0)]);
    let p = s.construction().find("P").unwrap().0;
    assert!(s.drag_object(p, 1.0, 0.0, 1));
    assert!(s.undo() && s.redo());
    let [(_, x, y)] = visible(&s)[..] else { panic!("{:?}", visible(&s)) };
    assert!((x - 1.0).abs() < 1e-6 && (y + 1.0).abs() < 1e-6, "{x} {y}");
}
