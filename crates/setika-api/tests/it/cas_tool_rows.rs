//! Verktøy i grafikken i CAS-delappen: én handling gir én CAS-rad, og raden eier objektet. Et
//! punkt på et objekt som verktøyet bygger videre på (punktet under tangenten), får sin egen rad
//! over (D344, agentens forslag).

use crate::common::{id, inputs, names};
use setika_api::{CasMode, CasResult, CasRowDto, Session, ToolClick, ToolStatus};

fn click(s: &mut Session, tool: &str, x: f64, y: f64) -> ToolStatus {
    let click = ToolClick {
        tool: tool.into(),
        view: "graphics".into(),
        x,
        y,
        units_per_px: 0.02,
        object: None,
        x_range: None,
    };
    s.tool_click(&click).status
}

fn cas(s: &mut Session, tool: &str, at: &[(f64, f64)]) {
    let mut last = ToolStatus::Ignored;
    for &(x, y) in at {
        last = click(s, tool, x, y);
    }
    assert_eq!(last, ToolStatus::Created, "{tool}");
}

fn new_points(r: &CasRowDto) -> Option<String> {
    r.new_points.as_ref().map(|m| m.message.clone())
}

fn circle(s: &mut Session) {
    cas(s, "circle", &[(0.0, 0.0), (4.0, 0.0)]);
}

#[test]
fn the_point_tool_gives_a_row_with_rounded_coordinates() {
    let mut s = crate::common::ten_digits();
    cas(&mut s, "point", &[(1.23456, -0.0004)]);
    assert_eq!(inputs(&s), ["A := (1.23, 0)"]);
    let row = &s.cas_rows()[0];
    assert!(row.shown && row.error.is_none(), "{row:?}");
    assert_eq!(new_points(row), None);
    assert!(!row.figure, "{row:?}");
}

/// #202: origo ligger ofte mellom to piksler, så det nærmeste klikket er en halv piksel unna.
#[test]
fn a_click_on_the_pixel_nearest_a_round_point_gives_the_round_point() {
    let units_per_px = 1.0 / 60.0;
    let half = units_per_px / 2.0;
    let point = |x: f64, y: f64| {
        let mut s = crate::common::ten_digits();
        s.tool_click(&ToolClick {
            tool: "point".into(),
            view: "graphics".into(),
            x,
            y,
            units_per_px,
            object: None,
            x_range: None,
        });
        inputs(&s).join("; ")
    };
    assert_eq!(point(half, -half), "A := (0, 0)");
    assert_eq!(point(1.0 - half, 2.5 + half), "A := (1, 2.5)");
    // Neste piksel er et annet sted.
    assert_eq!(point(half + units_per_px, 0.0), "A := (0.03, 0)");
    assert_eq!(point(1.0 + 2.0 * units_per_px, 0.0), "A := (1.03, 0)");
}

/// Draing følger samme regel som klikk (#202).
#[test]
fn a_point_dragged_to_the_pixel_nearest_the_origin_lands_there() {
    let mut s = crate::common::ten_digits();
    cas(&mut s, "point", &[(1.0, 1.0)]);
    let a = id(&s, "A");
    assert!(s.move_point(a, 0.5 / 60.0, -0.5 / 60.0, 1.0 / 60.0, None));
    assert_eq!(inputs(&s), ["A := (0, 0)"]);
}

#[test]
fn the_circle_tool_gives_one_row_and_names_its_new_points_under_it() {
    let mut s = crate::common::ten_digits();
    circle(&mut s);
    assert_eq!(inputs(&s), ["c := Sirkel(A, B)"]);
    let row = &s.cas_rows()[0];
    assert!(row.shown && row.error.is_none(), "{row:?}");
    assert_eq!(row.output.as_ref().map(|o| o.text.as_str()), Some("x^2 + y^2 = 16"));
    assert_eq!(new_points(row).as_deref(), Some("Punkter: A = (0, 0), B = (4, 0)"));
    assert_eq!(names(&s), ["A", "B", "c"]);
    assert!(row.figure, "{row:?}");
}

