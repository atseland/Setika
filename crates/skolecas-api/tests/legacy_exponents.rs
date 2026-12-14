//! B18: `2e-3` er 2·10^(-3) fra format 3.4. En fil lagret før det, der `2e-3` betydde `2·e − 3`,
//! skal gi de samme svarene når den åpnes, også etter at den er lagret og åpnet igjen.

use std::fs;
use std::io::{Cursor, Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use serde_json::{Value, json};
use skolecas_api::{CasMode, Host, InputResult};
use zip::write::SimpleFileOptions;
use zip::{ZipArchive, ZipWriter};

struct TempDir(PathBuf);

impl TempDir {
    fn new() -> Self {
        static COUNTER: AtomicU64 = AtomicU64::new(0);
        let n = COUNTER.fetch_add(1, Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!("skolecas-b18-{}-{n}", std::process::id()));
        let _ = fs::remove_dir_all(&path);
        fs::create_dir_all(&path).unwrap();
        TempDir(path)
    }

    fn join(&self, name: &str) -> PathBuf {
        self.0.join(name)
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn read(path: &Path) -> Value {
    let mut archive = ZipArchive::new(Cursor::new(fs::read(path).unwrap())).unwrap();
    let mut text = String::new();
    archive.by_name("document.json").unwrap().read_to_string(&mut text).unwrap();
    serde_json::from_str(&text).unwrap()
}

fn write(path: &Path, document: &Value) {
    let mut zip = ZipWriter::new(Cursor::new(Vec::new()));
    zip.start_file("document.json", SimpleFileOptions::default()).unwrap();
    zip.write_all(document.to_string().as_bytes()).unwrap();
    fs::write(path, zip.finish().unwrap().into_inner()).unwrap();
}

/// Et dokument med `2e-3` i CAS-rader (også med `$1`), en CAS-definisjon, et objekt og
/// regnearket. Objektet `c` får rad 4.
fn document(dir: &TempDir) -> Value {
    let mut host = Host::new(None);
    host.session.cas_eval(1, "2e-3", CasMode::Numeric);
    host.session.cas_eval(2, "k := 2e-3", CasMode::Exact);
    host.session.cas_eval(3, "1000k", CasMode::Numeric);
    let made = host.session.eval_input("c = 2*e - 3");
    assert!(matches!(made, InputResult::Ok { .. }), "{made:?}");
    host.session.cas_eval(5, "$1 + 2e-3", CasMode::Numeric);
    host.session.sheet_set("A1", "=2e-3").unwrap();
    host.session.sheet_set("A2", "2e-3").unwrap();
    // Ikke e-notasjon i en formel (en referanse rett etter): `2·e − 3·A2`, før og nå.
    host.session.sheet_set("A3", "=2e-3A2").unwrap();
    let path = dir.join("dokument.skcas");
    host.save_to(path.clone()).unwrap();
    read(&path)
}

/// Det `document` ville vært lagret som før 3.4: formatet 3.3, og objektet skrevet `2e-3`. Laget
/// på denne grenen; main skriver objektet `2*e - 3` (se fiksturen i testen under). Objektet med
/// `2e-3` er altså en fil skrevet for hånd.
fn as_old(mut document: Value) -> Value {
    document["format"] = json!({ "major": 3, "minor": 3 });
    let objects = document["tasks"][0]["plane"]["objects"].as_array_mut().unwrap();
    let c = objects.iter_mut().find(|o| o["name"] == "c").unwrap();
    let definition = c["definition"].as_str().unwrap().replace("2*e - 3", "2e-3");
    assert!(definition.contains("2e-3"), "{definition}");
    c["definition"] = json!(definition);
    document
}

/// Svarene: de fire første CAS-radene (objektets rad står sist etter åpning), verdien til objektet `c` og teksten i cellene A1 til A3.
fn answers(host: &Host) -> Vec<String> {
    let rows = host.session.cas_rows();
    let mut out: Vec<String> = (0..4)
        .map(|i| rows[i].output.as_ref().unwrap_or_else(|| panic!("{:?}", rows[i])).text.clone())
        .collect();
    let c = host.session.objects().into_iter().find(|o| o.name.as_deref() == Some("c")).unwrap();
    out.push(c.decimal_value.map(|v| v.text).unwrap_or_default());
    for cell in ["A1", "A2", "A3"] {
        let cell = serde_json::to_value(host.session.sheet_cell(cell).unwrap()).unwrap();
        out.push(cell["text"].as_str().unwrap().to_owned());
    }
    out
}

fn opened(path: &Path) -> Host {
    let mut host = Host::new(None);
    host.open(path.to_owned()).unwrap();
    host
}

#[test]
fn an_old_file_keeps_e_as_eulers_number() {
    let dir = TempDir::new();
    let old = dir.join("gammel.skcas");
    write(&old, &as_old(document(&dir)));

    let mut host = opened(&old);
    let found = answers(&host);
    // 2e − 3 ≈ 2.4366, k = 2e − 3 gir 1000k ≈ 2436.56, og `$1 + 2e-3` ≈ 4.8731.
    assert!(found[0].starts_with("2.4365"), "{found:?}");
    assert!(found[2].starts_with("2436.5"), "{found:?}");
    assert!(found[3].starts_with("4.873"), "{found:?}");
    assert!(found[4].starts_with("2.4365"), "{found:?}");
    assert_eq!(found[5..], sheet_answers(), "{found:?}");

    // En ny rad skrevet etter åpningen er e-notasjon. Lagret igjen er filen i gjeldende format med den gamle
    // teksten skrevet om, og begge radene beholder svaret.
    host.session.cas_eval(6, "2e-3", CasMode::Numeric);
    let again = dir.join("igjen.skcas");
    host.save_to(again.clone()).unwrap();
    let saved = read(&again);
    assert_eq!(saved["format"], json!({ "major": 3, "minor": 5 }));
    let inputs: Vec<&str> = saved["tasks"][0]["plane"]["casRows"]
        .as_array()
        .unwrap()
        .iter()
        .map(|row| row["input"].as_str().unwrap())
        .collect();
    assert_eq!(inputs[..4], ["2 e-3", "k := 2 e-3", "1000k", "$1 + 2 e-3"], "{inputs:?}");
    assert_eq!(inputs.last(), Some(&"2e-3"), "{inputs:?}");
    let host = opened(&again);
    assert_eq!(answers(&host), found);
    let rows = host.session.cas_rows();
    assert_eq!(rows.last().unwrap().output.as_ref().unwrap().text, "0.002");
}

/// Svarene i en fil som `tests/data/b18_main_3_3.json`: utdataene til CAS-radene, verdiene til
/// objektene, cellene A1 til A3, parametrene, momentene og sannsynligheten i
/// sannsynlighetspanelet, og hypotesetesten. Samme kode som `b18_main_3_3.rs.txt`, uten
/// CAS-inndataene (de skrives om).
fn main_answers(host: &Host) -> Value {
    let rows: Vec<Value> =
        host.session.cas_rows().iter().map(|r| json!(r.output.as_ref().map(|o| &o.text))).collect();
    let objects: Vec<Value> = host
        .session
        .objects()
        .into_iter()
        .map(|o| json!([o.name, o.decimal_value.map(|v| v.text)]))
        .collect();
    let cells: Vec<Value> = ["A1", "A2", "A3"]
        .iter()
        .map(|c| serde_json::to_value(host.session.sheet_cell(c).unwrap()).unwrap()["text"].clone())
        .collect();
    let s = host.session.probability_settings();
    let computed = serde_json::to_value(host.session.probability(&s, None)).unwrap();
    let params: Vec<Value> =
        computed["params"].as_array().unwrap().iter().map(|p| p["value"].clone()).collect();
    let computed = json!({
        "params": params,
        "moments": computed["moments"],
        "probability": computed["result"]["probabilityText"],
    });
    let tested = serde_json::to_value(host.session.hypothesis_test(&s.test)).unwrap();
    json!({ "cas": rows, "objects": objects, "cells": cells, "probability": computed, "test": tested })
}

/// En fil lagret av main (53b47f84, format 3.3) med `tests/data/b18_main_3_3.rs.txt`, og svarene
/// main ga da den ble åpnet igjen (`b18_main_3_3.json`).
#[test]
fn a_file_saved_before_b18_gives_the_answers_it_gave_then() {
    let data = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data");
    let mut then: Value =
        serde_json::from_str(&fs::read_to_string(data.join("b18_main_3_3.json")).unwrap()).unwrap();
    for row in then["cas"].as_array_mut().unwrap() {
        *row = row[1].take();
    }
    // `2e-3*2` er 2·e − 6 i parameteren μ og i dataene; σ = `5e-1`, b = `2e-3`, μ₀ = `2e-3` og
    // det siste dataleddet `2e-3` er rene tall og var e-notasjon også før.
    assert!(then["probability"]["params"][0].as_f64().unwrap() < -0.56, "{then}");
    assert_eq!(then["test"]["result"]["sample"][0]["text"], "0.609641");

    let dir = TempDir::new();
    let old = dir.join("main.skcas");
    fs::copy(data.join("b18_main_3_3.skcas"), &old).unwrap();
    assert_eq!(read(&old)["format"], json!({ "major": 3, "minor": 3 }));
    let mut host = opened(&old);
    assert_eq!(main_answers(&host), then);

    // Lagret igjen er filen i gjeldende format med teksten skrevet om, og svarene er de samme.
    let again = dir.join("igjen.skcas");
    host.save_to(again.clone()).unwrap();
    let saved = read(&again);
    assert_eq!(saved["format"], json!({ "major": 3, "minor": 5 }));
    let state = &saved["tasks"][0]["probability"];
    assert_eq!(state["params"]["normal"], json!({ "mu": "2 e-3*2", "sigma": "5e-1" }));
    assert_eq!(state["b"], "2e-3");
    assert_eq!(state["test"]["fields"], json!({ "data": "(2)e-3*2 1 2 2e-3", "mu0": "2e-3" }));
    assert_eq!(state["test"]["alpha"], "5e-2");
    assert_eq!(main_answers(&opened(&again)), then);
}

/// Fiksturen fra main med dataene i hypotesetesten byttet ut.
fn with_data(dir: &TempDir, data: &str) -> PathBuf {
    let path = dir.join(&format!("data-{}.skcas", data.len()));
    fs::copy(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/b18_main_3_3.skcas"), &path)
        .unwrap();
    let mut document = read(&path);
    document["tasks"][0]["probability"]["test"]["fields"]["data"] = json!(data);
    write(&path, &document);
    path
}

/// Et ledd i en liste kan ikke få mellomrom, og en `*` ville endret `sin√2e+3` fra
/// `sin(√2·e) + 3` til `sin(√2)·e + 3` (GPT-review av B18, runde 2). Tallet settes i parentes.
#[test]
fn a_list_item_keeps_its_grouping() {
    let dir = TempDir::new();
    let mut host = opened(&with_data(&dir, "sin√2e+3 2e-3*2"));
    let e = std::f64::consts::E;
    let mean = ((2f64.sqrt() * e).sin() + 3.0 + 2.0 * e - 6.0) / 2.0;
    let found = main_answers(&host)["test"]["result"]["sample"][0]["text"].clone();
    assert_eq!(found, json!(format!("{mean:.6}")), "{mean}");
    let again = dir.join("igjen.skcas");
    host.save_to(again.clone()).unwrap();
    let fields = &read(&again)["tasks"][0]["probability"]["test"]["fields"];
    assert_eq!(fields["data"], "sin√(2)e+3 (2)e-3*2");
}

/// Tekst som ikke kan skrives om med samme betydning, åpnes ikke, i stedet for å gi et annet svar.
#[test]
fn text_that_cannot_keep_its_meaning_is_refused() {
    let dir = TempDir::new();
    let mut host = Host::new(None);
    let error = host.open(with_data(&dir, "1 sin.5e1")).unwrap_err();
    assert_eq!(error.code, "file.legacyExponent", "{error:?}");
}

/// Regnearket er det samme i gamle og nye filer: formelen med e-notasjon var og er en feil som ber
/// eleven velge (`cell.exponent`, se `skolecas-sheet/tests/exponent.rs`), datatallet er 0.002, og
/// `=2e-3A2` er `2·e − 3·0.002`.
fn sheet_answers() -> [&'static str; 3] {
    ["#SYNTAKS", "0.002", "5.430563657"]
}

#[test]
fn a_new_file_reads_exponent_notation() {
    let dir = TempDir::new();
    let path = dir.join("ny.skcas");
    write(&path, &document(&dir));
    let found = answers(&opened(&path));
    assert_eq!(found[0], "0.002", "{found:?}");
    assert_eq!(found[2], "2", "{found:?}");
    assert_eq!(found[3], "0.004", "{found:?}");
    assert!(found[4].starts_with("2.4365"), "{found:?}");
    assert_eq!(found[5..], sheet_answers(), "{found:?}");
}
