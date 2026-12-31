//! Nullpunkter, ekstremalpunkter og skjæringer uten valgt intervall: polynomer og det den
//! symbolske motoren kan løse, gir alle løsningene; ellers søkes det numerisk i et avgrenset
//! område, og det sies fra.

mod common;

use setika_expr::to_text;
use setika_geo::{Construction, ObjectId, SliderSpec, Suggestion, WHOLE_LINE};

fn add(c: &mut Construction, text: &str) -> Vec<ObjectId> {
    let expr = c.parse(text).unwrap_or_else(|e| panic!("{text}: {e}"));
    c.input(expr).unwrap_or_else(|e| panic!("{text}: {e}"))
}

fn xs(c: &Construction, ids: &[ObjectId]) -> Vec<f64> {
    ids.iter().map(|id| common::point(c, *id).x).collect()
}

#[track_caller]
fn assert_all(found: &[f64], expected: &[f64]) {
    assert_eq!(found.len(), expected.len(), "{found:?} != {expected:?}");
    for (f, e) in found.iter().zip(expected) {
        assert!((f - e).abs() < 1e-7 * e.abs().max(1.0), "{found:?} != {expected:?}");
    }
}

fn function(body: &str) -> (Construction, ObjectId) {
    let mut c = Construction::new();
    let f = add(&mut c, &format!("f(x) = {body}"))[0];
    (c, f)
}

fn roots_of(body: &str) -> Vec<f64> {
    let (mut c, _) = function(body);
    let made = add(&mut c, "Nullpunkt(f)");
    xs(&c, &made)
}

#[test]
fn polynomials_give_every_root() {
    assert_all(&roots_of("(x - 20)(x - 30)"), &[20.0, 30.0]);
    assert_all(&roots_of("x^2 - 100000000"), &[-10000.0, 10000.0]);
    assert_all(&roots_of("(x - 1000)^3"), &[1000.0]);
    assert_all(&roots_of("(x - 0.3)^2 * (x + 50)"), &[-50.0, 0.3]);
    // Femtegrad og høyere, også uten faktorer.
    assert_all(
        &roots_of("x^5 - 55x^4 + 1023x^3 - 7645x^2 + 21076x - 14400"),
        &[1.0, 4.0, 9.0, 16.0, 25.0],
    );
}

#[test]
fn a_near_miss_is_not_a_root() {
    let (mut c, _) = function("(x - 10000)^2 + 0.01");
    assert!(c.parse("Nullpunkt(f)").is_ok_and(|e| c.input(e).is_err()));
}

#[test]
fn what_the_engine_solves_gives_every_root() {
    assert_all(&roots_of("ln(x) - 5"), &[5f64.exp()]);
    assert_all(&roots_of("e^x - 100"), &[100f64.ln()]);
    assert_all(&roots_of("sqrt(x) - 6"), &[36.0]);
}

#[test]
fn a_numeric_search_is_limited_to_the_view_and_says_so() {
    // En generell løsning er eksakt; utsnittet velger bare hvilke punkter som vises.
    let (mut c, _) = function("sin(x)");
    c.set_search_view(Some((-20.0, 20.0)));
    let made = add(&mut c, "Nullpunkt(f)");
    assert_eq!(made.len(), 13);
    assert!(made.iter().all(|id| c.search_limit(*id).is_none()));
    // Uten domene og uten eksakt svar er det utsnittet som avgrenser søket.
    let (mut c, _) = function("sin(x) + x/1000");
    c.set_search_view(Some((-20.0, 20.0)));
    let made = add(&mut c, "Nullpunkt(f)");
    assert_eq!(made.len(), 13);
    assert!(made.iter().all(|id| c.search_limit(*id) == Some((-20.0, 20.0))));
    let (mut c, _) = function("(x - 20)(x - 30)");
    c.set_search_view(Some((-20.0, 20.0)));
    let made = add(&mut c, "Nullpunkt(f)");
    assert!(made.iter().all(|id| c.search_limit(*id).is_none()));
    // Kan motoren vise at det ikke finnes nullpunkter, er det ikke noe avgrenset søk.
    let (mut c, _) = function("sin(x) + 2");
    c.set_search_view(Some((-20.0, 20.0)));
    let ask = c.parse("Nullpunkt(f)").unwrap();
    assert!(!c.input(ask).unwrap_err().to_string().contains("-20"));
    // Uten treff ellers står avgrensningen i feilmeldingen.
    let (mut c, _) = function("floor(x) + 0.5");
    c.set_search_view(Some((-20.0, 20.0)));
    let ask = c.parse("Nullpunkt(f)").unwrap();
    let message = c.input(ask).unwrap_err().to_string();
    assert!(message.contains("utsnitt"), "{message}");
}

#[test]
fn the_domain_on_the_function_limits_the_search() {
    let (mut c, _) = function("sin(x)");
    add(&mut c, "g(x) := sin(x), 100 <= x <= 110");
    let made = add(&mut c, "Nullpunkt(g)");
    assert_eq!(made.len(), 4);
    assert!(xs(&c, &made).iter().all(|x| (100.0..=110.0).contains(x)));
    let made = add(&mut c, "Ekstremalpunkt(g)");
    assert!(!made.is_empty());
    assert!(xs(&c, &made).iter().all(|x| (100.0..=110.0).contains(x)));
}

#[test]
fn the_removed_interval_form_gives_the_domain_hint() {
    let (mut c, _) = function("sin(x)");
    for text in ["Nullpunkt(f, 100, 110)", "Ekstremalpunkt(f, 100, 110)", "Toppunkt(f; 0, 5)"] {
        let ask = c.parse(text).unwrap();
        let message = c.input(ask).unwrap_err().to_string();
        assert!(message.contains("f(x) :="), "{text}: {message}");
    }
}

