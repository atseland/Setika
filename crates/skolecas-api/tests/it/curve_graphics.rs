//! B27, grafikkdelen: `Tangentvektor` som pil i kurvepunktet (F), `r(3)` som posisjonsvektor (G2),
//! punktet som flyttes langs kurven (G3) og kurven skrevet som regnestykke.

use skolecas_api::SurfaceKind::{Plane, Space};
use skolecas_api::{
    CasMode, CasResult, CasRowDto, DrawItem, Session, SpaceToolClick, SurfaceKind, ToolClick,
    ToolStatus,
};
use skolecas_doc::{from_bytes, to_bytes};
use skolecas_geo::{GeoValue, ObjectKind};

use crate::common::{code, id, put, session_on};
use crate::curve_functions::{drawn, drawn_as, drawn3, value, view, with};

/// Pilen objektet raden `text` viser: fra og til.
fn arrow(s: &mut Session, text: &str) -> [[f64; 2]; 2] {
    let row = put(s, text);
    assert_eq!(code(&row), None, "{text}: {row:?}");
    let object = row.object.unwrap_or_else(|| panic!("{text}: ikke noe objekt: {row:?}"));
    let name = s.construction().objects().find(|o| o.id.0 == object).expect(text).name.clone();
    let points = drawn(s, &name);
    [points[0], points[1]]
}

fn arrow3(s: &mut Session, text: &str) -> [[f32; 3]; 2] {
    let row = put(s, text);
    assert_eq!(code(&row), None, "{text}: {row:?}");
    let object = row.object.unwrap_or_else(|| panic!("{text}: ikke noe objekt: {row:?}"));
    let name = s.construction().objects().find(|o| o.id.0 == object).expect(text).name.clone();
    let points = drawn3(s, &name);
    [points[0], points[1]]
}

fn close(a: [f64; 2], b: [f64; 2]) -> bool {
    (a[0] - b[0]).abs() < 1e-6 && (a[1] - b[1]).abs() < 1e-6
}

#[test]
fn tangentvektor_is_an_arrow_from_the_curve_point_and_a_free_vector() {
    for definition in ["r(t) := [t^2, 2t]", "P(t) := (t^2, 2t)", "r(t) := Kurve(t^2, 2t, t, 0, 4)"]
    {
        let mut s = with(Plane, definition);
        let f = &definition[..1];
        assert_eq!(value(&mut s, &format!("Tangentvektor({f}, 2)")), "[4, 2]", "{definition}");
        let [from, to] = arrow(&mut s, &format!("v := Tangentvektor({f}, 2)"));
        assert!(close(from, [4.0, 4.0]) && close(to, [8.0, 6.0]), "{definition}: {from:?} {to:?}");
        // Vektoren selv er fri: det er bare tegningen som er festet i kurvepunktet.
        assert_eq!(value(&mut s, "Punkt(v)"), "(4, 2)", "{definition}");
        assert_eq!(value(&mut s, "Lengde(v)"), "4.472", "{definition}");
        assert_eq!(drawn_as(&mut s, &format!("Tangentvektor({f}, 1)")), ObjectKind::Vector);
    }
}

#[test]
fn tangentvektor_follows_a_slider_and_the_domain() {
    let mut s = with(Plane, "r(t) := [t^2, 2t], 0 <= t <= 3");
    put(&mut s, "a := 1");
    s.cas_show(s.cas_rows().len(), true);
    let slider = id(&s, "a");
    let [from, to] = arrow(&mut s, "v := Tangentvektor(r, a)");
    assert!(close(from, [1.0, 2.0]) && close(to, [3.0, 4.0]), "{from:?} {to:?}");
    assert!(s.set_slider(slider, 2., None));
    let points = drawn(&s, "v");
    assert!(close(points[0], [4.0, 4.0]) && close(points[1], [8.0, 6.0]), "{points:?}");
    assert!(s.set_slider(slider, 5., None));
    let v = s.construction().objects().find(|o| o.name == "v").expect("v");
    assert_eq!(v.value, GeoValue::Undefined);
    let row = put(&mut s, "Tangentvektor(r, 5)");
    assert!(code(&row).is_some(), "{row:?}");
}