#[test]
fn the_polygon_tool_gives_one_row_that_owns_the_sides() {
    // R5 (0R, orkestratorens valg): mangekanten lager sidene, skrevet som med verktøyet, og
    // raden eier dem.
    let mut s = crate::common::ten_digits();
    cas(&mut s, "polygon", &[(0.0, 0.0), (4.0, 0.0), (1.0, 3.0), (0.0, 0.0)]);
    let rows = s.cas_rows();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].input, "trekant1 := Mangekant(A, B, C)");
    assert_eq!(names(&s).len(), 7, "{:?}", names(&s));
    assert_eq!(
        new_points(&rows[0]).as_deref(),
        Some("Punkter: A = (0, 0), B = (4, 0), C = (1, 3)")
    );
    assert!(s.cas_delete(1));
    assert!(names(&s).is_empty(), "{:?}", names(&s));
}

#[test]
fn a_typed_polygon_makes_its_sides_and_a_regular_polygon_its_corners() {
    let mut s = crate::common::ten_digits();
    for (i, text) in
        ["A := (0, 0)", "B := (4, 0)", "C := (1, 3)", "Mangekant(A, B, C)"].into_iter().enumerate()
    {
        assert!(matches!(s.cas_eval(i + 1, text, CasMode::Exact), CasResult::Ok { .. }), "{text}");
    }
    assert_eq!(names(&s).len(), 7, "{:?}", names(&s));
    assert_eq!(s.cas_rows().len(), 4);
    let regular = s.cas_eval(5, "RegulærMangekant(A, B, 5)", CasMode::Exact);
    assert!(matches!(regular, CasResult::Ok { .. }), "{regular:?}");
    // Mangekanten og tre nye hjørner, som verktøyet.
    assert_eq!(names(&s).len(), 11, "{:?}", names(&s));
    assert_eq!(s.cas_rows().len(), 5);
    assert!(s.cas_delete(5) && s.cas_delete(4));
    assert_eq!(names(&s), ["A", "B", "C"]);
}

#[test]
fn a_point_is_named_under_the_first_row_that_uses_it() {
    let mut s = crate::common::ten_digits();
    circle(&mut s);
    // Sentrum i (4, 0) er punktet B fra før.
    cas(&mut s, "circle", &[(4.0, 0.0), (8.0, 0.0)]);
    let rows = s.cas_rows();
    assert_eq!(rows[1].input, "d := Sirkel(B, C)");
    assert_eq!(new_points(&rows[1]).as_deref(), Some("Punkter: C = (8, 0)"));
}

fn point_at(s: &Session, name: &str) -> Option<(f64, f64)> {
    let object = s.construction().objects().find(|o| o.name == name)?;
    object.value.as_point().map(|p| (p.x, p.y))
}

#[test]
fn a_new_object_that_takes_a_deleted_objects_name_is_not_the_rows() {
    // A3: raden peker på objektet med id, ikke navn.
    let mut s = crate::common::ten_digits();
    cas(&mut s, "point", &[(1.0, 1.0)]);
    assert!(s.cas_delete(1));
    assert_eq!(click(&mut s, "point", 5.0, 5.0), ToolStatus::Created);
    assert_eq!(point_at(&s, "A"), Some((5.0, 5.0)));
    // En ny rad regner ut og oppdaterer radene; det nye punktet flyttes ikke.
    assert!(matches!(s.cas_eval(2, "1 + 1", CasMode::Exact), CasResult::Ok { .. }));
    assert_eq!(point_at(&s, "A"), Some((5.0, 5.0)));
    assert_eq!(inputs(&s).len(), 2);
}

#[test]
fn a_renamed_object_stays_the_rows_and_the_row_takes_the_new_name() {
    // A3: raden følger objektet når det får nytt navn.
    let mut s = crate::common::ten_digits();
    cas(&mut s, "point", &[(1.0, 1.0)]);
    let patch = setika_api::ObjectPatch { name: Some("P".into()), ..Default::default() };
    assert!(matches!(s.update_objects(&[id(&s, "A")], &patch), setika_api::InputResult::Ok { .. }));
    assert!(s.cas_rows()[0].shown);
    assert_eq!(inputs(&s), ["P := (1, 1)"]);
    assert!(matches!(s.cas_eval(2, "1 + 1", CasMode::Exact), CasResult::Ok { .. }));
    assert_eq!(point_at(&s, "P"), Some((1.0, 1.0)));
    let document = s.to_document().unwrap();
    assert_eq!(document.tasks[0].plane.cas_rows[0].graphics.as_deref(), Some("P"));
    assert!(s.cas_delete(1));
    assert!(names(&s).is_empty(), "{:?}", names(&s));
}

