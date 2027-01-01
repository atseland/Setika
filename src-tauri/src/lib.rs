//! Tauri-skallet: tynne kommandoer rundt [`setika_api::rpc`], filvelgere, vindustittel og
//! automatisk sikkerhetskopi.
// unwrap/expect bare i src, ikke i hjelpekode under tests/ og examples/ (S13, orkestratorens forslag).
#![warn(clippy::unwrap_used, clippy::expect_used)]

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Sender};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use serde_json::Value;
use setika_api::exam_policy::window::{self as exam_rules, Closing, DialogCount, Document};
use setika_api::rpc::{self, FileChooser, lock};
use setika_api::{ErrorDto, ExamEventKind, Host, Language, msg};
use tauri::ipc::Channel;
use tauri::{AppHandle, Emitter, Manager, RunEvent, State, WindowEvent, Wry};
use tauri_plugin_dialog::{DialogExt, FileDialogBuilder};
use tauri_plugin_opener::OpenerExt;

mod backup;
mod coalesce;
mod engine;
mod exam;
mod instance;
mod launch;
mod menu;
mod pdf;
mod policy;
#[cfg(target_os = "macos")]
mod quit_macos;
mod selftest;
#[cfg(target_os = "macos")]
mod system_tools_macos;
mod update;
mod window_fit;

use engine::{Answer, EngineReply, Message, Observed};
use launch::Launched;
use policy::{CSV_FILTER, FILTER, PYTHON_FILTER, filter, tool_filter};

const MAIN_WINDOW: &str = "main";
/// Hendelsen som ber grensesnittet spørre om ulagrede endringer.
const CLOSE_REQUESTED: &str = "close-requested";
/// Hendelsen som sier at sikkerhetskopien ikke ble tatt.
const BACKUP_FAILED: &str = "backup-failed";
/// Hvor ofte ulagrede endringer kopieres til side.
const AUTOSAVE_EVERY: Duration = Duration::from_secs(10);

/// Køen til motortråden.
type Queue = Sender<Message<Channel<EngineReply>>>;

/// Appens tilstand. Hovedtråden **venter aldri** på `host`: den leser speilingene under, prøver
/// låsen uten å vente, og legger resten i motorens kø.
struct AppState {
    host: Arc<Mutex<Host>>,
    /// Se [`engine`](fn@engine).
    jobs: Mutex<Queue>,
    /// Tittelen vinduet har nå, så den bare settes når den endres.
    title: Mutex<String>,
    /// Pågår en eksamen? Oppdateres av motortråden etter hver melding.
    exam: AtomicBool,
    /// Språket menyen og filvelgerne har. Oppdateres av motortråden.
    language: Mutex<Language>,
    /// Filvelgerne som er framme.
    dialogs: DialogCount,
    /// Skal grensesnittet sjekkes før vinduet lukkes, også når dokumentet i motoren er lagret?
    /// Slås på når Python-panelet har vært i bruk, og aldri av igjen: panelet sender endringene
    /// litt etter at eleven skrev dem, så motoren kan tro dokumentet er lagret.
    check_interface: AtomicBool,
}

impl AppState {
    fn queue(&self) -> Queue {
        lock_plain(&self.jobs).clone()
    }

    /// Før en hendelse inn i eksamensloggen, med tidspunktet den skjedde.
    fn report(&self, kind: ExamEventKind) {
        let at = setika_api::exam_clock();
        let task = Message::Task(Box::new(move |host: &mut Host| {
            host.exam_event_at(kind, at);
        }));
        if self.queue().send(task).is_err() {
            eprintln!("Kunne ikke loggføre en eksamenshendelse: motoren er stoppet");
        }
    }
}

fn show_title(app: &AppHandle, title: String) {
    let state = app.state::<AppState>();
    let mut shown = lock_plain(&state.title);
    if *shown != title
        && let Some(window) = app.get_webview_window(MAIN_WINDOW)
        // En tittel som ikke lar seg sette, er ikke verdt å avbryte for.
        && window.set_title(&title).is_ok()
    {
        *shown = title;
    }
}

/// Bytt menyen og filvelgerne til språket når det endres.
fn speak(app: &AppHandle, language: Language) {
    let state = app.state::<AppState>();
    let mut spoken = lock_plain(&state.language);
    if *spoken != language {
        *spoken = language;
        menu::follow(app, language);
    }
}

/// Ikke til bruk fra hovedtråden.
fn sync_title(app: &AppHandle) {
    let title = lock(&app.state::<AppState>().host).title();
    show_title(app, title);
}

/// Filvelgerne i operativsystemet. Må ikke brukes fra hovedtråden.
struct Dialogs<'a>(&'a AppHandle);

