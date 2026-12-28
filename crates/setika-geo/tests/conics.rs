//! Kjeglesnitt i konstruksjonen: inntasting, kommandoer, skjæringer, tangenter, punkter på kurven,
//! verktøy og lagringsformen.

use setika_geo::{
    Conic, ConicDef as C, ConicShape, ConicType, Construction, Definition as D, GeoValue, ObjectId,
    ObjectKind as K, Point2, SliderSpec, Tool, ToolSession, Viewport,
};

#[track_caller]
fn input(c: &mut Construction, text: &str) -> Vec<ObjectId> {
    let expr = c.parse(text).unwrap_or_else(|e| panic!("{text}: {e}"));
    c.input_with(expr, setika_geo::Sliders::Create).unwrap_or_else(|e| panic!("{text}: {e}"))
}

#[track_caller]
fn one(c: &mut Construction, text: &str) -> ObjectId {
    input(c, text)[0]
}

#[track_caller]
fn conic(c: &Construction, id: ObjectId) -> &Conic {
    match c.value(id) {
        Some(GeoValue::Conic(conic)) => conic,
        other => panic!("ikke et kjeglesnitt: {other:?}"),
    }
}

#[track_caller]
fn point(c: &Construction, id: ObjectId) -> Point2 {
    c.value(id).and_then(GeoValue::as_point).expect("punkt")
}

fn text(c: &Construction, id: ObjectId) -> String {
    setika_expr::to_text(&c.definition_expr(id).unwrap())
}

fn view() -> Viewport {
    Viewport { xmin: -10.0, xmax: 10.0, ymin: -10.0, ymax: 10.0, px_width: 800.0, px_height: 800.0 }
}

/// Lagre og last, og sjekk at alt kommer likt tilbake.
#[track_caller]
fn roundtrip(c: &Construction) {
    let records = c.export().unwrap();
    let mut copy = Construction::import(&records, Vec::new()).unwrap_or_else(|e| panic!("{e}"));
    // Utsnittet lagres i dokumentets visning, ikke i objektene; økten setter det ved åpning.
    copy.set_search_view(c.search_view());
    for o in c.objects() {
        let other = copy.get(copy.find(&o.name).unwrap()).unwrap();
        assert_eq!(other.definition, o.definition, "{}", o.name);
        assert_eq!(other.kind, o.kind, "{}", o.name);
        assert_eq!(other.value, o.value, "{}", o.name);
    }
    assert_eq!(copy.export().unwrap(), records);
}

#[test]
fn typed_equations_are_conics() {
    let mut c = Construction::new();
    for (text, subtype) in [
        ("x^2/9 + y^2/4 = 1", ConicType::Ellipse),
        ("y^2 = 4x", ConicType::Parabola),
        ("x y = 1", ConicType::Hyperbola),
        ("x^2 + y^2 = 4", ConicType::Circle),
        ("2x^2 + x y + y^2 - 3x + y - 5 = 0", ConicType::Ellipse),
        ("x^2 = y^2", ConicType::Degenerate),
        ("x = y^2 + 1", ConicType::Parabola),
    ] {
        let id = one(&mut c, text);
        assert_eq!(c.get(id).unwrap().kind, K::Conic, "{text}");
        assert_eq!(conic(&c, id).kind(), subtype, "{text}");
        assert!(!c.curves(id, &view()).is_empty(), "{text}");
    }
    roundtrip(&c);
}

#[test]
fn sliders_change_the_subtype() {
    let mut c = Construction::new();
    let ids = input(&mut c, "k x^2 + y^2 = 4");
    let (curve, k) = (ids[0], ids[1]);
    assert_eq!(conic(&c, curve).kind(), ConicType::Circle);
    for (value, subtype) in
        [(0.25, ConicType::Ellipse), (-1.0, ConicType::Hyperbola), (0.0, ConicType::Degenerate)]
    {
        c.set_number(k, value).unwrap();
        assert_eq!(conic(&c, curve).kind(), subtype, "{value}");
    }
    roundtrip(&c);
}

#[test]
fn ellipse_through_a_point_follows_the_foci() {
    let mut c = Construction::new();
    let f1 = one(&mut c, "F = (-3, 0)");
    one(&mut c, "G = (3, 0)");
    let p = one(&mut c, "P = (0, 4)");
    let e = one(&mut c, "k = Ellipse(F, G, P)");
    close(conic(&c, e).eccentricity().unwrap(), 0.6);
    for (x, y) in [(-5.0, 1.0), (1.0, -2.0), (-3.0, 7.0)] {
        c.drag_point(f1, x, y).unwrap();
        assert!(conic(&c, e).distance(point(&c, p)).unwrap() < 1e-8, "({x}, {y})");
    }
    let r = one(&mut c, "r = 5");
    let by_radius = one(&mut c, "Ellipse(F, G, r)");
    let fixed = one(&mut c, "Ellipse(F, G, 7)");
    assert_eq!(c.get(by_radius).unwrap().kind, K::Conic);
    assert_eq!(text(&c, by_radius).split(" = ").nth(1), Some("Ellipse(F, G, r)"));
    // For liten halvakse: udefinert, og tilbake igjen.
    c.set_number(r, 0.5).unwrap();
    assert!(!c.value(by_radius).unwrap().is_defined());
    c.set_number(r, 5.0).unwrap();
    assert!(c.value(by_radius).unwrap().is_defined() && c.value(fixed).unwrap().is_defined());
    roundtrip(&c);
}