#[test]
fn tangentvektor_works_in_space() {
    for definition in ["r(t) := [t, t^2, 3t]", "P(t) := (t, t^2, 3t)"] {
        let mut s = with(Space, definition);
        let f = &definition[..1];
        assert_eq!(value(&mut s, &format!("Tangentvektor({f}, 2)")), "[1, 4, 3]", "{definition}");
        let [from, to] = arrow3(&mut s, &format!("v := Tangentvektor({f}, 2)"));
        assert_eq!((from, to), ([2.0, 4.0, 6.0], [3.0, 8.0, 9.0]), "{definition}");
    }
}

#[test]
fn tangentvektor_needs_a_curve() {
    let mut s = session_on(Plane);
    put(&mut s, "f(x) := x^2");
    put(&mut s, "A := (1, 2)");
    for text in ["Tangentvektor(f, 2)", "Tangentvektor(A, 2)", "Tangentvektor((1, 2), 2)"] {
        let row = put(&mut s, text);
        assert_eq!(code(&row), Some("cas.tangentCurve"), "{text}: {row:?}");
    }
}

#[test]
fn a_value_of_a_vector_function_is_drawn_as_a_position_vector() {
    let mut s = with(Plane, "r(t) := [t^2, 2t]");
    let [from, to] = arrow(&mut s, "r(3)");
    assert!(close(from, [0.0, 0.0]) && close(to, [9.0, 6.0]), "{from:?} {to:?}");

    let mut s = with(Space, "r(t) := [t, t^2, 3t]");
    let [from, to] = arrow3(&mut s, "r(2)");
    assert_eq!((from, to), ([0.0, 0.0, 0.0], [2.0, 4.0, 6.0]));
}

/// Raden som eier punktet: nederst i loggen.
fn last(s: &Session) -> CasRowDto {
    s.cas_rows().pop().expect("en rad")
}

fn point_of(s: &Session, row: &CasRowDto) -> (u64, [f64; 2]) {
    let object = row.object.unwrap_or_else(|| panic!("ikke noe objekt: {row:?}"));
    let found = s.construction().objects().find(|o| o.id.0 == object).expect("punktet");
    let GeoValue::Point(p) = found.value else { panic!("{found:?}") };
    (object, [p.x, p.y])
}

/// Er punktet på kurven `(t^2, 2t)`?
fn on_parabola([x, y]: [f64; 2]) -> bool {
    (x - (y / 2.0).powi(2)).abs() < 1e-6
}

fn click(s: &mut Session, x: f64, y: f64) -> skolecas_api::ToolResult {
    s.tool_click(&ToolClick {
        tool: "point".into(),
        view: "graphics".into(),
        x,
        y,
        units_per_px: 0.03,
        object: None,
        x_range: Some([view().xmin, view().xmax]),
    })
}

/// Lagre og åpne igjen på samme flate.
fn reopened(s: &mut Session, surface: SurfaceKind) -> Session {
    let saved = to_bytes(&s.to_document().unwrap()).unwrap();
    let mut loaded = session_on(surface);
    loaded.load_document(&from_bytes(&saved).unwrap()).unwrap();
    loaded.set_surface(surface);
    loaded
}

#[test]
fn punkt_of_a_curve_is_a_point_that_moves_along_it() {
    for (definition, typed) in [
        ("r(t) := [t^2, 2t]", "Punkt(r)"),
        ("P(t) := (t^2, 2t)", "Punkt(P)"),
        ("c := Kurve(t^2, 2t, t, -5, 5)", "Punkt(c)"),
        ("r(t) := [t^2, 2t]", "A := Punkt(r)"),
    ] {
        let mut s = with(Plane, definition);
        let row = put(&mut s, typed);
        assert_eq!(code(&row), None, "{typed}: {row:?}");
        // Raden skrives med glideren den har fått, og glideren heter det samme som i teksten.
        let f = &typed[typed.len() - 2..typed.len() - 1];
        assert!(row.input.ends_with(&format!("Punkt({f}(a))")), "{typed}: {}", row.input);
        let [slider] = row.row_sliders.as_slice() else { panic!("{typed}: {row:?}") };
        assert_eq!(slider.name, "a", "{typed}");
        let (point, at) = point_of(&s, &row);
        assert!(on_parabola(at), "{typed}: {at:?}");
        // Dratt til siden for kurven: punktet blir liggende på den, nærmest pekeren.
        assert!(s.move_point(point, 4.2, 3.9, 0.01, Some(1)), "{typed}");
        let moved = last(&s);
        let (_, at) = point_of(&s, &moved);
        assert!(on_parabola(at) && (at[1] - 4.0).abs() < 0.2, "{typed}: {at:?}");
        assert!((moved.row_sliders[0].slider.value - 2.0).abs() < 0.1, "{typed}: {moved:?}");
        // Glideren flytter det også.
        assert!(s.set_slider(moved.row_sliders[0].id, 1.0, None), "{typed}");
        assert!(close(point_of(&s, &last(&s)).1, [1.0, 2.0]), "{typed}");
    }
}

