//! Python som deloppgave (docs/besvarelse.md, B22 A5): hver deloppgave har sin kode og utskriften
//! fra siste kjøring. Det som sjekkes mest, er at utskriften i besvarelsen alltid hører til koden
//! som vises: kjør, endre, lagre, åpne på nytt og lever.

use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

use crate::common::{put, refused, rpc};
use serde_json::{Value, json};
use setika_api::{DeliveryPython, Host, OUTPUT_EDGE, OUTPUT_SHOWN_WHOLE};
use setika_doc::FormatVersion;

struct TempDir(PathBuf);

impl TempDir {
    fn new() -> Self {
        static COUNTER: AtomicU64 = AtomicU64::new(0);
        let n = COUNTER.fetch_add(1, Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!("setika-pysub-{}-{n}", std::process::id()));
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

fn set_code(host: &mut Host, letter: Option<&str>, text: &str) -> Value {
    rpc(host, "python_set_code", json!({ "letter": letter, "text": text }))
}

/// Tilstanden etter kjøringen; bokstaven den ble lagret under, er testet for seg (E60).
fn set_run(host: &mut Host, letter: Option<&str>, code: &str, output: &str) -> Value {
    let mut saved =
        rpc(host, "python_set_run", json!({ "letter": letter, "code": code, "output": output }));
    if let Some(reply) = saved.as_object_mut() {
        reply.remove("letter");
    }
    saved
}

/// Programmene som leveres i oppgave 1, med Python lagt ved.
fn delivered(host: &mut Host) -> Vec<DeliveryPython> {
    rpc(host, "answer_attachments", json!({ "python": true }));
    host.delivery_view().unwrap().tasks[0].python.clone().expect("Python er lagt ved")
}

fn program<'a>(all: &'a [DeliveryPython], letter: Option<&str>) -> &'a DeliveryPython {
    all.iter().find(|p| p.letter.as_deref() == letter).expect("programmet er med")
}

fn reopen(host: &mut Host, dir: &TempDir, name: &str) -> Host {
    let path = dir.0.join(name);
    host.save_to(path.clone()).unwrap();
    let mut other = Host::new(None);
    other.open(path).unwrap();
    other
}

#[test]
fn the_output_follows_the_code_it_came_from_through_edit_save_open_and_rerun() {
    let dir = TempDir::new();
    let mut host = Host::new(None);
    set_code(&mut host, Some("b"), "print(1 + 1)");
    // Før første kjøring er det ingen utskrift.
    let before = delivered(&mut host);
    assert_eq!(program(&before, Some("b")).output, None);
    // Kjør: utskriften hører til koden.
    let state = set_run(&mut host, Some("b"), "print(1 + 1)", "2\n");
    assert_eq!(state, json!({ "ran": true, "outdated": false }));
    let v = delivered(&mut host);
    let b = program(&v, Some("b"));
    assert_eq!((b.code.as_str(), b.outdated), ("print(1 + 1)", false));
    assert_eq!(b.output.as_ref().unwrap().head, ["2"]);
    // Endre koden: utskriften beholdes, men merkes utdatert.
    let state = set_code(&mut host, Some("b"), "print(1 + 2)");
    assert_eq!(state, json!({ "ran": true, "outdated": true }));
    let v = delivered(&mut host);
    let b = program(&v, Some("b"));
    assert_eq!((b.code.as_str(), b.outdated), ("print(1 + 2)", true));
    assert_eq!(b.output.as_ref().unwrap().head, ["2"]);
    let shown = host.session.answer_view().python;
    // Besvarelsespanelet får samme modell som PDF-en.
    assert_eq!(shown, v);
    // Lagre og åpne på nytt: det samme, fortsatt utdatert.
    let mut other = reopen(&mut host, &dir, "a.setika");
    let v = delivered(&mut other);
    let b = program(&v, Some("b"));
    assert_eq!((b.code.as_str(), b.outdated), ("print(1 + 2)", true));
    assert_eq!(b.output.as_ref().unwrap().head, ["2"]);
    // Kjør den nye koden: utskriften er fersk, også etter lagring og åpning.
    set_run(&mut other, Some("b"), "print(1 + 2)", "3\n");
    let v = delivered(&mut other);
    assert!(!program(&v, Some("b")).outdated);
    let mut third = reopen(&mut other, &dir, "b.setika");
    let v = delivered(&mut third);
    let b = program(&v, Some("b"));
    assert_eq!((b.code.as_str(), b.outdated), ("print(1 + 2)", false));
    assert_eq!(b.output.as_ref().unwrap().head, ["3"]);
    assert!(third.session.answer_view().python.iter().all(|p| !p.outdated));
}