impl Dialogs<'_> {
    /// Vis en velger uten at eksamensvinduet legger seg over den.
    fn shown<T>(&self, ask: impl FnOnce() -> T) -> T {
        let _shown = exam::dialog(self.0);
        ask()
    }

    fn language(&self) -> Language {
        *lock_plain(&self.0.state::<AppState>().language)
    }

    /// En velger med appvinduet som eier. Uten den tar vinduet imot klikk på Windows mens velgeren
    /// står, og legger seg foran den. På macOS stenger systemet appen selv, og en eier ville gjort
    /// velgeren til et ark i vinduet.
    fn file(&self) -> FileDialogBuilder<Wry> {
        let dialog = self.0.dialog().file();
        #[cfg(windows)]
        if let Some(window) = self.0.get_webview_window(MAIN_WINDOW) {
            return dialog.set_parent(&window);
        }
        dialog
    }

    fn pick(&self, (name, extensions): policy::Filter) -> Option<PathBuf> {
        #[cfg(feature = "e2e-webdriver")]
        if let Some(path) = selftest::next_path() {
            return path;
        }
        let dialog = self.file().add_filter(name, extensions);
        self.shown(|| dialog.blocking_pick_file())?.into_path().ok()
    }

    /// `dir`: mappen velgeren starter i; uten den velger systemet (som regel mappen sist brukt).
    fn pick_save(
        &self,
        (name, extensions): policy::Filter,
        dir: Option<&Path>,
        suggested: &str,
    ) -> Option<PathBuf> {
        #[cfg(feature = "e2e-webdriver")]
        if let Some(path) = selftest::next_path() {
            return path;
        }
        let mut dialog = self.file().add_filter(name, extensions).set_file_name(suggested);
        if let Some(dir) = dir {
            dialog = dialog.set_directory(dir);
        }
        self.shown(|| dialog.blocking_save_file())?.into_path().ok()
    }
}

impl FileChooser for Dialogs<'_> {
    fn open_path(&self) -> Option<PathBuf> {
        self.pick(FILTER)
    }

    fn save_path(&self, suggested: &str) -> Option<PathBuf> {
        self.pick_save(filter(suggested, self.language()), None, suggested)
    }

    fn save_path_in(&self, dir: Option<&Path>, suggested: &str) -> Option<PathBuf> {
        self.pick_save(filter(suggested, self.language()), dir, suggested)
    }

    fn open_tools_path(&self) -> Option<PathBuf> {
        self.pick(tool_filter(self.language()))
    }

    fn open_csv_path(&self) -> Option<PathBuf> {
        self.pick(("CSV / Excel", &["csv", "tsv", "txt", "xlsx"]))
    }

    fn save_csv_path(&self, suggested: &str) -> Option<PathBuf> {
        self.pick_save(
            if suggested.ends_with(".xlsx") { ("Excel", &["xlsx"]) } else { CSV_FILTER },
            None,
            suggested,
        )
    }

    fn open_python_path(&self) -> Option<PathBuf> {
        self.pick(PYTHON_FILTER)
    }

    fn save_python_path(&self, suggested: &str) -> Option<PathBuf> {
        self.pick_save(filter(suggested, self.language()), None, suggested)
    }

    /// Webviewen skriver ut til en midlertidig fil, som leses og fjernes.
    fn print_pdf(&self) -> Result<Vec<u8>, setika_api::Message> {
        let window = self.0.get_webview_window(MAIN_WINDOW).ok_or(msg!("export.pdfUnavailable"))?;
        #[cfg(feature = "e2e-webdriver")]
        if let Some(dir) = std::env::var_os("SETIKA_E2E_TEMP_DATA") {
            use std::io::Write;
            if let Ok(mut log) = std::fs::OpenOptions::new()
                .append(true)
                .create(true)
                .open(PathBuf::from(dir).join("pdf-attempts"))
            {
                let _ = log.write_all(b".");
            }
        }
        pdf::print(&window)
    }
}

impl Answer for Channel<EngineReply> {
    fn answer(&self, reply: EngineReply) -> Result<(), String> {
        self.send(reply).map_err(|e| e.to_string())
    }
}

/// Kommandoer uten filvelger. Synkrone Tauri-kommandoer kjøres på hovedtråden i den rekkefølgen
/// de kommer, så her legges de bare i kø (det tar ingen tid). Én egen motortråd tar dem i samme
/// rekkefølge og svarer på `reply`. Slik låser en tung CAS-utregning (opptil ~4 s) aldri vinduet.
#[tauri::command]
fn cancel_calculation(request: u64) {
    setika_api::cancel_calculation(request);
}

#[tauri::command]
fn engine(app: AppHandle, command: String, args: Value, reply: Channel<EngineReply>) {
    let job = coalesce::Job { command, args, replies: vec![reply.clone()] };
    if app.state::<AppState>().queue().send(Message::Command(job)).is_err() {
        let _ = reply.send(EngineReply { ok: None, error: Some(msg!("app.engineStopped").into()) });
    }
}

/// Feil i grensesnittet (se `ui/src/shared/crash.ts`), skrevet til stderr.
#[tauri::command]
fn log_frontend_error(text: String) {
    eprintln!("[grensesnitt] {text}");
}

/// Motortråden, se [`engine::run`].
#[expect(clippy::expect_used, reason = "uten motortråd kan appen ikke virke; stopp ved oppstart")]
fn start_engine(app: AppHandle, inbox: mpsc::Receiver<Message<Channel<EngineReply>>>) {
    let host = Arc::clone(&app.state::<AppState>().host);
    let mut warning = backup::BackupWarning::default();
    engine::spawn(move || {
        engine::run(
            &inbox,
            &host,
            |host, command, args| {
                #[cfg(debug_assertions)]
                if std::env::var_os("SETIKA_TRACE").is_some() {
                    eprintln!("[motor] {command}");
                }
                rpc::call(host, command, args)
            },
            |seen: Observed| {
                if warning.due(&seen)
                    && let Err(e) = app.emit(BACKUP_FAILED, ())
                {
                    eprintln!("Kunne ikke varsle om sikkerhetskopien: {e}");
                }
                exam::mirror(&app, seen.exam);
                show_title(&app, seen.title);
                speak(&app, seen.language);
            },
        );
    })
    .expect("kunne ikke starte motortråden");
}

