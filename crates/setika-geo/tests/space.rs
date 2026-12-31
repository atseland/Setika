//! 3D-objekter i konstruksjonen: inntasting, avhengigheter, målinger, verktøy og lagring.

use setika_geo::{
    Construction, Dimension, GeoValue, ObjectId, ObjectKind as K, SpaceClick, SpaceTool,
    SpaceToolSession, SpaceValue, ToolOutcome,
};
use setika_space::{Item3, Quality, Vec3, ViewBox};

#[track_caller]
fn input(c: &mut Construction, text: &str) -> Vec<ObjectId> {
    let expr = c.parse(text).unwrap_or_else(|e| panic!("{text}: {}", e.message));
    c.input_with(expr, setika_geo::Sliders::Create).unwrap_or_else(|e| panic!("{text}: {e}"))
}

#[track_caller]
fn kind(c: &Construction, name: &str) -> K {
    c.get(c.find(name).unwrap_or_else(|| panic!("mangler {name}"))).unwrap().kind
}

#[track_caller]
fn value<'a>(c: &'a Construction, name: &str) -> &'a GeoValue {
    c.value(c.find(name).unwrap_or_else(|| panic!("mangler {name}"))).unwrap()
}

#[track_caller]
fn number(c: &Construction, name: &str) -> f64 {
    value(c, name).as_number().unwrap_or_else(|| panic!("{name}: {:?}", value(c, name)))
}

#[track_caller]
fn point(c: &Construction, name: &str) -> Vec3 {
    match value(c, name) {
        GeoValue::Space(SpaceValue::Point(p)) => *p,
        other => panic!("{name}: {other:?}"),
    }
}

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-9 * (1.0 + b.abs())
}

fn scene(c: &Construction) -> Vec<Item3> {
    let quality = Quality { implicit_cells: 24, ..Quality::default() };
    c.space_items(&ViewBox::cube(5.0), &quality, 400.0)
}

fn meshes(c: &Construction, name: &str) -> usize {
    let id = c.find(name).unwrap().0;
    scene(c).iter().filter(|i| matches!(i, Item3::Mesh { object: Some(o), .. } if *o == id)).count()
}

#[test]
fn typed_objects_get_the_right_kind() {
    let mut c = Construction::new_space();
    for (text, name, expected) in [
        ("A = (1, 2, 3)", "A", K::Point3),
        ("f(x, y) = x*y", "f", K::Function),
        ("r(t) = (cos(t), sin(t), t/5)", "r", K::Curve3),
        ("h = Kurve(cos(s), sin(s), s, s, 0, 6)", "h", K::Curve3),
        ("m = Flate((u*cos(v), u*sin(v), u), u, 0, 2, v, 0, 6)", "m", K::Surface),
        ("u = Vektor((1, 1, 0))", "u", K::Vector3),
    ] {
        input(&mut c, text);
        assert_eq!(kind(&c, name), expected, "{text}");
    }
    // Parameterne ble ikke til glidere.
    assert!(c.find("s").is_none() && c.find("t").is_none() && c.find("v").is_none());
    let surface = input(&mut c, "z = x^2 + y^2")[0];
    assert_eq!(c.get(surface).unwrap().kind, K::Surface);
    let plane = input(&mut c, "x + y + z = 3")[0];
    assert_eq!(c.get(plane).unwrap().kind, K::Plane);
    let ball = input(&mut c, "x^2 + y^2 + z^2 = 9")[0];
    assert_eq!(c.get(ball).unwrap().kind, K::Surface);
    // En likning uten z er et plan eller en flate i rommet, ikke en linje eller en kurve.
    let wall = input(&mut c, "y = 2x + 1")[0];
    assert_eq!(c.get(wall).unwrap().kind, K::Plane);
    for id in [surface, plane, ball, wall] {
        let name = c.get(id).unwrap().name.clone();
        assert_eq!(meshes(&c, &name), 1, "{name}");
    }
    for name in ["f", "m"] {
        assert_eq!(meshes(&c, name), 1, "{name}");
    }
}