fn close(a: f64, b: f64) {
    assert!((a - b).abs() < 1e-8, "{a} ≠ {b}");
}

#[test]
fn every_command_and_its_english_name() {
    let mut c = Construction::new();
    for t in ["F = (-2, 0)", "G = (2, 0)", "P = (3, 1)", "A = (0, -3)", "B = (4, -3)"] {
        one(&mut c, t);
    }
    one(&mut c, "d = Linje(A, B)");
    let h = one(&mut c, "h = Hyperbel(F, G, 1)");
    let h2 = one(&mut c, "Hyperbola(F, G, P)");
    let par = one(&mut c, "p = Parabel(F, d)");
    let par2 = one(&mut c, "Parabola(G, d)");
    for t in ["Q = (0, 2)", "R = (1, -1)"] {
        one(&mut c, t);
    }
    let five = one(&mut c, "k = Kjeglesnitt(F, G, P, Q, R)");
    let five2 = one(&mut c, "Conic(F, G, P, Q, R)");
    assert_eq!(conic(&c, five).q, conic(&c, five2).q);
    for id in [h, h2] {
        assert_eq!(conic(&c, id).kind(), ConicType::Hyperbola);
    }
    for id in [par, par2] {
        assert_eq!(conic(&c, id).kind(), ConicType::Parabola);
    }
    for p in ["F", "G", "P", "Q", "R"] {
        let p = point(&c, c.find(p).unwrap());
        assert!(conic(&c, five).distance(p).unwrap() < 1e-7);
    }
    assert_eq!(input(&mut c, "Brennpunkt(h)").len(), 2);
    assert_eq!(input(&mut c, "Focus(p)").len(), 1);
    assert_eq!(input(&mut c, "Aksepunkt(h)").len(), 2);
    assert_eq!(input(&mut c, "AxisPoint(p)").len(), 1);
    assert_eq!(input(&mut c, "Asymptote(h)").len(), 2);
    assert_eq!(input(&mut c, "Styrelinje(h)").len(), 2);
    assert_eq!(input(&mut c, "Directrix(p)").len(), 1);
    assert_eq!(input(&mut c, "Akse(h)").len(), 2);
    assert_eq!(input(&mut c, "Axes(p)").len(), 1);
    let ecc = one(&mut c, "Eksentrisitet(h)");
    close(c.value(ecc).unwrap().as_number().unwrap(), 2.0);
    let ecc = one(&mut c, "Eccentricity(p)");
    close(c.value(ecc).unwrap().as_number().unwrap(), 1.0);
    let m = one(&mut c, "Sentrum(h)");
    assert!(point(&c, m).distance(Point2::new(0.0, 0.0)) < 1e-9);
    for text in ["Polarlinje(P, h)", "Polar(P, p)"] {
        let id = one(&mut c, text);
        assert_eq!(c.get(id).unwrap().kind, K::Line, "{text}");
    }
    // En ellipse har fire aksepunkter og ingen asymptoter.
    let e = one(&mut c, "x^2/9 + y^2/4 = 1");
    let name = c.get(e).unwrap().name.clone();
    assert_eq!(input(&mut c, &format!("Aksepunkt({name})")).len(), 4);
    let expr = c.parse(&format!("Asymptote({name})")).unwrap();
    assert!(c.input(expr).is_err());
    // Et hjørne i en mangekant virker som før.
    one(&mut c, "poly = Mangekant(F, G, P)");
    assert_eq!(input(&mut c, "Vertex(poly, 3)").len(), 1);
    // Egenskapene til en eksplisitt parabel virker også.
    one(&mut c, "y = x^2");
    let graph = c.objects().last().unwrap().name.clone();
    let f = one(&mut c, &format!("Brennpunkt({graph})"));
    assert!(point(&c, f).distance(Point2::new(0.0, 0.25)) < 1e-9);
    roundtrip(&c);
}

#[test]
fn intersections_with_lines_and_conics() {
    let mut c = Construction::new();
    let e = one(&mut c, "x^2/9 + y^2/4 = 1");
    assert_eq!(c.get(e).unwrap().name, "c");
    one(&mut c, "A = (-1, 1)");
    one(&mut c, "B = (1, 1)");
    let line = one(&mut c, "g = Linje(A, B)");
    let found = input(&mut c, "Skjæring(g, c)");
    assert_eq!(found.len(), 2);
    let x = 3.0 * 0.75f64.sqrt();
    close(point(&c, found[0]).x, -x);
    close(point(&c, found[1]).x, x);
    let tall = one(&mut c, "x^2/4 + y^2/9 = 1");
    let tall = c.get(tall).unwrap().name.clone();
    assert_eq!(input(&mut c, &format!("Skjæring(c, {tall})")).len(), 4);
    one(&mut c, "M = (3, 0)");
    one(&mut c, "k = Sirkel(M, 1)");
    assert_eq!(input(&mut c, "Intersect(c, k)").len(), 2);
    // En graf mot en ellipse.
    one(&mut c, "f(x) = x");
    c.set_search_view(Some((-20.0, 20.0)));
    assert_eq!(input(&mut c, "Skjæring(f, c)").len(), 2);
    assert!(c.get(e).is_some() && c.get(line).is_some());
    roundtrip(&c);
}

