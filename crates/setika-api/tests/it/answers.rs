//! Besvarelsen (B9 fase 3, `docs/besvarelse.md` K8–K10, P4, P5): svar per deloppgave, ●/○ per
//! rad, «mangler svar» på fanen og figuren per deloppgave, gjennom oppgavebytte, lagring, åpning,
//! sikkerhetskopi og angre.

use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

use crate::common::{put, rpc};
use serde_json::{Value, json};
use setika_api::rpc::call;
use setika_api::{AnswerView, CasMode, CasResult, Host, SurfaceKind};

struct TempDir(PathBuf);

impl TempDir {
    fn new() -> Self {
        static COUNTER: AtomicU64 = AtomicU64::new(0);
        let n = COUNTER.fetch_add(1, Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!("setika-answers-{}-{n}", std::process::id()));
        let _ = fs::remove_dir_all(&path);
        fs::create_dir_all(&path).unwrap();
        TempDir(path)
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn view(host: &mut Host) -> AnswerView {
    host.session.answer_view()
}

fn letters(view: &AnswerView) -> Vec<Option<&str>> {
    view.sections.iter().map(|s| s.letter.as_deref()).collect()
}

fn answer<'a>(view: &'a AnswerView, letter: &str) -> &'a str {
    let section = view.sections.iter().find(|s| s.letter.as_deref() == Some(letter));
    section.map(|s| s.answer.as_str()).expect(letter)
}

fn orphans(view: &AnswerView) -> Vec<(&str, &str)> {
    view.orphans.iter().map(|o| (o.letter.as_str(), o.text.as_str())).collect()
}

/// `missing` for hver oppgave i fanelisten.
fn missing(host: &mut Host) -> Vec<Vec<String>> {
    let list = rpc(host, "task_list", json!({}));
    list["tasks"]
        .as_array()
        .unwrap()
        .iter()
        .map(|t| serde_json::from_value(t["missing"].clone()).unwrap())
        .collect()
}

fn task_ids(host: &mut Host) -> Vec<Value> {
    let list = rpc(host, "task_list", json!({}));
    list["tasks"].as_array().unwrap().iter().map(|t| t["id"].clone()).collect()
}

/// Oppgave 1: `x + 1`, så a) og b) med en rad hver. Oppgave 2: bare `a)`.
fn two_tasks(host: &mut Host) {
    for text in ["x + 1", "a)", "2 + 3", "b)", "x^2 = 4"] {
        put(&mut host.session, text);
    }
    rpc(host, "answer_set", json!({ "letter": "a", "text": "Svaret er 5." }));
    rpc(host, "task_add", json!({}));
    put(&mut host.session, "a)");
}

fn assert_two_tasks(host: &mut Host) {
    assert_eq!(missing(host), [vec!["b".to_owned()], vec!["a".to_owned()]]);
    let ids = task_ids(host);
    rpc(host, "task_select", json!({ "id": ids[0] }));
    let v = view(host);
    assert_eq!(letters(&v), [None, Some("a"), Some("b")]);
    assert_eq!(answer(&v, "a"), "Svaret er 5.");
    assert_eq!(answer(&v, "b"), "");
    assert_eq!(v.missing, ["b"]);
    assert!(v.sections[0].answer.is_empty(), "delen uten bokstav har sitt eget, tomme svar");
}

#[test]
fn answers_follow_task_switches_saving_opening_and_the_backup() {
    let dir = TempDir::new();
    let data = dir.0.join("data");
    let mut host = Host::new(Some(data.clone()));
    two_tasks(&mut host);
    // Prikken stemmer også for den parkerte oppgaven.
    assert_two_tasks(&mut host);

    // Kopien en økt som krasjet, ville etterlatt (selve økten lever videre her).
    let leftover = setika_doc::Autosave::create(&data).unwrap();
    leftover.write(&host.to_document().unwrap()).unwrap();
    drop(leftover);
    let mut again = Host::new(Some(data));
    again.recover(true).unwrap();
    assert_two_tasks(&mut again);

    let path = dir.0.join("svar.setika");
    host.save_to(path.clone()).unwrap();
    let saved = setika_doc::load(&path).unwrap();
    assert_eq!(saved.tasks[0].answers.get("a").map(String::as_str), Some("Svaret er 5."));
    let mut other = Host::new(None);
    other.open(path).unwrap();
    assert!(!other.dirty());
    assert_two_tasks(&mut other);
}

#[test]
fn writing_an_answer_makes_the_document_unsaved_and_clears_the_dot() {
    let dir = TempDir::new();
    let mut host = Host::new(None);
    put(&mut host.session, "a)");
    host.save_to(dir.0.join("a.setika")).unwrap();
    assert!(!host.dirty());
    assert_eq!(missing(&mut host), [vec!["a".to_owned()]]);
    // Bare mellomrom er ikke et svar.
    rpc(&mut host, "answer_set", json!({ "letter": "a", "text": "  \n" }));
    assert!(host.dirty());
    assert_eq!(missing(&mut host), [vec!["a".to_owned()]]);
    let list = rpc(&mut host, "answer_set", json!({ "letter": "a", "text": "x = 2" }));
    assert_eq!(list["tasks"][0]["missing"], json!([]), "svaret gir den nye fanelisten");
    // Tom tekst fjerner svaret.
    rpc(&mut host, "answer_set", json!({ "letter": "a", "text": "" }));
    assert!(view(&mut host).sections[0].answer.is_empty());
    assert_eq!(missing(&mut host), [vec!["a".to_owned()]]);
}

#[test]
fn bad_letters_and_long_answers_are_refused() {
    let mut host = Host::new(None);
    for letter in ["", "ab", "B", "æ", "1"] {
        let e = call(&mut host, "answer_set", json!({ "letter": letter, "text": "x" }));
        assert_eq!(e.expect_err(letter).code, "answer.badLetter", "{letter}");
    }
    let long = "x".repeat(setika_doc::MAX_ANSWER_CHARS + 1);
    let e = call(&mut host, "answer_set", json!({ "letter": "a", "text": long }));
    assert_eq!(e.expect_err("for langt").code, "answer.tooLong");
}

#[test]
fn a_task_with_only_an_answer_is_not_empty() {
    let mut host = Host::new(None);
    put(&mut host.session, "a)");
    rpc(&mut host, "answer_set", json!({ "letter": "a", "text": "Ja." }));
    // Merket slettes; svaret står igjen uten deloppgave, og oppgaven er ikke tom.
    rpc(&mut host, "cas_delete", json!({ "row": 1 }));
    assert!(host.session.cas_rows().is_empty());
    let list = rpc(&mut host, "task_list", json!({}));
    assert_eq!(list["tasks"][0]["empty"], false);
    assert_eq!(orphans(&view(&mut host)), [("a", "Ja.")]);
    // Eleven sletter svaret selv; da er oppgaven tom.
    rpc(&mut host, "answer_set", json!({ "letter": "a", "text": "" }));
    assert_eq!(rpc(&mut host, "task_list", json!({}))["tasks"][0]["empty"], true);
}