#[test]
fn sliders_drive_surfaces_planes_and_spheres() {
    let mut c = Construction::new_space();
    input(&mut c, "g = Flate((u, v, k*u), u, 0, 1, v, 0, 1)");
    assert_eq!(number(&c, "k"), 1.0);
    input(&mut c, "z = a x + y");
    input(&mut c, "M = (0, 0, 0)");
    input(&mut c, "r = 2");
    input(&mut c, "s = Kule(M, r)");
    input(&mut c, "V = Volum(s)");
    assert!(near(number(&c, "V"), 32.0 / 3.0 * std::f64::consts::PI));
    let r = c.find("r").unwrap();
    c.set_number(r, 3.0).unwrap();
    assert!(near(number(&c, "V"), 36.0 * std::f64::consts::PI));
    // Omdøping følger med inn i kommandoene, og parametrene røres ikke.
    c.rename(r, "radius").unwrap();
    let k = c.find("k").unwrap();
    c.rename(k, "w").unwrap();
    assert!(near(number(&c, "V"), 36.0 * std::f64::consts::PI));
    assert!(c.find("g").is_some_and(|id| c.value(id).unwrap().is_defined()));
}

#[test]
fn planes_solids_intersections_and_measures() {
    let mut c = Construction::new_space();
    for text in [
        "A = (0, 0, 0)",
        "B = (2, 0, 0)",
        "C = (0, 2, 0)",
        "D = (0, 0, 2)",
        "p = Plan(B, C, D)",
        "k = Kube(A, B)",
        "V = Volum(k)",
        "O = Overflate(k)",
        "g = Linje(A, (1, 1, 1))",
        "S = Skjæring(g, p)",
        "d = Avstand(A, p)",
        "q = Plan((0, 0, 1), (1, 0, 1), (0, 1, 1))",
        "l = Skjæring(p, q)",
        "K = Kule(A, 2)",
        "c = Skjæring(q, K)",
        "alfa := Vinkel(p, q)",
        "P = Pyramide(A, B, (2, 2, 0), C, 3)",
        "W = Volum(P)",
        "E = (0, 0, 3)",
        "R = Prisme(A, B, C, E)",
        "U = Volum(R)",
        "y1 = Sylinder(A, D, 1)",
        "Y = Volum(y1)",
        "n = Kjegle(A, D, 1)",
        "T = Tetraeder(A, B)",
        "N = Normal(D, q)",
        "H = Midtpunkt(B, C)",
        "w = Vektor(A, B)",
        "L = Lengde(w)",
        "Z = z(D)",
    ] {
        input(&mut c, text);
    }
    assert_eq!(kind(&c, "p"), K::Plane);
    assert_eq!(kind(&c, "k"), K::Solid);
    assert!(near(number(&c, "V"), 8.0), "{}", number(&c, "V"));
    assert!(near(number(&c, "O"), 24.0));
    let s = point(&c, "S");
    assert!(near(s.x, 2.0 / 3.0) && near(s.z, 2.0 / 3.0), "{s:?}");
    assert!(near(number(&c, "d"), 2.0 / 3f64.sqrt()));
    assert_eq!(kind(&c, "l"), K::Line3);
    assert_eq!(kind(&c, "c"), K::Circle3);
    assert_eq!(kind(&c, "alfa"), K::Angle);
    assert!(near(number(&c, "alfa"), (1.0 / 3f64.sqrt()).acos()));
    assert!(near(number(&c, "W"), 4.0), "{}", number(&c, "W"));
    assert!(near(number(&c, "U"), 6.0), "{}", number(&c, "U"));
    assert!(near(number(&c, "Y"), 2.0 * std::f64::consts::PI));
    assert!(near(number(&c, "L"), 2.0));
    assert!(near(number(&c, "Z"), 2.0));
    assert_eq!(point(&c, "H"), Vec3::new(1.0, 1.0, 0.0));
    for name in ["p", "k", "K", "P", "R", "y1", "n", "T"] {
        assert_eq!(meshes(&c, name), 1, "{name}");
    }
    // Å dra et hjørne oppdaterer alt som avhenger av det.
    let b = c.find("B").unwrap();
    c.drag_point3(b, [3.0, 0.0, 0.0]).unwrap();
    assert!(near(number(&c, "V"), 27.0));
    assert!(c.drag_point3(c.find("H").unwrap(), [0.0; 3]).is_err());
}

