//! B27, matematikken og CAS-visningen: punktfunksjonen `P(t) = (x(t), y(t))` og vektorfunksjonen
//! `r(t) = [x(t), y(t)]` tegner samme kurve og har samme operasjoner; `Kurve` likeså.

use setika_api::SurfaceKind::{Plane, Space};
use setika_api::{CasRowDto, DrawItem, Language, SceneQuality, Session, SurfaceKind, Viewport};
use setika_doc::{from_bytes, to_bytes};
use setika_geo::{GeoValue, ObjectKind};
use setika_space::{Item3, ViewBox};

use crate::common::{answer, code, id, put, session_on};

/// En økt der `definition` er skrevet og kurven vises.
pub(crate) fn with(surface: SurfaceKind, definition: &str) -> Session {
    let mut s = session_on(surface);
    let row = put(&mut s, definition);
    assert_eq!(code(&row), None, "{definition}: {row:?}");
    assert!(row.shown, "{definition}: {row:?}");
    s
}

/// Svaret på raden `text`, uten navnet raden eventuelt fikk (`u = [9, 6]` gir `[9, 6]`).
pub(crate) fn value(s: &mut Session, text: &str) -> String {
    let row = put(s, text);
    assert_eq!(code(&row), None, "{text}: {row:?}");
    let answer = answer(&row);
    answer.rsplit_once(" = ").map_or(answer.clone(), |(_, value)| value.to_owned())
}

/// Slaget til objektet raden `text` viser.
pub(crate) fn drawn_as(s: &mut Session, text: &str) -> ObjectKind {
    let row = put(s, text);
    let object = row.object.unwrap_or_else(|| panic!("{text}: ikke noe objekt: {row:?}"));
    s.construction().objects().find(|o| o.id.0 == object).expect(text).kind
}

pub(crate) fn view() -> Viewport {
    Viewport { xmin: -12.0, xmax: 12.0, ymin: -9.0, ymax: 9.0, width_px: 800.0, height_px: 600.0 }
}

/// Punktene i kurven objektet `name` tegner i 2D.
pub(crate) fn drawn(s: &Session, name: &str) -> Vec<[f64; 2]> {
    let object_id = id(s, name);
    let points: Vec<[f64; 2]> = s
        .draw_list("graphics", &view())
        .items
        .into_iter()
        .filter_map(|item| match item {
            DrawItem::Polyline { points, object: Some(n), .. } if n == object_id => Some(points),
            _ => None,
        })
        .flatten()
        .collect();
    assert!(!points.is_empty(), "{name} tegnes ikke");
    points
}

/// Punktene i romkurven objektet `name` tegner.
pub(crate) fn drawn3(s: &Session, name: &str) -> Vec<[f32; 3]> {
    let object_id = id(s, name);
    let points: Vec<[f32; 3]> = s
        .scene3(ViewBox::cube(20.), SceneQuality::Fine)
        .items
        .into_iter()
        .filter_map(|item| match item {
            Item3::Polyline { points, object: Some(n), .. } if n == object_id => Some(points),
            _ => None,
        })
        .flatten()
        .collect();
    assert!(!points.is_empty(), "{name} tegnes ikke");
    points
}

fn y_range(points: &[[f64; 2]]) -> (f64, f64) {
    points.iter().fold((f64::MAX, f64::MIN), |(lo, hi), p| (lo.min(p[1]), hi.max(p[1])))
}

#[test]
fn both_forms_draw_the_same_curve_named_after_the_function() {
    for (definition, name) in [("r(t) := [t^2, 2t]", "r"), ("P(t) := (t^2, 2t)", "P")] {
        let s = with(Plane, definition);
        let object = s.construction().objects().find(|o| o.name == name).expect(name);
        assert_eq!(object.kind, ObjectKind::Curve, "{definition}");
        let points = drawn(&s, name);
        for [x, y] in &points {
            assert!((x - (y / 2.0).powi(2)).abs() < 0.05, "{definition}: ({x}, {y})");
        }
        // Begge grenene: parameteren har ingen grense.
        let (low, high) = y_range(&points);
        assert!(low < -6.0 && high > 6.0, "{definition}: {low} {high}");
    }
}

