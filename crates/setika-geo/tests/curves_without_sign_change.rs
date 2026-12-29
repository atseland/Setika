//! Likninger der `venstre − høyre` er null uten å skifte fortegn (`(y − x²)² = 0`,
//! `|y − x| = 0`): hver faktor tegnes for seg, og det som ikke kan deles, meldes fra om.

mod common;

use common::*;
use setika_geo::{Construction, ObjectId, Viewport};
use setika_space::{Item3, Quality, ViewBox};

#[track_caller]
fn one(c: &mut Construction, text: &str) -> ObjectId {
    let expr = c.parse(text).unwrap_or_else(|e| panic!("{text}: {e}"));
    c.input(expr).unwrap_or_else(|e| panic!("{text}: {e}"))[0]
}

fn view(cx: f64, cy: f64, half: f64) -> Viewport {
    Viewport {
        xmin: cx - half,
        xmax: cx + half,
        ymin: cy - half,
        ymax: cy + half,
        px_width: 800.0,
        px_height: 800.0,
    }
}

/// Utsnittene eleven kan komme til: standard, panorert litt og mye, zoomet inn og ut.
fn views() -> Vec<Viewport> {
    vec![
        view(0.0, 0.0, 10.0),
        view(0.137, 0.291, 10.0),
        view(1.7, -0.63, 9.3),
        view(1.9, 1.8, 1.0),
        view(0.0, 0.0, 40.0),
    ]
}

/// Tegnes punktet `p`: går et linjestykke gjennom det, innenfor en rute?
fn covers(lines: &[Vec<(f64, f64)>], p: (f64, f64), tolerance: f64) -> bool {
    lines.iter().any(|l| {
        l.windows(2).any(|w| {
            let (d, e) = ((w[1].0 - w[0].0, w[1].1 - w[0].1), (p.0 - w[0].0, p.1 - w[0].1));
            let squared = d.0 * d.0 + d.1 * d.1;
            let t = if squared == 0.0 { 0.0 } else { (d.0 * e.0 + d.1 * e.1) / squared };
            let t = t.clamp(0.0, 1.0);
            (e.0 - t * d.0).hypot(e.1 - t * d.1) <= tolerance
        })
    })
}

/// Kurvene er hele `y = f(x)` for hver `f`, og hele `x = a` for hver `a`, i hvert utsnitt.
#[track_caller]
fn assert_draws(text: &str, graphs: &[fn(f64) -> f64], vertical: &[f64]) {
    let mut c = Construction::new();
    let k = one(&mut c, text);
    for v in views() {
        let lines = c.curves(k, &v);
        let cell = (v.xmax - v.xmin) / 100.0;
        for i in 1..60 {
            let t = f64::from(i) / 60.0;
            let (x, y) = (v.xmin + t * (v.xmax - v.xmin), v.ymin + t * (v.ymax - v.ymin));
            for f in graphs {
                if f(x) > v.ymin && f(x) < v.ymax {
                    assert!(covers(&lines, (x, f(x)), cell), "{text}: mangler x = {x} i {v:?}");
                }
            }
            for &a in vertical {
                if a > v.xmin && a < v.xmax {
                    assert!(covers(&lines, (a, y), cell), "{text}: mangler ({a}, {y}) i {v:?}");
                }
            }
        }
        for p in lines.iter().flatten() {
            let near = graphs.iter().any(|f| {
                (0..=20).any(|i| {
                    let x = p.0 + cell * (f64::from(i) / 10.0 - 1.0);
                    (f(x) - p.1).abs() <= 2.0 * cell
                })
            }) || vertical.iter().any(|a| (a - p.0).abs() <= cell);
            assert!(near, "{text}: {p:?} er ikke på kurven i {v:?}");
        }
    }
    assert!(!c.leaves_solutions_undrawn(k), "{text}: merknad på en kurve som tegnes");
}