#[test]
fn the_whole_action_is_one_undo_step() {
    let mut s = crate::common::ten_digits();
    circle(&mut s);
    assert!(s.undo());
    assert!(names(&s).is_empty() && inputs(&s).is_empty());
    assert!(s.redo());
    assert_eq!(inputs(&s), ["c := Sirkel(A, B)"]);
}

#[test]
fn deleting_the_row_removes_the_object_and_its_new_points() {
    let mut s = crate::common::ten_digits();
    circle(&mut s);
    assert!(s.cas_delete(1));
    assert!(names(&s).is_empty(), "{:?}", names(&s));
    assert!(s.undo());
    assert_eq!(names(&s), ["A", "B", "c"]);
}

#[test]
fn deleting_a_row_keeps_points_other_rows_use() {
    let mut s = crate::common::ten_digits();
    circle(&mut s);
    cas(&mut s, "circle", &[(4.0, 0.0), (8.0, 0.0)]);
    assert!(s.cas_delete(1));
    assert_eq!(names(&s), ["B", "C", "d"]);
    // B står nå under raden som bruker det.
    let row = &s.cas_rows()[0];
    assert_eq!(new_points(row).as_deref(), Some("Punkter: B = (4, 0), C = (8, 0)"));
}

#[test]
fn deleting_a_row_keeps_points_a_calculation_row_uses() {
    // Codex-review 2026-12-08: en regnerad som ikke vises i grafikken, mistet punktene sine.
    let mut s = crate::common::ten_digits();
    circle(&mut s);
    assert!(matches!(s.cas_eval(2, "Avstand(A, B)", CasMode::Exact), CasResult::Ok { .. }));
    assert!(s.cas_delete(1));
    assert_eq!(names(&s), ["A", "B"]);
    let row = &s.cas_rows()[0];
    assert!(row.error.is_none(), "{row:?}");
}

fn type_rows(s: &mut Session, texts: &[&str]) {
    for text in texts {
        let line = s.cas_rows().len() + 1;
        let result = s.cas_eval(line, text, CasMode::Exact);
        assert!(matches!(result, CasResult::Ok { .. }), "{text}: {result:?}");
    }
}

#[test]
fn deleting_a_point_row_deletes_what_builds_on_it_with_its_rows() {
    // C5 (orkestratorens valg 2026-12-09): s går med A, og raden til s går også.
    let mut s = crate::common::ten_digits();
    type_rows(&mut s, &["A = (0, 0)", "B = (2, 0)", "s = Linjestykke(A, B)", "Avstand(A, B)"]);
    assert_eq!(names(&s), ["A", "B", "s"]);
    let before = inputs(&s);
    let report = s.cas_delete_reporting(1).unwrap();
    assert_eq!(
        (report.name.as_str(), report.dependents.as_slice()),
        ("A", ["s".to_owned()].as_slice())
    );
    assert_eq!(names(&s), ["B"]);
    // En regnerad som bare nevner A, eier ingenting og blir stående.
    assert_eq!(inputs(&s), [before[1].as_str(), "Avstand(A, B)"]);
    // Ett angresteg gir alt tilbake.
    assert!(s.undo());
    assert_eq!(names(&s), ["A", "B", "s"]);
    assert_eq!(inputs(&s), before);
}

#[test]
fn deleting_a_row_reports_nothing_for_what_it_owns() {
    let mut s = crate::common::ten_digits();
    cas(&mut s, "polygon", &[(0.0, 0.0), (4.0, 0.0), (1.0, 3.0), (0.0, 0.0)]);
    let report = s.cas_delete_reporting(1).unwrap();
    assert!(report.dependents.is_empty(), "{report:?}");
    assert!(names(&s).is_empty(), "{:?}", names(&s));
    // En rad uten objekt slettes uten at noe annet går.
    type_rows(&mut s, &["1 + 1"]);
    let report = s.cas_delete_reporting(1).unwrap();
    assert!(report.dependents.is_empty() && s.cas_rows().is_empty(), "{report:?}");
    assert!(s.cas_delete_reporting(1).is_none());
}