#[test]
fn the_midpoint_of_a_sphere_or_circle_in_space_is_its_centre() {
    let mut c = Construction::new_space();
    input(&mut c, "k = Kule((1, 2, 3), 2)");
    input(&mut c, "A = Midtpunkt(k)");
    input(&mut c, "s = Skjæring(Plan(z = 1), Kule((0, 0, 0), 2))");
    input(&mut c, "C = Midtpunkt(s)");
    for name in ["A", "C"] {
        assert_eq!(kind(&c, name), K::Point3, "{name}");
    }
    assert_eq!(point(&c, "A"), Vec3::from([1.0, 2.0, 3.0]));
    let p = point(&c, "C");
    assert!(near(p.x, 0.0) && near(p.y, 0.0) && near(p.z, 1.0), "{p:?}");
}

#[test]
fn line_sphere_intersection_gives_two_points() {
    let mut c = Construction::new_space();
    input(&mut c, "O = (0, 0, 0)");
    input(&mut c, "g = Linje(O, (1, 0, 0))");
    input(&mut c, "s = Kule(O, 2)");
    let made = input(&mut c, "Skjæring(g, s)");
    assert_eq!(made.len(), 2);
    let xs: Vec<f64> = made
        .iter()
        .map(|id| match c.value(*id).unwrap() {
            GeoValue::Space(SpaceValue::Point(p)) => p.x,
            other => panic!("{other:?}"),
        })
        .collect();
    assert!(near(xs[0], -2.0) && near(xs[1], 2.0), "{xs:?}");
}

#[test]
fn space_objects_survive_export_and_import() {
    let mut c = Construction::new_space();
    for text in [
        "A = (1, -2, 0.5)",
        "B = (x(A) + 1, 2, 3)",
        "r(t) = (cos(t), sin(t), t)",
        "m = Flate((u, v, u*v), u, 0, 1, v, 0, 1)",
        "z = x^2 - y^2",
        "x + z = 1",
        "g = Linje(A, B)",
        "s = Kule(A, B)",
        "V = Volum(s)",
        "poly1 = Mangekant((0, 0, 1), (1, 0, 1), (0, 1, 1))",
    ] {
        input(&mut c, text);
    }
    let records = c.export().unwrap();
    let back = Construction::import_in(Dimension::Space, &records, Vec::new(), false).unwrap();
    assert_eq!(back.len(), c.len());
    for (x, y) in c.objects().zip(back.objects()) {
        assert_eq!((&x.name, x.kind, &x.value), (&y.name, y.kind, &y.value));
        assert_eq!(x.style, y.style);
    }
}

#[test]
fn tools_build_a_pyramid_and_a_plane() {
    let mut c = Construction::new_space();
    let mut tool = SpaceToolSession::new(SpaceTool::Pyramid);
    let ground = |x: f64, y: f64| SpaceClick { target: None, ground: Some([x, y]), tolerance: 0.1 };
    for (x, y) in [(0.0, 0.0), (3.0, 0.0), (0.0, 3.0)] {
        assert_eq!(tool.click(&mut c, ground(x, y)).unwrap(), ToolOutcome::Pending);
    }
    assert_eq!(tool.click(&mut c, ground(0.01, 0.0)).unwrap(), ToolOutcome::NeedsValue);
    assert!(c.is_empty());
    let height = c.parse("4").unwrap();
    let ToolOutcome::Created(ids) = tool.provide_value(&mut c, height).unwrap() else {
        panic!("ingen pyramide")
    };
    assert_eq!(ids.len(), 4);
    let solid = c.get(ids[3]).unwrap();
    let GeoValue::Space(SpaceValue::Solid(s)) = &solid.value else { panic!("{:?}", solid.value) };
    assert!(near(s.volume(), 6.0), "{}", s.volume());
    assert!(c.undo() && c.is_empty() && c.redo());

    let mut volume = SpaceToolSession::new(SpaceTool::Volume);
    let click = SpaceClick { target: Some(ids[3]), ground: None, tolerance: 0.1 };
    let ToolOutcome::Created(made) = volume.click(&mut c, click).unwrap() else { panic!() };
    assert!(near(c.value(made[0]).unwrap().as_number().unwrap(), 6.0));

    let mut plane = SpaceToolSession::new(SpaceTool::Plane);
    for id in &ids[..2] {
        let click = SpaceClick { target: Some(*id), ground: None, tolerance: 0.1 };
        assert_eq!(plane.click(&mut c, click).unwrap(), ToolOutcome::Pending);
    }
    let ToolOutcome::Created(made) = plane.click(&mut c, ground(5.0, 5.0)).unwrap() else {
        panic!()
    };
    assert_eq!(c.get(made[1]).unwrap().kind, K::Plane);
}

