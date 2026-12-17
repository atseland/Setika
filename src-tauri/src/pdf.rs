//! Besvarelsen som PDF (docs/besvarelse.md, fase 0 og 4): webviewen skriver ut det grensesnittet
//! viser, med utskriftsarket, til en fil uten dialog. Sidene er A4 med marg 0; grensesnittet deler
//! innholdet i sider selv og setter toppteksten på hver.
//!
//! - macOS: `WKWebView printOperationWithPrintInfo:` med en egen `NSPrintInfo` (jobben lagres til
//!   fil, uten panel), kjørt med `runOperationModalForWindow:` og en delegat som sier fra når den er
//!   ferdig eller feilet.
//! - Windows: WebView2 `ICoreWebView2_7::PrintToPdf` med A4 og marg 0.
//! - Linux: WebKitGTK `WebKitPrintOperation` til GTK sin «skriv til fil»-skriver, uten dialog.
//!
//! Utskriften går til en midlertidig fil; motoren skriver den til brukerens sti
//! (`setika_api::files`), så en utskrift som feiler, aldri ødelegger en fil som fantes.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Mutex, mpsc};
use std::time::{Duration, Instant};

use setika_api::{Message, msg};

/// Lengste tid en utskrift får. Den tar et sekund eller to; henger webviewen, gir vi opp å vente.
const PRINT_TIMEOUT: Duration = Duration::from_secs(120);

/// Utskriften som er i gang (også en som ventingen har gitt opp): nummer og starttid. Webviewen tar
/// bare én om gangen, men en som har holdt på lenger enn [`PRINT_TIMEOUT`] regnes som hengt og
/// tas over av neste, ellers måtte appen startes på nytt etter én hengt utskrift.
static BUSY: Mutex<Option<(u64, Instant)>> = Mutex::new(None);

/// Nummer til neste utskrift.
static NEXT_JOB: AtomicU64 = AtomicU64::new(1);

fn busy() -> std::sync::MutexGuard<'static, Option<(u64, Instant)>> {
    BUSY.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
}

/// Filen webviewen skriver ut til, alene i sin egen mappe.
const PDF_NAME: &str = "utskrift.pdf";

/// En ny, privat (0700) mappe i `base` til én utskrift, så brukere på samme maskin aldri deler
/// mappe. Den slettes med jobben. Rester etter en tidligere økt (en utskrift som aldri ble ferdig
/// før appen ble avsluttet) slettes først: bare PDF-en vår, og mappen når den da er tom, så noe
/// annet med et likt navn aldri går tapt. Andre brukeres har vi ikke lov til å slette.
fn temp_dir_in(base: &Path) -> std::io::Result<tempfile::TempDir> {
    const PREFIX: &str = "setika-utskrift-";
    let mine = format!("{PREFIX}{}-", std::process::id());
    if let Ok(entries) = std::fs::read_dir(base) {
        for entry in entries.flatten() {
            let name = entry.file_name();
            let name = name.to_string_lossy();
            // `file_type` følger ikke lenker.
            if name.starts_with(PREFIX)
                && !name.starts_with(&mine)
                && entry.file_type().is_ok_and(|kind| kind.is_dir())
            {
                let _ = std::fs::remove_file(entry.path().join(PDF_NAME));
                let _ = std::fs::remove_dir(entry.path());
            }
        }
    }
    let mut builder = tempfile::Builder::new();
    builder.prefix(&mine);
    #[cfg(unix)]
    builder.permissions(std::os::unix::fs::PermissionsExt::from_mode(0o700));
    builder.tempdir_in(base)
}

/// Én utskrift. Jobben eier tempfila og svaret til webviewen er ferdig eller har feilet, også etter
/// at [`print`] har gitt opp å vente: da slettes fila når jobben slippes, og svaret går ingen steder.
pub(crate) struct Job {
    id: u64,
    /// Mappen `path` ligger i; fjernes når jobben slippes.
    _dir: tempfile::TempDir,
    path: PathBuf,
    reply: mpsc::Sender<Result<Vec<u8>, Message>>,
}