#[test]
fn a_repeated_factor_is_drawn_in_every_view() {
    assert_draws("(y - x^2)^2 = 0", &[|x| x * x], &[]);
    assert_draws("abs(y - x) = 0", &[|x| x], &[]);
    assert_draws("(x^2 - y)*(x - 2)^2 = 0", &[|x| x * x], &[2.0]);
    assert_draws("x^3 = x^2*y", &[|x| x], &[0.0]);
    assert_draws("x^2*y = x^2", &[|_| 1.0], &[0.0]);
    assert_draws("x^4 - 2x^2*y + y^2 = 0", &[|x| x * x], &[]);
}

#[test]
fn a_squared_circle_is_drawn_as_the_circle() {
    let mut c = Construction::new();
    let k = one(&mut c, "(x^2 + y^2 - 4)^2 = 0");
    for v in views() {
        let lines = c.curves(k, &v);
        let cell = (v.xmax - v.xmin) / 100.0;
        for i in 0..60 {
            let t = f64::from(i) / 60.0 * std::f64::consts::TAU;
            let p = (2.0 * t.cos(), 2.0 * t.sin());
            if p.0 > v.xmin && p.0 < v.xmax && p.1 > v.ymin && p.1 < v.ymax {
                assert!(covers(&lines, p, cell), "{p:?} i {v:?}");
            }
        }
        assert!(lines.iter().flatten().all(|p| (p.0.hypot(p.1) - 2.0).abs() < cell));
    }
}

#[test]
fn the_rest_of_the_equation_limits_each_factor() {
    let mut c = Construction::new();
    // `sqrt(x)` har ingen verdi for x < 0, så linjen y = 1 begynner i x = 0.
    let k = one(&mut c, "k: sqrt(x)*(y - 1)^2 = 0");
    let l = one(&mut c, "l: ln(x)*(y - 1)^2 = 0");
    let m = one(&mut c, "m: (y - 1)^2/x = 0");
    for v in views() {
        let lines = c.curves(k, &v);
        assert!(lines.iter().flatten().all(|p| p.0 >= -1e-6), "{v:?}");
        assert!(covers(&lines, (1.5, 1.0), 0.02), "{v:?}");
        let lines = c.curves(l, &v);
        assert!(lines.iter().flatten().all(|p| p.0 > 0.0), "{v:?}");
        assert!(covers(&lines, (1.5, 1.0), 0.02) && covers(&lines, (1.0, 1.5), 0.02), "{v:?}");
        // Bare x = 0 mangler: nevneren er ingen del av kurven.
        let lines = c.curves(m, &v);
        assert!(lines.iter().flatten().all(|p| (p.1 - 1.0).abs() < 1e-6), "{v:?}");
        assert!(covers(&lines, (1.5, 1.0), 0.02), "{v:?}");
    }
    // Ingen treff eller punkt der likningen ikke gjelder.
    let (left, right) = (c.hit_test(-3.0, 1.0, 0.1), c.hit_test(3.0, 1.0, 0.1));
    assert!(!left.contains(&k) && !left.contains(&l) && left.contains(&m), "{left:?}");
    assert!([k, l, m].iter().all(|o| right.contains(o)), "{right:?}");
}

#[test]
fn points_and_the_mouse_find_the_curve() {
    let mut c = Construction::new();
    let k = one(&mut c, "k: (y - x^2)^2 = 0");
    assert!(c.hit_test(1.5, 2.26, 0.05).contains(&k));
    assert!(!c.hit_test(1.5, 3.0, 0.05).contains(&k));
    let p = one(&mut c, "P = PunktPå(k, 2)");
    assert_point(&c, p, 2.0, 4.0);
    c.drag_point(p, 1.0, 1.3).unwrap();
    let at = point(&c, p);
    assert!((at.y - at.x * at.x).abs() < 1e-9 && at.distance(pt(1.0, 1.3)) < 0.4, "{at:?}");

    // Lagret og åpnet er det samme kurve og punkt.
    let copy = Construction::import(&c.export().unwrap(), Vec::new()).unwrap();
    let v = view(0.0, 0.0, 10.0);
    assert_eq!(copy.curves(copy.find("k").unwrap(), &v), c.curves(k, &v));
    assert_point(&copy, copy.find("P").unwrap(), at.x, at.y);
}