#[test]
fn a_prism_on_a_polygon_waits_for_a_usable_height() {
    let mut c = Construction::new_space();
    input(&mut c, "poly1 = Mangekant((0, 0, 0), (1, 0, 0), (0, 1, 0))");
    let base = c.find("poly1").unwrap();
    let before = c.len();
    let mut tool = SpaceToolSession::new(SpaceTool::Prism);
    let on_base = SpaceClick { target: Some(base), ground: Some([5.0, 5.0]), tolerance: 0.1 };
    assert_eq!(tool.click(&mut c, on_base).unwrap(), ToolOutcome::NeedsValue);
    assert!(tool.awaiting_value() && tool.pending().is_empty());
    assert_eq!(tool.selected(), [base]);
    // Mens høyden mangler, tas det ikke imot flere klikk.
    assert_eq!(tool.click(&mut c, on_base).unwrap(), ToolOutcome::Ignored);
    // En høyde som ikke kan regnes ut, beholder valget.
    let unknown = c.parse("h").unwrap();
    assert!(tool.provide_value(&mut c, unknown).is_err());
    assert!(tool.awaiting_value() && c.len() == before);
    let height = c.parse("2").unwrap();
    let ToolOutcome::Created(_) = tool.provide_value(&mut c, height.clone()).unwrap() else {
        panic!("ikke noe prisme")
    };
    assert!(!tool.awaiting_value() && tool.pick_count() == 0 && c.len() > before);
    assert!(tool.provide_value(&mut c, height).is_err());
    // Slettes grunnflaten mens høyden mangler, starter verktøyet på nytt.
    assert_eq!(tool.click(&mut c, on_base).unwrap(), ToolOutcome::NeedsValue);
    c.delete(base).unwrap();
    let ground = SpaceClick { target: None, ground: Some([5.0, 5.0]), tolerance: 0.1 };
    assert_eq!(tool.click(&mut c, ground).unwrap(), ToolOutcome::Pending);
    assert!(!tool.awaiting_value() && tool.pick_count() == 1);
}

#[test]
fn defined_functions_do_not_pass_for_planes() {
    // Knekken ligger mellom alle stikkprøvene, så bare oppbygningen av h avslører den.
    let mut c = Construction::new_space();
    for text in [
        "h(t) = Hvis(abs(t - 2) < 1, t, 0)",
        "k(s, t) = h(s) + 0 t",
        "g(t) = 2 t",
        "a: x + y + z = h(x)",
        "b: x + y + z = k(x, y)",
        "p: x + y + z = g(x)",
    ] {
        input(&mut c, text);
    }
    // Hvor langt flaten kommer fra planet x + y + z = 0.
    let off = |c: &Construction, name: &str| {
        let id = c.find(name).unwrap().0;
        scene(c)
            .iter()
            .filter_map(|i| match i {
                Item3::Mesh { mesh, object: Some(o), .. } if *o == id => Some(&mesh.positions),
                _ => None,
            })
            .flatten()
            .map(|p| (p[0] + p[1] + p[2]).abs())
            .fold(0.0_f32, f32::max)
    };
    assert!(off(&c, "a") > 0.5, "a: {}", off(&c, "a"));
    assert!(off(&c, "b") > 0.5, "b: {}", off(&c, "b"));
    // En lineær funksjon gir fortsatt et plan, her -x + y + z = 0.
    let id = c.find("p").unwrap().0;
    for item in scene(&c) {
        if let Item3::Mesh { mesh, object: Some(o), .. } = item
            && o == id
        {
            assert!(mesh.positions.iter().all(|p| (-p[0] + p[1] + p[2]).abs() < 1e-3));
            assert!(mesh.indices.len() < 100, "planet er en mangekant");
        }
    }
    assert!(meshes(&c, "p") > 0);
}

