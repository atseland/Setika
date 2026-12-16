//! «Vis alt» i grafikkvinduet (A4, B22): utsnittet som rammer inn alle objektene, med samme
//! regel som figuren i besvarelsen.

use crate::common::{put, rpc};
use serde_json::{Value, json};
use setika_api::Host;

fn fit_with_ratio(host: &mut Host, ratio: f64) -> Value {
    rpc(host, "view_fit", json!({ "widthPx": 900.0, "heightPx": 600.0, "ratio": ratio }))
}

/// Utsnittet «Vis alt» gir (`null` når ingenting vises).
fn fit(host: &mut Host, ratio: f64) -> Value {
    fit_with_ratio(host, ratio).get("bounds").cloned().unwrap_or(Value::Null)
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
    let mut host = host_with(&["A := (0, 0)", "B := (10, 12)"]);
    let even = fit(&mut host, 1.0);
    let stretched = fit(&mut host, 10.0);
    let height = |v: &Value| v["ymax"].as_f64().unwrap() - v["ymin"].as_f64().unwrap();
    let width = |v: &Value| v["xmax"].as_f64().unwrap() - v["xmin"].as_f64().unwrap();
    // Høyden følger innholdet; med loddrett målestokk 10 ganger den vannrette rommer vinduet ti
    // ganger mer vannrett i enheter.
    assert!((width(&stretched) / height(&stretched) - 15.0).abs() < 1e-9, "{stretched}");
    assert!((height(&stretched) - height(&even)).abs() < 1e-9, "{stretched} {even}");
    assert!((width(&stretched) / width(&even) - 10.0).abs() < 1e-9, "{stretched} {even}");
    assert!(inside(&stretched, 10.0, 12.0) && inside(&stretched, 0.0, 0.0), "{stretched}");
}

#[test]
fn fit_of_nothing_keeps_the_view_and_refuses_bad_sizes() {
    let mut host = host_with(&["2 + 3"]);
    assert_eq!(fit(&mut host, 1.0), Value::Null);
    let bad = json!({ "widthPx": 0.0, "heightPx": 600.0, "ratio": 1.0 });
    assert!(setika_api::rpc::call(&mut host, "view_fit", bad).is_err());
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

fn ratio_of(host: &mut Host, ratio: f64) -> f64 {
    fit_with_ratio(host, ratio)["ratio"].as_f64().unwrap()
}

fn width_over_height(v: &Value) -> f64 {
    let d = |lo: &str, hi: &str| v[hi].as_f64().unwrap() - v[lo].as_f64().unwrap();
    d("xmin", "xmax") / d("ymin", "ymax")
}

/// B25: en funksjon som bare blir en stripe med lik målestokk, får ulik målestokk, så grafen
/// fyller vinduet.
#[test]
fn a_narrow_strip_gets_unequal_axes_and_fills_the_window() {
    let mut host = host_with(&["f(x) := x^2 - 4, 0 <= x <= 30"]);
    let reply = fit_with_ratio(&mut host, 1.0);
    let ratio = reply["ratio"].as_f64().unwrap();
    // Høyden (opp mot 896) er mye større enn bredden: en enhet er kortere loddrett enn vannrett.
    assert!(ratio < 0.1, "{reply}");
    let bounds = &reply["bounds"];
    assert!(inside(bounds, 0.0, -4.0) && inside(bounds, 30.0, 896.0), "{reply}");
    // Rammen fyller vinduet (900 × 600): bredde per høyde i enheter er målestokken ganger vinduet.
    assert!((width_over_height(bounds) - 1.5 * ratio).abs() < 1e-9, "{reply}");
}

/// En sirkel med samme proporsjoner forblir 1:1, og det samme gjør kjeglesnitt, mangekanter og
/// vinkler.
#[test]
fn forms_that_stretching_would_distort_stay_equal() {
    for rows in [
        &["c := Sirkel((15, 0), 15)", "A := (15, 900)"][..],
        &["A := (0, 0)", "B := (30, 0)", "C := (15, 900)", "t := Mangekant(A, B, C)"][..],
        &["A := (0, 0)", "B := (30, 0)", "C := (15, 900)", "v := Vinkel(A, B, C)"][..],
    ] {
        let mut host = host_with(rows);
        let reply = fit_with_ratio(&mut host, 1.0);
        assert_eq!(reply["ratio"].as_f64(), Some(1.0), "{rows:?}: {reply}");
        assert!((width_over_height(&reply["bounds"]) - 1.5).abs() < 1e-9, "{rows:?}: {reply}");
    }
}

/// En vanlig parabel som allerede passer i vinduet, og punkter, forblir 1:1.
#[test]
fn an_ordinary_graph_keeps_equal_axes() {
    let mut host = host_with(&["f(x) := x^2 - 4"]);
    assert_eq!(ratio_of(&mut host, 1.0), 1.0);
    let mut host = host_with(&["A := (0, 0)", "B := (10, 12)"]);
    assert_eq!(ratio_of(&mut host, 1.0), 1.0);
}

/// En målestokk eleven har valgt (annet enn 1) overstyres aldri; med 1 velges en ny igjen.
#[test]
fn a_scale_the_student_chose_is_never_overridden() {
    let mut host = host_with(&["f(x) := x^2 - 4, 0 <= x <= 30"]);
    assert_eq!(ratio_of(&mut host, 2.0), 2.0);
    assert_eq!(ratio_of(&mut host, 0.5), 0.5);
    assert!(ratio_of(&mut host, 1.0) < 0.1);
}

/// E57: to nesten parallelle linjer møtes en million enheter ute. Rammen holdes rundt det eleven
/// kan se forskjell på, mens en skjæring som ligger rimelig nær, kommer med.
#[test]
fn a_crossing_far_out_does_not_stretch_the_frame() {
    let mut host = host_with(&["f(x) := x", "g(x) := 1.000001x + 1"]);
    let v = fit(&mut host, 1.0);
    let width = v["xmax"].as_f64().unwrap() - v["xmin"].as_f64().unwrap();
    assert!(width < 100.0, "{v}");
    assert!(inside(&v, 0.0, 0.0) && inside(&v, 0.0, 1.0), "{v}");
    let mut host = host_with(&["f(x) := x", "g(x) := x/2 + 10"]);
    let v = fit(&mut host, 1.0);
    assert!(inside(&v, 20.0, 20.0), "{v}");
    let mut host = host_with(&["f(x) := 50x + 200", "g(x) := 75x"]);
    let v = fit(&mut host, 1.0);
    assert!(inside(&v, 8.0, 600.0) && inside(&v, 0.0, 200.0), "{v}");
}
