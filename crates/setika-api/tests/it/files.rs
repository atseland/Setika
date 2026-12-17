//! Filer og appdata: alt som kan lagres skal kunne åpnes, skadede filer skal ikke forsvinne, og
//! skriving skal ikke kunne gi halve filer.

use crate::common::eval;
use std::fs;
use std::io::{Cursor, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Mutex, mpsc};
use std::time::Duration;

use serde_json::{Value, json};
use setika_api::Message;
use setika_api::rpc::{FileChooser, call, call_file};
use setika_api::{Host, InputResult, Language};
use setika_doc::{Document, FormatVersion, ObjectRecord};
use zip::write::SimpleFileOptions;
use zip::{ZipArchive, ZipWriter};

struct TempDir(PathBuf);

impl TempDir {
    fn new() -> Self {
        static COUNTER: AtomicU64 = AtomicU64::new(0);
        let n = COUNTER.fetch_add(1, Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!("setika-files-{}-{n}", std::process::id()));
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

/// «Brukeren» velger alltid denne stien.
struct Chooses(PathBuf);

impl FileChooser for Chooses {
    fn open_path(&self) -> Option<PathBuf> {
        Some(self.0.clone())
    }

    fn save_path(&self, _: &str) -> Option<PathBuf> {
        Some(self.0.clone())
    }
}

fn input(host: &mut Host, text: &str) {
    match eval(&mut host.session, text) {
        InputResult::Ok { .. } => {}
        other => panic!("{}: {other:?}", &text[..text.len().min(60)]),
    }
}

fn definitions(host: &Host) -> Vec<(Option<String>, String)> {
    host.session.objects().into_iter().map(|o| (o.name, o.text)).collect()
}

/// Lagre, åpne i en ny økt og sammenlikne.
fn reopen(host: &mut Host, dir: &TempDir) {
    let path = dir.join("stor.setika");
    host.save_to(path.clone()).unwrap();
    let mut other = Host::new(None);
    other.open(path).unwrap();
    assert_eq!(definitions(&other), definitions(host));
}

// Store lister og følger overlever lagring og åpning.

fn fill_sheet(host: &mut Host, rows: usize) {
    let csv: String = (1..=rows).map(|k| format!("{k};{}\r\n", k * 2)).collect();
    host.session.sheet_import_csv("A1", &csv).unwrap();
}

#[test]
fn lists_made_from_the_sheet_survive_save_and_open() {
    for (range, points) in [("A1:A600", false), ("A1:A5000", false), ("A1:B2000", true)] {
        let dir = TempDir::new();
        let mut host = Host::new(None);
        fill_sheet(&mut host, 5000);
        let result = host.session.sheet_make_list(range, points);
        assert!(matches!(result, InputResult::Ok { .. }), "{range}: {result:?}");
        reopen(&mut host, &dir);
    }
}

#[test]
fn typed_lists_and_sequences_survive_save_and_open() {
    for count in [300, 1500] {
        let dir = TempDir::new();
        let mut host = Host::new(None);
        let items: Vec<String> = (0..count).map(|k| format!("{k}.5")).collect();
        input(&mut host, &format!("L = {{{}}}", items.join(", ")));
        // Større følger avvises alt når de lages («Uttrykket blir for stort»).
        input(&mut host, &format!("M = Følge(k^2; 1 <= k <= {})", count.min(600)));
        input(&mut host, "s = Sum(L) + Sum(M)");
        reopen(&mut host, &dir);
    }
}

#[test]
fn many_terms_with_implicit_multiplication_survive_save_and_open() {
    let dir = TempDir::new();
    let mut host = Host::new(None);
    let terms: Vec<String> = (2..122).map(|k| format!("{k}x(x+0)")).collect();
    input(&mut host, &format!("f(x) = {}", terms.join("+")));
    reopen(&mut host, &dir);
}

// Dype uttrykk fra tråder med vanlig stakk.

fn on_stack<R: Send>(bytes: usize, f: impl FnOnce() -> R + Send) -> R {
    std::thread::scope(|scope| {
        std::thread::Builder::new()
            .stack_size(bytes)
            .spawn_scoped(scope, f)
            .unwrap()
            .join()
            .unwrap()
    })
}

// Filkommandoene og autolagringen går på tråder med vanlig stakk i appen.
#[test]
fn deep_expressions_are_saved_and_opened_from_ordinary_threads() {
    let dir = TempDir::new();
    let data = dir.join("data");
    let mut host = Host::new(Some(data));
    on_stack(64 << 20, || {
        input(&mut host, &format!("s = {}", vec!["1"; 450].join("+")));
        input(&mut host, &format!("f(x) = x{}", "+x".repeat(400)));
    });
    let path = dir.join("dyp.setika");
    on_stack(2 << 20, || {
        host.autosave().unwrap();
        host.save_to(path.clone()).unwrap();
        Host::new(None).open(path.clone()).unwrap();
    });
}

// Ugyldige filer avvises i stedet for å henge.

fn document_file(dir: &TempDir, document: &Value) -> PathBuf {
    let mut zip = ZipWriter::new(Cursor::new(Vec::new()));
    zip.start_file("document.json", SimpleFileOptions::default()).unwrap();
    zip.write_all(document.to_string().as_bytes()).unwrap();
    let path = dir.join("fil.setika");
    fs::write(&path, zip.finish().unwrap().into_inner()).unwrap();
    path
}

fn open_with_deadline(path: PathBuf) -> Result<(), Message> {
    let (send, receive) = mpsc::channel();
    std::thread::spawn(move || {
        let _ = send.send(Host::new(None).open(path));
    });
    receive.recv_timeout(Duration::from_secs(10)).expect("åpningen ble ikke ferdig")
}

#[test]
fn an_object_without_a_name_is_refused_instead_of_hanging() {
    let dir = TempDir::new();
    let object = ObjectRecord {
        name: String::new(),
        kind: "Number".to_owned(),
        definition: "qq + 1".to_owned(),
        ..ObjectRecord::default()
    };
    let document = Document::of_task(setika_doc::Task {
        plane: setika_doc::SurfaceContent { objects: vec![object], ..Default::default() },
        ..Default::default()
    });
    let path = dir.join("tom.setika");
    setika_doc::save(&document, &path).unwrap();
    let error = open_with_deadline(path).unwrap_err();
    assert!(error.to_string().contains("navn"), "{error}");
}

// Eldre og nyere filformat.

fn notices(host: &mut Host) -> Vec<Value> {
    call(host, "app_notices", Value::Null).unwrap().as_array().unwrap().clone()
}

#[test]
fn files_from_older_versions_are_refused_with_a_message() {
    // Bare gjeldende hovedversjon leses.
    for format in [
        json!({ "major": 2, "minor": 0 }),
        json!({ "major": 1 }),
        json!({ "major": 0, "minor": 3 }),
    ] {
        let dir = TempDir::new();
        let path = document_file(
            &dir,
            &json!({
                "format": format,
                "metadata": { "title": "gammel", "created": 1, "modified": 1 },
                "objects": [
                    { "name": "a", "kind": "Number", "definition": "2", "style": {} },
                ],
            }),
        );
        let mut host = Host::new(None);
        let error = host.open(path).unwrap_err();
        assert!(error.to_string().contains("leses ikke lenger"), "{error}");
        assert!(host.session.objects().is_empty());
    }
}

#[test]
fn a_file_with_both_surfaces_opens_and_shows_each_on_its_own() {
    let long_sum = vec!["1"; 400].join(" + ");
    let dir = TempDir::new();
    let path = document_file(
        &dir,
        &json!({
            "format": FormatVersion::CURRENT,
            "metadata": { "title": "to flater", "created": 1, "modified": 1 },
            "tasks": [{ "plane": { "objects": [
                { "name": "a", "kind": "Number", "definition": "2",
                  "style": { "color": "#000000" } },
                { "name": "b", "kind": "Number", "definition": long_sum, "style": {} },
                { "name": "A", "kind": "Point", "definition": "(a, 1)", "style": {} },
            ] } }],
        }),
    );
    let mut host = Host::new(None);
    host.open(path).unwrap();
    // Objektene vises av motortråden, som har stor stakk.
    let session = &mut host.session;
    assert_eq!(on_stack(64 << 20, move || session.objects().len()), 3);
    assert!(notices(&mut host).is_empty());
}

#[test]
fn newer_files_say_so() {
    let dir = TempDir::new();
    let mut host = Host::new(None);
    let newer_major = document_file(&dir, &json!({ "format": { "major": 9 } }));
    let error = host.open(newer_major).unwrap_err();
    assert!(error.to_string().contains("nyere versjon"), "{error}");

    // Nyere underversjon med noe ukjent: feilen forklarer hvorfor.
    let unknown = document_file(
        &dir,
        &json!({
            "format": { "major": 3, "minor": 13 },
            "tasks": [{ "plane": { "objects": [
                { "name": "a", "kind": "hologram", "definition": "2", "style": {} },
            ] } }],
        }),
    );
    let error = host.open(unknown).unwrap_err();
    let shown = error.to_string();
    assert!(shown.contains("nyere versjon") && shown.contains("3.13"), "{error}");

    // Nyere underversjon som kan leses: det meldes fra, og ukjente felt blir med videre.
    let readable = document_file(
        &dir,
        &json!({ "format": { "major": 3, "minor": 13 }, "futureThing": { "answer": 42 } }),
    );
    host.open(readable.clone()).unwrap();
    let found = notices(&mut host);
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(found[0]["kind"], "newerFormat");
    assert_eq!(found[0]["version"], "3.13");
    assert!(notices(&mut host).is_empty(), "meldingen gis én gang");
    host.save_to(readable.clone()).unwrap();
    let mut zip = ZipArchive::new(fs::File::open(readable).unwrap()).unwrap();
    let saved: Value = serde_json::from_reader(zip.by_name("document.json").unwrap()).unwrap();
    assert_eq!(saved["futureThing"]["answer"], 42);
}

// Appdata: skadede filer og atomisk skriving.

#[test]
fn unreadable_appdata_is_set_aside_and_reported() {
    for (file, broken) in [
        ("tools.json", "[{ truncated"),
        ("tools.json", "{}"),
        ("settings.json", "{\"language\": \"n"),
        ("settings.json", "{\"theme\": \"dark\", \"fontSize\": \"stor\"}"),
        ("perspectives.json", "[{\"name\""),
        ("recent.json", "{\"files\": ["),
    ] {
        let dir = TempDir::new();
        let stem = file.split('.').next().unwrap();
        fs::write(dir.join(file), broken).unwrap();
        // En eldre skadet kopi skal heller ikke overskrives.
        fs::write(dir.join(&format!("{stem}.damaged")), "eldre").unwrap();
        let mut host = Host::new(Some(dir.0.clone()));
        let found = notices(&mut host);
        assert_eq!(found.len(), 1, "{file}: {found:?}");
        assert_eq!(found[0]["kind"], "damaged", "{file}");
        assert_eq!(found[0]["file"], file);
        let moved = found[0]["movedTo"].as_str().unwrap();
        assert!(moved.ends_with(".damaged"), "{moved}");
        assert_eq!(fs::read_to_string(dir.join(moved)).unwrap(), broken, "{file}");
        assert_eq!(fs::read_to_string(dir.join(&format!("{stem}.damaged"))).unwrap(), "eldre");
        assert!(notices(&mut Host::new(Some(dir.0.clone()))).is_empty(), "{file} meldt to ganger");
    }
}

#[test]
fn a_missing_data_folder_is_not_damage() {
    let dir = TempDir::new();
    assert!(notices(&mut Host::new(Some(dir.join("ny")))).is_empty());
}

/// En hard lenke til fila: skrives den på stedet, endres også lenken. Atomisk skriving bytter ut
/// hele fila, så lenken beholder det gamle innholdet.
fn replaced_atomically(path: &Path, write: impl FnOnce()) {
    fs::write(path, "gammelt innhold").unwrap();
    let link = path.with_extension("lenke");
    fs::hard_link(path, &link).unwrap();
    write();
    assert_ne!(fs::read(path).unwrap(), b"gammelt innhold", "{}", path.display());
    assert_eq!(fs::read(&link).unwrap(), b"gammelt innhold", "{}", path.display());
    fs::remove_file(link).unwrap();
}

#[test]
fn appdata_is_written_atomically() {
    let dir = TempDir::new();
    let mut host = Host::with_exam(Some(dir.0.clone()), true);
    replaced_atomically(&dir.join("settings.json"), || {
        let settings = host.app_settings();
        host.set_app_settings(settings).unwrap();
    });
    replaced_atomically(&dir.join("perspectives.json"), || {
        let layout = json!({ "app": "cas", "perspective": true,
                             "panels": [{ "id": "cas", "size": 1.0 }] });
        call(
            &mut host,
            "perspective_save",
            json!({ "name": "p", "scope": "app", "layout": layout }),
        )
        .unwrap();
    });
    replaced_atomically(&dir.join("tools.json"), || {
        input(&mut host, "A = (0, 0)");
        input(&mut host, "B = (2, 0)");
        input(&mut host, "M = Midtpunkt(A, B)");
        let ids: Vec<u64> = host.session.objects().iter().map(|o| o.id).collect();
        call(
            &mut host,
            "customtool_create",
            json!({ "name": "Midten", "help": "", "icon": "", "inputs": &ids[..2],
                    "outputs": &ids[2..], "library": true }),
        )
        .unwrap();
    });
    replaced_atomically(&dir.join("exam.json"), || {
        host.session.mark_unsaved();
        host.start_exam(false, 0).unwrap();
    });
}

#[test]
fn exports_are_written_atomically() {
    let dir = TempDir::new();
    let host = Mutex::new(Host::new(None));
    input(&mut host.lock().unwrap(), "a = 2");
    host.lock().unwrap().session.sheet_set("A1", "1").unwrap();
    for (command, args) in [
        ("export_csv", json!({})),
        ("export_markdown", json!({})),
        ("sheet_export_csv", json!({})),
        ("save", json!({ "saveAs": true })),
    ] {
        let path = dir.join("ut.fil");
        replaced_atomically(&path, || {
            call_file(&host, command, args, &Chooses(path.clone())).unwrap();
        });
    }
}

#[cfg(unix)]
#[test]
fn a_failed_write_leaves_the_settings_as_they_were() {
    use std::os::unix::fs::PermissionsExt;
    let dir = TempDir::new();
    let data = dir.join("data");
    fs::create_dir(&data).unwrap();
    let mut host = Host::new(Some(data.clone()));
    fs::set_permissions(&data, fs::Permissions::from_mode(0o555)).unwrap();
    let before = host.app_settings();
    let mut settings = before.clone();
    settings.language = Some(Language::Nn);
    let result = host.set_app_settings(settings);
    let layout = json!({ "app": "cas", "perspective": true,
                         "panels": [{ "id": "cas", "size": 1.0 }] });
    let saved = call(
        &mut host,
        "perspective_save",
        json!({ "name": "p", "scope": "app", "layout": layout }),
    );
    fs::set_permissions(&data, fs::Permissions::from_mode(0o755)).unwrap();
    assert!(result.is_err() && saved.is_err());
    assert_eq!(host.app_settings(), before);
    assert_eq!(call(&mut host, "perspectives", Value::Null).unwrap()["app"], json!([]));
}

// En ubesvart sikkerhetskopi.

#[test]
fn an_unanswered_backup_survives_saving_and_closing() {
    let dir = TempDir::new();
    let data = dir.join("data");
    let mut first = Host::new(Some(data.clone()));
    input(&mut first, "a = 41");
    first.autosave().unwrap();
    // Økten krasjer: operativsystemet slipper låsen, og kopien blir liggende.
    drop(first);

    let mut second = Host::new(Some(data.clone()));
    assert!(second.recoverable().is_some());
    input(&mut second, "b = 1");
    second.save_to(dir.join("annen.setika")).unwrap();
    assert!(second.recoverable().is_some(), "lagring forkastet spørsmålet");
    // Økten krasjer før svaret.
    drop(second);
    let mut second = Host::new(Some(data.clone()));
    assert!(second.recoverable().is_some(), "lagring slettet kopien");
    // Lukking uten å lagre.
    second.discard_autosave().unwrap();
    drop(second);
    let mut second = Host::new(Some(data.clone()));
    assert!(second.recoverable().is_some(), "lukking slettet kopien");

    second.recover(true).unwrap();
    assert!(second.session.objects().iter().any(|o| o.name.as_deref() == Some("a")));
    // Gjenopprettet og ulagret: kopien står fortsatt, og tilbys etter et nytt krasj.
    drop(second);

    let mut third = Host::new(Some(data.clone()));
    assert!(third.recoverable().is_some());
    third.recover(false).unwrap();
    drop(third);
    assert!(Host::new(Some(data)).recoverable().is_none());
}

// E26 (1): ligger det flere kopier etter krasj, tilbys den neste når eleven forkaster én, og
// autolagringen går igjen når alle er besvart.
#[test]
fn declining_one_backup_offers_the_next_and_then_autosaves_again() {
    let dir = TempDir::new();
    let data = dir.join("data");
    let mut a = Host::new(Some(data.clone()));
    let mut b = Host::new(Some(data.clone()));
    input(&mut a, "a = 1");
    a.autosave().unwrap();
    input(&mut b, "b = 2");
    b.autosave().unwrap();
    drop(a);
    drop(b);

    let mut next = Host::new(Some(data.clone()));
    assert!(next.recoverable().is_some());
    next.recover(false).unwrap();
    assert!(next.recoverable().is_some(), "den andre kopien tilbys ikke");
    next.recover(false).unwrap();
    assert!(next.recoverable().is_none());
    input(&mut next, "c = 3");
    next.autosave().unwrap();
    drop(next);
    let mut last = Host::new(Some(data));
    assert!(last.recoverable().is_some(), "autolagringen stoppet");
    last.recover(true).unwrap();
    assert!(last.session.objects().iter().any(|o| o.name.as_deref() == Some("c")));
}

// E26 (1), A3: etter en gjenoppretting tilbys neste kopi med en gang, og den gjenopprettede,
// ulagrede kopien blir stående til arbeidet er lagret eller forkastet.
#[test]
fn restoring_one_backup_offers_the_next_without_losing_the_restored_work() {
    let names = |host: &Host| -> Vec<String> {
        host.session.objects().iter().filter_map(|o| o.name.clone()).collect()
    };
    let crash = |data: &Path| {
        let mut a = Host::new(Some(data.to_owned()));
        let mut b = Host::new(Some(data.to_owned()));
        input(&mut a, "a = 1");
        a.autosave().unwrap();
        input(&mut b, "b = 2");
        b.autosave().unwrap();
        drop(a);
        drop(b);
    };

    // Forkastes den neste, står kopien av det gjenopprettede, og autolagringen går videre.
    let dir = TempDir::new();
    let data = dir.join("data");
    crash(&data);
    let mut next = Host::new(Some(data.clone()));
    next.recover(true).unwrap();
    assert_eq!(names(&next), ["a"]);
    assert!(next.recoverable().is_some(), "den andre kopien tilbys ikke etter gjenoppretting");
    next.recover(false).unwrap();
    assert!(next.recoverable().is_none());
    input(&mut next, "c = 3");
    next.autosave().unwrap();
    drop(next);
    let mut last = Host::new(Some(data));
    last.recover(true).unwrap();
    assert_eq!(names(&last), ["a", "c"], "det gjenopprettede arbeidet gikk tapt");
    assert!(last.recoverable().is_none(), "den forkastede kopien kom tilbake");

    // Lagres det gjenopprettede først (som grensesnittet ber om), gjenopprettes den neste.
    let dir = TempDir::new();
    let data = dir.join("data");
    crash(&data);
    let mut next = Host::new(Some(data));
    next.recover(true).unwrap();
    next.save_to(dir.join("a.setika")).unwrap();
    next.recover(true).unwrap();
    assert_eq!(names(&next), ["b"]);
    assert!(next.recoverable().is_none());

    // Uten lagring erstattes ikke kopien av det gjenopprettede: den tilbys igjen.
    let dir = TempDir::new();
    let data = dir.join("data");
    crash(&data);
    let mut next = Host::new(Some(data));
    next.recover(true).unwrap();
    next.recover(true).unwrap();
    assert_eq!(names(&next), ["b"]);
    assert!(next.recoverable().is_some(), "kopien av det første arbeidet ble borte");
    next.recover(true).unwrap();
    assert_eq!(names(&next), ["a"]);
}

// L5-C-1 / L5-G-2: to økter mot samme datamappe (to vinduer) har hver sin kopi og rører aldri
// hverandres.
#[test]
fn two_live_sessions_keep_their_own_backups() {
    let dir = TempDir::new();
    let data = dir.join("data");
    let mut a = Host::new(Some(data.clone()));
    input(&mut a, "a = 1");
    a.autosave().unwrap();

    // B startes mens A lever: A sin kopi er ikke en kopi etter et krasj.
    let mut b = Host::new(Some(data.clone()));
    assert!(b.recoverable().is_none(), "B tilbyr kopien til A, som lever");
    input(&mut b, "b = 2");
    b.autosave().unwrap();
    // Å forkaste og lagre i B sletter ikke A sin kopi, og omvendt.
    b.save_to(dir.join("b.setika")).unwrap();
    let c = Host::new(Some(data.clone()));
    assert!(c.recoverable().is_none(), "A sin kopi tilbys en tredje økt mens A lever");
    drop(c);
    input(&mut a, "a2 = 3");
    a.autosave().unwrap();

    // A krasjer; B lever videre. Neste økt tilbyr bare A sin kopi.
    drop(a);
    let mut next = Host::new(Some(data));
    assert!(next.recoverable().is_some(), "A sin kopi ble borte");
    next.recover(true).unwrap();
    let names: Vec<_> = next.session.objects().iter().filter_map(|o| o.name.clone()).collect();
    assert!(names.contains(&"a".to_owned()) && names.contains(&"a2".to_owned()), "{names:?}");
    drop(b);
}

// CSV-eksport av tekst som ser ut som formler.

#[test]
fn sheet_csv_export_neutralises_formulas_in_text() {
    let mut host = Host::new(None);
    for (cell, text) in [
        ("A1", "'=HYPERLINK(\"x\")"),
        ("B1", "'+cmd"),
        ("C1", "'@SUM(1)"),
        ("D1", "'- punkt"),
        ("E1", "-2.5"),
        ("F1", "=-3"),
        ("G1", "'-4,5"),
        ("H1", "vanlig = tekst"),
    ] {
        host.session.sheet_set(cell, text).unwrap();
    }
    let csv = host.session.sheet_csv();
    assert_eq!(
        csv.trim_end(),
        "\"'=HYPERLINK(\"\"x\"\")\",'+cmd,'@SUM(1),'- punkt,-2.5,-3,\"'-4,5\",vanlig = tekst"
    );
    // Lest inn igjen er tekstene de samme.
    let mut other = Host::new(None);
    other.session.sheet_import_csv("A1", &csv).unwrap();
    for cell in ["A1", "B1", "C1", "D1", "E1", "F1", "H1"] {
        let text = |h: &Host| h.session.sheet_cell(cell).unwrap().text;
        assert_eq!(text(&other), text(&host), "{cell}");
    }
}

// Delvis uleselige filer, de dypeste uttrykkene og navnereparasjon.

#[test]
fn a_partly_unreadable_file_is_reported_only_once() {
    let dir = TempDir::new();
    let layout = r#"{"app":"cas","perspective":true,"panels":[{"id":"cas","size":1.0}]}"#;
    let content = format!(r#"[{{"name":"god","layout":{layout}}},{{"name":7}}]"#);
    fs::write(dir.join("perspectives.json"), &content).unwrap();
    let mut first = Host::new(Some(dir.0.clone()));
    let found = notices(&mut first);
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(found[0]["kind"], "partial");
    assert_eq!(fs::read_to_string(dir.join("perspectives.damaged")).unwrap(), content);
    let mut second = Host::new(Some(dir.0.clone()));
    assert!(notices(&mut second).is_empty());
    assert!(!dir.join("perspectives-2.damaged").exists());
    let kept = call(&mut second, "perspectives", Value::Null).unwrap();
    assert_eq!(kept["app"][0]["name"], "god");
}

/// Hele veien gjennom motoren for de dypeste uttrykkene som godtas, på en tråd med `stack` byte.
fn through_the_engine(stack: usize) {
    let dir = TempDir::new();
    on_stack(stack, || {
        let mut host = Host::new(Some(dir.join("data")));
        for text in [
            format!("s = {}", vec!["1"; 300].join("+")),
            format!("t = 1{}", "!".repeat(300)),
            format!("f(x) = {}", "x ".repeat(300)),
            format!("g(x) = x{}", " ²".repeat(300)),
            format!("h(x) = x{}", "+x".repeat(300)),
        ] {
            input(&mut host, &text);
        }
        let view = json!({ "view": "graphics", "viewport": {
            "xmin": -2.0, "xmax": 2.0, "ymin": -2.0, "ymax": 2.0,
            "widthPx": 400.0, "heightPx": 400.0 } });
        host.session.objects();
        call(&mut host, "draw_list", view.clone()).unwrap();
        host.autosave().unwrap();
        let path = dir.join("dyp.setika");
        host.save_to(path.clone()).unwrap();
        let mut other = Host::new(None);
        other.open(path).unwrap();
        assert_eq!(definitions(&other), definitions(&host));
        call(&mut other, "draw_list", view).unwrap();
        call(&mut other, "cas_rows", Value::Null).unwrap();
    });
}

#[test]
fn the_deepest_typed_expressions_go_through_the_engine() {
    through_the_engine(64 << 20);
    // Romslig margin til motortråden.
    through_the_engine(32 << 20);
}

#[test]
fn the_deepest_stored_expressions_can_be_opened_and_shown() {
    let nested = format!("{}1{}", "(".repeat(1490), " + 1)".repeat(1490));
    let powers = format!("{}x{}", "(".repeat(1490), "^2)".repeat(1490));
    let dir = TempDir::new();
    let path = document_file(
        &dir,
        &json!({
            "format": FormatVersion::CURRENT,
            "tasks": [{ "plane": { "objects": [
                { "name": "a", "kind": "Number", "definition": nested, "style": {} },
                { "name": "f", "kind": "Function", "definition": format!("f(x) = {powers}"),
                  "style": {} },
            ] } }],
        }),
    );
    on_stack(32 << 20, || {
        let mut host = Host::new(None);
        host.open(path).unwrap();
        assert_eq!(host.session.objects().len(), 2);
        host.save_to(dir.join("igjen.setika")).unwrap();
    });
}

// Uleselig eksamensfil.

#[test]
fn an_unreadable_exam_file_is_set_aside_and_the_exam_goes_on() {
    let dir = TempDir::new();
    let garbage = "{ ikke json";
    fs::write(dir.join("exam.json"), garbage).unwrap();
    let mut first = Host::with_exam(Some(dir.0.clone()), true);
    assert!(first.exam_active());
    assert_eq!(fs::read_to_string(dir.join("exam.damaged")).unwrap(), garbage);
    let found = notices(&mut first);
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!((&found[0]["kind"], &found[0]["file"]), (&json!("damaged"), &json!("exam.json")));
    let written: Value = serde_json::from_slice(&fs::read(dir.join("exam.json")).unwrap()).unwrap();
    assert!(written["events"].is_array(), "{written}");
    let mut second = Host::with_exam(Some(dir.0.clone()), true);
    assert!(second.exam_active());
    assert!(notices(&mut second).is_empty());
    second.end_exam().unwrap();
    assert!(!Host::with_exam(Some(dir.0.clone()), true).exam_active());
}

#[test]
fn an_exam_file_that_cannot_be_read_at_all_keeps_the_exam_going() {
    let dir = TempDir::new();
    // En mappe der filen skal ligge, kan ikke leses som fil.
    fs::create_dir(dir.join("exam.json")).unwrap();
    fs::write(dir.join("exam.json").join("innhold"), "x").unwrap();
    let mut host = Host::with_exam(Some(dir.0.clone()), true);
    assert!(host.exam_active());
    assert_eq!(notices(&mut host).len(), 1);
}

// Navnereparasjonen ved lasting letet etter et ledig navn fra starten for hvert objekt.
#[test]
fn many_objects_sharing_a_command_name_are_refused_quickly() {
    let dir = TempDir::new();
    let object = json!({ "name": "Snitt", "kind": "Number", "definition": "1", "style": {} });
    let objects = vec![object; 20_000];
    let path = document_file(
        &dir,
        &json!({ "format": FormatVersion::CURRENT, "tasks": [{ "plane": { "objects": objects } }] }),
    );
    let error = open_with_deadline(path).unwrap_err();
    assert!(error.to_string().contains("Snitt"), "{error}");
}

/// Husker mappen velgeren ble bedt om å starte i, og avbryter.
struct StartsIn(Mutex<Vec<Option<PathBuf>>>);

impl FileChooser for StartsIn {
    fn open_path(&self) -> Option<PathBuf> {
        None
    }

    fn save_path(&self, _: &str) -> Option<PathBuf> {
        panic!("Lagre som skal oppgi mappen")
    }

    fn save_path_in(&self, dir: Option<&Path>, _: &str) -> Option<PathBuf> {
        self.0.lock().unwrap().push(dir.map(Path::to_path_buf));
        None
    }
}

// R3 T1-C-2: etter et dobbeltklikk går fila forbi velgeren, så systemets «sist brukte mappe» er en
// annen. Lagre som starter i mappen dokumentet ligger i.
#[test]
fn save_as_starts_in_the_folder_of_the_document() {
    let dir = TempDir::new();
    let path = dir.join("Ola.setika");
    let host = Mutex::new(Host::new(None));
    let chooser = StartsIn(Mutex::default());
    call_file(&host, "save", json!({}), &chooser).unwrap();
    host.lock().unwrap().save_to(path.clone()).unwrap();
    call_file(&host, "save", json!({ "saveAs": true }), &chooser).unwrap();
    let folder = Some(path.parent().unwrap().to_path_buf());
    assert_eq!(*chooser.0.lock().unwrap(), [None, folder]);
}

// R3 T1-C-3: etter «Gjenopprett» er koblingen til fila borte, og Ctrl+S spør hvor. Velgeren starter
// i mappen fila lå i og foreslår navnet, så eleven ser hvor den hører hjemme; ingenting skrives før
// eleven har valgt, og feltet i kopien kommer ikke inn i filene som lagres.
#[test]
fn save_after_recovery_starts_in_the_folder_of_the_original_file() {
    let dir = TempDir::new();
    let data = dir.join("data");
    let folder = dir.join("Klasse 2A");
    fs::create_dir_all(&folder).unwrap();
    let path = folder.join("Øving.setika");
    let mut first = Host::new(Some(data.clone()));
    first.save_to(path.clone()).unwrap();
    let on_disk = fs::read(&path).unwrap();
    input(&mut first, "a = 41");
    first.autosave().unwrap();
    // Økten krasjer, og kopien blir liggende.
    drop(first);

    let second = Host::new(Some(data.clone()));
    let second = Mutex::new(second);
    second.lock().unwrap().recover(true).unwrap();
    let chooser = StartsIn(Mutex::default());
    call_file(&second, "save", json!({}), &chooser).unwrap();
    assert_eq!(*chooser.0.lock().unwrap(), [Some(folder.clone())]);
    assert_eq!(fs::read(&path).unwrap(), on_disk, "ingenting skrevet uten valg");
    // En ny autolagring etter gjenopprettingen husker fila, så et nytt krasj ikke mister den.
    input(&mut second.lock().unwrap(), "b = 2");
    second.lock().unwrap().autosave().unwrap();
    drop(second);
    let mut third = Host::new(Some(data));
    third.recover(true).unwrap();
    let chosen = folder.join("Øving (gjenopprettet).setika");
    third.save_to(chosen.clone()).unwrap();
    let saved = setika_doc::load(&chosen).unwrap();
    assert!(!saved.metadata.unknown.contains_key("recoveredFrom"), "feltet lekker ikke til fila");
    // Etter lagringen og et nytt dokument er koblingen glemt.
    let third = Mutex::new(third);
    third.lock().unwrap().new_document().unwrap();
    let chooser = StartsIn(Mutex::default());
    call_file(&third, "save", json!({}), &chooser).unwrap();
    assert_eq!(*chooser.0.lock().unwrap(), [None]);
}

// R3 T1-C-4: meldingen om en skrivebeskyttet fil sier at Lagre som er veien videre.
#[test]
fn the_read_only_message_points_to_save_as() {
    let dir = TempDir::new();
    let path = dir.join("Vedlegg.setika");
    let mut host = Host::new(None);
    host.save_to(path.clone()).unwrap();
    let mut permissions = fs::metadata(&path).unwrap().permissions();
    permissions.set_readonly(true);
    fs::set_permissions(&path, permissions).unwrap();
    input(&mut host, "a = 1");
    let message = host.save_to(path).unwrap_err().in_language("nb");
    assert!(message.contains("skrivebeskyttet") && message.contains("Lagre som"), "{message}");
}

// W18 F1: en sikkerhetskopi åpnet med vanlig Åpne og lagret et annet sted, tar ikke med stien til
// den opprinnelige fila (en lokal sti kan ha brukernavnet i seg).
#[test]
fn a_backup_opened_normally_does_not_pass_its_path_on_when_saved() {
    let dir = TempDir::new();
    let copy = dir.join("autosave-kopi.setika");
    let mut document = Document::default();
    document.metadata.unknown.insert("recoveredFrom".into(), json!("/Users/ola/Øving.setika"));
    setika_doc::save(&document, &copy).unwrap();
    let mut host = Host::new(None);
    host.open(copy).unwrap();
    input(&mut host, "a = 1");
    let shared = dir.join("delt.setika");
    host.save_to(shared.clone()).unwrap();
    let saved = setika_doc::load(&shared).unwrap();
    assert!(!saved.metadata.unknown.contains_key("recoveredFrom"));
}

// E36 (1): Ctrl+S uten endring skal ikke skrive fila på nytt eller gi den ny `metadata.modified`.
#[test]
fn saving_without_changes_leaves_the_file_as_it_was() {
    let dir = TempDir::new();
    let path = dir.join("uendret.setika");
    let mut host = Host::new(None);
    input(&mut host, "a := 2");
    host.save_to(path.clone()).unwrap();
    let first = fs::read(&path).unwrap();
    let written = fs::metadata(&path).unwrap().modified().unwrap();

    std::thread::sleep(Duration::from_millis(20));
    host.save_to(path.clone()).unwrap();
    assert_eq!(fs::read(&path).unwrap(), first, "samme innhold gir samme bytes");
    assert_eq!(
        fs::metadata(&path).unwrap().modified().unwrap(),
        written,
        "fila ble skrevet på nytt"
    );

    // Åpnet og lagret uten endring: heller ikke da.
    let mut other = Host::new(None);
    other.open(path.clone()).unwrap();
    std::thread::sleep(Duration::from_millis(20));
    other.save_to(path.clone()).unwrap();
    assert_eq!(fs::read(&path).unwrap(), first);

    // En endring gir ny fil.
    input(&mut other, "b := 3");
    other.save_to(path.clone()).unwrap();
    assert_ne!(fs::read(&path).unwrap(), first);
}

/// Rettingsrunden F4: i webappen kan fila ikke leses tilbake, så grunnlaget for «uten endringer» må
/// settes ved åpning. Her gir en omdøpt fil andre bytes enn dokumentet ville blitt lagret som (tittelen
/// følger filnavnet), som når fila ikke kan sammenlignes: Ctrl+S uten endring beholder likevel
/// tidspunktet.
#[test]
fn saving_an_opened_file_without_changes_keeps_its_modified_time() {
    let dir = TempDir::new();
    let first = dir.join("forst.setika");
    let mut host = Host::new(None);
    input(&mut host, "a := 2");
    host.save_to(first.clone()).unwrap();
    let modified = setika_doc::load(&first).unwrap().metadata.modified;
    let renamed = dir.join("omdopt.setika");
    fs::rename(&first, &renamed).unwrap();

    let mut other = Host::new(None);
    other.open(renamed.clone()).unwrap();
    std::thread::sleep(Duration::from_millis(20));
    other.save_to(renamed.clone()).unwrap();
    let saved = setika_doc::load(&renamed).unwrap().metadata;
    assert_eq!(saved.title, "omdopt");
    assert_eq!(saved.modified, modified, "uendret dokument fikk nytt tidspunkt");

    // En endring gir nytt tidspunkt.
    std::thread::sleep(Duration::from_millis(20));
    input(&mut other, "b := 3");
    other.save_to(renamed.clone()).unwrap();
    assert!(setika_doc::load(&renamed).unwrap().metadata.modified > modified);
}
