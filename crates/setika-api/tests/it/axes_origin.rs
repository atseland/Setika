//! E80: aksene følger det som er synlig. En sending til grafikken som kommer alene, setter aksenavn
//! og målestokk og husker objektene (`axes_from`). Er det ikke synlig, går aksene tilbake til x/y
//! og 1:1; en sirkel låser 1:1; elevens egne valg står (`panels/axes_origin.rs`).

use serde_json::{Value, json};
use setika_api::Host;

use crate::common::rpc;

const LABEL: &str = "Relativ frekvenstetthet";

fn eval(h: &mut Host, text: &str) -> Value {
    let row = h.session.cas_rows().len() + 1;
    let reply = rpc(h, "cas_eval", json!({ "row": row, "text": text, "mode": "exact" }));
    assert!(reply["row"]["error"].is_null(), "{text}: {reply}");
    reply
}

/// Et histogram sendt alene, slik grensesnittet gjør det; gir raden det står på.
fn sent_histogram(h: &mut Host) -> usize {
    h.session.sheet_paste("A1", "[0, 3>\t6\n[3, 8>\t10\n[8, 10>\t4").unwrap();
    let args = json!({
        "range": "A1:B3", "kind": "histogram", "title": "", "x": "", "y": "", "xUnit": "",
        "yUnit": "", "showValues": false, "frequency": false, "valueNote": "",
    });
    assert!(rpc(h, "sheet_chart", args)["error"].is_null());
    let mut settings = serde_json::to_value(h.session.settings()).unwrap();
    settings["graphics"]["yLabel"] = json!(LABEL);
    settings["graphics"]["lockRatio"] = json!(false);
    settings["graphics"]["ratio"] = json!(40.0);
    let args = json!({ "index": 0, "relative": true, "settings": settings });
    assert!(rpc(h, "sheet_chart_to_graphics", args)["error"].is_null());
    let view = h.session.settings().graphics;
    assert_eq!(view.axes_from, ["histogram1"]);
    assert_eq!((view.y_label.as_str(), view.lock_ratio), (LABEL, false));
    h.session.cas_rows().len()
}

fn plain(h: &Host) -> bool {
    let view = h.session.settings().graphics;
    view.y_label.is_empty() && view.lock_ratio && view.axes_from.is_empty()
}

#[test]
fn hiding_or_deleting_the_histogram_gives_back_x_y_and_one_to_one_and_undo_restores_both() {
    for hide in [
        |h: &mut Host, row: usize| rpc(h, "cas_show", json!({ "row": row, "shown": false })),
        |h: &mut Host, row: usize| rpc(h, "cas_delete", json!({ "row": row })),
    ] {
        let mut h = Host::new(None);
        let row = sent_histogram(&mut h);
        hide(&mut h, row);
        assert!(plain(&h), "{:?}", h.session.settings().graphics);
        // Ett angresteg tar tilbake både histogrammet og aksene det satte.
        assert!(rpc(&mut h, "undo", json!({})).as_bool().unwrap_or(true));
        let view = h.session.settings().graphics;
        assert_eq!((view.y_label.as_str(), view.lock_ratio), (LABEL, false));
        assert_eq!(view.axes_from, ["histogram1"]);
    }
}

#[test]
fn a_circle_locks_one_to_one_and_the_axis_name_stays_while_the_histogram_shows() {
    let mut h = Host::new(None);
    sent_histogram(&mut h);
    eval(&mut h, "x + 1");
    assert!(!h.session.settings().graphics.lock_ratio, "en graf er ingen form");
    eval(&mut h, "Sirkel((0, 0), 1)");
    let view = h.session.settings().graphics;
    assert!(view.lock_ratio);
    assert_eq!(view.y_label, LABEL);
}