#[test]
fn tangents_points_on_curves_and_transformations() {
    let mut c = Construction::new();
    let e = one(&mut c, "x^2/9 + y^2/4 = 1");
    one(&mut c, "P = (5, 0)");
    let from_outside = input(&mut c, "Tangent(P, c)");
    assert_eq!(from_outside.len(), 2);
    for id in &from_outside {
        let GeoValue::Line(l) = c.value(*id).unwrap() else { panic!() };
        close((l.a * 5.0 + l.c).abs(), 0.0);
    }
    let on = c.add(D::PointOnObject { object: e, param: 0.7 }).unwrap();
    let name = c.get(on).unwrap().name.clone();
    assert_eq!(input(&mut c, &format!("Tangent({name}, c)")).len(), 1);
    c.drag_point(on, 10.0, 0.0).unwrap();
    assert!(point(&c, on).distance(Point2::new(3.0, 0.0)) < 1e-6, "{:?}", point(&c, on));
    c.drag_point(on, 0.0, -9.0).unwrap();
    assert!(point(&c, on).distance(Point2::new(0.0, -2.0)) < 1e-6);
    one(&mut c, "v = Vektor(P, P)");
    one(&mut c, "Forskyv(c, v)");
    one(&mut c, "O = (0, 0)");
    let turned = one(&mut c, "t = Roter(c, O, 90°)");
    assert!(conic(&c, turned).distance(Point2::new(0.0, 3.0)).unwrap() < 1e-8);
    let area = one(&mut c, "a = Areal(t)");
    close(c.value(area).unwrap().as_number().unwrap(), 6.0 * std::f64::consts::PI);
    assert!(c.hit_test(3.0, 0.0, 0.05).contains(&e));
    assert!(!c.hit_test(0.0, 0.0, 0.05).contains(&e));
    roundtrip(&c);
}

#[test]
fn tools_make_conics() {
    let mut c = Construction::new();
    let click = |c: &mut Construction, s: &mut ToolSession, x: f64, y: f64| {
        s.click_world(c, Point2::new(x, y), 0.05).unwrap()
    };
    let mut s = ToolSession::new(Tool::Ellipse);
    for (x, y) in [(-3.0, 0.0), (3.0, 0.0), (0.0, 4.0)] {
        click(&mut c, &mut s, x, y);
    }
    let e = c.objects().find(|o| matches!(o.definition, D::Conic(C::EllipsePoint { .. }))).unwrap();
    assert_eq!(conic(&c, e.id).kind(), ConicType::Ellipse);
    let mut s = ToolSession::new(Tool::Hyperbola);
    for (x, y) in [(-6.0, 8.0), (6.0, 8.0), (2.0, 9.0)] {
        click(&mut c, &mut s, x, y);
    }
    assert!(c.objects().any(|o| matches!(o.definition, D::Conic(C::HyperbolaPoint { .. }))));
    one(&mut c, "U = (-1, -8)");
    one(&mut c, "V = (1, -8)");
    one(&mut c, "d = Linje(U, V)");
    let mut s = ToolSession::new(Tool::Parabola);
    click(&mut c, &mut s, 20.0, -8.0);
    click(&mut c, &mut s, 1.0, -6.0);
    assert!(c.objects().any(|o| matches!(o.definition, D::Conic(C::Parabola { .. }))));
    let mut s = ToolSession::new(Tool::ConicFivePoints);
    for (x, y) in [(10.0, 0.0), (11.0, 2.0), (13.0, 2.5), (15.0, 0.5), (12.0, -2.0)] {
        click(&mut c, &mut s, x, y);
    }
    let five =
        c.objects().find(|o| matches!(o.definition, D::Conic(C::FivePoints { .. }))).unwrap();
    assert!(five.value.is_defined());
    // Dra hele ellipsen ved brennpunktene og punktet.
    let e =
        c.objects().find(|o| matches!(o.definition, D::Conic(C::EllipsePoint { .. }))).unwrap().id;
    c.drag_object(e, 1.0, 1.0).unwrap();
    assert!(conic(&c, e).center().unwrap().distance(Point2::new(1.0, 1.0)) < 1e-9);
    roundtrip(&c);
}

/// E101: fra et punkt på sirkelen finnes bare én tangent, som for de andre kjeglesnittene.
#[test]
fn a_point_on_a_circle_gives_one_tangent() {
    let mut c = Construction::new();
    one(&mut c, "c = Sirkel((0, 0), 1)");
    one(&mut c, "A = (1, 0)");
    assert_eq!(input(&mut c, "Tangent(A, c)").len(), 1);
    one(&mut c, "B = (2, 0)");
    assert_eq!(input(&mut c, "Tangent(B, c)").len(), 2);
    one(&mut c, "C = (sqrt(2)/2, sqrt(2)/2)");
    assert_eq!(input(&mut c, "Tangent(C, c)").len(), 1);
    assert_eq!(input(&mut c, "Tangent((0, -1), c)").len(), 1);
}

/// Langt fra origo er konstantleddet i likningen omtrent kvadratet av avstanden; skjæringene og
/// formen skal likevel stemme (#51).
#[test]
fn far_from_the_origin() {
    for n in [20_000.0, 1e6, 1e9] {
        let mut c = Construction::new();
        one(&mut c, &format!("h = Hyperbel(({n}, 0), ({}, 0), 1/4)", n + 1.0));
        one(&mut c, &format!("k = Ellipse(({n}, 0), ({}, 0), 1)", n + 1.0));
        for (curve, xs) in [("h", [n + 0.25, n + 0.75]), ("k", [n - 0.5, n + 1.5])] {
            let found: Vec<f64> = input(&mut c, &format!("Skjæring({curve}, y = 0)"))
                .into_iter()
                .map(|id| point(&c, id).x)
                .collect();
            assert_eq!(found.len(), 2, "{curve} ved {n}: {found:?}");
            for (x, want) in found.iter().zip(xs) {
                assert!((x - want).abs() <= 1e-6 * n, "{curve} ved {n}: {found:?}");
            }
        }
    }
    let mut c = Construction::new();
    let h = one(&mut c, "h: (x - 1000000.5)^2/(1/16) - y^2/(3/16) = 1");
    let ConicShape::Hyperbola { center, a, b, .. } = conic(&c, h).shape else {
        panic!("{:?}", conic(&c, h).shape)
    };
    let near = |x: f64, want: f64| (x - want).abs() <= 1e-12 * want;
    assert!(near(center.x, 1_000_000.5) && near(a * a, 1.0 / 16.0) && near(b * b, 3.0 / 16.0));
}