#[test]
fn the_derivative_is_a_vector_function_for_both_forms() {
    for (definition, f) in [("r(t) := [t^2, 2t]", "r"), ("P(t) := (t^2, 2t)", "P")] {
        let mut s = with(Plane, definition);
        assert_eq!(value(&mut s, &format!("{f}'(t)")), "[2*t, 2]", "{definition}");
        assert_eq!(value(&mut s, &format!("{f}''(t)")), "[2, 0]", "{definition}");
        assert_eq!(value(&mut s, &format!("{f}'(3)")), "[6, 2]", "{definition}");
        assert_eq!(value(&mut s, &format!("Deriver({f})")), "[2*t, 2]", "{definition}");
        let speed = value(&mut s, &format!("Lengde({f}'(t))"));
        assert!(speed.contains("sqrt"), "{definition}: {speed}");
    }
}

#[test]
fn a_point_function_gives_points_and_a_vector_function_vectors() {
    let mut s = with(Plane, "P(t) := (t^2, 2t)");
    assert_eq!(value(&mut s, "P(3)"), "(9, 6)");
    assert_eq!(drawn_as(&mut s, "P(2)"), ObjectKind::Point);
    assert_eq!(value(&mut s, "P(3) - P(1)"), "[8, 4]");
    assert_eq!(drawn_as(&mut s, "P(3) - P(2)"), ObjectKind::Vector);

    let mut s = with(Plane, "r(t) := [t^2, 2t]");
    assert_eq!(value(&mut s, "r(3)"), "[9, 6]");
    assert_eq!(drawn_as(&mut s, "r(2)"), ObjectKind::Vector);
    assert_eq!(value(&mut s, "r(3) - r(1)"), "[8, 4]");
}

#[test]
fn the_difference_of_two_written_points_is_still_refused() {
    let mut s = with(Plane, "P(t) := (t^2, 2t)");
    for text in ["(3, 4) - (1, 2)", "P(3) - (1, 2)"] {
        let row = put(&mut s, text);
        assert_eq!(code(&row), Some("cas.pointDifferenceGeneral"), "{text}: {row:?}");
    }
}

#[test]
fn kurve_has_the_same_operations_and_draws_the_same_curve() {
    let points = drawn(&with(Plane, "P(t) := (t^2, 2t), 0 <= t <= 3"), "P");
    for definition in ["c(t) := Kurve(t^2, 2t, t, 0, 3)", "c := Kurve(t^2, 2t, t, 0, 3)"] {
        let mut s = with(Plane, definition);
        assert_eq!(drawn(&s, "c"), points, "{definition}");
        assert_eq!(value(&mut s, "c(2)"), "(4, 4)", "{definition}");
        // Den deriverte er definert der kurven er (#150).
        assert_eq!(value(&mut s, "c'(t)"), "[2*t, 2], 0 <= t <= 3", "{definition}");
        assert_eq!(value(&mut s, "c'(2)"), "[4, 2]", "{definition}");
    }
}

#[test]
fn the_domain_limits_the_drawn_curve() {
    for (definition, name) in
        [("r(t) := [t^2, 2t], 0 <= t <= 3", "r"), ("P(t) := (t^2, 2t), 0 <= t <= 3", "P")]
    {
        let mut s = with(Plane, definition);
        let (low, high) = y_range(&drawn(&s, name));
        assert!(low.abs() < 0.05 && (high - 6.0).abs() < 0.05, "{definition}: {low} {high}");
        assert_eq!(value(&mut s, &format!("{name}'(t)")), "[2*t, 2], 0 <= t <= 3", "{definition}");
        let outside = put(&mut s, &format!("{name}(5)"));
        assert_eq!(code(&outside), Some("cas.undefinedAt"), "{definition}: {outside:?}");
    }
    let (low, high) = y_range(&drawn(&with(Plane, "r(t) := [t^2, 2t], t >= 0"), "r"));
    assert!(low.abs() < 0.05 && high > 6.0, "{low} {high}");
}