impl Job {
    /// Webviewen er ferdig: send det den skrev ut (eller feilen). Mappen slettes med jobben.
    fn finish(self, outcome: Result<(), Message>) {
        let printed = outcome.and_then(|()| {
            #[cfg_attr(
                not(target_os = "linux"),
                expect(unused_mut, reason = "bare Linux retter datoene")
            )]
            let mut bytes = std::fs::read(&self.path)
                .map_err(|e| msg!("export.pdfFailed", text = e.to_string()))?;
            // WebKitGTK skriver feil tidssone inn i datoene (E73 (2)).
            #[cfg(target_os = "linux")]
            stamp_dates(&mut bytes, std::time::SystemTime::now());
            Ok(bytes)
        });
        let _ = self.reply.send(printed);
    }

    fn failed(self, why: Message) {
        self.finish(Err(why));
    }
}

impl Drop for Job {
    fn drop(&mut self) {
        // Bare hvis det fortsatt er denne som holder låsen: en som ble tatt over, skal ikke
        // frigi den nye utskriften.
        let mut busy = busy();
        if busy.is_some_and(|(id, _)| id == self.id) {
            *busy = None;
        }
    }
}

/// Skriv ut det webviewen viser som PDF og gi bytene. Må ikke kalles fra hovedtråden: utskriften
/// startes der, og denne venter på svaret. Gir ventingen opp, går jobben videre for seg selv, og en
/// ny utskrift avvises til den er ferdig.
pub(crate) fn print(window: &tauri::WebviewWindow) -> Result<Vec<u8>, Message> {
    let dir = temp_dir_in(&std::env::temp_dir())
        .map_err(|e| msg!("export.pdfFailed", text = e.to_string()))?;
    let id = NEXT_JOB.fetch_add(1, Ordering::Relaxed);
    {
        let mut busy = busy();
        if busy.is_some_and(|(_, since)| since.elapsed() < PRINT_TIMEOUT) {
            return Err(msg!("export.pdfBusy"));
        }
        *busy = Some((id, Instant::now()));
    }
    let (reply, finished) = mpsc::channel();
    let path = dir.path().join(PDF_NAME);
    let job = Job { id, _dir: dir, path, reply };
    // Feiler `with_webview`, slippes lukkeren og jobben med den (`Drop` frigjør `BUSY`).
    window
        .with_webview(move |webview| start(&webview, job))
        .map_err(|e| msg!("export.pdfFailed", text = e.to_string()))?;
    match finished.recv_timeout(PRINT_TIMEOUT) {
        Ok(result) => result,
        Err(mpsc::RecvTimeoutError::Timeout) => Err(msg!("export.pdfTimeout")),
        Err(mpsc::RecvTimeoutError::Disconnected) => Err(msg!("export.pdfStopped")),
    }
}

#[cfg(target_os = "macos")]
fn start(webview: &tauri::webview::PlatformWebview, job: Job) {
    macos::start(webview, job);
}

#[cfg(windows)]
fn start(webview: &tauri::webview::PlatformWebview, job: Job) {
    webview2::start(webview, job);
}

#[cfg(target_os = "linux")]
fn start(webview: &tauri::webview::PlatformWebview, job: Job) {
    webkitgtk::start(webview, job);
}

#[cfg(not(any(target_os = "macos", target_os = "linux", windows)))]
fn start(_: &tauri::webview::PlatformWebview, job: Job) {
    job.finish(Err(msg!("export.pdfUnavailable")));
}

#[cfg(target_os = "macos")]
mod macos {
    use std::ffi::c_void;

    use objc2::rc::Retained;
    use objc2::runtime::{AnyObject, Bool, NSObject, ProtocolObject};
    use objc2::{MainThreadMarker, MainThreadOnly, define_class, msg_send, sel};
    use objc2_app_kit::{
        NSPrintInfo, NSPrintJobSavingURL, NSPrintOperation, NSPrintSaveJob, NSWindow,
    };
    use objc2_foundation::{NSSize, NSString, NSURL};
    use objc2_web_kit::WKWebView;

    use setika_api::msg;

    use super::Job;

    /// A4 i punkter (1/72 tomme).
    const A4_PT: (f64, f64) = (595.275_590_551, 841.889_763_780);

