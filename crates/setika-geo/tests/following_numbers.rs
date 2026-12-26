//! #185 (D364): parameteren i `PunktPå` og retningen i `PunktIAvstand` følger et tall som endres,
//! som en glider fra Glider-verktøyet. Punktet beholder uttrykket, regnes på nytt når glideren
//! endres, og dras ikke (draingen ville skrevet over glideren). Plasser som ikke kan følge et tall
//! (løsningsnummer, antall, grensene i et søk), gir en feil som sier det i stedet for et ekko.

use setika_geo::{Construction, GeoError, ObjectId, Point2, SliderSpec};

fn input(c: &mut Construction, text: &str) -> ObjectId {
    let expr = c.parse(text).unwrap_or_else(|e| panic!("{text}: {e:?}"));
    c.input(expr).unwrap_or_else(|e| panic!("{text}: {e}"))[0]
}

fn at(c: &Construction, id: ObjectId) -> Point2 {
    c.value(id).and_then(setika_geo::GeoValue::as_point).expect("punkt")
}

fn near(p: Point2, x: f64, y: f64) {
    assert!((p.x - x).abs() < 1e-9 && (p.y - y).abs() < 1e-9, "{p:?} != ({x}, {y})");
}

fn with_slider(degrees: bool) -> (Construction, ObjectId) {
    let mut c = Construction::new();
    c.set_degrees(degrees);
    let a = c.add_slider(Some("a"), 2.0, SliderSpec::default()).unwrap();
    input(&mut c, "f(x) = x^2");
    (c, a)
}

#[test]
fn a_point_on_a_graph_follows_the_slider() {
    let (mut c, a) = with_slider(true);
    let p = input(&mut c, "P = PunktPå(f, a)");
    near(at(&c, p), 2.0, 4.0);
    c.set_number(a, 3.0).unwrap();
    near(at(&c, p), 3.0, 9.0);
    // Et uttrykk i glideren følger også.
    let q = input(&mut c, "Q = PunktPå(f, a - 1)");
    near(at(&c, q), 2.0, 4.0);
    // Uttrykket står i definisjonen.
    let shown = setika_expr::to_text(&c.definition_expr(p).unwrap());
    assert!(shown.contains("PunktPå(f, a)"), "{shown}");
}

#[test]
fn a_point_that_follows_a_slider_is_not_dragged_and_keeps_the_link() {
    let (mut c, a) = with_slider(true);
    let p = input(&mut c, "P = PunktPå(f, a)");
    assert!(!c.is_draggable_point(p));
    assert!(matches!(c.drag_point(p, 1.0, 1.0), Err(GeoError::NotDraggable)));
    c.set_number(a, -1.0).unwrap();
    near(at(&c, p), -1.0, 1.0);
}

#[test]
fn the_angle_on_a_circle_and_the_direction_follow_the_slider_in_both_units() {
    for degrees in [true, false] {
        let (mut c, a) = with_slider(degrees);
        input(&mut c, "c = Sirkel((0, 0), 2)");
        let p = input(&mut c, "P = PunktPå(c, a)");
        let d = input(&mut c, "D = PunktIAvstand((1, 1), 3, a)");
        c.set_number(a, 4.0).unwrap();
        let t = if degrees { 4f64.to_radians() } else { 4.0 };
        near(at(&c, p), 2.0 * t.cos(), 2.0 * t.sin());
        near(at(&c, d), 1.0 + 3.0 * t.cos(), 1.0 + 3.0 * t.sin());
        assert!(!c.is_draggable_point(d));
    }
}