#[test]
fn space_curves_work_the_same_way() {
    for (definition, f) in [("r(t) := [t, t^2, 3t]", "r"), ("P(t) := (t, t^2, 3t)", "P")] {
        let s = with(Space, definition);
        let object = s.construction().objects().find(|o| o.name == f).expect(f);
        assert_eq!(object.kind, ObjectKind::Curve3, "{definition}");
        for [x, y, z] in drawn3(&s, f) {
            assert!((y - x * x).abs() < 0.1 && (z - 3.0 * x).abs() < 0.1, "({x}, {y}, {z})");
        }
        let mut s = s;
        assert_eq!(value(&mut s, &format!("{f}'(t)")), "[1, 2*t, 3]", "{definition}");
        assert_eq!(value(&mut s, &format!("{f}'(2)")), "[1, 4, 3]", "{definition}");
        let at = if f == "P" { "(2, 4, 6)" } else { "[2, 4, 6]" };
        assert_eq!(value(&mut s, &format!("{f}(2)")), at, "{definition}");
        assert_eq!(value(&mut s, &format!("{f}(2) - {f}(1)")), "[1, 3, 3]", "{definition}");
        assert_eq!(value(&mut s, &format!("Punkt({f}'(2))")), "(1, 4, 3)", "{definition}");
    }
}

#[test]
fn space_curves_are_drawn_on_the_domain_only() {
    for (definition, name) in [
        ("r(t) := [t, 2t, t], 0 <= t <= 3", "r"),
        ("P(t) := (t, 2t, t), 0 <= t <= 3", "P"),
        ("c := Kurve(t, 2t, t, t, 0, 3)", "c"),
    ] {
        let points = drawn3(&with(Space, definition), name);
        let low = points.iter().map(|p| p[0]).fold(f32::MAX, f32::min);
        let high = points.iter().map(|p| p[0]).fold(f32::MIN, f32::max);
        assert!(low.abs() < 0.05 && (high - 3.0).abs() < 0.05, "{definition}: {low} {high}");
    }
}

#[test]
fn punkt_gives_the_point_at_the_end_of_the_position_vector() {
    let mut s = with(Plane, "r(t) := [t^2, 2t]");
    assert_eq!(value(&mut s, "Punkt(r(3))"), "(9, 6)");
    assert_eq!(drawn_as(&mut s, "Punkt(r(2))"), ObjectKind::Point);
    put(&mut s, "v := [1, 2]");
    assert_eq!(value(&mut s, "Punkt(v)"), "(1, 2)");
    assert_eq!(value(&mut s, "Point([4, 5])"), "(4, 5)");

    let mut s = session_on(Space);
    assert_eq!(value(&mut s, "Punkt([1, 2, 3])"), "(1, 2, 3)");
    assert_eq!(drawn_as(&mut s, "Punkt([3, 2, 1])"), ObjectKind::Point3);
    put(&mut s, "r(t) := [t, 2t, 3t]");
    assert_eq!(drawn_as(&mut s, "Punkt(r(2))"), ObjectKind::Point3);
    put(&mut s, "v := [1, 1, 1]");
    assert_eq!(drawn_as(&mut s, "Punkt(v)"), ObjectKind::Point3);
}

/// Svaret slik det vises: LaTeX-en i den ene svarlinjen.
fn shown_latex(row: &CasRowDto) -> &str {
    let [line] = row.result.as_slice() else { panic!("{row:?}") };
    assert_eq!(line.value.latex, row.output.as_ref().expect("svar").latex, "{row:?}");
    &line.value.latex
}