    define_class!(
        // SAFETY: NSObject har ingen krav til underklasser, og klassen har ingen `Drop`.
        #[unsafe(super(NSObject))]
        #[thread_kind = MainThreadOnly]
        #[name = "SetikaPrintDone"]
        struct PrintDone;

        impl PrintDone {
            /// `didRunSelector` i `runOperationModalForWindow:`. `context` er en `Box<Job>` fra
            /// [`start`], som tas tilbake her (kalles én gang per utskrift). Kalles den aldri
            /// (appen avsluttes midt i), blir tempfila liggende til neste økts første utskrift.
            #[unsafe(method(printOperationDidRun:success:contextInfo:))]
            fn did_run(&self, _operation: &NSPrintOperation, success: Bool, context: *mut c_void) {
                if context.is_null() {
                    return;
                }
                // SAFETY: pekeren er laget med `Box::into_raw` i `start` og brukes bare her.
                let job = unsafe { Box::from_raw(context.cast::<Job>()) };
                if success.as_bool() {
                    job.finish(Ok(()));
                } else {
                    job.failed(msg!("export.pdfPrintFailed"));
                }
            }
        }
    );

    impl PrintDone {
        fn new(mtm: MainThreadMarker) -> Retained<Self> {
            // SAFETY: `init` på NSObject.
            unsafe { msg_send![Self::alloc(mtm), init] }
        }
    }

    thread_local! {
        /// Delegaten lever like lenge som appen: AppKit holder den ikke selv, og den kan bli kalt
        /// etter at ventingen har gitt opp.
        static DELEGATE: std::cell::OnceCell<Retained<PrintDone>> = const { std::cell::OnceCell::new() };
    }

    pub(super) fn start(webview: &tauri::webview::PlatformWebview, job: Job) {
        let Some(mtm) = MainThreadMarker::new() else {
            return job.failed(msg!("export.pdfPrintFailed"));
        };
        let Some(path) = job.path.to_str().map(NSString::from_str) else {
            return job.failed(msg!("export.pdfBadPath"));
        };
        // SAFETY: tauri gir pekere til WKWebView og NSWindow, og lukkeren kjøres på hovedtråden.
        unsafe {
            let view: &WKWebView = &*webview.inner().cast();
            let window: &NSWindow = &*webview.ns_window().cast();
            // `printOperationWithPrintInfo:` kom i macOS 11; eldre WebKit ville gitt et unntak.
            let can_print: bool =
                msg_send![view, respondsToSelector: sel!(printOperationWithPrintInfo:)];
            if !can_print {
                return job.finish(Err(msg!("export.pdfOldSystem")));
            }
            // Egen NSPrintInfo: `sharedPrintInfo` brukes av utskriftsdialogen (`print_page`).
            let info = NSPrintInfo::new();
            info.setPaperSize(NSSize::new(A4_PT.0, A4_PT.1));
            info.setTopMargin(0.0);
            info.setBottomMargin(0.0);
            info.setLeftMargin(0.0);
            info.setRightMargin(0.0);
            info.setHorizontallyCentered(false);
            info.setVerticallyCentered(false);
            info.setJobDisposition(NSPrintSaveJob);
            let url = NSURL::fileURLWithPath(&path);
            let url: &AnyObject = &url;
            info.dictionary().setObject_forKey(url, ProtocolObject::from_ref(NSPrintJobSavingURL));
            let operation = view.printOperationWithPrintInfo(&info);
            operation.setShowsPrintPanel(false);
            operation.setShowsProgressPanel(false);
            if let Some(print_view) = operation.view() {
                print_view.setFrame(view.bounds());
            }
            let delegate = DELEGATE.with(|d| d.get_or_init(|| PrintDone::new(mtm)).clone());
            let context = Box::into_raw(Box::new(job)).cast::<c_void>();
            operation.runOperationModalForWindow_delegate_didRunSelector_contextInfo(
                window,
                Some(&delegate),
                Some(sel!(printOperationDidRun:success:contextInfo:)),
                context,
            );
        }
    }
}

#[cfg(windows)]
mod webview2 {
    use ::windows::core::{HSTRING, Interface};
    use setika_api::msg;
    use webview2_com::Microsoft::Web::WebView2::Win32::{
        ICoreWebView2_7, ICoreWebView2Environment6,
    };
    use webview2_com::PrintToPdfCompletedHandler;

