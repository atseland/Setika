//! E114 i CAS-radene: et punkt på en sirkel som dras eller settes med verktøyet i gradmodus, får
//! parameteren skrevet med `°` og avrundet i grader, så et bytte av vinkelenhet ikke flytter det.
//! Et tall uten enhet følger enheten, slik `sin(30)` gjør. E115: raden beholder `=`.

use crate::common::{eval, id, inputs};
use setika_api::{CasMode, CasResult, ObjectPatch, Session, ToolClick, ToolStatus};
use setika_doc::AngleUnit;

fn session(unit: AngleUnit) -> Session {
    let mut s = crate::common::ten_digits();
    set_unit(&mut s, unit);
    s
}

fn set_unit(s: &mut Session, unit: AngleUnit) {
    let mut settings = s.settings();
    settings.angle_unit = unit;
    s.set_settings(settings);
}

fn at(s: &Session, name: &str) -> (f64, f64) {
    let object = s.construction().objects().find(|o| o.name == name).expect(name);
    let p = object.value.as_point().expect(name);
    (p.x, p.y)
}

fn near(p: (f64, f64), q: (f64, f64)) {
    assert!((p.0 - q.0).abs() < 1e-9 && (p.1 - q.1).abs() < 1e-9, "{p:?} != {q:?}");
}

fn polar(r: f64, radians: f64) -> (f64, f64) {
    (r * radians.cos(), r * radians.sin())
}

fn drag(s: &mut Session, name: &str, (x, y): (f64, f64)) {
    let id = s.construction().find(name).unwrap().0;
    assert!(s.move_point(id, x, y, 0.01, None), "{name}");
}

/// Draing i gradmodus skriver vinkelen med `°`, avrundet i grader, og raden beholder `=`. En
/// skrevet rad uten enhet står som eleven skrev den når et annet punkt dras.
#[test]
fn a_dragged_point_on_a_circle_writes_degrees() {
    let mut s = session(AngleUnit::Degrees);
    for text in ["c = Sirkel((0, 0), 2)", "A = PunktPå(c, 30)", "B = PunktPå(c, 30)"] {
        eval(&mut s, text);
    }
    drag(&mut s, "B", polar(2.0, 61.2345f64.to_radians()));
    let rows = inputs(&s);
    assert_eq!(rows[1], "A = PunktPå(c, 30)");
    let written = rows[2].strip_prefix("B = PunktPå(c, ").and_then(|r| r.strip_suffix("°)"));
    let degrees: f64 = written.and_then(|d| d.parse().ok()).unwrap_or_else(|| panic!("{rows:?}"));
    assert!((degrees - 61.2345).abs() < 1.0, "{rows:?}");
    assert!(written.unwrap().split('.').nth(1).is_none_or(|d| d.len() <= 2), "{rows:?}");
    // Raden står for det punktet viser: en ny økt med radene gir samme punkt.
    let mut fresh = session(AngleUnit::Degrees);
    for text in &rows {
        eval(&mut fresh, text);
    }
    near(at(&fresh, "B"), at(&s, "B"));
    near(at(&fresh, "A"), polar(2.0, 30f64.to_radians()));
}

/// Et punkt på en sirkel fra verktøyet i gradmodus står med `°` og leses likt igjen.
#[test]
fn the_point_tool_on_a_circle_writes_degrees() {
    let mut s = session(AngleUnit::Degrees);
    eval(&mut s, "c = Sirkel((0, 0), 4)");
    let click = ToolClick {
        tool: "pointOnObject".into(),
        view: "graphics".into(),
        x: 4.0 * 0.6,
        y: 4.0 * 0.8 + 0.013,
        units_per_px: 0.02,
        object: None,
        x_range: None,
    };
    assert_eq!(s.tool_click(&click).status, ToolStatus::Created);
    let row = inputs(&s)[1].clone();
    assert_eq!(row, "A := PunktPå(c, 53.2°)");
    let place = at(&s, "A");
    assert!(matches!(s.cas_eval(2, &row, CasMode::Exact), CasResult::Ok { .. }));
    near(at(&s, "A"), place);
}

