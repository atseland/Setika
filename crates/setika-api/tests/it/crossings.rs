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

/// Skjæringsverktøyet gir det samme som den skrevne raden når bare det andre punktet ligger på buen,
/// også etter at buen er endret, og etter Angre og Gjør om.
#[test]
fn the_tool_finds_the_point_on_the_arc() {
    let b = "b := Sirkelbue((0, 0), (2, 0), (0, 2))";
    let root = (2f64.sqrt() * 1e6).round() / 1e6;
    for order in [[0, 1], [1, 0]] {
        let mut s = rows(&["y = x", b]);
        let on = [(-1.0, -1.0), (2.0 * 0.5, 2.0 * 0.75f64.sqrt())];
        for i in order {
            let (x, y) = on[i];
            let click = setika_api::ToolClick {
                tool: "intersect".into(),
                view: "graphics".into(),
                x,
                y,
                units_per_px: 0.02,
                object: None,
                x_range: None,
            };
            assert_eq!(s.tool_click(&click).error, None);
        }
        assert_eq!(shown(&s.cas_rows()[2]), "A = (sqrt(2), sqrt(2))", "{order:?}");
        assert_eq!(visible(&s), [at("A", root, root)]);
        put_at(&mut s, 2, "b := Sirkelbue((0, 0), (-2, 0), (0, -2))");
        assert_eq!(shown(&s.cas_rows()[2]), "A = (-sqrt(2), -sqrt(2))");
        assert!(s.undo());
        assert_eq!(visible(&s), [at("A", root, root)]);
        assert!(s.redo());
        assert_eq!(visible(&s), [at("A", -root, -root)]);
    }
}