    use super::Job;

    const INCH_MM: f64 = 25.4;

    pub(super) fn start(webview: &tauri::webview::PlatformWebview, job: Job) {
        let path = HSTRING::from(job.path.as_os_str());
        // Jobben deles mellom håndtereren (som får den når utskriften er ferdig) og feilen under,
        // når `PrintToPdf` ikke kom i gang.
        let shared = std::sync::Arc::new(std::sync::Mutex::new(Some(job)));
        let handed = std::sync::Arc::clone(&shared);
        if let Err(e) = print_to_pdf(webview, &path, move |outcome| {
            if let Some(job) = take(&handed) {
                job.finish(outcome);
            }
        }) && let Some(job) = take(&shared)
        {
            job.failed(msg!("export.pdfFailed", text = e.to_string()));
        }
    }

    fn take(slot: &std::sync::Mutex<Option<Job>>) -> Option<Job> {
        slot.lock().unwrap_or_else(std::sync::PoisonError::into_inner).take()
    }

    fn print_to_pdf(
        webview: &tauri::webview::PlatformWebview,
        path: &HSTRING,
        done: impl FnOnce(Result<(), setika_api::Message>) + 'static,
    ) -> ::windows::core::Result<()> {
        // SAFETY: COM-kall på hovedtråden mot webviewen tauri eier.
        unsafe {
            let core: ICoreWebView2_7 = webview.controller().CoreWebView2()?.cast()?;
            let environment: ICoreWebView2Environment6 = webview.environment().cast()?;
            let settings = environment.CreatePrintSettings()?;
            settings.SetPageWidth(210.0 / INCH_MM)?;
            settings.SetPageHeight(297.0 / INCH_MM)?;
            settings.SetMarginTop(0.0)?;
            settings.SetMarginBottom(0.0)?;
            settings.SetMarginLeft(0.0)?;
            settings.SetMarginRight(0.0)?;
            settings.SetShouldPrintBackgrounds(true)?;
            settings.SetShouldPrintHeaderAndFooter(false)?;
            let mut done = Some(done);
            let handler = PrintToPdfCompletedHandler::create(Box::new(move |result, ok| {
                let outcome = match result {
                    Ok(()) if ok => Ok(()),
                    Ok(()) => Err(setika_api::msg!("export.pdfPrintFailed")),
                    Err(e) => Err(setika_api::msg!("export.pdfFailed", text = e.to_string())),
                };
                if let Some(done) = done.take() {
                    done(outcome);
                }
                Ok(())
            }));
            core.PrintToPdf(path, &settings, &handler)
        }
    }
}

#[cfg(target_os = "linux")]
mod webkitgtk {
    use std::cell::RefCell;
    use std::rc::Rc;

    use std::time::Duration;

    use gtk::glib::prelude::ObjectExt;
    use gtk::prelude::RecentManagerExt;
    use gtk::{PageOrientation, PageSetup, PaperSize, PrintSettings, RecentManager, Unit, glib};
    use setika_api::msg;
    use webkit2gtk::{PrintOperation, PrintOperationExt};

    use super::Job;

