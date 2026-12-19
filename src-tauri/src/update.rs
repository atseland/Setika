//! Automatisk oppdatering (KR16, D354; `docs/utrulling.md`).
//!
//! Av til eieren har lagt inn offentlig nøkkel og adresse: pluginen registreres bare når den
//! flettede konfigen har `plugins.updater` med `pubkey` og `endpoints`
//! (`pakking/oppdatering/tauri.updater.conf.json`). Bygg for appbutikkene får aldri den konfigen.
//!
//! Når den er på, sjekkes adressen én gang ved oppstart, og en ny versjon lastes ned i bakgrunnen.
//! Den installeres først når appen avsluttes på vanlig måte, aldri midt i arbeidet og aldri under
//! eksamen (på Windows avslutter installasjonsprogrammet appen).
//!
//! Hvem bestemmer: skolen (styringsløsningen) går foran eleven, og eksamen går foran begge.
//! - Windows: `AutoUpdate` (DWORD, 0 eller 1) i `HKLM\Software\Policies\Setika`, ellers i
//!   `HKCU\Software\Policies\Setika`.
//! - macOS: nøkkelen `AutoUpdate` (bool) i en konfigurasjonsprofil for `no.setika.desktop`
//!   (managed preferences); bare en tvunget verdi teller.
//! - Linux: `{"autoUpdate": false}` i `/etc/setika/policy.json`.

use std::path::PathBuf;
use std::sync::Mutex;
use std::sync::atomic::Ordering;

use serde::Serialize;
use setika_api::{ErrorDto, msg};
use tauri::{AppHandle, Manager, State};
use tauri_plugin_updater::{Update, UpdaterExt};

use crate::{AppState, lock_plain};

/// Fila som sier at eleven har slått oppdateringen av, i appens datamappe.
const STUDENT_OFF: &str = "oppdatering-av";

/// Skal appen se etter og installere oppdateringer?
pub(crate) fn may_update(
    configured: bool,
    school: Option<bool>,
    student: bool,
    exam: bool,
) -> bool {
    configured && !exam && school.unwrap_or(student)
}

/// Har den flettede konfigen en nøkkel og minst én adresse?
pub(crate) fn configured(config: &tauri::Config) -> bool {
    let Some(updater) = config.plugins.0.get("updater") else { return false };
    let key = updater["pubkey"].as_str().is_some_and(|k| !k.trim().is_empty());
    let endpoints = updater["endpoints"].as_array().is_some_and(|e| !e.is_empty());
    key && endpoints
}

/// Det oppdateringen vet, lest én gang ved oppstart.
pub(crate) struct Updates {
    configured: bool,
    school: Option<bool>,
    student_off: Option<PathBuf>,
    /// En nedlastet versjon som venter på at appen avsluttes.
    ready: Mutex<Option<(Update, Vec<u8>)>>,
}

impl Updates {
    pub(crate) fn new(configured: bool, data_dir: Option<PathBuf>) -> Self {
        Self {
            configured,
            school: school_choice(),
            student_off: data_dir.map(|d| d.join(STUDENT_OFF)),
            ready: Mutex::default(),
        }
    }

    fn student(&self) -> bool {
        self.student_off.as_ref().is_none_or(|f| !f.exists())
    }

    fn allowed(&self, exam: bool) -> bool {
        may_update(self.configured, self.school, self.student(), exam)
    }
}

/// Det innstillingene viser.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct UpdateSettings {
    /// Har dette bygget automatisk oppdatering? Ellers vises ingenting om den.
    configured: bool,
    /// Er den på (skolens valg hvis den har ett, ellers elevens)?
    on: bool,
    /// Har skolen bestemt, så eleven ikke kan endre det?
    locked: bool,
}

#[tauri::command]
pub(crate) fn update_settings(updates: State<'_, Updates>) -> UpdateSettings {
    UpdateSettings {
        configured: updates.configured,
        on: updates.school.unwrap_or(updates.student()),
        locked: updates.school.is_some(),
    }
}

/// Elevens valg. Avvises når skolen har bestemt.
#[tauri::command]
pub(crate) fn set_auto_update(updates: State<'_, Updates>, on: bool) -> Result<(), ErrorDto> {
    updates.choose(on)
}

