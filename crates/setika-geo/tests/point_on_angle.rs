//! E114: parameteren til `PunktPå` på en bærer med vinkelparameter (sirkel, ellipse) og
//! retningen i `PunktIAvstand` følger vinkelenheten. Et tall uten enhet er grader i gradmodus,
//! slik `sin(30)` er; `30°` er alltid grader. Linjer, linjestykker, grafer og parabler har ingen
//! vinkelparameter og står uendret.

use setika_expr::to_text;
use setika_geo::{Construction, ObjectId, Point2, TextRow};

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

fn polar(r: f64, radians: f64) -> (f64, f64) {
    (r * radians.cos(), r * radians.sin())
}

fn with_mode(degrees: bool) -> Construction {
    let mut c = Construction::new();
    c.set_degrees(degrees);
    c
}

#[test]
fn a_bare_number_on_a_circle_follows_the_angle_unit() {
    for degrees in [true, false] {
        let mut c = with_mode(degrees);
        input(&mut c, "c = Sirkel((0, 0), 2)");
        let a = input(&mut c, "A = PunktPå(c, 30)");
        let b = input(&mut c, "B = PunktPå(Sirkel((0, 0), 2), 30)");
        let (x, y) = polar(2.0, if degrees { 30f64.to_radians() } else { 30.0 });
        near(at(&c, a), x, y);
        near(at(&c, b), x, y);
    }
}

#[test]
fn a_written_degree_is_degrees_in_both_units() {
    for degrees in [true, false] {
        let mut c = with_mode(degrees);
        input(&mut c, "c = Sirkel((0, 0), 2)");
        let (x, y) = polar(2.0, 30f64.to_radians());
        for text in ["A = PunktPå(c, 30°)", "B = PunktPå(c, 15° + 15°)", "C = PunktPå(c, 2*15°)"]
        {
            let id = input(&mut c, text);
            near(at(&c, id), x, y);
        }
    }
}

#[test]
fn an_ellipse_reads_its_parameter_in_degrees() {
    let mut c = with_mode(true);
    input(&mut c, "k: x^2/9 + y^2/4 = 1");
    let a = input(&mut c, "A = PunktPå(k, 90)");
    near(at(&c, a), 0.0, 2.0);
    let b = input(&mut c, "B = PunktPå(k, 180°)");
    near(at(&c, b), -3.0, 0.0);
}

#[test]
fn lines_graphs_segments_and_parabolas_keep_their_parameter() {
    let mut c = with_mode(true);
    input(&mut c, "l = Linje((0, 0), (1, 1))");
    let on_line = input(&mut c, "A = PunktPå(l, 1)");
    near(at(&c, on_line), 1.0, 1.0);
    input(&mut c, "f(x) = x^2");
    let on_graph = input(&mut c, "B = PunktPå(f, 2)");
    near(at(&c, on_graph), 2.0, 4.0);
    input(&mut c, "s = Linjestykke((0, 0), (4, 0))");
    let on_segment = input(&mut c, "C = PunktPå(s, 0.5)");
    near(at(&c, on_segment), 2.0, 0.0);
    input(&mut c, "p: y^2 = 4x");
    let on_parabola = input(&mut c, "D = PunktPå(p, 2)");
    near(at(&c, on_parabola), 1.0, 2.0);
}

#[test]
fn point_at_distance_reads_its_direction_in_the_angle_unit() {
    for degrees in [true, false] {
        let mut c = with_mode(degrees);
        input(&mut c, "P = (0, 0)");
        let a = input(&mut c, "A = PunktIAvstand(P, 2, 30)");
        let b = input(&mut c, "B = PunktIAvstand(P, 2, 30°)");
        let (x, y) = polar(2.0, if degrees { 30f64.to_radians() } else { 30.0 });
        near(at(&c, a), x, y);
        let (x, y) = polar(2.0, 30f64.to_radians());
        near(at(&c, b), x, y);
    }
}

