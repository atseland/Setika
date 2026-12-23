//! Selvtestmodus (`SETIKA_SELFTEST=1`): appen starter som vanlig, men med en midlertidig
//! datamappe, og grensesnittet kjører `ui/src/selftest/` i webviewen. Resultatet sendes hit,
//! skrives til terminalen (én linje per sjekk), og appen avslutter med kode 0 eller 1.
//!
//! Kommandoene under er bare registrert i selvtestmodus; ellers svarer Tauri «command not found»,
//! og grensesnittet laster ikke selvtesten.

use std::ffi::OsStr;
use std::path::{Component, Path, PathBuf};
use std::sync::OnceLock;
use std::time::Duration;

use serde::{Deserialize, Serialize};
use tauri::AppHandle;

/// Hvor lenge selvtesten får kjøre før den regnes som hengt (exit-kode 2).
const TIMEOUT: Duration = Duration::from_secs(420);

/// Er selvtestmodus slått på?
pub fn enabled() -> bool {
    std::env::var_os("SETIKA_SELFTEST").is_some_and(|v| v == "1")
}

/// `SETIKA_E2E_TEMP_DATA` for e2e mot den ekte appen (`ui/e2e-app/`), bare i bygg med featuren
/// `e2e-webdriver`: `1` eller en mappe som den midlertidige datamappa lages i.
pub fn e2e_temp_data() -> Option<std::ffi::OsString> {
    if !cfg!(feature = "e2e-webdriver") {
        return None;
    }
    std::env::var_os("SETIKA_E2E_TEMP_DATA").filter(|v| !v.is_empty() && v != "0")
}

/// e2e av «bare én kopi» (`SETIKA_E2E_INSTANCE`): navnet testkopiene deler, lagt til appens
/// identitet, så de finner hverandre og aldri brukerens egen app eller en annen kjøring. Bare
/// sammen med [`e2e_temp_data`].
pub fn e2e_instance() -> Option<String> {
    e2e_temp_data()?;
    std::env::var("SETIKA_E2E_INSTANCE").ok().filter(|v| !v.is_empty())
}

/// Skal appen bruke en midlertidig datamappe? Selvtestmodus gjør det, og e2e mot den ekte appen
/// (`SETIKA_E2E_TEMP_DATA`) uten å starte selvtesten.
pub fn temp_data() -> bool {
    enabled() || e2e_temp_data().is_some()
}

/// Skal appen ligge i bakgrunnen uten å ta fokus fra skrivebordet (`SETIKA_E2E_BACKGROUND=1`, bare
/// i bygg med featuren `e2e-webdriver`)? Vinduet vises fortsatt, men uten fokus.
pub fn background() -> bool {
    cfg!(feature = "e2e-webdriver")
        && std::env::var_os("SETIKA_E2E_BACKGROUND").is_some_and(|v| v == "1")
}

/// Svaret neste filvelger gir i stedet for å vises (`e2e_next_path`). Bare i bygg med featuren
/// `e2e-webdriver`, som aldri sendes ut: en test kan ikke styre systemets filvelger.
#[cfg(feature = "e2e-webdriver")]
static NEXT_PATH: std::sync::Mutex<Option<Option<PathBuf>>> = std::sync::Mutex::new(None);

/// Svaret neste filvelger skal gi, hvis en test har satt det: en sti, eller `None` for «Avbryt».
/// Gjelder én velger.
#[cfg(feature = "e2e-webdriver")]
pub fn next_path() -> Option<Option<PathBuf>> {
    NEXT_PATH.lock().unwrap_or_else(std::sync::PoisonError::into_inner).take()
}

/// e2e: neste filvelger (lagre eller åpne) svarer `path` uten å vises; `null` er «Avbryt».
#[cfg(feature = "e2e-webdriver")]
#[tauri::command]
pub fn e2e_next_path(path: Option<String>) {
    *NEXT_PATH.lock().unwrap_or_else(std::sync::PoisonError::into_inner) =
        Some(path.map(PathBuf::from));
}

/// e2e av gjenopprettingen etter et krasj (`SETIKA_E2E_REUSE_DATA`, bare sammen med en mappe i
/// [`e2e_temp_data`]): navnet på datamappa en tidligere prosess laget i den mappa, som denne
/// prosessen bruker i stedet for en ny. Bare ett navn, ingen sti, så den kan aldri peke ut av
/// testens egen mappe, og heller aldri på brukerens datamappe. Ugyldig navn stopper appen.
pub fn e2e_reuse_data() -> Option<PathBuf> {
    let base = e2e_temp_data().filter(|v| v != "1")?;
    let name = std::env::var_os("SETIKA_E2E_REUSE_DATA").filter(|v| !v.is_empty())?;
    Some(reused_dir(Path::new(&base), &name).unwrap_or_else(|| {
        panic!("SETIKA_E2E_REUSE_DATA er ikke en datamappe selvtesten laget i {}", base.display())
    }))
}