#[test]
fn the_slider_of_a_curve_point_stays_in_the_domain() {
    let mut s = with(Plane, "r(t) := [t^2, 2t], 0 <= t <= 3");
    let row = put(&mut s, "Punkt(r)");
    let slider = row.row_sliders[0].slider;
    assert_eq!((slider.min, slider.max), (0.0, 3.0), "{row:?}");
    let (point, _) = point_of(&s, &row);
    assert!(s.move_point(point, 40.0, 40.0, 0.01, Some(1)));
    assert!(close(point_of(&s, &last(&s)).1, [9.0, 6.0]), "{:?}", last(&s));
    assert!(s.move_point(point, -5.0, -40.0, 0.01, Some(2)));
    assert!(close(point_of(&s, &last(&s)).1, [0.0, 0.0]), "{:?}", last(&s));

    let mut loaded = reopened(&mut s, Plane);
    let row = last(&loaded);
    let (point, _) = point_of(&loaded, &row);
    assert!(loaded.move_point(point, 4.0, 4.0, 0.01, Some(3)), "gjenåpnet");
    assert!((point_of(&loaded, &last(&loaded)).1[1] - 4.0).abs() < 0.1);
}

#[test]
fn the_point_tool_on_a_curve_writes_a_curve_point_with_a_slider() {
    for (definition, f) in [("r(t) := [t^2, 2t]", "r"), ("P(t) := (t^2, 2t)", "P")] {
        let mut s = with(Plane, definition);
        let before = s.cas_rows().len();
        let result = click(&mut s, 4.0, 4.0);
        assert_eq!(result.status, ToolStatus::Created, "{definition}: {result:?}");
        assert_eq!(s.cas_rows().len(), before + 1, "{definition}: {:?}", s.cas_rows());
        let row = last(&s);
        assert_eq!(row.input, format!("A := Punkt({f}(a))"), "{definition}");
        assert_eq!(result.created, vec![row.object.expect("punktet")], "{definition}");
        let (_, at) = point_of(&s, &row);
        assert!(close(at, [4.0, 4.0]), "{definition}: {at:?}");
        // Et nytt klikk får sin egen glider og sitt eget punkt.
        click(&mut s, 1.0, -2.0);
        let second = last(&s);
        assert_eq!(second.input, format!("B := Punkt({f}(b))"), "{definition}");
        assert!(close(point_of(&s, &second).1, [1.0, -2.0]), "{definition}");
        // Ett angresteg per klikk.
        assert!(s.undo());
        assert_eq!(s.cas_rows().len(), before + 1, "{definition}");
    }
}

#[test]
fn a_curve_point_works_in_space() {
    let mut s = with(Space, "r(t) := [t, 2t, t], 0 <= t <= 3");
    let row = put(&mut s, "Punkt(r)");
    assert_eq!(code(&row), None, "{row:?}");
    let [slider] = row.row_sliders.as_slice() else { panic!("{row:?}") };
    let object = row.object.expect("punktet");
    assert!(s.move_point3(object, [2.0, 4.0, 2.0], 0.01, Some(1)));
    let moved = last(&s);
    assert!((moved.row_sliders[0].slider.value - 2.0).abs() < 0.02, "{moved:?}");
    // Piltastene flytter det også.
    assert!(s.nudge_point(object, [-1.0, -2.0, -1.0], 0.01));
    assert!((last(&s).row_sliders[0].slider.value - 1.0).abs() < 0.02, "{:?}", last(&s));
    assert!(s.set_slider(slider.id, 1.0, None));
    assert_eq!(drawn_as(&mut s, "Punkt(r(3))"), ObjectKind::Point3);
}

#[test]
fn the_point_tool_on_a_space_curve_writes_a_curve_point() {
    let mut s = with(Space, "r(t) := [t, 2t, t], 0 <= t <= 3");
    let result = s.space_tool_click(&SpaceToolClick {
        tool: "point".into(),
        object: Some(id(&s, "r")),
        ground: Some([5.0, 5.0]),
        units_per_px: 0.03,
    });
    assert_eq!(result.status, ToolStatus::Created, "{result:?}");
    let row = last(&s);
    assert_eq!(row.input, "A := Punkt(r(a))", "{row:?}");
    assert_eq!(result.created, vec![row.object.expect("punktet")]);
    assert!(s.undo());
    assert_eq!(s.cas_rows().len(), 1);
}