fn lock_plain<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(PoisonError::into_inner)
}

/// En feil fra Tauri, med teksten den har.
fn foreign(e: impl std::fmt::Display) -> ErrorDto {
    msg!("raw", text = e.to_string()).into()
}

/// Arbeid som tar låsen selv og kan vise en filvelger: etter alt som alt står i motorens kø, på en
/// tråd med motorens stakk.
async fn after_queued<T: Send + 'static>(
    app: AppHandle,
    work: impl FnOnce(&AppHandle, &Mutex<Host>) -> Result<T, ErrorDto> + Send + 'static,
) -> Result<T, ErrorDto> {
    tauri::async_runtime::spawn_blocking(move || {
        engine::on_big_stack(|| {
            let state: State<'_, AppState> = app.state();
            engine::drain(&state.queue());
            let result = work(&app, &state.host);
            sync_title(&app);
            result
        })
    })
    .await
    .map_err(foreign)?
}

/// Kommandoer som kan vise en filvelger. De går ikke i motorens kø, som da ville stått stille mens
/// velgeren er framme; se «Skallet» i `docs/ARCHITECTURE.md`.
#[tauri::command]
async fn file(app: AppHandle, command: String, args: Value) -> Result<Value, ErrorDto> {
    after_queued(app, move |app, host| rpc::call_file(host, &command, args, &Dialogs(app))).await
}

/// Venter en fil systemet ba appen åpne (dobbeltklikk, «Åpne med»)? Se [`launch`].
#[tauri::command]
async fn launched_file(app: AppHandle) -> Result<launch::Waiting, ErrorDto> {
    // Etter køen, så en «Lagre som» som ligger der har gitt dokumentet fila.
    after_queued(app, |app, host| Ok(launch::waiting_for(&app.state::<Launched>(), &lock(host))))
        .await
}

/// Åpne fila systemet ba om, med motorens `open`. Grensesnittet har alt spurt om ulagrede endringer.
#[tauri::command]
async fn open_launched(app: AppHandle) -> Result<Value, ErrorDto> {
    let Some(path) = app.state::<Launched>().take() else {
        return Ok(serde_json::json!({ "done": false }));
    };
    after_queued(app, move |_, host| launch::open(host, path)).await
}

/// Etter «Gjenopprett»: glem fila systemet ba om hvis det er den det gjenopprettede arbeidet kom fra,
/// så «Ikke lagre» før byttet ikke kan slette arbeidet og sikkerhetskopien (R3 T1-C-6). En annen fil
/// venter og åpnes som ellers (E38 (22)); `launched_file` gjør den samme sjekken.
#[tauri::command]
async fn forget_launched(app: AppHandle) -> Result<(), ErrorDto> {
    after_queued(app, |app, host| {
        // Eleven har ikke åpnet noe her, så det sies ikke fra om at fila alt er åpen.
        let _ = launch::waiting_for(&app.state::<Launched>(), &lock(host));
        Ok(())
    })
    .await
}

/// Systemets utskriftsdialog for innholdet i vinduet.
#[tauri::command]
fn print_page(window: tauri::WebviewWindow) -> Result<(), ErrorDto> {
    window.print().map_err(foreign)
}

/// Skaler hele grensesnittet.
#[tauri::command]
fn set_zoom(window: tauri::WebviewWindow, factor: f64) -> Result<(), ErrorDto> {
    if !(0.5..=2.5).contains(&factor) {
        return Err(msg!("app.badZoom").into());
    }
    window.set_zoom(factor).map_err(foreign)
}

/// Opphavsteksten Om-visningen viser. Lenkene i den, [`STATEMENT_URL`] og [`FEEDBACK_URL`] er de eneste
/// appen åpner.
const NOTICE: &str = include_str!("../../NOTICE");

/// Tilgjengelighetserklæringen, fra Om-visningen (`ui/src/components/app/AboutDialog.tsx`).
const STATEMENT_URL: &str =
    "https://github.com/atseland/Setika/blob/main/docs/tilgjengelighetserklaering.md";

/// Tilbakemeldingsskjemaet, fra «Send tilbakemelding» i Arkiv (`ui/src/shared/feedback.ts`).
const FEEDBACK_URL: &str = "https://cas.lektorseland.no/tilbakemelding/?fra=app";

/// Om adressen kan åpnes: aldri under eksamen, og bare adresser som står i [`NOTICE`],
/// [`STATEMENT_URL`] og [`FEEDBACK_URL`].
fn allowed_link(exam: bool, url: &str) -> Result<(), setika_api::Message> {
    if exam {
        return Err(msg!("exam.noLinks"));
    }
    let listed = [STATEMENT_URL, FEEDBACK_URL].contains(&url)
        || NOTICE.split_whitespace().any(|word| word == url);
    if !(url.starts_with("https://") && listed) {
        return Err(msg!("app.badLink"));
    }
    Ok(())
}

/// Åpne en lenke fra Om-visningen eller tilbakemeldingsskjemaet i nettleseren.
#[tauri::command]
fn open_link(app: AppHandle, state: State<'_, AppState>, url: String) -> Result<(), ErrorDto> {
    allowed_link(state.exam.load(Ordering::SeqCst), &url)?;
    app.opener().open_url(url, None::<&str>).map_err(foreign)
}