#[test]
fn the_answer_follows_the_letter_when_the_marker_moves_is_renamed_or_deleted() {
    let mut host = Host::new(None);
    for text in ["a)", "1 + 1", "b)", "2 + 2"] {
        put(&mut host.session, text);
    }
    rpc(&mut host, "answer_set", json!({ "letter": "b", "text": "Fire." }));
    // Flyttes merket (en rad over slettes), står svaret fortsatt under b.
    rpc(&mut host, "cas_delete", json!({ "row": 2 }));
    assert_eq!(answer(&view(&mut host), "b"), "Fire.");
    // Nytt navn: b blir c. Svaret hører til b, så c mangler svar og b-svaret står uten merke.
    let row = host.session.cas_eval(2, "c)", CasMode::Exact);
    assert!(matches!(row, CasResult::Ok { .. }));
    let v = view(&mut host);
    assert_eq!(letters(&v), [Some("a"), Some("c")]);
    assert_eq!(answer(&v, "c"), "");
    assert_eq!(orphans(&v), [("b", "Fire.")]);
    // Angres navnet, er svaret tilbake under b.
    rpc(&mut host, "undo", json!({}));
    let v = view(&mut host);
    assert_eq!(answer(&v, "b"), "Fire.");
    assert!(v.orphans.is_empty());
    // Slettes merket, blir svaret stående til eleven sletter det.
    rpc(&mut host, "cas_delete", json!({ "row": 2 }));
    assert_eq!(orphans(&view(&mut host)), [("b", "Fire.")]);
}

#[test]
fn include_toggles_with_one_click_and_can_be_undone_and_saved() {
    let dir = TempDir::new();
    let mut host = Host::new(None);
    for text in ["a)", "1 + 1", "1/0"] {
        put(&mut host.session, text);
    }
    let included = |host: &mut Host| -> Vec<bool> {
        view(host).sections[0].rows.iter().map(|r| r.included).collect()
    };
    // Regelen: rader med feil er ute, resten inne. Merket er ikke en rad i besvarelsen.
    assert_eq!(included(&mut host), [true, false]);
    let click = |host: &mut Host, row: usize, input: &str, on: bool| {
        rpc(host, "cas_include", json!({ "row": row, "input": input, "included": on }));
    };
    click(&mut host, 2, "1 + 1", false);
    click(&mut host, 3, "1/0", true);
    assert_eq!(included(&mut host), [false, true]);
    rpc(&mut host, "undo", json!({}));
    assert_eq!(included(&mut host), [false, false]);
    rpc(&mut host, "redo", json!({}));
    assert_eq!(included(&mut host), [false, true]);
    // En gammel knapp (teksten står ikke lenger slik) endrer ingenting.
    click(&mut host, 2, "2 + 2", true);
    assert_eq!(included(&mut host), [false, true]);

    let path = dir.0.join("valg.setika");
    host.save_to(path.clone()).unwrap();
    let mut other = Host::new(None);
    other.open(path.clone()).unwrap();
    assert_eq!(included(&mut other), [false, true]);
    // Tilbake til regelen: valget glemmes, så fila ikke har noe valg igjen.
    click(&mut other, 2, "1 + 1", true);
    click(&mut other, 3, "1/0", false);
    other.save_to(path.clone()).unwrap();
    let text = fs::read_to_string(&path).unwrap_or_default();
    let saved = setika_doc::load(&path).unwrap();
    let rows = &saved.tasks[0].plane.cas_rows;
    assert!(rows.iter().all(|r| r.included.is_none()), "{text}");
}

#[test]
fn a_choice_stays_when_the_row_is_rewritten() {
    let mut host = Host::new(None);
    put(&mut host.session, "1 + 1");
    rpc(&mut host, "cas_include", json!({ "row": 1, "input": "1 + 1", "included": false }));
    host.session.cas_eval(1, "2 + 2", CasMode::Exact);
    assert!(!view(&mut host).sections[0].rows[0].included);
}

#[test]
fn rows_in_3d_stand_under_the_same_letter_after_the_2d_rows() {
    let mut host = Host::new(None);
    for text in ["a)", "1 + 1"] {
        put(&mut host.session, text);
    }
    host.session.set_surface(SurfaceKind::Space);
    for text in ["a)", "2 + 2"] {
        put(&mut host.session, text);
    }
    let v = view(&mut host);
    assert_eq!(letters(&v), [Some("a")]);
    let surfaces: Vec<SurfaceKind> = v.sections[0].rows.iter().map(|r| r.surface).collect();
    assert_eq!(surfaces, [SurfaceKind::Plane, SurfaceKind::Space]);
}

/// Panelet står i 2D og sender ●/○ for en 3D-rad med `surface`; valget angres i 3D, ikke i 2D.
#[test]
fn include_on_a_3d_row_from_2d_is_undone_in_3d() {
    let mut host = Host::new(None);
    for text in ["a)", "1 + 1"] {
        put(&mut host.session, text);
    }
    host.session.set_surface(SurfaceKind::Space);
    put(&mut host.session, "a)");
    put(&mut host.session, "2 + 2");
    host.session.set_surface(SurfaceKind::Plane);
    let included = |host: &mut Host| -> Vec<bool> {
        view(host).sections[0].rows.iter().map(|r| r.included).collect()
    };
    assert_eq!(included(&mut host), [true, true]);
    let args = json!({ "row": 2, "input": "2 + 2", "included": false, "surface": "space" });
    rpc(&mut host, "cas_include", args);
    assert_eq!(included(&mut host), [true, false]);
    assert_eq!(host.session.selected_surface(), SurfaceKind::Plane, "2D er fortsatt valgt");
    rpc(&mut host, "undo", json!({ "surface": "space" }));
    assert_eq!(included(&mut host), [true, true]);
    rpc(&mut host, "redo", json!({ "surface": "space" }));
    assert_eq!(included(&mut host), [true, false]);
}

fn figure(host: &mut Host, letter: Option<&str>) -> Value {
    let args = json!({ "letter": letter, "widthPx": 300.0, "heightPx": 200.0 });
    rpc(host, "answer_figure", args)
}

fn inside(bounds: &Value, x: f64, y: f64) -> bool {
    let b = |k: &str| bounds[k].as_f64().unwrap();
    b("xmin") < x && x < b("xmax") && b("ymin") < y && y < b("ymax")
}

#[test]
fn the_figure_shows_the_rows_objects_and_what_they_build_on() {
    let mut host = Host::new(None);
    for text in ["a)", "A := (1, 2)", "b)", "B := A + [10, 0]", "c)", "2 + 3"] {
        put(&mut host.session, text);
    }
    let v = view(&mut host);
    let has: Vec<bool> = v.sections.iter().map(|s| s.figure).collect();
    assert_eq!(has, [true, true, false]);

    let a = figure(&mut host, Some("a"));
    assert!(a["svg"].as_str().is_some_and(|s| s.starts_with("<svg")), "{a}");
    assert!(inside(&a["bounds"], 1.0, 2.0) && !inside(&a["bounds"], 11.0, 2.0), "{a}");
    assert_eq!(a["adjusted"], false);
    // B bygger på A fra raden over, så begge er med i b-figuren.
    let b = figure(&mut host, Some("b"));
    assert!(inside(&b["bounds"], 1.0, 2.0) && inside(&b["bounds"], 11.0, 2.0), "{b}");
    // Sideforholdet følger bildet, så en enhet er like lang begge veier.
    let span = |b: &Value, lo: &str, hi: &str| b[hi].as_f64().unwrap() - b[lo].as_f64().unwrap();
    let ratio = span(&b["bounds"], "xmin", "xmax") / span(&b["bounds"], "ymin", "ymax");
    assert!((ratio - 1.5).abs() < 1e-9, "{ratio}");
    assert_eq!(figure(&mut host, Some("c"))["svg"], Value::Null);

    // En rad som er ute (○), er ikke med i figuren.
    rpc(&mut host, "cas_include", json!({ "row": 2, "input": "A := (1, 2)", "included": false }));
    assert!(!view(&mut host).sections[0].figure);
    assert_eq!(figure(&mut host, Some("a"))["svg"], Value::Null);
}