/// Kan flyttallene ikke skille hyperbelen fra et linjepar, er det ingen kurve (#51).
#[test]
fn too_far_to_tell_the_shape() {
    let mut c = Construction::new();
    let h = one(&mut c, "h: (x - 10000000.5)^2/(1/16) - y^2/(3/16) = 1");
    assert!(!matches!(c.value(h), Some(GeoValue::Conic(_))), "{:?}", c.value(h));
    let d = one(&mut c, "d: (x - 1/3)^2 - (y - 1/7)^2 = 0");
    assert!(matches!(conic(&c, d).shape, ConicShape::Lines(_)));
}
/// En liten koeffisient eleven har skrevet, nulles ikke: ellipsen blir ikke en parabel, og et
/// andregradsledd eller et blandingsledd forsvinner ikke (#103). Rene avrundingsrester gjør det.
#[test]
fn a_small_coefficient_keeps_the_shape() {
    let mut c = Construction::new();
    for (text, kind) in [
        ("k: x^2 + 0.00000000001y^2 = y", ConicType::Ellipse),
        ("k: 0.00000000001x^2 + y^2 = x", ConicType::Ellipse),
        ("k: x^2 - 0.00000000001y^2 = y", ConicType::Hyperbola),
        ("k: x^2 + 0.00000000001x y = y", ConicType::Hyperbola),
        ("k: x^2 + 0.00000000001y^2 = 1", ConicType::Ellipse),
        ("k: x^2 = 0.00000000001y", ConicType::Parabola),
        ("k: x^2 + 0.00000000001y = 1", ConicType::Parabola),
        // Avrundingsresten i 0.1 + 0.2 − 0.3, også på tvers av likhetstegnet.
        ("k: x^2 + 0.1y^2 + 0.2y^2 - 0.3y^2 = y", ConicType::Parabola),
        ("k: x^2 + 0.1y^2 + 0.2y^2 = 0.3y^2 + y", ConicType::Parabola),
        ("k: 0.3x^2 + 0.6x y + 0.3y^2 = y", ConicType::Parabola),
        ("k: x^2 + 2x y + 1.0001y^2 = 1", ConicType::Ellipse),
    ] {
        let k = one(&mut c, text);
        assert_eq!(conic(&c, k).kind(), kind, "{text}: {:?}", conic(&c, k).shape);
        c.delete(k).unwrap();
    }
    // Ellipsen berører linjen y = 10¹¹ bare i x = 0.
    one(&mut c, "k: x^2 + 0.00000000001y^2 = y");
    let found: Vec<Point2> = input(&mut c, "Skjæring(k, y = 100000000000)")
        .into_iter()
        .filter_map(|id| c.value(id).and_then(GeoValue::as_point))
        .collect();
    assert!(
        found.iter().all(|p| p.x.abs() <= 1.0 && (p.y - 1e11).abs() <= 1.0) && !found.is_empty(),
        "{found:?}"
    );
    // Etter en dreining kan ikke flyttallene skille 10⁻¹¹ fra null: heller ingen kurve.
    let tilted = one(&mut c, "m: x^2 + 2x y + 1.00000000001y^2 = y");
    assert!(!matches!(c.value(tilted), Some(GeoValue::Conic(_))), "{:?}", c.value(tilted));
    // Med et tall som kan endres.
    let s = one(&mut c, "s = 0.00000000001");
    let p = one(&mut c, "p: x^2 + s y^2 = y");
    assert_eq!(conic(&c, p).kind(), ConicType::Ellipse);
    c.set_number(s, 0.0).unwrap();
    assert_eq!(conic(&c, p).kind(), ConicType::Parabola);
}

/// Reviewen av #103 (F1–F3): uten dreining er en skrevet koeffisient under 10⁻¹⁴ ikke null, en
/// eksakt differanse av store heltall er ikke avrunding, og en avrundingsrest i et lineært ledd er
/// null. Kan flyttallene ikke avgjøre det, blir det ingen kurve.
#[test]
fn only_rounding_is_zero_in_a_written_coefficient() {
    let mut c = Construction::new();
    let k = one(&mut c, "k: x^2 + 10^-15*y^2 = y");
    assert_eq!(conic(&c, k).kind(), ConicType::Ellipse, "{:?}", conic(&c, k).shape);
    c.delete(k).unwrap();
    // `1000.1 + 1000.2 − 2000.3` er en avrundingsrest: linjene x = ±1.
    let k = one(&mut c, "k: x^2 + 1000.1y + 1000.2y = 2000.3y + 1");
    match &conic(&c, k).shape {
        ConicShape::Lines(lines) => {
            let mut xs: Vec<f64> = lines.iter().map(|l| l.origin.x).collect();
            xs.sort_by(f64::total_cmp);
            assert!((xs[0] + 1.0).abs() < 1e-12 && (xs[1] - 1.0).abs() < 1e-12, "{lines:?}");
        }
        other => panic!("{other:?}"),
    }
    c.delete(k).unwrap();
    // Koeffisienten foran y² er 1, også når flyttallene ikke kan skille den fra en rest (#178):
    // sirkelen om (0, 1/2) med radius 1/2.
    for text in [
        "k: x^2 + 100000000000001y^2 = 100000000000000y^2 + y",
        "k: x^2 + 200000000000001y^2 = 200000000000000y^2 + y",
    ] {
        let k = one(&mut c, text);
        let (center, radius) = c.value(k).and_then(GeoValue::as_circle).unwrap_or_else(|| {
            let ConicShape::Ellipse { center, a, .. } = conic(&c, k).shape else {
                panic!("{text}")
            };
            (center, a)
        });
        assert!(center.distance(Point2::new(0.0, 0.5)) < 1e-15 && (radius - 0.5).abs() < 1e-15);
        c.delete(k).unwrap();
    }
}