/// Lukk vinduet etter at brukeren har tatt stilling til ulagrede endringer. Vinduet blir stående
/// (`false`) hvis lagringen avbrytes. Under eksamen avvises det.
#[tauri::command]
async fn close_window(app: AppHandle, save: bool) -> Result<bool, ErrorDto> {
    let ready =
        after_queued(app.clone(), move |app, host| rpc::prepare_close(host, save, &Dialogs(app)))
            .await?;
    if !ready {
        return Ok(false);
    }
    if let Some(window) = app.get_webview_window(MAIN_WINDOW) {
        window.destroy().map_err(foreign)?;
    }
    Ok(true)
}

/// Grensesnittet har en del som sender endringer etter hvert (se `AppState::check_interface`).
#[tauri::command]
fn check_before_closing(state: State<'_, AppState>) {
    state.check_interface.store(true, Ordering::SeqCst);
}

/// Det grensesnittet får vite når vinduet vil lukkes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
struct CloseRequest {
    /// Dokumentet i motoren er lagret: send det som venter, og lukk selv om ingenting mangler.
    /// Ellers: spør om ulagrede endringer.
    verify: bool,
}

/// Hva skallet gjør når vinduet vil lukkes: lukke, spørre grensesnittet, eller nekte.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum OnClose {
    Close,
    Ask(CloseRequest),
    Refuse,
}

fn on_close(state: &AppState) -> OnClose {
    match closing(state) {
        Closing::Allow if state.check_interface.load(Ordering::SeqCst) => {
            OnClose::Ask(CloseRequest { verify: true })
        }
        Closing::Allow => OnClose::Close,
        Closing::Ask => OnClose::Ask(CloseRequest { verify: false }),
        Closing::Refuse => OnClose::Refuse,
    }
}

/// Svar på at vinduet vil lukkes eller appen bes avslutte, uten å vente på motoren.
fn closing(state: &AppState) -> Closing {
    let Some(mut host) = rpc::try_lock(&state.host) else {
        return exam_rules::closing(state.exam.load(Ordering::SeqCst), Document::Busy);
    };
    let document = if host.dirty() { Document::Unsaved } else { Document::Saved };
    let answer = exam_rules::closing(host.exam_active(), document);
    // Fjerner en utdatert sikkerhetskopi.
    if answer == Closing::Allow
        && let Err(e) = host.autosave()
    {
        eprintln!("Kunne ikke fjerne sikkerhetskopien: {e}");
    }
    answer
}

/// Behandle et ønske om å lukke. `true` når det skal stoppes.
fn hold_open(app: &AppHandle) -> bool {
    let state = app.state::<AppState>();
    match on_close(&state) {
        OnClose::Close => false,
        // Uten et grensesnitt som kan spørre, skal vinduet fortsatt kunne lukkes.
        OnClose::Ask(request) => app.emit(CLOSE_REQUESTED, request).is_ok(),
        OnClose::Refuse => {
            state.report(ExamEventKind::CloseAttempt);
            true
        }
    }
}

/// Kan hele appen avsluttes nå (Dock, utlogging)? Uten et vindu er det ingenting å spørre om.
#[cfg(target_os = "macos")]
fn may_quit(app: &AppHandle) -> bool {
    let Some(window) = app.get_webview_window(MAIN_WINDOW) else { return true };
    if !hold_open(app) {
        return true;
    }
    // Spørsmålet skal synes.
    let _ = window.unminimize();
    let _ = window.show();
    let _ = window.set_focus();
    false
}

/// Siste sikkerhetskopi når prosessen likevel avsluttes. Venter ikke på en opptatt motor.
fn last_backup(app: &AppHandle) {
    if let Some(mut host) = rpc::try_lock(&app.state::<AppState>().host)
        && let Err(e) = host.autosave()
    {
        eprintln!("Kunne ikke skrive sikkerhetskopien: {e}");
    }
}

fn run_event(app: &AppHandle, event: RunEvent) {
    match event {
        #[cfg(target_os = "macos")]
        RunEvent::Ready => {
            let asked = app.clone();
            if !quit_macos::install(move || may_quit(&asked)) {
                eprintln!("Kunne ikke fange opp «Avslutt» fra Dock");
            }
        }
        // `ExitRequested` stoppes ikke: uten kode kommer den først når siste vindu er borte (etter at
        // `hold_open` har sluppet det), og å stoppe den da ville etterlatt en prosess uten vindu.
        // Dobbeltklikk i Finder, også før vinduet finnes: grensesnittet henter fila når det er klart.
        #[cfg(target_os = "macos")]
        RunEvent::Opened { urls } => launch::arrived(app, launch::from_urls(&urls)),
        RunEvent::Exit => {
            last_backup(app);
            selftest::cleanup();
            // Sist: på Windows avslutter installasjonsprogrammet prosessen.
            update::install_on_exit(app);
        }
        _ => {}
    }
}