#[test]
fn an_adjusted_view_is_kept_per_letter_and_saved() {
    let dir = TempDir::new();
    let mut host = Host::new(None);
    for text in ["a)", "A := (1, 2)"] {
        put(&mut host.session, text);
    }
    let chosen = json!({ "xmin": -20.0, "xmax": 10.0, "ymin": -5.0, "ymax": 15.0 });
    rpc(&mut host, "answer_set_figure", json!({ "letter": "a", "bounds": chosen }));
    assert!(host.dirty());
    let a = figure(&mut host, Some("a"));
    assert_eq!(a["adjusted"], true);
    assert_eq!(a["bounds"]["xmin"], -20.0);
    assert_eq!(a["bounds"]["xmax"], 10.0);
    // Mens eleven justerer, går utsnittet i kallet foran det lagrede.
    let trying = json!({ "xmin": 0.0, "xmax": 3.0, "ymin": 0.0, "ymax": 2.0 });
    let args = json!({ "letter": "a", "bounds": trying, "widthPx": 300.0, "heightPx": 200.0 });
    assert_eq!(rpc(&mut host, "answer_figure", args)["bounds"]["xmax"], 3.0);
    // Et utsnitt uten areal nektes.
    let flat = json!({ "xmin": 1.0, "xmax": 1.0, "ymin": 0.0, "ymax": 2.0 });
    assert!(
        call(&mut host, "answer_set_figure", json!({ "letter": "a", "bounds": flat })).is_err()
    );

    let path = dir.0.join("utsnitt.setika");
    host.save_to(path.clone()).unwrap();
    let mut other = Host::new(None);
    other.open(path).unwrap();
    assert_eq!(figure(&mut other, Some("a"))["bounds"]["xmin"], -20.0);
    // «Tilpass» viser det tilpassede uten å glemme det lagrede.
    let args = json!({ "letter": "a", "fitted": true, "widthPx": 300.0, "heightPx": 200.0 });
    let preview = rpc(&mut other, "answer_figure", args);
    assert!(inside(&preview["bounds"], 1.0, 2.0) && !inside(&preview["bounds"], -15.0, 2.0));
    assert_eq!(figure(&mut other, Some("a"))["bounds"]["xmin"], -20.0);
    // Tomt utsnitt gir det tilpassede tilbake.
    rpc(&mut other, "answer_set_figure", json!({ "letter": "a", "bounds": null }));
    let fitted = figure(&mut other, Some("a"));
    assert_eq!(fitted["adjusted"], false);
    assert!(inside(&fitted["bounds"], 1.0, 2.0) && !inside(&fitted["bounds"], -15.0, 2.0));
}

#[test]
fn answer_commands_are_refused_for_a_parked_task() {
    let mut host = Host::new(None);
    let first = task_ids(&mut host)[0].clone();
    rpc(&mut host, "task_add", json!({}));
    let e = call(&mut host, "answer_set", json!({ "letter": "a", "text": "x", "task": first }));
    assert_eq!(e.expect_err("parkert").code, "task.notActive");
}

// Rettingsrunde 1 etter Codex-review: ett funn, én test.

/// R4: et lagret utsnitt så stort at bredden blir uendelig, gir det tilpassede.
#[test]
fn r4_a_view_that_cannot_be_drawn_gives_the_fitted_one() {
    let mut host = Host::new(None);
    for text in ["a)", "A := (1, 2)"] {
        put(&mut host.session, text);
    }
    let huge = json!({ "xmin": -1e308, "xmax": 1e308, "ymin": -1.0, "ymax": 1.0 });
    rpc(&mut host, "answer_set_figure", json!({ "letter": "a", "bounds": huge }));
    let a = figure(&mut host, Some("a"));
    assert!(a["svg"].as_str().is_some(), "{a}");
    assert_eq!(a["adjusted"], false);
    assert!(inside(&a["bounds"], 1.0, 2.0), "{a}");
    // Også mens eleven justerer.
    let args = json!({ "letter": "a", "bounds": huge, "widthPx": 300.0, "heightPx": 200.0 });
    let trying = rpc(&mut host, "answer_figure", args);
    assert!(trying["svg"].as_str().is_some() && inside(&trying["bounds"], 1.0, 2.0), "{trying}");
}

/// R5: en ellipse og en halvsirkelbue står helt inne i den tilpassede figuren.
#[test]
fn r5_the_fitted_view_holds_the_whole_ellipse_and_arc() {
    let mut host = Host::new(None);
    for text in ["a)", "k := Ellipse((-19, 0), (19, 0), 20)"] {
        put(&mut host.session, text);
    }
    let a = figure(&mut host, Some("a"));
    assert!(inside(&a["bounds"], 19.5, 0.0) && inside(&a["bounds"], -19.5, 0.0), "{a}");
    // Endene og sentrum ligger på en linje; toppen av buen ligger 30 over.
    for text in ["b)", "M := (0, 0)", "P := (30, 0)", "Q := (-30, 0)", "Sirkelbue(M, P, Q)"] {
        put(&mut host.session, text);
    }
    let b = figure(&mut host, Some("b"));
    assert!(inside(&b["bounds"], 0.0, 29.5), "{b}");
}

/// R6: et listepunkt som ligger oppå et punkt fra en annen deloppgave, tegnes likevel.
#[test]
fn r6_a_list_point_on_a_point_from_another_subtask_is_drawn() {
    let mut host = Host::new(None);
    for text in ["a)", "A := (1, 2)", "b)", "L := {(1, 2), (5, 5)}"] {
        put(&mut host.session, text);
    }
    let svg = figure(&mut host, Some("b"))["svg"].as_str().unwrap().to_owned();
    assert_eq!(svg.matches("<circle").count(), 2, "{svg}");
}

/// R7: «Flytt til 3D» tar ●/○ med i samme angresteg.
#[test]
fn r7_move_to_3d_keeps_the_include_choice() {
    let dir = TempDir::new();
    let mut host = Host::new(None);
    let typed = put(&mut host.session, "(1, 2, 3)");
    assert!(typed.error.is_some(), "{typed:?}");
    // Raden har feil i 2D, så regelen holder den ute; eleven tar den med.
    rpc(&mut host, "cas_include", json!({ "row": 1, "input": "(1, 2, 3)", "included": true }));
    rpc(&mut host, "cas_move_to_space", json!({ "row": 1 }));
    let path = dir.0.join("flyttet.setika");
    host.save_to(path.clone()).unwrap();
    let saved = setika_doc::load(&path).unwrap();
    assert_eq!(saved.tasks[0].space.cas_rows[0].included, Some(true));
    // Ett angresteg i 3D fjerner raden med valget.
    rpc(&mut host, "undo", json!({ "surface": "space" }));
    assert!(host.session.cas_rows_of(SurfaceKind::Space).is_empty());
}