#[test]
fn degree_mode_visibility_and_locking_apply_in_space() {
    let mut c = Construction::new_space();
    for text in ["O = (0, 0, 0)", "g = Linje(O, (1, 0, 1))", "p = Plan(O, (1, 0, 0), (0, 1, 0))"] {
        input(&mut c, text);
    }
    input(&mut c, "a = Vinkel(g, p)");
    input(&mut c, "r(t) = (cos(t), sin(t), 0)");
    let radians = number(&c, "a");
    assert!(near(radians, std::f64::consts::FRAC_PI_4));
    c.set_degrees(true);
    // Vinkelobjektet er fortsatt lagret i radianer.
    assert!(near(number(&c, "a"), radians), "{}", number(&c, "a"));

    let o = c.find("O").unwrap();
    let drawn = |c: &Construction| {
        scene(c).iter().any(|i| matches!(i, Item3::Point { object: Some(id), .. } if *id == o.0))
    };
    assert!(drawn(&c));
    input(&mut c, "k = 0");
    let condition = c.parse("k > 1").unwrap();
    c.set_condition(o, Some(condition)).unwrap();
    assert!(!drawn(&c));
    c.set_condition(o, None).unwrap();
    let mut style = c.get(o).unwrap().style.clone();
    style.look.fixed = true;
    c.set_style(o, style).unwrap();
    assert!(!c.is_free_point3(o) && c.drag_point3(o, [1.0; 3]).is_err());
}

#[test]
fn english_command_names_work_in_space() {
    let mut c = Construction::new_space();
    for text in [
        "O = (0, 0, 0)",
        "A = (2, 0, 0)",
        "g = Line(O, (1, 1, 1))",
        "h = Segment(O, A)",
        "u = Vector(O, A)",
        "M = Midpoint(O, A)",
        "p = Plane((1, 0, 0), (0, 1, 0), (0, 0, 1))",
        "S = Intersect(g, p)",
        "n = Perpendicular(O, p)",
        "s = Sphere(O, 1)",
        "q = Polygon(O, A, (0, 2, 0))",
        "a = Prism(q, 1)",
        "b = Pyramid(q, 3)",
        "k = Cube(O, A)",
        "t = Tetrahedron(O, A)",
        "o = Octahedron(O, A)",
        "d = Dodecahedron(O, A)",
        "j = Icosahedron(O, A)",
        "c = Cylinder(O, A, 1)",
        "w = Cone(O, A, 1)",
        "V = Volume(k)",
        "F = SurfaceArea(k)",
        "D = Distance(O, p)",
        "v = Angle(g, p)",
        "r = Curve(t_1, t_1, t_1, t_1, 0, 1)",
        "m = Surface((u_1, v_1, 1), u_1, 0, 1, v_1, 0, 1)",
    ] {
        input(&mut c, text);
    }
    assert!(
        c.objects().all(|o| o.value.is_defined()),
        "{:?}",
        c.objects().find(|o| !o.value.is_defined())
    );
    assert!(near(number(&c, "V"), 8.0) && near(number(&c, "F"), 24.0));
    assert!(near(number(&c, "D"), 1.0 / 3f64.sqrt()));
    for name in ["a", "b", "k", "t", "o", "d", "j", "c", "w"] {
        assert_eq!(kind(&c, name), K::Solid, "{name}");
    }
}

// Planet leses av leddene, så et stort konstantledd spiser ikke koeffisientene.
#[test]
fn planes_far_from_the_origin_have_values() {
    let mut c = Construction::new_space();
    input(&mut c, "E: x + y + z = 10^20");
    input(&mut c, "F: x + y + z = 100000000000000");
    input(&mut c, "G: 0.1 x + z = 1");
    for (name, normal, d) in [
        ("E", Vec3::new(1.0, 1.0, 1.0), 1e20),
        ("F", Vec3::new(1.0, 1.0, 1.0), 1e14),
        ("G", Vec3::new(0.1, 0.0, 1.0), 1.0),
    ] {
        assert_eq!(kind(&c, name), K::Plane, "{name}");
        match value(&c, name) {
            GeoValue::Space(SpaceValue::Plane(p)) => assert_eq!((p.normal, p.d), (normal, d)),
            other => panic!("{name}: {other:?}"),
        }
    }
}