/// Fila [`data_dir`] legger i hver mappe den lager, så en gjenbrukt mappe bevislig er en av dem.
const MARKER: &str = ".setika-selftest";

/// Mappa `name` i `base`, hvis den er en datamappe selvtesten har laget der: ett navn som
/// begynner med `setika-selftest-`, en ekte mappe, ikke en lenke, og med [`MARKER`] i.
fn reused_dir(base: &Path, name: &OsStr) -> Option<PathBuf> {
    let mut parts = Path::new(name).components();
    let (Some(Component::Normal(part)), None) = (parts.next(), parts.next()) else {
        return None;
    };
    if !part.to_str()?.starts_with("setika-selftest-") || !base.is_dir() {
        return None;
    }
    let dir = base.join(part);
    let real = |path: &Path, dir: bool| {
        std::fs::symlink_metadata(path).is_ok_and(|m| if dir { m.is_dir() } else { m.is_file() })
    };
    (real(&dir, true) && real(&dir.join(MARKER), false)).then_some(dir)
}

/// Datamappa denne kjøringen bruker, og om den laget den selv, så `cleanup` aldri sletter en mappe
/// som fantes fra før.
static DATA_DIR: OnceLock<(PathBuf, bool)> = OnceLock::new();

/// Den midlertidige datamappa: en ny, tom mappe som denne prosessen lager selv (`create_dir` feiler
/// hvis navnet finnes), så en mappe fra før gjenbrukes eller slettes aldri. Unntaket er
/// [`e2e_reuse_data`], og den slettes ikke av denne prosessen. Brukerens egen datamappe røres
/// aldri. Feiler det, stopper selvtesten her i stedet for å skrive et annet sted.
pub fn data_dir() -> PathBuf {
    DATA_DIR
        .get_or_init(|| {
            if let Some(dir) = e2e_reuse_data() {
                return (dir, false);
            }
            // e2e eier mappa selv og sletter den, også når appen avsluttes med signal (da kjører ikke
            // `cleanup`).
            let base = e2e_temp_data()
                .filter(|v| v != "1")
                .map(PathBuf::from)
                .filter(|p| p.is_dir())
                .unwrap_or_else(std::env::temp_dir);
            let nanos = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map_or(0, |d| d.subsec_nanos());
            for attempt in 0..100u32 {
                let dir = base
                    .join(format!("setika-selftest-{}-{nanos:09}-{attempt}", std::process::id()));
                match std::fs::create_dir(&dir) {
                    Ok(()) => {
                        if let Err(e) = std::fs::write(dir.join(MARKER), "") {
                            panic!("selvtesten fikk ikke merket datamappa {}: {e}", dir.display());
                        }
                        return (dir, true);
                    }
                    Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
                    Err(e) => panic!("selvtesten fikk ikke laget datamappa {}: {e}", dir.display()),
                }
            }
            panic!("selvtesten fant ikke et ledig navn for datamappa i {}", base.display())
        })
        .0
        .clone()
}

/// Fjern datamappa, men bare hvis denne kjøringen laget den.
pub fn cleanup() {
    if let Some((dir, true)) = DATA_DIR.get()
        && let Err(e) = std::fs::remove_dir_all(dir)
    {
        eprintln!("selvtesten fikk ikke slettet datamappa {}: {e}", dir.display());
    }
}

/// Avslutt med kode 2 hvis selvtesten henger.
pub fn watchdog(app: AppHandle) {
    std::thread::spawn(move || {
        std::thread::sleep(TIMEOUT);
        println!("SELFTEST TIDSAVBRUDD etter {} s", TIMEOUT.as_secs());
        app.exit(2);
    });
}

#[derive(Serialize)]
pub struct Config {
    dir: String,
    /// Sekunder vinduet står igjen etter siste sjekk (`SETIKA_SELFTEST_HOLD`), til skjermbilde.
    hold: u64,
}

#[derive(Deserialize)]
pub struct Check {
    name: String,
    ok: bool,
    detail: String,
    ms: u64,
}

/// Grensesnittet spør; at svaret finnes, betyr selvtestmodus.
#[tauri::command]
pub fn selftest_config() -> Config {
    let hold = std::env::var("SETIKA_SELFTEST_HOLD").ok().and_then(|v| v.parse().ok()).unwrap_or(0);
    Config { dir: data_dir().to_string_lossy().into_owned(), hold }
}

#[tauri::command]
pub fn selftest_log(line: String) {
    println!("SELFTEST   {line}");
}