#[test]
fn a_run_that_finishes_late_does_not_overwrite_newer_code_and_is_outdated() {
    let mut host = Host::new(None);
    set_code(&mut host, Some("a"), "print('ny')");
    // Kjøringen startet med en eldre kode og ble ferdig etter at eleven skrev videre.
    let state = set_run(&mut host, Some("a"), "print('gammel')", "gammel\n");
    assert_eq!(state, json!({ "ran": true, "outdated": true }));
    assert_eq!(rpc(&mut host, "python_code", json!({ "letter": "a" }))["text"], "print('ny')");
    // Skrives koden tilbake til den som kjørte, er utskriften igjen den riktige.
    let state = set_code(&mut host, Some("a"), "print('gammel')");
    assert_eq!(state, json!({ "ran": true, "outdated": false }));
}

#[test]
fn a_failed_run_stores_the_error_message_as_the_output() {
    let mut host = Host::new(None);
    let code = "x = 1 / 0";
    set_code(&mut host, None, code);
    let message = "ZeroDivisionError: division by zero\n";
    set_run(&mut host, None, code, message);
    let v = delivered(&mut host);
    let main = program(&v, None);
    assert_eq!(main.output.as_ref().unwrap().head, ["ZeroDivisionError: division by zero"]);
    assert!(!main.outdated);
}

#[test]
fn each_subtask_has_its_own_code_and_output() {
    let mut host = Host::new(None);
    set_code(&mut host, None, "print('hele')");
    set_code(&mut host, Some("a"), "print('a')");
    set_code(&mut host, Some("b"), "print('b')");
    set_run(&mut host, Some("a"), "print('a')", "a\n");
    let v = delivered(&mut host);
    assert_eq!(
        v.iter().map(|p| p.letter.as_deref()).collect::<Vec<_>>(),
        [None, Some("a"), Some("b")]
    );
    assert!(program(&v, None).output.is_none());
    assert_eq!(program(&v, Some("a")).output.as_ref().unwrap().head, ["a"]);
    assert!(program(&v, Some("b")).output.is_none());
    // Å endre b rører ikke a.
    set_code(&mut host, Some("b"), "print('b2')");
    let v = delivered(&mut host);
    assert!(!program(&v, Some("a")).outdated);
    assert_eq!(rpc(&mut host, "python_code", json!({ "letter": "b" }))["text"], "print('b2')");
    assert_eq!(rpc(&mut host, "python_code", json!({}))["text"], "print('hele')");
    // En bokstav som ikke er en deloppgave, avvises.
    assert_eq!(
        refused(&mut host, "python_set_code", json!({ "letter": "B", "text": "x" })),
        "answer.badLetter"
    );
    assert_eq!(refused(&mut host, "python_code", json!({ "letter": "../a" })), "answer.badLetter");
}