#[test]
fn the_suggestion_and_the_command_agree() {
    for body in ["(x - 20)(x - 30)", "x^3 - 1200x", "sin(x)", "ln(x) - 5"] {
        for (suggestion, command) in
            [(Suggestion::Roots, "Nullpunkt(f)"), (Suggestion::Extrema, "Ekstremalpunkt(f)")]
        {
            let (mut typed, _) = function(body);
            let ask = typed.parse(command).unwrap();
            let by_command = typed.input(ask).unwrap_or_default();
            let (mut clicked, f) = function(body);
            let (from, to) = WHOLE_LINE;
            let by_button = clicked.apply_suggestion(f, suggestion, from, to).unwrap();
            let definitions = |c: &Construction, ids: &[ObjectId]| -> Vec<String> {
                ids.iter().map(|id| to_text(&c.definition_expr(*id).unwrap())).collect()
            };
            assert_eq!(
                definitions(&typed, &by_command),
                definitions(&clicked, &by_button),
                "{body} {command}"
            );
        }
    }
}

#[test]
fn extrema_and_intersections_are_found_far_out() {
    let (mut c, _) = function("(x - 100)^2");
    let made = add(&mut c, "Ekstremalpunkt(f)");
    assert_all(&xs(&c, &made), &[100.0]);
    add(&mut c, "g(x) = 10000");
    let made = add(&mut c, "Skjæring(f, g)");
    assert_all(&xs(&c, &made), &[0.0, 200.0]);
}

/// Motoren merker punktene med type, og et terrassepunkt er ikke et topp- eller bunnpunkt.
/// `x^3 e^x` har et terrassepunkt i 0 og et bunnpunkt i -3, og er ikke et polynom.
#[test]
fn a_stationary_inflection_is_not_an_extremum_on_the_graph() {
    let (mut c, _) = function("x^3 e^x");
    let made = add(&mut c, "Ekstremalpunkt(f)");
    assert_all(&xs(&c, &made), &[-3.0]);
}

#[test]
fn points_follow_the_graph_beyond_the_old_interval_and_survive_saving() {
    let mut c = Construction::new();
    let a = add(&mut c, "a = 2")[0];
    add(&mut c, "f(x) = (x - a)(x - 30)");
    let made = add(&mut c, "Nullpunkt(f)");
    assert_all(&xs(&c, &made), &[2.0, 30.0]);
    let range = SliderSpec { min: -100.0, max: 100.0, ..SliderSpec::default() };
    c.set_slider_range(a, range).unwrap();
    c.set_number(a, -45.0).unwrap();
    assert_all(&xs(&c, &made), &[-45.0, 30.0]);
    assert_eq!(to_text(&c.definition_expr(made[1]).unwrap()), "B = Nullpunkt(f, 2)");
    let loaded = Construction::import(&c.export().unwrap(), Vec::new()).unwrap();
    let again: Vec<ObjectId> = ["A", "B"].iter().map(|n| loaded.find(n).unwrap()).collect();
    assert_all(&xs(&loaded, &again), &[-45.0, 30.0]);
}

#[test]
fn a_numbered_solution_counts_all_roots() {
    let (mut c, _) = function("(x - 20)(x - 30)");
    let made = add(&mut c, "P = Nullpunkt(f, 2)");
    assert_all(&xs(&c, &made), &[30.0]);
    // Redigering med samme tekst gir det samme.
    let ask = c.parse("P = Nullpunkt(f, 1)").unwrap();
    c.edit_input(made[0], ask).unwrap();
    assert_all(&xs(&c, &made), &[20.0]);
    // Nøstet i en annen kommando, og gjennom lagring.
    add(&mut c, "g = Linje(Nullpunkt(f, 2), (0, 1))");
    let loaded = Construction::import(&c.export().unwrap(), Vec::new()).unwrap();
    assert!(loaded.value(loaded.find("g").unwrap()).unwrap().is_defined());
}

/// Punktene `Skjæring(f, k)` gir, sortert etter x, som (x, y).
fn crossing_points(setup: &[&str]) -> Vec<(f64, f64)> {
    crossing_points_in(None, setup)
}

fn crossing_points_in(view: Option<(f64, f64)>, setup: &[&str]) -> Vec<(f64, f64)> {
    let mut c = Construction::new();
    c.set_search_view(view);
    for text in setup {
        add(&mut c, text);
    }
    let made = add(&mut c, "Skjæring(f, k)");
    let mut found: Vec<(f64, f64)> = made
        .iter()
        .filter(|id| c.value(**id).is_some_and(setika_geo::GeoValue::is_defined))
        .map(|id| {
            let p = common::point(&c, *id);
            (p.x, p.y)
        })
        .collect();
    found.sort_by(|a, b| a.0.total_cmp(&b.0));
    found
}

#[track_caller]
fn assert_points(found: &[(f64, f64)], expected: &[(f64, f64)]) {
    assert_eq!(found.len(), expected.len(), "{found:?} != {expected:?}");
    for (f, e) in found.iter().zip(expected) {
        assert!((f.0 - e.0).abs() < 1e-6 && (f.1 - e.1).abs() < 1e-6, "{found:?} != {expected:?}");
    }
}

/// L3-G-2: en dobbeltrot (berøring uten fortegnsskifte) skal ikke utelates.
#[test]
fn a_parabola_touching_a_circle_or_ellipse_gives_the_touch_point() {
    // x²(x² − 1) = 0: tre punkter.
    let found = crossing_points(&["k = Sirkel((0, 0), 1)", "f(x) = 1 - x^2"]);
    assert_points(&found, &[(-1.0, 0.0), (0.0, 1.0), (1.0, 0.0)]);
    let found = crossing_points(&["k = Sirkel((0, 0), 1)", "f(x) = x^2 - 1"]);
    assert_points(&found, &[(-1.0, 0.0), (0.0, -1.0), (1.0, 0.0)]);
    // Ellipsen: y = 2 − x² berører toppunktet (0, 2), og skjærer ved y = −14/9.
    let found = crossing_points(&["k: x^2/9 + y^2/4 = 1", "f(x) = 2 - x^2"]);
    assert_eq!(found.len(), 3, "{found:?}");
    assert_points(&found[1..2], &[(0.0, 2.0)]);
    // Konstantfunksjonen som tangerer toppen av sirkelen.
    let found = crossing_points(&["k = Sirkel((0, 0), 1)", "f(x) = 1"]);
    assert_points(&found, &[(0.0, 1.0)]);
}

