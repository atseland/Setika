//! B27, grafikkdelen: `Tangentvektor` som pil i kurvepunktet (F), `r(3)` som posisjonsvektor (G2),
//! punktet som flyttes langs kurven (G3) og kurven skrevet som regnestykke.

use setika_api::SurfaceKind::{Plane, Space};
use setika_api::{
    CasMode, CasResult, CasRowDto, DrawItem, Session, SpaceToolClick, SurfaceKind, ToolClick,
    ToolStatus,
};
use setika_doc::{from_bytes, to_bytes};
use setika_geo::{GeoValue, ObjectKind, Sliders};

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
        assert_eq!(value(&mut s, "Lengde(v)"), "2*sqrt(5)", "{definition}");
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

/// E88: et punkt som ikke er laget med `Punkt(r…)`, har ingen parameter. Meldingen sier at
/// tangentvektoren trenger parameterverdien.
#[test]
fn tangentvektor_at_a_point_without_a_parameter_asks_for_the_parameter() {
    for space in [Plane, Space] {
        let (curve, point) = match space {
            Plane => ("r(t) := (t, t^2)", "B := (1, 1)"),
            Space => ("r(t) := (t, t^2, t)", "B := (1, 1, 1)"),
        };
        let mut s = session_on(space);
        put(&mut s, curve);
        put(&mut s, point);
        put(&mut s, "P(t) := (t, 2t)");
        put(&mut s, "A := P(2)");
        for text in ["Tangentvektor(r, B)", "Tangentvektor(r, A)", "Tangentvektor(r, (1, 1))"] {
            let row = put(&mut s, text);
            assert_eq!(code(&row), Some("cas.tangentAtPoint"), "{text}: {row:?}");
        }
        // Med parameterverdien og med et punkt fra `Punkt(r)` virker den fortsatt.
        assert!(code(&put(&mut s, "Tangentvektor(r, 2)")).is_none());
        put(&mut s, "D := Punkt(r)");
        let row = put(&mut s, "Tangentvektor(r, D)");
        assert!(code(&row).is_none(), "{row:?}");
    }
}