#[test]
fn the_output_is_clipped_for_display_but_stored_whole() {
    let lines = |n: usize| (1..=n).map(|i| format!("linje {i}\n")).collect::<String>();
    let mut host = Host::new(None);
    set_code(&mut host, Some("a"), "for i in range(200): print(i)");
    // 20 linjer vises hele, også med linjeskiftet print gir etter den siste.
    set_run(&mut host, Some("a"), "for i in range(200): print(i)", &lines(OUTPUT_SHOWN_WHOLE));
    let v = delivered(&mut host);
    let clip = program(&v, Some("a")).output.clone().unwrap();
    assert_eq!((clip.head.len(), clip.omitted, clip.tail.len()), (20, 0, 0));
    assert_eq!(clip.head.last().unwrap(), "linje 20");
    // 21 linjer: de 5 første, én og tjue minus ti utelatt, de 5 siste.
    set_run(&mut host, Some("a"), "for i in range(200): print(i)", &lines(21));
    let v = delivered(&mut host);
    let clip = program(&v, Some("a")).output.clone().unwrap();
    assert_eq!(clip.head, (1..=OUTPUT_EDGE).map(|i| format!("linje {i}")).collect::<Vec<_>>());
    assert_eq!(clip.omitted, 11);
    assert_eq!(clip.tail, (17..=21).map(|i| format!("linje {i}")).collect::<Vec<_>>());
    // 200 linjer.
    set_run(&mut host, Some("a"), "for i in range(200): print(i)", &lines(200));
    let v = delivered(&mut host);
    let clip = program(&v, Some("a")).output.clone().unwrap();
    assert_eq!((clip.head.len(), clip.omitted, clip.tail.len()), (5, 190, 5));
    assert_eq!(clip.tail.last().unwrap(), "linje 200");
    // Den lagrede utskriften er hel.
    let doc = host.to_document().unwrap();
    assert_eq!(doc.tasks[0].python["a"].run.as_ref().unwrap().output, lines(200));
    // Uten linjeskift til slutt er det samme antall linjer; en tom linje teller; ingenting er ingen linjer.
    set_run(&mut host, Some("a"), "for i in range(200): print(i)", lines(20).trim_end());
    let v = delivered(&mut host);
    assert_eq!(program(&v, Some("a")).output.as_ref().unwrap().omitted, 0);
    set_run(&mut host, Some("a"), "for i in range(200): print(i)", &format!("{}\n", lines(20)));
    let v = delivered(&mut host);
    assert_eq!(program(&v, Some("a")).output.as_ref().unwrap().omitted, 11);
    set_run(&mut host, Some("a"), "for i in range(200): print(i)", "");
    let v = delivered(&mut host);
    let clip = program(&v, Some("a")).output.clone().unwrap();
    assert_eq!((clip.head.len(), clip.omitted, clip.tail.len()), (0, 0, 0));
}

#[test]
fn an_output_over_the_limit_is_refused_and_the_old_one_stays() {
    let mut host = Host::new(None);
    set_code(&mut host, None, "print(1)");
    set_run(&mut host, None, "print(1)", "1\n");
    let big = "x".repeat((1 << 20) + 1);
    let args = json!({ "code": "print(1)", "output": big });
    assert_eq!(refused(&mut host, "python_set_run", args), "python.outputTooLarge");
    // Den lagrede kjøringen blir stående, men er ikke lenger fersk: den står aldri som om den hørte
    // til koden når siste kjøring ikke ble lagret.
    let v = delivered(&mut host);
    assert_eq!(program(&v, None).output.as_ref().unwrap().head, ["1"]);
    assert!(program(&v, None).outdated);
    assert_eq!(rpc(&mut host, "python_code", json!({}))["outdated"], true);
}