/// Fyll dokumentet fra `SETIKA_SEED` (linjer skilt med `;`), til utprøving. Hver linje blir en
/// rad nederst i CAS-loggen og vises. Navn som ikke er definert, blir glidere, som når «Lag
/// glidere» trykkes.
#[cfg(debug_assertions)]
fn seed(host: &mut Host) {
    if let Ok(inputs) = std::env::var("SETIKA_SEED") {
        for input in inputs.split(';').filter(|i| !i.trim().is_empty()) {
            use setika_api::{CasMode, CasResult, Sliders};
            let at = host.session.cas_rows().len() + 1;
            let written = host.session.cas_eval(at, input, CasMode::Exact);
            let shown = match written {
                CasResult::Ok { row } if row.error.is_none() => {
                    host.session.cas_show_with(at, true, Sliders::Create)
                }
                other => other,
            };
            let error = match shown {
                CasResult::Ok { row } => row.error,
                CasResult::Error { error, .. } => Some(error),
            };
            if let Some(error) = error {
                eprintln!("SETIKA_SEED «{input}»: {error}");
            }
        }
    }
}

fn autosave_job() -> Message<Channel<EngineReply>> {
    let command = engine::AUTOSAVE.to_owned();
    Message::Command(coalesce::Job { command, args: Value::Null, replies: Vec::new() })
}

/// Sikkerhetskopien tas i motorkøen, som alt annet arbeid på dokumentet.
fn autosave_regularly(jobs: Queue) {
    std::thread::spawn(move || {
        loop {
            std::thread::sleep(AUTOSAVE_EVERY);
            if jobs.send(autosave_job()).is_err() {
                break;
            }
        }
    });
}

/// Innerflaten vinduet skal ha når konfigurasjonens størrelse ikke får plass på hovedskjermen,
/// regnet i logiske px. `None`: størrelsen passer, eller skjermen er ukjent. Det må være
/// hovedskjermen: `center()` i tauri-runtime-wry 2.13 sentrerer på hovedskjermen når vinduet ikke
/// har en posisjon, og størrelse og plassering må regnes på samme skjerm.
fn fitted_to_screen(
    app: &AppHandle,
    window: &tauri::utils::config::WindowConfig,
) -> Option<window_fit::Fit> {
    let monitor = app.primary_monitor().ok().flatten()?;
    let area = monitor.work_area();
    let scale = monitor.scale_factor();
    let work = (f64::from(area.size.width) / scale, f64::from(area.size.height) / scale);
    let min = (window.min_width.unwrap_or(0.0), window.min_height.unwrap_or(0.0));
    window_fit::fitted_inner_size((window.width, window.height), min, work)
}

/// Hovedvinduet lages her og ikke fra `tauri.conf.json` (`"create": false`), fordi Tauri bare
/// setter CSP på HTML-svar. Python-workeren er en egen JS-fil og ville ellers kjørt uten CSP, så
/// elevkoden kunne nådd nettet. Vi legger konfigurasjonens CSP på alle svar som mangler den.
fn create_main_window(app: &tauri::App) -> tauri::Result<()> {
    let config = app.config();
    let window = config
        .app
        .windows
        .iter()
        .find(|w| w.label == MAIN_WINDOW)
        .ok_or_else(|| tauri::Error::WindowNotFound)?;
    let csp = config.app.security.csp.as_ref().map(ToString::to_string);
    let mut builder = tauri::WebviewWindowBuilder::from_config(app.handle(), window)?;
    // Størrelsen i konfigurasjonen er ikke alltid mulig: på 1366 × 768 er arbeidsområdet lavere enn
    // 780 px, og inntastingsfeltet nederst havner under oppgavelinja (L1-C-01).
    if let Some(fit) = fitted_to_screen(app.handle(), window) {
        builder = builder
            .min_inner_size(fit.min.0, fit.min.1)
            .inner_size(fit.inner.0, fit.inner.1)
            .center();
    }
    if selftest::background() {
        // Over andre vinduer uten fokus: et vindu bak et annet program regnes av WebKit som skjult
        // (`document.visibilityState`), og da tegner ikke WebGL.
        builder = builder.focused(false).always_on_top(true);
    }
    // e2e: webviewens egen lagring (localStorage m.m.) ligger ellers under binærnavnet i
    // ~/Library/WebKit og deles med dev-kjøringer. Inkognito gir en tom, flyktig lagring.
    if selftest::e2e_temp_data().is_some() {
        builder = builder.incognito(true);
    }
    if let Some(csp) = csp.and_then(|c| tauri::http::HeaderValue::from_str(&c).ok()) {
        builder = builder.on_web_resource_request(move |_, response| {
            response
                .headers_mut()
                .entry(tauri::http::header::CONTENT_SECURITY_POLICY)
                .or_insert_with(|| csp.clone());
        });
    }
    let main = builder.build()?;
    #[cfg(target_os = "macos")]
    main.with_webview(|webview| {
        // SAFETY: Tauri gir webviewen på hovedtråden, og den lever så lenge kallet varer.
        let found = unsafe { webview.inner().cast::<objc2::runtime::AnyObject>().as_ref() };
        if !found.is_some_and(system_tools_macos::install) {
            eprintln!("Kunne ikke stoppe skriveverktøyene i macOS under eksamen");
        }
    })?;
    #[cfg(not(target_os = "macos"))]
    drop(main);
    Ok(())
}

// En innebygd WebDriver-server er en lokal fjernkontroll av appen og må aldri følge med i et bygg
// som sendes ut (eksamensmodus). Featuren er derfor bare tillatt i debug-bygg.
#[cfg(all(feature = "e2e-webdriver", not(debug_assertions)))]
compile_error!("featuren `e2e-webdriver` er bare for debug-bygg (ikke --release)");