/// Kommandoformen skriver vinkelen med `°` i gradmodus, og den leses likt igjen: også lagret og
/// åpnet på nytt.
#[test]
fn the_command_form_writes_degrees_and_reads_back_the_same_point() {
    let mut c = with_mode(true);
    input(&mut c, "c = Sirkel((0, 0), 2)");
    let a = input(&mut c, "A = PunktPå(c, 30)");
    input(&mut c, "P = (0, 0)");
    let d = input(&mut c, "D = PunktIAvstand(P, 2, 45)");
    assert_eq!(to_text(&c.definition_expr(a).unwrap()), "A = PunktPå(c, 30°)");
    assert!(to_text(&c.definition_expr(d).unwrap()).ends_with("45°)"));
    let records = c.export().unwrap();
    let rows: Vec<TextRow> = Vec::new();
    let opened = Construction::import_with(&records, rows, true).unwrap();
    near(at(&opened, opened.find("A").unwrap()), at(&c, a).x, at(&c, a).y);
    near(at(&opened, opened.find("D").unwrap()), at(&c, d).x, at(&c, d).y);
    // I radianmodus skrives vinkelen også med `°` (parseren har ingen radianenhet), så et senere
    // bytte ikke flytter punktet.
    let mut r = with_mode(false);
    input(&mut r, "c = Sirkel((0, 0), 2)");
    let a = input(&mut r, "A = PunktPå(c, 0.5)");
    let written = to_text(&r.definition_expr(a).unwrap());
    assert!(written.starts_with("A = PunktPå(c, 28.64") && written.ends_with("°)"), "{written}");
    let mut again = with_mode(true);
    input(&mut again, "c = Sirkel((0, 0), 2)");
    let b = input(&mut again, &written);
    near(at(&again, b), at(&r, a).x, at(&r, a).y);
}

/// Et bytte av vinkelenhet leser tall uten enhet i radene på nytt; `°` står fast.
#[test]
fn a_switch_of_angle_unit_rereads_bare_numbers_in_the_rows() {
    let mut c = with_mode(true);
    let texts = ["c = Sirkel((0, 0), 2)", "A = PunktPå(c, 30)", "B = PunktPå(c, 30°)"];
    let ids: Vec<ObjectId> = texts.iter().map(|t| input(&mut c, t)).collect();
    c.set_rows(
        texts.iter().map(|t| TextRow { input: (*t).to_owned(), tag: String::new() }).collect(),
    );
    let (a, b) = (ids[1], ids[2]);
    let (x, y) = polar(2.0, 30f64.to_radians());
    near(at(&c, a), x, y);
    c.set_degrees(false);
    let (rx, ry) = polar(2.0, 30.0);
    near(at(&c, a), rx, ry);
    near(at(&c, b), x, y);
    c.set_degrees(true);
    near(at(&c, a), x, y);
    near(at(&c, b), x, y);
}

/// Et dratt punkt på en sirkel i gradmodus får parameteren avrundet i grader.
#[test]
fn a_dragged_point_rounds_its_parameter_in_degrees() {
    let mut c = with_mode(true);
    input(&mut c, "c = Sirkel((0, 0), 2)");
    let a = input(&mut c, "A = PunktPå(c, 30)");
    let b = input(&mut c, "B = PunktPå(Sirkel((0, 0), 2), 30)");
    let (x, y) = polar(2.0, 61.2345f64.to_radians());
    c.drag_point_within(a, x, y, 0.05).unwrap();
    c.drag_point_within(b, x, y, 0.05).unwrap();
    for (id, name) in [(a, "A"), (b, "B")] {
        let text = to_text(&c.definition_expr(id).unwrap());
        let written = text.rsplit(", ").next().and_then(|t| t.strip_suffix("°)"));
        let degrees: f64 =
            written.and_then(|t| t.parse().ok()).unwrap_or_else(|| panic!("{name}: {text}"));
        assert!((degrees - 61.2345).abs() < 2.0, "{text}");
        // Avrundet i grader: få desimaler, ikke radianer omregnet.
        assert!(written.unwrap().split('.').nth(1).is_none_or(|d| d.len() <= 2), "{text}");
    }
}