/// Typen avgjøres av skrivemåten: bare likninger uten potenser og funksjonskall av koordinatene er
/// plan. Resten er flater, også når de tegnes flate.
#[test]
fn what_is_typed_as_a_plane() {
    let mut c = Construction::new_space();
    input(&mut c, "f(x) = 2x");
    for (name, text, expected) in [
        ("a", "a: x + y/2 - 3 = z", K::Plane),
        ("b", "b: x^1 + z = 1", K::Surface),
        ("d", "d: z = f(x) + y", K::Surface),
        ("g", "g: x y - x y + z = 1", K::Surface),
        ("h", "h: z = x + 10^(-12) x^2", K::Surface),
    ] {
        input(&mut c, text);
        assert_eq!(kind(&c, name), expected, "{text}");
        assert!(value(&c, name).is_defined() && meshes(&c, name) > 0, "{text}");
    }
}

#[test]
fn overlapping_curves_do_not_create_isolated_hits() {
    let mut c = Construction::new_space();
    input(&mut c, "h=Kurve(t,t^2,0,t,0,1)");
    input(&mut c, "k=Kurve(s^2,s^4,0,s,0,1)");
    let ids = input(&mut c, "Skjæring(h,k)");
    assert!(ids.iter().all(|id| !c.value(*id).unwrap().is_defined()), "{ids:?}");
}
#[test]
fn isolated_curve_hits() {
    for other in ["k = Kurve(s,0,1,s,-2,2)", "k = Flate((u,v,1),u,-2,2,v,-2,2)"] {
        let mut c = Construction::new_space();
        input(&mut c, "h = Kurve(t,0,t^2,t,-2,2)");
        input(&mut c, other);
        let ids = input(&mut c, "Skjæring(h,k)");
        assert_eq!(ids.len(), 2, "{other}");
        for (id, x) in ids.into_iter().zip([-1., 1.]) {
            assert!(near(point(&c, &c.get(id).unwrap().name).x, x));
        }
    }
}
#[test]
fn curve_plane_hits_follow_the_parameter_interval() {
    let mut c = Construction::new_space();
    input(&mut c, "h = Kurve(t, t, t^2-1, t, -2, 2)");
    input(&mut c, "p = Plan((0,0,0), (1,0,0), (0,1,0))");
    let ids = input(&mut c, "Skjæring(h, p)");
    assert_eq!(ids.len(), 2);
    for (id, x) in ids.into_iter().zip([-1., 1.]) {
        let pos = point(&c, &c.get(id).unwrap().name);
        assert!(near(pos.x, x) && near(pos.z, 0.));
    }
}

#[test]
fn curve_plane_adds_new_hits_and_reuses_their_ids() {
    let mut c = Construction::new_space();
    let a = input(&mut c, "a = 0")[0];
    input(&mut c, "h = Kurve(t,t,t^2-a,t,-2,2)");
    input(&mut c, "p = Plan((0,0,0),(1,0,0),(0,1,0))");
    let ids = input(&mut c, "Skjæring(h,p)");
    assert_eq!(ids.len(), 1);
    let n = c.objects().count();
    c.set_number(a, 1.).unwrap();
    c.add_missing_solutions(&ids).unwrap();
    assert_eq!(c.objects().count(), n + 1);
    let second = c.objects().last().unwrap().id;
    assert!(near(point(&c, &c.get(second).unwrap().name).x, 1.));
    c.add_missing_solutions(&[ids[0], second]).unwrap();
    assert_eq!(c.len(), n + 1);
    assert!(c.undo());
    assert_eq!(c.len(), n);
    assert!(c.redo());
    let mut c =
        Construction::import_in(Dimension::Space, &c.export().unwrap(), Vec::new(), false).unwrap();
    c.set_number(a, 0.).unwrap();
    c.set_number(a, 1.).unwrap();
    c.add_missing_solutions(&[ids[0], second]).unwrap();
    assert_eq!(c.len(), n + 1);
    assert!(near(point(&c, &c.get(second).unwrap().name).x, 1.));
}