/// L3-G-1/L3-C-2: med desimalradius skal ikke r² regnes i flyttall (0.7·0.7 = 0.48999…), for da
/// blir dobbeltroten to komplekse røtter, og berøringspunktet forsvinner eller forskyves.
#[test]
fn a_decimal_radius_keeps_the_touch_point() {
    for r in [0.7, 1.1, 1.3] {
        // r − x² berører toppen av sirkelen og skjærer den der x² = 2r − 1: x²(x² − (2r − 1)) = 0.
        let found =
            crossing_points(&[&format!("k = Sirkel((0, 0), {r})"), &format!("f(x) = {r} - x^2")]);
        let side = (2.0 * r - 1.0_f64).sqrt();
        let low = r - side * side;
        assert_points(&found, &[(-side, low), (0.0, r), (side, low)]);
    }
    // x² mot sirkelen med sentrum (0, r) og radius r: berører i origo.
    let found = crossing_points(&["k = Sirkel((0, 0.7), 0.7)", "f(x) = x^2"]);
    let side = 0.4_f64.sqrt();
    assert_points(&found, &[(-side, 0.4), (0.0, 0.0), (side, 0.4)]);
    // Radiusen skrevet som uttrykk: to berøringspunkter (±2/√5, 0.8).
    let found = crossing_points(&["k = Sirkel((0, 1.3), sqrt(1.05))", "f(x) = x^2"]);
    let x = 2.0 / 5f64.sqrt();
    assert_points(&found, &[(-x, 0.8), (x, 0.8)]);
    // Den samme sirkelen skrevet som likning (slik CAS-raden lager den): 1.69 − 1.05 i flyttall
    // er 0.6399999999999999.
    let found = crossing_points(&["k: x^2 + (y - 1.3)^2 = 1.05", "f(x) = x^2"]);
    assert_points(&found, &[(-x, 0.8), (x, 0.8)]);
    let found = crossing_points(&["k: x^2 + y^2 = 1.21", "f(x) = 1.1 - x^2"]);
    let side = 1.2_f64.sqrt();
    assert_points(&found, &[(-side, -0.1), (0.0, 1.1), (side, -0.1)]);
    // Sirkelen gitt ved sentrum og et punkt på den.
    let found = crossing_points(&["k = Sirkel((0, 0), (0, 1.1))", "f(x) = 1.1 - x^2"]);
    let side = 1.2_f64.sqrt();
    assert_points(&found, &[(-side, -0.1), (0.0, 1.1), (side, -0.1)]);
}

/// L3-C-4: under draing gjøres bare det numeriske skjæringssøket mot sirkelen; punktene står
/// ventende og regnes eksakt når bevegelsen slippes, så berøringspunktet er tilbake.
#[test]
fn crossings_with_a_circle_are_exact_again_after_a_drag() {
    // Sirkelen og kjeglesnittet skrevet som likning går hver sin vei i søket.
    for circle in ["k = Sirkel((0, 0), 1.1)", "k: x^2 + y^2 = 1.21"] {
        let mut c = Construction::new();
        let a = add(&mut c, "a = 0")[0];
        add(&mut c, circle);
        add(&mut c, "f(x) = 1.1 - x^2 + a");
        let made = add(&mut c, "Skjæring(f, k)");
        let points = |c: &Construction| {
            made.iter()
                .map(|id| c.value(*id).cloned().map(|v| format!("{v:?}")).unwrap_or_default())
                .collect::<Vec<_>>()
        };
        let before = points(&c);
        c.begin_gesture(Some(setika_geo::DeferPolicy::default()));
        c.set_number(a, 0.3).expect("glider");
        assert!(made.iter().any(|id| c.is_pending(*id)), "skjæringen venter ikke under draingen");
        c.set_number(a, 0.0).expect("glider");
        c.end_group();
        assert!(made.iter().all(|id| !c.is_pending(*id)), "{circle}");
        assert_eq!(points(&c), before, "{circle}");
        let side = 1.2_f64.sqrt();
        let mut found: Vec<(f64, f64)> = made
            .iter()
            .map(|id| {
                let p = common::point(&c, *id);
                (p.x, p.y)
            })
            .collect();
        found.sort_by(|a, b| a.0.total_cmp(&b.0));
        assert_points(&found, &[(-side, -0.1), (0.0, 1.1), (side, -0.1)]);
    }
}

#[test]
fn equal_graphs_say_so_instead_of_zoom_out() {
    let mut c = Construction::new();
    add(&mut c, "f(x) = x^2");
    add(&mut c, "g(x) = x^2 + 0");
    let ask = c.parse("Skjæring(f, g)").unwrap();
    let message = c.input(ask).unwrap_err().to_string();
    assert!(message.contains("faller sammen"), "{message}");
    // Samme graf skrevet på to måter gir avrundingsstøy, men faller fortsatt sammen.
    add(&mut c, "s(x) = (x + 1)^2 / 3");
    add(&mut c, "t(x) = x^2 / 3 + 2x / 3 + 1 / 3");
    let ask = c.parse("Skjæring(s, t)").unwrap();
    let message = c.input(ask).unwrap_err().to_string();
    assert!(message.contains("faller sammen"), "{message}");
    // Ulike grafer uten skjæring får fortsatt meldingen om utsnittet.
    add(&mut c, "h(x) = x^2 + 1");
    let ask = c.parse("Skjæring(f, h)").unwrap();
    let message = c.input(ask).unwrap_err().to_string();
    assert!(!message.contains("faller sammen"), "{message}");
    // Stort konstantledd: differansen 1 er liten mot verdiene, men grafene er ulike.
    add(&mut c, "p(x) = x^2 + 10000000000000");
    add(&mut c, "q(x) = x^2 + 10000000000001");
    let ask = c.parse("Skjæring(p, q)").unwrap();
    let message = c.input(ask).unwrap_err().to_string();
    assert!(!message.contains("faller sammen"), "{message}");
}

