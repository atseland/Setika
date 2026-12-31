//! Regnearket som del av konstruksjonen.

use setika_geo::spreadsheet::{CellRef, Value};
use setika_geo::{Construction, GeoError, GeoValue, Point2, SheetChart};

fn at(cell: &str) -> CellRef {
    cell.parse().expect("gyldig celle")
}

fn set(c: &mut Construction, cell: &str, text: &str) -> Result<(), GeoError> {
    c.edit_sheet(|sheet, env| {
        sheet.set(at(cell), text, env);
        Ok(())
    })
}

fn input(c: &mut Construction, text: &str) -> Result<(), GeoError> {
    let expr = c.parse(text).expect("gyldig inntasting");
    c.input(expr).map(drop)
}

fn number(c: &Construction, name: &str) -> Option<f64> {
    c.value(c.find(name).expect("objektet finnes")).and_then(GeoValue::as_number)
}

fn point(c: &Construction, name: &str) -> Option<Point2> {
    c.value(c.find(name).expect("objektet finnes")).and_then(GeoValue::as_point)
}

fn cell(c: &Construction, name: &str) -> Value {
    c.sheet().value(at(name)).clone()
}

fn chart(first: &str, last: &str, anchor: &str) -> SheetChart {
    SheetChart {
        first: at(first),
        last: at(last),
        anchor: at(anchor),
        kind: "grouped".into(),
        title: String::new(),
        x: String::new(),
        y: String::new(),
        show_values: false,
        frequency: false,
        value_note: String::new(),
    }
}

#[test]
fn formulas_follow_objects_and_objects_follow_cells() {
    let mut c = Construction::new();
    input(&mut c, "a = 2").unwrap();
    set(&mut c, "A1", "=a*10").unwrap();
    input(&mut c, "b = A1 + 1").unwrap();
    set(&mut c, "B1", "=b*2").unwrap();
    assert_eq!(number(&c, "b"), Some(21.0));
    assert_eq!(cell(&c, "B1"), Value::Number(42.0));
    assert!(c.find("A1").is_none(), "en cellereferanse blir ikke en glider");

    let a = c.find("a").unwrap();
    c.set_number(a, 3.0).unwrap();
    assert_eq!(number(&c, "b"), Some(31.0));
    assert_eq!(cell(&c, "B1"), Value::Number(62.0));

    assert!(c.undo());
    assert_eq!(number(&c, "b"), Some(21.0));
    assert_eq!(cell(&c, "B1"), Value::Number(42.0));
    assert!(c.redo());
    assert_eq!(cell(&c, "B1"), Value::Number(62.0));
}

#[test]
fn functions_and_points_read_cells() {
    let mut c = Construction::new();
    set(&mut c, "A1", "2").unwrap();
    set(&mut c, "B1", "5").unwrap();
    input(&mut c, "f(x) = A1*x").unwrap();
    input(&mut c, "P = (A1, B1)").unwrap();
    set(&mut c, "C1", "=f(10)").unwrap();
    assert_eq!(cell(&c, "C1"), Value::Number(20.0));
    set(&mut c, "A1", "3").unwrap();
    assert_eq!(cell(&c, "C1"), Value::Number(30.0));
    assert_eq!(point(&c, "P"), Some(Point2::new(3.0, 5.0)));
    set(&mut c, "A1", "").unwrap();
    assert_eq!(point(&c, "P"), None);
}

#[test]
fn symbolic_definitions_read_cells() {
    let mut c = Construction::new();
    set(&mut c, "A1", "3").unwrap();
    input(&mut c, "f(x) = Deriver(A1*x^2)").unwrap();
    let f = c.find("f").unwrap();
    assert_eq!(c.eval_function(f, &[2.0]), Some(12.0));
    set(&mut c, "A1", "5").unwrap();
    assert_eq!(c.eval_function(f, &[2.0]), Some(20.0));
}

#[test]
fn cycles_through_objects_are_rejected() {
    let mut c = Construction::new();
    set(&mut c, "A1", "1").unwrap();
    input(&mut c, "b = A1 + 1").unwrap();
    let before = c.revision();
    assert_eq!(set(&mut c, "A1", "=b"), Err(GeoError::Cycle));
    assert_eq!(c.revision(), before);
    assert_eq!(cell(&c, "A1"), Value::Number(1.0));
    set(&mut c, "A2", "=b").unwrap();
    assert_eq!(input(&mut c, "b = A2"), Err(GeoError::Cycle));
    assert_eq!(number(&c, "b"), Some(2.0));
}