/// Et bytte av vinkelenhet: et tall uten enhet følger enheten, et dratt punkt med `°` står.
#[test]
fn a_switch_of_angle_unit_moves_only_bare_numbers() {
    let mut s = session(AngleUnit::Degrees);
    for text in ["c = Sirkel((0, 0), 2)", "A = PunktPå(c, 30)", "B = PunktPå(c, 30)"] {
        eval(&mut s, text);
    }
    drag(&mut s, "B", polar(2.0, 120f64.to_radians()));
    assert_eq!(inputs(&s)[2], "B = PunktPå(c, 120°)");
    let dragged = at(&s, "B");
    set_unit(&mut s, AngleUnit::Radians);
    near(at(&s, "A"), polar(2.0, 30.0));
    near(at(&s, "B"), dragged);
    set_unit(&mut s, AngleUnit::Degrees);
    near(at(&s, "A"), polar(2.0, 30f64.to_radians()));
    near(at(&s, "B"), dragged);
}

/// Et bytte av vinkelenhet med kurven eller punktet skrevet rett inn: raden og punktet sier det
/// samme som en ny økt med de samme radene i samme enhet.
#[test]
fn a_switch_of_angle_unit_follows_written_arguments() {
    let rows = [
        "D = PunktPå(Sirkel((0, 0), 2), 30)",
        "E = PunktIAvstand((0, 0), 2, 30)",
        "P = (0, 0)",
        "F = PunktIAvstand(P, 2, 30)",
    ];
    let mut s = session(AngleUnit::Degrees);
    for text in rows {
        eval(&mut s, text);
    }
    for unit in [AngleUnit::Radians, AngleUnit::Degrees] {
        set_unit(&mut s, unit);
        let mut fresh = session(unit);
        for text in inputs(&s) {
            eval(&mut fresh, &text);
        }
        for name in ["D", "E", "F"] {
            near(at(&s, name), at(&fresh, name));
        }
    }
    near(at(&s, "D"), polar(2.0, 30f64.to_radians()));
}

/// Et dratt `PunktIAvstand` flytter seg ikke ved et bytte av vinkelenhet, selv om raden ikke er
/// skrevet om.
#[test]
fn a_dragged_point_at_distance_stays_at_a_switch() {
    let mut s = session(AngleUnit::Degrees);
    for text in ["P = (0, 0)", "F = PunktIAvstand(P, 2, 30)"] {
        eval(&mut s, text);
    }
    drag(&mut s, "F", polar(2.0, 100f64.to_radians()));
    let dragged = at(&s, "F");
    set_unit(&mut s, AngleUnit::Radians);
    near(at(&s, "F"), dragged);
}

/// En vinkel i nedre halvdel av sirkelen skrives og leses likt, og raden står når et annet
/// punkt dras.
#[test]
fn a_negative_angle_reads_back_the_same_point() {
    let mut s = session(AngleUnit::Degrees);
    for text in ["c = Sirkel((0, 0), 2)", "A = PunktPå(c, 30)", "R = (5, 5)"] {
        eval(&mut s, text);
    }
    drag(&mut s, "A", polar(2.0, (-120f64).to_radians()));
    let row = inputs(&s)[1].clone();
    // Retningen fra projeksjonen er 0° til 360°.
    assert_eq!(row, "A = PunktPå(c, 240°)");
    let place = at(&s, "A");
    drag(&mut s, "R", (6.0, 6.0));
    assert_eq!(inputs(&s)[1], row);
    assert!(matches!(s.cas_eval(2, &row, CasMode::Exact), CasResult::Ok { .. }));
    near(at(&s, "A"), place);
}

/// E115: et punkt skrevet med `=` beholder `=` når det dras.
#[test]
fn a_dragged_free_point_keeps_its_equals_sign() {
    let mut s = Session::new();
    eval(&mut s, "R = (5, 5)");
    eval(&mut s, "S := (1, 1)");
    drag(&mut s, "R", (6.0, 6.0));
    drag(&mut s, "S", (2.0, 2.0));
    assert_eq!(inputs(&s), ["R = (6, 6)", "S := (2, 2)"]);
}