#[test]
fn clearing_the_code_removes_the_program_and_its_output_and_the_answer_stays() {
    let mut host = Host::new(None);
    set_code(&mut host, Some("b"), "print(1)");
    set_run(&mut host, Some("b"), "print(1)", "1\n");
    rpc(&mut host, "answer_set", json!({ "letter": "b", "text": "Svaret er 1." }));
    // Python alene gjør b til en deloppgave, med neste bokstav etter den.
    let subtasks = host.session.subtasks();
    assert_eq!(
        subtasks.groups.iter().filter_map(|g| g.letter.as_deref()).collect::<Vec<_>>(),
        ["b"]
    );
    assert_eq!(subtasks.next.as_deref(), Some("c"));
    // Bokstavlista i CAS teller bare merkene i CAS-loggene (C1), ikke Python-programmet.
    assert!(subtasks.cas.is_empty(), "{:?}", subtasks.cas);
    assert_eq!(host.session.answer_view().sections[0].answer, "Svaret er 1.");
    // Sletter eleven koden, er programmet og utskriften borte, men svaret blir stående (P4).
    let state = set_code(&mut host, Some("b"), "");
    assert_eq!(state, json!({ "ran": false, "outdated": false }));
    assert!(host.to_document().unwrap().tasks[0].python.is_empty());
    let view = host.session.answer_view();
    // Uten merker står bare delen uten bokstav, med sitt eget, tomme svar (D341).
    let letters: Vec<_> = view.sections.iter().map(|s| s.letter.as_deref()).collect();
    assert_eq!(letters, [None]);
    assert_eq!(view.orphans.len(), 1);
    assert_eq!(view.orphans[0].text, "Svaret er 1.");
    // En utskrift som kommer sent etter at koden ble tømt, har ingenting å høre til.
    let state = set_run(&mut host, Some("b"), "print(1)", "1\n");
    assert_eq!(state, json!({ "ran": false, "outdated": false }));
    assert!(host.to_document().unwrap().tasks[0].python.is_empty());
}

#[test]
fn deleting_the_marker_row_keeps_the_subtask_while_it_has_python() {
    let mut host = Host::new(None);
    for text in ["a)", "1 + 1", "b)", "2 + 2"] {
        put(&mut host.session, text);
    }
    set_code(&mut host, Some("b"), "print(4)");
    set_run(&mut host, Some("b"), "print(4)", "4\n");
    rpc(&mut host, "answer_set", json!({ "letter": "b", "text": "Fire." }));
    rpc(&mut host, "cas_delete", json!({ "row": 3 }));
    rpc(&mut host, "cas_delete", json!({ "row": 3 }));
    let view = host.session.answer_view();
    let b = view.sections.iter().find(|s| s.letter.as_deref() == Some("b")).expect("b står");
    assert_eq!((b.answer.as_str(), b.rows.len()), ("Fire.", 0));
    assert!(view.orphans.is_empty());
    let v = delivered(&mut host);
    assert_eq!(program(&v, Some("b")).output.as_ref().unwrap().head, ["4"]);
}

#[test]
fn renaming_a_subtask_moves_its_program_and_undo_moves_it_back() {
    let mut host = Host::new(None);
    put(&mut host.session, "c)");
    set_code(&mut host, Some("c"), "print('c')");
    set_run(&mut host, Some("c"), "print('c')", "c\n");
    let rename = |h: &mut Host, from: &str, to: &str| {
        rpc(h, "sheet_style", json!({ "range": from, "property": "rename", "value": to }))
    };
    assert!(rename(&mut host, "c", "b")["error"].is_null());
    assert_eq!(rpc(&mut host, "python_code", json!({ "letter": "c" }))["text"], "");
    assert_eq!(rpc(&mut host, "python_code", json!({ "letter": "b" }))["text"], "print('c')");
    let v = delivered(&mut host);
    assert_eq!(program(&v, Some("b")).output.as_ref().unwrap().head, ["c"]);
    assert!(host.session.undo());
    assert_eq!(rpc(&mut host, "python_code", json!({ "letter": "c" }))["text"], "print('c')");
    assert_eq!(rpc(&mut host, "python_code", json!({ "letter": "b" }))["text"], "");
    assert!(host.session.redo());
    // Begge har kode: byttet nektes, og ingenting flyttes.
    put(&mut host.session, "a)");
    set_code(&mut host, Some("a"), "print('a')");
    assert_eq!(rename(&mut host, "a", "b")["error"]["code"], "python.mergeConflict");
    assert_eq!(rpc(&mut host, "python_code", json!({ "letter": "a" }))["text"], "print('a')");
    assert_eq!(rpc(&mut host, "python_code", json!({ "letter": "b" }))["text"], "print('c')");
}