/// L3-C-3: like eksponentialfunksjoner på ulik form gir ikke skjæringspunkter i avrundingsstøyen,
/// verken med eller uten navn, og heller ikke når en glider gjør grafene like etterpå.
#[test]
fn equal_exponentials_give_no_points_in_the_noise() {
    for (f, g) in [("2^x", "e^(x*ln(2))"), ("1.05^x", "e^(x*ln(1.05))"), ("10^x", "e^(x*ln(10))")] {
        let mut c = Construction::new();
        c.set_search_view(Some((-10.0, 10.0)));
        add(&mut c, &format!("f(x) = {f}"));
        add(&mut c, &format!("g(x) = {g}"));
        for text in ["Skjæring(f, g)", "S = Skjæring(f, g)"] {
            let made = c.parse(text).map(|e| c.input(e));
            let message = match made {
                Ok(Err(e)) => e.to_string(),
                other => panic!("{f} og {g}: {text} ga {other:?}"),
            };
            assert!(message.contains("faller sammen"), "{f} og {g}: {message}");
        }
    }
    // En glider gjør grafene like etter at punktene er laget: ingen punkter i støyen.
    let mut c = Construction::new();
    c.set_search_view(Some((-10.0, 10.0)));
    let a = add(&mut c, "a = 3")[0];
    add(&mut c, "f(x) = a^x");
    add(&mut c, "g(x) = e^(x*ln(2))");
    let made = add(&mut c, "Skjæring(f, g)");
    c.set_number(a, 2.0).unwrap();
    let defined =
        made.iter().filter(|id| c.value(**id).is_some_and(setika_geo::GeoValue::is_defined));
    assert_eq!(defined.count(), 0);
}

/// R2-GEO runde 1, F1: grafer som er nesten like i alle prøvepunktene, men ikke like, møtes der
/// motoren sier; de avvises ikke som like før søket.
#[test]
fn nearly_equal_graphs_still_meet_where_they_meet() {
    for text in ["Skjæring(f, g)", "S = Skjæring(f, g)"] {
        let mut c = Construction::new();
        add(&mut c, "f(x) = x");
        add(&mut c, "g(x) = x + 10^(-15)*x");
        let made = c.parse(text).map(|e| c.input(e));
        let Ok(Ok(made)) = made else { panic!("{text} ga {made:?}") };
        let points: Vec<_> = made.iter().map(|id| common::point(&c, *id)).collect();
        assert_eq!(points.len(), 1, "{text}: {points:?}");
        assert!(points[0].x.abs() < 1e-12 && points[0].y.abs() < 1e-12, "{text}: {points:?}");
    }
}

/// `Skjæring(f, g)` med forskriftene `f` og `g`: punktene, eller feilkoden.
fn intersect(f: &str, g: &str) -> Result<Vec<(f64, f64)>, String> {
    let mut c = Construction::new();
    add(&mut c, &format!("f(x) := {f}"));
    add(&mut c, &format!("g(x) := {g}"));
    let expr = c.parse("Skjæring(f, g)").unwrap();
    match c.input(expr) {
        Ok(made) => Ok(made
            .iter()
            .map(|id| {
                let p = common::point(&c, *id);
                (p.x, p.y)
            })
            .collect()),
        Err(setika_geo::GeoError::InvalidDefinition(m)) => Err(m.code.to_string()),
        Err(e) => Err(e.to_string()),
    }
}

/// R2-GEO runde 2: grafer meldes som like bare når hele grafen er bevist lik, med samme
/// definisjonsmengde. En gren som er lik, gjør ikke resten lik (P1), og en definisjonsmengde,
/// et hull eller en logaritme som bare den ene har, gjør dem ulike (P2).
#[test]
fn graphs_are_equal_only_with_the_same_domain() {
    // P1: like for x < 10, men skjæringen (11, 11) er et vanlig punkt.
    assert_eq!(intersect("x", "x, x < 10; 2x - 11, x >= 10"), Ok(vec![(11.0, 11.0)]));
    // P2 og hullene: grafene faller sammen bare der begge er definert.
    for (f, g) in [
        ("x", "x, x > 100"),
        ("x", "x^2/x"),
        ("sqrt(x)^2", "x"),
        ("ln(x^2)", "2ln(x)"),
        ("(x^2 - 1)/(x - 1)", "x + 1"),
    ] {
        assert_eq!(intersect(f, g), Err("geo.graphsOverlap".to_owned()), "{f} og {g}");
    }
    // E34 (6): 0^x er ikke definert for x <= 0, så grafene er ikke like overalt.
    assert_ne!(intersect("0^x", "0"), Err("geo.sameGraphs".to_owned()));
    // Bevist like, med samme definisjonsmengde (hele tallinja).
    for (f, g) in [("2^x", "e^(x*ln(2))"), ("sqrt(x^2)", "abs(x)"), ("(x + 1)^2", "x^2 + 2x + 1")] {
        assert_eq!(intersect(f, g), Err("geo.sameGraphs".to_owned()), "{f} og {g}");
    }
}