    pub(super) fn start(webview: &tauri::webview::PlatformWebview, job: Job) {
        let Ok(uri) = glib::filename_to_uri(&job.path, None) else {
            return job.failed(msg!("export.pdfBadPath"));
        };
        let settings = PrintSettings::new();
        // Uten dialog finner WebKit skriveren ved navn (ellers tar den standardskriveren, som kan
        // være en på papir). GTK gir «skriv til fil»-skriveren et oversatt navn, slått opp her på
        // samme måte. Finnes den ikke, feiler utskriften med «Printer not found».
        settings.set_printer(&glib::dgettext(Some("gtk30"), "Print to File"));
        settings.set(gtk::PRINT_SETTINGS_OUTPUT_URI, Some(&uri));
        // Må stå: WebKit (Skia) stopper webprosessen hvis formatet ikke er PDF.
        settings.set(gtk::PRINT_SETTINGS_OUTPUT_FILE_FORMAT, Some("pdf"));
        let page = PageSetup::new();
        page.set_paper_size(&PaperSize::new(Some(gtk::PAPER_NAME_A4)));
        page.set_orientation(PageOrientation::Portrait);
        page.set_top_margin(0.0, Unit::Points);
        page.set_bottom_margin(0.0, Unit::Points);
        page.set_left_margin(0.0, Unit::Points);
        page.set_right_margin(0.0, Unit::Points);

        let operation = PrintOperation::new(&webview.inner());
        operation.set_print_settings(&settings);
        operation.set_page_setup(&page);
        // `failed` følges alltid av `finished` (noen ganger to): den første som kommer, tar jobben.
        let job = Rc::new(RefCell::new(Some(job)));
        let failing = Rc::clone(&job);
        let failed_uri = uri.clone();
        operation.connect_failed(move |_, error| {
            if let Some(job) = failing.take() {
                forget_in_recent(failed_uri.clone());
                job.failed(msg!("export.pdfFailed", text = error.to_string()));
            }
        });
        operation.connect_finished(move |_| {
            if let Some(job) = job.take() {
                forget_in_recent(uri.clone());
                job.finish(Ok(()));
            }
        });
        operation.print();
    }

    /// Så lenge vi ser etter utskriftsfila i «Nylige filer».
    const RECENT_WATCH: Duration = Duration::from_secs(60);

    /// GTK legger fila en utskrift går til, i brukerens «Nylige filer», og gjør det etter at
    /// utskriften er ferdig (E73 (1)). Fila er midlertidig og slettes med jobben, så oppføringen
    /// fjernes når den dukker opp, i høyst [`RECENT_WATCH`].
    fn forget_in_recent(uri: glib::GString) {
        let Some(manager) = RecentManager::default() else { return };
        let _ = manager.remove_item(&uri);
        let handler = manager.connect_changed(move |manager| {
            if manager.has_item(&uri) {
                let _ = manager.remove_item(&uri);
            }
        });
        let watched = manager.clone();
        glib::timeout_add_local_once(RECENT_WATCH, move || watched.disconnect(handler));
    }
}

/// Sett `/CreationDate` og `/ModDate` i PDF-ens informasjonsordbok til `now` (UTC). WebKitGTK 2.52
/// regner tidssonen som sekunder ganger 60 (`WebPrintOperationGtk.cpp`, `skiaDateTimeNow`), så
/// datoen blir timer feil (E73 (2)); innholdet er riktig. Den nye verdien har samme lengde som den
/// gamle, så tabellen over objektenes plassering i fila stemmer fortsatt: kortere verdier fylles ut
/// med linjeskift etter `\`, som PDF-lesere hopper over i en streng. En verdi som ikke kan byttes
/// slik, blir stående.
#[cfg_attr(
    not(target_os = "linux"),
    cfg_attr(not(test), expect(dead_code, reason = "brukes bare på Linux"))
)]
fn stamp_dates(pdf: &mut [u8], now: std::time::SystemTime) {
    let seconds = now.duration_since(std::time::UNIX_EPOCH).map_or(0, |since| since.as_secs());
    let (days, rest) = (seconds / 86_400, seconds % 86_400);
    let (year, month, day) = civil_from_days(days);
    let stamp = format!(
        "D:{year:04}{month:02}{day:02}{:02}{:02}{:02}",
        rest / 3600,
        rest % 3600 / 60,
        rest % 60
    );
    for key in [&b"/CreationDate"[..], b"/ModDate"] {
        let Some(at) = pdf.windows(key.len()).position(|window| window == key) else { continue };
        let after = at + key.len();
        let Some(open) = pdf[after..].iter().position(|&b| b == b'(').map(|i| after + i + 1) else {
            continue;
        };
        // Bare mellomrom mellom nøkkelen og strengen.
        if pdf[after..open - 1].iter().any(|b| !b.is_ascii_whitespace()) {
            continue;
        }
        let Some(close) = pdf[open..].iter().position(|&b| b == b')').map(|i| open + i) else {
            continue;
        };
        let length = close - open;
        // «+00'00» (22 tegn) eller «+00'00'» (23); resten fylles med «\\\n» (to byte).
        let Some(base) =
            [22, 23].into_iter().find(|base| length >= *base && (length - base) % 2 == 0)
        else {
            continue;
        };
        let mut value = format!("{stamp}+00'00");
        if base == 23 {
            value.push('\'');
        }
        value.push_str(&"\\\n".repeat((length - base) / 2));
        pdf[open..close].copy_from_slice(value.as_bytes());
    }
}