#[test]
fn a_row_deleted_with_a_point_takes_its_new_points_along() {
    let mut s = crate::common::ten_digits();
    type_rows(&mut s, &["P = (0, 0)"]);
    // Sirkelen har sentrum i P og et nytt punkt på periferien.
    cas(&mut s, "circle", &[(0.0, 0.0), (4.0, 0.0)]);
    assert_eq!(s.cas_rows().len(), 2, "{:?}", inputs(&s));
    assert_eq!(names(&s).len(), 3, "{:?}", names(&s));
    let report = s.cas_delete_reporting(1).unwrap();
    assert_eq!(report.dependents.len(), 1, "{report:?}");
    assert!(names(&s).is_empty(), "{:?}", names(&s));
    assert!(s.cas_rows().is_empty());
}

#[test]
fn a_tool_skips_names_rows_already_define() {
    // Codex-review 2026-12-08: punktverktøyet ga et nytt punkt navnet til en uvist CAS-rad.
    let mut s = crate::common::ten_digits();
    assert!(matches!(s.cas_eval(1, "A = (1, 2)", CasMode::Exact), CasResult::Ok { .. }));
    assert!(matches!(s.cas_eval(2, "a := 3", CasMode::Exact), CasResult::Ok { .. }));
    cas(&mut s, "point", &[(5.0, 5.0)]);
    assert_eq!(inputs(&s)[2], "B := (5, 5)");
}

#[test]
fn editing_the_row_changes_the_object() {
    let mut s = crate::common::ten_digits();
    circle(&mut s);
    let edited = s.cas_eval(1, "c = Sirkel(B, A)", CasMode::Exact);
    assert!(matches!(edited, CasResult::Ok { .. }), "{edited:?}");
    let c = s.construction().objects().find(|o| o.name == "c").unwrap();
    let text = s.construction().definition_expr(c.id).map(|e| setika_expr::to_text(&e));
    assert_eq!(text.unwrap(), "c = Sirkel(B, A)");
}

#[test]
fn editing_a_point_row_moves_the_point() {
    let mut s = crate::common::ten_digits();
    cas(&mut s, "point", &[(1.0, 1.0)]);
    assert!(matches!(s.cas_eval(1, "A = (2, 5)", CasMode::Exact), CasResult::Ok { .. }));
    let a = s.construction().objects().find(|o| o.name == "A").unwrap();
    assert_eq!(a.value.as_point().map(|p| (p.x, p.y)), Some((2.0, 5.0)));
}

#[test]
fn dragging_a_free_point_updates_the_text() {
    let mut s = crate::common::ten_digits();
    cas(&mut s, "point", &[(1.0, 1.0)]);
    let a = id(&s, "A");
    assert!(s.move_point(a, 2.5, -1.0, 0.02, Some(1)));
    assert_eq!(inputs(&s), ["A := (2.5, -1)"]);
    // En annen rad regnes ut; punktet blir der det ble dratt.
    s.cas_eval(2, "1 + 1", CasMode::Exact);
    let moved = s.construction().objects().find(|o| o.name == "A").unwrap();
    assert_eq!(moved.value.as_point().map(|p| (p.x, p.y)), Some((2.5, -1.0)));
    // Den nye punktlinjen følger også et punkt uten egen rad.
    let mut t = crate::common::ten_digits();
    circle(&mut t);
    assert!(t.move_point(id(&t, "B"), 3.0, 0.0, 0.02, Some(1)));
    assert_eq!(new_points(&t.cas_rows()[0]).as_deref(), Some("Punkter: A = (0, 0), B = (3, 0)"));
}

#[test]
fn dragging_a_slider_updates_the_text_and_the_rows_after() {
    let mut s = crate::common::ten_digits();
    s.cas_eval(1, "a := 2", CasMode::Exact);
    assert!(matches!(s.cas_show(1, true), CasResult::Ok { .. }));
    s.cas_eval(2, "a^2", CasMode::Exact);
    assert_eq!(answer(&s.cas_rows()[1]).as_deref(), Some("4"));
    assert!(s.set_slider(id(&s, "a"), 3.0, Some(1)));
    assert_eq!(inputs(&s), ["a := 3", "a^2"]);
    assert_eq!(answer(&s.cas_rows()[1]).as_deref(), Some("9"));
}