fn framed(rows: &[&str]) -> Value {
    let mut host = Host::new(None);
    for text in std::iter::once(&"a)").chain(rows) {
        put(&mut host.session, text);
    }
    figure(&mut host, Some("a"))
}

fn width(bounds: &Value) -> f64 {
    bounds["xmax"].as_f64().unwrap() - bounds["xmin"].as_f64().unwrap()
}

fn height(bounds: &Value) -> f64 {
    bounds["ymax"].as_f64().unwrap() - bounds["ymin"].as_f64().unwrap()
}

/// Gjør aksene i grafikken ulike (B25): målestokken loddrett per vannrett blir `ratio`.
fn stretch(host: &mut Host, ratio: f64) {
    let mut settings = rpc(host, "view_state", json!({}))["settings"].clone();
    settings["graphics"]["lockRatio"] = json!((ratio - 1.0).abs() < 1e-9);
    settings["graphics"]["ratio"] = json!(ratio);
    rpc(host, "set_settings", json!({ "settings": settings }));
}

fn units_per_px(figure: &Value, width_px: f64, height_px: f64) -> (f64, f64) {
    let b = |k: &str| figure["bounds"][k].as_f64().unwrap();
    ((b("xmax") - b("xmin")) / width_px, (b("ymax") - b("ymin")) / height_px)
}

/// B25: et strukket utsnitt lagres med dokumentet, og figuren i besvarelsen og PDF-en er den samme
/// etter åpning. Målestokken loddrett er da `ratio` ganger den vannrette.
#[test]
fn b25_a_stretched_view_is_saved_and_gives_the_same_figure_in_the_answer_and_the_pdf() {
    let dir = TempDir::new();
    let mut host = Host::new(None);
    for text in ["a)", "c := Sirkel((0, 0), 5)", "A := (30, 3)"] {
        put(&mut host.session, text);
    }
    let even = figure(&mut host, Some("a"));
    stretch(&mut host, 4.0);
    let tall = figure(&mut host, Some("a"));
    assert_ne!(even["svg"], tall["svg"]);
    // Enhetene er fire ganger lengre loddrett enn vannrett, så figuren rommer fire ganger mer
    // loddrett i enheter per piksel enn vannrett i forhold til 1:1.
    let (x, y) = units_per_px(&tall, 300.0, 200.0);
    assert!((x / y - 4.0).abs() < 1e-9, "{tall}");
    assert!(inside(&tall["bounds"], 30.0, 3.0) && inside(&tall["bounds"], -5.0, -5.0), "{tall}");
    // Eleven har justert utsnittet (dialogen sender tilbake bounds med bildets proportioner):
    // utsnittet brukes som det er, også i kallet som tegner.
    let chosen = json!({ "xmin": -12.0, "xmax": 12.0, "ymin": -2.0, "ymax": 2.0 });
    rpc(&mut host, "answer_set_figure", json!({ "letter": "a", "bounds": chosen }));
    let adjusted = figure(&mut host, Some("a"));
    assert_eq!(adjusted["adjusted"], true);
    let (x, y) = units_per_px(&adjusted, 300.0, 200.0);
    assert!((x / y - 4.0).abs() < 1e-9, "{adjusted}");
    // Utsnittet i PDF-en (`delivery_view`) er det samme som figuren i panelet, med bildets mål.
    let delivery = host.delivery_view().unwrap();
    let pdf = delivery.tasks[0].sections[0].figure.clone().unwrap();
    let panel = rpc(
        &mut host,
        "answer_figure",
        json!({ "letter": "a", "widthPx": 340.0, "heightPx": 255.0 }),
    );
    assert_eq!(Some(pdf.as_str()), panel["svg"].as_str());

    let path = dir.0.join("strukket.setika");
    host.save_to(path.clone()).unwrap();
    let mut other = Host::new(None);
    other.open(path).unwrap();
    assert_eq!(figure(&mut other, Some("a")), adjusted);
    let again = other.delivery_view().unwrap().tasks[0].sections[0].figure.clone().unwrap();
    assert_eq!(pdf, again);
    let settings = rpc(&mut other, "view_state", json!({}))["settings"].clone();
    assert_eq!(settings["graphics"]["ratio"], 4.0);
    assert_eq!(settings["graphics"]["lockRatio"], false);

    // «1:1» i grafikken: et justert utsnitt med en sirkel i figuren utvides til 1:1, og «Tilpass»
    // (ingen lagret valg) gir runde sirkler også.
    stretch(&mut other, 1.0);
    let (x, y) = units_per_px(&figure(&mut other, Some("a")), 300.0, 200.0);
    assert!((x / y - 1.0).abs() < 1e-9);
    rpc(&mut other, "answer_set_figure", json!({ "letter": "a", "bounds": null }));
    let square = figure(&mut other, Some("a"));
    let (x, y) = units_per_px(&square, 300.0, 200.0);
    assert!((x / y - 1.0).abs() < 1e-9, "{square}");
    assert_ne!(square["svg"], adjusted["svg"]);
}

/// B25: uten strukne akser i grafikken velger figuren selv ulik målestokk når grafen ellers ville
/// blitt en stripe; strekker eleven aksene, følger figuren dem, og former holder 1:1.
#[test]
fn b25_the_fitted_figure_chooses_a_scale_only_when_the_student_has_not() {
    let mut host = Host::new(None);
    // Punktene rammer inn grafen (D341: figuren rammer inn det radene finner).
    for text in ["a)", "f(x) := x^2 - 4, 0 <= x <= 30", "A := (30, 896)", "B := (0, -4)"] {
        put(&mut host.session, text);
    }
    let auto = figure(&mut host, Some("a"));
    let (x, y) = units_per_px(&auto, 300.0, 200.0);
    // Grafen fyller figuren: en enhet er mye kortere loddrett enn vannrett.
    assert!(x / y < 0.1, "{auto}");
    assert!(inside(&auto["bounds"], 30.0, 896.0) && inside(&auto["bounds"], 0.0, -4.0), "{auto}");
    // Eleven har selv strukket aksene: figuren følger dem og velger ikke noe annet.
    stretch(&mut host, 20.0);
    let tall = figure(&mut host, Some("a"));
    let (x, y) = units_per_px(&tall, 300.0, 200.0);
    assert!((x / y - 20.0).abs() < 1e-9, "{tall}");
    assert!(inside(&tall["bounds"], 30.0, 896.0) && inside(&tall["bounds"], 0.0, -4.0), "{tall}");
    // «1:1» i grafikken: figuren velger selv igjen.
    stretch(&mut host, 1.0);
    assert_eq!(figure(&mut host, Some("a")), auto);
    // Med en sirkel i figuren holder den 1:1, selv med samme proporsjoner.
    put(&mut host.session, "c := Sirkel((15, 0), 15)");
    let round = figure(&mut host, Some("a"));
    let (x, y) = units_per_px(&round, 300.0, 200.0);
    assert!((x / y - 1.0).abs() < 1e-9, "{round}");
}

