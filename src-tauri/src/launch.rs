//! Dokumenter operativsystemet ber appen åpne: dobbeltklikk i Utforsker eller Finder, «Åpne med» og
//! kommandolinja (L5-C-3). Appen kjører bare i én kopi (brukerens valg 2026-12-15, Q22): startes den
//! på nytt mens den kjører, gir `tauri-plugin-single-instance` argumentene til den som kjører, og den
//! nye prosessen avslutter. macOS gir fila fra Finder som `RunEvent::Opened`. Begge veiene ender i
//! [`arrived`].
//!
//! Skallet holder stien, og grensesnittet åpner den med samme flyt som Fil > Åpne (`ui/src/document/files.ts`,
//! `replacing`): først spørsmålet om ulagrede endringer, så `open` i motoren med eksamensreglene og
//! kontrollene av format og versjon i `Host::open`. Er fila alt åpen, hentes bare vinduet fram.
//! Stien går aldri gjennom grensesnittet, så `open` godtar fortsatt bare stier fra filvelgeren og
//! listen over nylig brukte.

use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use serde_json::{Value, json};
use skolecas_api::rpc::{self, FileChooser};
use skolecas_api::same_file;
use skolecas_api::{ErrorDto, Host};
use tauri::{AppHandle, Builder, Context, Emitter, Manager, Wry};

use crate::policy::FILTER;
use crate::{lock_plain, selftest};

/// Hendelsen som sier til grensesnittet at en fil venter (`launched_file`).
pub(crate) const OPEN_FILE: &str = "open-file";

/// Dokumentet som venter på å bli åpnet. Kommer det flere før grensesnittet har åpnet det første,
/// vinner det siste.
#[derive(Default)]
pub(crate) struct Launched(Mutex<Option<PathBuf>>);

impl Launched {
    pub(crate) fn new(path: Option<PathBuf>) -> Self {
        Self(Mutex::new(path))
    }

    fn set(&self, path: PathBuf) {
        *lock_plain(&self.0) = Some(path);
    }

    /// Venter en fil som skal åpnes? Er det `open`, fila dokumentet alt har, glemmes den: den skal
    /// verken leses på nytt eller gi spørsmål om ulagrede endringer.
    pub(crate) fn waiting(&self, open: Option<&Path>) -> bool {
        let mut waiting = lock_plain(&self.0);
        if waiting.as_deref().zip(open).is_some_and(|(asked, open)| same_file(asked, open)) {
            *waiting = None;
        }
        waiting.is_some()
    }

    pub(crate) fn take(&self) -> Option<PathBuf> {
        lock_plain(&self.0).take()
    }
}

/// Det første som er et SkoleCAS-dokument (samme endelse som filvelgeren i Fil > Åpne). Flere filer
/// på en gang gir den første; appen har ett dokument om gangen.
fn first_document(paths: impl IntoIterator<Item = PathBuf>) -> Option<PathBuf> {
    paths.into_iter().find(|path| {
        path.extension()
            .and_then(|e| e.to_str())
            .is_some_and(|e| FILTER.1.iter().any(|known| e.eq_ignore_ascii_case(known)))
    })
}

/// Dokumentet i kommandolinja `args` (med programmet først, som `std::env::args_os`). En relativ
/// sti regnes fra `cwd`, mappen programmet ble startet fra.
pub(crate) fn from_args<A: Into<OsString>>(
    args: impl IntoIterator<Item = A>,
    cwd: &Path,
) -> Option<PathBuf> {
    let path = first_document(args.into_iter().skip(1).map(|a| PathBuf::from(a.into())))?;
    Some(cwd.join(path))
}

/// Dokumentet i adressene macOS gir (`RunEvent::Opened`).
#[cfg(target_os = "macos")]
pub(crate) fn from_urls(urls: &[tauri::Url]) -> Option<PathBuf> {
    first_document(urls.iter().filter_map(|url| url.to_file_path().ok()))
}

/// Et dokument kom fra systemet, eller appen ble startet på nytt (da uten `path` om det ikke var med
/// en fil): legg fila klar, si fra til grensesnittet, og hent fram vinduet.
pub(crate) fn arrived(app: &AppHandle, path: Option<PathBuf>) {
    if let Some(path) = path {
        app.state::<Launched>().set(path);
        if let Err(e) = app.emit(OPEN_FILE, ()) {
            eprintln!("Kunne ikke si fra om fila som skal åpnes: {e}");
        }
    }
    if let Some(window) = app.get_webview_window(crate::MAIN_WINDOW) {
        let _ = window.unminimize();
        let _ = window.show();
        // e2e i bakgrunnen tar aldri fokus fra skrivebordet.
        if !selftest::background() {
            let _ = window.set_focus();
        }
    }
}