/// To kjeglesnitt langt ute er ikke den samme kurven fordi konstantleddene er store (#51).
#[test]
fn two_conics_far_from_the_origin() {
    let mut c = Construction::new();
    let found =
        input(&mut c, "Skjæring(Sirkel((1000000, 0), 1), Ellipse((1000000, 0), (1000001, 0), 1))");
    let points: Vec<Point2> = found.iter().map(|id| point(&c, *id)).collect();
    assert_eq!(points.len(), 2, "{points:?}");
    for (p, y) in points.iter().zip([-0.75f64.sqrt(), 0.75f64.sqrt()]) {
        assert!((p.x - 1_000_000.5).abs() < 1e-6 && (p.y - y).abs() < 1e-6, "{points:?}");
    }
}

/// En linje som berører, berører også når konstantleddet i kjeglesnittets ramme blir en
/// avrundingsrest (#51).
#[test]
fn a_tangent_line_touches_after_the_move() {
    let mut c = Construction::new();
    one(&mut c, "k: 4x^2 + y^2 = 961");
    // Linjen gir to plasser for skjæringer; ved berøring er den ene tom.
    let found: Vec<Point2> = input(&mut c, "Skjæring(k, y = 31)")
        .into_iter()
        .filter_map(|id| c.value(id).and_then(GeoValue::as_point))
        .collect();
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(found[0].x.abs() < 1e-9 && (found[0].y - 31.0).abs() < 1e-9, "{found:?}");
    // Like utenfor (512 = 22.62741699…²) er det ingen skjæring.
    one(&mut c, "m: 4x^2 + y^2 = 512");
    let outside = input(&mut c, "Skjæring(m, y = 22.627417)");
    assert!(outside.iter().all(|id| c.value(*id).and_then(GeoValue::as_point).is_none()));
}

/// En liten sirkel ved toppunktet til en stor ellipse: begge skjæringene, og ingen andre (#51).
#[test]
fn a_small_circle_at_a_large_ellipse() {
    let mut c = Construction::new();
    one(&mut c, "k: (x - 4000000)^2 + 4y^2 = 16000000000000");
    one(&mut c, "s: x^2 + y^2 = 1");
    for (first, second) in [("k", "s"), ("s", "k")] {
        let points: Vec<Point2> = input(&mut c, &format!("Skjæring({first}, {second})"))
            .into_iter()
            .map(|id| point(&c, id))
            .collect();
        assert_eq!(points.len(), 2, "{first}, {second}: {points:?}");
        for (p, y) in points.iter().zip([-1.0, 1.0]) {
            assert!(p.x.abs() < 1e-6 && (p.y - y).abs() < 1e-6, "{points:?}");
        }
    }
}

/// #7: nær asymptoten er skjæringen dårlig betinget. Den regnes fra likningene slik de er skrevet,
/// og følger linjen når den endres. En vanlig skjæring er den samme som før.
#[test]
fn a_crossing_near_the_asymptote_has_the_right_digits() {
    let mut c = Construction::new();
    one(&mut c, "h: x^2 - y^2 = 1");
    one(&mut c, "a := 0.9999999999");
    one(&mut c, "l: y = a*x");
    one(&mut c, "k: y = 0.9999999999*x");
    for line in ["l", "k"] {
        let made = input(&mut c, &format!("Skjæring(h, {line})"));
        let xs: Vec<f64> = made.iter().map(|id| point(&c, *id).x).collect();
        assert_eq!(xs.len(), 2);
        for (x, want) in xs.iter().zip([-70_710.678_120_422_52, 70_710.678_120_422_52]) {
            assert!((x - want).abs() < 1e-9, "{line}: {x}");
        }
    }
    // Hyperbelen fra brennpunktene har samme likning som `x^2/9 - y^2/16 = 1`.
    let made = input(&mut c, "Skjæring(Hyperbel((-5, 0), (5, 0), 3), y = 1.3333333333x)");
    let x = point(&c, made[1]).x;
    assert!((x - 424_264.068_714_580_15).abs() < 1e-6, "{x}");
    let made = input(&mut c, "Skjæring(x^2/4 + y^2 = 1, y = 0.5x)");
    assert!((point(&c, made[1]).x - 2f64.sqrt()).abs() < 1e-14);
    let touch = input(&mut c, "Skjæring(x^2/4 + y^2 = 1, y = 1)");
    assert_eq!(point(&c, touch[0]), Point2::new(0.0, 1.0));
}

