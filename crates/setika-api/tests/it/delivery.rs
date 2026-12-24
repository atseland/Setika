//! Besvarelsen som PDF (B9 fase 4, `docs/besvarelse.md` K6, K7, K9–K11, Q8): innholdet i
//! `delivery_view`, toppteksten og vedleggsvalget gjennom lagring, åpning og sikkerhetskopi, og
//! filkommandoene `export_pdf` og `export_pages_pdf`. Selve utskriften gjør webviewen; den er dekket
//! av `ui/e2e-app/pdf.test.mjs`, og sidebildene av `ui/e2e/web.test.mjs`.

use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

use crate::common::{refused, rpc};
use serde_json::{Value, json};
use setika_api::rpc::{FileChooser, call, call_file};
use setika_api::{CasMode, CasResult, DeliveryView, Host, Message, Session};
use std::sync::Mutex;

struct TempDir(PathBuf);

impl TempDir {
    fn new() -> Self {
        static COUNTER: AtomicU64 = AtomicU64::new(0);
        let n = COUNTER.fetch_add(1, Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!("setika-delivery-{}-{n}", std::process::id()));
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

fn put(s: &mut Session, text: &str) {
    let n = s.cas_rows().len() + 1;
    if let CasResult::Error { error, .. } = s.cas_eval(n, text, CasMode::Exact) {
        panic!("{text}: {error:?}");
    }
}

fn view(host: &mut Host) -> DeliveryView {
    let raw = rpc(host, "delivery_view", json!({}));
    let view = host.delivery_view().unwrap();
    assert_eq!(raw["revision"], view.revision);
    view
}

/// Oppgave 1: `x + 1`, a) med `2 + 3` (ute, ○) og et svar, b) med `x^2 = 4` uten svar.
/// Oppgave 2: bare `a)`.
fn two_tasks(host: &mut Host) {
    for text in ["x + 1", "a)", "2 + 3", "b)", "x^2 = 4"] {
        put(&mut host.session, text);
    }
    rpc(host, "cas_include", json!({ "row": 3, "input": "2 + 3", "included": false }));
    rpc(host, "answer_set", json!({ "letter": "a", "text": "Svaret er 5." }));
    rpc(host, "task_add", json!({}));
    put(&mut host.session, "a)");
}

fn header(candidate: &str, subject: &str, date: &str) -> Value {
    json!({ "candidate": candidate, "subject": subject, "date": date })
}

#[test]
fn the_delivery_has_every_task_with_every_row_marked_and_the_answers() {
    let mut host = Host::new(None);
    two_tasks(&mut host);
    let v = view(&mut host);
    assert_eq!(
        v.tasks.iter().map(|t| t.name.as_str()).collect::<Vec<_>>(),
        ["Oppgave 1", "Oppgave 2"]
    );

    let first = &v.tasks[0];
    let letters: Vec<_> = first.sections.iter().map(|s| s.letter.as_deref()).collect();
    assert_eq!(letters, [None, Some("a"), Some("b")]);
    let inputs =
        |i: usize| first.sections[i].rows.iter().map(|r| r.row.input.as_str()).collect::<Vec<_>>();
    assert_eq!(inputs(0), ["x + 1"]);
    // Raden som er ute (○), sendes med til besvarelsen; PDF-en lar den ligge (D341).
    assert_eq!(inputs(1), ["2 + 3"]);
    assert!(!first.sections[1].rows[0].included);
    assert!(first.sections[0].rows[0].included && first.sections[2].rows[0].included);
    assert_eq!(inputs(2), ["x^2 = 4"]);
    assert_eq!(first.sections[1].answer, "Svaret er 5.");
    assert!(!first.sections[1].missing);
    assert!(first.sections[2].missing, "b) er ikke besvart (K9)");
    assert!(first.log.is_empty(), "loggen er ikke lagt ved");

    let second = &v.tasks[1];
    assert_eq!(second.sections.len(), 1, "en oppgave uten rader før merket har ingen slik del");
    assert!(second.sections[0].missing);
}

#[test]
fn the_rows_before_the_first_marker_stay_when_none_is_included() {
    let mut host = Host::new(None);
    for text in ["2 + 3", "a)", "x + 1"] {
        put(&mut host.session, text);
    }
    rpc(&mut host, "cas_include", json!({ "row": 1, "input": "2 + 3", "included": false }));
    let v = view(&mut host);
    let letters: Vec<_> = v.tasks[0].sections.iter().map(|s| s.letter.as_deref()).collect();
    // Eleven kan ta dem med igjen i besvarelsen; PDF-en viser delen bare når noe er med.
    assert_eq!(letters, [None, Some("a")]);
    assert!(!v.tasks[0].sections[0].rows[0].included);
}

#[test]
fn the_attached_log_has_every_row_also_those_left_out() {
    let mut host = Host::new(None);
    two_tasks(&mut host);
    rpc(&mut host, "delivery_set_log", json!({ "attached": true }));
    let v = view(&mut host);
    assert!(v.cas_log_attached);
    let log: Vec<_> = v.tasks[0].log.iter().map(|r| r.row.input.as_str()).collect();
    assert_eq!(log, ["x + 1", "a)", "2 + 3", "b)", "x^2 = 4"]);
    assert_eq!(v.tasks[1].log.len(), 1);
}

#[test]
fn an_answer_without_a_marker_is_delivered_marked() {
    let mut host = Host::new(None);
    put(&mut host.session, "a)");
    rpc(&mut host, "answer_set", json!({ "letter": "a", "text": "Svar." }));
    rpc(&mut host, "cas_delete", json!({ "row": 1 }));
    let v = view(&mut host);
    let orphans: Vec<_> =
        v.tasks[0].orphans.iter().map(|o| (o.letter.as_str(), o.text.as_str())).collect();
    assert_eq!(orphans, [("a", "Svar.")]);
}

#[test]
fn the_header_and_the_log_choice_make_the_document_unsaved_and_change_the_revision() {
    let mut host = Host::new(None);
    let before = view(&mut host).revision;
    assert!(!host.dirty());
    rpc(&mut host, "delivery_set_header", header(" 123 ", "Matematikk 1T", "10.12.2026"));
    assert!(host.dirty());
    let after = view(&mut host);
    assert_ne!(after.revision, before);
    assert_eq!(after.header.candidate, "123", "mellomrom i endene tas bort");

    let mut again = Host::new(None);
    rpc(&mut again, "delivery_set_log", json!({ "attached": true }));
    assert!(again.dirty());
    // Samme verdi igjen er ingen endring.
    let mut same = Host::new(None);
    rpc(&mut same, "delivery_set_log", json!({ "attached": false }));
    rpc(&mut same, "delivery_set_header", header("", "", ""));
    assert!(!same.dirty());
}

#[test]
fn the_header_and_the_log_choice_follow_saving_opening_and_the_backup() {
    let dir = TempDir::new();
    let data = dir.join("data");
    let mut host = Host::new(Some(data.clone()));
    two_tasks(&mut host);
    rpc(&mut host, "delivery_set_header", header("123", "Matematikk 1T", "10.12.2026"));
    rpc(&mut host, "delivery_set_log", json!({ "attached": true }));
    let expected = view(&mut host);

    // Kopien en økt som krasjet, ville etterlatt (selve økten lever videre her).
    let leftover = setika_doc::Autosave::create(&data).unwrap();
    leftover.write(&host.to_document().unwrap()).unwrap();
    drop(leftover);
    let mut recovered = Host::new(Some(data));
    recovered.recover(true).unwrap();
    let v = view(&mut recovered);
    assert_eq!((v.header, v.cas_log_attached), (expected.header.clone(), true));

    let path = dir.join("prøve.setika");
    host.save_to(path.clone()).unwrap();
    let mut opened = Host::new(None);
    opened.open(path).unwrap();
    assert!(!opened.dirty());
    let v = view(&mut opened);
    assert_eq!((v.header, v.cas_log_attached), (expected.header, true));
}

#[test]
fn the_unanswered_marker_can_be_turned_off_and_the_choice_is_kept() {
    let mut host = Host::new(None);
    two_tasks(&mut host);
    // Elevens besvarelse er uendret: valget er av som standard.
    assert!(!view(&mut host).unanswered_hidden);
    let before = view(&mut host).revision;
    let mut fresh = Host::new(None);
    rpc(&mut fresh, "delivery_set_unanswered_hidden", json!({ "hidden": true }));
    assert!(fresh.dirty());
    rpc(&mut host, "delivery_set_unanswered_hidden", json!({ "hidden": true }));
    let v = view(&mut host);
    assert!(v.unanswered_hidden);
    assert_ne!(v.revision, before, "en eldre utskrift avvises");
    // Samme verdi igjen er ingen endring.
    let mut same = Host::new(None);
    rpc(&mut same, "delivery_set_unanswered_hidden", json!({ "hidden": false }));
    assert!(!same.dirty());

    let dir = TempDir::new();
    let path = dir.join("løsning.setika");
    host.save_to(path.clone()).unwrap();
    let mut opened = Host::new(None);
    opened.open(path).unwrap();
    assert!(view(&mut opened).unanswered_hidden);
}

#[test]
fn a_header_that_is_too_long_is_refused_when_written_and_when_read() {
    let mut host = Host::new(None);
    let long = "x".repeat(setika_doc::MAX_HEADER_CHARS + 1);
    assert_eq!(
        refused(&mut host, "delivery_set_header", header(&long, "", "")),
        "delivery.headerTooLong"
    );
    assert!(!host.dirty());
    // Lesing og lagring av en fil med for lang topptekst: crates/setika-doc/tests/format.rs.
}

/// En PDF med `pages` sider. Med `text` har hver side en skrift, som toppteksten gir; uten er
/// sidene tomme, som den første utskriften i WKWebView.
fn pdf(pages: usize, text: bool) -> Vec<u8> {
    use lopdf::{Document, Object, Stream, dictionary};
    let mut doc = Document::with_version("1.4");
    let pages_id = doc.new_object_id();
    let font = doc.add_object(dictionary! {
        "Type" => "Font", "Subtype" => "Type1", "BaseFont" => "Helvetica",
    });
    let resources = if text {
        doc.add_object(dictionary! { "Font" => dictionary! { "F1" => font } })
    } else {
        doc.add_object(dictionary! {})
    };
    let kids: Vec<Object> = (0..pages)
        .map(|_| {
            let content = doc.add_object(Stream::new(dictionary! {}, Vec::new()));
            doc.add_object(dictionary! {
                "Type" => "Page",
                "Parent" => pages_id,
                "Contents" => content,
                "Resources" => resources,
                "MediaBox" => vec![0.into(), 0.into(), 595.into(), 842.into()],
            })
            .into()
        })
        .collect();
    let count = i64::try_from(pages).unwrap();
    doc.objects.insert(
        pages_id,
        Object::Dictionary(dictionary! { "Type" => "Pages", "Kids" => kids, "Count" => count }),
    );
    let catalog = doc.add_object(dictionary! { "Type" => "Catalog", "Pages" => pages_id });
    doc.trailer.set("Root", catalog);
    let mut out = Vec::new();
    doc.save_to(&mut out).unwrap();
    out
}

/// Filvelger og utskrift som svarer det testen ber om. Utskriftene gis i rekkefølge; den siste
/// gjentas.
struct Printer {
    path: Option<PathBuf>,
    pdfs: Mutex<Vec<Vec<u8>>>,
    printed: AtomicU64,
    /// Kjøres midt i utskriften, som en endring som kommer mens webviewen skriver ut.
    during: Option<Box<dyn Fn() + Sync>>,
    /// Navnet velgeren sist foreslo.
    suggested: Mutex<String>,
}

impl Printer {
    fn new(path: Option<PathBuf>, pdfs: Vec<Vec<u8>>) -> Self {
        Printer {
            path,
            pdfs: Mutex::new(pdfs),
            printed: AtomicU64::new(0),
            during: None,
            suggested: Mutex::default(),
        }
    }
}

impl FileChooser for Printer {
    fn open_path(&self) -> Option<PathBuf> {
        None
    }

    fn save_path(&self, suggested: &str) -> Option<PathBuf> {
        assert!(suggested.ends_with(".pdf"), "{suggested}");
        suggested.clone_into(&mut self.suggested.lock().unwrap());
        self.path.clone()
    }

    fn print_pdf(&self) -> Result<Vec<u8>, Message> {
        if let Some(during) = &self.during {
            during();
        }
        self.printed.fetch_add(1, Ordering::Relaxed);
        let mut pdfs = self.pdfs.lock().unwrap();
        Ok(if pdfs.len() > 1 { pdfs.remove(0) } else { pdfs[0].clone() })
    }
}

fn export(
    host: &Mutex<Host>,
    revision: &str,
    pages: usize,
    printer: &Printer,
) -> Result<Value, String> {
    call_file(host, "export_pdf", json!({ "revision": revision, "pages": pages }), printer)
        .map_err(|e| e.code)
}

#[test]
fn export_pdf_writes_what_the_webview_printed() {
    let dir = TempDir::new();
    let path = dir.join("besvarelse.pdf");
    let host = Mutex::new(Host::new(None));
    let revision = host.lock().unwrap().delivery_view().unwrap().revision;
    let printer = Printer::new(Some(path.clone()), vec![pdf(2, true)]);
    assert_eq!(export(&host, &revision, 2, &printer), Ok(json!({ "done": true })));
    assert_eq!(fs::read(&path).unwrap(), pdf(2, true));
    assert_eq!(printer.printed.load(Ordering::Relaxed), 1);
    assert!(!host.lock().unwrap().dirty(), "eksporten endrer ikke dokumentet");

    let cancel = Printer::new(None, vec![Vec::new()]);
    assert_eq!(export(&host, &revision, 2, &cancel), Ok(json!({ "done": false })));
}

/// Husker mappen PDF-velgeren ble bedt om å starte i, og avbryter.
struct StartsIn(Mutex<Vec<Option<PathBuf>>>);

impl FileChooser for StartsIn {
    fn open_path(&self) -> Option<PathBuf> {
        None
    }

    fn save_path(&self, _: &str) -> Option<PathBuf> {
        panic!("PDF-en skal oppgi mappen")
    }

    fn save_path_in(&self, dir: Option<&std::path::Path>, _: &str) -> Option<PathBuf> {
        self.0.lock().unwrap().push(dir.map(PathBuf::from));
        None
    }
}

// R3 T1-C-2: PDF-velgeren starter i mappen dokumentet ligger i, når det har en fil.
#[test]
fn the_pdf_chooser_starts_in_the_folder_of_the_document() {
    let dir = TempDir::new();
    let document = dir.join("Ola.setika");
    let host = Mutex::new(Host::new(None));
    let chooser = StartsIn(Mutex::default());
    let export = |host: &Mutex<Host>| {
        let revision = host.lock().unwrap().delivery_view().unwrap().revision;
        let args = json!({ "revision": revision, "pages": 1 });
        call_file(host, "export_pdf", args, &chooser).unwrap()
    };
    assert_eq!(export(&host), json!({ "done": false }));
    host.lock().unwrap().save_to(document.clone()).unwrap();
    assert_eq!(export(&host), json!({ "done": false }));
    let folder = document.parent().map(PathBuf::from);
    assert_eq!(*chooser.0.lock().unwrap(), [None, folder]);
}

#[test]
fn a_blank_print_is_printed_again_and_never_replaces_a_file() {
    let dir = TempDir::new();
    let path = dir.join("besvarelse.pdf");
    let host = Mutex::new(Host::new(None));
    let revision = host.lock().unwrap().delivery_view().unwrap().revision;

    // Den første er tom (som i WKWebView), den andre har teksten: den andre skrives.
    let second = Printer::new(Some(path.clone()), vec![pdf(2, false), pdf(2, true)]);
    assert_eq!(export(&host, &revision, 2, &second), Ok(json!({ "done": true })));
    assert_eq!(second.printed.load(Ordering::Relaxed), 2);
    assert_eq!(fs::read(&path).unwrap(), pdf(2, true));

    // To tomme utskrifter, feil antall sider eller noe som ikke er en PDF: fila står som før.
    fs::write(&path, b"fra for").unwrap();
    let blank = Printer::new(Some(path.clone()), vec![pdf(2, false)]);
    assert_eq!(export(&host, &revision, 2, &blank), Err("export.pdfIncomplete".into()));
    assert_eq!(blank.printed.load(Ordering::Relaxed), 2, "ett nytt forsøk, ikke flere");
    let short = Printer::new(Some(path.clone()), vec![pdf(1, true)]);
    assert_eq!(export(&host, &revision, 2, &short), Err("export.pdfIncomplete".into()));
    // Bare `%PDF-` først er ikke nok.
    let fake = Printer::new(Some(path.clone()), vec![b"%PDF-1.7 test".to_vec()]);
    assert_eq!(export(&host, &revision, 1, &fake), Err("export.pdfFailed".into()));
    let not_pdf = Printer::new(Some(path.clone()), vec![b"<html>".to_vec()]);
    assert_eq!(export(&host, &revision, 1, &not_pdf), Err("export.pdfFailed".into()));
    assert_eq!(fs::read(&path).unwrap(), b"fra for");
}

#[test]
fn export_pdf_writes_only_to_a_pdf_and_never_over_the_open_document() {
    let dir = TempDir::new();
    let host = Mutex::new(Host::new(None));
    let revision = host.lock().unwrap().delivery_view().unwrap().revision;

    // Uten endelse får fila `.pdf`.
    let bare = Printer::new(Some(dir.join("besvarelse")), vec![pdf(1, true)]);
    assert_eq!(export(&host, &revision, 1, &bare), Ok(json!({ "done": true })));
    assert!(dir.join("besvarelse.pdf").exists());
    assert!(!dir.join("besvarelse").exists());
    let upper = Printer::new(Some(dir.join("store.PDF")), vec![pdf(1, true)]);
    assert_eq!(export(&host, &revision, 1, &upper), Ok(json!({ "done": true })));

    // Velgeren har bare spurt om navnet uten endelse: en PDF som finnes, erstattes ikke.
    fs::write(dir.join("svar.pdf"), b"fra for").unwrap();
    let bare_over = Printer::new(Some(dir.join("svar")), vec![pdf(1, true)]);
    assert_eq!(export(&host, &revision, 1, &bare_over), Err("export.pdfExists".into()));
    assert_eq!(bare_over.printed.load(Ordering::Relaxed), 0);
    assert_eq!(fs::read(dir.join("svar.pdf")).unwrap(), b"fra for");

    // En annen endelse (velgeren i Windows håndhever ikke filtypen) avvises før utskriften.
    let document = dir.join("prøve.setika");
    fs::write(&document, b"dokumentet").unwrap();
    let setika = Printer::new(Some(document.clone()), vec![pdf(1, true)]);
    assert_eq!(export(&host, &revision, 1, &setika), Err("export.pdfNotPdfPath".into()));
    assert_eq!(setika.printed.load(Ordering::Relaxed), 0);
    assert_eq!(fs::read(&document).unwrap(), b"dokumentet");

    // Dokumentet som er åpent, skrives ikke over, heller ikke når det heter `.pdf`.
    let open = dir.join("dokument.pdf");
    host.lock().unwrap().save_to(open.clone()).unwrap();
    let saved = fs::read(&open).unwrap();
    let revision = host.lock().unwrap().delivery_view().unwrap().revision;
    let over = Printer::new(Some(open.clone()), vec![pdf(1, true)]);
    assert_eq!(export(&host, &revision, 1, &over), Err("export.pdfOverDocument".into()));
    assert_eq!(fs::read(&open).unwrap(), saved);
}

#[test]
fn export_pdf_refuses_an_old_view() {
    let dir = TempDir::new();
    let path = dir.join("besvarelse.pdf");
    fs::write(&path, b"fra for").unwrap();
    let host = Mutex::new(Host::new(None));
    let revision = host.lock().unwrap().delivery_view().unwrap().revision;

    let old = Printer::new(Some(path.clone()), vec![pdf(1, true)]);
    assert_eq!(export(&host, "0000000000000000", 1, &old), Err("export.pdfOutdated".into()));

    // En endring mens webviewen skriver ut: PDF-en viser ikke lenger dokumentet.
    let host = std::sync::Arc::new(host);
    let changing = std::sync::Arc::clone(&host);
    let mut during = Printer::new(Some(path.clone()), vec![pdf(1, true)]);
    during.during = Some(Box::new(move || {
        changing.lock().unwrap().delivery_set_log(true);
    }));
    assert_eq!(export(&host, &revision, 1, &during), Err("export.pdfOutdated".into()));
    assert_eq!(fs::read(&path).unwrap(), b"fra for");
}

/// En JPEG på 3 × 2 piksler med tre farger, som base64.
const JPEG: &str = include_str!("../data/side-3x2.jpg.b64");

fn export_pages(
    host: &Mutex<Host>,
    revision: &str,
    images: &[&str],
    chooser: &Printer,
) -> Result<Value, String> {
    let args = json!({ "revision": revision, "images": images });
    call_file(host, "export_pages_pdf", args, chooser).map_err(|e| e.code)
}

#[test]
fn export_pages_pdf_puts_every_image_on_its_own_a4_page() {
    let dir = TempDir::new();
    let path = dir.join("besvarelse.pdf");
    let host = Mutex::new(Host::new(None));
    let revision = host.lock().unwrap().delivery_view().unwrap().revision;
    let chooser = Printer::new(Some(path.clone()), vec![Vec::new()]);
    assert_eq!(
        export_pages(&host, &revision, &[JPEG, JPEG, JPEG], &chooser),
        Ok(json!({ "done": true }))
    );
    assert_eq!(chooser.printed.load(Ordering::Relaxed), 0, "uten utskrift");

    let doc = lopdf::Document::load(&path).unwrap();
    let pages: Vec<_> = doc.get_pages().into_values().collect();
    assert_eq!(pages.len(), 3);
    for page in pages {
        let page = doc.get_dictionary(page).unwrap();
        let size: Vec<f32> = page.get(b"MediaBox").unwrap().as_array().unwrap()[2..]
            .iter()
            .map(|v| v.as_float().unwrap())
            .collect();
        assert!((size[0] - 595.276).abs() < 0.01 && (size[1] - 841.89).abs() < 0.01, "{size:?}");
    }
    let images: Vec<_> = doc
        .objects
        .values()
        .filter_map(|o| o.as_stream().ok())
        .filter(|s| s.dict.get(b"Subtype").and_then(|v| v.as_name()).ok() == Some(b"Image"))
        .collect();
    assert_eq!(images.len(), 3);
    for image in images {
        // Bytene fra nettleseren, ikke dekodet og pakket på nytt.
        assert_eq!(image.dict.get(b"Filter").unwrap().as_name().unwrap(), b"DCTDecode");
        assert!(image.content.starts_with(&[0xff, 0xd8]) && image.content.ends_with(&[0xff, 0xd9]));
        assert_eq!(image.dict.get(b"Width").unwrap().as_i64().unwrap(), 3);
        assert_eq!(image.dict.get(b"Height").unwrap().as_i64().unwrap(), 2);
    }
}

#[test]
fn export_pages_pdf_writes_nothing_on_bad_input() {
    let dir = TempDir::new();
    let path = dir.join("besvarelse.pdf");
    fs::write(&path, b"fra for").unwrap();
    let host = Mutex::new(Host::new(None));
    let revision = host.lock().unwrap().delivery_view().unwrap().revision;
    let chooser = Printer::new(Some(path.clone()), vec![Vec::new()]);
    let refused = |images: &[&str]| export_pages(&host, &revision, images, &chooser);

    assert_eq!(refused(&[]), Err("export.badPageImage".into()));
    assert_eq!(refused(&["ikke base64!"]), Err("export.badBase64".into()));
    // En PNG, og en JPEG kuttet før rammehodet.
    assert_eq!(refused(&[JPEG, "iVBORw0KGgo="]), Err("export.badPageImage".into()));
    assert_eq!(refused(&["/9j/4AAQ"]), Err("export.badPageImage".into()));
    // Et rammehode uten bildedata (E87 (2)), og en JPEG kuttet midt i bildedataene.
    let header = "/9j/4AAQSkZJRgABAQAAAQABAAD/wAARCAACAAMDAREAAhEBAxEB/9k=";
    assert_eq!(refused(&[header]), Err("export.badPageImage".into()));
    assert_eq!(refused(&[&JPEG[..800]]), Err("export.badPageImage".into()));
    // En side grensesnittet ikke fikk tegnet.
    assert_eq!(refused(&[JPEG, ""]), Err("export.blankPage".into()));
    assert_eq!(refused(&[JPEG; 101]), Err("export.pdfTooLarge".into()));
    let huge = "A".repeat(57 << 20);
    assert_eq!(refused(&[&huge]), Err("export.pdfTooLarge".into()));
    assert_eq!(
        export_pages(&host, "0000000000000000", &[JPEG], &chooser),
        Err("export.pdfOutdated".into())
    );
    assert_eq!(fs::read(&path).unwrap(), b"fra for");

    let cancel = Printer::new(None, vec![Vec::new()]);
    assert_eq!(export_pages(&host, &revision, &[JPEG], &cancel), Ok(json!({ "done": false })));
}

#[test]
fn the_delivery_takes_calls_from_every_task_of_the_document_but_not_from_a_replaced_one() {
    let mut host = Host::new(None);
    two_tasks(&mut host);
    let list = host.task_list();
    let (first, second) = (list.tasks[0].id, list.tasks[1].id);
    assert_eq!(list.active, second);
    // Toppteksten gjelder hele dokumentet: også et kall fra oppgaven som ikke er valgt.
    let mut args = header("1", "", "");
    args["task"] = json!(first);
    rpc(&mut host, "delivery_set_header", args);
    let mut args = json!({ "attached": true });
    args["task"] = json!(second);
    rpc(&mut host, "delivery_set_log", args);

    // Et kall som var underveis da dokumentet ble byttet, treffer ikke det nye.
    rpc(&mut host, "new_document", json!({}));
    let mut args = header("2", "", "");
    args["task"] = json!(first);
    assert_eq!(refused(&mut host, "delivery_set_header", args), "task.notActive");
    let mut args = json!({ "attached": false });
    args["task"] = json!(second);
    assert_eq!(refused(&mut host, "delivery_set_log", args), "task.notActive");
    let v = view(&mut host);
    assert_eq!((v.header.candidate.as_str(), v.cas_log_attached), ("", false));
}

#[test]
fn attachments_are_live_and_belong_to_the_saved_task() {
    let dir = TempDir::new();
    let mut h = Host::new(None);
    assert!(view(&mut h).tasks[0].sheet.is_none());
    rpc(&mut h, "answer_attachments", json!({"sheet":true,"python":true}));
    rpc(&mut h, "sheet_set", json!({"cell":"C7","text":"=2+3"}));
    h.session.sheet_bold("A1", true).unwrap();
    h.session.python_set_code(None, "print(42)".into()).unwrap();
    rpc(&mut h, "task_add", json!({}));
    h.session.python_set_code(None, "print(20)".into()).unwrap();
    let path = dir.join("vedlegg.setika");
    h.save_to(path.clone()).unwrap();
    let mut restored = Host::new(None);
    restored.open(path).unwrap();
    let v = view(&mut restored);
    let python = v.tasks[0].python.as_ref().unwrap();
    assert_eq!((python.len(), python[0].code.as_str()), (1, "print(42)"));
    assert_eq!(v.tasks[0].sheet.as_ref().unwrap().len(), 1);
    let cell = &v.tasks[0].sheet.as_ref().unwrap()[0];
    assert_eq!((cell.row, cell.col, cell.text.as_str()), (6, 2, "5"));
    assert!(v.tasks[1].sheet.is_none() && v.tasks[1].python.is_none());
}

#[test]
fn space_figure_only_draws_the_included_section_even_when_parked() {
    let mut h = Host::new(None);
    h.session.set_surface(setika_api::SurfaceKind::Space);
    for line in ["a)", "A := (1,2,3)", "B := (2,3,4)", "b)", "C := (0,0,1)"] {
        put(&mut h.session, line);
    }
    rpc(
        &mut h,
        "cas_include",
        json!({"row":3,"input":"B := (2,3,4)","included":false,"surface":"space"}),
    );
    let before = view(&mut h).revision;
    let camera =
        setika_api::OrbitState { azimuth: 1.0, elevation: 0.25, half: 4., center: [1., 2., 3.] };
    let generation = h.session.view_state().generation;
    assert!(
        h.session
            .set_view_state(setika_api::ViewUpdate {
                generation,
                camera: Some(camera),
                ..Default::default()
            })
            .accepted
    );
    assert_ne!(before, view(&mut h).revision);
    rpc(&mut h, "task_add", json!({}));
    let v = view(&mut h);
    let first = &v.tasks[0];
    assert_eq!(first.camera, Some(camera));
    assert_ne!(v.tasks[1].camera, first.camera);
    assert!(first.sections[0].space_figure);
    let scene = rpc(
        &mut h,
        "answer_scene",
        json!({"source":first.source,"letter":"a","view":{"min":[-5,-5,-5],"max":[5,5,5]}}),
    );
    let objects: Vec<_> =
        scene["items"].as_array().unwrap().iter().filter_map(|i| i["object"].as_u64()).collect();
    let a = first.sections[0].rows[0].row.object.unwrap();
    assert!(!objects.is_empty() && objects.iter().all(|id| *id == a), "{objects:?}");
}

#[test]
fn exam_pdf_export_and_cancel_are_logged_without_ending_the_exam() {
    let dir = TempDir::new();
    let host = Mutex::new(Host::with_exam(Some(dir.join("data")), true));
    host.lock().unwrap().start_exam_as(true, None, "1234 / 5", 0).unwrap();
    let revision = host.lock().unwrap().delivery_view().unwrap().revision;
    let path = dir.join("eksamen.pdf");
    let cancel = Printer::new(None, vec![]);
    assert_eq!(export(&host, &revision, 1, &cancel), Ok(json!({"done":false})));
    // Kandidatnummeret står først i navnet, med tegn et filnavn ikke tåler byttet ut (KR10).
    assert!(cancel.suggested.lock().unwrap().starts_with("1234___5-"), "{:?}", cancel.suggested);
    assert_eq!(cancel.printed.load(Ordering::Relaxed), 0);
    let printer = Printer::new(Some(path.clone()), vec![pdf(1, true)]);
    assert_eq!(export(&host, &revision, 1, &printer), Ok(json!({"done":true})));
    assert_eq!(fs::read(path).unwrap(), pdf(1, true));
    assert!(host.lock().unwrap().exam_active());
    call(&mut host.lock().unwrap(), "exam_end", json!({})).unwrap();
    let log = host.lock().unwrap().exam_log().unwrap();
    assert_eq!(log.matches("Filvelger åpnet").count(), 2, "{log}");
    assert_eq!(log.matches("Filvelger lukket").count(), 2, "{log}");
}

/// D352: i eksamensmodus og i en eksamensprofil leveres ingen besvarelse uten kandidatnummer,
/// verken som utskrift (appen) eller som sidebilder (webappen i SEB). Velgeren vises ikke.
#[test]
fn exam_and_profile_refuse_a_pdf_without_candidate_number() {
    let dir = TempDir::new();
    // Eksamen starter bare med kandidatnummer (D352), så nummeret står først i filnavnet.
    let exam = Mutex::new(Host::with_exam(Some(dir.join("data")), true));
    exam.lock().unwrap().start_exam(false, 0).unwrap();
    let revision = exam.lock().unwrap().delivery_view().unwrap().revision;
    let printer = Printer::new(Some(dir.join("e.pdf")), vec![pdf(1, true)]);
    assert_eq!(export_pages(&exam, &revision, &[JPEG], &printer), Ok(json!({"done":true})));
    assert!(printer.suggested.lock().unwrap().starts_with("1001-"));
    // Profilen ber om nummeret etter oppstart; før det avvises PDF-en.
    let profiled = Mutex::new(Host::with_exam(None, true));
    profiled.lock().unwrap().set_exam_profile("matematikk").unwrap();
    {
        let host = &profiled;
        let revision = host.lock().unwrap().delivery_view().unwrap().revision;
        let printer = Printer::new(Some(dir.join("x.pdf")), vec![pdf(1, true)]);
        assert_eq!(export(host, &revision, 1, &printer), Err("exam.noCandidate".into()));
        assert_eq!(
            export_pages(host, &revision, &[JPEG], &printer),
            Err("exam.noCandidate".into())
        );
        assert!(printer.suggested.lock().unwrap().is_empty(), "ingen velger");
        let header = setika_api::HeaderDto { candidate: "77".into(), ..Default::default() };
        host.lock().unwrap().delivery_set_header(&header).unwrap();
        let revision = host.lock().unwrap().delivery_view().unwrap().revision;
        assert_eq!(export_pages(host, &revision, &[JPEG], &printer), Ok(json!({"done":true})));
        assert!(printer.suggested.lock().unwrap().starts_with("77-"));
    }
    // Utenfor eksamen er levering uten kandidatnummer som før.
    let free = Mutex::new(Host::new(None));
    let revision = free.lock().unwrap().delivery_view().unwrap().revision;
    let printer = Printer::new(Some(dir.join("y.pdf")), vec![pdf(1, true)]);
    assert_eq!(export(&free, &revision, 1, &printer), Ok(json!({"done":true})));
}

#[test]
fn rename_groups_both_logs_sheet_and_answer_in_one_step() {
    use setika_api::SurfaceKind;
    let mut h = Host::new(None);
    put(&mut h.session, "c)");
    put(&mut h.session, "a)");
    h.session.set_surface(SurfaceKind::Space);
    put(&mut h.session, "c)");
    h.session.set_surface(SurfaceKind::Plane);
    rpc(&mut h, "sheet_style", json!({"range":"A3","property":"marker","value":"c"}));
    h.session.answer_set(Some("c"), "tekst".into()).unwrap();
    let rename = |h: &mut Host, to: &str| {
        rpc(h, "sheet_style", json!({"range":"c","property":"rename","value":to}))
    };
    assert!(rename(&mut h, "b")["error"].is_null());
    let groups = h.session.subtasks().groups;
    assert_eq!(groups.iter().filter_map(|g| g.letter.as_deref()).collect::<Vec<_>>(), ["a", "b"]);
    assert_eq!(h.session.answer_view().sections[1].answer, "tekst");
    assert_eq!(h.session.sheet_view(0, 4, 0, 2).markers, [(2, "b".to_string())]);
    h.session.answer_set(Some("b"), "etter endring".into()).unwrap();
    assert!(h.session.undo());
    assert_eq!(h.session.answer_view().sections[1].answer, "etter endring");
    for kind in SurfaceKind::ALL {
        assert_eq!(h.session.construction_of(kind).rows()[0].input, "c)");
    }
    assert!(h.session.redo());
    assert!(h.session.undo());
    h.session.answer_set(Some("a"), "behold".into()).unwrap();
    assert_eq!(rename(&mut h, "a")["error"]["code"], "answer.mergeConflict");
}

#[test]
fn formatted_sheet_and_charts_survive_reopening() {
    let dir = TempDir::new();
    let mut h = Host::new(None);
    rpc(&mut h, "answer_attachments", json!({"sheet":true}));
    h.session
        .sheet_paste("A1", "Gruppe\tAntall\tAndre\nA\t1000\t2\nB\t2000\t3\nC\t=25/100")
        .unwrap();
    for (range, property, value) in [
        ("A2", "marker", "b"),
        ("B2", "thousands", "1"),
        ("B2", "background", "#bafaf0"),
        ("B2", "border", "1"),
        ("B4", "percent", "1"),
        ("B4", "decimals", "2"),
    ] {
        assert!(
            rpc(&mut h, "sheet_style", json!({ "range":range,"property":property,"value":value }))
                ["error"]
                .is_null()
        );
    }
    for &kind in setika_api::SHEET_CHART_TYPES {
        if kind == "histogram" {
            continue;
        }
        let range = if matches!(kind, "column" | "pie") { "A1:B3" } else { "A1:C3" };
        assert!(
            rpc(
                &mut h,
                "sheet_chart",
                json!({"kind":kind,"range":range,"x":"X","y":"Y","title":"T",
                    "showValues":false,"frequency":false,"valueNote":""})
            )["error"]
                .is_null()
        );
    }
    let path = dir.join("diagram.setika");
    h.save_to(path.clone()).unwrap();
    let mut other = Host::new(None);
    other.open(path).unwrap();
    let task = &view(&mut other).tasks[0];
    assert_eq!(task.charts.len(), 5);
    assert_eq!(task.markers, [(1, "b".to_string())]);
    assert_eq!(task.charts[1].series, ["Antall", "Andre"]);
    let cells = task.sheet.as_ref().unwrap();
    let cell = cells.iter().find(|c| c.row == 1 && c.col == 1).unwrap();
    assert_eq!(cell.text, "1 000");
    assert!(cell.border && cell.background == Some(0xbafaf0));
    let percent = cells.iter().find(|c| c.row == 3 && c.col == 1).unwrap();
    assert_eq!(percent.formula.as_deref(), Some("=25/100"));
    assert_eq!(percent.text, "25.00%");
}

#[test]
fn d341_the_answer_edits_any_task_by_its_source() {
    let mut host = Host::new(None);
    two_tasks(&mut host);
    let first = host.task_list().tasks[0].id;
    let second = host.task_list().active;
    assert_ne!(first, second);
    // Besvarelsen viser alle oppgavene; et svar i en annen oppgave enn den valgte havner der.
    rpc(&mut host, "answer_set", json!({ "source": first, "letter": "b", "text": "To." }));
    let chosen = json!({ "xmin": -1.0, "xmax": 3.0, "ymin": -1.0, "ymax": 2.0 });
    rpc(
        &mut host,
        "answer_set_figure",
        json!({ "source": first, "letter": "a", "bounds": chosen }),
    );
    rpc(&mut host, "answer_attachments", json!({ "source": first, "sheet": true }));
    assert_eq!(host.task_list().active, second, "redigeringen bytter ikke oppgave");
    let v = view(&mut host);
    assert_eq!(v.tasks[0].sections[2].answer, "To.");
    assert!(v.tasks[0].attach_sheet && !v.tasks[1].attach_sheet);
    assert!(v.tasks[1].sections[0].answer.is_empty());
    let figure = json!({ "source": first, "letter": "a", "widthPx": 340.0, "heightPx": 255.0 });
    assert_eq!(rpc(&mut host, "answer_figure", figure)["adjusted"], true);
    let unknown =
        call(&mut host, "answer_set", json!({ "source": 999, "letter": "a", "text": "x" }));
    assert_eq!(unknown.unwrap_err().code, "task.notFound");
}

#[test]
fn d343_a_program_without_a_letter_comes_first_under_the_task() {
    let mut host = Host::new(None);
    for text in ["a)", "x + 1"] {
        put(&mut host.session, text);
    }
    rpc(&mut host, "python_set_code", json!({ "letter": "a", "text": "print(1)" }));
    rpc(&mut host, "python_set_code", json!({ "text": "print(0)" }));
    rpc(&mut host, "answer_attachments", json!({ "python": true }));
    let v = view(&mut host);
    let python = v.tasks[0].python.as_ref().unwrap();
    let letters: Vec<_> = python.iter().map(|p| p.letter.as_deref()).collect();
    assert_eq!(letters, [None, Some("a")]);
    assert!(v.tasks[0].has_python && !v.tasks[0].has_sheet);
}

#[test]
fn d347_only_the_letters_with_a_marker_are_sections() {
    let mut host = Host::new(None);
    for text in ["d)", "x + 1", "b)", "2 + 2"] {
        put(&mut host.session, text);
    }
    let v = view(&mut host);
    let letters: Vec<_> = v.tasks[0].sections.iter().map(|s| s.letter.as_deref()).collect();
    // Etter bokstav, og a) og c), som eleven har gjort på papir, nevnes ikke.
    assert_eq!(letters, [Some("b"), Some("d")]);
}

#[test]
fn q28_a_regression_row_has_no_coefficient_of_determination() {
    let mut host = Host::new(None);
    for text in ["a)", "f(x) := RegLin({(1, 2), (2, 4), (3, 7)})"] {
        put(&mut host.session, text);
    }
    let v = view(&mut host);
    let row = &v.tasks[0].sections[0].rows[0].row;
    let shown = row.output.as_ref().map(|o| format!("{} {}", o.text, o.latex)).unwrap();
    assert!(!shown.contains("R²") && !shown.contains("R^2") && !shown.contains("R2"), "{shown}");
    let figure = v.tasks[0].sections[0].figure.as_deref().unwrap();
    assert!(!figure.contains("R²"), "R² står ikke i figuren heller");
}

/// En PNG på 1 × 1 piksel, bare hodet; det er alt som leses av den.
const PNG: &str = "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAA=";

#[test]
fn d341_an_image_post_is_kept_shown_renamed_and_deleted() {
    let dir = TempDir::new();
    let mut host = Host::new(None);
    for text in ["a)", "x + 1"] {
        put(&mut host.session, text);
    }
    let add = json!({ "letter": "d", "base64": PNG, "alt": "Grafikkfeltet" });
    let id = rpc(&mut host, "answer_add_image", add)["id"].as_str().unwrap().to_owned();
    let plain = json!({ "letter": null, "base64": PNG, "alt": "Uten deloppgave" });
    rpc(&mut host, "answer_add_image", plain);
    // Et bilde gjør bokstaven til en deloppgave, som et Python-program (D347: bare merkede).
    let v = view(&mut host);
    let letters: Vec<_> = v.tasks[0].sections.iter().map(|s| s.letter.as_deref()).collect();
    assert_eq!(letters, [Some("a"), Some("d")]);
    assert_eq!(v.tasks[0].sections[1].images[0].alt, "Grafikkfeltet");
    assert_eq!(v.tasks[0].images[0].alt, "Uten deloppgave", "under oppgaveoverskriften");
    let got = rpc(&mut host, "answer_image", json!({ "letter": "d", "id": id }));
    assert_eq!(got["base64"], PNG);
    let refused = call(&mut host, "answer_add_image", json!({ "letter": "d", "base64": "aGVp" }));
    assert_eq!(refused.unwrap_err().code, "answer.imageNotPng");

    // Lagret og åpnet igjen.
    let path = dir.0.join("bilder.setika");
    host.save_to(path.clone()).unwrap();
    let mut opened = Host::new(None);
    opened.open(path).unwrap();
    assert_eq!(view(&mut opened).tasks[0].sections[1].images.len(), 1);

    // Ny bokstav på deloppgaven: bildet følger med.
    let rename = json!({ "range": "d", "property": "rename", "value": "e" });
    rpc(&mut opened, "sheet_style", rename);
    let v = view(&mut opened);
    assert_eq!(v.tasks[0].sections.last().unwrap().letter.as_deref(), Some("e"));
    assert_eq!(v.tasks[0].sections.last().unwrap().images.len(), 1);

    rpc(&mut opened, "answer_delete_image", json!({ "letter": "e", "id": id }));
    let v = view(&mut opened);
    assert!(v.tasks[0].sections.iter().all(|s| s.letter.as_deref() != Some("e")));
}

/// En annen PNG på 1 × 1 piksel: samme hode med en ekstra byte, så avtrykket er et annet.
const PNG2: &str = "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAA";

#[test]
fn d341_an_image_without_a_letter_stands_once() {
    let mut host = Host::new(None);
    // Delen uten bokstav har en rad, så den står med i besvarelsen.
    for text in ["x + 1", "a)", "x + 2"] {
        put(&mut host.session, text);
    }
    rpc(&mut host, "answer_add_image", json!({ "letter": null, "base64": PNG }));
    let v = view(&mut host);
    assert_eq!(v.tasks[0].images.len(), 1, "under oppgaveoverskriften");
    let in_sections: usize = v.tasks[0].sections.iter().map(|s| s.images.len()).sum();
    assert_eq!(in_sections, 0, "ikke i en deloppgave i tillegg");
}

#[test]
fn d341_equal_images_are_separate_posts_also_after_opening() {
    let dir = TempDir::new();
    let mut host = Host::new(None);
    put(&mut host.session, "a)");
    let add = || json!({ "letter": "a", "base64": PNG, "alt": "" });
    let first = rpc(&mut host, "answer_add_image", add())["id"].as_str().unwrap().to_owned();
    let second = rpc(&mut host, "answer_add_image", add())["id"].as_str().unwrap().to_owned();
    assert_ne!(first, second);
    rpc(&mut host, "answer_delete_image", json!({ "letter": "a", "id": second }));
    let ids: Vec<_> =
        view(&mut host).tasks[0].sections[0].images.iter().map(|i| i.id.clone()).collect();
    assert_eq!(ids, std::slice::from_ref(&first), "sletting tar posten som ble valgt");
    rpc(&mut host, "answer_add_image", add());
    let path = dir.0.join("like.setika");
    host.save_to(path.clone()).unwrap();
    let mut opened = Host::new(None);
    opened.open(path).unwrap();
    let ids: Vec<_> =
        view(&mut opened).tasks[0].sections[0].images.iter().map(|i| i.id.clone()).collect();
    assert_eq!(ids.len(), 2);
    assert_ne!(ids[0], ids[1]);
    rpc(&mut opened, "answer_delete_image", json!({ "letter": "a", "id": ids[1] }));
    assert_eq!(view(&mut opened).tasks[0].sections[0].images.len(), 1);
}

#[test]
fn d341_renaming_onto_a_letter_with_images_is_refused_and_undo_keeps_them() {
    let mut host = Host::new(None);
    for text in ["a)", "x + 1", "c)", "x + 2"] {
        put(&mut host.session, text);
    }
    rpc(&mut host, "answer_add_image", json!({ "letter": "a", "base64": PNG }));
    rpc(&mut host, "answer_add_image", json!({ "letter": "b", "base64": PNG2 }));
    // Navnebytte til en bokstav som har bilder, avvises før noe flyttes.
    let rename = |from: &str, to: &str| json!({ "range": from, "property": "rename", "value": to });
    let refused = rpc(&mut host, "sheet_style", rename("a", "b"));
    assert_eq!(refused["error"]["code"], "answer.imagesMergeConflict");
    let v = view(&mut host);
    let a = v.tasks[0].sections.iter().find(|s| s.letter.as_deref() == Some("a")).unwrap();
    assert_eq!(a.images.len(), 1);
    assert_eq!(a.rows.len(), 1, "radene står under a)");

    // a) til d), så får a) et nytt bilde. Angre ville flyttet radene tilbake til a) og latt bildet
    // fra før stå igjen under d); angre avvises, og radene og bildet står sammen.
    rpc(&mut host, "sheet_style", rename("a", "d"));
    rpc(&mut host, "answer_add_image", json!({ "letter": "a", "base64": PNG2 }));
    rpc(&mut host, "undo", json!({}));
    let v = view(&mut host);
    let d = v.tasks[0].sections.iter().find(|s| s.letter.as_deref() == Some("d")).unwrap();
    assert_eq!((d.rows.len(), d.images.len()), (1, 1), "{v:?}");
}

#[test]
fn d341_an_image_is_refused_when_the_file_would_be_too_large() {
    let mut host = Host::new(None);
    // Fem deloppgaver med bilder like under grensen per deloppgave fyller nesten hele fila.
    let png = |bytes: usize| format!("{PNG2}{}", "AAAA".repeat((bytes - 30) / 3));
    let near_full = png(setika_doc::MAX_PYTHON_IMAGE_BYTES - 1024);
    for letter in ["a", "b", "c", "d", "e"] {
        rpc(&mut host, "answer_add_image", json!({ "letter": letter, "base64": near_full }));
    }
    // Det sjette går under grensen per deloppgave, men fila ville blitt for stor til å lagres.
    let more = json!({ "letter": "f", "base64": png(1 << 20) });
    let err = call(&mut host, "answer_add_image", more).unwrap_err();
    assert_eq!(err.code, "answer.fileFull");
}

#[test]
fn d341_the_part_without_a_letter_has_its_own_text_answer() {
    let dir = TempDir::new();
    let mut host = Host::new(None);
    // En oppgave uten merker er hele delen uten bokstav; den har tekstsvar også uten rader.
    let v = view(&mut host);
    let first = &v.tasks[0].sections;
    assert_eq!(first.len(), 1);
    assert_eq!((first[0].letter.as_deref(), first[0].answer.as_str()), (None, ""));
    assert!(!first[0].missing, "delen uten bokstav mangler aldri svar");
    rpc(&mut host, "answer_set", json!({ "letter": null, "text": "Svaret er \\(x=2\\)." }));
    assert!(host.task_list().tasks[0].missing.is_empty());

    // Med merker og uten rader før a) står svaret likevel øverst, og ikke som «svar uten merke».
    for text in ["a)", "x + 1"] {
        put(&mut host.session, text);
    }
    let v = view(&mut host);
    let letters: Vec<_> = v.tasks[0].sections.iter().map(|s| s.letter.as_deref()).collect();
    assert_eq!(letters, [None, Some("a")]);
    assert_eq!(v.tasks[0].sections[0].answer, "Svaret er \\(x=2\\).");
    assert!(v.tasks[0].orphans.is_empty());

    // Lagret og åpnet igjen.
    let path = dir.0.join("uten-bokstav.setika");
    host.save_to(path.clone()).unwrap();
    let mut opened = Host::new(None);
    opened.open(path).unwrap();
    assert_eq!(view(&mut opened).tasks[0].sections[0].answer, "Svaret er \\(x=2\\).");

    // Tømt svar: delen forsvinner når oppgaven har merker og ingen rader før det første.
    rpc(&mut opened, "answer_set", json!({ "letter": null, "text": "" }));
    let v = view(&mut opened);
    assert_eq!(v.tasks[0].sections[0].letter.as_deref(), Some("a"));
}

/// #132: besvarelsen får skrivemåtene arket velger mellom og kolonnebredden eleven har i arket, så
/// cellen vises som i arket (`275431.6` står som `275432` i standardbredden, ikke `2.75·10^5`).
#[test]
fn the_sheet_in_the_delivery_has_the_texts_and_the_width_the_sheet_fits_with() {
    let mut host = Host::new(None);
    rpc(&mut host, "answer_attachments", json!({ "sheet": true }));
    for (cell, text) in [("A1", "275431.6"), ("B1", "Kroner"), ("C1", "=1/0"), ("D1", "4%")] {
        rpc(&mut host, "sheet_set", json!({ "cell": cell, "text": text }));
    }
    rpc(&mut host, "sheet_column_width", json!({ "col": 1, "width": 140 }));
    let v = view(&mut host);
    let cells = v.tasks[0].sheet.clone().unwrap();
    let at = |col: u16| cells.iter().find(|c| c.col == col).unwrap();
    assert_eq!(at(0).fits[..3], ["275431.6", "275432", "2.75·10^5"]);
    assert_eq!((at(0).width, at(1).width), (None, Some(140)));
    // Tekst og feil har ingen skrivemåter å velge mellom; et tall med én har den (`###` når
    // den ikke får plass, som i arket).
    assert!(at(1).fits.is_empty() && at(2).fits.is_empty());
    assert_eq!(at(3).fits, [at(3).text.clone()]);
    assert_eq!(at(1).text, "Kroner");
}