#[test]
fn a_point_function_is_shown_with_a_brace_and_one_line_per_coordinate() {
    let mut s = session_on(Plane);
    let defined = put(&mut s, "P(t) := (2t + 1, 3 - t)");
    let called = put(&mut s, "P(t)");
    for row in [&defined, &called] {
        let latex = shown_latex(row);
        assert!(latex.starts_with("P(t)"), "{latex}");
        assert!(latex.contains(r"\begin{cases} x = 2 t + 1 \\ y = 3 - t \end{cases}"), "{latex}");
    }
    // Inndataen står på én linje.
    assert!(!defined.input_view_latex.contains("cases"), "{}", defined.input_view_latex);

    let limited = put(&mut s, "Q(t) := (t, t^2), 0 <= t <= 3");
    let latex = shown_latex(&limited);
    assert!(latex.contains(r"y = t^{2} \end{cases}") && latex.contains(r"\le"), "{latex}");

    let mut s = session_on(Space);
    let space = put(&mut s, "P(t) := (t, 2t, 3 - t)");
    let latex = shown_latex(&space);
    assert!(latex.contains(r"\begin{cases} x = t \\ y = 2 t \\ z = 3 - t \end{cases}"), "{latex}");
}

#[test]
fn a_vector_function_is_shown_on_one_line() {
    let mut s = session_on(Plane);
    for text in ["r(t) := [2t + 1, 3 - t]", "r(t)", "r'(t)"] {
        let row = put(&mut s, text);
        let latex = shown_latex(&row);
        assert!(!latex.contains("cases") && latex.contains('['), "{text}: {latex}");
    }
}

#[test]
fn a_call_of_a_curve_is_read_as_a_call_not_a_product() {
    for (surface, definition) in [
        (Plane, "P(t) := (t^2, 2t)"),
        (Plane, "r(t) := [t^2, 2t]"),
        (Plane, "c(t) := Kurve(t^2, 2t, t, 0, 4)"),
        (Space, "Q(t) := (t^2, 2t, t)"),
        (Space, "s(t) := [t^2, 2t, t]"),
    ] {
        let s = with(surface, definition);
        let name = &definition[..1];
        let [spoken] = s
            .a11y_speech(&[format!("{name}(3) - {name}(1)")], Language::Nb)
            .try_into()
            .expect("én");
        assert_eq!(spoken, format!("{name} av 3 minus {name} av 1"), "{definition}");
    }
}

/// Objektet raden `text` viser.
pub(crate) fn shown_object(s: &mut Session, text: &str) -> u64 {
    let row = put(s, text);
    assert_eq!(code(&row), None, "{text}: {row:?}");
    if !row.shown {
        s.cas_show(s.cas_rows().len(), true);
    }
    s.cas_rows().last().and_then(|r| r.object).unwrap_or_else(|| panic!("{text}: ikke noe objekt"))
}

pub(crate) fn is_defined(s: &Session, object: u64) -> bool {
    let found = s.construction().objects().find(|o| o.id.0 == object).expect("objektet");
    found.value != GeoValue::Undefined
}

#[test]
fn a_call_with_a_slider_is_undefined_outside_the_domain() {
    for (surface, definition, call) in [
        (Plane, "P(t) := (t, t^2), 0 <= t <= 3", "P(a)"),
        (Plane, "r(t) := [t, t^2], 0 <= t <= 3", "r(a)"),
        (Plane, "c(t) := Kurve(t, t^2, t, 0, 3)", "c(a)"),
        (Space, "Q(t) := (t, t^2, t), 0 <= t <= 3", "Q(a)"),
    ] {
        let mut s = with(surface, definition);
        put(&mut s, "a := 1");
        // Vist rad er en glider.
        s.cas_show(s.cas_rows().len(), true);
        let slider = id(&s, "a");
        let object = shown_object(&mut s, call);
        assert!(is_defined(&s, object), "{definition}: {call} med a = 1");
        assert!(s.set_slider(slider, 5., None));
        assert!(!is_defined(&s, object), "{definition}: {call} med a = 5");
        assert!(s.set_slider(slider, 2., None));
        assert!(is_defined(&s, object), "{definition}: {call} med a = 2");

        // Betingelsen overlever lagring.
        let name = s.construction().objects().find(|o| o.id.0 == object).unwrap().name.clone();
        let saved = to_bytes(&s.to_document().unwrap()).unwrap();
        let mut loaded = session_on(surface);
        loaded.load_document(&from_bytes(&saved).unwrap()).unwrap();
        loaded.set_surface(surface);
        let object = id(&loaded, &name);
        assert!(is_defined(&loaded, object), "{definition}: gjenåpnet");
        let slider = id(&loaded, "a");
        assert!(loaded.set_slider(slider, 5., None));
        assert!(!is_defined(&loaded, object), "{definition}: gjenåpnet med a = 5");
    }
}