#[test]
fn tool_rows_survive_saving_and_opening() {
    let mut s = crate::common::ten_digits();
    circle(&mut s);
    cas(&mut s, "point", &[(2.0, 2.0)]);
    let dir = std::env::temp_dir().join(format!("setika-test-{}-tool-rows", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("rader.setika");
    setika_doc::save(&s.to_document().unwrap(), &path).unwrap();
    let mut loaded = crate::common::ten_digits();
    loaded.load_document(&setika_doc::load(&path).unwrap()).unwrap();
    assert_eq!(inputs(&loaded), ["c := Sirkel(A, B)", "C := (2, 2)"]);
    assert_eq!(names(&loaded), names(&s));
    assert!(loaded.cas_rows().iter().all(|r| r.shown));
    assert!(loaded.cas_delete(1));
    assert_eq!(names(&loaded), ["C"]);
    std::fs::remove_dir_all(dir).ok();
}

#[test]
fn deleting_a_row_takes_the_points_it_made_and_one_undo_restores_all() {
    // Punktene verktøyet lagde under raden («Punkter»), går med raden.
    let mut s = crate::common::ten_digits();
    circle(&mut s);
    assert_eq!(new_points(&s.cas_rows()[0]).as_deref(), Some("Punkter: A = (0, 0), B = (4, 0)"));
    assert!(s.cas_delete(1));
    assert!(names(&s).is_empty() && inputs(&s).is_empty(), "{:?}", names(&s));
    assert!(s.undo());
    assert_eq!(names(&s), ["A", "B", "c"]);
    assert_eq!(inputs(&s), ["c := Sirkel(A, B)"]);
    assert!(s.cas_rows()[0].shown);
}

#[test]
fn undo_after_a_drag_restores_both_the_point_and_the_text() {
    let mut s = crate::common::ten_digits();
    cas(&mut s, "point", &[(1.0, 1.0)]);
    let a = id(&s, "A");
    assert!(s.move_point(a, 2.5, -1.0, 0.02, Some(1)));
    s.release_gesture(Some(1));
    assert!(s.undo());
    assert_eq!(inputs(&s), ["A := (1, 1)"]);
    let point = |s: &Session| {
        s.construction()
            .objects()
            .find(|o| o.name == "A")
            .unwrap()
            .value
            .as_point()
            .map(|p| (p.x, p.y))
    };
    assert_eq!(point(&s), Some((1.0, 1.0)));
    assert!(s.redo());
    assert_eq!(inputs(&s), ["A := (2.5, -1)"]);
    assert_eq!(point(&s), Some((2.5, -1.0)));
    assert!(s.undo());
    // En annen rad regnes ut; punktet blir der angringen satte det.
    s.cas_eval(2, "1 + 1", CasMode::Exact);
    assert_eq!(point(&s), Some((1.0, 1.0)));
    assert_eq!(inputs(&s)[0], "A := (1, 1)");
}

fn answer(row: &CasRowDto) -> Option<String> {
    row.result.first().map(|l| l.value.text.clone())
}

fn typed(s: &mut Session, rows: &[&str]) {
    for (i, text) in rows.iter().enumerate() {
        assert!(matches!(s.cas_eval(i + 1, text, CasMode::Exact), CasResult::Ok { .. }), "{text}");
    }
    let last = rows.len();
    assert!(matches!(s.cas_show(last, true), CasResult::Ok { .. }));
}

#[test]
fn a_circle_row_answers_with_its_equation_and_no_definition_tag() {
    let mut s = crate::common::ten_digits();
    typed(&mut s, &["A = (2, 3)", "B = (4, 6)", "c = Sirkel(A, B)"]);
    let row = &s.cas_rows()[2];
    assert!(row.figure && row.shown, "{row:?}");
    assert_eq!(answer(row).as_deref(), Some("(x - 2)^2 + (y - 3)^2 = 13"));
    assert_eq!(row.result[0].sign, setika_api::ResultSign::Gives);
}

#[test]
fn the_equation_is_exact_when_the_points_are() {
    let mut s = crate::common::ten_digits();
    typed(&mut s, &["A = (1/3, -2)", "B = (1/3 + 1/2, -2)", "c = Sirkel(A, B)"]);
    let row = &s.cas_rows()[2];
    assert_eq!(answer(row).as_deref(), Some("(x - 1/3)^2 + (y + 2)^2 = 1/4"), "{row:?}");
}

/// Sirkelen gjennom tre skrevne punkter er eksakt (#8 (d)); med et desimaltall blant punktene
/// står tallene i figuren.
#[test]
fn a_circle_through_three_points_is_exact_when_the_points_are() {
    let mut s = crate::common::ten_digits();
    typed(&mut s, &["A = (0, 0)", "B = (4, 0)", "C = (0, 3)", "c = Sirkel(A, B, C)"]);
    let row = &s.cas_rows()[3];
    assert_eq!(answer(row).as_deref(), Some("(x - 2)^2 + (y - 3/2)^2 = 25/4"), "{row:?}");
    assert_eq!(row.result[0].sign, setika_api::ResultSign::Gives);
    let mut s = crate::common::ten_digits();
    typed(&mut s, &["A = (0, 0)", "B = (4, 0)", "C = (0, 3.1)", "c = Sirkel(A, B, C)"]);
    let row = &s.cas_rows()[3];
    assert_eq!(row.result[0].sign, setika_api::ResultSign::Approx, "{row:?}");
}

#[test]
fn a_polygon_row_answers_with_the_area_and_a_point_row_with_the_point() {
    let mut s = crate::common::ten_digits();
    cas(&mut s, "polygon", &[(0.0, 0.0), (4.0, 0.0), (1.0, 3.0), (0.0, 0.0)]);
    assert_eq!(answer(&s.cas_rows()[0]).as_deref(), Some("trekant1 = 6"));
    let mut s = crate::common::ten_digits();
    cas(&mut s, "point", &[(1.0, 2.0)]);
    assert!(!s.cas_rows()[0].result.is_empty());
}
#[test]
fn a_tool_circle_with_decimal_points_answers_with_decimals() {
    let mut s = crate::common::ten_digits();
    cas(&mut s, "circle", &[(1.23, 0.0), (4.0, 0.0)]);
    let row = &s.cas_rows()[0];
    assert_eq!(answer(row).as_deref(), Some("(x - 1.23)^2 + y^2 = 7.6729"), "{row:?}");
}

/// V1: et verktøy som spør etter et tall, gir rad, og klikket og tallet er ett angresteg.
#[test]
fn a_tool_that_asks_for_a_value_gives_one_row_and_one_undo_step() {
    let mut s = crate::common::ten_digits();
    assert_eq!(click(&mut s, "circleRadius", 0.0, 0.0), ToolStatus::NeedsValue);
    assert_eq!(s.tool_value("3").status, ToolStatus::Created);
    assert_eq!(inputs(&s), ["c := Sirkel(A, 3)"]);
    assert!(s.cas_rows()[0].error.is_none());
    assert!(s.undo());
    assert!(names(&s).is_empty() && s.cas_rows().is_empty());
}

/// V5: vinkelen fra vinkelverktøyet står i grader i gradmodus, og i Standard, som viser målte
/// vinkler i grader (T2-C-2). Med radianer valgt står den i radianer, eksakt fra punktene.
#[test]
fn an_angle_from_the_tool_reads_in_degrees() {
    use setika_doc::AngleUnit;
    for (unit, want) in [
        (AngleUnit::Degrees, "α = 90°"),
        (AngleUnit::Standard, "α = 90°"),
        (AngleUnit::Radians, "α = π/2"),
    ] {
        let mut s = crate::common::ten_digits();
        let mut settings = s.settings();
        settings.angle_unit = unit;
        s.set_settings(settings);
        cas(&mut s, "angle", &[(4.0, 0.0), (0.0, 0.0), (0.0, 4.0)]);
        let row = &s.cas_rows()[0];
        assert_eq!(answer(row).as_deref(), Some(want), "{unit:?}: {row:?}");
    }
}

/// V6: et punkt på et objekt får en parameter som kan leses, og står der raden sier.
#[test]
fn a_point_on_an_object_has_a_readable_parameter() {
    let mut s = crate::common::ten_digits();
    circle(&mut s);
    cas(&mut s, "pointOnObject", &[(4.0 * 0.6, 4.0 * 0.8 + 0.013)]);
    let row = s.cas_rows()[1].input.clone();
    assert_eq!(row, "C := PunktPå(c, 53.2°)");
    let at = point_at(&s, "C");
    // En ny utregning av raden flytter ikke punktet.
    assert!(matches!(s.cas_eval(2, &row, CasMode::Exact), CasResult::Ok { .. }));
    assert_eq!(point_at(&s, "C"), at);
}

/// V6 for en implisitt kurve (E88): `PunktPå(c, x, y)` får også lesbare tall.
#[test]
fn a_point_on_an_implicit_curve_has_readable_numbers() {
    let mut s = crate::common::ten_digits();
    s.cas_eval(1, "c: y^2 = x^3 - x + 1", CasMode::Exact);
    cas(&mut s, "pointOnObject", &[(1.0, 1.013)]);
    let row = s.cas_rows()[1].input.clone();
    let Some(numbers) = row.strip_prefix("A := PunktPå(c, ").and_then(|r| r.strip_suffix(')'))
    else {
        panic!("{row}")
    };
    for number in numbers.split(", ") {
        assert!(number.len() <= 6, "{row}");
    }
    let at = point_at(&s, "A");
    assert!(matches!(s.cas_eval(2, &row, CasMode::Exact), CasResult::Ok { .. }));
    assert_eq!(point_at(&s, "A"), at);
}

/// E88: punktverktøyet på en `Kurve(…)` uten navn setter et punkt på kurven, som på en med navn.
#[test]
fn the_point_tool_on_an_unnamed_curve_puts_a_point_on_it() {
    for text in ["Kurve(t, t^2, t, 0, 2)", "c := Kurve(t, t^2, t, 0, 2)"] {
        let mut s = crate::common::ten_digits();
        s.cas_eval(1, text, CasMode::Exact);
        let shown = s.cas_show_with(1, true, setika_api::Sliders::Create);
        assert!(matches!(shown, CasResult::Ok { .. }), "{shown:?}");
        let curve = s.cas_rows()[0].output.clone().map(|o| o.text).unwrap_or_default();
        let curve = curve.split(" = ").next().unwrap_or_default().to_owned();
        cas(&mut s, "point", &[(1.0, 1.0)]);
        assert_eq!(s.cas_rows()[1].input, format!("A := Punkt({curve}(a))"), "{text}");
        let (x, y) = point_at(&s, "A").expect("A");
        assert!((x - 1.0).abs() < 1e-6 && (y - 1.0).abs() < 1e-6, "{text}: {x}, {y}");
        // Punktet følger kurven når det dras.
        let id = s.construction().find("A").unwrap();
        assert!(s.move_point(id.0, 1.5, 2.0, 0.01, None), "{text}");
        let (x, y) = point_at(&s, "A").expect("A");
        assert!((y - x * x).abs() < 1e-6, "{text}: {x}, {y}");
    }
}

#[test]
fn rows_using_new_points_say_they_come_from_the_figure() {
    // B1: punktene et verktøy lager, har ingen egen rad («Punkter»), så en rad som bruker dem,
    // merkes «Fra figuren».
    let mut s = crate::common::ten_digits();
    circle(&mut s);
    type_rows(&mut s, &["Avstand(A, B)"]);
    let row = &s.cas_rows()[1];
    let mark = row.from_figure.as_ref().map(|m| m.message.as_str());
    assert_eq!(
        (row.output.as_ref().map(|o| o.text.as_str()), mark),
        (Some("4"), Some("Fra figuren: A, B"))
    );
}

#[test]
fn fixed_length_segment_has_a_short_editable_row() {
    let mut s = crate::common::ten_digits();
    type_rows(&mut s, &["A = (1, 2)", "s := LinjestykkeMedLengde(A, 3)"]);
    assert_eq!(s.construction().len(), 2);
    assert!(s.cas_rows()[1].error.is_none());
    assert!(
        s.construction()
            .objects()
            .any(|o| o.name == "s" && o.kind == setika_geo::ObjectKind::Segment)
    );
}

#[test]
fn unknown_uppercase_call_and_symbolic_function_are_distinct() {
    let mut s = crate::common::ten_digits();
    type_rows(&mut s, &["Q*(3)"]);
    assert!(s.cas_rows()[0].error.is_none());
    // `Q(3)` og `f(x)` uten en funksjon med navnet krever `*` (G4).
    for text in ["Q(3)", "f(x)"] {
        assert!(
            matches!(
                s.cas_eval(2, text, CasMode::Exact),
                CasResult::Error { ref error, .. } if error.code == "parse.notAFunction"
            ),
            "{text}"
        );
    }
    assert_eq!(s.cas_rows().len(), 1);
}

#[test]
fn fixed_length_tool_writes_the_same_short_command() {
    let mut s = crate::common::ten_digits();
    assert_eq!(click(&mut s, "segmentFixed", 0., 0.), ToolStatus::NeedsValue);
    assert_eq!(s.tool_value("3").status, ToolStatus::Created);
    assert!(inputs(&s)[0].ends_with("LinjestykkeMedLengde(A, 3)"), "{:?}", inputs(&s));
}

#[test]
fn a_subtask_marker_does_not_keep_unused_circle_points_alive() {
    let mut s = crate::common::ten_digits();
    circle(&mut s);
    assert!(matches!(s.cas_eval(2, "b)", CasMode::Exact), CasResult::Ok { .. }));
    assert!(s.cas_delete(1));
    assert!(names(&s).is_empty(), "{:?}", names(&s));
    assert_eq!(inputs(&s), ["b)"]);
}

#[test]
fn the_graph_tangent_takes_one_click_on_a_function_row() {
    // D344: «Tangent» i Graf lager punktet på grafen og tangenten i det, med ett klikk.
    let mut s = crate::common::ten_digits();
    assert!(matches!(s.cas_eval(1, "f(x):=x^2", CasMode::Exact), CasResult::Ok { .. }));
    let r = s.tool_click(&ToolClick {
        tool: "graphTangent".into(),
        view: "graphics".into(),
        x: 1.0,
        y: 1.0,
        units_per_px: 0.02,
        object: None,
        x_range: None,
    });
    assert_eq!(r.status, ToolStatus::Created, "{r:?} {:?}", inputs(&s));
    // Punktet får sin egen rad over tangenten, og begge regnes uten feil.
    assert_eq!(inputs(&s), ["f(x):=x^2", "A := PunktPå(f, 1)", "l := Tangent(A, f)"]);
    assert!(s.cas_rows().iter().all(|r| r.error.is_none()), "{:?}", s.cas_rows());
    assert_eq!(names(&s), ["f", "A", "l"]);
    // Ett angresteg tar bort begge radene og objektene.
    assert!(s.undo());
    assert_eq!(inputs(&s), ["f(x):=x^2"]);
    assert_eq!(names(&s), ["f"]);
}

#[test]
fn rows_that_call_a_curve_or_a_space_point_follow_a_new_name() {
    // G4: det gamle navnet leses av samme slag som objektet, så `P(0.5)` er et kall på kurven og
    // `x(A)` en koordinat også i rommet.
    let rename = |s: &mut Session, from: &str, to: &str| {
        let patch = setika_api::ObjectPatch { name: Some(to.into()), ..Default::default() };
        let done = s.update_objects(&[id(s, from)], &patch);
        assert!(matches!(done, setika_api::InputResult::Ok { .. }), "{done:?}");
    };
    let mut s = crate::common::ten_digits();
    for (n, text) in ["P := Kurve(t, t^2, t, 0, 1)", "P(0.5)"].iter().enumerate() {
        assert!(matches!(s.cas_eval(n + 1, text, CasMode::Exact), CasResult::Ok { .. }), "{text}");
    }
    rename(&mut s, "P", "K");
    assert_eq!(inputs(&s)[1], "K(0.5)");
    s.set_surface(setika_api::SurfaceKind::Space);
    for (n, text) in
        ["A := (1, 2, 3)", "z(A) + 1", "v := Vektor((1, 2, 3))", "y(v)"].iter().enumerate()
    {
        assert!(matches!(s.cas_eval(n + 1, text, CasMode::Exact), CasResult::Ok { .. }), "{text}");
    }
    rename(&mut s, "A", "B");
    rename(&mut s, "v", "w");
    assert_eq!(inputs(&s)[1], "z(B) + 1");
    assert_eq!(inputs(&s)[3], "y(w)");
}