#[test]
fn a_slider_moves_the_curve_and_turns_the_warning_on_and_off() {
    let mut c = Construction::new();
    let a = one(&mut c, "a = 1");
    let k = one(&mut c, "k: (y - a*x)^2 = 0");
    let m = one(&mut c, "m: cos(x - y) = a");
    let v = view(0.0, 0.0, 10.0);
    assert!(covers(&c.curves(k, &v), (2.0, 2.0), 0.02));
    assert!(c.leaves_solutions_undrawn(m));
    c.set_number(a, 0.5).unwrap();
    let lines = c.curves(k, &v);
    assert!(covers(&lines, (2.0, 1.0), 0.02) && !covers(&lines, (2.0, 2.0), 0.02));
    assert!(!c.leaves_solutions_undrawn(m));
}

/// `PunktPå` velger blant punktene der hele likningen gjelder: nevneren tar bort `(0, −1)`.
#[test]
fn a_point_skips_the_roots_the_rest_of_the_equation_excludes() {
    let mut c = Construction::new();
    one(&mut c, "m: ((y - 1)^2 + x^2 - 4)^2*(y - 6)/(y + 1) = 0");
    let p = one(&mut c, "P = PunktPå(m, 0)");
    assert_point(&c, p, 0.0, 3.0);
}

#[test]
fn a_slider_at_zero_in_the_denominator_leaves_no_curve() {
    let mut c = Construction::new();
    let a = one(&mut c, "a = 1");
    let k = one(&mut c, "k: (y - x^2)^2/a = 0");
    let v = view(0.0, 0.0, 10.0);
    assert!(covers(&c.curves(k, &v), (2.0, 4.0), 0.1));
    c.set_number(a, 0.0).unwrap();
    assert!(c.curves(k, &v).is_empty() && !c.hit_test(2.0, 4.0, 0.1).contains(&k));
}

#[test]
fn a_function_in_the_equation_is_followed() {
    let mut c = Construction::new();
    one(&mut c, "f(x) = x^2");
    one(&mut c, "g(x) = x^2, 0 <= x <= 1");
    let k = one(&mut c, "k: (y - f(x))^2 = 0");
    let l = one(&mut c, "l: (y - g(x))^2 = 0");
    let v = view(0.0, 0.0, 10.0);
    assert!(covers(&c.curves(k, &v), (2.0, 4.0), 0.1));
    let lines = c.curves(l, &v);
    assert!(covers(&lines, (0.5, 0.25), 0.1), "{lines:?}");
    assert!(lines.iter().flatten().all(|p| p.0 > -0.1 && p.0 < 1.1), "{lines:?}");
}

#[test]
fn only_a_border_outside_the_inequality_is_open() {
    let mut c = Construction::new();
    let v = view(0.0, 0.0, 10.0);
    let (line, parabola) = ((-2.0, -3.0), (2.0, 1.0));
    for (text, line_open, parabola_open) in [
        ("y <= 2x + 1 and y > x^2 - 3", false, true),
        ("y < 2x + 1 and y >= x^2 - 3", true, false),
        ("y > 2x + 1 or y <= x^2 - 3", true, false),
        ("not (y <= 2x + 1 and y > x^2 - 3)", true, false),
        // Den samme randen to ganger: `og` krever begge, `eller` nøyer seg med én.
        ("(y <= 2x + 1 and 2x + 1 != y) or y >= x^2 - 3", true, false),
        ("(y <= 2x + 1 or y < 2x + 1) and y < x^2 - 3", false, true),
    ] {
        let k = one(&mut c, text);
        let lines = c.outlines(k, &v);
        for (point, open) in [(line, line_open), (parabola, parabola_open)] {
            let through: Vec<_> = lines
                .iter()
                .filter(|l| covers(std::slice::from_ref(&l.points), point, 0.05))
                .collect();
            assert!(!through.is_empty() && through.iter().all(|l| l.open == open), "{text}");
        }
    }
}