#[test]
fn a_bound_argument_gives_the_value_not_the_function() {
    for (definition, call, expected) in [
        ("P(t) := (t, t^2)", "P(t)", "(3, 9)"),
        ("P(t) := (t, t^2), 0 <= t <= 5", "P(t)", "(3, 9)"),
        ("r(t) := [t, t^2]", "r(t)", "[3, 9]"),
        // E88: også en vanlig funksjon med definisjonsmengde.
        ("f(t) := t^2, t > 0", "f(t)", "9"),
    ] {
        let mut s = session_on(Plane);
        put(&mut s, "t := 3");
        put(&mut s, definition);
        let row = put(&mut s, call);
        let latex = shown_latex(&row);
        assert!(!latex.contains("cases"), "{definition}: {latex}");
        assert!(answer(&row).ends_with(expected), "{definition}: {}", answer(&row));
    }
    // Uten verdi på argumentet viser kallet definisjonen med definisjonsmengden.
    let mut s = session_on(Plane);
    put(&mut s, "f(x) := x^2, x > 0");
    let row = put(&mut s, "f(x)");
    assert!(answer(&row).contains("x > 0"), "{}", answer(&row));
}

/// Opplesningen og «Kopier som tekst» (inndataen og svarets tekst) for en punktfunksjon og en
/// vektorfunksjon: navnet, begge koordinatene og om det er et punkt eller en vektor.
#[test]
fn the_display_is_read_aloud_and_copied_in_full() {
    for (definition, text, spoken) in [
        (
            "P(t) := (2t + 1, 3 - t)",
            "P(t) = (2*t + 1, 3 - t)",
            "P av t er lik (2 t pluss 1, 3 minus t)",
        ),
        (
            "r(t) := [2t + 1, 3 - t]",
            "r(t) = [2*t + 1, 3 - t]",
            "r av t er lik Vektor av (2 t pluss 1, 3 minus t)",
        ),
    ] {
        let mut s = session_on(Plane);
        let row = put(&mut s, definition);
        assert_eq!(answer(&row), text);
        assert_eq!(s.a11y_speech(&[answer(&row)], Language::Nb), [spoken]);
    }
}

/// E88: `Punkt` av et tall eller en vanlig funksjon har ingen vektor; raden sier hva som trengs i
/// stedet for å vise inntastingen tilbake.
#[test]
fn punkt_without_a_vector_says_what_it_needs() {
    for space in [Plane, Space] {
        let mut s = session_on(space);
        put(&mut s, "f(x) := x^2");
        put(&mut s, "a := 3");
        // `Punkt(f)` i planet er et punkt på grafen (E21 (2)).
        let texts: &[&str] = if space == Space {
            &["Punkt(5)", "Punkt(f)", "Punkt(a)", "Punkt(sqrt(2))"]
        } else {
            &["Punkt(5)", "Punkt(a)", "Punkt(sqrt(2))"]
        };
        for text in texts {
            let row = put(&mut s, text);
            assert_eq!(code(&row), Some("cas.pointNeedsVector"), "{space:?} {text}: {row:?}");
        }
        let vector = if space == Space { "Punkt([1, 2, 3])" } else { "Punkt([1, 2])" };
        let row = put(&mut s, vector);
        assert!(code(&row).is_none(), "{row:?}");
    }
}