/// E115 for en glider: `k = 2` som dras til 3, skrives `k = 3` og betyr det samme som før
/// draingen og som en ny økt med de samme radene: glideren er fortsatt global (B33), og radene
/// under bruker verdien.
#[test]
fn a_dragged_slider_keeps_its_sign_and_its_meaning() {
    let rows = ["k = 2", "f(x) := k x", "f(3)", "k + 1"];
    let mut s = Session::new();
    for text in rows {
        crate::common::eval_with(&mut s, text, setika_api::Sliders::Create);
    }
    let before = s.cas_rows();
    let id = s.construction().find("k").unwrap().0;
    assert!(s.set_slider(id, 3.0, None));
    let after = s.cas_rows();
    assert_eq!(inputs(&s), ["k = 3", "f(x) := k x", "f(3)", "k + 1"]);
    let mut fresh = Session::new();
    for text in inputs(&s) {
        crate::common::eval_with(&mut fresh, &text, setika_api::Sliders::Create);
    }
    let fresh = fresh.cas_rows();
    let meaning = |r: &setika_api::CasRowDto| {
        (r.defines.clone(), format!("{:?}", r.interpretation), r.row_sliders.len(), r.status)
    };
    for i in 0..rows.len() {
        assert_eq!(meaning(&after[i]), meaning(&before[i]), "rad {}", i + 1);
        assert_eq!(meaning(&after[i]), meaning(&fresh[i]), "rad {}", i + 1);
        assert_eq!(after[i].output, fresh[i].output, "rad {}", i + 1);
    }
    let answer = |r: &setika_api::CasRowDto| r.output.as_ref().map(|o| o.text.clone());
    assert_eq!(answer(&after[2]).as_deref(), Some("9"));
    assert_eq!(answer(&after[3]).as_deref(), Some("4"));
}

/// R1 (review av c09d2aa2): en vinkel med `°` på en kurve eller et startpunkt skrevet rett inn står
/// fast ved bytte fra radianer til grader.
#[test]
fn a_written_degree_with_a_written_curve_stays_at_a_switch() {
    let mut s = session(AngleUnit::Radians);
    for text in ["A = PunktPå(Sirkel((0, 0), 2), 30°)", "B = PunktIAvstand((0, 0), 2, 30°)"] {
        eval(&mut s, text);
    }
    set_unit(&mut s, AngleUnit::Degrees);
    let want = polar(2.0, 30f64.to_radians());
    near(at(&s, "A"), want);
    near(at(&s, "B"), want);
}

/// R2: en vinkel uten enhet i en nøstet kommando følger enheten, som om raden ble skrevet på nytt.
#[test]
fn a_bare_angle_in_a_nested_command_follows_a_switch() {
    let rows = ["c = Sirkel((0, 0), 2)", "O = (0, 0)", "M = Midtpunkt(PunktPå(c, 30), O)"];
    let mut s = session(AngleUnit::Degrees);
    for text in rows {
        eval(&mut s, text);
    }
    near(at(&s, "M"), polar(1.0, 30f64.to_radians()));
    for unit in [AngleUnit::Radians, AngleUnit::Degrees] {
        set_unit(&mut s, unit);
        let mut fresh = session(unit);
        for text in rows {
            eval(&mut fresh, text);
        }
        near(at(&s, "M"), at(&fresh, "M"));
    }
}

/// R3: en avvist omdefinering lenger ned (R-a) styrer ikke objektet ved bytte av enhet; raden som
/// eier det, gjør.
#[test]
fn a_rejected_redefinition_does_not_steer_a_switch() {
    let mut s = session(AngleUnit::Degrees);
    for text in ["c = Sirkel((0, 0), 2)", "A := PunktPå(c, 30°)", "A := PunktPå(c, 30)"] {
        eval(&mut s, text);
    }
    let want = polar(2.0, 30f64.to_radians());
    near(at(&s, "A"), want);
    set_unit(&mut s, AngleUnit::Radians);
    near(at(&s, "A"), want);
}

/// R4: draing og verktøyet skriver vinkelen med `°` også i radianmodus, så et punkt eleven har
/// plassert, står når enheten byttes. Både på en navngitt og på en skrevet sirkel.
#[test]
fn a_point_dragged_in_radians_stays_at_a_switch() {
    let mut s = session(AngleUnit::Radians);
    for text in ["c = Sirkel((0, 0), 2)", "A = PunktPå(c, 1)", "B = PunktPå(Sirkel((0, 0), 2), 1)"]
    {
        eval(&mut s, text);
    }
    for name in ["A", "B"] {
        drag(&mut s, name, polar(2.0, 61.2345f64.to_radians()));
    }
    let rows = inputs(&s);
    assert!(rows[1].starts_with("A = PunktPå(c, ") && rows[1].ends_with("°)"), "{rows:?}");
    assert!(rows[2].ends_with("°)"), "{rows:?}");
    let placed = (at(&s, "A"), at(&s, "B"));
    for unit in [AngleUnit::Degrees, AngleUnit::Radians] {
        set_unit(&mut s, unit);
        near(at(&s, "A"), placed.0);
        near(at(&s, "B"), placed.1);
    }
}