/// En plankurve har ikke noe punkt i rommet: raden blir stående som skrevet, og feilen nevner
/// ikke noen skjult glider.
#[test]
fn a_plane_curve_gets_no_curve_point_in_space() {
    let mut s = session_on(Space);
    put(&mut s, "r(t) := [t^2, 2t]");
    let row = put(&mut s, "Punkt(r)");
    assert_eq!(row.input, "Punkt(r)", "{row:?}");
    assert!(row.row_sliders.is_empty() && !format!("{row:?}").contains("_r"), "{row:?}");
}

#[test]
fn a_curve_written_as_arithmetic_is_drawn() {
    for (definition, at_two) in [
        ("r(t) := (1, 2) + t*[3, 1]", "(7, 4)"),
        ("r(t) := [1, 2] + t*[3, 1]", "[7, 4]"),
        ("r(t) := (1, 2) + [3, 1]*t", "(7, 4)"),
    ] {
        let mut s = with(Plane, definition);
        let object = s.construction().objects().find(|o| o.name == "r").expect("r");
        assert_eq!(object.kind, ObjectKind::Curve, "{definition}");
        let points = drawn(&s, "r");
        for [x, y] in &points {
            assert!((x - 1.0 - 3.0 * (y - 2.0)).abs() < 1e-6, "{definition}: ({x}, {y})");
        }
        assert_eq!(value(&mut s, "r(2)"), at_two, "{definition}");
        assert_eq!(value(&mut s, "r'(t)"), "[3, 1]", "{definition}");
        assert_eq!(value(&mut s, "Tangentvektor(r, 2)"), "[3, 1]", "{definition}");
        let mut loaded = reopened(&mut s, Plane);
        assert_eq!(drawn(&loaded, "r"), points, "{definition}: gjenåpnet");
        assert_eq!(value(&mut loaded, "r(2)"), at_two, "{definition}: gjenåpnet");
    }
    let s = with(Plane, "r(t) := (1, 2) + t*[3, 1], 0 <= t <= 2");
    let points = drawn(&s, "r");
    assert!(close(points[0], [1.0, 2.0]) && close(points[points.len() - 1], [7.0, 4.0]));
}

#[test]
fn a_curve_written_with_a_named_point_follows_it() {
    let mut s = session_on(Plane);
    put(&mut s, "A := (1, 2)");
    put(&mut s, "r(t) := A + t*[3, 1], 0 <= t <= 1");
    let points = drawn(&s, "r");
    assert!(close(points[0], [1.0, 2.0]), "{points:?}");
    let a = id(&s, "A");
    assert!(s.move_point(a, 0.0, 0.0, 0.01, Some(1)));
    let points = drawn(&s, "r");
    assert!(close(points[0], [0.0, 0.0]) && close(points[points.len() - 1], [3.0, 1.0]));
}

#[test]
fn a_space_curve_written_as_arithmetic_is_drawn() {
    for definition in ["r(t) := (1, 2, 3) + t*[1, 1, 1]", "r(t) := [1, 2, 3] + t*[1, 1, 1]"] {
        let mut s = with(Space, definition);
        let object = s.construction().objects().find(|o| o.name == "r").expect("r");
        assert_eq!(object.kind, ObjectKind::Curve3, "{definition}");
        for [x, y, z] in drawn3(&s, "r") {
            assert!((y - x - 1.0).abs() < 1e-4 && (z - x - 2.0).abs() < 1e-4, "({x}, {y}, {z})");
        }
        assert_eq!(value(&mut s, "Tangentvektor(r, 2)"), "[1, 1, 1]", "{definition}");
    }
}

/// En tallfunksjon og en vanlig figur tegnes som før.
#[test]
fn ordinary_functions_are_not_turned_into_curves() {
    let s = with(Plane, "f(t) := 2t + 1");
    let f = s.construction().objects().find(|o| o.name == "f").expect("f");
    assert_eq!(f.kind, ObjectKind::Function);
    let items = s.draw_list("graphics", &view()).items;
    assert!(items.iter().any(|i| matches!(i, DrawItem::Polyline { object: Some(_), .. })));
}