/// En bue og en ellipse: punktet på buen kan ha hvilket nummer som helst av de fire.
#[test]
fn an_arc_meets_an_ellipse() {
    let w = "w: x^2/9 + y^2 = 1";
    for (from, to, point) in [
        ("(2, 0)", "(0, 2)", "(3*sqrt(6)/4, sqrt(10)/4)"),
        ("(0, 2)", "(-2, 0)", "(-3*sqrt(6)/4, sqrt(10)/4)"),
        ("(-2, 0)", "(0, -2)", "(-3*sqrt(6)/4, -sqrt(10)/4)"),
        ("(0, -2)", "(2, 0)", "(3*sqrt(6)/4, -sqrt(10)/4)"),
    ] {
        let b = format!("b := Sirkelbue((0, 0), {from}, {to})");
        for call in ["Skjæring(b, w)", "Skjæring(w, b)", "S := Skjæring(b, w)"] {
            let mut s = rows(&[&b, w, call]);
            let name = if call.starts_with('S') && call.contains(":=") { "S" } else { "A" };
            assert_eq!(shown(&s.cas_rows()[2]), format!("{name} = {point}"), "{b}; {call}");
            assert_eq!(visible(&s).len(), 1);
            put_at(&mut s, 1, "b := Sirkel((0, 0), 2)");
            assert_eq!(visible(&s).len(), 4, "{b}; {call}");
            put_at(&mut s, 1, &b);
            assert_eq!(shown(&s.cas_rows()[2]), format!("{name} = {point}"), "{b}; {call}");
        }
    }
    let far = after(&["b := Sirkelbue((0, 0), (5, 0), (0, 5))", w], "Skjæring(b, w)");
    assert_eq!(shown(&far), "");
    assert_eq!(far.note.map(|n| n.code).as_deref(), Some("row.noCrossing"));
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

/// Linjene figuren viser, med stigningen.
fn slopes(s: &Session) -> Vec<(String, f64)> {
    s.construction()
        .objects()
        .filter_map(|o| match &o.value {
            GeoValue::Line(l) => {
                let d = l.linear().dir;
                Some((o.name.clone(), (d.y / d.x * 1e4).round() / 1e4 + 0.0))
            }
            _ => None,
        })
        .collect()
}

fn line(name: &str, slope: f64) -> (String, f64) {
    (name.to_owned(), slope)
}

/// #251: `t := Tangent(P, c)` er én av tangentene, den samme i raden, i figuren og i det som bygger
/// på `t`, og den andre har sitt eget navn.
#[test]
fn a_named_tangent_is_one_line() {
    for (curve, p, first, slope) in [
        ("c := Sirkel((0, 0), 1)", "(3, 0)", "t: y = sqrt(2)*x/4 - 3*sqrt(2)/4", 0.3536),
        ("c: x^2 + y^2 = 1", "(0, 3)", "t: y = 3 - 2*sqrt(2)*x", -2.8284),
        ("c: x^2/4 + y^2 = 1", "(3, 0)", "t: y = sqrt(5)*x/5 - 3*sqrt(5)/5", 0.4472),
        ("c := Sirkel((0, 0), 1)", "(-3, 0)", "t: y = sqrt(2)*x/4 + 3*sqrt(2)/4", 0.3536),
    ] {
        for sign in [":=", "=", ":"] {
            let mut s = rows(&[&format!("P := {p}"), curve]);
            let named = put(&mut s, &format!("t {sign} Tangent(P, c)"));
            assert_eq!(named.result[0].value.text, first, "{p}");
            assert_eq!(slopes(&s), [line("t", slope), line("l", -slope)], "{p}");
            let right = put(&mut s, "Høyreside(t)");
            assert_eq!(format!("t: y = {}", right.result[0].value.text), first, "{p}");
            put(&mut s, "Skjæring(t, c)");
            assert_eq!(visible(&s).len(), 1, "{p}");
        }
    }
    let mut s = rows(&["P := (3, 0)", "c := Sirkel((0, 0), 1)", "t := Tangent(P, c, 1)"]);
    assert_eq!(slopes(&s), [line("t", 0.3536)]);
    assert!(shown(&s.cas_rows()[2]).starts_with("t: y = sqrt(2)*x/4 - "));
    put_at(&mut s, 3, "t := Tangent(P, c, 2)");
    assert_eq!(slopes(&s), [line("t", -0.3536)]);
    assert!(shown(&s.cas_rows()[2]).contains("- sqrt(2)*x/4"));
    // Uten navn viser raden begge, i den samme rekkefølgen som navnene.
    let s = rows(&["P := (3, 0)", "c := Sirkel((0, 0), 1)", "Tangent(P, c)"]);
    assert_eq!(slopes(&s), [line("l", 0.3536), line("m", -0.3536)]);
}

/// #251: tangenten med navnet er den samme mens punktet flyttes rundt, også over aksen, og raden
/// følger når de to blir én eller ingen.
#[test]
fn a_named_tangent_follows_the_point() {
    let mut s = rows(&["P := (3, 0)", "c := Sirkel((0, 0), 1)", "t := Tangent(P, c)"]);
    let slope = |s: &Session| slopes(s)[0].1;
    for y in ["-0.01", "0.01"] {
        put_at(&mut s, 1, &format!("P := (3, {y})"));
        assert!((slope(&s) - 0.3536).abs() < 0.01, "{y}");
    }
    put_at(&mut s, 1, "P := (0, 1)");
    assert_eq!(slopes(&s), [line("t", 0.0)]);
    assert_eq!(shown(&s.cas_rows()[2]), "t: y = 1");
    put_at(&mut s, 1, "P := (0, 0)");
    assert_eq!(slopes(&s), []);
    assert!(s.undo());
    assert_eq!(slopes(&s), [line("t", 0.0)]);
    put_at(&mut s, 1, "P := (3, 0)");
    assert_eq!(slopes(&s), [line("t", 0.3536), line("l", -0.3536)]);
}

/// #251: stigningen til tangenten og punktet der den berører kurven, er eksakte.
#[test]
fn a_named_tangent_is_exact_in_the_rows_below() {
    for (curve, slope, touch) in [
        ("c := Sirkel((0, 0), 1)", "sqrt(2)/4", "A = (1/3, -2*sqrt(2)/3)"),
        ("c: x^2 + y^2 = 1", "sqrt(2)/4", "A = (1/3, -2*sqrt(2)/3)"),
        ("c: x^2/4 + y^2 = 1", "sqrt(5)/5", "A = (4/3, -sqrt(5)/3)"),
    ] {
        let mut s = rows(&["P := (3, 0)", curve, "t := Tangent(P, c)"]);
        assert_eq!(shown(&put(&mut s, "Stigning(t)")), slope, "{curve}");
        let point = put(&mut s, "Skjæring(t, c)");
        assert_eq!(point.result[0].value.text, touch, "{curve}");
    }
    // Uten navn har begge linjene den eksakte likningen.
    let s = rows(&["P := (3, 0)", "c := Sirkel((0, 0), 1)", "Tangent(P, c)"]);
    let text = shown(&s.cas_rows()[2]);
    assert!(text.starts_with("y = sqrt(2)*x/4 - 3*sqrt(2)/4 ∨ y = 3*sqrt(2)/4 - sqrt(2)*x/4"));
}

/// Tangentene til en graf har stigende røringspunkt, og `t` er den første.
#[test]
fn a_named_tangent_to_a_graph() {
    let mut s = rows(&["f(x) := x^2", "t := Tangent((0, -1), f)"]);
    assert_eq!(shown(&s.cas_rows()[1]), "t: y = -2*x - 1 | l: y = 2*x - 1");
    assert_eq!(shown(&put(&mut s, "Stigning(t)")), "-2");
    assert_eq!(shown(&put(&mut s, "Skjæring(t, f)")), "A = (-1, 1)");
    assert_eq!(shown(&put(&mut s, "u := Tangent(1, f)")), "u: y = 2*x - 1");
}

/// Codex-funnet på S73 (F2): en bue og en kurve på samme sirkel har felles bare det som er på buen:
/// ingenting, en ende, eller en strekning uten et bestemt punkt.
#[test]
fn an_arc_shares_only_its_own_part_of_the_circle() {
    let top = "f(x) := sqrt(4 - x^2)";
    let first = "b := Sirkelbue((0, 0), (2, 0), (0, 2))";
    let below = "b := Sirkelbue((0, 0), (0, -2), (2, 0))";
    assert_eq!(code(&after(&[first, top], "Skjæring(b, f)")), Some("geo.graphsOverlap"));
    assert_eq!(shown(&after(&[below, top], "Skjæring(b, f)")), "A = (2, 0)");
    let third = "b := Sirkelbue((0, 0), (-1, -sqrt(3)), (1, -sqrt(3)))";
    assert_eq!(code(&after(&[third, top], "Skjæring(b, f)")), Some("row.noCrossing"));

    // To buer på samme sirkel.
    for (other, want) in [
        ("Sirkelbue((0, 0), (0, 2), (-2, 0))", Ok("A = (0, 2)")),
        ("Sirkelbue((0, 0), (0, 2), (2, 0))", Ok("A = (0, 2) | B ≈ (2, 0)")),
        ("Sirkelbue((0, 0), (-2, 0), (0, -2))", Err("row.noCrossing")),
        ("Sirkelbue((0, 0), (sqrt(2), sqrt(2)), (-2, 0))", Err("row.coincide")),
        ("Sirkel((0, 0), 2)", Err("row.coincide")),
    ] {
        let row = after(&[first, &format!("d := {other}")], "Skjæring(b, d)");
        match want {
            Ok(points) => assert_eq!(shown(&row), points, "{other}"),
            Err(note) => assert_eq!(row.note.map(|n| n.code), Some(note.to_owned()), "{other}"),
        }
    }

    // Redigering, angring og sletting.
    let mut s = rows(&[first, "d := Sirkelbue((0, 0), (0, 2), (-2, 0))", "Skjæring(b, d)"]);
    assert_eq!(visible(&s), [at("A", 0.0, 2.0)]);
    put_at(&mut s, 2, "d := Sirkelbue((0, 0), (-2, 0), (2, 0))");
    assert_eq!(visible(&s), [at("A", 2.0, 0.0)]);
    assert!(s.undo());
    assert_eq!(visible(&s), [at("A", 0.0, 2.0)]);
    assert!(s.cas_delete(3));
    assert_eq!(visible(&s), []);
}