/// R2-GEO runde 1, F2: en radius med navn (et tall eller en avstand) kvadreres like eksakt som
/// radiusen skrevet rett inn, så berøringspunktene ikke forskyves.
#[test]
fn a_named_radius_keeps_the_touch_points() {
    let x = 2.0 / 5f64.sqrt();
    for setup in [
        &["r = sqrt(1.05)", "k = Sirkel((0, 1.3), r)"][..],
        &["A = (0, 0)", "B = (1, 0)", "d = Avstand(A, B) * sqrt(1.05)", "k = Sirkel((0, 1.3), d)"],
        &["A = (0, 0)", "B = (1, 0)", "k = Sirkel((0, 1.3), Avstand(A, B) * sqrt(1.05))"],
    ] {
        let mut all = setup.to_vec();
        all.push("f(x) = x^2");
        let found = crossing_points(&all);
        // Uten eksakt r² ligger punktene 2·10^-8 unna, i par.
        assert_eq!(found.len(), 2, "{setup:?}: {found:?}");
        for (f, e) in found.iter().zip([(-x, 0.8), (x, 0.8)]) {
            let near = (f.0 - e.0).abs() < 1e-9 && (f.1 - e.1).abs() < 1e-9;
            assert!(near, "{setup:?}: {found:?}");
        }
    }
}

/// E34 (6): to grafer som er like der begge er definert, skjærer hverandre bare der
/// definisjonsmengdene møtes. Ett felles punkt er skjæringen; ingen felles punkter gir ingen.
#[test]
fn equal_formulas_meet_only_where_both_are_defined() {
    assert_eq!(intersect("x, x <= 0", "x, x >= 0"), Ok(vec![(0.0, 0.0)]));
    assert_eq!(intersect("x + 1, x <= 2", "x + 1, x >= 2"), Ok(vec![(2.0, 3.0)]));
    for (f, g) in [("x, x < 0", "x, x >= 0"), ("x, x <= -1", "x, x >= 1")] {
        assert_eq!(intersect(f, g), Err("geo.noPoints".to_owned()), "{f} og {g}");
    }
    assert_eq!(intersect("x, x < 1; x + 5, x >= 1", "x, x >= 1"), Err("geo.noPoints".to_owned()));
}

/// E34 (6): en funksjon som kaller en annen med definisjonsmengde, arver den. `f(x) := h(x)` med
/// `h(x) := x, x >= 0` er ikke lik `g(x) := x` overalt.
#[test]
fn a_called_function_brings_its_domain() {
    for setup in [&["h(x) := x, x >= 0"][..], &["k(x) := x, x >= 0", "h(x) := k(x)"]] {
        let mut c = Construction::new();
        for line in setup {
            add(&mut c, line);
        }
        add(&mut c, "f(x) := h(x)");
        add(&mut c, "g(x) := x");
        let found = c.input(c.parse("Skjæring(f, g)").unwrap());
        let Err(setika_geo::GeoError::InvalidDefinition(m)) = found else { panic!("{found:?}") };
        assert_eq!(&*m.code, "geo.graphsOverlap", "{setup:?}");
    }
    // Uten vilkår er de fortsatt like.
    let mut c = Construction::new();
    add(&mut c, "h(x) := x");
    add(&mut c, "f(x) := h(x)");
    add(&mut c, "g(x) := x");
    let found = c.input(c.parse("Skjæring(f, g)").unwrap());
    let Err(setika_geo::GeoError::InvalidDefinition(m)) = found else { panic!("{found:?}") };
    assert_eq!(&*m.code, "geo.sameGraphs");
}

/// E34 (6): to grafer som faller sammen på et avgrenset stykke, skjærer hverandre der. Svaret er
/// ikke «ingen skjæring», og en funksjon som er null på et stykke, har nuller der.
#[test]
fn graphs_that_coincide_on_a_bounded_stretch_say_so() {
    for (f, g) in [
        ("x", "x, 0 <= x <= 1"),
        ("x", "x, 0 < x < 1"),
        ("abs(x)", "x, 0 <= x <= 1"),
        ("x, x < 0; 2, x >= 0", "2, -1 <= x <= 1"),
    ] {
        assert_eq!(intersect(f, g), Err("geo.graphsOverlap".to_owned()), "{f} og {g}");
    }
    let mut c = Construction::new();
    add(&mut c, "g(x) := 0, 0 <= x <= 1");
    let found = c.input(c.parse("Nullpunkt(g)").unwrap());
    let Err(setika_geo::GeoError::InvalidDefinition(m)) = found else { panic!("{found:?}") };
    assert_eq!(&*m.code, "cas.zeroOnInterval");
}

/// E34 (6): en graf som følger en sirkel et stykke, faller sammen med den der; det numeriske
/// søket ga «ingen punkter».
#[test]
fn a_graph_along_a_circle_coincides_with_it() {
    let mut c = Construction::new();
    add(&mut c, "k: x^2 + y^2 = 1");
    add(&mut c, "f(x) := sqrt(1 - x^2)");
    let found = c.input(c.parse("Skjæring(f, k)").unwrap());
    let Err(setika_geo::GeoError::InvalidDefinition(m)) = found else { panic!("{found:?}") };
    assert_eq!(&*m.code, "geo.graphsOverlap");
}

/// E34 (4): et avgjort søk med skrevne argumenter sier at det ikke finnes noe (raden viser
/// «skjærer ikke»), mens uendelig mange løsninger utenfor utsnittet ikke er «ingen».
#[test]
fn a_decided_search_with_written_arguments_says_none() {
    let code = |view: Option<(f64, f64)>, text: &str| {
        let mut c = Construction::new();
        c.set_search_view(view);
        match c.input(c.parse(text).unwrap()) {
            Err(setika_geo::GeoError::InvalidDefinition(m)) => m.code.to_string(),
            other => panic!("{text}: {other:?}"),
        }
    };
    for view in [None, Some((-10.0, 10.0))] {
        assert_eq!(code(view, "Skjæring(x^2, y = -1)"), "geo.noPoints");
    }
    // Løsningene finnes, men ikke i utsnittet.
    assert_eq!(
        code(Some((-10.0, 10.0)), "Skjæring(sin(x/100), y = 0.5)"),
        "geo.noGraphIntersections"
    );
    assert_eq!(code(None, "Skjæring(sin(x/100), y = 0.5)"), "geo.incompleteSearch");
    let mut c = Construction::new();
    c.set_search_view(Some((-10.0, 10.0)));
    add(&mut c, "f(x) := sin(x/100) - 0.5");
    let found = c.input(c.parse("Nullpunkt(f)").unwrap());
    let Err(setika_geo::GeoError::InvalidDefinition(m)) = found else { panic!("{found:?}") };
    assert_eq!(&*m.code, "geo.noRoots");
}