/// E88: den deriverte av en kurvefunksjon er selv en kurve og tegnes. Er den konstant (en rett
/// linje), er kurven ett punkt og tegnes som en prikk (to like punkter).
#[test]
fn the_derivative_of_a_curve_function_is_drawn() {
    let mut s = session_on(Plane);
    put(&mut s, "v(t) := (t, t^2)");
    assert_eq!(drawn_as(&mut s, "a(t) := v'(t)"), ObjectKind::Curve);
    let points = drawn(&s, "a");
    assert!(points.iter().all(|p| (p[0] - 1.0).abs() < 1e-9), "{points:?}");
    assert!(points.len() > 2, "{points:?}");

    for line in ["w(t) := (t, 2t)", "w(t) := [t, 2t]"] {
        let mut s = session_on(Plane);
        put(&mut s, line);
        assert_eq!(drawn_as(&mut s, "b(t) := w'(t)"), ObjectKind::Curve, "{line}");
        assert_eq!(drawn(&s, "b"), vec![[1.0, 2.0], [1.0, 2.0]], "{line}");
    }
}

/// E88: en romkurve skrevet med et punkt og en vektor (`A + t*[1, 1, 1]`) tegnes,
/// som i planet. `r(2)` er et punkt og `Punkt(r)` et punkt med glider.
#[test]
fn a_space_curve_through_a_point_is_drawn() {
    let mut s = session_on(Space);
    put(&mut s, "A := (1, 2, 3)");
    let row = put(&mut s, "r(t) := A + t*[1, 1, 1]");
    assert_eq!(code(&row), None, "{row:?}");
    assert_eq!(drawn_as(&mut s, "C := r(2)"), ObjectKind::Point3);
    assert_eq!(value(&mut s, "C"), "(3, 4, 5)");
    let object = s.construction().objects().find(|o| o.name == "r").expect("r");
    assert_eq!(object.kind, ObjectKind::Curve3);
    for [x, y, z] in drawn3(&s, "r") {
        assert!((y - x - 1.0).abs() < 0.01 && (z - x - 2.0).abs() < 0.01, "({x}, {y}, {z})");
    }
    assert_eq!(drawn_as(&mut s, "D := Punkt(r)"), ObjectKind::Point3);
    assert_eq!(drawn_as(&mut s, "u := Vektor(A, C)"), ObjectKind::Vector3);
    assert_eq!(value(&mut s, "Enhetsvektor(u)"), "[sqrt(3)/3, sqrt(3)/3, sqrt(3)/3]");
}

/// E88: et punkt på en flate som vises (`P(s, t) := (s, t, s + t)`), er et punkt i rommet, og
/// vinkelen mellom tre slike regnes.
#[test]
fn a_point_on_a_shown_surface_is_a_point_in_space() {
    let mut s = session_on(Space);
    put(&mut s, "P(s, t) := (s, t, s + t)");
    assert_eq!(drawn_as(&mut s, "A := P(1, 2)"), ObjectKind::Point3);
    assert_eq!(drawn_as(&mut s, "B := P(0, 0)"), ObjectKind::Point3);
    assert_eq!(drawn_as(&mut s, "C := P(2, -1)"), ObjectKind::Point3);
    assert_eq!(value(&mut s, "C"), "(2, -1, 1)");
    let row = put(&mut s, "Vinkel(A, B, C)");
    assert_eq!(code(&row), None, "{row:?}");
    let angle = s.construction().objects().find(|o| o.kind == ObjectKind::Angle).expect("vinkel");
    let GeoValue::Angle(a) = &angle.value else { panic!("{:?}", angle.value) };
    // cos α = 3/√84.
    assert!((a.radians - (3.0 / 84f64.sqrt()).acos()).abs() < 1e-9, "{}", a.radians);
}

/// E88: `a(t) := v'(t)` for en romkurve `v` er selv en romkurve og tegnes i rommet.
#[test]
fn the_derivative_of_a_space_curve_is_drawn_in_space() {
    let mut s = session_on(Space);
    put(&mut s, "v(t) := (t, t^2, t^3)");
    assert_eq!(drawn_as(&mut s, "a(t) := v'(t)"), ObjectKind::Curve3);
    for [x, y, z] in drawn3(&s, "a") {
        assert!((x - 1.0).abs() < 1e-6, "({x}, {y}, {z})");
        assert!((z - 3.0 * (y / 2.0).powi(2)).abs() < 0.05, "({x}, {y}, {z})");
    }
}

