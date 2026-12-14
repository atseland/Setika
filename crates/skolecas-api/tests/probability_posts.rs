//! B20: «Sett inn i besvarelsen» fra sannsynlighetspanelet. Posten er en rad i CAS-loggen i 2D: den
//! står i deloppgaven den legges i, følger ●/○, sletting og angring, lagres (format 3.5) og regnes
//! ut på nytt når den leses. Filer fra 3.4 åpnes som før.

use std::fs;
use std::io::{Cursor, Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use serde_json::{Value, json};
use skolecas_api::probability::Settings;
use skolecas_api::rpc::call;
use skolecas_api::{AnswerView, CasMode, CasResult, CasRowDto, Host, InputResult, Session};
use zip::write::SimpleFileOptions;
use zip::{ZipArchive, ZipWriter};

struct TempDir(PathBuf);

impl TempDir {
    fn new() -> Self {
        static COUNTER: AtomicU64 = AtomicU64::new(0);
        let n = COUNTER.fetch_add(1, Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!("skolecas-posts-{}-{n}", std::process::id()));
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

fn put(s: &mut Session, text: &str) -> CasRowDto {
    let n = s.cas_rows().len() + 1;
    match s.cas_eval(n, text, CasMode::Exact) {
        CasResult::Ok { row } => *row,
        CasResult::Error { error, .. } => panic!("{text}: {error:?}"),
    }
}

fn panel(distribution: &str, params: Value, mode: &str, a: &str, b: &str) -> Settings {
    serde_json::from_value(json!({
        "distribution": distribution,
        "params": { distribution: params },
        "mode": mode,
        "a": a,
        "b": b,
    }))
    .unwrap()
}

fn post(s: &mut Session, settings: &Settings) -> CasRowDto {
    match s.probability_post(settings) {
        CasResult::Ok { row } => *row,
        CasResult::Error { error, .. } => panic!("{settings:?}: {error:?}"),
    }
}

/// Raden slik besvarelsen viser den: inndata, tegn og svar.
fn shown(row: &CasRowDto) -> String {
    let line = &row.result[0];
    let sign = serde_json::to_value(line.sign).unwrap();
    format!("{} {} {}", row.input, sign.as_str().unwrap(), line.value.text)
}

/// Radene per deloppgave, med ● eller ○.
fn sections(view: &AnswerView) -> Vec<(Option<String>, Vec<String>)> {
    view.sections
        .iter()
        .map(|s| {
            let rows = s
                .rows
                .iter()
                .map(|r| format!("{} {}", if r.included { "●" } else { "○" }, r.row.input))
                .collect();
            (s.letter.clone(), rows)
        })
        .collect()
}

#[test]
fn posts_land_in_the_subtask_and_follow_include_delete_and_undo() {
    let mut s = Session::new();
    put(&mut s, "a)");
    put(&mut s, "1 + 1");
    let right = post(&mut s, &panel("binomial", json!({"n": "20", "p": "0.3"}), "right", "8", ""));
    assert!(right.post);
    assert_eq!(right.row, 3);
    // Samme regel som `1 - Binomisk(20, 0.3, 7, sann)` i en CAS-rad.
    assert_eq!(shown(&right), "Binomisk(20, 0.3): P(X ≥ 8) approx 0.2277282026");
    put(&mut s, "b)");
    let between =
        post(&mut s, &panel("binomial", json!({"n": "20", "p": "0.3"}), "between", "3", "6"));
    assert_eq!(shown(&between), "Binomisk(20, 0.3): P(3 ≤ X ≤ 6) approx 0.5725266799");
    // Panelets standardgrense står skrevet ut i posten.
    let left = post(&mut s, &panel("normal", json!({"mu": "0", "sigma": "1"}), "left", "", "1"));
    assert_eq!(shown(&left), "Normal(0, 1): P(X ≤ 1) approx 0.8413447461");

    let view = s.answer_view();
    assert_eq!(
        sections(&view),
        vec![
            (Some("a".into()), vec!["● 1 + 1".into(), "● Binomisk(20, 0.3): P(X ≥ 8)".into()]),
            (
                Some("b".into()),
                vec!["● Binomisk(20, 0.3): P(3 ≤ X ≤ 6)".into(), "● Normal(0, 1): P(X ≤ 1)".into()]
            ),
        ]
    );

    // ○, så sletting og angring av begge.
    s.cas_include(3, &right.input, false);
    assert!(!s.answer_view().sections[0].rows[1].included);
    assert!(s.cas_delete(5));
    assert_eq!(s.cas_rows().len(), 5);
    s.undo();
    assert_eq!(s.cas_rows()[4].input, between.input);
    assert!(s.cas_rows()[4].post);
    s.undo();
    assert!(s.answer_view().sections[0].rows[1].included);
}

#[test]
fn writing_over_a_post_makes_an_ordinary_row() {
    let mut s = Session::new();
    post(&mut s, &panel("poisson", json!({"lambda": "4"}), "left", "", "2"));
    let CasResult::Ok { row } = s.cas_eval(1, "2 + 2", CasMode::Exact) else { panic!() };
    assert!(!row.post);
    assert_eq!(row.result[0].value.text, "4");
}

#[test]
fn a_post_is_computed_again_from_a_slider() {
    let mut host = Host::new(None);
    let InputResult::Ok { object } = host.session.eval_input("n = 20") else { panic!() };
    let first = post(
        &mut host.session,
        &panel("binomial", json!({"n": "n", "p": "0.5"}), "left", "", "10"),
    );
    assert_eq!(shown(&first), "Binomisk(n, 0.5): P(X ≤ 10) approx 0.588098526");
    assert!(host.session.set_slider(object.id, 10.0, None));
    assert_eq!(host.session.cas_rows()[0].result[0].value.text, "1");
    // Uten et tall for n har posten en feil og er ute av besvarelsen.
    host.session.delete_object(object.id);
    let row = &host.session.cas_rows()[0];
    assert!(row.error.is_some(), "{row:?}");
    assert!(!host.session.answer_view().sections[0].rows[0].included);
}

/// Rad 2 (`$1` i `below`) under `first`, og det rad 1 blir etter at rad 1 er slettet. `first`
/// er posten eller kommandoen panelet viser for samme utregning.
fn after(first: impl FnOnce(&mut Session), below: &str) -> (String, String) {
    let mut s = Session::new();
    first(&mut s);
    put(&mut s, below);
    let row = &s.cas_rows()[1];
    let before = format!("{:?} {}", row.status, row.result[0].value.text);
    assert!(s.cas_delete(1));
    let left = &s.cas_rows()[0];
    let deleted = format!("{} {:?} {:?} {:?}", left.input, left.status, left.output, left.error);
    (before, deleted)
}

// GPT-kontrollen F1: `$n` til en post er sannsynligheten, som fra fordelingskommandoen.
#[test]
fn rows_below_read_the_post_with_dollar_n() {
    let (with_post, post_deleted) = after(
        |s| {
            post(s, &panel("binomial", json!({"n": "20", "p": "0.3"}), "right", "8", ""));
        },
        "1-$1",
    );
    assert_eq!(with_post, "Ok 0.7722717974");
    let (with_command, command_deleted) =
        after(|s| drop(put(s, "1 - Binomisk(20, 0.3, 7, sann)")), "1-$1");
    assert_eq!(with_post, with_command);
    // Slettes posten, går det radene under som når en vanlig rad slettes.
    assert_eq!(post_deleted, command_deleted);

    // Regnes posten ut på nytt, følger raden under.
    let mut host = Host::new(None);
    let InputResult::Ok { object } = host.session.eval_input("n = 20") else { panic!() };
    post(&mut host.session, &panel("binomial", json!({"n": "n", "p": "0.5"}), "left", "", "10"));
    put(&mut host.session, "1-$1");
    assert_eq!(host.session.cas_rows()[1].result[0].value.text, "0.411901474");
    assert!(host.session.set_slider(object.id, 10.0, None));
    assert_eq!(host.session.cas_rows()[1].result[0].value.text, "0");
}

#[test]
fn posts_are_saved_as_3_5_and_read_back() {
    let dir = TempDir::new();
    let path = dir.join("poster.skcas");
    let mut host = Host::new(None);
    put(&mut host.session, "a)");
    post(&mut host.session, &panel("binomial", json!({"n": "20", "p": "0.3"}), "right", "8", ""));
    host.session.cas_include(2, "Binomisk(20, 0.3): P(X ≥ 8)", false);
    // Panelets egen tilstand er noe annet enn postene.
    let before = host.session.probability_settings();
    host.save_to(path.clone()).unwrap();
    let saved = read(&path);
    assert_eq!(saved["format"], json!({"major": 3, "minor": 5}));
    let row = &saved["tasks"][0]["plane"]["casRows"][1];
    assert_eq!(row["input"], "Binomisk(20, 0.3): P(X ≥ 8)");
    assert_eq!(
        row["probability"],
        json!({"distribution": "binomial", "params": {"n": "20", "p": "0.3"}, "mode": "right", "a": "8"})
    );
    assert_eq!(row["included"], false);
    assert_eq!(row["output"]["text"], "0.2277282026");

    // Det lagrede svaret er ikke fasit: et galt svar i filen regnes ut på nytt.
    let mut changed = saved.clone();
    changed["tasks"][0]["plane"]["casRows"][1]["output"]["text"] = json!("0.99");
    changed["tasks"][0]["plane"]["casRows"][1]["input"] = json!("noe annet");
    // Et felt fra en nyere underversjon skrives tilbake uendret.
    changed["tasks"][0]["plane"]["casRows"][1]["probability"]["framtid"] = json!({"x": 1});
    write(&path, &changed);
    let mut again = Host::new(None);
    again.open(path.clone()).unwrap();
    let rows = again.session.cas_rows();
    assert!(rows[1].post);
    assert_eq!(shown(&rows[1]), "Binomisk(20, 0.3): P(X ≥ 8) approx 0.2277282026");
    assert!(!again.session.answer_view().sections[0].rows[0].included);
    assert_eq!(again.session.probability_settings(), before);
    again.save_to(path.clone()).unwrap();
    assert_eq!(
        read(&path)["tasks"][0]["plane"]["casRows"][1]["probability"]["framtid"],
        json!({"x": 1})
    );
}

#[test]
fn a_3_4_file_opens_unchanged() {
    let dir = TempDir::new();
    let path = dir.join("gammel.skcas");
    let mut host = Host::new(None);
    put(&mut host.session, "a)");
    put(&mut host.session, "Binomisk(20, 0.3, 7, sann)");
    put(&mut host.session, "x^2 = 4");
    host.save_to(path.clone()).unwrap();
    let mut old = read(&path);
    old["format"] = json!({"major": 3, "minor": 4});
    write(&path, &old);

    let mut reopened = Host::new(None);
    reopened.open(path.clone()).unwrap();
    assert!(reopened.session.cas_rows().iter().all(|r| !r.post));
    reopened.save_to(path.clone()).unwrap();
    let saved = read(&path);
    assert_eq!(saved["format"], json!({"major": 3, "minor": 5}));
    assert_eq!(saved["tasks"], old["tasks"]);
}

#[test]
fn the_command_runs_on_the_plane_and_rejects_what_the_panel_rejects() {
    let mut host = Host::new(None);
    let reply = call(
        &mut host,
        "probability_post",
        json!({"settings": panel("binomial", json!({"n": "20", "p": "1.5"}), "left", "", "3")}),
    )
    .unwrap();
    assert!(reply.get("code").is_some(), "{reply}");
    assert!(host.session.cas_rows().is_empty());
    call(&mut host, "set_surface", json!({"surface": "space"})).unwrap();
    call(
        &mut host,
        "probability_post",
        json!({"settings": panel("binomial", json!({"n": "20", "p": "0.5"}), "left", "", "3")}),
    )
    .unwrap();
    assert_eq!(host.session.cas_rows_of(skolecas_api::SurfaceKind::Plane).len(), 1);
    assert!(host.session.cas_rows_of(skolecas_api::SurfaceKind::Space).is_empty());
}