#[test]
fn saving_undo_and_deleting_the_slider() {
    let (mut c, a) = with_slider(true);
    let p = input(&mut c, "P = PunktPå(f, a)");
    // Lagret og lest inn igjen følger punktet fortsatt glideren.
    let mut loaded = Construction::import(&c.export().unwrap(), Vec::new()).unwrap();
    let (la, lp) = (loaded.find("a").unwrap(), loaded.find("P").unwrap());
    loaded.set_number(la, 4.0).unwrap();
    near(at(&loaded, lp), 4.0, 16.0);
    // Angre setter glideren og punktet tilbake.
    c.set_number(a, 3.0).unwrap();
    c.undo();
    near(at(&c, p), 2.0, 4.0);
    // Slettes glideren, går punktet med den.
    let gone = c.delete(a).unwrap();
    assert!(gone.contains(&p), "{gone:?}");
    assert!(c.get(p).is_none());
    c.undo();
    near(at(&c, p), 2.0, 4.0);
}

#[test]
fn places_that_cannot_follow_a_slider_say_so() {
    let (mut c, _) = with_slider(true);
    input(&mut c, "g(x) = 2 - x");
    input(&mut c, "A = (0, 0)");
    input(&mut c, "B = (1, 0)");
    input(&mut c, "k = Sirkel(A, 2)");
    input(&mut c, "T = (5, 5)");
    for text in [
        "Skjæring(f, g, a)",
        "RegulærMangekant(A, B, a)",
        "GrafSkjæring(f, g, 1, -5, a)",
        "Hjørne(Mangekant(A, B, (0, 1)), a)",
        "Tangent(T, k, a)",
    ] {
        let expr = c.parse(text).unwrap();
        let error = c.input(expr).expect_err(text);
        let code = match &error {
            GeoError::InvalidDefinition(m) => m.code.to_string(),
            other => panic!("{text}: {other:?}"),
        };
        assert_eq!(code, "geo.argumentFixed", "{text}");
    }
}

/// Gir glideren en verdi der punktet ikke finnes (`1/x` i 0), er punktet udefinert, ikke stående
/// igjen i forrige posisjon, og det kommer tilbake når glideren går videre.
#[test]
fn a_point_where_the_function_is_undefined_is_undefined_and_comes_back() {
    let mut c = Construction::new();
    let a = c.add_slider(Some("a"), 1.0, SliderSpec::default()).unwrap();
    input(&mut c, "g(x) = 1/x");
    let p = input(&mut c, "P = PunktPå(g, a)");
    near(at(&c, p), 1.0, 1.0);
    c.set_number(a, 0.0).unwrap();
    assert!(c.value(p).and_then(setika_geo::GeoValue::as_point).is_none(), "{:?}", c.value(p));
    c.set_number(a, 2.0).unwrap();
    near(at(&c, p), 2.0, 0.5);
}

/// R1: en fil der parameteren er udefinert når den lagres (`1/a` med a = 0), kan åpnes. Punktet
/// er udefinert til glideren flyttes, og kommer da tilbake. Også gjennom angre og gjør om.
#[test]
fn a_saved_point_with_an_undefined_parameter_opens_and_comes_back() {
    for (make, back) in [
        ("P = PunktPå(f, 1/a)", (0.5, 0.25)),
        ("P = PunktIAvstand((0, 0), 2, 1/a)", (2.0 * 0.5f64.cos(), 2.0 * 0.5f64.sin())),
    ] {
        let mut c = Construction::new();
        let a = c.add_slider(Some("a"), 1.0, SliderSpec::default()).unwrap();
        input(&mut c, "f(x) = x^2");
        let p = input(&mut c, make);
        c.set_number(a, 0.0).unwrap();
        assert!(c.value(p).and_then(setika_geo::GeoValue::as_point).is_none(), "{make}");
        let mut loaded = Construction::import(&c.export().unwrap(), Vec::new())
            .unwrap_or_else(|e| panic!("{make}: {e:?}"));
        let (la, lp) = (loaded.find("a").unwrap(), loaded.find("P").unwrap());
        assert!(loaded.value(lp).and_then(setika_geo::GeoValue::as_point).is_none(), "{make}");
        loaded.set_number(la, 2.0).unwrap();
        near(at(&loaded, lp), back.0, back.1);
        // Angre og gjør om forbi tilstanden der parameteren er udefinert.
        c.set_number(a, 2.0).unwrap();
        near(at(&c, p), back.0, back.1);
        c.undo();
        assert!(c.value(p).and_then(setika_geo::GeoValue::as_point).is_none(), "{make}");
        c.undo();
        assert!(at(&c, p).x.is_finite(), "{make}");
        c.redo();
        c.redo();
        near(at(&c, p), back.0, back.1);
    }
}

