//! Delt forskrift i grafen: hver bit tegnes bare på sitt intervall med ringer i endene, og punktsøket
//! gjelder per bit innenfor bitens betingelse.

use setika_geo::{Construction, GraphEnd, ObjectId, Viewport};

const ABS_LIKE: &str = "f(x) := x^2 - 1, x < -1; 1 - x^2, -1 <= x < 1; x^2 - 1, x >= 1";

fn view() -> Viewport {
    Viewport { xmin: -4.0, xmax: 4.0, ymin: -4.0, ymax: 4.0, px_width: 800.0, px_height: 800.0 }
}

fn add(c: &mut Construction, text: &str) -> ObjectId {
    let expr = c.parse(text).unwrap_or_else(|e| panic!("{text}: {e}"));
    c.input(expr).unwrap_or_else(|e| panic!("{text}: {e}"))[0]
}

fn end(x: f64, y: f64, closed: bool) -> GraphEnd {
    GraphEnd { x, y, closed }
}

fn same(found: &[GraphEnd], want: &[GraphEnd]) {
    assert_eq!(found.len(), want.len(), "{found:?} != {want:?}");
    for w in want {
        let hit = found
            .iter()
            .any(|f| (f.x - w.x).abs() < 1e-9 && (f.y - w.y).abs() < 1e-9 && f.closed == w.closed);
        assert!(hit, "{w:?} mangler i {found:?}");
    }
}

#[test]
fn each_piece_is_drawn_only_on_its_interval() {
    let mut c = Construction::new();
    let f = add(&mut c, "f(x) := x, x < -1; 3, 0 < x <= 2");
    let lines = c.curves(f, &view());
    assert_eq!(lines.len(), 2, "to biter gir to linjer");
    let range = |l: &Vec<(f64, f64)>| {
        (
            l.iter().map(|p| p.0).fold(f64::INFINITY, f64::min),
            l.iter().map(|p| p.0).fold(-1e9, f64::max),
        )
    };
    let (a, b) = (range(&lines[0]), range(&lines[1]));
    assert!(a.0 <= -3.9 && a.1 <= -1.0 + 1e-9, "{a:?}");
    assert!(b.0 >= 0.0 && b.1 <= 2.0 + 1e-9 && b.1 > 1.9, "{b:?}");
    // Hullet mellom -1 og 0 tegnes ikke.
    assert!(lines.iter().flatten().all(|p| !(p.0 > -1.0 + 1e-9 && p.0 < -1e-9)));
}

#[expect(clippy::float_cmp, reason = "en konstant bit har nøyaktig samme y overalt")]
#[test]
fn a_jump_has_no_vertical_stroke() {
    let mut c = Construction::new();
    let f = add(&mut c, "f(x) := 0, x < 1; 3, x >= 1");
    let lines = c.curves(f, &view());
    assert_eq!(lines.len(), 2);
    // Alle punkter i en linje har samme høyde: ingen strek mellom nivåene.
    for line in &lines {
        assert!(line.iter().all(|p| p.1 == line[0].1), "{line:?}");
    }
}

#[test]
fn closed_ends_are_filled_and_open_ends_are_open() {
    let mut c = Construction::new();
    let f = add(&mut c, "f(x) := 0, x < 1; 3, x >= 1");
    same(&c.graph_ends(f, &view()), &[end(1.0, 0.0, false), end(1.0, 3.0, true)]);
}

#[test]
fn a_piece_that_is_one_point_is_a_filled_ring_over_the_hole() {
    let mut c = Construction::new();
    let f = add(&mut c, "f(x) := x + 1, x ≠ 2; -1, x = 2");
    same(&c.graph_ends(f, &view()), &[end(2.0, 3.0, false), end(2.0, -1.0, true)]);
    assert_eq!(c.eval_function(f, &[2.0]), Some(-1.0));
    // Fyller punktet hullet, er grafen sammenhengende.
    let g = add(&mut c, "g(x) := x + 1, x ≠ 2; 3, x = 2");
    assert!(c.graph_ends(g, &view()).is_empty());
}

/// `g(x) := f(x) - 3` og en forskrift med `Hvis` har de samme bitene i grafen som når de skrives ut.
#[test]
fn a_graph_built_on_a_piecewise_function_has_its_pieces() {
    let mut c = Construction::new();
    add(&mut c, "f(x) := 0, x < 1; 3, x >= 1");
    let g = add(&mut c, "g(x) := f(x) - 2");
    same(&c.graph_ends(g, &view()), &[end(1.0, -2.0, false), end(1.0, 1.0, true)]);
    assert_eq!(c.curves(g, &view()).len(), 2);
    let h = add(&mut c, "h(x) := Hvis(2x < 2, 0, 3)");
    same(&c.graph_ends(h, &view()), &[end(1.0, 0.0, false), end(1.0, 3.0, true)]);
}

