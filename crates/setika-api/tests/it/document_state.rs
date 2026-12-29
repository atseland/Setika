//! Dokumenttilstand, utklipp, angring av beskjeder og flyt (fiksbølge R3c).

use crate::common::eval;
use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

use crate::common::{input, inputs as row_inputs, row_of, rpc};
use serde_json::{Value, json};
use setika_api::{CasMode, Host, InputResult, ObjectDto, Session};

struct TempDir(PathBuf);

impl TempDir {
    fn new() -> Self {
        static COUNTER: AtomicU64 = AtomicU64::new(0);
        let n = COUNTER.fetch_add(1, Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!("setika-state-{}-{n}", std::process::id()));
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

fn set(host: &mut Host, cell: &str, text: &str) {
    host.session.sheet_set(cell, text).unwrap();
}

fn copy(host: &mut Host, range: &str, cut: bool) -> String {
    rpc(host, "sheet_clip", json!({ "range": range, "cut": cut })).as_str().unwrap().to_owned()
}

fn paste(host: &mut Host, destination: &str, text: &str) {
    let reply = rpc(host, "sheet_paste_clip", json!({ "destination": destination, "text": text }));
    assert_eq!(reply["error"], Value::Null, "{reply}");
}

fn inputs(host: &Host, range: &str) -> String {
    host.session.sheet_copy(range, true).unwrap()
}

// Utklippet.

#[test]
fn pasting_gives_what_was_copied_even_when_the_source_has_changed() {
    let mut host = Host::new(None);
    set(&mut host, "A1", "1");
    set(&mut host, "B1", "=A1*10");
    host.session.sheet_bold("A1", true).unwrap();
    let text = copy(&mut host, "A1:B1", false);
    assert_eq!(text, "1\t10");
    set(&mut host, "A1", "99");
    set(&mut host, "B1", "annet");
    host.session.sheet_bold("A1", false).unwrap();
    paste(&mut host, "A3", &text);
    assert_eq!(inputs(&host, "A3:B3"), "1\t=A3*10");
    assert!(host.session.sheet_cell("A3").unwrap().bold, "formatet følger utklippet");
}

#[test]
fn the_clipboard_does_not_read_from_the_next_document() {
    let mut host = Host::new(None);
    set(&mut host, "A1", "1");
    set(&mut host, "B1", "=A1*10");
    let text = copy(&mut host, "A1:B1", false);
    host.new_document().unwrap();
    set(&mut host, "A1", "hemmelig");
    set(&mut host, "B1", "hemmelig");
    paste(&mut host, "A3", &text);
    assert_eq!(inputs(&host, "A3:B3"), "1\t=A3*10");
}

#[test]
fn a_copy_tiles_over_a_larger_destination() {
    let mut host = Host::new(None);
    set(&mut host, "A1", "2");
    set(&mut host, "B1", "=A1");
    let text = copy(&mut host, "B1", false);
    set(&mut host, "A2", "3");
    paste(&mut host, "B2:B3", &text);
    assert_eq!(inputs(&host, "B2:B3"), "=A2\n=A3");
}

#[test]
fn a_cut_is_pasted_with_its_formulas_unchanged() {
    let mut host = Host::new(None);
    set(&mut host, "B1", "=A1*10");
    host.session.sheet_bold("B1", true).unwrap();
    let text = copy(&mut host, "B1", true);
    assert_eq!(text, "=A1*10");
    host.session.sheet_clear("B1").unwrap();
    paste(&mut host, "C5", &text);
    assert_eq!(inputs(&host, "C5"), "=A1*10");
    assert!(host.session.sheet_cell("C5").unwrap().bold);
}

fn cut(host: &mut Host, range: &str) -> String {
    let text = copy(host, range, true);
    host.session.sheet_clear(range).unwrap();
    text
}

/// A1 og A8: raden i CAS sier den adressen den regner med, etter klipp og lim, etter at rader og
/// kolonner er satt inn eller slettet, etter angre og i den lagrede fila.
#[test]
fn cas_rows_say_where_the_cells_are() {
    let mut host = Host::new(None);
    host.session.sheet_paste("A1", "4\t1\n6\t2\n5\t3").unwrap();
    let written = ["liste1 := {A1,A2, A3}", "P := (A1, B1)", "2*A1 + $1", "B9 := 3", "B9 + A2"];
    for text in written {
        eval(&mut host.session, text);
    }
    let point = |host: &Host| {
        let id = host.session.construction().find("P").expect("punktet");
        host.session
            .construction()
            .value(id)
            .and_then(setika_geo::GeoValue::as_point)
            .map(|p| (p.x, p.y))
    };

    let text = cut(&mut host, "A1:B3");
    paste(&mut host, "D5", &text);
    let moved = ["liste1 := {D5,D6, D7}", "P := (D5, E5)", "2*D5 + $1", "B9 := 3", "B9 + D6"];
    assert_eq!(row_inputs(&host.session), moved);
    assert_eq!(point(&host), Some((4.0, 1.0)));
    let mut loaded = Session::new();
    loaded.load_document(&host.session.to_document().unwrap()).unwrap();
    assert_eq!(row_inputs(&loaded), moved);

    // Innlimingen og radene er ett angresteg.
    assert!(host.session.undo());
    assert_eq!(row_inputs(&host.session), written);
    assert!(host.session.redo());
    assert_eq!(row_inputs(&host.session), moved);

    host.session.sheet_structure(false, false, 0, 1).unwrap();
    assert_eq!(row_inputs(&host.session)[1], "P := (E5, F5)");
    host.session.sheet_structure(true, true, 0, 2).unwrap();
    assert_eq!(row_inputs(&host.session)[..2], ["liste1 := {E3,E4, E5}", "P := (E3, F3)"]);
    // Navnet B9 er en rad, ikke cellen.
    assert_eq!(row_inputs(&host.session)[3..], ["B9 := 3", "B9 + E4"]);
    host.session.sheet_set("E3", "7").unwrap();
    assert_eq!(point(&host), Some((7.0, 1.0)));
}

/// Et utklipp fra et annet dokument er ikke en flytting: det som står i dette, beholder adressene.
#[test]
fn a_cut_from_another_document_moves_nothing_here() {
    let mut host = Host::new(None);
    set(&mut host, "A1", "1");
    set(&mut host, "B1", "=A1+A9");
    let text = cut(&mut host, "A1:B1");
    host.new_document().unwrap();
    set(&mut host, "C1", "=A1*2");
    paste(&mut host, "A3", &text);
    assert_eq!(inputs(&host, "A3:B3"), "1\t=A3+A9");
    assert_eq!(inputs(&host, "C1"), "=A1*2");
}

#[test]
fn text_from_elsewhere_is_pasted_as_text() {
    let mut host = Host::new(None);
    set(&mut host, "A1", "1");
    copy(&mut host, "A1", false);
    paste(&mut host, "C1:C2", "7\t8\r\n9\t10\r\n");
    assert_eq!(inputs(&host, "C1:D2"), "7\t8\n9\t10");
}

#[test]
fn moving_rows_forgets_the_copied_formulas() {
    let mut host = Host::new(None);
    set(&mut host, "A1", "1");
    set(&mut host, "B1", "=A1*10");
    let text = copy(&mut host, "B1", false);
    host.session.sheet_structure(true, false, 0, 1).unwrap();
    paste(&mut host, "D1", &text);
    assert_eq!(inputs(&host, "D1"), "10", "adressene i utklippet gjelder ikke lenger");
}

#[test]
fn starting_an_exam_empties_the_sheet_clipboard() {
    let dir = TempDir::new();
    let mut host = Host::with_exam(Some(dir.0.clone()), true);
    set(&mut host, "A1", "1");
    set(&mut host, "B1", "=A1+1");
    let text = copy(&mut host, "B1", false);
    host.start_exam(false, 0).unwrap();
    paste(&mut host, "A1", &text);
    assert_eq!(inputs(&host, "A1"), "2", "bare teksten, ikke formelen fra før eksamen");
}

#[test]
fn the_flow_commands_are_ordinary_work_during_an_exam() {
    let dir = TempDir::new();
    let mut host = Host::with_exam(Some(dir.0.clone()), true);
    host.start_exam(false, 0).unwrap();
    set(&mut host, "A1", "1");
    let text = copy(&mut host, "A1", false);
    paste(&mut host, "B1", &text);
    assert_eq!(rpc(&mut host, "stats_columns", json!({ "range": "A1:B1" })), json!([0, 1]));
    let a = input(&mut host, "A = (1, 1)");
    let step = json!({ "id": a, "delta": [1.0, 0.0, 0.0], "unitsPerPx": 0.01 });
    assert_eq!(rpc(&mut host, "nudge_point", step), json!(true));
    let row = row_of(&host.session, a);
    let report = rpc(&mut host, "cas_delete", json!({ "row": row }));
    let undo = json!({ "revision": report["revision"] });
    assert_eq!(rpc(&mut host, "undo_at", undo), json!(true));
    assert_eq!(host.session.object(a).unwrap().text, "A = (2, 1)");
}

// Dokumentets nummer og innhold.

#[test]
fn the_document_state_tells_documents_and_contents_apart() {
    let mut host = Host::new(None);
    let state = |host: &mut Host| rpc(host, "document_state", json!({}));
    let first = state(&mut host);
    input(&mut host, "a = 1");
    let edited = state(&mut host);
    assert_eq!(edited["generation"], first["generation"]);
    assert_ne!(edited["revision"], first["revision"]);
    assert!(host.session.undo());
    assert_eq!(state(&mut host)["generation"], first["generation"]);
    host.new_document().unwrap();
    assert_ne!(state(&mut host)["generation"], first["generation"]);
}

// Beskjeder med «Angre».

#[test]
fn undoing_a_reported_step_does_nothing_once_something_else_has_happened() {
    let mut host = Host::new(None);
    input(&mut host, "a = 1");
    let at = host.session.document_state().revision;
    input(&mut host, "b = 2");
    assert_eq!(rpc(&mut host, "undo_at", json!({ "revision": at })), json!(false));
    assert_eq!(host.session.objects().len(), 2);
    let at = host.session.document_state().revision;
    assert_eq!(rpc(&mut host, "undo_at", json!({ "revision": at })), json!(true));
    assert_eq!(host.session.objects().len(), 1);
}

#[test]
fn deleting_a_point_tells_what_else_disappeared() {
    let mut host = Host::new(None);
    let a = input(&mut host, "A = (0, 0)");
    input(&mut host, "B = (2, 0)");
    input(&mut host, "s = Linjestykke(A, B)");
    input(&mut host, "M = Midtpunkt(s)");
    let row = row_of(&host.session, a);
    let report = rpc(&mut host, "cas_delete", json!({ "row": row }));
    assert_eq!(report["name"], "A", "{report}");
    assert_eq!(report["dependents"], json!(["s", "M"]), "{report}");
    assert_eq!(report["revision"], json!(host.session.document_state().revision));
    assert_eq!(host.session.objects().len(), 1);
    assert_eq!(rpc(&mut host, "cas_delete", json!({ "row": 9 })), Value::Null);
}

// Funksjoner uten verdier.

#[test]
fn a_function_without_values_says_so() {
    let mut s = Session::new();
    let mut undefined = |text: &str| match eval(&mut s, text) {
        InputResult::Ok { object } => object.no_values,
        other => panic!("{text}: {other:?}"),
    };
    for text in ["k(x) = sqrt(-x^2 - 1)", "m(x) := sqrt(-x), 60 <= x <= 70"] {
        assert!(undefined(text), "{text}");
    }
    for text in [
        "f(x) = x^2",
        "g(x) = sqrt(x - 100)",
        "l(x) = ln(x)",
        "p(x) = 1/x",
        "q(x) = sqrt(1 - x^2)",
        "r(x) = ln(-x - 1000)",
        // Definisjonsmengder uten noen av de faste prøvene.
        "a_1(x) := x, 60 <= x <= 70",
        "a_2(x) := x, 60 < x < 60.5",
        "a_3(x) := sqrt(x - 60), x >= 60",
        "a_4(x) := x, -70 <= x <= -60",
    ] {
        assert!(!undefined(text), "{text}");
    }
}

#[test]
fn a_function_too_deep_to_calculate_says_so() {
    // Hvert ledd kaller det forrige, så kjeden blir dypere enn taket for dybde (64).
    let mut s = Session::new();
    let mut chain = vec![];
    for i in 1..=70 {
        let text = match i {
            1 => "a_1(x) = x + 1".to_string(),
            _ => format!("a_{i}(x) = a_{}(x) + 1", i - 1),
        };
        match eval(&mut s, &text) {
            InputResult::Ok { object } => chain.push(object),
            other => panic!("{text}: {other:?}"),
        }
    }
    let flags = |f: &ObjectDto| (f.no_values, f.too_heavy);
    assert_eq!(flags(&chain[9]), (false, false), "a_10 har verdier");
    assert_eq!(flags(&chain[69]), (false, true), "a_70 er for tung");
    assert!(chain.iter().all(|f| !(f.no_values && f.too_heavy)));
}

// CAS-definisjoner.

#[test]
fn a_cas_row_names_what_it_defines() {
    let mut s = Session::new();
    s.cas_eval(1, "p(x) := x^2", CasMode::Exact);
    s.cas_eval(2, "p(3) + 1", CasMode::Exact);
    s.cas_eval(3, "a := 4", CasMode::Exact);
    let rows = s.cas_rows();
    let defined: Vec<_> = rows.iter().map(|r| r.defines.as_deref()).collect();
    assert_eq!(defined, [Some("p"), None, Some("a")]);
}

// Statistikk.

#[test]
fn statistics_suggest_two_variables_for_two_columns_of_numbers() {
    let mut host = Host::new(None);
    host.session.sheet_paste("A1", "x\ty\tnavn\n1\t3\ta\n2\t5\tb").unwrap();
    let mut numeric = |range: &str| rpc(&mut host, "stats_columns", json!({ "range": range }));
    assert_eq!(numeric("A1:B3"), json!([0, 1]));
    assert_eq!(numeric("B1:C3"), json!([1]));
    assert_eq!(numeric("C1:C3"), json!([]));
}

// Flytting med piltaster.

#[test]
fn nudging_starts_from_where_the_point_is_now() {
    let mut host = Host::new(None);
    let a = input(&mut host, "A = (1, 1)");
    let step = json!({ "id": a, "delta": [0.1, 0.0, 0.0], "unitsPerPx": 0.01 });
    for _ in 0..3 {
        assert_eq!(rpc(&mut host, "nudge_point", step.clone()), json!(true));
    }
    assert_eq!(host.session.object(a).unwrap().text, "A = (1.3, 1)");
    rpc(&mut host, "set_surface", json!({ "surface": "space" }));
    let p = input(&mut host, "P = (0, 0, 1)");
    let up = json!({ "id": p, "delta": [0.0, 0.0, 0.5], "unitsPerPx": 0.01 });
    rpc(&mut host, "nudge_point", up.clone());
    rpc(&mut host, "nudge_point", up);
    assert_eq!(host.session.object(p).unwrap().text, "P = (0, 0, 2)");
}

// Eksamensfila.

#[cfg(unix)]
#[test]
fn an_exam_can_end_once_the_locked_exam_file_is_removed() {
    use std::os::unix::fs::PermissionsExt;

    let dir = TempDir::new();
    let file = dir.0.join("exam.json");
    fs::write(&file, "{ ikke json").unwrap();
    let writable = |on: bool| {
        let mode = if on { 0o755 } else { 0o555 };
        fs::set_permissions(&dir.0, fs::Permissions::from_mode(mode)).unwrap();
    };
    // I en skrivebeskyttet mappe lar fila seg ikke flytte.
    writable(false);
    let mut host = Host::with_exam(Some(dir.0.clone()), true);
    assert!(host.exam_active());
    let blocked = host.end_exam();
    writable(true);
    assert!(blocked.is_err(), "den uleselige fila skal ikke overskrives");
    assert_eq!(fs::read_to_string(&file).unwrap(), "{ ikke json");
    fs::remove_file(&file).unwrap();
    host.end_exam().expect("når fila er ryddet bort, kan eksamen avsluttes");
    assert!(!host.exam_active());
    assert!(!Host::with_exam(Some(dir.0.clone()), true).exam_active());
}

#[test]
fn a_substitution_goes_where_it_keeps_the_definitions() {
    let mut host = Host::new(None);
    let ask = |host: &mut Host, row: usize, text: &str| {
        rpc(
            host,
            "cas_substitution",
            json!({ "row": row, "text": text, "variable": "x", "value": "3" }),
        )
    };
    let at = |row: usize, source: &str| json!({ "row": row, "source": source });
    assert_eq!(ask(&mut host, 1, "  x^2 "), at(1, "Bytt(x^2; x = 3)"));
    // Den tomme raden virker på svaret over; øverst er det ikke noe å sette inn i.
    assert_eq!(ask(&mut host, 3, ""), at(3, "Bytt($2; x = 3)"));
    assert_eq!(ask(&mut host, 1, " "), Value::Null);
    // En definisjon beholdes, og innsettingen skrives nederst.
    for (row, text) in [(1, "p := x^2"), (2, "x + 1")] {
        host.session.cas_eval(row, text, CasMode::Exact);
    }
    assert_eq!(ask(&mut host, 1, "p := x^2"), at(3, "Bytt($1; x = 3)"));
}

#[test]
fn the_snapshot_leaves_out_lists_the_caller_already_has() {
    let mut host = Host::new(None);
    input(&mut host, "a = 2");
    let first = rpc(&mut host, "ui_snapshot", json!({}));
    assert_eq!(first["objects"]["kind"], "all");
    assert_eq!(first["objects"]["items"], json!(host.session.objects()));
    assert_eq!(first["document"], rpc(&mut host, "document_state", json!({})));
    assert_eq!(first["casRows"]["items"], rpc(&mut host, "cas_rows", json!({})));
    assert_eq!(first["tools"], rpc(&mut host, "customtool_list", json!({})));
    let stamps = |reply: &Value| {
        json!({ "objects": reply["objectsStamp"], "casRows": reply["casStamp"],
                "subtasks": reply["subtasksStamp"], "tools": reply["toolsStamp"] })
    };
    let known = stamps(&first);
    let again = rpc(&mut host, "ui_snapshot", json!({ "known": known }));
    let nothing = json!({ "kind": "changes", "changed": [], "removed": [], "order": null });
    assert_eq!(again["objects"], nothing);
    assert_eq!(again["casRows"], json!({ "kind": "changes", "len": 1, "changed": [] }));
    assert_eq!((&again["subtasks"], &again["tools"]), (&Value::Null, &Value::Null));
    assert_eq!(stamps(&again), known);
    // En CAS-rad som følger glideren, sendes igjen når svaret endrer seg.
    host.session.cas_eval(2, "a + 1", CasMode::Exact);
    let rows = rpc(&mut host, "ui_snapshot", json!({ "known": known }));
    assert_eq!(rows["casRows"]["changed"][0]["index"], 1);
    assert_eq!(rows["casRows"]["changed"][0]["row"]["output"]["text"], "3");
    assert_eq!(rows["tools"], Value::Null);
    let known = stamps(&rows);
    let a = host.session.objects()[0].id;
    rpc(&mut host, "set_slider", json!({ "id": a, "value": 5.0, "gesture": 1 }));
    let moved = rpc(&mut host, "ui_snapshot", json!({ "known": known }));
    assert_eq!(moved["casRows"]["changed"][1]["row"]["output"]["text"], "6");
    assert_eq!(moved["objects"]["changed"][0]["id"], a);
    // Et merke motoren ikke ga sist (et svar som gikk tapt), gir hele listene.
    let stale = rpc(&mut host, "ui_snapshot", json!({ "known": known }));
    assert_eq!(
        (&stale["objects"]["kind"], &stale["casRows"]["kind"]),
        (&json!("all"), &json!("all"))
    );
    // Etter angre sendes hele listene, også med riktig merke.
    let known = stamps(&stale);
    rpc(&mut host, "undo", json!({}));
    let undone = rpc(&mut host, "ui_snapshot", json!({ "known": known }));
    assert_eq!(undone["objects"]["kind"], "all");
}

/// Svaret i raden med teksten `input`, eller koden og cellen i feilen.
fn answer(s: &Session, input: &str) -> String {
    let rows = s.cas_rows();
    let row = rows.iter().find(|r| r.input == input).expect(input);
    match &row.error {
        Some(e) => match e.params.get("cell") {
            Some(cell) => format!("{} {cell}", e.code),
            None => e.code.to_string(),
        },
        None => row.result.iter().map(|l| l.value.text.as_str()).collect::<Vec<_>>().join(" | "),
    }
}

/// A9: en liste fra regnearket er tallene i cellene for radene som leser den. En celle uten et tall
/// gir en feil som nevner cellen, ikke et svar med cellenavnet som ukjent.
#[test]
fn a_list_from_the_sheet_is_the_numbers_in_the_cells() {
    let mut host = Host::new(None);
    host.session.sheet_paste("B2", "4\n6\n5\n5").unwrap();
    let made = rpc(&mut host, "sheet_make_list", json!({ "range": "B2:B5", "points": false }));
    assert!(made["error"].is_null(), "{made}");
    let s = &mut host.session;
    let asked = ["Snitt(liste1)", "Sum(liste1)", "Median(liste1)", "Sorter(liste1)", "liste1"];
    for text in asked {
        eval(s, text);
    }
    let answers = |s: &Session| asked.map(|text| answer(s, text));
    let full = ["5", "20", "5", "{4, 5, 5, 6}", "{4, 6, 5, 5}"];
    assert_eq!(answers(s), full);
    for text in ["", "fravær", "=1/0"] {
        s.sheet_set("B3", text).unwrap();
        let missing = "cas.cellNotNumber B3";
        assert_eq!(answers(s), [missing; 5], "{text}");
        // Raden som lager listen, står og sier fortsatt hvor cellene er.
        assert_eq!(answer(s, "liste1 := {B2, B3, B4, B5}"), "liste1 := {B2, B3, B4, B5}");
        let mut loaded = Session::new();
        loaded.load_document(&s.to_document().unwrap()).unwrap();
        assert_eq!(answers(&loaded), [missing; 5], "{text}");
        assert!(s.undo());
        assert_eq!(answers(s), full, "{text}");
    }
    s.sheet_set("B3", "16").unwrap();
    assert_eq!(answer(s, "Sum(liste1)"), "30");
}

/// A9: funksjonen og punktet tegnes med tallet i cellen, så radene under regner med det samme tallet.
#[test]
fn rows_below_a_figure_read_the_same_cells_as_the_figure() {
    let mut host = Host::new(None);
    let s = &mut host.session;
    s.sheet_paste("B2", "4\n6").unwrap();
    for text in ["f(x) := B3*x", "f(2)", "P := (B2, B3)", "x(P) + y(P)"] {
        eval(s, text);
    }
    assert_eq!(answer(s, "f(2)"), "12");
    assert_eq!(answer(s, "x(P) + y(P)"), "10");
    s.sheet_set("B3", "").unwrap();
    assert_eq!(answer(s, "f(2)"), "cas.cellNotNumber B3");
    assert_eq!(answer(s, "f(x) := B3*x"), "f(x) = B3*x");
}