/// B25: et utsnitt eleven justerte mens grafen var en stripe (ikke 1:1), utvides til 1:1 når det
/// kommer en sirkel til i deloppgaven, og blir stående når eleven selv har strukket aksene.
#[test]
fn b25_a_saved_view_is_made_equal_when_a_circle_comes_to_the_answer() {
    let mut host = Host::new(None);
    // Punktene rammer inn grafen (D341: figuren rammer inn det radene finner).
    for text in ["a)", "f(x) := x^2 - 4, 0 <= x <= 30", "A := (30, 896)", "B := (0, -4)"] {
        put(&mut host.session, text);
    }
    // Eleven justerer det tilpassede (strekte) utsnittet og trykker «Ferdig».
    let auto = figure(&mut host, Some("a"));
    let (x, y) = units_per_px(&auto, 300.0, 200.0);
    assert!(x / y < 0.1, "{auto}");
    rpc(&mut host, "answer_set_figure", json!({ "letter": "a", "bounds": auto["bounds"] }));
    assert_eq!(figure(&mut host, Some("a"))["bounds"], auto["bounds"]);
    put(&mut host.session, "c := Sirkel((15, 0), 15)");
    let round = figure(&mut host, Some("a"));
    assert_eq!(round["adjusted"], true);
    let (x, y) = units_per_px(&round, 300.0, 200.0);
    assert!((x / y - 1.0).abs() < 1e-9, "{round}");
    // Utsnittet er utvidet om det samme midtpunktet, og alt som var med, er fortsatt med.
    assert!(
        inside(&round["bounds"], 0.0, -4.0) && inside(&round["bounds"], 30.0, 896.0),
        "{round}"
    );
    // Også i kallet mens eleven justerer, og i PDF-en.
    let args =
        json!({ "letter": "a", "bounds": auto["bounds"], "widthPx": 300.0, "heightPx": 200.0 });
    let trying = rpc(&mut host, "answer_figure", args);
    let (x, y) = units_per_px(&trying, 300.0, 200.0);
    assert!((x / y - 1.0).abs() < 1e-9, "{trying}");
    // Har eleven selv strukket aksene i grafikken, står det lagrede utsnittet som det er.
    stretch(&mut host, 0.05);
    assert_eq!(figure(&mut host, Some("a"))["bounds"], auto["bounds"]);
}

/// A6: sidenavnene i en trekant står i figuren i besvarelsen, og `c^2` er siden overfor C.
#[test]
fn a6_the_triangle_sides_are_named_in_the_figure_and_c_is_the_hypotenuse() {
    let mut host = Host::new(None);
    for text in ["a)", "A := (0, 0)", "B := (4, 0)", "C := (0, 3)", "t := Mangekant(A, B, C)"] {
        put(&mut host.session, text);
    }
    let svg = figure(&mut host, Some("a"))["svg"].as_str().unwrap().to_owned();
    for name in ["a", "b", "c"] {
        assert!(svg.contains(&format!(">{name}</text>")), "{name} mangler i figuren: {svg}");
    }
    // Siden overfor C er AB = 4, siden overfor A er BC = 5 og overfor B er CA = 3.
    put(&mut host.session, "a + 10 b + 100 c");
    let last = host.session.cas_rows().last().unwrap().clone();
    assert_eq!(last.output.unwrap().text, "435", "{:?}", last.input);
}

/// D341 (Q24): figuren rammer inn punktene radene i deloppgaven finner og skjæringen med y-aksen.
#[test]
fn d341_the_figure_frames_the_points_the_rows_find() {
    // Løs gir nullpunktene på grafen raden nevner; y-skjæringen (0, 3) er med.
    let a = framed(&["f(x) := x^2 - 4x + 3", "Løs(f(x) = 0)"]);
    for (x, y) in [(1.0, 0.0), (3.0, 0.0), (0.0, 3.0)] {
        assert!(inside(&a["bounds"], x, y), "({x}, {y}) {a}");
    }
    assert!(width(&a["bounds"]) < 12.0, "{a}");
    // Nullpunktene langt ute: y-skjæringen er med også når den ligger langt unna (D341).
    let z = framed(&["f(x) := (x - 50)^2 - 25", "Løs(f(x) = 0)"]);
    assert!(inside(&z["bounds"], 45.0, 0.0) && inside(&z["bounds"], 55.0, 0.0), "{z}");
    assert!(inside(&z["bounds"], 0.0, 2475.0), "{z}");
    // Ekstremalpunktet og tangeringspunktet (4, f(4)) = (4, 3).
    let b = framed(&["f(x) := x^2 - 4x + 3", "t(x) := Tangent(4, f)", "Ekstremalpunkt(f)"]);
    for (x, y) in [(2.0, -1.0), (4.0, 3.0), (0.0, 3.0)] {
        assert!(inside(&b["bounds"], x, y), "({x}, {y}) {b}");
    }
    // Løs(f(x) = 2) legger løsningene på grafen: y = 2.
    let c = framed(&["f(x) := (x - 20)^2", "Løs(f(x) = 4)"]);
    for (x, y) in [(18.0, 4.0), (22.0, 4.0), (0.0, 400.0)] {
        assert!(inside(&c["bounds"], x, y), "({x}, {y}) {c}");
    }
    // Skjæringen mellom to grafer, funnet med Skjæring.
    let d = framed(&["f(x) := x^2", "g(x) := 2x + 8", "Skjæring(f, g)"]);
    for (x, y) in [(-2.0, 4.0), (4.0, 16.0)] {
        assert!(inside(&d["bounds"], x, y), "({x}, {y}) {d}");
    }
    // En trekant er laget av radene og rammes inn, uten graf.
    let e = framed(&["A := (40, 40)", "B := (46, 40)", "Mangekant(A, B, (40, 48))"]);
    for (x, y) in [(40.0, 40.0), (46.0, 40.0), (40.0, 48.0)] {
        assert!(inside(&e["bounds"], x, y), "({x}, {y}) {e}");
    }
}

/// D341 (Q24): hvert punkt figuren rammer inn, har luft rundt seg.
#[test]
fn d341_the_figure_has_room_around_every_point() {
    // Hvert punkt utsnittet rammer inn, har luft til kanten: minst en fast andel av bredden og
    // høyden. Bunnpunktet mellom nullpunktene og x-aksen nær punktene er med (D341).
    type Case<'a> = (&'a [&'a str], &'a [(f64, f64)]);
    let cases: [Case; 3] = [
        (
            &["f(x) := x^2 - 2x - 3", "Løs(f(x) = 0)"],
            &[(-1.0, 0.0), (3.0, 0.0), (0.0, -3.0), (1.0, -4.0)],
        ),
        (&["f(x) := x^2 - 2x - 3", "Ekstremalpunkt(f)"], &[(1.0, -4.0), (0.0, -3.0), (0.0, 0.0)]),
        (&["f(x) := (x - 20)^2", "Løs(f(x) = 4)"], &[(18.0, 4.0), (22.0, 4.0), (0.0, 400.0)]),
    ];
    for (rows, points) in cases {
        let f = framed(rows);
        let b = |k: &str| f["bounds"][k].as_f64().unwrap();
        let (w, h) = (b("xmax") - b("xmin"), b("ymax") - b("ymin"));
        for &(x, y) in points {
            let room = [x - b("xmin"), b("xmax") - x].map(|d| d / w);
            let room_y = [y - b("ymin"), b("ymax") - y].map(|d| d / h);
            assert!(
                room.iter().chain(&room_y).all(|&r| r >= 0.08),
                "({x}, {y}) har for lite luft i {rows:?}: {f}"
            );
            // E124: også i piksler, så navnet på grafen og aksenavnet ved et punkt nær kanten
            // får plass (figuren er 300 × 200 px her).
            let px = [room[0] * 300.0, room[1] * 300.0, room_y[0] * 200.0, room_y[1] * 200.0];
            assert!(
                px.iter().all(|&r| r >= 30.0),
                "({x}, {y}) har under 30 px luft ({px:?}) i {rows:?}: {f}"
            );
        }
    }
}

