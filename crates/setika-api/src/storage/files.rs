//! Filkommandoene: de som kan vise en filvelger. Hver står én gang i tabellen her, med hva den
//! gjør med filen og hvem som utfører den. Listen skallet og grensesnittet ruter etter
//! ([`FILE_COMMANDS`]) og eksamensreglene (se [`crate::exam_policy`]) leses derfra.

use std::path::{Path, PathBuf};
use std::sync::Mutex;

use serde::{Deserialize, Serialize};
use serde_json::Value;
use setika_expr::{Message, msg};

use crate::Host;
use crate::custom_tools;
use crate::custom_tools::ToolImport;
use crate::exam_policy::Access::{self, Reads, Writes};
use crate::panels::python;
use crate::panels::python::PythonOpened;
use crate::panels::sheet;
use crate::panels::sheet::files::CsvImport;
use crate::render::animate;
use crate::render::export;
use crate::rpc::{FileChooser, lock};
use crate::wire::{arguments, reply};

type Run = fn(&Mutex<Host>, &str, Value, &dyn FileChooser) -> Result<Value, Message>;

struct FileSpec {
    name: &'static str,
    access: Access,
    run: Run,
}

/// En rad i [`FILES`]: `run` gir svaret som `$reply`, så kompilatoren sjekker typen, og
/// kontrakttesten at den er typen `tests/contract/signatures.rs` oppgir for grensesnittet.
macro_rules! file {
    ($name:literal, $access:expr, $run:expr => $reply:ty) => {
        FileSpec {
            name: $name,
            access: $access,
            run: |host, command, args, chooser| {
                reply::<$reply>(($run)(host, command, args, chooser)?)
            },
        }
    };
}

const FILES: [FileSpec; 20] = [
    file!("anim_save", Writes, |host, _, _, chooser| animate::save(host, chooser) => Done),
    file!("customtool_export", Writes, custom_tools::export_file => Done),
    file!("customtool_import", Reads, custom_tools::import_file => ToolImport),
    file!("save", Writes, save => Done),
    file!("open", Reads, open => Done),
    file!("export_svg", Writes, export::call_file => Done),
    file!("export_graphic_pdf", Writes, export::call_file => Done),
    file!("export_png", Writes, export::call_file => Done),
    file!("export_markdown", Writes, export::call_file => Done),
    file!("export_csv", Writes, export::call_file => Done),
    file!("exam_save_log", Writes, export::call_file => Done),
    file!("export_protocol", Writes, export::call_file => Done),
    // Utskriften gjør skallet (`FileChooser::print_pdf`); her er reglene og skrivingen.
    file!("export_pdf", Writes, export_pdf => Done),
    // Uten utskrift (Safe Exam Browser): grensesnittet sender sidene som bilder.
    file!("export_pages_pdf", Writes, export_pages_pdf => Done),
    file!("sheet_import_csv", Reads, sheet::files::import_file => CsvImport),
    file!("sheet_export_xlsx", Writes, sheet::files::export_xlsx => CsvImport),
    file!("sheet_export_csv", Writes, sheet::files::export_csv => Done),
    file!("python_open_file", Reads, python::open_file => PythonOpened),
    file!("python_export_file", Writes, python::export_file => Done),
    file!("python_save_bytes", Writes, python::save_bytes => Done),
];

/// Kommandoene som kan vise en filvelger og derfor må kjøres med [`crate::rpc::call_file`].
pub const FILE_COMMANDS: [&str; FILES.len()] = {
    let mut names = [""; FILES.len()];
    let mut at = 0;
    while at < FILES.len() {
        names[at] = FILES[at].name;
        at += 1;
    }
    names
};

fn find(command: &str) -> Option<&'static FileSpec> {
    FILES.iter().find(|f| f.name == command)
}

/// Leser filkommandoen en fil brukeren velger? Webappen må vise filvelgeren før kallet sendes
/// (`FILE_READS` i `ui/src/generated/contract.ts`).
pub fn reads_file(command: &str) -> bool {
    matches!(access(command), Some(Reads))
}

/// Hva filkommandoen gjør med filen, `None` for en som ikke står i tabellen.
pub(crate) fn access(command: &str) -> Option<Access> {
    find(command).map(|f| f.access)
}