/// Tauri-kommandoene i begge modusene: de vanlige står her, og selvtestmodusen legger sine til
/// etter dem. Den eneste lista, så en kommando ikke kan mangle i den ene modusen.
macro_rules! shell_handlers {
    ($($extra:path),* $(,)?) => {
        tauri::generate_handler![
            engine,
            cancel_calculation,
            log_frontend_error,
            file,
            close_window,
            check_before_closing,
            print_page,
            set_zoom,
            open_link,
            update::update_settings,
            update::set_auto_update,
            launched_file,
            open_launched,
            forget_launched,
            #[cfg(feature = "e2e-webdriver")]
            selftest::e2e_next_path,
            $($extra),*
        ]
    };
}

#[expect(clippy::expect_used, reason = "kan ikke appen starte, er det ingenting å vise feilen i")]
pub fn run() {
    let mut context = tauri::generate_context!();
    // Windows, Linux og kommandolinja gir dokumentet som argument; Finder gir det som
    // `RunEvent::Opened`.
    let cwd = std::env::current_dir().unwrap_or_default();
    let builder = instance::single_instance(tauri::Builder::default(), &mut context)
        .manage(Launched::new(launch::from_args(std::env::args_os(), &cwd)))
        .plugin(tauri_plugin_dialog::init())
        // Bare for `open_link`; grensesnittet har ingen tillatelser i opener, og pluginens
        // eget skript som fanger lenkeklikk, er slått av.
        .plugin(tauri_plugin_opener::Builder::new().open_js_links_on_click(false).build());
    // Automatisk oppdatering bare når eieren har lagt inn nøkkel og adresse (`src/update.rs`).
    let updates = update::configured(context.config());
    let builder = if updates {
        builder.plugin(tauri_plugin_updater::Builder::new().build())
    } else {
        builder
    };
    // e2e mot den ekte appen (`ui/e2e-app/`): serveren starter bare når `TAURI_WEBDRIVER_PORT` er satt.
    #[cfg(feature = "e2e-webdriver")]
    let builder = builder.plugin(tauri_plugin_wdio_webdriver::init());
    // e2e i bakgrunnen: tao aktiverer ellers appen ved oppstart og tar fokus fra skrivebordet.
    #[cfg(target_os = "macos")]
    let builder = builder.activate_ignoring_other_apps(!selftest::background());
    let builder = builder
        .setup(move |app| {
            create_main_window(app)?;
            let data_dir = if selftest::temp_data() {
                // Selvtesten rører aldri brukerens egne innstillinger, filer og sikkerhetskopi.
                Some(selftest::data_dir())
            } else {
                app.path().app_data_dir().ok()
            };
            app.manage(update::Updates::new(updates, data_dir.clone()));
            #[allow(unused_mut, reason = "`seed` endrer verten bare i debug-bygg")]
            let mut host = Host::new(data_dir);
            #[cfg(debug_assertions)]
            seed(&mut host);
            // Leses før motoren starter; etterpå venter hovedtråden aldri på verten.
            let (title, examining) = (host.title(), host.exam_active());
            let language = host.app_settings().language.unwrap_or_default();
            let (jobs, inbox) = mpsc::channel();
            app.manage(AppState {
                host: Arc::new(Mutex::new(host)),
                jobs: Mutex::new(jobs.clone()),
                title: Mutex::default(),
                exam: AtomicBool::new(examining),
                language: Mutex::default(),
                dialogs: DialogCount::default(),
                check_interface: AtomicBool::new(false),
            });
            show_title(app.handle(), title);
            speak(app.handle(), language);
            if examining {
                exam::apply(app.handle(), true);
            }
            start_engine(app.handle().clone(), inbox);
            // Feilsøking: `SETIKA_DEVTOOLS=1` åpner Web Inspector i debug-bygg.
            #[cfg(debug_assertions)]
            if std::env::var_os("SETIKA_DEVTOOLS").is_some()
                && let Some(window) = app.get_webview_window(MAIN_WINDOW)
            {
                window.open_devtools();
            }
            autosave_regularly(jobs);
            update::start(app.handle());
            if selftest::enabled() {
                selftest::watchdog(app.handle().clone());
            }
            Ok(())
        })
        .on_window_event(|window, event| {
            // Under eksamen kan vinduet ikke lukkes, og forsøket loggføres.
            if exam::window_event(window, event) {
                return;
            }
            if let WindowEvent::CloseRequested { api, .. } = event
                && hold_open(window.app_handle())
            {
                api.prevent_close();
            }
        });
    let builder = if selftest::enabled() {
        builder.invoke_handler(shell_handlers![
            selftest::selftest_config,
            selftest::selftest_log,
            selftest::selftest_report
        ])
    } else {
        builder.invoke_handler(shell_handlers![])
    };
    menu::install(builder).build(context).expect("kunne ikke starte Setika").run(run_event);
}

#[cfg(test)]
mod tests {
    use std::fs;

    use serde_json::json;

    use super::*;

    type Inbox = mpsc::Receiver<Message<Channel<EngineReply>>>;