/// E34 (3): også en sirkel skrevet som likning og en sirkel gjennom tre punkter gir
/// berøringspunktene eksakt, ikke et par punkter like ved.
#[test]
fn every_circle_keeps_the_touch_points() {
    let x = 1.05f64.sqrt();
    for setup in [
        &["k: x^2 + (y - 1.55)^2 = 1.3"][..],
        &["A = (1.1, 1.85)", "B = (-1.1, 1.85)", "C = (0.3, 2.65)", "k = Sirkel(A, B, C)"],
        &["k = Sirkel((1.1, 1.85), (-1.1, 1.85), (0.3, 2.65))"],
    ] {
        let mut all = setup.to_vec();
        all.push("f(x) = x^2");
        let found = crossing_points(&all);
        assert_eq!(found.len(), 2, "{setup:?}: {found:?}");
        for (f, e) in found.iter().zip([(-x, 1.05), (x, 1.05)]) {
            let near = (f.0 - e.0).abs() < 1e-9 && (f.1 - e.1).abs() < 1e-9;
            assert!(near, "{setup:?}: {found:?}");
        }
    }
}

/// E34 (3): ellipser, hyperbler og parabler gitt ved brennpunktene får likningen regnet eksakt, ikke fra
/// koeffisientene i flyttall (`1/3` som `0.333…`). Ellers forsvinner berøringspunktet, eller en
/// asymptote får to skjæringspunkter langt ute som ikke finnes.
#[test]
fn a_conic_from_its_foci_keeps_the_touch_points() {
    let top = 3f64.sqrt();
    for setup in [
        &["k = Ellipse((-1, 0), (1, 0), 2)"][..],
        &["F = (-1, 0)", "G = (1, 0)", "k = Ellipse(F, G, 2)"],
        &["k = Ellipse((-1, 0), (1, 0), (2, 0))"],
    ] {
        let found = crossing_points(&[setup, &["f(x) = sqrt(3)"]].concat());
        assert_points(&found, &[(0.0, top)]);
        assert_eq!(found[0].0, 0.0, "{setup:?}");
    }
    // E34: brennpunkter og punkter med rot i koordinatene, skrevet i kommandoen eller med navn.
    let top = 2f64.sqrt();
    for setup in [
        &["k = Ellipse((-sqrt(2), 0), (sqrt(2), 0), (2, 0))"][..],
        &["F = (-sqrt(2), 0)", "G = (sqrt(2), 0)", "k = Ellipse(F, G, 2)"],
        &["F = (-sqrt(2), 0)", "P = (0, sqrt(2))", "k = Ellipse(F, (sqrt(2), 0), P)"],
        // E112: brennpunktet er et midtpunkt av punkter med rot.
        &[
            "F = (-sqrt(2), 0)",
            "A = (0, 0)",
            "B = (2sqrt(2), 0)",
            "M = Midtpunkt(A, B)",
            "k = Ellipse(F, M, 2)",
        ],
        &["F = (-sqrt(2), 0)", "M = Midtpunkt((0, 0), (2sqrt(2), 0))", "k = Ellipse(F, M, 2)"],
        &["F = (-sqrt(2), 0)", "k = Ellipse(F, Midtpunkt((0, 0), (2sqrt(2), 0)), 2)"],
    ] {
        let found = crossing_points(&[setup, &["f(x) = sqrt(2)"]].concat());
        assert_points(&found, &[(0.0, top)]);
        assert_eq!(found[0].0, 0.0, "{setup:?}");
    }
    // #7: brennpunktet er speilet eller en skjæring av linjer med rot i dataene.
    for setup in [
        &["F = (-sqrt(2), 0)", "G = Speil(F, (0, 0))", "k = Ellipse(F, G, 2)"][..],
        &["F = (-sqrt(2), 0)", "G = Speil(F, x = 0)", "k = Ellipse(F, G, 2)"],
        &["F = (-sqrt(2), 0)", "l = Linje((0, 1), (0, 2))", "k = Ellipse(F, Speil(F, l), 2)"],
        &["F = (-sqrt(2), 0)", "G = Skjæring(y = 0, x = sqrt(2))", "k = Ellipse(F, G, 2)"],
        &[
            "F = (-sqrt(2), 0)",
            "G = Skjæring(Linje(F, (0, 0)), x = sqrt(2))",
            "k = Ellipse(F, G, 2)",
        ],
    ] {
        let found = crossing_points(&[setup, &["f(x) = sqrt(2)"]].concat());
        assert_points(&found, &[(0.0, top)]);
        assert_eq!(found[0].0, 0.0, "{setup:?}");
    }
    // Et speilet punkt eller en skjæring uten eksakt form brukes som tallet når det er kort.
    let found = crossing_points(&[
        "F = (1 - 2sqrt(2), 0)",
        "G = Skjæring(x^2 + y^2 = 1, y = 0, 2)",
        "k = Ellipse(F, G, 2)",
        "f(x) = sqrt(2)",
    ]);
    assert_points(&found, &[(1.0 - top, top)]);
    // Et midtpunkt med korte koordinater mellom punkter som er regnet ut, brukes som tallet.
    let found = crossing_points(&[
        "A = Skjæring(y = x, x + y = 2/3)",
        "B = Skjæring(y = x, x + y = 4/3)",
        "M = Midtpunkt(A, B)",
        "G = (0.5 - 2sqrt(2), 0.5)",
        "k = Ellipse(G, M, 2)",
        "f(x) = 0.5 + sqrt(2)",
    ]);
    assert_points(&found, &[(0.5 - top, 0.5 + top)]);
    let mut c = Construction::new();
    add(&mut c, "k = Hyperbel((-2, 0), (2, 0), sqrt(3))");
    add(&mut c, "f(x) = x/sqrt(3)");
    let found = c.input(c.parse("Skjæring(f, k)").unwrap());
    let Err(setika_geo::GeoError::InvalidDefinition(m)) = found else { panic!("{found:?}") };
    assert_eq!(&*m.code, "geo.noPoints");
    // Parabelen fra brennpunkt og styrelinje berører linjen i toppunktet.
    let found = crossing_points(&["k = Parabel((0.1, 0.2), y = 0)", "f(x) = 0.1"]);
    assert_points(&found, &[(0.1, 0.1)]);
    let found = crossing_points(&["F = (sqrt(2), 1)", "k = Parabel(F, y = 0)", "f(x) = 0.5"]);
    assert_points(&found, &[(2f64.sqrt(), 0.5)]);
    // Ellipsen x²/4 + y²/2 = 1 gjennom fem punkter.
    let five = "k = Kjeglesnitt((2, 0), (-2, 0), (0, -sqrt(2)), (sqrt(2), 1), (-sqrt(2), -1))";
    let found = crossing_points(&[five, "f(x) = sqrt(2)"]);
    assert_points(&found, &[(0.0, top)]);
}