/// Bare én kopi av appen. Må registreres før alle andre pluginer, så den nye prosessen avslutter før
/// noe annet starter. e2e og selvtesten kjører flere kopier samtidig og skal aldri gi noe til
/// brukerens egen app, så de er utenfor, med mindre testen ber om en egen identitet
/// ([`selftest::e2e_instance`]).
pub(crate) fn single_instance(builder: Builder<Wry>, context: &mut Context<Wry>) -> Builder<Wry> {
    match selftest::e2e_instance() {
        Some(instance) => {
            let identifier = &mut context.config_mut().identifier;
            identifier.push('.');
            identifier.push_str(&instance);
        }
        None if selftest::temp_data() => return builder,
        None => {}
    }
    builder.plugin(tauri_plugin_single_instance::init(|app, args, cwd| {
        arrived(app, from_args(args, Path::new(&cwd)));
    }))
}

/// Filvelgeren for `open` når fila alt er valgt i systemet.
struct Chosen(PathBuf);

impl FileChooser for Chosen {
    fn open_path(&self) -> Option<PathBuf> {
        Some(self.0.clone())
    }

    fn save_path(&self, _: &str) -> Option<PathBuf> {
        None
    }
}

/// Åpne `path` med motorens `open`, som Fil > Åpne gjør når brukeren har valgt fila.
pub(crate) fn open(host: &Mutex<Host>, path: PathBuf) -> Result<Value, ErrorDto> {
    rpc::call_file(host, "open", json!({ "path": null }), &Chosen(path))
}

#[cfg(test)]
mod tests {
    use std::fs;

    use skolecas_api::rpc::lock;

    use super::*;

    #[test]
    fn the_document_on_the_command_line_is_found() {
        let cwd = Path::new("/elev");
        let found = |args: &[&str]| from_args(args.iter().copied(), cwd);
        // Utforsker gir en absolutt sti.
        #[cfg(windows)]
        assert_eq!(
            found(&["SkoleCAS.exe", r"C:\Lærer\Ola.skcas"]),
            Some(r"C:\Lærer\Ola.skcas".into())
        );
        #[cfg(not(windows))]
        assert_eq!(found(&["SkoleCAS", "/tmp/Ola.skcas"]), Some("/tmp/Ola.skcas".into()));
        // Relativ sti fra mappen appen ble startet i, og endelsen uten hensyn til store bokstaver.
        assert_eq!(found(&["SkoleCAS", "Ola.SKCAS"]), Some("/elev/Ola.SKCAS".into()));
        // Den første av flere, og ingenting uten et dokument.
        assert_eq!(found(&["SkoleCAS", "-v", "a.skcas", "b.skcas"]), Some("/elev/a.skcas".into()));
        assert_eq!(found(&["SkoleCAS"]), None);
        assert_eq!(found(&["SkoleCAS", "notater.txt"]), None);
        // Programmet selv er aldri dokumentet.
        assert_eq!(found(&["program.skcas"]), None);
    }

    fn folder(name: &str) -> PathBuf {
        let dir =
            std::env::temp_dir().join(format!("skolecas-launch-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    /// Et lagret dokument med én CAS-rad.
    fn saved(dir: &Path) -> PathBuf {
        let path = dir.join("Ola.skcas");
        let mut host = Host::new(None);
        host.session.cas_eval(1, "a = 1", skolecas_api::CasMode::Exact);
        host.save_to(path.clone()).unwrap();
        path
    }

    #[test]
    fn the_file_the_app_is_started_with_opens_like_file_open() {
        let dir = folder("open");
        let path = saved(&dir);
        let args = ["SkoleCAS.exe".into(), path.clone().into_os_string()];
        let launched = Launched::new(from_args(args, &dir));
        assert!(launched.waiting(None));
        let host = Mutex::new(Host::new(None));
        let opened = open(&host, launched.take().unwrap()).unwrap();
        assert_eq!(opened, json!({ "done": true }));
        assert!(!launched.waiting(None));
        let host = lock(&host);
        assert_eq!(host.path(), Some(path.as_path()));
        assert!(!host.dirty());
        drop(host);
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn the_file_that_is_already_open_is_not_opened_again() {
        let dir = folder("same");
        let path = saved(&dir);
        let other = dir.join("Kari.skcas");
        fs::copy(&path, &other).unwrap();
        // Samme fil skrevet på en annen måte, slik en relativ sti fra kommandolinja kan gi den.
        let again = dir.join(".").join("Ola.skcas");
        let launched = Launched::new(Some(again));
        assert!(!launched.waiting(Some(&path)));
        assert_eq!(launched.take(), None, "glemt");
        let launched = Launched::new(Some(other.clone()));
        assert!(launched.waiting(Some(&path)));
        assert_eq!(launched.take(), Some(other));
        let _ = fs::remove_dir_all(dir);
    }

    #[test]
    fn a_launched_file_gets_the_same_checks_as_file_open() {
        let dir = folder("checks");
        let broken = dir.join("ødelagt.skcas");
        fs::write(&broken, "ikke et dokument").unwrap();
        let host = Mutex::new(Host::new(None));
        assert!(open(&host, broken).is_err());
        assert_eq!(lock(&host).path(), None);
        // Under eksamen åpnes ingen filer.
        let path = saved(&dir);
        let mut examining = Host::with_exam(None, true);
        examining.start_exam(false, 0).unwrap();
        let host = Mutex::new(examining);
        assert!(open(&host, path).is_err());
        assert_eq!(lock(&host).path(), None);
        let _ = fs::remove_dir_all(dir);
    }
}