impl Updates {
    fn choose(&self, on: bool) -> Result<(), ErrorDto> {
        if self.school.is_some() {
            return Err(msg!("update.locked").into());
        }
        let Some(file) = &self.student_off else { return Err(msg!("update.noFolder").into()) };
        let written = if on {
            std::fs::remove_file(file).or_else(|e| match e.kind() {
                std::io::ErrorKind::NotFound => Ok(()),
                _ => Err(e),
            })
        } else {
            file.parent()
                .map_or(Ok(()), std::fs::create_dir_all)
                .and_then(|()| std::fs::write(file, ""))
        };
        written.map_err(crate::foreign)
    }
}

/// Se etter en ny versjon og last den ned i bakgrunnen, hvis det er lov nå.
pub(crate) fn start(app: &AppHandle) {
    let exam = app.state::<AppState>().exam.load(Ordering::SeqCst);
    if !app.state::<Updates>().allowed(exam) {
        return;
    }
    // Pluginen ber om administratorpassordet når den ikke kan skrive appen selv (macOS: appen i
    // /Programmer fra en MDM; Linux: .deb). Da oppdaterer styringsløsningen eller pakkesystemet.
    if !installable() {
        return;
    }
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        if let Err(e) = fetch(&app).await {
            eprintln!("Oppdateringen feilet: {e}");
        }
    });
}

async fn fetch(app: &AppHandle) -> tauri_plugin_updater::Result<()> {
    let updater = app.updater_builder().restart_after_install(false).build()?;
    let Some(update) = updater.check().await? else { return Ok(()) };
    let bytes = update.download(|_, _| {}, || {}).await?;
    *lock_plain(&app.state::<Updates>().ready) = Some((update, bytes));
    Ok(())
}

/// Installer en nedlastet versjon når appen avsluttes. Eleven eller skolen kan ha slått
/// oppdateringen av, eller en eksamen kan ha startet, siden den ble lastet ned.
pub(crate) fn install_on_exit(app: &AppHandle) {
    let Some(updates) = app.try_state::<Updates>() else { return };
    let exam = app.try_state::<AppState>().is_some_and(|s| s.exam.load(Ordering::SeqCst));
    if !updates.allowed(exam) {
        return;
    }
    if let Some((update, bytes)) = lock_plain(&updates.ready).take()
        && let Err(e) = update.install(bytes)
    {
        eprintln!("Kunne ikke installere oppdateringen: {e}");
    }
}

/// Kan brukeren selv skrive over appen? NSIS-pakken på Windows er alltid per bruker.
#[cfg(windows)]
fn installable() -> bool {
    true
}

/// `.app`-mappen og mappen den ligger i må være skrivbare (pluginen bytter ut hele mappen).
#[cfg(target_os = "macos")]
fn installable() -> bool {
    let Ok(exe) = std::env::current_exe() else { return false };
    // …/Setika.app/Contents/MacOS/setika-app
    let Some(bundle) = exe.ancestors().nth(3) else { return false };
    writable(bundle) && bundle.parent().is_some_and(writable)
}

/// Bare AppImage, og bare når fila er brukerens; `.deb` oppdateres av pakkesystemet.
#[cfg(target_os = "linux")]
fn installable() -> bool {
    std::env::var_os("APPIMAGE")
        .map(PathBuf::from)
        .is_some_and(|image| image.parent().is_some_and(writable))
}

#[cfg(any(target_os = "macos", target_os = "linux", test))]
fn writable(dir: &std::path::Path) -> bool {
    tempfile::tempfile_in(dir).is_ok()
}

/// Skolens valg fra styringsløsningen, eller `None` når den ikke har satt noe.
#[cfg(windows)]
fn school_choice() -> Option<bool> {
    use windows::Win32::System::Registry::{
        HKEY, HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, RRF_RT_REG_DWORD, RegGetValueW,
    };
    use windows::core::w;
    let read = |root: HKEY| {
        let mut value = 0u32;
        let mut size = size_of::<u32>() as u32;
        // SAFETY: `value` og `size` lever gjennom kallet, og bufferen er like stor som `size` sier.
        let status = unsafe {
            RegGetValueW(
                root,
                w!(r"Software\Policies\Setika"),
                w!("AutoUpdate"),
                RRF_RT_REG_DWORD,
                None,
                Some((&raw mut value).cast()),
                Some(&raw mut size),
            )
        };
        status.is_ok().then_some(value != 0)
    };
    read(HKEY_LOCAL_MACHINE).or_else(|| read(HKEY_CURRENT_USER))
}

#[cfg(target_os = "macos")]
fn school_choice() -> Option<bool> {
    use objc2_foundation::{NSString, NSUserDefaults};
    let defaults = NSUserDefaults::standardUserDefaults();
    let key = NSString::from_str("AutoUpdate");
    // Bare en verdi fra en konfigurasjonsprofil er tvunget; det eleven selv skriver med
    // `defaults write`, teller ikke.
    defaults.objectIsForcedForKey(&key).then(|| defaults.boolForKey(&key))
}