/// Utfør en filkommando.
pub(crate) fn run(
    host: &Mutex<Host>,
    command: &str,
    args: Value,
    chooser: &dyn FileChooser,
) -> Result<Value, Message> {
    let spec = find(command).ok_or_else(|| msg!("rpc.unknownFileCommand", name = command))?;
    (spec.run)(host, command, args, chooser)
}

/// Svaret på en filkommando.
#[derive(Debug, Clone, Copy, Serialize)]
pub struct Done {
    /// `false` når brukeren avbrøt filvelgeren.
    pub done: bool,
}

pub(crate) fn done(done: bool) -> Result<Done, Message> {
    Ok(Done { done })
}

#[derive(Deserialize, Default)]
#[serde(default, rename_all = "camelCase")]
struct Save {
    /// «Lagre som»: spør om filen selv om dokumentet har en.
    save_as: bool,
}

fn save(
    host: &Mutex<Host>,
    _: &str,
    args: Value,
    chooser: &dyn FileChooser,
) -> Result<Done, Message> {
    let a: Save = arguments(args)?;
    let (known, folder, suggested, document) = {
        let host = lock(host);
        let known = host.path().map(PathBuf::from);
        (known, host.save_dialog_dir(), host.suggested_file_name(), host.whole_document())
    };
    let path = match known.filter(|_| !a.save_as) {
        Some(path) => path,
        None => match chooser.save_path_in(folder.as_deref(), &suggested) {
            Some(path) => path,
            None => return done(false),
        },
    };
    let mut host = lock(host);
    host.same_whole_document(document)?;
    host.save_to(path)?;
    done(true)
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct Open {
    /// En fil fra listen over nylig brukte; uten den vises filvelgeren.
    path: Option<String>,
}

fn open(
    host: &Mutex<Host>,
    _: &str,
    args: Value,
    chooser: &dyn FileChooser,
) -> Result<Done, Message> {
    let a: Open = arguments(args)?;
    let path = match a.path {
        Some(path) => lock(host).recent_path(&path).ok_or_else(|| msg!("file.notRecent"))?,
        None => match chooser.open_path() {
            Some(path) => path,
            None => return done(false),
        },
    };
    lock(host).open(path)?;
    done(true)
}

#[derive(Deserialize)]
struct Pdf {
    /// Revisjonen i besvarelsen grensesnittet viser (`delivery_view`).
    revision: String,
    /// Sidene grensesnittet delte besvarelsen i; PDF-en må ha like mange.
    pages: usize,
}

/// Er dokumentet det samme som da visningen med `revision` ble laget? Webviewen skriver ut det den
/// viser, så en endring etterpå ville ikke kommet med.
fn same_delivery(host: &Mutex<Host>, revision: &str) -> Result<(), Message> {
    if lock(host).delivery_revision() == revision {
        Ok(())
    } else {
        Err(msg!("export.pdfOutdated"))
    }
}

/// Besvarelsen som PDF (docs/besvarelse.md, fase 4). Webviewen skriver ut
/// (`FileChooser::print_pdf`); filen skrives her, og bare når utskriften har sidene grensesnittet
/// delte i og tekst på hver av dem (`check_pdf`), så en tom eller feilet utskrift aldri erstatter en
/// fil som fantes. Låsen holdes ikke mens filvelgeren og utskriften pågår.
fn export_pdf(
    host: &Mutex<Host>,
    _: &str,
    args: Value,
    chooser: &dyn FileChooser,
) -> Result<Done, Message> {
    let a: Pdf = arguments(args)?;
    same_delivery(host, &a.revision)?;
    let Some(path) = choose_pdf(host, chooser)? else {
        return done(false);
    };
    same_delivery(host, &a.revision)?;
    // Den første utskriften i en økt ble tom i WKWebView (docs/besvarelse.md, fase 4); en utskrift
    // som ikke består sjekken, kastes og tas én gang til.
    let mut retried = false;
    let bytes = loop {
        let bytes = chooser.print_pdf()?;
        same_delivery(host, &a.revision)?;
        match check_pdf(&bytes, a.pages) {
            Ok(()) => break bytes,
            Err(_) if !retried => retried = true,
            Err(e) => return Err(e),
        }
    };
    crate::storage::appdata::write(&path, &bytes)?;
    done(true)
}

/// Filen PDF-en skrives til, valgt av brukeren; `None` når velgeren avbrytes. Den starter i mappen
/// dokumentet ligger i. I eksamensmodus og en eksamensprofil står kandidatnummeret først i navnet,
/// og uten kandidatnummer avvises leveringen før velgeren vises (D352, KR10).
fn choose_pdf(host: &Mutex<Host>, chooser: &dyn FileChooser) -> Result<Option<PathBuf>, Message> {
    let (name, document) = {
        let host = lock(host);
        let name = host.document_state().name.unwrap_or_else(|| host.untitled());
        let name = match host.require_candidate()? {
            Some(candidate) => format!("{candidate}-{name}"),
            None => name,
        };
        (name, host.path().map(PathBuf::from))
    };
    let dir = document.as_deref().and_then(Path::parent);
    chooser
        .save_path_in(dir, &format!("{name}.pdf"))
        .map(|path| pdf_target(path, document.as_deref()))
        .transpose()
}

#[derive(Deserialize)]
struct PagesPdf {
    revision: String,
    /// Sidene som JPEG i base64, i rekkefølge.
    images: Vec<String>,
}

/// Besvarelsen som PDF uten utskrift (webappen i Safe Exam Browser, docs/webapp.md): grensesnittet
/// gjør sidene om til bilder, og filen lages her. PDF-en er bare bilder, uten tekst.
fn export_pages_pdf(
    host: &Mutex<Host>,
    _: &str,
    args: Value,
    chooser: &dyn FileChooser,
) -> Result<Done, Message> {
    let a: PagesPdf = arguments(args)?;
    same_delivery(host, &a.revision)?;
    let bytes = export::pages_pdf(&a.images)?;
    let Some(path) = choose_pdf(host, chooser)? else {
        return done(false);
    };
    same_delivery(host, &a.revision)?;
    crate::storage::appdata::write(&path, &bytes)?;
    done(true)
}

/// Er det samme fila, selv om stien er skrevet på en annen måte (relativ, lenke, store og små
/// bokstaver)? Finnes ikke begge, sammenlignes stiene som de er.
pub fn same_file(a: &Path, b: &Path) -> bool {
    #[cfg(unix)]
    if let (Ok(a), Ok(b)) = (a.metadata(), b.metadata()) {
        use std::os::unix::fs::MetadataExt;
        return (a.dev(), a.ino()) == (b.dev(), b.ino());
    }
    match (a.canonicalize(), b.canonicalize()) {
        (Ok(a), Ok(b)) => a == b,
        _ => a == b,
    }
}

/// Stien PDF-en skrives til: med endelsen `.pdf` lagt til når den mangler. En annen endelse, eller
/// dokumentet som er åpent, avvises (velgeren i Windows håndhever ikke filtypen). Er endelsen lagt
/// til her, har velgeren ikke spurt om å erstatte fila med det navnet (GTK på Linux spør bare om
/// navnet slik det ble skrevet), så en som finnes, avvises også.
fn pdf_target(path: PathBuf, document: Option<&Path>) -> Result<PathBuf, Message> {
    let added = path.extension().is_none();
    let path = match path.extension() {
        None => path.with_extension("pdf"),
        Some(ext) if ext.eq_ignore_ascii_case("pdf") => path,
        Some(_) => return Err(msg!("export.pdfNotPdfPath")),
    };
    if document.is_some_and(|document| same_file(&path, document)) {
        return Err(msg!("export.pdfOverDocument"));
    }
    if added && path.exists() {
        let name = path.file_name().unwrap_or_default().to_string_lossy().into_owned();
        return Err(msg!("export.pdfExists", name = name));
    }
    Ok(path)
}

/// Er `bytes` en PDF med `pages` sider og skrift på hver side? Toppteksten står på hver side, så en
/// side uten skrift er tom (det WKWebView ga første gang).
pub(crate) fn check_pdf(bytes: &[u8], pages: usize) -> Result<(), Message> {
    let doc = lopdf::Document::load_mem(bytes)
        .map_err(|e| msg!("export.pdfFailed", text = e.to_string()))?;
    let printed = doc.get_pages();
    let empty = printed
        .values()
        .filter(|&&page| doc.get_page_fonts(page).map_or(true, |fonts| fonts.is_empty()))
        .count();
    if printed.len() != pages || empty > 0 {
        return Err(msg!(
            "export.pdfIncomplete",
            pages = pages,
            printed = printed.len(),
            empty = empty
        ));
    }
    Ok(())
}
