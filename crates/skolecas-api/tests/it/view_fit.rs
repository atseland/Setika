//! «Vis alt» i grafikkvinduet (A4, B22): utsnittet som rammer inn alle objektene, med samme
//! regel som figuren i besvarelsen.

use crate::common::{put, rpc};
use serde_json::{Value, json};
use skolecas_api::Host;

fn fit(host: &mut Host, ratio: f64) -> Value {
    rpc(host, "view_fit", json!({ "widthPx": 900.0, "heightPx": 600.0, "ratio": ratio }))
}

fn inside(bounds: &Value, x: f64, y: f64) -> bool {
    let b = |k: &str| bounds[k].as_f64().unwrap();
    b("xmin") < x && x < b("xmax") && b("ymin") < y && y < b("ymax")
}

fn host_with(rows: &[&str]) -> Host {
    let mut host = Host::new(None);
    for text in rows {
        put(&mut host.session, text);
    }
    host
}

#[test]
fn fit_holds_all_points_and_a_far_vertex() {
    let mut host = host_with(&["A := (-30, 4)", "B := (80, -20)", "f(x) := (x - 50)^2 + 7"]);
    let v = fit(&mut host, 1.0);
    for (x, y) in [(-30., 4.), (80., -20.), (50., 7.)] {
        assert!(inside(&v, x, y), "{v}");
    }
    // Sideforholdet følger vinduet, så en enhet er like lang begge veier.
    let span = |lo: &str, hi: &str| v[hi].as_f64().unwrap() - v[lo].as_f64().unwrap();
    assert!((span("xmin", "xmax") / span("ymin", "ymax") - 1.5).abs() < 1e-9, "{v}");
}

#[test]
fn fit_follows_the_vertical_scale() {
    let mut host = host_with(&["A := (0, 0)", "B := (10, 100)"]);
    let even = fit(&mut host, 1.0);
    let stretched = fit(&mut host, 10.0);
    let height = |v: &Value| v["ymax"].as_f64().unwrap() - v["ymin"].as_f64().unwrap();
    let width = |v: &Value| v["xmax"].as_f64().unwrap() - v["xmin"].as_f64().unwrap();
    // Høyden følger innholdet; med loddrett målestokk 10 ganger den vannrette rommer vinduet ti
    // ganger mer vannrett i enheter.
    assert!((width(&stretched) / height(&stretched) - 15.0).abs() < 1e-9, "{stretched}");
    assert!((height(&stretched) - height(&even)).abs() < 1e-9, "{stretched} {even}");
    assert!((width(&stretched) / width(&even) - 10.0).abs() < 1e-9, "{stretched} {even}");
    assert!(inside(&stretched, 10.0, 100.0) && inside(&stretched, 0.0, 0.0), "{stretched}");
}

#[test]
fn fit_of_nothing_keeps_the_view_and_refuses_bad_sizes() {
    let mut host = host_with(&["2 + 3"]);
    assert_eq!(fit(&mut host, 1.0), Value::Null);
    let bad = json!({ "widthPx": 0.0, "heightPx": 600.0, "ratio": 1.0 });
    assert!(skolecas_api::rpc::call(&mut host, "view_fit", bad).is_err());
}

#[test]
fn fit_skips_what_is_hidden() {
    let mut host = host_with(&["A := (1, 2)", "B := (500, 500)"]);
    rpc(&mut host, "cas_show", json!({ "row": 2, "shown": false }));
    let v = fit(&mut host, 1.0);
    assert!(inside(&v, 1.0, 2.0) && !inside(&v, 500.0, 500.0), "{v}");
}

#[test]
fn fit_shows_a_vertical_line_and_a_graph_next_to_a_point() {
    let mut host = host_with(&["l := Linje((20, 0), (20, 5))"]);
    let v = fit(&mut host, 1.0);
    assert!(inside(&v, 20.0, 0.0), "{v}");
    let mut host = host_with(&["A := (0, 0)", "f(x) := 50"]);
    let v = fit(&mut host, 1.0);
    assert!(inside(&v, 0.0, 50.0) && inside(&v, 0.0, 0.0), "{v}");
}