/// #59 (eierens valg O1, 2026-12-23): finner radene ingen punkt, velger figuren utsnitt etter
/// særpunktene på grafene (D119), ikke elevens utsnitt i grafikken.
#[test]
fn issue59_without_found_points_the_figure_frames_the_graph() {
    let mut host = Host::new(None);
    for text in ["a)", "f(x) := (x - 50)^2 + 7"] {
        put(&mut host.session, text);
    }
    let generation = host.session.view_state().generation;
    let chosen = json!({ "xmin": -5.0, "xmax": 5.0, "ymin": -5.0, "ymax": 5.0 });
    let update = json!({ "update": { "generation": generation, "graphics": chosen } });
    rpc(&mut host, "set_view_state", update);
    let a = figure(&mut host, Some("a"));
    assert_eq!(a["adjusted"], false);
    // Toppunktet er med; y-skjæringen 2507 er for langt unna (som «Vis alt»).
    assert!(inside(&a["bounds"], 50.0, 7.0), "{a}");
    assert!(!inside(&a["bounds"], 0.0, 0.0), "{a}");
}

/// #59: uten punkter fra radene og med låst forhold velger figuren selv målestokk når innholdet
/// med 1:1 ville blitt en stripe (B25), så grafen ikke blir en loddrett strek. Med en sirkel i
/// figuren holder den 1:1.
#[test]
fn issue59_without_found_points_a_steep_graph_is_not_a_vertical_line() {
    let mut host = Host::new(None);
    for text in ["a)", "h(x) := 0.05x^3 - 2x + 300"] {
        put(&mut host.session, text);
    }
    let a = figure(&mut host, Some("a"));
    assert_eq!(a["adjusted"], false);
    assert!(inside(&a["bounds"], 0.0, 300.0), "{a}");
    let (x, y) = units_per_px(&a, 300.0, 200.0);
    assert!(x / y < 0.5, "grafen er en loddrett strek: {a}");
    put(&mut host.session, "c := Sirkel((0, 300), 5)");
    let round = figure(&mut host, Some("a"));
    let (x, y) = units_per_px(&round, 300.0, 200.0);
    assert!((x / y - 1.0).abs() < 1e-9, "{round}");
}

/// #59 (eierens valg O1, 2026-12-23): finner radene nøyaktig ett punkt, velger figuren utsnitt
/// etter særpunktene på grafene (D119) og tar med punktet. Én rad som finner skjæringen med
/// y-aksen skal ikke gi et utsnitt på fire enheter rundt punktet, der grafen er nesten loddrett.
#[test]
fn issue59_one_found_point_frames_the_graph_with_the_point() {
    let mut host = Host::new(None);
    for text in ["a)", "g(x) := 0.01x^3 + 300", "SkjæringYAkse(g)"] {
        put(&mut host.session, text);
    }
    let a = figure(&mut host, Some("a"));
    assert_eq!(a["adjusted"], false);
    // Skjæringen med y-aksen og nullpunktet ved x ≈ −31,07 (særpunktet til grafen) er med.
    for (x, y) in [(0.0, 300.0), (-31.0, 0.0)] {
        assert!(inside(&a["bounds"], x, y), "({x}, {y}) {a}");
    }
    // Eleven justerer utsnittet i forhåndsvisningen etterpå, og det står.
    let chosen = json!({ "xmin": -40.0, "xmax": 20.0, "ymin": -100.0, "ymax": 500.0 });
    rpc(&mut host, "answer_set_figure", json!({ "letter": "a", "bounds": chosen }));
    let adjusted = figure(&mut host, Some("a"));
    assert_eq!(adjusted["adjusted"], true);
    assert!(inside(&adjusted["bounds"], -39.0, 499.0), "{adjusted}");
}

/// #59 (O1): går deloppgaven fra to punkter til ett fordi en rad slettes, gjelder D119 i stedet
/// for D341. Med to punkter er y-skjæringen med selv langt unna (D341); med ett rammer figuren
/// inn grafen etter særpunktene, der y-skjæringen 2507 er for langt unna toppunktet.
#[test]
fn issue59_deleting_a_row_from_two_points_to_one_frames_the_graph() {
    let mut host = Host::new(None);
    for text in ["a)", "f(x) := (x - 50)^2 + 7", "Ekstremalpunkt(f)", "P := (60, 107)"] {
        put(&mut host.session, text);
    }
    let two = figure(&mut host, Some("a"));
    for (x, y) in [(50.0, 7.0), (60.0, 107.0), (0.0, 2507.0)] {
        assert!(inside(&two["bounds"], x, y), "({x}, {y}) {two}");
    }
    rpc(&mut host, "cas_delete", json!({ "row": 3 }));
    let one = figure(&mut host, Some("a"));
    assert!(inside(&one["bounds"], 50.0, 7.0), "{one}");
    assert!(!inside(&one["bounds"], 0.0, 2507.0), "y-skjæringen drar utsnittet ut: {one}");
}

/// #59 (O1): en deloppgave uten graf, med ett punkt, rammer inn punktet; en med bare tall har
/// ingen figur. Med flere grafer og ett punkt er særpunktene til begge grafene med.
#[test]
fn issue59_one_point_without_a_graph_and_with_several_graphs() {
    let point = framed(&["A := (40, 40)"]);
    assert!(inside(&point["bounds"], 40.0, 40.0), "{point}");
    assert!(width(&point["bounds"]) < 20.0, "{point}");
    let numbers = framed(&["3 * 7"]);
    assert!(numbers["svg"].is_null(), "{numbers}");
    let two = framed(&["f(x) := x^2 - 4", "g(x) := x - 10", "SkjæringYAkse(f)"]);
    for (x, y) in [(-2.0, 0.0), (2.0, 0.0), (0.0, -4.0), (10.0, 0.0)] {
        assert!(inside(&two["bounds"], x, y), "({x}, {y}) {two}");
    }
}

