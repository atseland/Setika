//! Visningsvalgene for grafikken og 3D hører til oppgaven (E80, Q50 O1): aksenavn, målestokk,
//! rutenett og akser. Avrunding, vinkelenhet og etiketter gjelder fortsatt hele dokumentet.

use serde_json::{Value, json};
use skolecas_api::Host;

use crate::common::{put, rpc};

fn settings(h: &mut Host) -> Value {
    rpc(h, "view_state", json!({}))["settings"].clone()
}

fn change(h: &mut Host, f: impl FnOnce(&mut Value)) {
    let mut settings = settings(h);
    f(&mut settings);
    rpc(h, "set_settings", json!({ "settings": settings }));
}

/// Egne akser: navn, ulåst målestokk, uten rutenett, og navn på x-aksen i 3D.
fn own_axes(h: &mut Host, name: &str, ratio: f64) {
    change(h, |s| {
        s["graphics"]["xLabel"] = json!(name);
        s["graphics"]["lockRatio"] = json!(false);
        s["graphics"]["ratio"] = json!(ratio);
        s["graphics"]["gridVisible"] = json!(false);
        s["graphics2"]["axesVisible"] = json!(false);
        s["spaceAxes"][0] = json!(name);
    });
}

fn task_ids(h: &mut Host) -> Vec<Value> {
    let list = rpc(h, "task_list", json!({}));
    list["tasks"].as_array().unwrap().iter().map(|t| t["id"].clone()).collect()
}

fn select(h: &mut Host, index: usize) {
    let id = task_ids(h)[index].clone();
    rpc(h, "task_select", json!({ "id": id }));
}

const WIDTH: f64 = 264.0;
const HEIGHT: f64 = 208.0;

/// Figuren i besvarelsen og PDF-en: SVG-en og forholdet mellom bredde og høyde i utsnittet.
fn answer_figure(h: &mut Host) -> (String, f64) {
    let args = json!({ "letter": null, "widthPx": WIDTH, "heightPx": HEIGHT });
    let figure = rpc(h, "answer_figure", args);
    let side = |name: &str| figure["bounds"][name].as_f64().unwrap();
    let aspect = (side("xmax") - side("xmin")) / (side("ymax") - side("ymin"));
    (figure["svg"].as_str().unwrap().to_owned(), aspect)
}

fn round(aspect: f64) -> bool {
    (aspect - WIDTH / HEIGHT).abs() < 1e-9
}

/// To oppgaver: «Tid» og en sirkel i den første, «Alder» og målestokk 2 i den andre.
fn two_tasks() -> Host {
    let mut h = Host::new(None);
    put(&mut h.session, "Sirkel((0, 0), 1)");
    own_axes(&mut h, "Tid", 3.0);
    change(&mut h, |s| s["graphics"]["lockRatio"] = json!(true));
    rpc(&mut h, "task_add", json!({}));
    put(&mut h.session, "Linje((0, 0), (1, 1))");
    own_axes(&mut h, "Alder", 2.0);
    h
}

#[test]
fn a_new_task_starts_with_the_default_view_and_the_documents_other_choices() {
    let mut h = Host::new(None);
    let defaults = settings(&mut h);
    own_axes(&mut h, "Tid", 3.0);
    change(&mut h, |s| s["angleUnit"] = json!("degrees"));
    rpc(&mut h, "task_add", json!({}));
    let new = settings(&mut h);
    for key in ["graphics", "graphics2", "spaceAxes"] {
        assert_eq!(new[key], defaults[key], "{key}");
    }
    assert_eq!(new["angleUnit"], "degrees");
}