/// L3-G-1: avstand fra linjestykke eller stråle bruker selve stykket, ikke hele linjen.
#[test]
fn distance_uses_segment_extent() {
    let mut c = Construction::new_space();
    for text in [
        "p = Plan((0,0,0),(1,0,0),(0,1,0))",
        "s = Linjestykke((0,0,1),(0,0,2))",
        "t = Linjestykke((0,0,4),(0,0,5))",
        "u = Linjestykke((0,0,1),(1,0,2))",
        "v = Linjestykke((0,0,-1),(0,0,2))",
        "w = Linjestykke((0,0,0),(1,0,0))",
        "m = Linjestykke((3,1,0),(3,2,0))",
        "g = Linje((0,0,4),(0,0,5))",
        "d1 = Avstand(s, p)",
        "d2 = Avstand(s, t)",
        "d3 = Avstand(u, p)",
        "d4 = Avstand(v, p)",
        "d5 = Avstand(w, m)",
        "d6 = Avstand(s, g)",
        "d7 = Avstand(p, u)",
    ] {
        input(&mut c, text);
    }
    assert!(near(number(&c, "d1"), 1.0), "{}", number(&c, "d1"));
    assert!(near(number(&c, "d2"), 2.0), "{}", number(&c, "d2"));
    assert!(near(number(&c, "d3"), 1.0), "{}", number(&c, "d3"));
    // Stykket krysser planet: avstand 0.
    assert!(near(number(&c, "d4"), 0.0));
    assert!(near(number(&c, "d5"), 5f64.sqrt()), "{}", number(&c, "d5"));
    // En hel linje på samme akse har avstand 0 til stykket, og symmetrisk i argumentene.
    assert!(near(number(&c, "d6"), 0.0));
    assert!(near(number(&c, "d7"), 1.0));
}

/// Et linjestykke som treffer planet har nøyaktig avstand 0, ikke en avrundingsrest.
#[test]
fn segment_crossing_a_plane_has_exactly_zero_distance() {
    let mut c = Construction::new_space();
    for text in [
        "p = Plan((0,0,0),(1,0,0),(0,1,0))",
        "s = Linjestykke((0,0,1),(0,0,-48))",
        "d = Avstand(s, p)",
    ] {
        input(&mut c, text);
    }
    assert_eq!(number(&c, "d"), 0.0);
}

#[test]
fn an_open_end_of_the_domain_is_not_a_hit() {
    let mut c = Construction::new_space();
    for line in [
        "P(t) := (t, 0, 0), 0 < t <= 3",
        "Q(u) := (0, u, 0), -1 <= u <= 1",
        "R(v) := (v, 0, 0), 0 <= v <= 3",
        "p: x = 0",
        "A = Skjæring(P, Q)",
        "B = Skjæring(Q, P)",
        "C = Skjæring(P, p)",
        "D = Skjæring(R, Q)",
        "E = Skjæring(R, p)",
    ] {
        input(&mut c, line);
    }
    for name in ["A", "B", "C"] {
        assert_eq!(value(&c, name), &GeoValue::Undefined, "{name}");
    }
    for name in ["D", "E"] {
        assert!(point(&c, name).length() < 1e-9, "{name}");
    }
}

/// E88: den deriverte av en romkurve er selv en romkurve og tegnes.
#[test]
fn the_derivative_of_a_space_curve_is_a_space_curve() {
    let mut c = Construction::new_space();
    input(&mut c, "v(t) := (t, t^2, t)");
    let made = input(&mut c, "a(t) := v'(t)");
    assert_eq!(kind(&c, "a"), K::Curve3);
    let drawn = scene(&c).into_iter().any(|item| {
        matches!(item, Item3::Polyline { object: Some(o), ref points, .. } if o == made[0].0 && points.len() > 2)
    });
    assert!(drawn, "{:?}", scene(&c));
}