/// #59: en rett linje har ingen særpunkter å velge utsnitt etter (D119). Uten punkter fra radene
/// brukes elevens utsnitt, også et strukket, i stedet for en ramme rundt punktet på linja, der en
/// bratt linje blir en loddrett strek.
#[test]
fn issue59_a_straight_line_without_found_points_keeps_the_students_view() {
    let mut host = Host::new(None);
    for text in ["a)", "l: y = 35x/2 + 200"] {
        put(&mut host.session, text);
    }
    let generation = host.session.view_state().generation;
    let shown = json!({ "xmin": -10.0, "xmax": 50.0, "ymin": 0.0, "ymax": 1000.0 });
    let update = json!({ "update": { "generation": generation, "graphics": shown } });
    rpc(&mut host, "set_view_state", update);
    let a = figure(&mut host, Some("a"));
    assert!(width(&a["bounds"]) < 100.0, "x-området er blåst opp: {a}");
    for (x, y) in [(-9.5, 1.0), (49.5, 999.0)] {
        assert!(inside(&a["bounds"], x, y), "({x}, {y}) {a}");
    }
    let (x, y) = units_per_px(&a, 300.0, 200.0);
    assert!(x / y < 0.5, "linja er blitt en loddrett strek: {a}");
}

/// #59 b) (webappsjekk 9): punktene skrevet rett inn i `Linje(…)` er punkter raden viser, som
/// `Linje(A, B)`, så figuren rammer dem inn i stedet for å vise tomme akser fra −5 til 5.
#[test]
fn issue59_the_points_written_in_a_line_are_framed() {
    let mut host = Host::new(None);
    for text in ["a)", "Linje((0, 200), (40, 900))"] {
        put(&mut host.session, text);
    }
    let a = figure(&mut host, Some("a"));
    for (x, y) in [(0.0, 200.0), (40.0, 900.0)] {
        assert!(inside(&a["bounds"], x, y), "({x}, {y}) {a}");
    }
}

/// #59: en rett linje uten punkter fra radene som ikke går gjennom elevens utsnitt, gir ikke tomme
/// akser. Utsnittet flyttes til punktet på linja nærmest midten, i elevens målestokk.
#[test]
fn issue59_a_line_outside_the_students_view_is_moved_into_it() {
    let shown = json!({ "xmin": -5.0, "xmax": 5.0, "ymin": -5.0, "ymax": 5.0 });
    let a = framed_in(&["l: y = 35x/2 + 200"], shown);
    let b = &a["bounds"];
    let (xmin, xmax) = (b["xmin"].as_f64().unwrap(), b["xmax"].as_f64().unwrap());
    let crosses = [xmin, xmax].map(|x| 35.0 * x / 2.0 + 200.0);
    let (ymin, ymax) = (b["ymin"].as_f64().unwrap(), b["ymax"].as_f64().unwrap());
    let seen = crosses.iter().any(|y| (ymin..=ymax).contains(y))
        || (crosses[0] < ymin) != (crosses[1] < ymin);
    assert!(seen, "linja er ikke i figuren: {a}");
    assert!(width(b) < 20.0, "målestokken er ikke elevens: {a}");
}

/// Figuren for deloppgave a) med `rows` og elevens utsnitt `shown` i grafikken.
fn framed_in(rows: &[&str], shown: Value) -> Value {
    let mut host = Host::new(None);
    put(&mut host.session, "a)");
    for text in rows {
        put(&mut host.session, text);
    }
    let generation = host.session.view_state().generation;
    let update = json!({ "update": { "generation": generation, "graphics": shown } });
    rpc(&mut host, "set_view_state", update);
    figure(&mut host, Some("a"))
}

/// #59 (F1 i reviewen): faller nullpunkt, bunnpunkt og y-skjæring sammen, gir særpunktene ingen
/// ramme, og en ramme rundt origo gjør `0,0001x²` til en vannrett strek. Da får figuren elevens
/// utsnitt med midten i særpunktet, så formen står i elevens målestokk.
#[test]
fn issue59_a_parabola_with_one_special_point_keeps_the_students_scale() {
    let a = framed_in(
        &["f(x) := x^2"],
        json!({ "xmin": -3.0, "xmax": 3.0, "ymin": -1.0, "ymax": 9.0 }),
    );
    for (x, y) in [(-2.2, 4.8), (2.2, 4.8), (0.0, 0.0)] {
        assert!(inside(&a["bounds"], x, y), "({x}, {y}) {a}");
    }
    assert!(height(&a["bounds"]) > 9.0, "{a}");
    let a = framed_in(
        &["f(x) := 0.0001x^2"],
        json!({ "xmin": -100.0, "xmax": 100.0, "ymin": -0.5, "ymax": 1.5 }),
    );
    for (x, y) in [(-95.0, 0.9), (95.0, 0.9)] {
        assert!(inside(&a["bounds"], x, y), "({x}, {y}) {a}");
    }
    assert!(height(&a["bounds"]) < 10.0, "parabelen er blitt en vannrett strek: {a}");
    // Toppunktet langt fra origo: utsnittet flyttes dit, så grafen er med.
    let a = framed_in(
        &["f(x) := (x - 50)^2 + 7"],
        json!({ "xmin": -5.0, "xmax": 5.0, "ymin": -5.0, "ymax": 5.0 }),
    );
    for (x, y) in [(50.0, 7.0), (48.0, 11.0), (52.0, 11.0)] {
        assert!(inside(&a["bounds"], x, y), "({x}, {y}) {a}");
    }
}

/// #59 (kontrollen etter rettingen): radens punkt og bunnpunktet ligger rett over hverandre, så
/// særpunktene har ingen vannrett utstrekning. Midten flyttes ikke dit når punktet da faller
/// utenfor elevens utsnitt; punktet og bunnpunktet rammes inn som før (D341).
#[test]
fn issue59_the_found_point_stays_when_the_special_points_share_an_axis() {
    let shown = json!({ "xmin": -10.0, "xmax": 10.0, "ymin": -10.0, "ymax": 10.0 });
    let a = framed_in(&["f(x) := x^2", "A := (0, 100)"], shown);
    for (x, y) in [(0.0, 0.0), (0.0, 100.0)] {
        assert!(inside(&a["bounds"], x, y), "({x}, {y}) {a}");
    }
}

/// #59 (F2 i reviewen): en lineær funksjon er en rett linje, som `Linje(...)`. Uten punkter fra
/// radene brukes elevens utsnitt, også for en konstant funksjon; med ett punkt rammes punktet og
/// y-skjæringen inn, med ulik målestokk der linja ellers blir loddrett (B25).
#[test]
fn issue59_a_linear_function_is_a_straight_line() {
    let shown = json!({ "xmin": -1.0, "xmax": 1.0, "ymin": -1000.0, "ymax": 1000.0 });
    let a = framed_in(&["f(x) := 1000x"], shown);
    for (x, y) in [(-0.9, -900.0), (0.9, 900.0)] {
        assert!(inside(&a["bounds"], x, y), "({x}, {y}) {a}");
    }
    assert!(width(&a["bounds"]) < 10.0, "x-området er blåst opp: {a}");
    let shown = json!({ "xmin": -20.0, "xmax": 20.0, "ymin": -5.0, "ymax": 15.0 });
    let a = framed_in(&["f(x) := 3"], shown);
    for (x, y) in [(-19.0, -4.0), (19.0, 14.0)] {
        assert!(inside(&a["bounds"], x, y), "({x}, {y}) {a}");
    }
    let shown = json!({ "xmin": -10.0, "xmax": 10.0, "ymin": -10.0, "ymax": 10.0 });
    let a = framed_in(&["f(x) := 1000x", "P := (1, 1000)"], shown);
    for (x, y) in [(0.0, 0.0), (1.0, 1000.0)] {
        assert!(inside(&a["bounds"], x, y), "({x}, {y}) {a}");
    }
    let (x, y) = units_per_px(&a, 300.0, 200.0);
    assert!(x / y < 0.5, "linja er blitt en loddrett strek: {a}");
}