/// R2: en vinkel som er et uttrykk, regnes én gang i vinkelmålet og gjøres om til radianer én
/// gang, også med trigonometri og invers trigonometri i uttrykket.
#[test]
fn an_angle_expression_is_converted_once_in_both_units() {
    use std::f64::consts::PI;
    for degrees in [true, false] {
        // Verdien av uttrykket i vinkelmålet, med a = 1.
        let unit = |v: f64| if degrees { v.to_radians() } else { v };
        let trig = |v: f64| if degrees { v.to_radians() } else { v };
        let inverse = |v: f64| if degrees { v.to_degrees() } else { v };
        for (text, value) in [
            ("a", 1.0),
            ("a + 10", 11.0),
            ("atan(a)", inverse(PI / 4.0)),
            ("asin(a/2)", inverse(PI / 6.0)),
            ("sin(a)", trig(1.0).sin()),
            ("30° + a", if degrees { 31.0 } else { PI / 6.0 + 1.0 }),
        ] {
            let mut c = Construction::new();
            c.set_degrees(degrees);
            c.add_slider(Some("a"), 1.0, SliderSpec::default()).unwrap();
            input(&mut c, "k = Sirkel((0, 0), 2)");
            let d = input(&mut c, &format!("D = PunktIAvstand((0, 0), 2, {text})"));
            let p = input(&mut c, &format!("P = PunktPå(k, {text})"));
            let t = unit(value);
            for id in [d, p] {
                let q = at(&c, id);
                assert!(
                    (q.x - 2.0 * t.cos()).abs() < 1e-9 && (q.y - 2.0 * t.sin()).abs() < 1e-9,
                    "{text} i grader={degrees}: {q:?}, vinkel {t}"
                );
            }
        }
    }
}

/// K1: et punkt som følger en glider, nøstet i en annen kommando (også i to nivåer), kan lagres
/// med en udefinert parameter og åpnes. Kontrollverdien 0 vises aldri: etter åpning er figuren
/// udefinert, og den kommer tilbake når glideren flyttes.
#[test]
fn a_nested_point_with_an_undefined_parameter_opens_and_comes_back() {
    for make in [
        "l = Linje((0, 0), PunktPå(f, 1/a))",
        "l = Linje((0, 0), Midtpunkt((0, 2), PunktPå(f, 1/a)))",
        "l = Linje((0, 0), PunktIAvstand((1, 0), 2, 1/a))",
    ] {
        let mut c = Construction::new();
        let a = c.add_slider(Some("a"), 1.0, SliderSpec::default()).unwrap();
        input(&mut c, "f(x) = x^2");
        let l = input(&mut c, make);
        let defined = |c: &Construction, id| {
            c.value(id).is_some_and(|v| !matches!(v, setika_geo::GeoValue::Undefined))
        };
        assert!(defined(&c, l), "{make}: {:?}", c.value(l));
        c.set_number(a, 0.0).unwrap();
        assert!(!defined(&c, l), "{make}: {:?}", c.value(l));
        let mut loaded = Construction::import(&c.export().unwrap(), Vec::new())
            .unwrap_or_else(|e| panic!("{make}: {e:?}"));
        let (la, ll) = (loaded.find("a").unwrap(), loaded.find("l").unwrap());
        assert!(!defined(&loaded, ll), "{make}: {:?}", loaded.value(ll));
        loaded.set_number(la, 2.0).unwrap();
        assert!(defined(&loaded, ll), "{make}: {:?}", loaded.value(ll));
        c.set_number(a, 2.0).unwrap();
        assert_eq!(loaded.value(ll), c.value(l), "{make}");
    }
}