/// E88 (V1): `C := r(2)` for en kurve på punktform er punktet på kurven ved parameteren 2, så
/// `Tangentvektor(r, C)` bruker den, også når 2 endres.
#[test]
fn a_value_of_a_point_curve_is_a_point_with_its_parameter() {
    for (space, curve, at_two, at_three) in [
        (Plane, "r(t) := (t, t^2)", "[1, 4]", "[1, 6]"),
        (Space, "r(t) := (t, t^2, t)", "[1, 4, 1]", "[1, 6, 1]"),
    ] {
        let mut s = session_on(space);
        put(&mut s, curve);
        put(&mut s, "C := r(2)");
        assert_eq!(value(&mut s, "Tangentvektor(r, C)"), at_two, "{curve}");
        s.cas_eval(2, "C := r(3)", CasMode::Exact);
        assert_eq!(value(&mut s, "Tangentvektor(r, C)"), at_three, "{curve}");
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

fn click(s: &mut Session, x: f64, y: f64) -> setika_api::ToolResult {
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

/// #10, D363: navnet verktøyet skriver inn i raden (`A := Punkt(r(a))`), er motorens og viker for et
/// navn eleven skriver. Raden følger punktet, som fortsatt kan dras, i ett angresteg, også etter
/// lagring og åpning. Skriver eleven raden selv, er navnet elevens.
#[test]
fn the_name_of_a_clicked_curve_point_gives_way_to_the_pupil() {
    let mut s = with(Plane, "r(t) := [t^2, 2t]");
    assert_eq!(click(&mut s, 4.0, 4.0).status, ToolStatus::Created);
    let mut loaded = reopened(&mut s, Plane);
    for s in [&mut s, &mut loaded] {
        let r = put(s, "A := (5, 5)");
        assert_eq!(code(&r), None, "{r:?}");
        let inputs: Vec<String> = s.cas_rows().into_iter().map(|r| r.input).collect();
        assert_eq!(inputs, ["r(t) := [t^2, 2t]", "B := Punkt(r(a))", "A := (5, 5)"]);
        let row = s.cas_rows().swap_remove(1);
        let (point, _) = point_of(s, &row);
        assert!(s.move_point(point, 1.0, 2.0, 0.01, Some(2)));
        assert!(close(point_of(s, &s.cas_rows()[1]).1, [1.0, 2.0]));
        assert!(s.undo() && s.undo());
        let inputs: Vec<String> = s.cas_rows().into_iter().map(|r| r.input).collect();
        assert_eq!(inputs, ["r(t) := [t^2, 2t]", "A := Punkt(r(a))"]);
    }
    // Rommet: samme verktøy, samme regel.
    let mut s = with(Space, "r(t) := [t, 2t, t], 0 <= t <= 3");
    let clicked = s.space_tool_click(&SpaceToolClick {
        tool: "point".into(),
        object: Some(id(&s, "r")),
        ground: Some([5.0, 5.0]),
        units_per_px: 0.03,
    });
    assert_eq!(clicked.status, ToolStatus::Created, "{clicked:?}");
    let r = put(&mut s, "A := (5, 5, 5)");
    assert_eq!(code(&r), None, "{r:?}");
    assert_eq!(s.cas_rows()[1].input, "B := Punkt(r(a))");
    // Skrevet av eleven: navnet er elevens og nektes.
    let mut s = with(Plane, "r(t) := [t^2, 2t]");
    put(&mut s, "A := Punkt(r)");
    assert_eq!(code(&put(&mut s, "A := (5, 5)")), Some("cas.alreadyDefined"));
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
    assert_eq!((slider.min, slider.max, slider.value), (2.01, 3.99, 3.0), "{row:?}");
    let (point, at) = point_of(&s, &row);
    assert!(close(at, [6.0, 9.0]), "{at:?}");
    // Forbi en åpen ende: punktet blir stående like innenfor.
    assert!(s.move_point(point, 0.0, 0.0, 0.01, Some(1)));
    let [x, y] = point_of(&s, &last(&s)).1;
    assert!((x - 4.0).abs() < 0.05 && (y - 4.0).abs() < 0.1, "{x} {y}");
    // Et vanlig punkt skrives ikke om; en tallfunksjon er en graf, og punktet settes på den (E21 (2)).
    put(&mut s, "f(x) := x^2");
    for text in ["Punkt([1, 2])", "Punkt(r(3))", "Punkt(q)"] {
        assert_eq!(put(&mut s, text).input, text);
    }
    assert_eq!(put(&mut s, "Punkt(f)").input, "PunktPå(f, 0)");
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

/// Skrives kurven om etter at punktet er laget, ligger punktet på den nye kurven og kan dras, og
/// gliderens grenser følger den nye definisjonsmengden.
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
    assert_eq!(last(&s).row_sliders[0].slider.max, 8.0);
}

/// Raden `text` med grafikken på, så tallet blir en synlig glider.
fn shown(s: &mut Session, text: &str) -> u64 {
    put(s, text);
    s.cas_show(s.cas_rows().len(), true);
    id(s, text.split_once(" := ").expect(text).0)
}

/// F1: en synlig glider med samme navn som parameteren fryser ikke kurven, og kurven følger
/// tallene den nevner.
#[test]
fn a_curve_written_as_arithmetic_keeps_its_parameter_and_follows_sliders() {
    for (surface, definition, kind, before, after) in [
        (Plane, "r(t) := (1, 2) + t*[k, 1]", ObjectKind::Curve, "(4, 5)", "(7, 5)"),
        (Space, "r(t) := (1, 2, 3) + t*[k, 1, 1]", ObjectKind::Curve3, "(4, 5, 6)", "(7, 5, 6)"),
    ] {
        let mut s = session_on(surface);
        shown(&mut s, "t := 2");
        let k = shown(&mut s, "k := 1");
        let row = put(&mut s, definition);
        assert_eq!(code(&row), None, "{definition}: {row:?}");
        let object = s.construction().objects().find(|o| o.name == "r").expect(definition);
        assert_eq!(object.kind, kind, "{definition}");
        assert_eq!(value(&mut s, "Punkt(r(3))"), before, "{definition}");
        assert!(s.set_slider(k, 2.0, None));
        assert_eq!(value(&mut s, "Punkt(r(3))"), after, "{definition}");
        // Selve tegningen: x = 1 + 2t og y = 2 + t, så linjen følger `k` og er ikke ett punkt.
        let points: Vec<[f64; 2]> = if surface == Space {
            drawn3(&s, "r").iter().map(|p| [f64::from(p[0]), f64::from(p[1])]).collect()
        } else {
            drawn(&s, "r")
        };
        for [x, y] in &points {
            assert!((x - 1.0 - 2.0 * (y - 2.0)).abs() < 1e-4, "{definition}: ({x}, {y})");
        }
        assert!(points.iter().any(|p| (p[1] - points[0][1]).abs() > 1.0), "{definition}");
    }
}

/// F2: glideren kan ikke flyttes til en åpen ende, der punktet ikke finnes.
#[test]
fn the_slider_of_a_curve_point_stays_inside_open_ends() {
    for (domain, from, to) in [("2 < t < 4", 2.0, 4.0), ("0 < t < 0.01", 0.0, 0.01)] {
        let mut s = with(Plane, &format!("r(t) := [t, t^2], {domain}"));
        let row = put(&mut s, "A := Punkt(r)");
        let slider = row.row_sliders[0].id;
        for end in [from, to] {
            assert!(s.set_slider(slider, end, None));
            let [x, _] = point_of(&s, &last(&s)).1;
            assert!(x > from && x < to, "{domain}: {x}");
        }
    }
}

/// F3: intervallet til kurven endres etter at punktet er laget.
#[test]
fn the_slider_of_a_curve_point_follows_a_changed_domain() {
    let mut s = with(Plane, "r(t) := [t, t^2], 0 <= t <= 3");
    put(&mut s, "A := Punkt(r)");
    s.cas_eval(1, "r(t) := [t, t^2], 5 <= t <= 8", CasMode::Exact);
    let row = last(&s);
    let slider = row.row_sliders[0].slider;
    assert_eq!((slider.min, slider.max, slider.value), (5.0, 8.0, 5.0), "{row:?}");
    let (point, at) = point_of(&s, &row);
    assert!(close(at, [5.0, 25.0]), "{at:?}");
    assert!(s.move_point(point, 7.0, 49.0, 0.01, Some(1)));
    assert!(close(point_of(&s, &last(&s)).1, [7.0, 49.0]), "{:?}", last(&s));

    // Grensen er en synlig glider eller et tall som skrives om.
    let mut s = session_on(Plane);
    let b = shown(&mut s, "b := 3");
    put(&mut s, "r(t) := [t, t^2], 0 <= t <= b");
    put(&mut s, "A := Punkt(r)");
    let limits = |s: &Session| {
        let slider = last(s).row_sliders[0].slider;
        (slider.max, slider.value)
    };
    assert_eq!(limits(&s), (3.0, 1.0));
    assert!(s.set_slider(b, 0.5, None));
    assert_eq!(limits(&s), (0.5, 0.5));
    s.cas_eval(1, "b := 4", CasMode::Exact);
    assert_eq!(limits(&s).0, 4.0);
}

/// F4: `Tangentvektor(r, A)` bruker parameteren til punktet `A` på kurven, så pilen følger når `A`
/// dras.
#[test]
fn a_tangent_vector_at_a_curve_point_follows_the_point() {
    for (definition, f) in [("r(t) := [t^2, 2t]", "r"), ("P(t) := (t^2, 2t)", "P")] {
        let mut s = with(Plane, definition);
        put(&mut s, "A := Punkt(r)".replace('r', f).as_str());
        let answer = value(&mut s, &format!("Tangentvektor({f}, A)"));
        assert_eq!(answer, "[2*a, 2]", "{definition}");
        let [from, to] = arrow(&mut s, &format!("v := Tangentvektor({f}, A)"));
        assert!(close(from, [1.0, 2.0]) && close(to, [3.0, 4.0]), "{definition}: {from:?} {to:?}");
        let a = id(&s, "A");
        assert!(s.move_point(a, 4.0, 4.0, 0.01, Some(1)), "{definition}");
        let points = drawn(&s, "v");
        assert!(close(points[0], [4.0, 4.0]) && close(points[1], [8.0, 6.0]), "{points:?}");

        let mut loaded = reopened(&mut s, Plane);
        let a = id(&loaded, "A");
        assert!(loaded.move_point(a, 1.0, -2.0, 0.01, Some(2)), "gjenåpnet");
        let points = drawn(&loaded, "v");
        assert!(close(points[0], [1.0, -2.0]) && close(points[1], [-1.0, 0.0]), "{points:?}");
    }
    // Punktet fra punktverktøyet, med en global `a` definert etterpå.
    let mut s = with(Plane, "r(t) := [t^2, 2t]");
    click(&mut s, 4.0, 4.0);
    put(&mut s, "a := 7");
    assert_eq!(value(&mut s, "Tangentvektor(r, A)"), "[2*a, 2]");
    let [from, to] = arrow(&mut s, "v := Tangentvektor(r, A)");
    assert!(close(from, [4.0, 4.0]) && close(to, [8.0, 6.0]), "{from:?} {to:?}");
}

#[test]
fn a_tangent_vector_at_a_space_curve_point_follows_the_point() {
    let mut s = with(Space, "r(t) := [t, t^2, 3t], 0 <= t <= 3");
    put(&mut s, "A := Punkt(r)");
    let [from, to] = arrow3(&mut s, "v := Tangentvektor(r, A)");
    assert_eq!((from, to), ([1.0, 1.0, 3.0], [2.0, 3.0, 6.0]));
    assert!(s.move_point3(id(&s, "A"), [2.0, 4.0, 6.0], 0.01, Some(1)));
    let points = drawn3(&s, "v");
    assert_eq!((points[0], points[1]), ([2.0, 4.0, 6.0], [3.0, 8.0, 9.0]));
}

/// P25 (1): en skjult kurverad er fortsatt en funksjon i dokumentet (D357), så punktet på den har
/// parameteren sin. Pilen fra `Tangentvektor(r, A)` står og følger `A` mens kurven er skjult, og
/// når den vises igjen. Etter G4 leste punktraden `Punkt(r(a))` `r(a)` som ingen funksjon når `r`
/// ikke var noe objekt, og pilen forsvant og «Bruk verdiene» ga «Mente du r*(a)?».
#[test]
fn a_tangent_vector_survives_a_hidden_curve() {
    let cases = [
        (Plane, "r(t) := [t^2, 2t]"),
        (Plane, "P(t) := (t^2, 2t)"),
        (Space, "r(t) := [t, t^2, 3t], 0 <= t <= 3"),
        (Space, "P(t) := (t, t^2, 3t), 0 <= t <= 3"),
    ];
    for (surface, definition) in cases {
        let f = &definition[..1];
        let mut s = with(surface, definition);
        put(&mut s, &format!("A := Punkt({f})"));
        put(&mut s, &format!("v := Tangentvektor({f}, A)"));
        // Fra og til i parameteren 1 og 2, i planet eller i rommet.
        let arrow = |s: &Session| -> Vec<f64> {
            match surface {
                Plane => drawn(s, "v")[..2].iter().flatten().copied().collect(),
                Space => drawn3(s, "v")[..2].iter().flatten().map(|&v| f64::from(v)).collect(),
            }
        };
        let (one, two): (Vec<f64>, Vec<f64>) = match surface {
            Plane => (vec![1., 2., 3., 4.], vec![4., 4., 8., 6.]),
            Space => (vec![1., 1., 3., 2., 3., 6.], vec![2., 4., 6., 3., 8., 9.]),
        };
        let near = |a: &[f64], b: &[f64]| a.iter().zip(b).all(|(x, y)| (x - y).abs() < 1e-6);
        let tangent = |s: &Session| s.cas_rows()[2].clone();
        assert!(near(&arrow(&s), &one), "{definition}: {:?}", arrow(&s));

        s.cas_show(1, false);
        let row = tangent(&s);
        assert!(row.shown && code(&row).is_none(), "{definition}, skjult kurve: {row:?}");
        assert!(near(&arrow(&s), &one), "{definition}, skjult kurve: {:?}", arrow(&s));
        // «Bruk verdiene» leser punktraden på samme måte.
        let used = s.cas_use_values(2);
        assert!(used.as_ref().is_ok_and(|t| t.starts_with("Bytt(A; ")), "{definition}: {used:?}");
        let a = id(&s, "A");
        let moved = match surface {
            Plane => s.move_point(a, 4.0, 4.0, 0.01, Some(1)),
            Space => s.move_point3(a, [2.0, 4.0, 6.0], 0.01, Some(1)),
        };
        assert!(moved, "{definition}: A dras ikke med skjult kurve");
        assert!(near(&arrow(&s), &two), "{definition}, dratt: {:?}", arrow(&s));

        s.cas_show(1, true);
        let row = tangent(&s);
        assert!(row.shown && code(&row).is_none(), "{definition}, vist igjen: {row:?}");
        assert!(near(&arrow(&s), &two), "{definition}, vist igjen: {:?}", arrow(&s));
    }
}

/// E167: en punktrad som skrives om mens kurven er skjult, mister glideren den ikke lenger bruker,
/// som når kurven vises.
#[test]
fn a_rewritten_curve_point_drops_its_slider_while_the_curve_is_hidden() {
    let mut s = with(Plane, "r(t) := (cos(t), sin(t))");
    put(&mut s, "A := Punkt(r)");
    s.cas_show(1, false);
    let row = s.cas_eval(2, "A := Punkt(r(2))", CasMode::Exact);
    assert!(matches!(row, CasResult::Ok { .. }), "{row:?}");
    let names: Vec<String> = s.construction().objects().map(|o| o.name.clone()).collect();
    assert_eq!(names, ["A"]);
    assert!(s.cas_rows()[1].row_sliders.is_empty());
}

/// Bare et punkt på den samme kurven gir parameteren sin, og radglideren er ellers isolert.
#[test]
fn a_tangent_vector_needs_a_point_on_its_own_curve() {
    let mut s = with(Plane, "r(t) := [t^2, 2t]");
    put(&mut s, "q(t) := [t, t]");
    put(&mut s, "A := Punkt(q)");
    put(&mut s, "B := (1, 2)");
    for text in ["Tangentvektor(r, A)", "Tangentvektor(r, B)"] {
        let row = put(&mut s, text);
        assert!(code(&row).is_some() && row.object.is_none(), "{text}: {row:?}");
    }
}

#[test]
fn deleting_the_point_behind_a_tangent_vector_takes_the_arrow_along() {
    let mut s = with(Plane, "r(t) := [t^2, 2t]");
    put(&mut s, "A := Punkt(r)");
    put(&mut s, "v := Tangentvektor(r, A)");
    let report = s.cas_delete_reporting(2).expect("raden");
    assert_eq!(report.dependents, ["v"]);
    let left: Vec<String> = s.construction().objects().map(|o| o.name.clone()).collect();
    assert_eq!(left, ["r"]);
    assert_eq!(s.cas_rows().len(), 1, "{:?}", s.cas_rows());
    assert!(s.undo());
    let a = id(&s, "A");
    assert!(s.move_point(a, 4.0, 4.0, 0.01, Some(1)));
    assert!(close(drawn(&s, "v")[0], [4.0, 4.0]));
}

/// Skrives punktraden om til noe annet enn et punkt på kurven, blir pilen ikke stående igjen på den
/// gamle glideren.
#[test]
fn a_rewritten_point_takes_the_arrow_off_the_old_slider() {
    let mut s = with(Plane, "r(t) := [t^2, 2t]");
    put(&mut s, "A := Punkt(r)");
    put(&mut s, "v := Tangentvektor(r, A)");
    s.cas_eval(2, "A := (1, 1)", CasMode::Exact);
    let left: Vec<String> = s.construction().objects().map(|o| o.name.clone()).collect();
    assert_eq!(left, ["r", "A"], "{:?}", s.cas_rows());
    assert!(last(&s).object.is_none() && code(&last(&s)).is_some(), "{:?}", last(&s));
    assert!(s.cas_rows()[1].row_sliders.is_empty(), "{:?}", s.cas_rows()[1]);
}

/// Bare et kurvepunkt kan dras. Et punkt som ellers følger en radglider, står låst, også når raden
/// gjenbruker glideren fra før eller siden.
#[test]
fn only_a_curve_point_is_dragged_by_its_row_slider() {
    let mut s = session_on(Plane);
    let b = shown(&mut s, "b := 3");
    put(&mut s, "r(t) := [t, 2t], 0 <= t <= b");
    put(&mut s, "A := Punkt([a, 2])");
    let row = s.cas_show_with(3, true, Sliders::Create);
    assert!(matches!(row, CasResult::Ok { .. }), "{row:?}");
    let moves = |s: &mut Session| {
        let (point, _) = point_of(s, &last(s));
        s.move_point(point, 2.0, 4.0, 0.01, Some(1))
    };
    assert_eq!(last(&s).row_sliders.len(), 1, "{:?}", last(&s));
    assert!(!moves(&mut s), "{:?}", last(&s));

    s.cas_eval(3, "A := Punkt(r)", CasMode::Exact);
    assert!(moves(&mut s), "{:?}", last(&s));
    // Grensene flyttes, og punktet kan fortsatt dras, også etter lagring.
    assert!(s.set_slider(b, 5.0, None));
    assert!(moves(&mut s), "{:?}", last(&s));
    assert!(moves(&mut reopened(&mut s, Plane)), "gjenåpnet");

    s.cas_eval(3, "A := Punkt([a, 2])", CasMode::Exact);
    assert!(!moves(&mut s), "{:?}", last(&s));
}

fn at(s: &Session, name: &str) -> setika_geo::Point2 {
    let id = s.construction().find(name).unwrap_or_else(|| panic!("{name}"));
    s.construction().value(id).and_then(GeoValue::as_point).unwrap_or_else(|| panic!("{name}"))
}

/// E21 (2): `Punkt(c)` på en bane i planet blir `PunktPå(c, 0)`, og et punkt på en implisitt
/// kurve settes med `PunktPå`, med punktverktøyet og dras langs kurven.
#[test]
fn punkt_on_a_path_is_a_point_on_it() {
    // En implisitt kurve får et anker på kurven, også når den ikke har noe punkt med x = 0 (F4).
    for (curve, written, point) in [
        ("c: x^2 + y^2 = 4", "0", [2.0, 0.0]),
        ("c := Sirkel((0, 0), 2)", "0", [2.0, 0.0]),
        ("c(x) := x^2 + 1", "0", [0.0, 1.0]),
        ("c: x^3 + y^3 = 6x*y", "0, 0", [0.0, 0.0]),
        ("c: x^4 + y^4 = 16", "2, 0", [2.0, 0.0]),
        ("c: (x - 3)^4 + y^4 = 1", "2, 0", [2.0, 0.0]),
    ] {
        let mut s = crate::common::ten_digits();
        put(&mut s, curve);
        let row = put(&mut s, "P := Punkt(c)");
        assert_eq!(code(&row), None, "{curve}: {row:?}");
        assert_eq!(crate::common::inputs(&s)[1], format!("P := PunktPå(c, {written})"), "{curve}");
        let p = at(&s, "P");
        assert!((p.x - point[0]).hypot(p.y - point[1]) < 1e-9, "{curve}: {p:?}");
        assert!(
            s.construction().is_draggable_point(s.construction().find("P").unwrap()),
            "{curve}"
        );
    }
}

/// #280: `Punkt(l)` starter ikke oppå et punkt linja er laget av eller et annet punkt, så linja
/// gjennom de to finnes. Er stedet skrevet i raden, står det.
#[test]
fn punkt_on_a_path_starts_away_from_the_points_in_the_figure() {
    let made = |rows: &[&str]| {
        let mut s = crate::common::ten_digits();
        for row in rows {
            put(&mut s, row);
        }
        s
    };
    let ab = ["A := (0, 0)", "B := (2, 0)"];
    for (curve, written) in [
        ("l := Linje(A, B)", "PunktPå(l, 0.25)"),
        ("l := Linjestykke(A, B)", "PunktPå(l, 0.25)"),
        ("l := Linjestykke((5, 0), (6, 0))", "PunktPå(l, 0.25)"),
        ("l := Midtnormal(A, B)", "PunktPå(l, 1)"),
        ("l := Sirkel(A, B)", "PunktPå(l, 40°)"),
        ("l(x) := x^2", "PunktPå(l, 1)"),
        ("l(x) := 1/x", "PunktPå(l, 1)"),
        ("l: y = x + 1", "PunktPå(l, 0)"),
    ] {
        let s = made(&[ab[0], ab[1], curve, "C := Punkt(l)"]);
        assert_eq!(crate::common::inputs(&s)[3], format!("C := {written}"), "{curve}");
        assert!(
            [at(&s, "A"), at(&s, "B")].iter().all(|p| p.distance(at(&s, "C")) > 0.1),
            "{curve}"
        );
    }
    // To punkter på samme linje, og linja mellom dem.
    let line =
        [ab[0], ab[1], "l := Linje(A, B)", "C := Punkt(l)", "D := Punkt(l)", "m := Linje(C, D)"];
    let mut s = made(&line);
    let (c, d) = (at(&s, "C"), at(&s, "D"));
    assert!(c.distance(d) > 0.1);
    let m = s.construction().find("m").and_then(|id| s.construction().value(id));
    assert!(m.is_some_and(GeoValue::is_defined));
    // Angre, gjør om og et endret punkt flytter ikke starten, og et skrevet sted står.
    s.undo();
    s.redo();
    assert_eq!((at(&s, "C"), at(&s, "D")), (c, d));
    let written = made(&[ab[0], ab[1], "l := Linje(A, B)", "C := PunktPå(l, 0)"]);
    assert_eq!(at(&written, "C"), at(&written, "A"));
}

#[test]
fn a_point_on_an_implicit_curve_in_cas_follows_the_curve() {
    let folium = |p: setika_geo::Point2| p.x.powi(3) + p.y.powi(3) - 6.0 * p.x * p.y;
    let mut s = crate::common::ten_digits();
    put(&mut s, "c: x^3 + y^3 = 6x*y");
    let row = put(&mut s, "PunktPå(c, 1)");
    assert_eq!(code(&row), None, "{row:?}");
    let a = id(&s, "A");
    assert!(s.move_point(a, 3.2, 2.9, 0.02, Some(2)));
    let moved = at(&s, "A");
    assert!(folium(moved).abs() < 1e-9 && moved.distance(setika_geo::Point2::new(3.2, 2.9)) < 0.3);
    // En annen rad regnes ut; punktet står der det ble dratt.
    put(&mut s, "1 + 1");
    assert_eq!(at(&s, "A"), moved);
    // Punktverktøyet på kurven gir en rad med punktet på kurven.
    let click = ToolClick {
        tool: "point".into(),
        view: "graphics".into(),
        x: 0.5,
        y: 0.0417,
        units_per_px: 0.02,
        object: None,
        x_range: None,
    };
    assert_eq!(s.tool_click(&click).status, ToolStatus::Created);
    let last = crate::common::inputs(&s).last().cloned().unwrap();
    assert!(last.starts_with("B := PunktPå(c, "), "{last}");
    assert!(folium(at(&s, "B")).abs() < 1e-9);
}

/// E88: grenser eleven setter selv på glideren til et kurvepunkt, står når kurven får en ny
/// definisjonsmengde de fortsatt ligger innenfor, og snevres inn når den nye er smalere.
#[test]
fn the_students_own_slider_range_survives_a_changed_domain() {
    let mut s = with(Plane, "r(t) := [t, t^2], 0 <= t <= 3");
    put(&mut s, "A := Punkt(r)");
    let slider = last(&s).row_sliders[0].id;
    let patch = setika_api::ObjectPatch {
        slider_min: Some(1.0),
        slider_max: Some(2.0),
        ..Default::default()
    };
    s.update_objects(&[slider], &patch);
    let range = |s: &Session| {
        let slider = last(s).row_sliders[0].slider;
        (slider.min, slider.max)
    };
    assert_eq!(range(&s), (1.0, 2.0));
    s.cas_eval(1, "r(t) := [t, t^2], 0 <= t <= 4", CasMode::Exact);
    assert_eq!(range(&s), (1.0, 2.0));
    s.cas_eval(1, "r(t) := [t, t^2], 0 <= t <= 1.5", CasMode::Exact);
    assert_eq!(range(&s), (1.0, 1.5));
    // Ligger den nye helt utenfor, får glideren kurvens grenser.
    s.cas_eval(1, "r(t) := [t, t^2], 5 <= t <= 8", CasMode::Exact);
    assert_eq!(range(&s), (5.0, 8.0));
}

/// E88 (V3): med en felles glider `a` (vist) og `A := Punkt(r(a))` kan A dras langs kurven, og
/// glideren følger.
#[test]
fn a_curve_point_on_a_shared_slider_can_be_dragged() {
    let mut s = with(Plane, "r(t) := [t, t^2]");
    let a = shown(&mut s, "a := 1");
    put(&mut s, "A := Punkt(r(a))");
    let point = id(&s, "A");
    assert!(s.move_point(point, 3.0, 9.0, 0.01, Some(1)));
    let GeoValue::Number(value) = s.construction().value(setika_geo::ObjectId(a)).cloned().unwrap()
    else {
        panic!()
    };
    assert!((value - 3.0).abs() < 0.06, "{value}");
    assert!(close(point_of(&s, &last(&s)).1, [value, value * value]));
}

/// E105: glideren til punktraden `A := Punkt(r)` gjelder bare den raden (G1). På en annen rad er
/// `Tangentvektor(r, a)` et kall som ikke kan tegnes, og feilen peker på punktet.
#[test]
fn a_tangent_vector_at_another_rows_slider_points_to_the_point() {
    let mut s = with(Plane, "r(t) := (cos(t), sin(t))");
    put(&mut s, "A := Punkt(r)");
    for (text, rewrite) in [
        ("Tangentvektor(r, a)", "Tangentvektor(r, A)"),
        ("v := Tangentvektor(r, a)", "v := Tangentvektor(r, A)"),
    ] {
        let row = put(&mut s, text);
        assert_eq!(code(&row), Some("cas.sliderOfPoint"), "{text}");
        let fix = row.error.as_ref().and_then(|e| e.params.get("fix")).cloned();
        assert_eq!(fix, Some(setika_expr::Param::Text("Tangentvektor(r, A)".into())), "{text}");
        // Knappen skriver raden om til punktet (E108).
        let offer = Some(setika_api::RowOfferDto::Rewrite { text: rewrite.into() });
        assert_eq!(row.offer, offer, "{text}");
    }
    // Det punktet raden peker på, virker; og et tall `a` for alle radene også.
    assert_eq!(code(&put(&mut s, "Tangentvektor(r, A)")), None);
    put(&mut s, "a := 1");
    assert_eq!(code(&put(&mut s, "Tangentvektor(r, a)")), None);
}

/// S57: en kurve der forskjellen mellom sidene ikke skifter fortegn, tegnes likevel, også etter
/// panorering, redigering og når dokumentet åpnes igjen. Det som ikke kan tegnes, får merknad.
#[test]
fn an_equation_without_sign_change_is_drawn_or_flagged() {
    let near = |s: &Session, dx: f64, p: [f64; 2]| {
        let object = id(s, "k");
        let mut v = view();
        (v.xmin, v.xmax) = (v.xmin + dx, v.xmax + dx);
        s.draw_list("graphics", &v).items.into_iter().any(|item| match item {
            DrawItem::Polyline { points, object: Some(n), .. } if n == object => {
                points.iter().any(|q| (q[0] - p[0]).hypot(q[1] - p[1]) < 0.3)
            }
            _ => false,
        })
    };
    let note = |row: &CasRowDto| row.note.as_ref().map(|n| n.code.clone());
    let mut s = session_on(Plane);
    let row = put(&mut s, "k: (x^2 - y)*(x - 2)^2 = 0");
    assert_eq!((code(&row), note(&row)), (None, None), "{row:?}");
    for dx in [0.0, 0.137, 1.71] {
        assert!(near(&s, dx, [2.0, -3.0]) && near(&s, dx, [1.0, 1.0]), "{dx}");
    }
    assert!(near(&reopened(&mut s, Plane), 0.137, [2.0, -3.0]));

    // Redigert til en kurve som ikke kan tegnes, og tilbake.
    let edited = |s: &mut Session, text: &str| {
        s.cas_eval(1, text, CasMode::Exact);
        note(&last(s))
    };
    assert_eq!(edited(&mut s, "k: cos(x - y) = 1").as_deref(), Some("cas.undrawnSolutions"));
    assert_eq!(edited(&mut s, "k: abs(y - x) = 0"), None);
    assert!(near(&s, 0.137, [2.0, 2.0]) && !near(&s, 0.137, [2.0, -3.0]));
}

/// S57: merknaden hører til verdien glideren har nå.
#[test]
fn the_undrawn_note_follows_a_slider() {
    let mut s = session_on(Plane);
    put(&mut s, "a := 1");
    s.cas_show(s.cas_rows().len(), true);
    let slider = id(&s, "a");
    let flagged = |s: &Session| last(s).note.as_ref().map(|n| n.code.clone());
    put(&mut s, "k: cos(x - y) = a");
    assert_eq!(flagged(&s).as_deref(), Some("cas.undrawnSolutions"));
    s.set_slider(slider, 0.5, Some(1));
    assert_eq!(flagged(&s), None);
    s.set_slider(slider, 1.0, Some(2));
    assert_eq!(flagged(&s).as_deref(), Some("cas.undrawnSolutions"));
}
