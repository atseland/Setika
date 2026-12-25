//! Punkt på en implisitt kurve `F(x, y) = 0` (E21 (2)): ankeret er der punktet ble satt eller
//! dratt, og punktet er der Newton langs gradienten fra ankeret treffer kurven.

mod common;

use common::*;
use setika_geo::{
    Construction, Definition as D, GeoError, ObjectId, Tool, ToolOutcome, ToolSession,
};

#[track_caller]
fn one(c: &mut Construction, text: &str) -> ObjectId {
    let expr = c.parse(text).unwrap_or_else(|e| panic!("{text}: {e}"));
    c.input(expr).unwrap_or_else(|e| panic!("{text}: {e}"))[0]
}

/// `x³ + y³ − a·x·y` i punktet.
fn folium(p: setika_geo::Point2, a: f64) -> f64 {
    p.x.powi(3) + p.y.powi(3) - a * p.x * p.y
}

fn roundtrip(c: &Construction) {
    let records = c.export().unwrap();
    let copy = Construction::import(&records, Vec::new()).unwrap_or_else(|e| panic!("{e}"));
    for o in c.objects() {
        let other = copy.get(copy.find(&o.name).unwrap()).unwrap();
        assert_eq!(other.definition, o.definition, "{}", o.name);
        assert_eq!(other.value, o.value, "{}", o.name);
    }
}

#[test]
fn the_point_tool_puts_a_point_on_an_implicit_curve_that_follows_it() {
    let mut c = Construction::new();
    let a = one(&mut c, "a = 3");
    let k = one(&mut c, "k: x^3 + y^3 = a x y");
    let mut s = ToolSession::new(Tool::Point);
    let ToolOutcome::Created(ids) = s.click_world(&mut c, pt(1.52, 1.49), 0.1).unwrap() else {
        panic!("ikke laget");
    };
    let p = ids[0];
    assert!(
        matches!(c.get(p).unwrap().definition, D::PointOnImplicit { object, .. } if object == k)
    );
    let start = point(&c, p);
    assert!(folium(start, 3.0).abs() < 1e-9, "{start:?}");
    assert!(start.distance(pt(1.52, 1.49)) < 0.1);
    assert!(c.get(p).unwrap().is_draggable_point());

    // Glideren endrer kurven; punktet følger, og kommer tilbake når glideren gjør det.
    c.set_number(a, 4.0).unwrap();
    let moved = point(&c, p);
    assert!(folium(moved, 4.0).abs() < 1e-9, "{moved:?}");
    assert!(moved.distance(start) > 0.1);
    c.set_number(a, 3.0).unwrap();
    assert!(point(&c, p).distance(start) < 1e-12);

    // Dras punktet, går det langs kurven.
    c.drag_point(p, 0.5, 1.5).unwrap();
    let dragged = point(&c, p);
    assert!(folium(dragged, 3.0).abs() < 1e-9, "{dragged:?}");
    assert!(dragged.distance(pt(0.5, 1.5)) < 0.5, "{dragged:?}");
    roundtrip(&c);
}

#[test]
fn a_written_point_on_an_implicit_curve_takes_x() {
    let mut c = Construction::new();
    let k = one(&mut c, "k: x^3 + y^3 = 3x y");
    let p = one(&mut c, "P = PunktPå(k, 1)");
    assert!(
        matches!(c.get(p).unwrap().definition, D::PointOnImplicit { object, .. } if object == k)
    );
    let at = point(&c, p);
    assert_near(at.x, 1.0);
    assert!(folium(at, 3.0).abs() < 1e-9);
    // Av punktene med x = 1 er det det nærmest x-aksen.
    assert!(at.y > 0.0 && at.y < 0.5, "{at:?}");
    // Skrevet med ankeret, slik det lagres.
    let q = one(&mut c, "Q = PunktPå(k, 1.5, 1.5)");
    assert_point(&c, q, 1.5, 1.5);
    roundtrip(&c);
}

#[test]
fn x_without_a_point_on_the_implicit_curve_says_what_to_do() {
    let mut c = Construction::new();
    one(&mut c, "k: x^4 + y^4 = 1");
    let expr = c.parse("PunktPå(k, 2)").unwrap();
    match c.input(expr) {
        Err(GeoError::InvalidDefinition(m)) => assert_eq!(m.code, "geo.implicitPointNotFound"),
        other => panic!("{other:?}"),
    }
}

#[test]
fn a_point_on_an_implicit_curve_says_it_cannot_drive_a_locus() {
    let mut c = Construction::new();
    one(&mut c, "k: x^4 + y^4 = 16");
    one(&mut c, "A = PunktPå(k, 1)");
    one(&mut c, "B = (4, 0)");
    one(&mut c, "M = Midtpunkt(A, B)");
    let expr = c.parse("GeometriskSted(M, A)").unwrap();
    match c.input(expr) {
        Err(GeoError::InvalidDefinition(m)) => assert_eq!(m.code, "geo.locusImplicit"),
        other => panic!("{other:?}"),
    }
}

/// F1: Newton med en grov gradient stopper utenfor kurven (`y = 10⁻¹³`). Punktet godtas bare når
/// det ligger på kurven; ellers letes det videre.
#[test]
fn a_point_on_a_steep_implicit_curve_lies_on_it() {
    let mut c = Construction::new();
    one(&mut c, "k: x^3 + 10^25 y^3 = 1");
    let a = one(&mut c, "A = PunktPå(k, 0, 0)");
    let at = point(&c, a);
    let want = 1e-25_f64.cbrt();
    assert!((at.y - want).abs() < 1e-6 * want && at.x.abs() < 1e-12, "{at:?}");
    c.drag_point(a, 0.0, 0.0).unwrap();
    let at = point(&c, a);
    assert!((at.y - want).abs() < 1e-6 * want, "{at:?}");
}