#[test]
fn cycles_through_ranges_and_chains_of_objects_are_rejected() {
    let mut c = Construction::new();
    for row in 1..=40 {
        set(&mut c, &format!("A{row}"), "1").unwrap();
    }
    set(&mut c, "B1", "=Sum(A1:A40)").unwrap();
    input(&mut c, "p = B1 * 2").unwrap();
    input(&mut c, "q = p + 1").unwrap();
    // Et område som dekker en celle som bygger på objektet, lukker sirkelen.
    assert_eq!(set(&mut c, "A25", "=q"), Err(GeoError::Cycle));
    assert_eq!(set(&mut c, "A25", "=Sum(B1:B3)"), Ok(()));
    assert!(matches!(cell(&c, "B1"), Value::Error(_)), "sirkelen går bare gjennom arket");
    set(&mut c, "A25", "1").unwrap();
    assert_eq!(number(&c, "q"), Some(81.0));
    // En tom celle i et område bygger ikke på noe, så den lukker ingen sirkel.
    input(&mut c, "r = C50 + 1").unwrap();
    assert_eq!(set(&mut c, "D1", "=Sum(C1:C99) + r"), Ok(()));
    assert_eq!(set(&mut c, "C50", "=D1"), Err(GeoError::Cycle));
}

#[test]
fn circles_inside_the_sheet_stay_in_the_sheet() {
    let mut c = Construction::new();
    input(&mut c, "a = 1").unwrap();
    set(&mut c, "A1", "=B1 + a").unwrap();
    set(&mut c, "B1", "=A1").unwrap();
    assert!(matches!(cell(&c, "A1"), Value::Error(_)));
}

#[test]
fn inserted_rows_move_references() {
    let mut c = Construction::new();
    set(&mut c, "A1", "7").unwrap();
    set(&mut c, "A2", "=A1*2").unwrap();
    input(&mut c, "b = A2").unwrap();
    c.shift_sheet(true, false, 0, 1).unwrap();
    assert_eq!(c.sheet().input(at("A3")), "=A2*2");
    assert_eq!(number(&c, "b"), Some(14.0));
    set(&mut c, "A2", "8").unwrap();
    assert_eq!(number(&c, "b"), Some(16.0));
    c.shift_sheet(true, true, 2, 1).unwrap();
    assert_eq!(number(&c, "b"), None);
}

/// A1: klipp og lim flytter cellene. Objekter, vilkår og diagrammer som viser til dem, følger med,
/// i ett angresteg. Er kilden skrevet på nytt eller i et annet ark, er det ingen flytting.
#[test]
fn moved_cells_take_objects_and_charts_along() {
    let mut c = Construction::new();
    set(&mut c, "A1", "3").unwrap();
    set(&mut c, "B1", "4").unwrap();
    input(&mut c, "P = (A1, B1)").unwrap();
    let p = c.find("P").unwrap();
    let shown_when = c.parse("A1 > 2").unwrap();
    c.set_condition(p, Some(shown_when)).unwrap();
    let mut extras = c.sheet_extras().clone();
    extras.charts.push(chart("A1", "B1", "D1"));
    c.set_sheet_extras(extras).unwrap();
    let cut = |c: &mut Construction| {
        let clip = c.sheet().clip("A1:B1".parse().unwrap());
        c.edit_sheet(|sheet, env| {
            sheet.clear("A1:B1".parse().unwrap(), env);
            Ok(())
        })
        .unwrap();
        clip
    };
    let charted = |c: &Construction| {
        let chart = &c.sheet_extras().charts[0];
        (chart.first, chart.last, chart.anchor)
    };

    let clip = cut(&mut c);
    assert!(c.move_cells(&clip, at("C5"), Some(1)).unwrap().is_some());
    assert_eq!(point(&c, "P"), Some(Point2::new(3.0, 4.0)));
    assert_eq!(charted(&c), (at("C5"), at("D5"), at("D1")));
    set(&mut c, "C5", "1").unwrap();
    assert_eq!(point(&c, "P"), Some(Point2::new(1.0, 4.0)));
    assert!(!c.is_shown(p), "vilkåret leser C5");
    // Angre skrivingen, innlimingen og klippingen.
    for _ in 0..3 {
        assert!(c.undo());
    }
    assert_eq!(point(&c, "P"), Some(Point2::new(3.0, 4.0)));
    assert_eq!(charted(&c), (at("A1"), at("B1"), at("D1")));

    for (rewritten, cut_here) in [(true, true), (false, false)] {
        let mut c = c.clone();
        let clip = cut(&mut c);
        if rewritten {
            set(&mut c, "A1", "8").unwrap();
        }
        assert!(c.move_cells(&clip, at("C5"), cut_here.then_some(1)).unwrap().is_none());
        assert_eq!(c.sheet().input(at("C5")), "3");
        assert_eq!(charted(&c), (at("A1"), at("B1"), at("D1")));
    }
}