#[test]
fn an_inequality_gets_the_borders_that_separate_something() {
    let mut c = Construction::new();
    let v = view(0.137, 0.291, 10.0);
    for (text, drawn) in [
        ("(x - y)^2 >= 0", false),
        ("(x - y)^2 > 0", true),
        ("(x - y)^2 <= 0", true),
        ("(x - y)^2 < 0", false),
    ] {
        let k = one(&mut c, text);
        assert_eq!(covers(&c.curves(k, &v), (2.0, 2.0), 0.02), drawn, "{text}");
    }
    // Et enkeltpunkt følger samme regel.
    for (text, drawn) in [
        ("(x^2 + y^2)^2 < 0", false),
        ("(x^2 + y^2)^2 >= 0", false),
        ("(x^2 + y^2)^2 > 0", true),
        ("(x^2 + y^2)^2 <= 0", true),
    ] {
        let k = one(&mut c, text);
        assert_eq!(!c.curves(k, &v).is_empty(), drawn, "{text}");
    }
}

#[test]
fn only_equations_with_undrawn_solutions_are_flagged() {
    for (text, flagged) in [
        ("cos(x - y) = 1", true),
        ("sin(x*y) = 1", true),
        ("x^4 + y^4 = 0", true),
        ("abs(y) = y", true),
        // En annen faktor skifter fortegn.
        ("(cos(x - y) - 1)*(x + y) = 0", true),
        // Begge faktorene skifter fortegn på samme linje, så produktet gjør det ikke.
        ("ln(x + y)*(x + y - 1) = 0", true),
        ("(x^2 + y^2)*(x - 1) = 0", true),
        // Ingen løsninger.
        ("x^4 + y^4 = -1", false),
        ("sin(x*y) = 2", false),
        ("e^(x + y) = 0", false),
        ("x^2 + y^2 = -1", false),
        // Vanlige kurver, også utenfor utsnittet.
        ("x^3 + y^3 = 3x*y", false),
        ("sin(x*y) = 0.5", false),
        ("x^4 + y^4 = 1000000", false),
        ("(x - 1000)^4 + (y - 1000)^4 = 1", false),
        ("(x^2 + y^2)^2 = 0", false),
        ("y = x^2", false),
        ("(y - x^2)*(x - 1) = 0", false),
        ("(x^2 + y^2 + 1)*(x - 1) = 0", false),
    ] {
        let mut c = Construction::new();
        let k = one(&mut c, text);
        assert_eq!(c.leaves_solutions_undrawn(k), flagged, "{text}");
    }
}

#[test]
fn a_repeated_factor_is_drawn_in_space() {
    let quality = Quality { implicit_cells: 24, ..Quality::default() };
    type Distance = fn([f32; 3]) -> f32;
    let distances: [(&str, Distance); 3] = [
        ("(x + y + z)^2 = 0", |p| p[0] + p[1] + p[2]),
        ("abs(x + y + z - 1) = 0", |p| p[0] + p[1] + p[2] - 1.0),
        ("(x^2 + y^2 + z^2 - 9)^2 = 0", |p| p[0].hypot(p[1]).hypot(p[2]) - 3.0),
    ];
    for (text, off) in distances {
        let mut c = Construction::new_space();
        let k = one(&mut c, text);
        assert!(!c.leaves_solutions_undrawn(k), "{text}");
        for half in [5.0, 6.3] {
            let positions: Vec<[f32; 3]> = c
                .space_items(&ViewBox::cube(half), &quality, 400.0)
                .into_iter()
                .filter_map(|i| match i {
                    Item3::Mesh { mesh, object: Some(o), .. } if o == k.0 => Some(mesh.positions),
                    _ => None,
                })
                .flatten()
                .collect();
            assert!(!positions.is_empty(), "{text}: ingen flate i {half}");
            assert!(positions.iter().all(|p| off(*p).abs() < 0.1), "{text}");
        }
    }
    let mut c = Construction::new_space();
    let k = one(&mut c, "cos(x - y + z) = 1");
    assert!(c.leaves_solutions_undrawn(k));
}
