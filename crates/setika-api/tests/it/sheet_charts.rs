//! Diagrammene i regnearket: galleriet (D339), «Vis verdier», redigering og lagringen (B30).

use serde_json::{Value, json};
use setika_api::Host;
use setika_geo::GeoValue;

use crate::common::{eval, inputs, names, put, rpc};

fn chart(h: &mut Host, range: &str, kind: &str, extra: Value) -> Value {
    let mut args = json!({
        "range": range, "kind": kind, "title": "", "x": "", "y": "",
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
fn values_are_off_until_chosen_and_the_axis_names_are_kept() {
    let mut h = Host::new(None);
    h.session.sheet_paste("A1", "År\tElever\n2020\t1200\n2021\t1500").unwrap();
    let reply = chart(&mut h, "A1:B3", "column", json!({ "x": "År", "y": "Elever (stk)" }));
    assert!(reply["error"].is_null(), "{reply}");
    let view = &charts(&mut h)[0];
    assert_eq!(
        (&view["x"], &view["y"], &view["range"]),
        (&json!("År"), &json!("Elever (stk)"), &json!("A1:B3"))
    );
    assert_eq!(view["valueLabels"], json!([]));
    assert_eq!(view["showValues"], false);
    assert_eq!(view["valueNote"], "");
    let reply = chart(
        &mut h,
        "A1:B3",
        "line",
        json!({ "y": "Elever", "showValues": true, "valueNote": "x" }),
    );
    assert!(reply["error"].is_null(), "{reply}");
    let view = &charts(&mut h)[1];
    assert_eq!(view["valueLabels"], json!([["1200"], ["1500"]]));
    // Bare histogrammet sier hvilket tall som står der.
    assert_eq!(view["valueNote"], "");
    assert_eq!(
        chart(&mut h, "A1:B3", "line", json!({ "x": "a".repeat(257) }))["error"]["code"],
        "sheet.chartData"
    );
}

/// Diagrammet på plassen `index` byttes, med nye tekster eller ny type, og flytter seg ikke.
#[test]
fn a_chart_is_edited_in_place() {
    let mut h = Host::new(None);
    h.session.sheet_paste("A1", "Buss\t12\t3\nBil\t7\t4").unwrap();
    assert!(chart(&mut h, "A1:B2", "column", json!({}))["error"].is_null());
    rpc(&mut h, "sheet_style", json!({ "range": "H9", "property": "moveChart", "value": "0" }));
    let extra = json!({ "index": 0, "title": "Transport", "x": "Måte", "showValues": true });
    assert!(chart(&mut h, "A1:B2", "pie", extra)["error"].is_null());
    let view = &charts(&mut h)[0];
    assert_eq!(
        (&view["kind"], &view["title"], &view["x"]),
        (&json!("pie"), &json!("Transport"), &json!("Måte"))
    );
    assert_eq!(
        (&view["col"], &view["row"], &view["showValues"]),
        (&json!(7), &json!(8), &json!(true))
    );
    // Bare feltene som sendes, endres: to raske endringer overskriver ikke hverandre.
    assert!(rpc(&mut h, "sheet_chart", json!({ "index": 0, "x": "Kjøretøy" }))["error"].is_null());
    assert!(rpc(&mut h, "sheet_chart", json!({ "index": 0, "y": "Antall" }))["error"].is_null());
    let view = &charts(&mut h)[0];
    assert_eq!((&view["title"], &view["x"]), (&json!("Transport"), &json!("Kjøretøy")));
    // Et nytt diagram trenger område og type.
    let reply = rpc(&mut h, "sheet_chart", json!({ "range": "A1:B2" }));
    assert_eq!(reply["error"]["code"], "sheet.chartData");
    // En type som ikke passer, og et diagram som ikke finnes, endrer ingenting.
    let reply = chart(&mut h, "A1:B2", "grouped", json!({ "index": 0 }));
    assert_eq!(reply["error"]["code"], "sheet.chartData");
    assert_eq!(
        chart(&mut h, "A1:B2", "line", json!({ "index": 1 }))["error"]["code"],
        "sheetRange"
    );
    assert_eq!(charts(&mut h).as_array().unwrap().len(), 1);
    assert_eq!(charts(&mut h)[0]["kind"], "pie");
    for _ in 0..3 {
        assert!(h.session.undo());
    }
    assert_eq!(charts(&mut h)[0]["kind"], "column");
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

fn gallery(h: &mut Host, range: &str) -> Value {
    rpc(h, "sheet_chart_gallery", json!({ "range": range }))
}

/// Hvilke typer som passer til hvilke data, og grunnen når en type er grå (D339).
#[test]
fn the_gallery_says_which_kinds_fit_and_why() {
    let mut h = Host::new(None);
    h.session.sheet_paste("A1", "Buss\t12\t3\nBil\t7\t4").unwrap();
    h.session.sheet_paste("E1", "[0, 5>\t2\n[5, 10>\t6").unwrap();
    h.session.sheet_paste("H1", "a\t-1\nb\t3").unwrap();
    h.session.sheet_paste("K1", "a\tx\nb\ty").unwrap();
    h.session.sheet_paste("N1", "[0, 5>\t2\n[7, 10>\t6").unwrap();
    h.session.sheet_paste("Q1", "[0, 5>\t3\n[5, 10>\t-1").unwrap();
    h.session.sheet_paste("T1", "a\t0\nb\t0").unwrap();
    let kinds = ["column", "line", "pie", "grouped", "stacked", "histogram"];
    let ok = Value::Null;
    for (range, expected) in [
        // Navn og én tallkolonne: stolpe, linje og sektor.
        ("A1:B2", ["ok", "ok", "ok", "twoSeries", "twoSeries", "intervals"]),
        // To tallkolonner: linje, gruppert og stablet.
        ("A1:C2", ["oneSeries", "ok", "oneSeries", "ok", "ok", "oneSeries"]),
        // Intervaller som henger sammen: alt med én serie, også histogrammet.
        ("E1:F2", ["ok", "ok", "ok", "twoSeries", "twoSeries", "ok"]),
        // Intervaller med hull mellom.
        ("N1:O2", ["ok", "ok", "ok", "twoSeries", "twoSeries", "intervals"]),
        // Et negativt tall.
        ("H1:I2", ["ok", "ok", "notNegative", "twoSeries", "twoSeries", "intervals"]),
        // Gode intervaller, men en negativ frekvens: grunnen er tallet, ikke intervallene.
        ("Q1:R2", ["ok", "ok", "notNegative", "twoSeries", "twoSeries", "notNegative"]),
        // Bare nuller: sektordiagrammet har ingenting å dele.
        ("T1:U2", ["ok", "ok", "zero", "twoSeries", "twoSeries", "intervals"]),
        // Tekst der tallene skulle stå.
        ("K1:L2", ["numbers", "numbers", "numbers", "twoSeries", "twoSeries", "numbers"]),
        // Én kolonne, og noe som ikke er et område.
        ("B1:B2", ["area"; 6]),
        ("tull", ["area"; 6]),
    ] {
        let cards = gallery(&mut h, range)["cards"].clone();
        for (i, kind) in kinds.iter().enumerate() {
            let card = &cards[i];
            assert_eq!(card["kind"], *kind, "{range}");
            let unfit = if expected[i] == "ok" { &ok } else { &json!(expected[i]) };
            assert_eq!(&card["unfit"], unfit, "{range} {kind}");
            // Forhåndsvisningen finnes bare for typene som passer, og har ingen tekster.
            assert_eq!(card["preview"].is_null(), expected[i] != "ok", "{range} {kind}");
            if expected[i] == "ok" {
                assert_eq!(card["preview"]["kind"], *kind);
                assert_eq!(card["preview"]["title"], "");
            }
        }
        // Innsettingen følger samme regel.
        for (i, kind) in kinds.iter().enumerate() {
            let reply = chart(&mut h, range, kind, json!({}));
            assert_eq!(reply["error"].is_null(), expected[i] == "ok", "{range} {kind}: {reply}");
        }
    }
}

/// #55 (eierens valg O1, 2026-12-23): når første kolonne bare har tall (overskriftsraden ikke
/// medregnet), kan «Stolpe» og «Sektor» fortsatt velges, men kortet sier at første kolonne blir
/// navn. Andre typer og blandede kolonner får ingen linje.
#[test]
fn numbers_in_the_first_column_are_named_on_the_card() {
    let mut h = Host::new(None);
    h.session.sheet_paste("A1", "Lag 1\tLag 2\n4\t5\n6\t5\n6\t8\n7\t3\n9\t9").unwrap();
    h.session.sheet_paste("D1", "1\t2\n\t3\n5\t4").unwrap();
    h.session.sheet_paste("G1", "a\t2\n4\t3").unwrap();
    h.session.sheet_paste("J1", "Buss\t12\nBil\t7").unwrap();
    let kinds = ["column", "line", "pie", "grouped", "stacked", "histogram"];
    let notes = |h: &mut Host, range: &str| -> Vec<Value> {
        let cards = gallery(h, range)["cards"].clone();
        kinds
            .iter()
            .enumerate()
            .map(|(i, kind)| {
                assert_eq!(cards[i]["kind"], *kind);
                cards[i]["note"].clone()
            })
            .collect()
    };
    let x = json!("namesOnXAxis");
    let pie = json!("namesOnSectors");
    let n = Value::Null;
    // Issuens eksempel: to grupper med overskrift, tall i begge kolonnene.
    assert_eq!(
        notes(&mut h, "A1:B6"),
        [x.clone(), n.clone(), pie.clone(), n.clone(), n.clone(), n.clone()]
    );
    // Uten overskrift, og med en tom celle i første kolonne.
    assert_eq!(notes(&mut h, "A2:B6")[0], x);
    assert_eq!(notes(&mut h, "D1:E3")[..3], [x, n, pie]);
    // Blandet kolonne, navn og én kolonne: ingen linje.
    assert!(notes(&mut h, "G1:H2").iter().all(Value::is_null));
    assert!(notes(&mut h, "J1:K2").iter().all(Value::is_null));
    assert!(notes(&mut h, "B1:B6").iter().all(Value::is_null));
    // Endres første kolonne til navn, forsvinner linja.
    h.session.sheet_set("A2", "Ola").unwrap();
    assert!(notes(&mut h, "A1:B6").iter().all(Value::is_null));
}

#[test]
fn headers_suggest_axis_names() {
    let mut h = Host::new(None);
    h.session.sheet_paste("A1", "Alder\tAntall\tAndre\n1\t2\t3").unwrap();
    h.session.sheet_paste("E1", "1\t2\n3\t4").unwrap();
    let names = |h: &mut Host, range: &str| {
        let g = gallery(h, range);
        (g["x"].clone(), g["y"].clone())
    };
    assert_eq!(names(&mut h, "A1:B2"), (json!("Alder"), json!("Antall")));
    // Med flere serier har y-aksen ikke ett navn.
    assert_eq!(names(&mut h, "A1:C2"), (json!("Alder"), json!("")));
    for range in ["E1:F2", "A1:A2", "A1", "tull"] {
        assert_eq!(names(&mut h, range), (json!(""), json!("")), "{range}");
    }
}

#[test]
fn the_choices_are_saved_and_undone_with_the_chart() {
    let path = std::env::temp_dir().join(format!("setika-diagram-{}.setika", std::process::id()));
    let _ = std::fs::remove_file(&path);
    let mut h = Host::new(None);
    h.session.sheet_paste("A1", "[0, 5>\t10").unwrap();
    let extra = json!({
        "x": "Alder (år)", "y": "Frekvenstetthet",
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
    assert_eq!(before[0]["y"], "Frekvenstetthet");
    assert_eq!(before[0]["valueLabels"], json!([["10"]]));
    assert!(h.session.undo());
    assert_eq!(charts(&mut h), json!([]));
    assert!(h.session.redo());
    assert_eq!(charts(&mut h), before);
}

/// Histogrammet viser alltid frekvenstetthet, så y-aksen har fast navn (D330): motoren setter det
/// selv, også når et annet navn sendes, og en fil med et annet navn leses ikke.
#[test]
fn the_histogram_axis_is_always_frequency_density() {
    let mut h = Host::new(None);
    h.session.sheet_paste("A1", "[0, 5>\t10\n[5, 15>\t10").unwrap();
    assert!(chart(&mut h, "A1:B2", "histogram", json!({ "y": "Frekvens" }))["error"].is_null());
    assert_eq!(charts(&mut h)[0]["y"], "Frekvenstetthet");
    let reply = rpc(&mut h, "sheet_chart", json!({ "index": 0, "y": "Frekvens" }));
    assert!(reply["error"].is_null(), "{reply}");
    assert_eq!(charts(&mut h)[0]["y"], "Frekvenstetthet");
    // Bytte til stolpe gir aksen fri; tilbake til histogram gir det faste navnet igjen.
    rpc(&mut h, "sheet_chart", json!({ "index": 0, "kind": "column", "y": "Antall" }));
    assert_eq!(charts(&mut h)[0]["y"], "Antall");
    rpc(&mut h, "sheet_chart", json!({ "index": 0, "kind": "histogram" }));
    assert_eq!(charts(&mut h)[0]["y"], "Frekvenstetthet");
    // En lagret fil der histogrammet har fått et annet navn, godtas ikke.
    let path = std::env::temp_dir().join(format!("setika-hist-{}.setika", std::process::id()));
    h.save_to(path.clone()).unwrap();
    let text = crate::common::read(&path).to_string();
    assert_eq!(text.matches("\"Frekvenstetthet\"").count(), 1, "{text}");
    let tampered = text.replace("\"Frekvenstetthet\"", "\"Frekvens\"");
    crate::common::write(&path, &serde_json::from_str(&tampered).unwrap());
    let mut other = Host::new(None);
    let opened = other.open(path.clone());
    std::fs::remove_file(path).unwrap();
    assert!(opened.is_err(), "{:?}", charts(&mut other));
}

/// Send diagram `index` slik grensesnittet gjør det: med aksenavnet og målestokken i samme kall.
fn send(h: &mut Host, index: usize, relative: bool, y_label: &str) -> Value {
    let mut settings = serde_json::to_value(h.session.settings()).unwrap();
    settings["graphics"]["yLabel"] = json!(y_label);
    settings["graphics"]["lockRatio"] = json!(false);
    settings["graphics"]["ratio"] = json!(40.0);
    let args = json!({ "index": index, "relative": relative, "settings": settings });
    rpc(h, "sheet_chart_to_graphics", args)
}

/// Grenene i stedet til objektet `name`, som punkter.
fn branches(h: &Host, name: &str) -> Vec<Vec<[f64; 2]>> {
    let c = h.session.construction();
    match &c.get(c.find(name).unwrap()).unwrap().value {
        GeoValue::Locus(lines) => {
            lines.iter().map(|l| l.iter().map(|p| [p.x, p.y]).collect()).collect()
        }
        other => panic!("{name} er ikke et sted: {other:?}"),
    }
}

/// Bredde og høyde til hver søyle, og hvor den begynner.
fn bars(h: &Host, name: &str) -> Vec<[f64; 3]> {
    branches(h, name).iter().map(|b| [b[0][0], b[2][0] - b[0][0], b[1][1]]).collect()
}

fn near(actual: &[[f64; 3]], expected: &[[f64; 3]]) {
    assert_eq!(actual.len(), expected.len(), "{actual:?}");
    for (a, e) in actual.iter().flatten().zip(expected.iter().flatten()) {
        assert!((a - e).abs() < 1e-12, "{actual:?} != {expected:?}");
    }
}

/// Ulike klassebredder: 3, 5 og 2. Til sammen 20 observasjoner.
const CLASSES: &str = "[0, 3>\t6\n[3, 8>\t10\n[8, 10>\t4";

fn histogram(h: &mut Host) {
    h.session.sheet_paste("A1", CLASSES).unwrap();
    assert!(chart(h, "A1:B3", "histogram", json!({}))["error"].is_null());
}

#[test]
fn a_histogram_keeps_the_class_limits_and_draws_the_frequency_density() {
    let mut h = Host::new(None);
    histogram(&mut h);
    let figure = rpc(&mut h, "sheet_chart_figure", json!({ "index": 0, "relative": false }));
    assert_eq!(figure["points"][0], json!([0.0, 0.0]));
    assert_eq!(figure["points"][5], json!([10.0, 2.0]));
    let reply = send(&mut h, 0, false, "Frekvenstetthet");
    assert!(reply["error"].is_null(), "{reply}");
    near(&bars(&h, "histogram1"), &[[0., 3., 2.], [3., 5., 2.], [8., 2., 2.]]);
    assert_eq!(
        inputs(&h.session),
        ["histogram1 := Histogram({0, 3, 8, 10}; {6, 10, 4}, frekvenser)"]
    );
    assert_eq!(h.session.settings().graphics.y_label, "Frekvenstetthet");
}

/// E24: grenser som også kunne vært rådata innenfor frekvensene, leses likevel som grupperte data.
#[test]
fn a_sent_histogram_says_that_the_second_list_is_frequencies() {
    let mut h = Host::new(None);
    h.session.sheet_paste("A1", "[1, 2>\t1\n[2, 3>\t3\n[3, 4>\t6").unwrap();
    assert!(chart(&mut h, "A1:B3", "histogram", json!({}))["error"].is_null());
    let reply = send(&mut h, 0, false, "Frekvens");
    assert!(reply["error"].is_null(), "{reply}");
    near(&bars(&h, "histogram1"), &[[1., 1., 1.], [2., 1., 3.], [3., 1., 6.]]);
}

#[test]
fn a_relative_histogram_has_area_one_and_is_a_copy() {
    let mut h = Host::new(None);
    histogram(&mut h);
    let reply = send(&mut h, 0, true, "Relativ frekvenstetthet");
    assert!(reply["error"].is_null(), "{reply}");
    let expected = [[0., 3., 0.1], [3., 5., 0.1], [8., 2., 0.1]];
    near(&bars(&h, "histogram1"), &expected);
    let area: f64 = bars(&h, "histogram1").iter().map(|b| b[1] * b[2]).sum();
    assert!((area - 1.).abs() < 1e-12, "{area}");
    // Kopien står med faste tall og følger ikke cellene.
    h.session.sheet_set("B1", "60").unwrap();
    h.session.sheet_set("A3", "[8, 20>").unwrap();
    near(&bars(&h, "histogram1"), &expected);
    assert!(inputs(&h.session)[0].contains("{6/20, 10/20, 4/20}"), "{:?}", inputs(&h.session));
}

#[test]
fn equal_class_widths_are_still_drawn_as_densities() {
    let cases: [(&str, [f64; 2], [f64; 2]); 2] = [
        ("[0, 5>\t4\n[5, 10>\t6", [0.8, 1.2], [0.08, 0.12]),
        // Breddene er like, men ikke i flyttall.
        ("[0.1, 0.2>\t4\n[0.2, 0.3>\t6", [40., 60.], [4., 6.]),
    ];
    for (classes, density, share) in cases {
        for (relative, heights) in [(false, density), (true, share)] {
            let mut h = Host::new(None);
            h.session.sheet_paste("A1", classes).unwrap();
            assert!(chart(&mut h, "A1:B2", "histogram", json!({}))["error"].is_null());
            let args = json!({ "index": 0, "relative": relative });
            let figure = rpc(&mut h, "sheet_chart_figure", args);
            assert!(send(&mut h, 0, relative, "y")["error"].is_null());
            let drawn = bars(&h, "histogram1");
            for (i, (bar, height)) in drawn.iter().zip(heights).enumerate() {
                assert!((bar[2] - height).abs() < 1e-9, "{classes} {relative}: {drawn:?}");
                // Utsnittet regnes fra de samme høydene.
                let top = figure["points"][2 * i + 1][1].as_f64().unwrap();
                assert!((top - height).abs() < 1e-9, "{figure}");
            }
            if relative {
                let area: f64 = drawn.iter().map(|b| b[1] * b[2]).sum();
                assert!((area - 1.).abs() < 1e-9, "{area}");
            }
        }
    }
}

#[test]
fn axes_shared_with_other_figures_in_the_task_are_left_alone() {
    let mut h = Host::new(None);
    put(&mut h.session, "Sirkel((0, 0), 1)");
    histogram(&mut h);
    let before = h.session.settings();
    let figure = rpc(&mut h, "sheet_chart_figure", json!({ "index": 0, "relative": true }));
    assert_eq!(figure["shared"], true, "{figure}");
    assert!(send(&mut h, 0, true, "Relativ frekvenstetthet")["error"].is_null());
    assert_eq!(h.session.settings(), before);
}

#[test]
fn a_hidden_figure_stays_round_when_it_is_shown_after_a_histogram_is_sent() {
    for (hide, show) in [
        (json!({ "visible": false }), json!({ "visible": true })),
        (json!({ "condition": "1 > 2" }), json!({ "condition": "" })),
    ] {
        let mut h = Host::new(None);
        let id = put(&mut h.session, "Sirkel((0, 0), 1)").object.unwrap();
        let patch = |h: &mut Host, patch: Value| {
            let args = json!({ "id": id, "ids": [id], "patch": patch });
            let reply = rpc(h, "update_object", args);
            assert!(reply["error"].is_null(), "{reply}");
        };
        patch(&mut h, hide);
        histogram(&mut h);
        let before = h.session.settings();
        let figure = rpc(&mut h, "sheet_chart_figure", json!({ "index": 0, "relative": true }));
        assert_eq!(figure["shared"], true, "{figure}");
        assert!(send(&mut h, 0, true, "Relativ frekvenstetthet")["error"].is_null());
        assert_eq!(h.session.settings(), before);
        patch(&mut h, show);
        let args = json!({ "letter": null, "widthPx": 264.0, "heightPx": 208.0 });
        let reply = rpc(&mut h, "answer_figure", args);
        let side = |name: &str| reply["bounds"][name].as_f64().unwrap();
        let aspect = (side("xmax") - side("xmin")) / (side("ymax") - side("ymin"));
        assert!((aspect - 264. / 208.).abs() < 1e-9, "{reply}");
    }
}

#[test]
fn a_figure_in_another_task_stays_round_when_a_histogram_is_sent() {
    let mut h = Host::new(None);
    put(&mut h.session, "Sirkel((0, 0), 1)");
    let first = rpc(&mut h, "task_list", json!({}))["tasks"][0]["id"].clone();
    let before = h.session.settings();
    rpc(&mut h, "task_add", json!({}));
    histogram(&mut h);
    let figure = rpc(&mut h, "sheet_chart_figure", json!({ "index": 0, "relative": true }));
    assert_eq!(figure["shared"], false, "{figure}");
    assert!(send(&mut h, 0, true, "Relativ frekvenstetthet")["error"].is_null());
    assert_eq!(h.session.settings().graphics.y_label, "Relativ frekvenstetthet");
    assert!(!h.session.settings().graphics.lock_ratio);
    rpc(&mut h, "task_select", json!({ "id": first }));
    assert_eq!(h.session.settings(), before);
    let args = json!({ "letter": null, "widthPx": 264.0, "heightPx": 208.0 });
    let bounds = rpc(&mut h, "answer_figure", args)["bounds"].clone();
    let side = |name: &str| bounds[name].as_f64().unwrap();
    let aspect = (side("xmax") - side("xmin")) / (side("ymax") - side("ymin"));
    assert!((aspect - 264. / 208.).abs() < 1e-9, "{bounds}");
}

#[test]
fn the_histogram_says_what_the_bars_show_in_the_answer_figure() {
    for relative in [true, false] {
        let caption = if relative { "Relativ frekvenstetthet" } else { "Frekvenstetthet" };
        let mut h = Host::new(None);
        put(&mut h.session, "Sirkel((0, 0), 1)");
        histogram(&mut h);
        assert!(send(&mut h, 0, relative, caption)["error"].is_null());
        assert_eq!(h.session.settings().graphics.y_label, "");
        let args = json!({ "letter": null, "widthPx": 264.0, "heightPx": 208.0 });
        let svg = rpc(&mut h, "answer_figure", args)["svg"].as_str().unwrap().to_owned();
        // Teksten står i figuren, og begynner innenfor den.
        let text = svg.lines().find(|l| l.contains(&format!(">{caption}<"))).expect(&svg);
        let x = text.split(" x=\"").nth(1).and_then(|t| t.split('"').next()).expect(text);
        let x: f64 = x.parse().unwrap();
        assert!((0. ..264. - 0.6 * 15. * caption.len() as f64).contains(&x), "{text}");
    }
}

#[test]
fn the_answer_figure_fits_the_sent_histogram() {
    let mut h = Host::new(None);
    histogram(&mut h);
    assert!(send(&mut h, 0, true, "Relativ frekvenstetthet")["error"].is_null());
    let args = json!({ "letter": null, "widthPx": 600.0, "heightPx": 400.0 });
    let bounds = rpc(&mut h, "answer_figure", args)["bounds"].clone();
    let side = |name: &str| bounds[name].as_f64().unwrap();
    // Søylene (høyde 0,1) fyller nær halve figuren, og hele bredden 0 til 10 er med.
    assert!(side("ymax") >= 0.1 && side("ymax") - side("ymin") < 0.25, "{bounds}");
    assert!(side("xmin") <= 0. && side("xmax") >= 10. && side("xmax") - side("xmin") < 20.);
}

#[test]
fn a_line_chart_follows_the_cells() {
    let mut h = Host::new(None);
    h.session.sheet_paste("A1", "x\ty\tz\n1\t2\t5\n2\t3\t6\n4\t1\t7").unwrap();
    assert!(chart(&mut h, "A1:C4", "line", json!({}))["error"].is_null());
    let reply = send(&mut h, 0, false, "");
    assert!(reply["error"].is_null(), "{reply}");
    assert_eq!(names(&h.session), ["data1", "data1Linje", "data2", "data2Linje"]);
    assert_eq!(branches(&h, "data1Linje"), [[[1., 2.], [2., 3.], [4., 1.]]]);
    assert_eq!(branches(&h, "data2Linje"), [[[1., 5.], [2., 6.], [4., 7.]]]);
    h.session.sheet_set("B3", "8").unwrap();
    h.session.sheet_set("A4", "3").unwrap();
    assert_eq!(branches(&h, "data1Linje"), [[[1., 2.], [2., 8.], [3., 1.]]]);
}

/// A7: en tom celle er et hull i serien sin. Raden og de andre tallene i den står, på skjermen og i
/// grafikken, og hullet fylles når cellen får et tall.
#[test]
fn an_empty_cell_is_a_hole_in_the_chart() {
    let mut h = Host::new(None);
    h.session.sheet_paste("A1", "x\ty\tz\n1\t3\t4\n2\t5\t\n3\t6\t7\n\t\t").unwrap();
    for kind in ["line", "grouped", "stacked"] {
        assert!(chart(&mut h, "A1:C5", kind, json!({ "showValues": true }))["error"].is_null());
    }
    let shown = charts(&mut h);
    for i in 0..3 {
        // Den helt tomme raden til slutt er ikke med.
        assert_eq!(shown[i]["labels"], json!(["1", "2", "3"]));
        assert_eq!(shown[i]["values"], json!([[3., 4.], [5., null], [6., 7.]]));
        assert_eq!(shown[i]["valueLabels"], json!([["3", "4"], ["5", ""], ["6", "7"]]));
    }
    let figure = rpc(&mut h, "sheet_chart_figure", json!({ "index": 0, "relative": false }));
    assert_eq!(figure["points"], json!([[1., 3.], [1., 4.], [2., 5.], [3., 6.], [3., 7.]]));
    assert!(send(&mut h, 0, false, "")["error"].is_null());
    assert_eq!(branches(&h, "data1Linje"), [[[1., 3.], [2., 5.], [3., 6.]]]);
    let broken = branches(&h, "data2Linje");
    assert!(broken.iter().all(|b| b.len() < 2), "{broken:?}");
    h.session.sheet_set("C3", "0").unwrap();
    assert_eq!(charts(&mut h)[0]["values"][1], json!([5., 0.]));
    assert_eq!(branches(&h, "data2Linje"), [[[1., 4.], [2., 0.], [3., 7.]]]);
    // Uten et eneste tall er det ingenting å vise.
    for cell in ["B2", "C2", "B3", "C3", "B4", "C4"] {
        h.session.sheet_set(cell, "").unwrap();
    }
    assert_eq!(charts(&mut h)[0]["values"], json!([]));
    assert_eq!(chart(&mut h, "A1:C5", "line", json!({}))["error"]["code"], "sheet.chartData");
}

/// Sektoren og klassen uten tall er ikke med, så forklaringen viser bare det som er tegnet.
#[test]
fn a_row_without_a_number_is_left_out_of_a_pie() {
    let mut h = Host::new(None);
    h.session.sheet_paste("A1", "a\t1\nb\t\nc\t3").unwrap();
    assert!(chart(&mut h, "A1:B3", "pie", json!({ "showValues": true }))["error"].is_null());
    let shown = &charts(&mut h)[0];
    assert_eq!(shown["labels"], json!(["a", "c"]));
    assert_eq!(shown["valueLabels"], json!([["25%"], ["75%"]]));
}

#[test]
fn a_line_chart_with_text_on_the_x_axis_is_refused() {
    let mut h = Host::new(None);
    h.session.sheet_paste("A1", "Dag\tElever\n1\t4\ntirsdag\t5").unwrap();
    assert!(chart(&mut h, "A1:B3", "line", json!({}))["error"].is_null());
    let figure = rpc(&mut h, "sheet_chart_figure", json!({ "index": 0, "relative": false }));
    assert_eq!(figure["error"]["code"], "sheet.chartNumericX");
    assert_eq!(figure["error"]["params"]["cell"], "A3");
    assert_eq!(send(&mut h, 0, false, "x")["error"]["code"], "sheet.chartNumericX");
    assert!(names(&h.session).is_empty());
    assert_eq!(h.session.settings().graphics.y_label, "");
}

#[test]
fn only_line_charts_and_histograms_can_be_sent() {
    let mut h = Host::new(None);
    h.session.sheet_paste("A1", "1\t2\n3\t4").unwrap();
    assert!(chart(&mut h, "A1:B2", "column", json!({}))["error"].is_null());
    assert_eq!(send(&mut h, 0, false, "")["error"]["code"], "sheet.chartData");
    assert_eq!(send(&mut h, 1, false, "")["error"]["code"], "sheetRange");
    h.session.sheet_paste("D1", "[0, 1>\t0").unwrap();
    assert!(chart(&mut h, "D1:E1", "histogram", json!({}))["error"].is_null());
    assert_eq!(send(&mut h, 1, true, "")["error"]["code"], "sheet.chartNoObservations");
}

#[test]
fn one_undo_removes_the_figure_and_the_axis_name_and_both_are_saved() {
    let path =
        std::env::temp_dir().join(format!("setika-diagram-figur-{}.setika", std::process::id()));
    let _ = std::fs::remove_file(&path);
    let mut h = Host::new(None);
    histogram(&mut h);
    let before = h.session.settings();
    assert!(send(&mut h, 0, true, "Relativ frekvenstetthet")["error"].is_null());
    let sent = h.session.settings();
    h.save_to(path.clone()).unwrap();
    let mut other = Host::new(None);
    other.open(path.clone()).unwrap();
    std::fs::remove_file(path).unwrap();
    assert_eq!(other.session.settings(), sent);
    assert_eq!(bars(&other, "histogram1").len(), 3);

    rpc(&mut h, "undo", json!({}));
    assert!(names(&h.session).is_empty());
    assert_eq!(h.session.settings().graphics, before.graphics);
    rpc(&mut h, "redo", json!({}));
    assert_eq!(names(&h.session), ["histogram1"]);
    assert_eq!(h.session.settings(), sent);
}

// E82: et objekt med samme navn som en celle tar ikke over punktene i linjediagrammet.
#[test]
fn a_line_chart_reads_the_cells_even_when_an_object_has_the_same_name() {
    let mut h = Host::new(None);
    let setika_api::InputResult::Ok { object } = eval(&mut h.session, "B2 = 7") else { panic!() };
    h.session.sheet_paste("A1", "x\ty\n1\t2\n2\t3").unwrap();
    assert!(chart(&mut h, "A1:B3", "line", json!({}))["error"].is_null());
    let figure = rpc(&mut h, "sheet_chart_figure", json!({ "index": 0, "relative": false }));
    assert_eq!(figure["error"]["code"], "sheet.cellNameTaken");
    assert_eq!(figure["error"]["params"]["cell"], "B2");
    assert_eq!(send(&mut h, 0, false, "")["error"]["code"], "sheet.cellNameTaken");
    assert_eq!(names(&h.session), ["B2"]);
    // Lister og regresjonspunkter fra cellene sier det samme.
    let list = h.session.sheet_make_list("A2:B3", true);
    assert!(format!("{list:?}").contains("cellNameTaken"), "{list:?}");
    // Med objektet borte følger linjen cellene.
    crate::common::delete_object(&mut h.session, object.id);
    let reply = send(&mut h, 0, false, "");
    assert!(reply["error"].is_null(), "{reply}");
    assert_eq!(branches(&h, "data1Linje"), [[[1., 2.], [2., 3.]]]);
}

/// T33 (2): teksten under musepekeren viser tallet slik cellen viser det (D331), også når «Vis
/// verdier» er av, ikke med fem gjeldende sifre.
#[test]
fn the_hover_text_shows_the_number_as_the_cell_does() {
    let mut h = Host::new(None);
    h.session.sheet_paste("A1", "a\t1.23456789\nb\t2").unwrap();
    let reply = chart(&mut h, "A1:B2", "column", json!({}));
    assert!(reply["error"].is_null(), "{reply}");
    let view = &charts(&mut h)[0];
    assert_eq!(view["valueLabels"], json!([]));
    assert_eq!(view["valueTexts"], json!([["1.235"], ["2"]]));
}

/// #90 (prøve): overskrifter skrevet som tekst (`'1`) er overskrifter i forklaringen.
#[test]
fn number_headers_written_as_text_name_the_series() {
    let mut h = Host::new(None);
    h.session.sheet_paste("A1", "Navn\t'1\t'2\t'3\np\t4\t5\t6\nq\t7\t8\t9").unwrap();
    let reply = chart(&mut h, "A1:D3", "grouped", json!({}));
    assert!(reply["error"].is_null(), "{reply}");
    let view = &charts(&mut h)[0];
    assert_eq!(view["series"], json!(["1", "2", "3"]), "{view}");
    assert_eq!(view["labels"], json!(["p", "q"]), "{view}");
}

/// #90: tall i første rad etter første kolonne leses som data. Galleriet sier det når det gir
/// flere serier, og bare da; overskrifter skrevet som tekst er overskrifter.
#[test]
fn the_gallery_says_when_numbers_in_the_first_row_are_read_as_data() {
    let mut h = Host::new(None);
    h.session.sheet_paste("A1", "Navn\t1\t2\t3\np\t4\t5\t6\nq\t7\t8\t9").unwrap();
    assert_eq!(gallery(&mut h, "A1:D3")["firstRowIsData"], true);
    // Tom A1 og årstall: også data.
    h.session.sheet_set("A1", "").unwrap();
    assert_eq!(gallery(&mut h, "A1:D3")["firstRowIsData"], true);
    // Overskrifter som tekst, og én serie (ingen forklaring), sier ingenting.
    h.session.sheet_paste("A1", "Navn\t'1\t'2\t'3").unwrap();
    assert_eq!(gallery(&mut h, "A1:D3")["firstRowIsData"], false);
    assert_eq!(gallery(&mut h, "A2:B3")["firstRowIsData"], false);
    // Tekst i første rad etter en tallcelle er ikke en tallrad.
    h.session.sheet_paste("A1", "Navn\t1\tto\t3").unwrap();
    assert_eq!(gallery(&mut h, "A1:D3")["firstRowIsData"], false);
}