/// #59: grafen fra issuen. Med y-skjæringen fra radene er både den og nullpunktet med, med strukket
/// målestokk. Uten punkter fra radene er nullpunktet eneste særpunkt som kommer med (y-skjæringen
/// 300 ligger for langt unna), og utsnittet til eleven får midten der.
#[test]
fn issue59_the_cubic_from_the_issue_stays_readable() {
    let shown = json!({ "xmin": -10.0, "xmax": 10.0, "ymin": -10.0, "ymax": 10.0 });
    let a = framed_in(&["g(x) := 0.01x^3 + 300", "SkjæringYAkse(g)"], shown.clone());
    for (x, y) in [(0.0, 300.0), (-31.0, 0.0)] {
        assert!(inside(&a["bounds"], x, y), "({x}, {y}) {a}");
    }
    let (x, y) = units_per_px(&a, 300.0, 200.0);
    assert!(x / y < 0.5, "grafen er en strek: {a}");
    let a = framed_in(&["g(x) := 0.01x^3 + 300"], shown);
    for (x, y) in [(-31.07, 0.0), (-31.07, 9.0), (-31.07, -9.0)] {
        assert!(inside(&a["bounds"], x, y), "({x}, {y}) {a}");
    }
}

/// Tekstene i en figur: (x, y, skriftstørrelse, tekst) fra `<text x=… y=… font-size=…>`.
fn svg_texts(svg: &str) -> Vec<(f64, f64, f64, String)> {
    let attr = |tag: &str, name: &str| -> f64 {
        let at = tag.find(&format!(" {name}=\"")).unwrap() + name.len() + 3;
        tag[at..].split('"').next().unwrap().parse().unwrap()
    };
    svg.split("<text ")
        .skip(1)
        .map(|rest| {
            let (tag, after) = rest.split_once('>').unwrap();
            let (tag, text) = (format!(" {tag}"), after.split("</text>").next().unwrap());
            (attr(&tag, "x"), attr(&tag, "y"), attr(&tag, "font-size"), text.to_owned())
        })
        .collect()
}

/// #108: i figuren i besvarelsen (og PDF-en, samme figur) vises hvert aksetall helt og står ikke
/// oppå navnet på y-aksen, også når eleven har flyttet utsnittet så et tall står ved kanten. Et tall
/// ved kanten står ved streken sin og får marg (viewBoxen utvides); grafen klippes som før.
#[test]
fn issue108_every_axis_number_in_the_figure_is_whole_and_clear_of_the_axis_name() {
    let mut host = Host::new(None);
    for text in ["a)", "f(x) := x^2"] {
        put(&mut host.session, text);
    }
    let (w, h) = (340.0, 255.0);
    let check = |figure: &Value| {
        let svg = figure["svg"].as_str().unwrap();
        let view_box: Vec<f64> = svg
            .split("viewBox=\"")
            .nth(1)
            .unwrap()
            .split('"')
            .next()
            .unwrap()
            .split(' ')
            .map(|v| v.parse().unwrap())
            .collect();
        let [vx, vy, vw, vh] = view_box[..] else { panic!("{view_box:?}") };
        assert!(svg.contains(r#"width="340" height="255""#), "bildet beholder størrelsen: {svg}");
        if vx != 0.0 || vy != 0.0 {
            // Grafen og rutenettet klippes i utsnittet; bare tallene står i margen.
            assert!(
                svg.contains(r#"<svg width="340" height="255" viewBox="0 0 340 255">"#),
                "{svg}"
            );
        }
        let texts = svg_texts(svg);
        // Øvre anslag som i grid.rs: 8 px per tegn, sifrene opp til 10 px over grunnlinjen.
        let bounds = |(x, y, size, text): &(f64, f64, f64, String)| {
            let s = size / 12.0;
            [*x, x + 8.0 * s * text.chars().count() as f64, y - 10.0 * s, y + 3.0 * s]
        };
        let name = texts.iter().find(|t| t.3 == "y").map(bounds).expect("aksenavnet y");
        for t in texts.iter().filter(|t| t.3.parse::<f64>().is_ok() || t.3.starts_with('-')) {
            let [left, right, top, bottom] = bounds(t);
            let numeral = [left, right, top, bottom - 3.0 * t.2 / 12.0];
            assert!(
                left >= vx && right <= vx + vw && numeral[2] >= vy && bottom <= vy + vh,
                "{t:?} klippes: {figure}"
            );
            let apart = name[1] <= numeral[0]
                || numeral[1] <= name[0]
                || name[3] <= numeral[2]
                || numeral[3] <= name[2];
            assert!(apart, "{t:?} står oppå «y»: {figure}");
        }
        texts
    };
    let args = json!({ "letter": "a", "widthPx": w, "heightPx": h });
    let fitted = rpc(&mut host, "answer_figure", args.clone());
    check(&fitted);
    let mut shown = |ymin: f64, ymax: f64| {
        let bounds = json!({ "xmin": -7.0, "xmax": 7.0, "ymin": ymin, "ymax": ymax });
        let mut args = args.clone();
        args["bounds"] = bounds;
        let texts = check(&rpc(&mut host, "answer_figure", args));
        // Tallene på y-aksen står like til høyre for den (x = 170).
        texts.into_iter().filter(|t| t.0 > 170.0 && t.0 < 180.0).map(|t| t.3).collect::<Vec<_>>()
    };
    // Tallet 5 står 1 px og 9 px under kanten: det står, med marg.
    for ymax in [5.02, 5.35] {
        assert!(shown(-5.5, ymax).contains(&"5".to_owned()), "ymax {ymax}");
    }
    // Fra reviewen: med y fra −1.6 til 5.05 er 5 eneste tall på y-aksen, og det står.
    assert!(shown(-1.6, 5.05).contains(&"5".to_owned()));
    // 5 ville stått oppå «y», og −5 er igjen: 5 tas bort.
    let texts = shown(-5.5, 5.9);
    assert!(!texts.contains(&"5".to_owned()) && texts.contains(&"-5".to_owned()), "{texts:?}");
}

/// D383: `Nullpunkt(f)` viser ett punkt per linje, også når en rad i en annen deloppgave har et av
/// dem, og figuren rammer inn alle.
#[test]
fn the_figure_frames_every_point_line_also_one_from_another_subtask() {
    let mut s = setika_api::Session::new();
    let rows =
        ["f(x) := (x + 1)*(x - 1)*(x - 30)", "a)", "N = Nullpunkt(f, 3)", "b)", "Nullpunkt(f)"];
    for (i, row) in rows.iter().enumerate() {
        crate::common::put_at(&mut s, i + 1, row);
    }
    let lines: Vec<String> = s.cas_rows()[4].result.iter().map(|l| l.value.text.clone()).collect();
    assert_eq!(lines, ["A = (-1, 0)", "B = (1, 0)", "C = (30, 0)"]);
    let figure = s.answer_figure(Some("b"), None, false, 600.0, 400.0).unwrap();
    let b = figure.bounds;
    assert!(b.xmin < -1.0 && b.xmax > 30.0, "{b:?}");
}