#[test]
fn an_object_cannot_take_over_a_referenced_cell_name() {
    let mut c = Construction::new();
    set(&mut c, "A1", "1").unwrap();
    input(&mut c, "b = A1").unwrap();
    assert_eq!(input(&mut c, "A1 = 5"), Err(GeoError::NameInUse("A1".to_owned())));
}

#[test]
fn saved_content_is_restored() {
    let mut c = Construction::new();
    set(&mut c, "A1", "4").unwrap();
    input(&mut c, "b = A1 * 2").unwrap();
    set(&mut c, "B2", "=b + 1").unwrap();
    c.set_column_width(1, Some(150)).unwrap();
    let records = c.export().unwrap();
    let mut loaded = Construction::import(&records, Vec::new()).unwrap();
    loaded.import_sheet(c.export_sheet(), c.column_widths().clone()).unwrap();
    assert_eq!(number(&loaded, "b"), Some(8.0));
    assert_eq!(cell(&loaded, "B2"), Value::Number(9.0));
    assert_eq!(loaded.column_widths().get(&1), Some(&150));
    assert!(!loaded.can_undo());
}

#[test]
fn the_first_formulas_in_an_empty_sheet_know_the_object_names() {
    let mut c = Construction::new();
    input(&mut c, "fart := 3").unwrap();
    input(&mut c, "P = (4, 1)").unwrap();
    set(&mut c, "A1", "=fart*2").unwrap();
    set(&mut c, "A2", "=x(P)").unwrap();
    assert_eq!(cell(&c, "A1"), Value::Number(6.0));
    assert_eq!(cell(&c, "A2"), Value::Number(4.0));

    let records = c.export().unwrap();
    let mut loaded = Construction::import(&records, Vec::new()).unwrap();
    loaded.import_sheet(c.export_sheet(), Default::default()).unwrap();
    assert_eq!(cell(&loaded, "A1"), Value::Number(6.0));
    assert_eq!(cell(&loaded, "A2"), Value::Number(4.0));
}

#[test]
fn formulas_in_a_document_without_objects_know_the_commands() {
    let mut c = Construction::new();
    set(&mut c, "A1", "=Normal(0, 1, 0)").unwrap();
    set(&mut c, "A2", "=A1*2").unwrap();
    let value = cell(&c, "A1");
    assert!(matches!(value, Value::Number(v) if (v - 0.5).abs() < 1e-9), "{value:?}");
}

#[test]
fn review_chart_range_tracks_deletions() {
    let mut c = Construction::new();
    let mut extras = c.sheet_extras().clone();
    extras.charts.push(chart("C3", "E5", "F3"));
    c.set_sheet_extras(extras).unwrap();
    c.shift_sheet(true, true, 0, 3).unwrap();
    c.shift_sheet(false, true, 4, 2).unwrap();
    let chart = &c.sheet_extras().charts[0];
    assert_eq!((chart.first, chart.last), (at("C1"), at("D2")));
    c.shift_sheet(false, true, 2, 2).unwrap();
    assert!(c.sheet_extras().charts.is_empty());
}

#[test]
fn review_marker_stays_before_next_row() {
    let mut c = Construction::new();
    let mut extras = c.sheet_extras().clone();
    extras.markers.insert(2, "a".into());
    c.set_sheet_extras(extras).unwrap();
    c.shift_sheet(true, true, 2, 1).unwrap();
    assert_eq!(c.sheet_extras().markers[&2], "a");
}

/// E44 (3): slettes alle radene til en deloppgave, forsvinner skilleren, og den neste deloppgaven
/// begynner der. Skillerne slås aldri sammen.
#[test]
fn e44_deleting_a_whole_subtask_removes_its_marker() {
    let mut c = Construction::new();
    set(&mut c, "A2", "7").unwrap();
    set(&mut c, "A4", "8").unwrap();
    let mut extras = c.sheet_extras().clone();
    extras.markers.extend([(1, "a".into()), (3, "b".into()), (5, "c".into())]);
    c.set_sheet_extras(extras).unwrap();
    c.shift_sheet(true, true, 1, 2).unwrap();
    let markers: Vec<_> = c.sheet_extras().markers.iter().map(|(r, l)| (*r, l.as_str())).collect();
    assert_eq!(markers, [(1, "b"), (3, "c")]);
    assert_eq!(c.sheet().input(at("A2")), "8");
    // En deloppgave som bare mister noen rader, beholder skilleren.
    c.shift_sheet(true, true, 2, 1).unwrap();
    let markers: Vec<_> = c.sheet_extras().markers.iter().map(|(r, l)| (*r, l.as_str())).collect();
    assert_eq!(markers, [(1, "b"), (2, "c")]);
}