#[cfg(target_os = "linux")]
fn school_choice() -> Option<bool> {
    let text = std::fs::read_to_string("/etc/setika/policy.json").ok()?;
    linux_choice(&text)
}

#[cfg(any(target_os = "linux", test))]
fn linux_choice(text: &str) -> Option<bool> {
    let policy: serde_json::Value = serde_json::from_str(text).ok()?;
    policy["autoUpdate"].as_bool()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_school_decides_before_the_student_and_the_exam_before_both() {
        // Ikke satt opp: aldri.
        assert!(!may_update(false, Some(true), true, false));
        // Eleven bestemmer når skolen ikke har satt noe.
        assert!(may_update(true, None, true, false));
        assert!(!may_update(true, None, false, false));
        // Skolen går foran eleven, begge veier.
        assert!(!may_update(true, Some(false), true, false));
        assert!(may_update(true, Some(true), false, false));
        // Under eksamen: aldri.
        assert!(!may_update(true, Some(true), true, true));
    }

    #[test]
    fn the_shipped_config_has_no_updater() {
        use tauri::utils::config::parse::read_from;
        use tauri::utils::platform::Target;
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
        for target in [Target::MacOS, Target::Windows, Target::Linux] {
            let (value, _) = read_from(target, dir).unwrap();
            let config: tauri::Config = serde_json::from_value(value).unwrap();
            assert!(!configured(&config), "oppdateringen er av til eieren har lagt inn nøkkel");
        }
    }

    #[test]
    fn the_template_needs_a_key_and_an_address_before_it_counts() {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../pakking/oppdatering/tauri.updater.conf.json");
        let mut overlay: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
        let mut config = tauri::Config::default();
        config.plugins.0.insert("updater".into(), overlay["plugins"]["updater"].clone());
        assert!(!configured(&config), "malen har tom nøkkel");
        overlay["plugins"]["updater"]["pubkey"] = "nøkkel".into();
        config.plugins.0.insert("updater".into(), overlay["plugins"]["updater"].clone());
        assert!(configured(&config));
        // Én fast adresse uten variabler: bare IP-adresse, tid og User-Agent når tjeneren.
        let endpoints = overlay["plugins"]["updater"]["endpoints"].as_array().unwrap();
        assert_eq!(endpoints.len(), 1);
        assert!(!endpoints[0].as_str().unwrap().contains("{{"));
    }

    #[test]
    fn the_linux_policy_file_sets_or_leaves_the_choice() {
        assert_eq!(linux_choice(r#"{"autoUpdate": false}"#), Some(false));
        assert_eq!(linux_choice(r#"{"autoUpdate": true}"#), Some(true));
        assert_eq!(linux_choice("{}"), None);
        assert_eq!(linux_choice("ikke json"), None);
    }

    #[test]
    fn only_a_folder_the_user_can_write_counts_as_installable() {
        let dir = tempfile::tempdir().unwrap();
        assert!(writable(dir.path()));
        assert!(!writable(&dir.path().join("finnes-ikke")));
    }

    #[test]
    fn the_template_is_a_valid_updater_config() {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../pakking/oppdatering/tauri.updater.conf.json");
        let overlay: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
        let config: tauri_plugin_updater::Config =
            serde_json::from_value(overlay["plugins"]["updater"].clone()).unwrap();
        assert_eq!(config.windows.unwrap().install_mode.nsis_args(), ["/S"]);
    }

    #[test]
    fn the_student_choice_is_a_file_in_the_data_folder() {
        let dir = tempfile::tempdir().unwrap();
        let updates = Updates {
            configured: true,
            school: None,
            student_off: Some(dir.path().join(STUDENT_OFF)),
            ready: Mutex::default(),
        };
        assert!(updates.allowed(false));
        updates.choose(false).unwrap();
        assert!(dir.path().join(STUDENT_OFF).exists());
        assert!(!updates.allowed(false));
        updates.choose(true).unwrap();
        updates.choose(true).unwrap();
        assert!(updates.allowed(false));
        // Når skolen har bestemt, avvises elevens valg og ingenting skrives.
        let locked = Updates { school: Some(true), ..updates };
        assert_eq!(locked.choose(false).unwrap_err(), msg!("update.locked").into());
        assert!(!dir.path().join(STUDENT_OFF).exists());
    }
}