/// Kanttilfellene rundt glideren til et punkt på en kurve: bokstaven, åpne ender, en kurve med en
/// global glider, og rader som ikke skal skrives om.
#[test]
fn the_curve_point_keeps_clear_of_other_names_and_open_ends() {
    let mut s = session_on(Plane);
    put(&mut s, "a := 2");
    put(&mut s, "r(t) := [a*t, t^2], 2 < t < 4");
    let row = put(&mut s, "Punkt(r)");
    assert_eq!(row.input, "Punkt(r(b))", "{row:?}");
    let slider = row.row_sliders[0].slider;
    assert_eq!((slider.min, slider.max, slider.value), (2.0, 4.0, 3.0), "{row:?}");
    let (point, at) = point_of(&s, &row);
    assert!(close(at, [6.0, 9.0]), "{at:?}");
    // Forbi en åpen ende: punktet blir stående like innenfor.
    assert!(s.move_point(point, 0.0, 0.0, 0.01, Some(1)));
    let [x, y] = point_of(&s, &last(&s)).1;
    assert!((x - 4.0).abs() < 0.05 && (y - 4.0).abs() < 0.1, "{x} {y}");
    // En tallfunksjon og et vanlig punkt skrives ikke om.
    put(&mut s, "f(x) := x^2");
    for text in ["Punkt(f)", "Punkt([1, 2])", "Punkt(r(3))", "Punkt(q)"] {
        assert_eq!(put(&mut s, text).input, text);
    }
}

#[test]
fn a_tangent_vector_of_a_curve_written_with_a_point_follows_it() {
    let mut s = session_on(Plane);
    put(&mut s, "A := (1, 2)");
    put(&mut s, "r(t) := A + t*[3, 1]");
    let [from, to] = arrow(&mut s, "v := Tangentvektor(r, 1)");
    assert!(close(from, [4.0, 3.0]) && close(to, [7.0, 4.0]), "{from:?} {to:?}");
    let a = id(&s, "A");
    assert!(s.move_point(a, 0.0, 0.0, 0.01, Some(1)));
    let points = drawn(&s, "v");
    assert!(close(points[0], [3.0, 1.0]) && close(points[1], [6.0, 2.0]), "{points:?}");
}

#[test]
fn a_tangent_vector_survives_save_and_reopen() {
    let mut s = with(Plane, "r(t) := [t^2, 2t]");
    let points = arrow(&mut s, "v := Tangentvektor(r, 2)");
    let loaded = reopened(&mut s, Plane);
    let again = drawn(&loaded, "v");
    assert_eq!([again[0], again[1]], points);
}

/// Redigering og sletting etter at punktet er laget: glideren står med samme bokstav, og går med
/// raden.
#[test]
fn a_curve_point_row_can_be_rewritten_and_deleted() {
    let mut s = with(Plane, "r(t) := [t^2, 2t]");
    put(&mut s, "A := Punkt(r)");
    let objects = s.construction().objects().count();
    for text in ["A := Punkt(r)", "A := Punkt(r(a))"] {
        let CasResult::Ok { row } = s.cas_eval(2, text, CasMode::Exact) else { panic!("{text}") };
        assert_eq!(row.input, "A := Punkt(r(a))", "{text}");
        assert_eq!(row.row_sliders.len(), 1, "{text}: {row:?}");
        assert_eq!(s.construction().objects().count(), objects, "{text}");
    }
    assert!(s.cas_delete(2));
    let left: Vec<String> = s.construction().objects().map(|o| o.name.clone()).collect();
    assert_eq!(left, ["r"]);
}

/// Skrives kurven om etter at punktet er laget, ligger punktet på den nye kurven og kan dras.
/// Gliderens grenser er de fra da punktet ble laget (`docs/gjenstar.md`, B27).
#[test]
fn a_curve_point_follows_a_rewritten_curve() {
    let mut s = with(Plane, "r(t) := [t^2, 2t], 0 <= t <= 3");
    put(&mut s, "A := Punkt(r)");
    let rewritten = s.cas_eval(1, "r(t) := [t, t + 1], 0 <= t <= 8", CasMode::Exact);
    assert!(matches!(rewritten, CasResult::Ok { .. }), "{rewritten:?}");
    let row = last(&s);
    let (point, at) = point_of(&s, &row);
    assert!(close(at, [1.0, 2.0]), "{at:?}");
    assert!(s.move_point(point, 2.0, 3.0, 0.01, Some(1)));
    assert!(close(point_of(&s, &last(&s)).1, [2.0, 3.0]), "{:?}", last(&s));
    assert_eq!(last(&s).row_sliders[0].slider.max, 3.0);
}
