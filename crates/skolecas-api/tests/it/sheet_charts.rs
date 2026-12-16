//! Diagrammene i regnearket: enheter, «Vis verdier», forslaget til aksenavn og lagringen (B30).

use serde_json::{Value, json};
use skolecas_api::Host;

use crate::common::rpc;

fn chart(h: &mut Host, range: &str, kind: &str, extra: Value) -> Value {
    let mut args = json!({
        "range": range, "kind": kind, "title": "", "x": "", "y": "", "xUnit": "", "yUnit": "",
        "showValues": false, "frequency": false, "valueNote": "",
    });
    for (key, value) in extra.as_object().unwrap() {
        args[key] = value.clone();
    }
    rpc(h, "sheet_chart", args)
}

fn charts(h: &mut Host) -> Value {
    rpc(h, "sheet_view", json!({ "row": 0, "rows": 1, "col": 0, "cols": 1 }))["charts"].clone()
}

#[test]
fn values_are_off_until_chosen_and_units_follow_the_axis_names() {
    let mut h = Host::new(None);
    h.session.sheet_paste("A1", "År\tElever\n2020\t1200\n2021\t1500").unwrap();
    let reply = chart(&mut h, "A1:B3", "column", json!({ "x": "År", "yUnit": " elever " }));
    assert!(reply["error"].is_null(), "{reply}");
    let view = &charts(&mut h)[0];
    assert_eq!(view["x"], "År");
    assert_eq!(view["y"], "(elever)");
    assert_eq!(view["valueLabels"], json!([]));
    assert_eq!(view["valueNote"], "");
    let reply = chart(
        &mut h,
        "A1:B3",
        "line",
        json!({ "y": "Elever", "yUnit": "elever per år", "showValues": true, "valueNote": "x" }),
    );
    assert!(reply["error"].is_null(), "{reply}");
    let view = &charts(&mut h)[1];
    assert_eq!(view["y"], "Elever (elever per år)");
    assert_eq!(view["valueLabels"], json!([["1200"], ["1500"]]));
    // Bare histogrammet sier hvilket tall som står der.
    assert_eq!(view["valueNote"], "");
    assert_eq!(
        chart(&mut h, "A1:B3", "line", json!({ "xUnit": "a".repeat(65) }))["error"]["code"],
        "sheet.chartData"
    );
}

#[test]
fn values_are_written_like_the_cells_and_pie_shows_percent() {
    let mut h = Host::new(None);
    h.session.sheet_paste("A1", "a\t1000\t0.5\nb\t2000\t=1/4").unwrap();
    for (range, property) in [("B1:B2", "thousands"), ("C1:C2", "percent")] {
        rpc(&mut h, "sheet_style", json!({ "range": range, "property": property, "value": "1" }));
    }
    assert!(chart(&mut h, "A1:C2", "stacked", json!({ "showValues": true }))["error"].is_null());
    assert!(chart(&mut h, "A1:B2", "pie", json!({ "showValues": true }))["error"].is_null());
    let view = charts(&mut h);
    assert_eq!(view[0]["valueLabels"], json!([["1\u{202f}000", "50%"], ["2\u{202f}000", "25%"]]));
    assert_eq!(view[1]["valueLabels"], json!([["33.333%"], ["66.667%"]]));
}

#[test]
fn histogram_shows_frequency_or_density_and_says_which() {
    let mut h = Host::new(None);
    h.session.sheet_paste("A1", "[0, 3>\t2\n[3, 8>\t10").unwrap();
    for (frequency, note) in [(true, "Frekvens"), (false, "Tetthet")] {
        let extra = json!({ "showValues": true, "frequency": frequency, "valueNote": note });
        assert!(chart(&mut h, "A1:B2", "histogram", extra)["error"].is_null());
    }
    let view = charts(&mut h);
    assert_eq!(view[0]["valueLabels"], json!([["2"], ["10"]]));
    assert_eq!(view[0]["valueNote"], "Frekvens");
    assert_eq!(view[1]["valueLabels"], json!([["0.667"], ["2"]]));
    assert_eq!(view[1]["valueNote"], "Tetthet");
}

#[test]
fn headers_suggest_axis_names() {
    let mut h = Host::new(None);
    h.session.sheet_paste("A1", "Alder\tAntall\tAndre\n1\t2\t3").unwrap();
    h.session.sheet_paste("E1", "1\t2\n3\t4").unwrap();
    let headers =
        |h: &mut Host, range: &str| rpc(h, "sheet_chart_headers", json!({ "range": range }));
    assert_eq!(headers(&mut h, "A1:B2"), json!({ "x": "Alder", "y": "Antall" }));
    // Med flere serier har y-aksen ikke ett navn.
    assert_eq!(headers(&mut h, "A1:C2"), json!({ "x": "Alder", "y": "" }));
    for range in ["E1:F2", "A1:A2", "A1", "tull"] {
        assert_eq!(headers(&mut h, range), json!({ "x": "", "y": "" }), "{range}");
    }
}

#[test]
fn the_choices_are_saved_and_undone_with_the_chart() {
    let path = std::env::temp_dir().join(format!("skolecas-diagram-{}.skcas", std::process::id()));
    let _ = std::fs::remove_file(&path);
    let mut h = Host::new(None);
    h.session.sheet_paste("A1", "[0, 5>\t10").unwrap();
    let extra = json!({
        "x": "Alder", "xUnit": "år", "y": "Frekvenstetthet", "yUnit": "elever per år",
        "showValues": true, "frequency": true, "valueNote": "Tall på søylene: frekvens",
    });
    assert!(chart(&mut h, "A1:B1", "histogram", extra)["error"].is_null());
    let before = charts(&mut h);
    h.save_to(path.clone()).unwrap();
    let mut other = Host::new(None);
    other.open(path.clone()).unwrap();
    std::fs::remove_file(path).unwrap();
    assert_eq!(charts(&mut other), before);
    assert_eq!(before[0]["x"], "Alder (år)");
    assert_eq!(before[0]["y"], "Frekvenstetthet (elever per år)");
    assert_eq!(before[0]["valueLabels"], json!([["10"]]));
    assert!(h.session.undo());
    assert_eq!(charts(&mut h), json!([]));
    assert!(h.session.redo());
    assert_eq!(charts(&mut h), before);
}