/// E60: eleven gir deloppgaven nytt navn mens programmet venter på `input()`. Utskriften lagres
/// der programmet står nå, ikke under navnet kjøringen startet på.
#[test]
fn a_run_finished_after_a_rename_is_stored_under_the_new_name() {
    let mut host = Host::new(None);
    put(&mut host.session, "c)");
    set_code(&mut host, Some("c"), "print(input())");
    let id = rpc(&mut host, "python_code", json!({ "letter": "c" }))["id"].clone();
    assert!(id.is_u64(), "programmet har en id i økten: {id}");
    let rename =
        rpc(&mut host, "sheet_style", json!({ "range": "c", "property": "rename", "value": "b" }));
    assert!(rename["error"].is_null());
    let saved = rpc(
        &mut host,
        "python_set_run",
        json!({ "letter": "c", "program": id, "code": "print(input())", "output": "hei\n" }),
    );
    assert_eq!(saved["letter"], "b");
    assert_eq!(saved["ran"], true);
    let v = delivered(&mut host);
    assert_eq!(program(&v, Some("b")).output.as_ref().unwrap().head, ["hei"]);
    // Et program som er borte, gir en feil i stedet for en stille kassering.
    set_code(&mut host, Some("b"), "");
    let args = json!({ "letter": "b", "program": id, "code": "print(input())", "output": "x\n" });
    assert_eq!(refused(&mut host, "python_set_run", args), "python.programGone");
}

#[test]
fn only_the_attached_programs_are_delivered() {
    let mut host = Host::new(None);
    set_code(&mut host, None, "print(1)");
    assert!(host.delivery_view().unwrap().tasks[0].python.is_none());
    rpc(&mut host, "answer_attachments", json!({ "python": true }));
    assert_eq!(host.delivery_view().unwrap().tasks[0].python.as_ref().unwrap().len(), 1);
    // Valget og programmene hører til oppgaven.
    rpc(&mut host, "task_add", json!({}));
    let second = host.delivery_view().unwrap();
    assert!(second.tasks[1].python.is_none());
    assert_eq!(second.tasks[0].python.as_ref().unwrap().len(), 1);
}

#[test]
fn a_file_with_a_program_under_a_key_that_is_not_a_subtask_is_refused() {
    let mut host = Host::new(None);
    set_code(&mut host, Some("a"), "print(1)");
    let mut doc = host.to_document().unwrap();
    let program = doc.tasks[0].python.remove("a").unwrap();
    doc.tasks[0].python.insert("../x".into(), program);
    assert!(setika_doc::to_bytes(&doc).is_err());
}

#[test]
fn unknown_fields_in_a_stored_run_survive_a_new_run_and_save() {
    use std::io::{Read, Write};
    use zip::write::SimpleFileOptions;
    let dir = TempDir::new();
    let document = json!({
        "format": FormatVersion::CURRENT,
        "tasks": [{ "python": { "a": {
            "run": { "output": "1\n", "code": "x", "senere": { "x": 1 } },
        } } }],
    });
    let mut zip = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    zip.start_file("document.json", SimpleFileOptions::default()).unwrap();
    zip.write_all(document.to_string().as_bytes()).unwrap();
    zip.start_file("python/1/a/main.py", SimpleFileOptions::default()).unwrap();
    zip.write_all(b"print(2)").unwrap();
    let path = dir.0.join("ny.setika");
    fs::write(&path, zip.finish().unwrap().into_inner()).unwrap();
    let mut host = Host::new(None);
    host.open(path).unwrap();
    set_run(&mut host, Some("a"), "print(2)", "2\n");
    let saved = dir.0.join("lagret.setika");
    host.save_to(saved.clone()).unwrap();
    let mut archive = zip::ZipArchive::new(fs::File::open(saved).unwrap()).unwrap();
    let mut json = String::new();
    archive.by_name("document.json").unwrap().read_to_string(&mut json).unwrap();
    let value: Value = serde_json::from_str(&json).unwrap();
    let run = &value["tasks"][0]["python"]["a"]["run"];
    assert_eq!(run["output"], "2\n");
    assert_eq!(run["senere"], json!({ "x": 1 }));
}

fn moved(host: &mut Host, from: Option<&str>, to: Option<&str>, confirmed: bool) -> Value {
    rpc(host, "python_move", json!({ "from": from, "to": to, "confirmed": confirmed }))
}