/// #251: uten definisjonsmengde går kurven ut av utsnittet, også når det er flyttet eller zoomet
/// ut, og kan pekes på der. Grensene eleven har skrevet, holder.
#[test]
fn a_curve_without_a_domain_leaves_the_view() {
    let view = |x: f64, y: f64, half: f64| setika_geo::Viewport {
        xmin: x - half,
        xmax: x + half,
        ymin: y - half,
        ymax: y + half,
        px_width: 800.0,
        px_height: 800.0,
    };
    let ends = |s: &Session, v: &setika_geo::Viewport| {
        let curve = setika_geo::ObjectId(id(s, "r"));
        let lines = s.construction().curves(curve, v);
        assert_eq!(lines.len(), 1, "{lines:?}");
        (lines[0][0], *lines[0].last().unwrap())
    };
    let s = with(Plane, "r(t) := [1 + 0.5t, 2 - 0.25t]");
    for v in [view(0.0, 0.0, 10.0), view(0.0, 0.0, 5000.0), view(500.0, -247.5, 5.0)] {
        let (from, to) = ends(&s, &v);
        assert!(from.0 < v.xmin && to.0 > v.xmax, "{from:?} {to:?}");
    }
    let curve = setika_geo::ObjectId(id(&s, "r"));
    for (x, hit) in [(501.0, true), (510.0, false)] {
        let near = s.construction().hit_test(x, -248.0, 0.5);
        assert_eq!(near == [curve], hit, "{near:?}");
    }
    let s = with(Plane, "r(t) := [t, 2t], t >= 1");
    let (from, to) = ends(&s, &view(0.0, 0.0, 100.0));
    assert!((from.0 - 1.0).abs() < 1e-9 && to.1 > 100.0, "{from:?} {to:?}");
    let s = with(Plane, "r(t) := [t, 2t], 0 <= t <= 3");
    assert_eq!(ends(&s, &view(0.0, 0.0, 100.0)), ((0.0, 0.0), (3.0, 6.0)));

    let s = with(Space, "r(t) := [1 + t, 2, 3t]");
    let far = ViewBox::cube(400.0);
    let scene = s.scene3(far, SceneQuality::Fine);
    let points: Vec<_> = scene
        .items
        .iter()
        .filter_map(|i| if let Item3::Polyline { points, .. } = i { Some(points) } else { None })
        .flatten()
        .collect();
    assert!(points.iter().any(|p| p[2] > 399.0) && points.iter().any(|p| p[2] < -399.0));
}

/// #251: «Vis alt» rammer inn vektorfunksjoner, i planet og i rommet.
#[test]
fn show_all_frames_a_curve() {
    let fit = |text: &str| with(Plane, text).view_fit(1000.0, 1000.0, 1.0).expect(text).bounds;
    let near = |a: f64, b: f64| (a - b).abs() < 0.02 * (1.0 + b.abs());
    let b = fit("r(t) := [20 + cos(t), 5 + 3sin(t)]");
    assert!(b.xmin < 19.0 && b.xmax > 21.0 && b.xmax - b.xmin < 10.0, "{b:?}");
    let b = fit("r(t) := [t, 2t], 0 <= t <= 30");
    assert!(near(f64::midpoint(b.xmin, b.xmax), 15.0) && b.ymax > 60.0 && b.ymin < 0.0, "{b:?}");
    let b = fit("r(t) := [t, e^t]");
    assert!(b.ymax < 500.0, "{b:?}");
    let space = |text: &str| with(Space, text).space_fit().expect(text);
    let f = space("r(t) := [30 + cos(t), sin(t), t], 0 <= t <= 8");
    assert!(near(f.center[0], 30.0) && near(f.center[2], 4.0) && f.half < 8.0, "{f:?}");
    assert!(with(Plane, "r(t) := [ln(-t^2), t]").view_fit(1000.0, 1000.0, 1.0).is_none());
}