/// En lang kjede av midtpunkter (hvert punkt midt mellom de to foregående) som brennpunkt: den
/// eksakte formen utvides ikke uten grense (arbeidet ville vokst som Fibonacci-tallene), men
/// skjæringen regnes i flyttall som før.
#[test]
fn a_long_chain_of_midpoints_stays_quick() {
    let mut c = Construction::new();
    add(&mut c, "P0 = (sqrt(2), 0)");
    add(&mut c, "P1 = (0, 0)");
    for i in 2..=30 {
        add(&mut c, &format!("P{i} = Midtpunkt(P{}, P{})", i - 2, i - 1));
    }
    add(&mut c, "k = Ellipse((-1, 0), P30, 2)");
    // Linjen bommer, så flyttallene finner ingenting, og den eksakte likningen prøves.
    add(&mut c, "f(x) = 100");
    let start = std::time::Instant::now();
    let found = c.input(c.parse("Skjæring(f, k)").unwrap());
    let took = start.elapsed();
    assert!(took < std::time::Duration::from_secs(5), "{took:?}");
    let Err(setika_geo::GeoError::InvalidDefinition(m)) = found else { panic!("{found:?}") };
    assert_eq!(&*m.code, "geo.noPoints");
}

/// E34: en graf langs asymptoten til et kjeglesnitt i flyttall (brennpunkt eller punkt med rot i
/// koordinatene, fem punkter, et punkt som er regnet ut) gir ikke falske skjæringspunkter langt
/// ute, også med utsnittet satt. Ekte møtepunkter langt ute og nær asymptoten står.
#[test]
fn a_graph_along_an_asymptote_gives_no_false_points() {
    let five =
        "k = Kjeglesnitt((sqrt(3), 0), (-sqrt(3), 0), (sqrt(6), 1), (-sqrt(6), 1), (sqrt(6), -1))";
    let conics = [
        &["k = Hyperbel((-2, 0), (2, 0), (sqrt(3), 0))"][..],
        &["A = (sqrt(3), 0)", "k = Hyperbel((-2, 0), (2, 0), A)"],
        &["A = (sqrt(3), 0)", "M = Midtpunkt(A, (sqrt(3), 0))", "k = Hyperbel((-2, 0), (2, 0), M)"],
        &[five],
    ];
    // Med utsnittet satt (slik appen har det) letes det også numerisk.
    let cases = conics
        .iter()
        .map(|c| (None, *c))
        .chain([(Some((-10.0, 10.0)), conics[0]), (Some((-10.0, 10.0)), conics[3])]);
    for (view, conic) in cases {
        {
            for graph in ["f(x) = x/sqrt(3)", "f(x) = x/sqrt(3) + 1/x", "f(x) = -x/sqrt(3)"] {
                let mut c = Construction::new();
                c.set_search_view(view);
                for t in conic {
                    add(&mut c, t);
                }
                add(&mut c, graph);
                let found = c.input(c.parse("Skjæring(f, k)").unwrap());
                let Err(setika_geo::GeoError::InvalidDefinition(m)) = &found else {
                    panic!("{conic:?} {graph}: {found:?}")
                };
                let none = ["geo.noPoints", "geo.noGraphIntersections"];
                assert!(none.contains(&&*m.code), "{conic:?} {graph}: {m:?}");
            }
            let x = (1.0f64 / (1.0 / 3.0 - 0.5773f64.powi(2))).sqrt();
            let near = (2.0 / 3f64.sqrt() - 1.0).recip().sqrt();
            for (graph, expected) in [
                ("f(x) = 0.5773x", [(-x, -0.5773 * x), (x, 0.5773 * x)]),
                (
                    "f(x) = x/sqrt(3) - 1/x",
                    [
                        (-near, -near / 3f64.sqrt() + 1.0 / near),
                        (near, near / 3f64.sqrt() - 1.0 / near),
                    ],
                ),
            ] {
                let found = crossing_points_in(view, &[conic, &[graph]].concat());
                assert_points(&found, &expected);
            }
            // Ekte punkter så nær asymptoten at signalet bare er 10⁻¹³ av leddene, står. Plassen
            // er dårlig betinget i flyttall, så den sjekkes grovt.
            let m: f64 = 0.577_350_269;
            let far = (1.0 / (1.0 / 3.0 - m * m)).sqrt();
            let found = crossing_points_in(view, &[conic, &["f(x) = 0.577350269x"]].concat());
            assert_eq!(found.len(), 2, "{conic:?}: {found:?}");
            for (p, sign) in found.iter().zip([-1.0, 1.0]) {
                assert!((p.0 - sign * far).abs() < 1e-5 * far, "{conic:?}: {found:?}");
            }
        }
    }
}