/// E88: vektorregningen virker med tre koordinater. Et punkt pluss en vektor er et punkt, to
/// vektorer gir en vektor, og regningen følger punktene den nevner.
#[test]
fn points_and_vectors_add_up_in_space() {
    let mut c = Construction::new_space();
    input(&mut c, "A = (1, 2, 3)");
    input(&mut c, "v = [1, 1, 1]");
    input(&mut c, "B = A + 2*[1, 1, 1]");
    assert_eq!(kind(&c, "B"), K::Point3);
    assert_eq!(point(&c, "B"), Vec3::new(3.0, 4.0, 5.0));
    input(&mut c, "E = A + v");
    assert_eq!(point(&c, "E"), Vec3::new(2.0, 3.0, 4.0));
    input(&mut c, "w = 2v - [0, 0, 1]");
    assert_eq!(kind(&c, "w"), K::Vector3);
    match value(&c, "w") {
        GeoValue::Space(SpaceValue::Vector { end, .. }) => {
            assert_eq!(*end, Vec3::new(2.0, 2.0, 1.0));
        }
        other => panic!("w: {other:?}"),
    }
    input(&mut c, "d = v*w");
    assert!(near(number(&c, "d"), 5.0));
    input(&mut c, "n = abs(w)");
    assert!(near(number(&c, "n"), 3.0));
    // Regningen følger punktet.
    let a = c.find("A").unwrap();
    c.drag_point3(a, [0.0, 0.0, 0.0]).unwrap();
    assert_eq!(point(&c, "B"), Vec3::new(2.0, 2.0, 2.0));
    // To punkter trekkes ikke fra hverandre, som i planet.
    let e =
        c.parse("A - E").map_err(|e| e.message).and_then(|x| c.input(x).map_err(|e| e.message()));
    assert_eq!(e.unwrap_err().code, "cas.pointDifference");
}

#[test]
fn the_vector_tools_in_space() {
    // D344: Kryssprodukt av to vektorer, og Gjør om til punkt/vektor.
    let mut c = Construction::new_space();
    let u = input(&mut c, "u = Vektor((1, 0, 0))")[0];
    let v = input(&mut c, "v = Vektor((0, 1, 0))")[0];
    let a = input(&mut c, "A = (1, 2, 3)")[0];
    let on = |id| SpaceClick { target: Some(id), ground: None, tolerance: 0.1 };
    let mut cross = SpaceToolSession::new(SpaceTool::CrossProduct);
    // Et punkt er ikke en vektor.
    assert_eq!(cross.click(&mut c, on(a)).unwrap(), ToolOutcome::Ignored);
    assert_eq!(cross.click(&mut c, on(u)).unwrap(), ToolOutcome::Pending);
    let ToolOutcome::Created(made) = cross.click(&mut c, on(v)).unwrap() else { panic!() };
    let GeoValue::Space(SpaceValue::Vector { start, end }) = c.value(made[0]).unwrap() else {
        panic!("{:?}", c.value(made[0]))
    };
    assert_eq!(*end - *start, Vec3::new(0.0, 0.0, 1.0));

    let ToolOutcome::Created(made) =
        SpaceToolSession::new(SpaceTool::PointVector).click(&mut c, on(a)).unwrap()
    else {
        panic!()
    };
    assert_eq!(c.get(made[0]).unwrap().kind, K::Vector3);
    let ToolOutcome::Created(made) =
        SpaceToolSession::new(SpaceTool::PointVector).click(&mut c, on(u)).unwrap()
    else {
        panic!()
    };
    assert_eq!(c.get(made[0]).unwrap().kind, K::Point3);
    let name = c.get(made[0]).unwrap().name.clone();
    assert_eq!(point(&c, &name), Vec3::new(1.0, 0.0, 0.0));
}

#[test]
fn a_cross_product_written_as_an_operation_is_a_space_vector() {
    // `Kryssprodukt(u, v)` tolkes som `u × v`; begge skrivemåtene gir en vektor i figuren, som et
    // plan kan bruke som normalvektor.
    for text in ["n = a × b", "n = Kryssprodukt(a, b)"] {
        let mut c = Construction::new_space();
        input(&mut c, "a = (1, -4, 3)");
        input(&mut c, "b = Vektor((2, 1, -1))");
        let n = input(&mut c, text)[0];
        assert_eq!(c.get(n).unwrap().kind, K::Vector3, "{text}");
        let GeoValue::Space(SpaceValue::Vector { start, end }) = c.value(n).unwrap() else {
            panic!("{text}: {:?}", c.value(n))
        };
        assert_eq!(*end - *start, Vec3::new(1.0, 7.0, 9.0), "{text}");
    }
}