/// #209: en bratt graf møter ellipsen to steder med nesten samme `x`. Punktet på sirkelen er regnet
/// i flyttall, så ellipsen har bare koeffisientene sine.
#[test]
fn a_steep_graph_meets_the_ellipse_in_two_points() {
    let mut c = Construction::new();
    one(&mut c, "c: x^2 + y^2 = 4");
    one(&mut c, "P = PunktPå(c, 1)");
    one(&mut c, "k = Ellipse((-1, 0), (1, 0), P)");
    one(&mut c, "f(x) := 10000000x + x^2");
    let made = input(&mut c, "Skjæring(f, k)");
    let ys: Vec<f64> = made.iter().map(|id| point(&c, *id).y).collect();
    assert_eq!(ys.len(), 2, "{ys:?}");
    assert!(ys[0] < -1.0 && ys[1] > 1.0, "{ys:?}");
}

/// #219: likningene slik de er skrevet avgjør om kurvene møtes, også der flyttallene ser en
/// berøring eller to parallelle. Punktene følger glideren.
#[test]
fn the_written_equations_decide_a_near_touch() {
    let mut c = Construction::new();
    for (call, expected) in [
        ("Skjæring(x^2 - y^2 = 1, y = 0.9999999999999x)", 2),
        ("Skjæring(x^2 - y^2 = 1, y = 0.9999999999999x + 1)", 2),
        ("Skjæring(x^2 - y^2 = 1, Linje((0, 0), (1, 0.9999999999999)))", 2),
        ("Skjæring(x^2 - y^2 = 1, y = x)", 0),
        ("Skjæring(x^2 + 4y^2 = 4, y = 1.0000000000000001)", 0),
        ("Skjæring(x^2 + 4y^2 = 4, y = 0.9999999999999999)", 2),
        ("Skjæring(x^2 + 4y^2 = 4, y = 1)", 1),
        ("Skjæring(Ellipse((-3, 0), (3, 0), 5), y = 4.0000000000000001)", 0),
        ("Skjæring(x = y^2, y = x + 0.2500000000000001)", 0),
        ("Skjæring(x = y^2, y = 0.0000000000001x)", 2),
        ("Skjæring(Sirkel((0, 0), 1), y = 1.0000000001)", 0),
        ("Skjæring(Sirkel((0, 0), 1), y = 1)", 2),
        ("Skjæring(Sirkel((0, 0), (0, 1)), y = 1.0000000001)", 0),
        ("Skjæring(Sirkel((0, 0), 1), Sirkel((2.0000000000000001, 0), 1))", 0),
        ("Skjæring(y = x, y = 0.9999999999999999x + 1)", 1),
    ] {
        let made = input(&mut c, call);
        let found = made.iter().filter(|id| c.value(**id).is_some_and(|v| v.as_point().is_some()));
        assert_eq!(found.count(), expected, "{call}");
    }

    one(&mut c, "h: x^2 - y^2 = 1");
    let a = one(&mut c, "a = 0.5");
    // Trinnløs glider.
    c.set_slider(a, Some(SliderSpec { step: 0.0, ..Default::default() })).unwrap();
    let line = one(&mut c, "l: y = a*x");
    let made = input(&mut c, "Skjæring(h, l)");
    let x = |c: &Construction| c.value(made[1]).and_then(GeoValue::as_point).map(|p| p.x);
    c.set_number(a, 0.999_999_999_999_9).unwrap();
    assert!((x(&c).unwrap() - 2_236_067.977_499_845_6).abs() < 1e-8);
    c.set_number(a, 1.0).unwrap();
    assert_eq!(x(&c), None);
    c.set_number(a, 0.6).unwrap();
    assert!((x(&c).unwrap() - 1.25).abs() < 1e-14);
    c.delete(line).unwrap();
    assert!(c.get(made[1]).is_none());
}

/// #219: en funksjon mot en linje eller en sirkel leser også tallene slik de er skrevet.
#[test]
fn a_graph_near_a_tangent_uses_the_written_numbers() {
    let mut c = Construction::new();
    for text in ["f(x) = x^2", "g(x) = x^2/3", "h(x) = 1.0000000000000001", "k(x) = 1"] {
        one(&mut c, text);
    }
    for (call, expected) in [
        ("Skjæring(f, y = 2x - 1.0000000000000001)", 0),
        ("Skjæring(f, y = 2x - 1)", 1),
        ("Skjæring(g, y = 2/3*x - 1/3)", 1),
        ("Skjæring(g, y = 10/3*x - 25/3)", 1),
        ("Skjæring(Sirkel((0, 0), 1), h)", 0),
        ("Skjæring(Sirkel((0, 0), 1), k)", 1),
    ] {
        let expr = c.parse(call).unwrap();
        let found = c.input(expr).map_or(0, |made| made.len());
        assert_eq!(found, expected, "{call}");
    }
}