#[test]
fn the_students_own_axis_name_stays_when_the_histogram_is_gone() {
    let mut h = Host::new(None);
    let row = sent_histogram(&mut h);
    let mut settings = serde_json::to_value(h.session.settings()).unwrap();
    // Grensesnittet (`applySettings`) fjerner opphavet når eleven endrer aksenavn eller målestokk.
    settings["graphics"]["yLabel"] = json!("Tetthet");
    settings["graphics"].as_object_mut().unwrap().remove("axesFrom");
    rpc(&mut h, "set_settings", json!({ "settings": settings }));
    assert!(h.session.settings().graphics.axes_from.is_empty());
    rpc(&mut h, "cas_delete", json!({ "row": row }));
    let view = h.session.settings().graphics;
    assert_eq!((view.y_label.as_str(), view.lock_ratio), ("Tetthet", false));
}

#[test]
fn a_subtask_without_the_histogram_gets_a_round_figure_with_x_and_y() {
    let mut h = Host::new(None);
    sent_histogram(&mut h);
    eval(&mut h, "b)");
    let circle = eval(&mut h, "Sirkel((0, 0), 1)");
    // Sirkelen er synlig sammen med histogrammet, så grafikken låser 1:1, og deloppgave a har
    // fortsatt aksenavnet. Figuren til b har ikke histogrammet.
    assert!(circle["row"]["error"].is_null());
    let figure = |h: &mut Host, letter: Value| {
        let args = json!({ "letter": letter, "widthPx": 264.0, "heightPx": 208.0 });
        let reply = rpc(h, "answer_figure", args);
        let side = |name: &str| reply["bounds"][name].as_f64().unwrap();
        let aspect = (side("xmax") - side("xmin")) / (side("ymax") - side("ymin"));
        (reply["svg"].as_str().unwrap_or_default().to_owned(), aspect)
    };
    let (svg, aspect) = figure(&mut h, json!("b"));
    assert!(!svg.contains(LABEL), "{svg}");
    assert!((aspect - 264. / 208.).abs() < 1e-9);
    let (svg, _) = figure(&mut h, Value::Null);
    assert!(svg.contains(LABEL), "deloppgaven med histogrammet har aksenavnet");
}

#[test]
fn the_origin_is_saved_with_the_task() {
    let path = std::env::temp_dir().join(format!("setika-akser-{}.setika", std::process::id()));
    let _ = std::fs::remove_file(&path);
    let mut h = Host::new(None);
    let row = sent_histogram(&mut h);
    h.save_to(path.clone()).unwrap();
    let mut other = Host::new(None);
    other.open(path.clone()).unwrap();
    std::fs::remove_file(path).unwrap();
    assert_eq!(other.session.settings().graphics.axes_from, ["histogram1"]);
    rpc(&mut other, "cas_delete", json!({ "row": row }));
    assert!(plain(&other));
}

/// Id-en til objektet `name` på planet.
fn id(h: &Host, name: &str) -> u64 {
    h.session.construction_of(setika_api::SurfaceKind::Plane).find(name).unwrap().0
}

// B1: et nytt navn i objektinnstillingene tar opphavet med seg, i samme angresteg.
#[test]
fn renaming_the_histogram_keeps_the_axes_and_undo_takes_back_both() {
    let mut h = Host::new(None);
    sent_histogram(&mut h);
    let histogram = id(&h, "histogram1");
    let reply = rpc(
        &mut h,
        "update_object",
        json!({ "ids": [histogram], "patch": { "name": "fordeling" } }),
    );
    assert!(reply["error"].is_null(), "{reply}");
    let view = h.session.settings().graphics;
    assert_eq!(view.axes_from, ["fordeling"]);
    assert_eq!((view.y_label.as_str(), view.lock_ratio), (LABEL, false));
    assert!(rpc(&mut h, "undo", json!({})).as_bool().unwrap_or(true));
    assert_eq!(h.session.settings().graphics.axes_from, ["histogram1"]);
    // Skjules det etter et nytt navn, går aksene tilbake.
    rpc(&mut h, "update_object", json!({ "ids": [histogram], "patch": { "name": "fordeling" } }));
    rpc(&mut h, "update_object", json!({ "ids": [histogram], "patch": { "visible": false } }));
    assert!(plain(&h), "{:?}", h.session.settings().graphics);
}