fn code(host: &mut Host, letter: Option<&str>) -> Value {
    rpc(host, "python_code", json!({ "letter": letter }))["text"].clone()
}

/// D343, T28: «Gjør til deloppgave» flytter koden uten deloppgave, med utskriften og id-en, og bare
/// Python: CAS-merker og svar står.
#[test]
fn making_the_program_a_subtask_moves_its_code_and_run() {
    let mut host = Host::new(None);
    put(&mut host.session, "1 + 1");
    set_code(&mut host, None, "print(1)");
    set_run(&mut host, None, "print(1)", "1\n");
    let id = rpc(&mut host, "python_code", json!({}))["id"].clone();
    assert_eq!(moved(&mut host, None, Some("d"), false), json!({ "moved": true, "others": [] }));
    assert_eq!(code(&mut host, None), "");
    assert_eq!(code(&mut host, Some("d")), "print(1)");
    assert_eq!(rpc(&mut host, "python_code", json!({ "letter": "d" }))["id"], id);
    let v = delivered(&mut host);
    assert_eq!(program(&v, Some("d")).output.as_ref().unwrap().head, ["1"]);
    // d) finnes ikke i CAS, og CAS-loggen er urørt; Python teller som i bruk bare i Python (C1).
    let subtasks = host.session.subtasks();
    assert_eq!(subtasks.python, ["d"]);
    assert!(subtasks.cas.is_empty());
    // Ny bokstav på den eneste fanen, og «Ingen deloppgave» igjen.
    moved(&mut host, Some("d"), Some("b"), false);
    assert_eq!(host.session.subtasks().python, ["b"]);
    moved(&mut host, Some("b"), None, false);
    assert_eq!(code(&mut host, None), "print(1)");
    assert!(host.session.subtasks().python.is_empty());
}

/// T28: har eleven alt Python-kode under andre bokstaver, flyttes ingenting før advarselen er
/// besvart.
#[test]
fn moving_the_unlettered_code_beside_other_programs_asks_first() {
    let mut host = Host::new(None);
    set_code(&mut host, Some("b"), "print('b')");
    set_code(&mut host, Some("c"), "print('c')");
    set_code(&mut host, None, "print('løs')");
    assert_eq!(
        moved(&mut host, None, Some("a"), false),
        json!({ "moved": false, "others": ["b", "c"] })
    );
    assert_eq!(code(&mut host, None), "print('løs')");
    assert_eq!(code(&mut host, Some("a")), "");
    assert_eq!(moved(&mut host, None, Some("a"), true)["moved"], true);
    assert_eq!(code(&mut host, Some("a")), "print('løs')");
    assert_eq!(host.session.subtasks().python, ["a", "b", "c"]);
}

#[test]
fn a_move_to_a_letter_in_use_or_to_no_subtask_beside_others_is_refused() {
    let mut host = Host::new(None);
    set_code(&mut host, Some("b"), "print('b')");
    set_code(&mut host, Some("c"), "print('c')");
    let refusal = |h: &mut Host, from: Option<&str>, to: Option<&str>| {
        refused(h, "python_move", json!({ "from": from, "to": to }))
    };
    assert_eq!(refusal(&mut host, Some("b"), Some("c")), "python.letterInUse");
    assert_eq!(refusal(&mut host, Some("b"), None), "python.notOnlyProgram");
    assert_eq!(code(&mut host, Some("b")), "print('b')");
    // En ny fane som ikke er skrevet i, har ingenting å flytte.
    assert_eq!(moved(&mut host, Some("e"), Some("f"), false)["moved"], true);
    assert_eq!(host.session.subtasks().python, ["b", "c"]);
}

/// D347/D343: å lage a) i CAS flytter ikke Python-koden uten deloppgave.
#[test]
fn a_marker_in_cas_does_not_move_the_python_code() {
    let mut host = Host::new(None);
    set_code(&mut host, None, "print(1)");
    rpc(&mut host, "cas_add_subtask", json!({ "letter": "a" }));
    assert_eq!(host.session.subtasks().cas, ["a"]);
    assert_eq!(code(&mut host, None), "print(1)");
    assert_eq!(code(&mut host, Some("a")), "");
    assert!(host.session.subtasks().python.is_empty());
}