/// Punktene bytter ikke plass når kurvene dras inn mot en berøring langt fra origo (#219): to
/// sirkler skrevet som likninger ved `x = 10000`, som møtes i to punkter med nesten samme `x`.
#[test]
fn two_points_keep_their_places_towards_a_touch() {
    let mut c = Construction::new();
    one(&mut c, "h: (x - 10000)^2 + y^2 = 1");
    let a = one(&mut c, "a = 0.01");
    c.set_slider(a, Some(SliderSpec { step: 0.0, ..Default::default() })).unwrap();
    // Sentrene ligger på en linje med stigning 0.001; `a` er hvor langt inn sirkelen er dratt.
    let k = "k: (x - (10001.999999 - a))^2 + (y - 0.001*(1.999999 - a))^2 = 1";
    one(&mut c, k);
    let made = input(&mut c, "Skjæring(h, k)");
    assert_eq!(made.len(), 2);
    for step in 8..28 {
        let depth = 10f64.powf(-f64::from(step) / 4.0);
        c.set_number(a, depth).unwrap();
        let ys = [0, 1].map(|i| c.value(made[i]).and_then(GeoValue::as_point).map(|p| p.y));
        let [Some(first), Some(second)] = ys else { panic!("{depth:e}: {ys:?}") };
        assert!(first > second, "{depth:e}: {ys:?}");
    }
}

/// Antallet punkter `call` gir.
#[track_caller]
fn count(c: &mut Construction, call: &str) -> usize {
    let expr = c.parse(call).unwrap_or_else(|e| panic!("{call}: {e}"));
    let made = c.input(expr).unwrap_or_default();
    made.iter().filter(|id| c.value(**id).is_some_and(|v| v.as_point().is_some())).count()
}

/// #219: en graf mot en kurve med lange tall eller brøker leser tallene slik de er skrevet, også i
/// sentrum og brennpunkter. Flyttallet av `1.0000000000000001` er 1, og da ble en kurve som går
/// klar av grafen, en berøring.
#[test]
fn a_graph_uses_the_written_centre_and_foci() {
    let mut c = Construction::new();
    one(&mut c, "f(x) = 0");
    for (call, expected) in [
        ("Skjæring(Sirkel((0, 1.0000000000000001), 1), f)", 0),
        ("Skjæring(Sirkel((0, 1 + 1/10^17), 1), f)", 0),
        ("Skjæring(Sirkel((0, 1), 1), f)", 1),
        ("Skjæring(Sirkel((0, 0.9999999999999999), 1), f)", 2),
        ("Skjæring(Sirkel((0, 1/3), 1/3), f)", 1),
        ("Skjæring(Parabel((0, 1.0000000000000001), y = -1), f)", 0),
        ("Skjæring(Parabel((0, 1), y = -1), f)", 1),
        ("Skjæring(Ellipse((-3, 5.0000000000000001), (3, 5.0000000000000001), sqrt(34)), f)", 0),
        ("Skjæring(Ellipse((-3, 5), (3, 5), sqrt(34)), f)", 1),
    ] {
        assert_eq!(count(&mut c, call), expected, "{call}");
    }
}

/// Skjæringen følger sirkelen når den endres over grensen til en berøring og tilbake, og
/// forsvinner med den (#219).
#[test]
fn a_crossing_follows_an_edited_circle() {
    let mut c = Construction::new();
    let f = one(&mut c, "f(x) = 0");
    let k = one(&mut c, "k = Sirkel((0, 1), 1)");
    let made = input(&mut c, "Skjæring(k, f)");
    assert_eq!(made.len(), 1);
    let at = |c: &Construction| c.value(made[0]).and_then(GeoValue::as_point);
    assert!(at(&c).is_some_and(|p| p.norm() < 1e-12), "{:?}", at(&c));
    for (text, touches) in [
        ("Sirkel((0, 1.0000000000000001), 1)", false),
        ("Sirkel((0, 1), 1)", true),
        ("Sirkel((0, 1 + 1/10^30), 1)", false),
        ("Sirkel((0, 1/3), 1/3)", true),
    ] {
        let expr = c.parse(text).unwrap();
        c.edit_input(k, expr).unwrap();
        assert_eq!(at(&c).is_some(), touches, "{text}: {:?}", at(&c));
    }
    c.delete(k).unwrap();
    assert!(c.get(made[0]).is_none() && c.get(f).is_some());
}

/// #219: to kjeglesnitt som går så vidt klar av hverandre, har ingen berøring, heller ikke når en
/// glider flytter dem dit.
#[test]
fn two_conics_that_almost_touch() {
    let mut c = Construction::new();
    for (call, expected) in [
        ("Skjæring(x^2 + 4y^2 = 4, x^2 + (y - 2.0000000000000001)^2 = 1)", 0),
        ("Skjæring(x^2 + 4y^2 = 4, x^2 + (y - 2)^2 = 1)", 1),
        ("Skjæring(x^2 + 4y^2 = 4, x^2 + (y - 1.9)^2 = 1)", 2),
    ] {
        let made = input(&mut c, call);
        let found = made.iter().filter(|id| c.value(**id).is_some_and(|v| v.as_point().is_some()));
        assert_eq!(found.count(), expected, "{call}");
    }
    one(&mut c, "h: x^2 + 4y^2 = 4");
    let a = one(&mut c, "a = 1.5");
    c.set_slider(a, Some(SliderSpec { step: 0.0, ..Default::default() })).unwrap();
    let k = one(&mut c, "k: x^2 + (y - a - 1/10^20)^2 = 1");
    let made = input(&mut c, "Skjæring(h, k)");
    let found = |c: &Construction| {
        made.iter().filter(|id| c.value(**id).is_some_and(|v| v.as_point().is_some())).count()
    };
    let start = found(&c);
    assert!(start >= 2, "{start}");
    c.set_number(a, 2.0).unwrap();
    assert_eq!(found(&c), 0);
    c.set_number(a, 1.5).unwrap();
    assert_eq!(found(&c), start);
    c.delete(k).unwrap();
    assert!(made.iter().all(|id| c.get(*id).is_none()));
}