#[test]
fn a_continuous_transition_gets_no_marker() {
    let mut c = Construction::new();
    let f = add(&mut c, ABS_LIKE);
    // Overgangene i -1 og 1 er sammenhengende: verken ring eller prikk (brukerens valg).
    assert!(c.graph_ends(f, &view()).is_empty());
    // Et sprang beholder begge markeringene.
    let g = add(&mut c, "g(x) := 0, x < 1; 3, x >= 1");
    same(&c.graph_ends(g, &view()), &[end(1.0, 0.0, false), end(1.0, 3.0, true)]);
}

#[test]
fn one_piece_with_a_condition_gets_the_same_rings() {
    let mut c = Construction::new();
    let f = add(&mut c, "f(x) := x^2, 0 <= x < 3");
    same(&c.graph_ends(f, &view()), &[end(0.0, 0.0, true), end(3.0, 9.0, false)]);
    let g = add(&mut c, "g(x) := x^2");
    assert!(c.graph_ends(g, &view()).is_empty());
}

#[test]
fn ends_outside_the_view_are_left_out() {
    let mut c = Construction::new();
    let f = add(&mut c, "f(x) := 1, x < 10; 2, x >= 10");
    assert!(c.graph_ends(f, &view()).is_empty());
}

#[test]
fn the_value_of_f_at_a_picks_the_piece() {
    let mut c = Construction::new();
    let f = add(&mut c, ABS_LIKE);
    assert_eq!(c.eval_function(f, &[-2.0]), Some(3.0));
    assert_eq!(c.eval_function(f, &[0.0]), Some(1.0));
    assert_eq!(c.eval_function(f, &[-1.0]), Some(0.0));
    assert_eq!(c.eval_function(f, &[2.0]), Some(3.0));
}

#[test]
fn zeros_and_turning_points_are_found_per_piece() {
    let mut c = Construction::new();
    let f = add(&mut c, ABS_LIKE);
    let features = c.graph_features(f, None).expect("en graf");
    assert_eq!(features.zeros.len(), 2, "{:?}", features.zeros);
    assert!((features.zeros[0] + 1.0).abs() < 1e-9 && (features.zeros[1] - 1.0).abs() < 1e-9);
    // Toppen i 0 og knekkene i -1 og 1 er bunnpunkter.
    let turning: Vec<(f64, f64, bool)> =
        features.turning.iter().map(|t| (t.at.x, t.at.y, t.maximum)).collect();
    assert_eq!(turning.len(), 3, "{turning:?}");
    let has = |x: f64, y: f64, max: bool| {
        turning.iter().any(|t| (t.0 - x).abs() < 1e-9 && (t.1 - y).abs() < 1e-9 && t.2 == max)
    };
    assert!(has(-1.0, 0.0, false) && has(0.0, 1.0, true) && has(1.0, 0.0, false), "{turning:?}");
    assert!(features.zeros_complete && features.turning_complete);
}

#[test]
fn a_knot_the_function_rises_through_is_no_extremum() {
    let mut c = Construction::new();
    let f = add(&mut c, "f(x) := x, x < 1; 2x - 1, x >= 1");
    let features = c.graph_features(f, None).expect("en graf");
    assert!(features.zeros.len() == 1 && features.zeros[0].abs() < 1e-9, "{:?}", features.zeros);
    assert!(features.turning.is_empty(), "{:?}", features.turning);
}

#[test]
fn a_hole_in_the_domain_gives_no_points() {
    let mut c = Construction::new();
    let f = add(&mut c, "f(x) := x, x < -1; x, x > 1");
    let features = c.graph_features(f, None).expect("en graf");
    assert!(features.zeros.is_empty(), "{:?}", features.zeros);
}

#[test]
fn intersections_are_found_per_piece_within_the_condition() {
    let mut c = Construction::new();
    let _f = add(&mut c, ABS_LIKE);
    add(&mut c, "g(x) := 0.5");
    let expr = c.parse("Skjæring(f, g)").unwrap();
    let found = c.input(expr).unwrap().len();
    // 1 - x^2 = 0.5 gir to punkter i midtbiten; x^2 - 1 = 0.5 gir to i ytterbitene.
    assert_eq!(found, 4);
}

/// D345: et hull (åpen ring) der uttrykket ikke er definert, men grensen finnes; ingen ring i en
/// pol, og hullet følger en glider.
#[test]
fn a_hole_is_an_open_ring_and_a_pole_is_not() {
    let mut c = Construction::new();
    let f = add(&mut c, "f(x) := (x+1)/(x^2-1)");
    same(&c.graph_ends(f, &view()), &[end(-1.0, -0.5, false)]);
    let g = add(&mut c, "g(x) := 1/(x-1)");
    assert!(c.graph_ends(g, &view()).is_empty());
    let h = add(&mut c, "h(x) := (x - 1)/(x - 1), x >= 0");
    same(&c.graph_ends(h, &view()), &[end(0.0, 1.0, true), end(1.0, 1.0, false)]);
    let k = add(&mut c, "k(x) := sin(x)/x");
    same(&c.graph_ends(k, &view()), &[end(0.0, 1.0, false)]);
    let p = add(&mut c, "p(x) := (x - pi)/(x - pi)");
    same(&c.graph_ends(p, &view()), &[end(std::f64::consts::PI, 1.0, false)]);
}