#[cfg_attr(
    not(target_os = "linux"),
    cfg_attr(not(test), expect(dead_code, reason = "brukes bare på Linux"))
)]
/// År, måned og dag for et antall dager etter 1970-01-01 (Howard Hinnants `civil_from_days`).
fn civil_from_days(days: u64) -> (u64, u64, u64) {
    let z = days + 719_468;
    let era = z / 146_097;
    let doe = z % 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + u64::from(month <= 2);
    (year, month, day)
}

#[cfg(test)]
mod dates {
    use std::time::{Duration, UNIX_EPOCH};

    use super::*;

    #[test]
    fn the_dates_get_the_time_of_the_print_without_moving_anything() {
        // 2026-12-15 13:04:05 UTC.
        let now = UNIX_EPOCH + Duration::from_secs(1_797_339_845);
        assert_eq!(civil_from_days(20_802), (2026, 12, 15));
        assert_eq!(civil_from_days(0), (1970, 1, 1));
        assert_eq!(civil_from_days(11_016), (2000, 2, 29));
        for (old, new) in [
            // Slik WebKitGTK skriver den med norsk vintertid: lengre enn vanlig.
            ("D:20261214060405+60'00'", "D:20261215130405+00'00'"),
            ("D:20261214060405+3600'00'", "D:20261215130405+00'00'\\\n"),
            ("D:20261214060405+120'00'", "D:20261215130405+00'00\\\n"),
        ] {
            let pdf = format!(
                "%PDF-1.4\n1 0 obj\n<</Producer (Skia/PDF) /CreationDate ({old}) /ModDate ({old})>>\nendobj\n"
            );
            let mut bytes = pdf.clone().into_bytes();
            stamp_dates(&mut bytes, now);
            assert_eq!(bytes.len(), pdf.len());
            assert_eq!(String::from_utf8(bytes).unwrap(), pdf.replace(old, new), "{old}");
        }
        // Uten datoer, eller med noe annet enn en streng, røres ingenting.
        for pdf in [&b"%PDF-1.4\n<</Producer (Skia/PDF)>>"[..], b"<</CreationDate 5 0 R>> (x)"] {
            let mut bytes = pdf.to_vec();
            stamp_dates(&mut bytes, now);
            assert_eq!(bytes, pdf);
        }
    }
}

#[cfg(all(test, unix))]
mod tests {
    use std::fs;
    use std::os::unix::fs::PermissionsExt;

    use super::*;

    #[test]
    fn the_print_folder_is_private_and_never_shared_with_another_user() {
        let base = tempfile::tempdir().unwrap();
        // Mappen en annen bruker på maskinen har laget: den kan leses, men ikke skrives i.
        let others = base.path().join("setika-pdf");
        fs::create_dir(&others).unwrap();
        fs::set_permissions(&others, fs::Permissions::from_mode(0o555)).unwrap();
        let leftover = base.path().join("setika-utskrift-0-gammel");
        fs::create_dir(&leftover).unwrap();
        fs::write(leftover.join(PDF_NAME), b"x").unwrap();
        // En mappe med et likt navn og annet innhold er ikke vår å slette.
        let kept = base.path().join("setika-utskrift-mine");
        fs::create_dir(&kept).unwrap();
        fs::write(kept.join("notater.txt"), b"x").unwrap();

        let dir = temp_dir_in(base.path()).unwrap();
        let path = dir.path().to_owned();
        assert_ne!(path, others);
        assert_eq!(fs::metadata(&path).unwrap().permissions().mode() & 0o777, 0o700);
        fs::write(path.join(PDF_NAME), b"x").unwrap();
        assert!(!leftover.exists());
        assert!(kept.join("notater.txt").exists());
        drop(dir);
        assert!(!path.exists());
    }
}