    /// E73 (3): Om-dialogens pakkeliste (`ui/scripts/licenses.py`) dekker alle cargo-pakker appen
    /// lenkes med på hver plattform i betaen, også Linux.
    #[test]
    fn licenses_cover_every_cargo_package_on_every_platform() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
        let listed: Value = serde_json::from_str(
            &fs::read_to_string(root.join("ui/src/generated/licenses.json")).unwrap(),
        )
        .unwrap();
        let listed: std::collections::HashSet<&str> = listed["parts"]
            .as_array()
            .unwrap()
            .iter()
            .map(|p| p["name"].as_str().unwrap())
            .collect();
        for target in [
            "aarch64-apple-darwin",
            "x86_64-apple-darwin",
            "x86_64-pc-windows-msvc",
            "x86_64-unknown-linux-gnu",
            "aarch64-unknown-linux-gnu",
        ] {
            let out = std::process::Command::new(env!("CARGO"))
                .args([
                    "metadata",
                    "--locked",
                    "--offline",
                    "--format-version=1",
                    "--filter-platform",
                    target,
                ])
                .current_dir(&root)
                .output()
                .expect("cargo metadata");
            assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
            let data: Value = serde_json::from_slice(&out.stdout).unwrap();
            let packages: std::collections::HashMap<&str, &Value> = data["packages"]
                .as_array()
                .unwrap()
                .iter()
                .map(|p| (p["id"].as_str().unwrap(), p))
                .collect();
            let nodes: std::collections::HashMap<&str, &Value> = data["resolve"]["nodes"]
                .as_array()
                .unwrap()
                .iter()
                .map(|n| (n["id"].as_str().unwrap(), n))
                .collect();
            let mut pending: Vec<&str> = packages
                .iter()
                .filter(|(_, p)| p["name"] == "setika-app")
                .map(|(id, _)| *id)
                .collect();
            let mut seen = std::collections::HashSet::new();
            let mut missing = Vec::new();
            while let Some(id) = pending.pop() {
                if !seen.insert(id) {
                    continue;
                }
                let package = packages[id];
                let name = format!(
                    "{} {}",
                    package["name"].as_str().unwrap(),
                    package["version"].as_str().unwrap()
                );
                if !package["source"].is_null() && !listed.contains(name.as_str()) {
                    missing.push(name);
                }
                for dep in nodes[id]["deps"].as_array().unwrap() {
                    if dep["dep_kinds"].as_array().unwrap().iter().any(|k| k["kind"].is_null()) {
                        pending.push(dep["pkg"].as_str().unwrap());
                    }
                }
            }
            assert!(
                missing.is_empty(),
                "{target}: kjør `python3 ui/scripts/licenses.py`; mangler {missing:?}"
            );
        }
    }

    /// E38 (4): Windows-pakken er bare NSIS per bruker (ingen MSI som krever administrator), på norsk.
    /// Leser konfigen slik `tauri build` gjør for Windows: `tauri.conf.json` flettet med
    /// `tauri.windows.conf.json`.
    #[test]
    fn windows_bundle_is_per_user_nsis_in_norwegian() {
        use tauri::utils::config::{BundleTarget, BundleType, NSISInstallerMode, parse::read_from};
        use tauri::utils::platform::Target;
        let dir = Path::new(env!("CARGO_MANIFEST_DIR"));
        let (value, _) = read_from(Target::Windows, dir).expect("konfigen kan leses");
        let config: tauri::utils::config::Config =
            serde_json::from_value(value).expect("gyldig konfig");
        let BundleTarget::List(targets) = &config.bundle.targets else {
            panic!("Windows skal ha en liste med pakkeformater, ikke {:?}", config.bundle.targets);
        };
        assert!(matches!(targets.as_slice(), [BundleType::Nsis]), "{targets:?}");
        let nsis = config.bundle.windows.nsis.expect("NSIS-oppsett");
        assert!(matches!(nsis.install_mode, NSISInstallerMode::CurrentUser));
        assert_eq!(nsis.languages.as_deref(), Some(&["Norwegian".to_string()][..]));
        assert!(!nsis.display_language_selector);
        // #121: avinstalleringen fjerner den tomme nøkkelen for hver endelse; hooken har navnene
        // fra filtilknytningen, så de må følge den.
        let hooks = nsis.installer_hooks.expect("installerHooks");
        let hooks = fs::read_to_string(dir.join(hooks)).expect("hooken finnes");
        let associations = config.bundle.file_associations.expect("filtilknytning");
        for association in &associations {
            let class = association.name.as_deref().expect("klassenavn");
            assert!(hooks.contains(&format!("\"{class}_backup\"")), "{class}");
            // Eieren før avinstalleringen sammenlignes med Setikas egen klasse.
            assert!(hooks.contains(&format!("$SetikaEier != \"{class}\"")), "{class}");
            for ext in &association.ext {
                assert!(hooks.contains(&format!("Software\\Classes\\.{}\"", ext.0)), "{}", ext.0);
            }
        }
        // Tauri skriver sikkerhetskopien tilbake før POSTUNINSTALL, så eieren leses før.
        assert!(hooks.contains("!macro NSIS_HOOK_PREUNINSTALL"));
        assert!(hooks.contains("!macro NSIS_HOOK_POSTUNINSTALL"));
        // macOS og Linux beholder sine formater.
        let (value, _) = read_from(Target::MacOS, dir).expect("konfigen kan leses");
        let config: tauri::utils::config::Config =
            serde_json::from_value(value).expect("gyldig konfig");
        assert!(matches!(config.bundle.targets, BundleTarget::All));
    }

    #[test]
    fn only_the_links_in_the_about_view_and_the_feedback_form_open_and_never_during_an_exam() {
        let repo = "https://github.com/atseland/Setika";
        assert!(NOTICE.contains(repo), "NOTICE har lenken til repoet");
        for url in [repo, STATEMENT_URL, FEEDBACK_URL] {
            assert_eq!(allowed_link(false, url), Ok(()), "{url}");
            assert_eq!(allowed_link(true, url), Err(msg!("exam.noLinks")), "{url}");
        }
        for other in [
            "https://example.com",
            "https://github.com",
            "file:///etc/passwd",
            "",
            "https://cas.lektorseland.no/tilbakemelding/",
            "https://cas.lektorseland.no/tilbakemelding/?fra=app&x=1",
        ] {
            assert_eq!(allowed_link(false, other), Err(msg!("app.badLink")), "{other}");
        }
    }

    /// Appens tilstand uten en app.
    fn state(host: Host) -> (AppState, Inbox) {
        let (jobs, inbox) = mpsc::channel();
        let exam = AtomicBool::new(host.exam_active());
        let state = AppState {
            host: Arc::new(Mutex::new(host)),
            jobs: Mutex::new(jobs),
            title: Mutex::default(),
            exam,
            language: Mutex::default(),
            dialogs: DialogCount::default(),
            check_interface: AtomicBool::new(false),
        };
        (state, inbox)
    }

    /// Kjør det som står i køen, og gi verten tilbake.
    fn run_queued((state, inbox): (AppState, Inbox)) -> Arc<Mutex<Host>> {
        let host = Arc::clone(&state.host);
        drop(state);
        engine::run(&inbox, &host, rpc::call, |_| {});
        host
    }

    fn folder(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("setika-app-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        dir
    }

    fn edit(host: &Mutex<Host>) {
        rpc::call(
            &mut lock(host),
            "cas_eval",
            json!({ "row": 1, "text": "A = (1, 1)", "mode": "exact" }),
        )
        .unwrap();
    }

    #[test]
    fn closing_checks_the_interface_once_python_has_been_used() {
        // Et lagret dokument lukkes rett ut, til Python-panelet har vært i bruk. Da kan et utkast
        // ligge i grensesnittet uten at motoren vet om det, så grensesnittet sjekker først.
        let (state, _inbox) = state(Host::new(None));
        assert_eq!(on_close(&state), OnClose::Close);
        state.check_interface.store(true, Ordering::SeqCst);
        assert_eq!(on_close(&state), OnClose::Ask(CloseRequest { verify: true }));
        // Med ulagrede endringer spør grensesnittet som før.
        edit(&state.host);
        assert_eq!(on_close(&state), OnClose::Ask(CloseRequest { verify: false }));
    }

    #[test]
    fn closing_is_answered_from_the_document_without_waiting_for_the_engine() {
        let (state, _inbox) = state(Host::new(None));
        assert_eq!(closing(&state), Closing::Allow);
        edit(&state.host);
        assert_eq!(closing(&state), Closing::Ask);
        // Holder motoren låsen, ventes det ikke på den.
        let busy = lock(&state.host);
        assert_eq!(closing(&state), Closing::Ask);
        state.exam.store(true, Ordering::SeqCst);
        assert_eq!(closing(&state), Closing::Refuse);
        drop(busy);
    }

    #[test]
    fn closing_is_refused_during_an_exam_even_with_nothing_to_save() {
        let mut host = Host::with_exam(None, true);
        host.start_exam(false, 0).unwrap();
        let (state, _inbox) = state(host);
        assert_eq!(closing(&state), Closing::Refuse);
    }

    #[test]
    fn a_reported_window_event_reaches_the_exam_log_through_the_queue() {
        let mut host = Host::with_exam(None, true);
        host.start_exam(false, 0).unwrap();
        let app = state(host);
        app.0.report(ExamEventKind::FocusLost);
        let host = run_queued(app);
        assert_eq!(lock(&host).exam_status().counts.focus_losses, 1);
    }

    #[test]
    fn the_regular_backup_is_a_command_the_engine_knows() {
        let dir = folder("autosave");
        let app = state(Host::new(Some(dir.clone())));
        edit(&app.0.host);
        app.0.queue().send(autosave_job()).unwrap();
        drop(run_queued(app));
        assert!(Host::new(Some(dir.clone())).recoverable().is_some());
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn a_failing_backup_warns_once_until_it_works_again() {
        // Datamappen lar seg ikke lage: det ligger en fil der.
        let dir = folder("autosave-feiler");
        fs::write(&dir, "").unwrap();
        let (state, inbox) = state(Host::new(Some(dir.clone())));
        edit(&state.host);
        let jobs = state.queue();
        let backups = |n: usize| (0..n).for_each(|_| jobs.send(autosave_job()).unwrap());
        backups(3);
        let free = dir.clone();
        jobs.send(Message::Task(Box::new(move |_| fs::remove_file(free).unwrap()))).unwrap();
        backups(1);
        drop(jobs);
        let host = Arc::clone(&state.host);
        drop(state);
        let mut warning = backup::BackupWarning::default();
        let mut warned = Vec::new();
        engine::run(&inbox, &host, rpc::call, |seen| warned.push(warning.due(&seen)));
        // To kopier etter hverandre kan være slått sammen; den første feilen varsler, og bare den.
        assert_eq!(warned.iter().filter(|w| **w).count(), 1, "{warned:?}");
        assert!(warned[0]);
        // Låsen på kopien slippes, så den kan finnes igjen.
        drop(host);
        assert!(Host::new(Some(dir.clone())).recoverable().is_some(), "den siste ble tatt");
        let _ = fs::remove_dir_all(dir);
    }
}