/// #219: to møtepunkter som er like i flyttall for den ene kurven, er likevel to.
#[test]
fn two_crossings_closer_than_the_rounding() {
    let mut c = Construction::new();
    for call in [
        "Skjæring(x^2 + y^2 = 1, y = 1 - 1/10^40)",
        "Skjæring(Sirkel((0, 0), 1), y = 1 - 1/10^100)",
    ] {
        let made = input(&mut c, call);
        let xs: Vec<f64> = made.iter().map(|id| point(&c, *id).x).collect();
        assert!(
            xs.len() == 2 && xs[0] < 0.0 && xs[1] > 0.0 && (xs[0] + xs[1]).abs() <= 1e-9 * xs[1],
            "{call}: {xs:?}"
        );
    }
    assert_eq!(count(&mut c, "Skjæring(x^2 + y^2 = 1, y = 1 + 1/10^100)"), 0);
}

/// #178: en bratt linje skrevet `y = …` er ikke loddrett. Den har begge punktene, og `x` er ikke 0.
#[test]
fn a_steep_line_is_not_vertical() {
    let mut c = Construction::new();
    one(&mut c, "f(x) = e^x - 2");
    for (call, size) in [
        ("Skjæring(f, y = 100000000000x)", 1e-11),
        ("Skjæring(f, y = 10^13*x)", 1e-13),
        ("Skjæring(f, y = 10^14*x)", 1e-14),
    ] {
        let made = input(&mut c, call);
        assert_eq!(made.len(), 2, "{call}");
        let p = point(&c, made[0]);
        assert!((p.x / size + 1.0).abs() < 0.01 && (p.y + 1.0).abs() < 1e-9, "{call}: {p:?}");
    }
    assert_eq!(count(&mut c, "Skjæring(f, x = 1)"), 1);
}

/// #219: en bratt graf møter ellipsen i to punkter med nesten samme `x`, og begge er med også når
/// en glider har gitt ellipsen et irrasjonalt tall.
#[test]
fn a_steep_graph_meets_an_ellipse_twice() {
    let mut c = Construction::new();
    one(&mut c, "f(x) = x^2 + 20000000x - 1");
    let a = one(&mut c, "a = pi/3");
    for call in
        ["Skjæring(f, Ellipse((-1, 0), (1, 0), 1.1))", "Skjæring(f, Ellipse((-1, 0), (1, 0), a))"]
    {
        let made = input(&mut c, call);
        let ys: Vec<f64> = made.iter().map(|id| point(&c, *id).y).collect();
        assert!(ys.len() == 2 && ys[0] < -0.3 && ys[1] > 0.3, "{call}: {ys:?}");
        if call.contains("a)") {
            c.set_number(a, 1.2).unwrap();
            let ys: Vec<f64> = made.iter().map(|id| point(&c, *id).y).collect();
            assert!(ys[0] < -0.5 && ys[1] > 0.5, "{call}: {ys:?}");
        }
    }
}

/// #219: en koeffisient som forsvinner på tvers av likhetstegnet, er ikke null når den har en rot.
#[test]
fn a_root_does_not_vanish_across_the_equals_sign() {
    let mut c = Construction::new();
    for (equation, expected) in [
        ("(10^15 + sqrt(2)) x = 10^15 x + y", std::f64::consts::SQRT_2),
        ("(10^14 + sqrt(2)) x = 10^14 x + y", std::f64::consts::SQRT_2),
        ("(10^17 + pi) x = 10^17 x + y", std::f64::consts::PI),
        ("(10^15 + 3) x = 10^15 x + y", 3.0),
        // Dette er bare avrunding: koeffisienten er null.
        ("y + sqrt(2) x = sqrt(8)/2 x + 1", 1.0),
        ("y + 0.1 sqrt(2) x + 0.2 sqrt(2) x = 0.3 sqrt(2) x + 1", 1.0),
    ] {
        let made = input(&mut c, &format!("Skjæring({equation}, x = 1)"));
        let p = point(&c, made[0]);
        assert!((p.y - expected).abs() < 1e-12 && (p.x - 1.0).abs() < 1e-12, "{equation}: {p:?}");
    }
    // Etter en redigering følger linjen den nye likningen.
    let l = one(&mut c, "l: (10^15 + sqrt(2)) x = 10^15 x + y");
    let made = input(&mut c, "Skjæring(l, x = 1)");
    let expr = c.parse("(10^15 + sqrt(3)) x = 10^15 x + y").unwrap();
    c.edit_input(l, expr).unwrap();
    assert!((point(&c, made[0]).y - 3f64.sqrt()).abs() < 1e-12);
    c.delete(l).unwrap();
    assert!(c.get(made[0]).is_none());
}

/// #219: to møtepunkter tett ved origo har hver sine koordinater, også når origo ligger langt fra
/// punktet de ordnes fra.
#[test]
fn two_crossings_close_to_the_origin_keep_their_coordinates() {
    let mut c = Construction::new();
    one(&mut c, "h: (x-1)^2+(y-1)^2 = 2+1/10^40");
    one(&mut c, "k: (x+1)^2+(y+1)^2 = 2+1/10^40");
    let at = 0.5f64.sqrt() * 1e-20;
    for (call, side) in [("Skjæring(h, k, 1)", 1.0), ("Skjæring(h, k, 2)", -1.0)] {
        let id = one(&mut c, call);
        let p = point(&c, id);
        let off = (p.x - side * at).abs().max((p.y + side * at).abs());
        assert!(off < 1e-6 * at, "{call}: {p:?}");
    }
}