/// Animasjonen setter parameteren i radianer; på en skrevet sirkel i gradmodus skrives den med
/// `°`, så punktet står der animasjonen sier.
#[test]
fn animation_on_a_written_circle_in_degrees_puts_the_point_at_the_angle() {
    let mut c = with_mode(true);
    let a = input(&mut c, "A = PunktPå(Sirkel((0, 0), 2), 30)");
    c.set_motion(a, std::f64::consts::FRAC_PI_2).unwrap();
    near(at(&c, a), 0.0, 2.0);
    assert_eq!(to_text(&c.definition_expr(a).unwrap()), "A = PunktPå(Sirkel((0, 0), 2), 90°)");
}

/// Et sted drevet av et punkt på en skrevet sirkel i gradmodus går hele sirkelen rundt.
#[test]
fn a_locus_on_a_written_circle_in_degrees_covers_the_circle() {
    let mut c = with_mode(true);
    input(&mut c, "A = PunktPå(Sirkel((0, 0), 2), 30)");
    input(&mut c, "B = (4, 0)");
    input(&mut c, "M = Midtpunkt(A, B)");
    let s = input(&mut c, "s = GeometriskSted(M, A)");
    let Some(setika_geo::GeoValue::Locus(lines)) = c.value(s) else { panic!("sted") };
    let found: Vec<Point2> = lines.iter().flatten().copied().collect();
    // Midtpunktene ligger på sirkelen med sentrum (2, 0) og radius 1, og går hele veien rundt.
    for p in &found {
        assert!(((p.x - 2.0).hypot(p.y) - 1.0).abs() < 1e-6, "{p:?}");
    }
    assert!(found.iter().any(|p| p.x < 1.1) && found.iter().any(|p| p.x > 2.9), "{found:?}");
    assert!(found.iter().any(|p| p.y > 0.9) && found.iter().any(|p| p.y < -0.9), "{found:?}");
}

/// `LinjestykkeMedLengde` bygger på `PunktIAvstand` med retning 0 og skrives likt i gradmodus.
#[test]
fn a_fixed_segment_reads_back_in_degrees() {
    let mut c = with_mode(true);
    input(&mut c, "A = (1, 1)");
    let s = input(&mut c, "s = LinjestykkeMedLengde(A, 3)");
    assert_eq!(to_text(&c.definition_expr(s).unwrap()), "s = LinjestykkeMedLengde(A, 3)");
}

/// En rad uten navn (`PunktPå(c, 30)`) står for punktet sitt også ved et bytte av vinkelenhet:
/// tallet leses på nytt, så raden og punktet er enige (kontrollen av grader, F1).
#[test]
fn a_switch_of_angle_unit_rereads_a_row_without_a_name() {
    let mut c = with_mode(true);
    let texts = ["c = Sirkel((0, 0), 2)", "PunktPå(c, 30)", "B = PunktPå(c, 30°)"];
    let ids: Vec<ObjectId> = texts.iter().map(|t| input(&mut c, t)).collect();
    c.set_rows(
        texts.iter().map(|t| TextRow { input: (*t).to_owned(), tag: String::new() }).collect(),
    );
    let (a, b) = (ids[1], ids[2]);
    let (x, y) = polar(2.0, 30f64.to_radians());
    near(at(&c, a), x, y);
    c.set_degrees(false);
    let (rx, ry) = polar(2.0, 30.0);
    near(at(&c, a), rx, ry);
    near(at(&c, b), x, y);
    c.set_degrees(true);
    near(at(&c, a), x, y);
    near(at(&c, b), x, y);
}