/// Skriv resultatet og avslutt: 0 når alle sjekkene gikk, ellers 1.
#[tauri::command]
pub fn selftest_report(app: AppHandle, user_agent: String, checks: Vec<Check>) {
    println!("SELFTEST start: {user_agent}");
    for c in &checks {
        println!(
            "SELFTEST {} {} {} ({} ms)",
            if c.ok { "ok  " } else { "FEIL" },
            c.name,
            c.detail,
            c.ms
        );
    }
    let failed = checks.iter().filter(|c| !c.ok).count();
    println!("SELFTEST ferdig: {} sjekker, {failed} feil", checks.len());
    app.exit(i32::from(failed > 0 || checks.is_empty()));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn data_dir_is_new_and_only_it_is_removed() {
        // En mappe med det gamle navnet (bare pid) fantes fra før og skal stå urørt.
        let old = std::env::temp_dir().join(format!("setika-selftest-{}", std::process::id()));
        std::fs::create_dir_all(&old).unwrap();
        let dir = data_dir();
        assert_ne!(dir, old);
        let inside: Vec<_> =
            std::fs::read_dir(&dir).unwrap().map(|e| e.unwrap().file_name()).collect();
        assert_eq!(inside, [MARKER], "ny, med bare merket");
        assert_eq!(data_dir(), dir, "samme mappe hele kjøringen");
        cleanup();
        assert!(!dir.exists());
        assert!(old.is_dir(), "en mappe kjøringen ikke laget, slettes ikke");
        std::fs::remove_dir(&old).unwrap();
    }

    /// En ny mappe testen eier alene, slettet også når testen feiler.
    struct Own(PathBuf);

    impl Own {
        fn new() -> Own {
            let nanos = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map_or(0, |d| d.as_nanos());
            for n in 0..100u32 {
                let dir = std::env::temp_dir()
                    .join(format!("setika-reuse-test-{}-{nanos}-{n}", std::process::id()));
                match std::fs::create_dir(&dir) {
                    Ok(()) => return Own(dir),
                    Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
                    Err(e) => panic!("{}: {e}", dir.display()),
                }
            }
            panic!("fant ikke et ledig navn for testmappa")
        }
    }

    impl Drop for Own {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn a_reused_data_dir_is_only_one_made_in_the_tests_own_folder() {
        let own = Own::new();
        let base = &own.0;
        let made = base.join("setika-selftest-1-2-3");
        std::fs::create_dir(&made).unwrap();
        std::fs::write(made.join(MARKER), "").unwrap();
        std::fs::create_dir(base.join("annen")).unwrap();
        // Riktig navn, men ikke laget av selvtesten: uten merket.
        std::fs::create_dir(base.join("setika-selftest-umerket")).unwrap();
        // Merket er en mappe, ikke en fil.
        std::fs::create_dir_all(base.join("setika-selftest-falsk").join(MARKER)).unwrap();
        let name = |n: &str| reused_dir(base, OsStr::new(n));
        assert_eq!(name("setika-selftest-1-2-3"), Some(made.clone()));
        for bad in [
            "",
            ".",
            "..",
            "annen",
            "setika-selftest-finnes-ikke",
            "setika-selftest-umerket",
            "setika-selftest-falsk",
            "setika-selftest-1-2-3/..",
            "../setika-selftest-1-2-3",
            "/tmp/setika-selftest-1-2-3",
        ] {
            assert_eq!(name(bad), None, "{bad:?}");
        }
        let absolute = made.to_str().unwrap();
        assert_eq!(name(absolute), None, "en hel sti");
        #[cfg(unix)]
        {
            let link = base.join("setika-selftest-lenke");
            std::os::unix::fs::symlink(&made, &link).unwrap();
            assert_eq!(name("setika-selftest-lenke"), None, "en lenke");
        }
        assert_eq!(
            reused_dir(&made.join("finnes-ikke"), OsStr::new("setika-selftest-1-2-3")),
            None
        );
    }

    /// Uten featuren finnes kroken ikke, selv med miljøvariablene satt. Med featuren hoppes testen
    /// over: der leser andre tester miljøet.
    #[test]
    fn the_reuse_hook_is_off_without_the_e2e_feature() {
        if cfg!(feature = "e2e-webdriver") {
            return;
        }
        let base = std::env::temp_dir();
        // SAFETY: uten featuren leser ingen annen test disse variablene.
        unsafe {
            std::env::set_var("SETIKA_E2E_TEMP_DATA", &base);
            std::env::set_var("SETIKA_E2E_REUSE_DATA", "setika-selftest-1");
        }
        assert_eq!(e2e_temp_data(), None);
        assert_eq!(e2e_reuse_data(), None);
    }
}