/// «Slett programmet» med «Angre»: programmet kommer tilbake med utskriften, men aldri over et
/// program som er skrevet siden.
#[test]
fn a_deleted_program_comes_back_with_undo_but_never_over_a_newer_one() {
    let mut host = Host::new(None);
    set_code(&mut host, Some("b"), "print('b')");
    set_run(&mut host, Some("b"), "print('b')", "b\n");
    set_code(&mut host, Some("d"), "print('d')");
    assert_eq!(
        rpc(&mut host, "python_delete", json!({ "letter": "b" })),
        json!({ "deleted": true })
    );
    assert_eq!(code(&mut host, Some("b")), "");
    assert_eq!(host.session.subtasks().python, ["d"]);
    assert_eq!(rpc(&mut host, "python_restore", json!({})), json!({ "letter": "b" }));
    assert_eq!(code(&mut host, Some("b")), "print('b')");
    assert_eq!(program(&delivered(&mut host), Some("b")).output.as_ref().unwrap().head, ["b"]);
    // Bare én gang.
    assert_eq!(refused(&mut host, "python_restore", json!({})), "python.nothingToRestore");
    // Har bokstaven fått nytt program, står det nye.
    rpc(&mut host, "python_delete", json!({ "letter": "b" }));
    set_code(&mut host, Some("b"), "print('ny')");
    assert_eq!(refused(&mut host, "python_restore", json!({})), "python.letterInUse");
    assert_eq!(code(&mut host, Some("b")), "print('ny')");
    // Slettet eleven det eneste programmet og skrev nytt uten deloppgave, gis det ikke tilbake ved
    // siden av (programmet uten deloppgave står bare alene).
    let mut host = Host::new(None);
    set_code(&mut host, Some("b"), "print('b')");
    rpc(&mut host, "python_delete", json!({ "letter": "b" }));
    set_code(&mut host, None, "print('løs')");
    assert_eq!(refused(&mut host, "python_restore", json!({})), "python.restoreBlocked");
    assert_eq!(host.session.subtasks().python, Vec::<String>::new());
    // Et program som ikke finnes, er ingenting å angre.
    assert_eq!(
        rpc(&mut host, "python_delete", json!({ "letter": "h" })),
        json!({ "deleted": false })
    );
    // Et nytt dokument får ikke programmet tilbake.
    let mut host = Host::new(None);
    set_code(&mut host, Some("b"), "print('b')");
    rpc(&mut host, "python_delete", json!({ "letter": "b" }));
    rpc(&mut host, "new_document", json!({}));
    assert_eq!(refused(&mut host, "python_restore", json!({})), "python.nothingToRestore");
}

/// T28-blandingen (kode uten deloppgave ved siden av b) fra før): Angre gir tilbake det som ble
/// slettet, i begge retninger, men aldri ved siden av et program som er laget etter slettingen.
#[test]
fn undo_brings_back_a_mixed_state_that_existed_when_the_program_was_deleted() {
    for gone in [None, Some("b")] {
        let mut host = Host::new(None);
        set_code(&mut host, Some("b"), "print('b')");
        set_code(&mut host, None, "print('løs')");
        let text = code(&mut host, gone);
        rpc(&mut host, "python_delete", json!({ "letter": gone }));
        assert_eq!(code(&mut host, gone), "");
        assert_eq!(rpc(&mut host, "python_restore", json!({})), json!({ "letter": gone }));
        assert_eq!(code(&mut host, gone), text);
        assert_eq!(code(&mut host, Some("b")), "print('b')");
        assert_eq!(code(&mut host, None), "print('løs')");
    }
    // Det som sto ved siden av, er slettet og skrevet på nytt etterpå: ingen ny blanding.
    let mut host = Host::new(None);
    set_code(&mut host, Some("b"), "print('b')");
    set_code(&mut host, None, "print('løs')");
    rpc(&mut host, "python_delete", json!({ "letter": null }));
    set_code(&mut host, Some("b"), "");
    set_code(&mut host, Some("b"), "print('ny b')");
    assert_eq!(refused(&mut host, "python_restore", json!({})), "python.restoreBlocked");
    assert_eq!(code(&mut host, Some("b")), "print('ny b')");
}