#[test]
fn each_task_keeps_its_own_axes_on_screen_and_in_the_answer_figure() {
    let mut h = two_tasks();
    for (index, name, other, locked) in [(0, "Tid", "Alder", true), (1, "Alder", "Tid", false)] {
        select(&mut h, index);
        let shown = settings(&mut h);
        assert_eq!(shown["graphics"]["xLabel"], name);
        assert_eq!(shown["spaceAxes"][0], name);
        assert_eq!(shown["graphics"]["lockRatio"], locked);
        let (svg, aspect) = answer_figure(&mut h);
        assert!(svg.contains(&format!(">{name}<")), "{svg}");
        assert!(!svg.contains(&format!(">{other}<")), "{svg}");
        // Målestokk 2 loddrett per vannrett halverer høyden i utsnittet, sirkelen står i 1:1.
        assert_eq!(round(aspect), locked, "{aspect}");
    }
}

#[test]
fn the_document_wide_choices_still_follow_to_every_task() {
    let mut h = two_tasks();
    change(&mut h, |s| {
        s["angleUnit"] = json!("degrees");
        s["rounding"] = json!({ "mode": "decimals", "digits": 1 });
    });
    select(&mut h, 0);
    let first = settings(&mut h);
    assert_eq!(first["angleUnit"], "degrees");
    assert_eq!(first["rounding"]["digits"], 1);
    assert_eq!(first["graphics"]["xLabel"], "Tid");
}

#[test]
fn saving_and_opening_keeps_the_view_of_each_task() {
    let path = std::env::temp_dir().join(format!("skolecas-visning-{}.skcas", std::process::id()));
    let _ = std::fs::remove_file(&path);
    let mut h = two_tasks();
    let second = settings(&mut h);
    select(&mut h, 0);
    let first = settings(&mut h);
    h.save_to(path.clone()).unwrap();
    let mut other = Host::new(None);
    other.open(path.clone()).unwrap();
    std::fs::remove_file(path).unwrap();
    assert_eq!(settings(&mut other), first);
    select(&mut other, 1);
    assert_eq!(settings(&mut other), second);
}

#[test]
fn undo_takes_back_the_view_of_the_task_only() {
    let mut h = Host::new(None);
    rpc(&mut h, "task_add", json!({}));
    let fresh = settings(&mut h);
    change(&mut h, |s| s["graphics"]["xLabel"] = json!("Alder"));
    select(&mut h, 0);
    change(&mut h, |s| s["graphics"]["xLabel"] = json!("Tid"));
    change(&mut h, |s| s["angleUnit"] = json!("degrees"));
    select(&mut h, 1);
    // Steget i oppgave 2 gjaldt bare visningen, så vinkelenheten fra oppgave 1 står.
    rpc(&mut h, "undo", json!({}));
    let second = settings(&mut h);
    assert_eq!(second["graphics"], fresh["graphics"]);
    assert_eq!(second["angleUnit"], "degrees");
    select(&mut h, 0);
    assert_eq!(settings(&mut h)["graphics"]["xLabel"], "Tid");
    assert_eq!(settings(&mut h)["angleUnit"], "degrees");
    select(&mut h, 1);
    rpc(&mut h, "redo", json!({}));
    assert_eq!(settings(&mut h)["graphics"]["xLabel"], "Alder");
    assert_eq!(settings(&mut h)["angleUnit"], "degrees");
    select(&mut h, 0);
    assert_eq!(settings(&mut h)["graphics"]["xLabel"], "Tid");
}

#[test]
fn undoing_a_document_choice_leaves_the_unsaved_view_of_another_task_unsaved() {
    let path = std::env::temp_dir().join(format!("skolecas-ulagret-{}.skcas", std::process::id()));
    let _ = std::fs::remove_file(&path);
    let mut h = Host::new(None);
    rpc(&mut h, "task_add", json!({}));
    h.save_to(path.clone()).unwrap();
    change(&mut h, |s| s["graphics"]["xLabel"] = json!("Alder"));
    select(&mut h, 0);
    change(&mut h, |s| s["angleUnit"] = json!("degrees"));
    rpc(&mut h, "undo", json!({}));
    std::fs::remove_file(path).unwrap();
    assert!(h.dirty(), "aksenavnet i oppgave 2 er ikke lagret");
    select(&mut h, 1);
    rpc(&mut h, "undo", json!({}));
    assert!(!h.dirty());
}