/// Et linjediagram med to y-serier sendt alene.
fn sent_lines(h: &mut Host) {
    h.session.sheet_paste("A1", "1\t2\t5\n2\t4\t3\n3\t3\t6").unwrap();
    let args = json!({
        "range": "A1:C3", "kind": "line", "title": "", "x": "", "y": "", "xUnit": "",
        "yUnit": "", "showValues": false, "frequency": false, "valueNote": "",
    });
    assert!(rpc(h, "sheet_chart", args)["error"].is_null());
    let mut settings = serde_json::to_value(h.session.settings()).unwrap();
    settings["graphics"]["yLabel"] = json!("Temperatur");
    settings["graphics"]["lockRatio"] = json!(false);
    settings["graphics"]["ratio"] = json!(4.0);
    let args = json!({ "index": 0, "relative": false, "settings": settings });
    assert!(rpc(h, "sheet_chart_to_graphics", args)["error"].is_null());
}

// B4: aksene hører til alle seriene, også etter lagring og ny åpning.
#[test]
fn a_line_chart_keeps_its_axes_until_no_series_shows() {
    let path = std::env::temp_dir().join(format!("setika-linjer-{}.setika", std::process::id()));
    let _ = std::fs::remove_file(&path);
    let mut h = Host::new(None);
    sent_lines(&mut h);
    assert_eq!(h.session.settings().graphics.axes_from, ["data1Linje", "data2Linje"]);
    h.save_to(path.clone()).unwrap();
    let mut h = Host::new(None);
    h.open(path.clone()).unwrap();
    std::fs::remove_file(path).unwrap();
    assert_eq!(h.session.settings().graphics.axes_from, ["data1Linje", "data2Linje"]);
    let hide = |h: &mut Host, name: &str| {
        let line = id(h, name);
        rpc(h, "update_object", json!({ "ids": [line], "patch": { "visible": false } }));
    };
    hide(&mut h, "data1Linje");
    let view = h.session.settings().graphics;
    assert_eq!((view.y_label.as_str(), view.lock_ratio), ("Temperatur", false), "serie 2 vises");
    hide(&mut h, "data2Linje");
    assert!(plain(&h), "{:?}", h.session.settings().graphics);
}

// Kontrollen etter rettingsrunden: et oppgavebytte er ingen omdøping. Objekt-id-ene i to oppgaver
// overlapper, så id-en til histogrammet i den ene oppgaven kan høre til et annet objekt i den andre.
#[test]
fn switching_task_does_not_move_the_axes_of_the_other_task() {
    let mut h = Host::new(None);
    sent_histogram(&mut h);
    for p in
        ["P := (1, 1)", "Q := (2, 2)", "R := (3, 3)", "S := (4, 4)", "T := (5, 5)", "U := (6, 6)"]
    {
        eval(&mut h, p);
    }
    rpc(&mut h, "task_add", json!({}));
    // Punkter som slettes før sendingen, gir histogrammet høyere id-er her enn i første oppgave.
    for p in ["A := (1, 1)", "B := (2, 2)", "C := (3, 3)", "D := (4, 4)"] {
        eval(&mut h, p);
    }
    for _ in 0..4 {
        rpc(&mut h, "cas_delete", json!({ "row": 1 }));
    }
    sent_histogram(&mut h);
    let ids: Vec<u64> = rpc(&mut h, "task_list", json!({}))["tasks"]
        .as_array()
        .unwrap()
        .iter()
        .map(|t| t["id"].as_u64().unwrap())
        .collect();
    for id in [ids[0], ids[1], ids[0]] {
        assert!(rpc(&mut h, "task_select", json!({ "id": id }))["error"].is_null());
        let view = h.session.settings().graphics;
        assert_eq!(view.axes_from, ["histogram1"], "oppgave {id}");
        assert_eq!((view.y_label.as_str(), view.lock_ratio), (LABEL, false), "oppgave {id}");
    }
}