#[test]
fn a_hole_follows_a_slider() {
    let mut c = Construction::new();
    add(&mut c, "a = 2");
    let f = add(&mut c, "f(x) := (x - a)*x/(x - a)");
    same(&c.graph_ends(f, &view()), &[end(2.0, 2.0, false)]);
    add(&mut c, "a = 1.5");
    same(&c.graph_ends(f, &view()), &[end(1.5, 1.5, false)]);
}

/// E119 (1): et felles åpent endepunkt der ingen av bitene har verdi, men grensen finnes, er en
/// åpen ring; det samme er en lukket ende uten verdi. Fyller en annen bit punktet med grensen,
/// er overgangen sammenhengende.
#[test]
fn an_end_without_a_value_is_an_open_ring_at_the_limit() {
    let mut c = Construction::new();
    let f = add(&mut c, "f(x) := x/x, x < 0; x/x, x > 0");
    same(&c.graph_ends(f, &view()), &[end(0.0, 1.0, false)]);
    let g = add(&mut c, "g(x) := x/x, x <= 0; 2, x > 0");
    same(&c.graph_ends(g, &view()), &[end(0.0, 1.0, false), end(0.0, 2.0, false)]);
    let h = add(&mut c, "h(x) := x/x, x < 0; 1, x >= 0");
    assert!(c.graph_ends(h, &view()).is_empty(), "{:?}", c.graph_ends(h, &view()));
    // Et hull like ved enden er ikke enden: her er enden en pol, og hullet i 0 ligger utenfor.
    let p = add(&mut c, "p(x) := x/x + 1/(10000000000x - 1), x > 0.0000000001");
    assert!(c.graph_ends(p, &view()).is_empty(), "{:?}", c.graph_ends(p, &view()));
    // Også når polen ligger innenfor nærhetsgrensen (2^-41 fra hullet): grafen nærmer seg ikke
    // hullets verdi ved enden.
    let s = add(&mut c, "s(x) := (x-1)/(x-1) + 1/(2199023255552*(x-1)-1), x > 1+1/2199023255552");
    assert!(c.graph_ends(s, &view()).is_empty(), "{:?}", c.graph_ends(s, &view()));
    // Enden og hullet regnet hver sin vei er samme punkt.
    let q = add(&mut c, "q(x) := (3x - 1)/(3x - 1), x < 1/3");
    same(&c.graph_ends(q, &view()), &[end(1.0 / 3.0, 1.0, false)]);
    let r = add(&mut c, "r(x) := (x^2 - 2)/(x - sqrt(2)), x > sqrt(2)");
    same(&c.graph_ends(r, &view()), &[end(2f64.sqrt(), 2.0 * 2f64.sqrt(), false)]);
}

/// Hullene huskes på tråden. Regnes de i en jobb som avbrytes, gir motoren opp underveis, og det
/// den da fant, huskes ikke.
#[test]
fn holes_found_in_a_cancelled_job_are_not_remembered() {
    let mut c = Construction::new();
    let f = add(&mut c, "f(x) = (x^2 - 1)/(x - 1)");
    let request = 7_000_002;
    let cut = setika_cas::cancellable(request, || {
        setika_cas::cancel_calculation(request);
        c.graph_ends(f, &view())
    });
    assert!(cut.is_none());
    same(&c.graph_ends(f, &view()), &[end(1.0, 2.0, false)]);
}

/// #205: skjøten langt fra origo avgjøres eksakt. Bunnpunktet ligger 0.25 til venstre for skjøten,
/// og funksjonen stiger gjennom den.
#[test]
fn a_seam_far_from_the_origin_is_no_false_extremum() {
    for (text, x, maximum) in [
        (
            "f(x) := (x-99999.75)^2, x < 100000; (x-100000)^2+0.5(x-100000)+0.0625, x >= 100000",
            99999.75,
            false,
        ),
        (
            "f(x) := -(x+99999.75)^2, x < -100000; -(x+100000)^2+0.5(x+100000)-0.0625, x >= -100000",
            -99999.75,
            true,
        ),
        // Så flat at flyttallene ikke skiller den fra 1 tett ved skjøten.
        ("f(x) := 1+x^10, x < 0; 1+x^12, x >= 0", 0.0, false),
        ("f(x) := x-100000, x < 100000; 100000-x, x >= 100000", 100_000.0, true),
    ] {
        let mut c = Construction::new();
        let f = add(&mut c, text);
        let turning = c.graph_features(f, None).expect("en graf").turning;
        assert_eq!(turning.len(), 1, "{text}: {turning:?}");
        assert!((turning[0].at.x - x).abs() < 1e-6, "{text}: {turning:?}");
        assert_eq!(turning[0].maximum, maximum, "{text}");
    }
}