/// Kontrollen etter F1: Newton stopper ved `y = 10⁻¹⁸`, og det er et fortegnsskift innenfor 10⁻⁹,
/// men nullpunktet ligger ved `y = 10⁻¹⁰`. Punktet halveres fram til nullpunktet.
#[test]
fn a_point_near_a_sign_change_is_moved_onto_the_curve() {
    let mut c = Construction::new();
    one(&mut c, "k: x^3 + 10^30 y^3 = 1");
    let a = one(&mut c, "A = PunktPå(k, 0, 0)");
    let at = point(&c, a);
    let want = 1e-30_f64.cbrt();
    assert!((at.y - want).abs() < 1e-6 * want && at.x.abs() < 1e-12, "{at:?}");
}

/// F2: et punkt der kurven bare berører linja `x = 1` (`(1, 1/3)`), finnes også.
#[test]
fn a_touch_point_on_an_implicit_curve_is_found_at_x() {
    let mut c = Construction::new();
    one(&mut c, "k: x^4 + (y - 1/3)^2 = 1");
    let a = one(&mut c, "A = PunktPå(k, 1)");
    let at = point(&c, a);
    assert_near(at.x, 1.0);
    assert!((at.y - 1.0 / 3.0).abs() < 1e-9, "{at:?}");
}

/// E110 (1): et berøringspunkt nærmere x-aksen enn første prøvepunkt finnes, og eksakt.
#[test]
fn a_touch_point_before_the_first_probe_is_found() {
    let mut c = Construction::new();
    one(&mut c, "k: x^4 + (y - 0.01)^2 = 1");
    let a = one(&mut c, "A = PunktPå(k, 1)");
    let at = point(&c, a);
    assert_eq!((at.x, at.y), (1.0, 0.01));
}

/// E110 (2): en kurvebit som ligger helt mellom to prøvepunkter, finnes også.
#[test]
fn a_thin_piece_between_the_probes_is_found() {
    let mut c = Construction::new();
    one(&mut c, "m: x^4 + (y - 5.01)^2 = 10^(-6)");
    let b = one(&mut c, "B = PunktPå(m, 0)");
    let at = point(&c, b);
    assert!(at.x == 0.0 && (at.y - 5.009).abs() < 1e-12, "{at:?}");
}

/// E110: et lite minimum av `|F|` som ikke er null, er ikke et punkt på kurven (Codex-funnene
/// mot S2).
#[test]
fn a_small_minimum_is_not_a_touch_point() {
    for (curve, x) in [("x^4 + y^10 = 1", "2"), ("x^10 + y^2 = 0.05^10", "0.06")] {
        let mut c = Construction::new();
        one(&mut c, &format!("k: {curve}"));
        let expr = c.parse(&format!("PunktPå(k, {x})")).unwrap();
        match c.input(expr) {
            Err(GeoError::InvalidDefinition(m)) => assert_eq!(m.code, "geo.implicitPointNotFound"),
            other => panic!("{curve}: {other:?}"),
        }
    }
}

/// #6: et punkt uten fortegnsskift godtas bare når CAS har funnet nullpunktet eksakt. Ingen av
/// kurvene har et punkt med den førstekoordinaten, men `|F|` har et minimum nær null der, og
/// `(y - cos(y))^2` har en dobbeltrot CAS bare finner tilnærmet.
#[test]
fn a_minimum_without_a_proof_is_not_a_point() {
    for (curve, x) in [
        ("x^4 + sin(y)^2 = 10^8 - 10^(-6)", "100"),
        ("x^4 + sin(y)^2 = 10^8 - 10^(-13)", "100"),
        ("sin(y)^2 + x^2 = -10^(-13)", "0"),
        ("x = (e^y - 2)^2 + 10^(-14)", "0"),
        ("(e^y - 2)^2 = x^3 - 10^(-14)", "0"),
        ("x = (y - cos(y))^2", "0"),
    ] {
        let mut c = Construction::new();
        one(&mut c, &format!("k: {curve}"));
        let expr = c.parse(&format!("PunktPå(k, {x})")).unwrap();
        match c.input(expr) {
            Err(GeoError::InvalidDefinition(m)) => assert_eq!(m.code, "geo.implicitPointNotFound"),
            other => panic!("{curve}: {other:?}"),
        }
    }
}

/// #6: et berøringspunkt CAS finner eksakt, godtas: `(e^y - 2)^2 = x^3` berører `x = 0` i
/// `(0, ln 2)`. Verdien regnes fra ankeret med Newton, så den ligger på kurven like ved.
#[test]
fn a_touch_point_found_exactly_by_cas_is_a_point() {
    let mut c = Construction::new();
    one(&mut c, "k: (e^y - 2)^2 = x^3");
    let a = one(&mut c, "A = PunktPå(k, 0)");
    assert!(
        matches!(c.get(a).unwrap().definition, D::PointOnImplicit { x, y, .. } if x == 0.0 && (y - 2f64.ln()).abs() < 1e-15)
    );
    let at = point(&c, a);
    assert!(at.x.abs() < 1e-9 && (at.y - 2f64.ln()).abs() < 1e-9, "{at:?}");
}