/// En grafkommando lager punktene sine selv, også når en annen har laget de samme (#272).
#[test]
fn a_graph_command_makes_its_own_points() {
    let mut c = Construction::new();
    add(&mut c, "f(x) = sin(x)");
    add(&mut c, "g(x) = 0.1x");
    let first = add(&mut c, "GrafSkjæring(f, g)");
    assert_eq!(first.len(), 7);
    let again = add(&mut c, "Skjæring(f, g)");
    assert_eq!(again.len(), 7);
    assert!(again.iter().all(|id| !first.contains(id)));
}

/// Å endre en rad som eier alle skjæringspunktene, til en skjæring søket ikke finner i
/// utsnittet, sier det samme som når den skrives inn: søket så bare utsnittet, ikke «ingen».
#[test]
fn editing_all_points_to_a_search_without_points_says_it_searched() {
    let mut c = Construction::new();
    add(&mut c, "f(x) = sin(x)");
    add(&mut c, "g(x) = x/10");
    add(&mut c, "h(x) = x/10 + 100");
    let typed = c.input(c.parse("Skjæring(f, h)").unwrap()).expect_err("ingen i utsnittet");
    let ids = add(&mut c, "Skjæring(f, g)");
    let edited = c.edit_input_all(&ids, c.parse("Skjæring(f, h)").unwrap()).expect_err("ingen");
    assert_eq!(edited, typed);
    assert_ne!(edited, setika_geo::GeoError::InvalidDefinition(setika_expr::msg!("geo.noPoints")));
}

/// #209: to løsninger som ligger tettere enn 10⁻⁹, er to punkter; en berøring er ett.
#[test]
fn solutions_that_lie_close_are_separate_points() {
    for (body, expected) in [
        ("x*(x - 1/10^9)", 2),
        ("x*(x - 1/10^13)", 2),
        ("sqrt(x)*(x - 1/10^9)", 2),
        ("x^2", 1),
        ("(x - 1)^2*(x - 3)", 2),
    ] {
        assert_eq!(roots_of(body).len(), expected, "{body}");
    }
    assert_eq!(intersect("x^2", "x/10^10").unwrap().len(), 2);
    assert_eq!(intersect("x^2, x < 1; 2 - x, x >= 1", "1").unwrap().len(), 2);
}

/// #277: om en linje berører en graf, avgjøres av likningene slik de er skrevet, ikke av
/// avrundede tall: ett punkt, uansett hvilket objekt som står først, og også når linja er bygget
/// av en annen linje.
#[test]
fn a_line_that_touches_a_graph_gives_one_point() {
    for q in 1..=12 {
        for p in [1, 2, 5, 7, 11] {
            let at = f64::from(p) / f64::from(q);
            let line = format!("m: y = {}/{q}*x - {}/{}", 2 * p, p * p, q * q);
            for call in ["Skjæring(m, f)", "Skjæring(f, m)"] {
                let mut c = Construction::new();
                add(&mut c, "f(x) = x^2");
                add(&mut c, &line);
                let ids = add(&mut c, call);
                assert_eq!(ids.len(), 1, "{call}: {line}");
                let at_line = common::point(&c, ids[0]);
                let (x, y) = (at_line.x, at_line.y);
                assert!((x - at).abs() < 1e-9 && (y - at * at).abs() < 1e-9, "{line}: {x}, {y}");
            }
        }
    }
    for (lines, touch) in [
        (&["m: y = 2sqrt(2)*x - 2"][..], 2f64.sqrt()),
        (&["l: y = 2/3*x", "A = (0, -1/9)", "m = Parallell(l, A)"][..], 1.0 / 3.0),
        (&["l: y = -3/2*x", "A = (0, -1/9)", "m = Normal(l, A)"][..], 1.0 / 3.0),
        (&["l: y = 2/3*x", "m = Forskyv(l, [0, -1/9])"][..], 1.0 / 3.0),
        (&["l: y = 1/9", "A = (1/3, 1/9)", "m = Roter(l, A, atan(2/3))"][..], 1.0 / 3.0),
        (&["l: y = 1/49", "A = (1/7, 1/49)", "m = Roter(l, A, atan(2/7))"][..], 1.0 / 7.0),
    ] {
        for call in ["Skjæring(m, f)", "Skjæring(f, m)"] {
            let mut c = Construction::new();
            add(&mut c, "f(x) = x^2");
            for l in lines {
                add(&mut c, l);
            }
            let ids = add(&mut c, call);
            assert_eq!(ids.len(), 1, "{call}: {lines:?}");
            assert!((common::point(&c, ids[0]).x - touch).abs() < 1e-6, "{call}: {lines:?}");
        }
    }
}

/// #277: nesten-berøringer avgjøres rett begge veier: to punkter rett over, ingen rett under.
#[test]
fn a_line_that_almost_touches_a_graph_is_not_a_touch() {
    for call in ["Skjæring(m, f)", "Skjæring(f, m)"] {
        for (line, expected) in
            [("m: y = 2/3*x - 1/9 + 1/10^17", 2), ("m: y = 2/3*x - 1/9 - 1/10^17", 0)]
        {
            let mut c = Construction::new();
            add(&mut c, "f(x) = x^2");
            add(&mut c, line);
            let found = c.input(c.parse(call).unwrap()).map_or(0, |ids| ids.len());
            assert_eq!(found, expected, "{call}: {line}");
        }
    }
}