/// E125: et program som sto med bokstav ved slettingen, men er flyttet til «Ingen deloppgave»
/// etterpå, gir ingen blanding ved Angre (den fantes ikke da programmet ble slettet).
#[test]
fn undo_does_not_mix_with_a_program_that_lost_its_letter_after_the_delete() {
    let mut host = Host::new(None);
    set_code(&mut host, Some("b"), "print('b')");
    set_code(&mut host, Some("d"), "print('d')");
    rpc(&mut host, "python_delete", json!({ "letter": "b" }));
    moved(&mut host, Some("d"), None, true);
    assert_eq!(code(&mut host, None), "print('d')");
    assert_eq!(refused(&mut host, "python_restore", json!({})), "python.restoreBlocked");
    assert_eq!(code(&mut host, Some("b")), "");
    assert_eq!(code(&mut host, None), "print('d')");
}

/// #86: et program med bokstav kommer alltid med i besvarelsen og PDF-en, og deloppgaven mangler
/// ikke svar. Avkrysningen «Python-kode» gjelder bare programmet uten bokstav (D204).
#[test]
fn a_program_with_a_letter_is_delivered_without_the_checkbox_and_counts_as_an_answer() {
    let mut host = Host::new(None);
    put(&mut host.session, "a)");
    set_code(&mut host, Some("a"), "print(7*6)");
    set_run(&mut host, Some("a"), "print(7*6)", "42\n");
    set_code(&mut host, None, "print(0)");
    let letters = |h: &mut Host| -> Vec<Option<String>> {
        let v = h.delivery_view().unwrap();
        v.tasks[0].python.iter().flatten().map(|p| p.letter.clone()).collect()
    };
    let missing = |h: &mut Host| h.session.answer_view().missing;
    assert!(!host.session.answer_view().attach_python);
    assert_eq!(letters(&mut host), [Some("a".to_owned())]);
    assert_eq!(
        program(&host.session.answer_view().python, Some("a")).output.as_ref().unwrap().head,
        ["42"]
    );
    assert!(missing(&mut host).is_empty());
    let a = host.session.answer_view().sections.into_iter().find(|s| s.letter.is_some()).unwrap();
    assert!(!a.missing);
    // Avkrysningen tar med programmet uten bokstav.
    rpc(&mut host, "answer_attachments", json!({ "python": true }));
    assert_eq!(letters(&mut host), [None, Some("a".to_owned())]);
    rpc(&mut host, "answer_attachments", json!({ "python": false }));
    // Bare mellomrom er ikke et svar.
    set_code(&mut host, Some("a"), "  \n");
    assert_eq!(missing(&mut host), ["a"]);
    // Tom kode: ingen program, og a) mangler svar igjen.
    set_code(&mut host, Some("a"), "");
    assert!(letters(&mut host).is_empty());
    assert_eq!(missing(&mut host), ["a"]);
    // Bokstaven tas fra programmet: det blir programmet uten bokstav, som følger avkrysningen.
    set_code(&mut host, None, "");
    set_code(&mut host, Some("a"), "print(1)");
    assert!(missing(&mut host).is_empty());
    rpc(&mut host, "python_move", json!({ "from": "a", "to": null }));
    assert!(letters(&mut host).is_empty());
    assert_eq!(missing(&mut host), ["a"]);
    // Slettet program: ingenting å levere.
    rpc(&mut host, "python_move", json!({ "from": null, "to": "a" }));
    assert_eq!(letters(&mut host), [Some("a".to_owned())]);
    rpc(&mut host, "python_delete", json!({ "letter": "a" }));
    assert!(letters(&mut host).is_empty());
    assert_eq!(missing(&mut host), ["a"]);
}