/// En CAS-rad uten navn (`PunktPå(c, 30)`) følger et bytte av vinkelenhet som en rad med navn:
/// raden og punktet er enige etter byttet (kontrollen av grader, F1).
#[test]
fn a_row_without_a_name_follows_a_switch() {
    let mut s = session(AngleUnit::Degrees);
    for text in ["c = Sirkel((0, 0), 2)", "PunktPå(c, 30)"] {
        eval(&mut s, text);
    }
    let point = |s: &Session| {
        let mut points = s.construction().objects().filter_map(|o| o.value.as_point());
        let p = points.next().expect("punktet");
        assert!(points.next().is_none());
        (p.x, p.y)
    };
    near(point(&s), polar(2.0, 30f64.to_radians()));
    set_unit(&mut s, AngleUnit::Radians);
    near(point(&s), polar(2.0, 30.0));
    set_unit(&mut s, AngleUnit::Degrees);
    near(point(&s), polar(2.0, 30f64.to_radians()));
}

/// E118: Egenskaper, protokollen og opplesningen viser vinkelen slik raden skrev den, ikke som et
/// langt gradtall. Lagring i Egenskaper med teksten som vises, skriver ikke om raden og flytter
/// ikke punktet.
#[test]
fn the_written_angle_is_shown_in_properties_and_the_protocol() {
    let mut s = session(AngleUnit::Radians);
    for text in [
        "c = Sirkel((0, 0), 2)",
        "A := PunktPå(c, 0.5)",
        "P = (0, 0)",
        "B := PunktIAvstand(P, 2, π/6)",
    ] {
        eval(&mut s, text);
    }
    let (a, b) = (id(&s, "A"), id(&s, "B"));
    let props = s.object_props(&[a, b]);
    assert_eq!(props[0].definition, "A = PunktPå(c, 0.5)");
    assert_eq!(props[1].definition, "B = PunktIAvstand(P, 2, π/6)");
    let steps = s.protocol().steps;
    let step = |id: u64| steps.iter().find(|p| p.id == id).unwrap().definition.clone();
    assert_eq!(step(a), "A = PunktPå(c, 0.5)");
    assert!(!s.object(a).unwrap().latex.contains("28.6"), "{}", s.object(a).unwrap().latex);
    // Lagring med den viste teksten endrer ingenting.
    let parameter = |s: &Session, name: &str| {
        s.construction().point_parameter(s.construction().find(name).unwrap()).unwrap()
    };
    let before = (parameter(&s, "A"), parameter(&s, "B"));
    for (id, text) in [(a, &props[0].definition), (b, &props[1].definition)] {
        let patch = ObjectPatch { definition: Some(text.clone()), ..ObjectPatch::default() };
        s.update_objects(&[id], &patch);
    }
    assert_eq!(inputs(&s)[1], "A := PunktPå(c, 0.5)");
    assert_eq!(inputs(&s)[3], "B := PunktIAvstand(P, 2, π/6)");
    assert_eq!(
        (parameter(&s, "A").to_bits(), parameter(&s, "B").to_bits()),
        (before.0.to_bits(), before.1.to_bits())
    );
    // Et dratt punkt viser vinkelen raden har fått.
    drag(&mut s, "A", polar(2.0, 61.2345f64.to_radians()));
    let row = inputs(&s)[1].clone();
    assert_eq!(s.object_props(&[a])[0].definition, row.replace(":=", "="));
}

/// E118: en ny vinkel skrevet i Egenskaper står i raden og i Egenskaper slik eleven skrev den, ikke
/// som et langt gradtall, og punktet står der vinkelen sier.
#[test]
fn an_angle_changed_in_properties_stands_as_written() {
    let mut s = session(AngleUnit::Radians);
    for text in [
        "c = Sirkel((0, 0), 2)",
        "A := PunktPå(c, 0.5)",
        "P = (0, 0)",
        "B = PunktIAvstand(P, 2, π/6)",
    ] {
        eval(&mut s, text);
    }
    let (a, b) = (id(&s, "A"), id(&s, "B"));
    for (id, text) in [(a, "A = PunktPå(c, 0.6)"), (b, "B = PunktIAvstand(P, 2, π/4)")] {
        let patch = ObjectPatch { definition: Some(text.into()), ..ObjectPatch::default() };
        s.update_objects(&[id], &patch);
    }
    assert_eq!(inputs(&s)[1], "A := PunktPå(c, 0.6)");
    assert_eq!(inputs(&s)[3], "B = PunktIAvstand(P, 2, π/4)");
    assert_eq!(s.object_props(&[a])[0].definition, "A = PunktPå(c, 0.6)");
    near(at(&s, "A"), polar(2.0, 0.6));
    near(at(&s, "B"), polar(2.0, std::f64::consts::FRAC_PI_4));
}
