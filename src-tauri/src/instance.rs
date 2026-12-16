//! Bare én kopi av appen (B28, brukerens valg 2026-12-15, Q22). `tauri-plugin-single-instance`
//! registreres før alle andre pluginer og gir argumentene fra en ny oppstart til den som kjører
//! ([`arrived`]), så den nye prosessen avslutter.
//!
//! På Windows (navngitt mutex) og Linux (navn på D-Bus, `DoNotQueue`) tar pluginen eierskapet
//! atomisk. På macOS gjør den ikke det i 2.5.5: den ser etter sokkelen og binder den etterpå på en
//! annen tråd, så to prosesser startet samtidig kan begge fortsette. Der avgjør en fillås i
//! datamappen eieren før pluginen settes opp (`mac`). Uten sesjonsbuss på Linux starter pluginen
//! appen som vanlig, og da kan flere kopier kjøre.

use std::path::Path;

use tauri::{Builder, Context, Wry};

use crate::launch::{arrived, from_args};
use crate::selftest;

/// Gi kopien identiteten sin, og la den være alene om den. Må kalles før alle andre pluginer
/// registreres, så en ny prosess avslutter før noe annet starter.
pub(crate) fn single_instance(builder: Builder<Wry>, context: &mut Context<Wry>) -> Builder<Wry> {
    let instance = selftest::e2e_instance();
    let (identifier, alone) = identity(
        &context.config().identifier,
        cfg!(debug_assertions),
        selftest::temp_data(),
        instance.as_deref(),
    );
    context.config_mut().identifier = identifier;
    if !alone {
        return builder;
    }
    #[cfg(target_os = "macos")]
    mac::claim_or_hand_over(&context.config().identifier);
    builder.plugin(tauri_plugin_single_instance::init(|app, args, cwd| {
        arrived(app, from_args(args, Path::new(&cwd)));
    }))
}

/// Identiteten en kopi går under, og om den skal være alene om den. Et utviklingsbygg (`debug`) har
/// sin egen identitet, og dermed sin egen datamappe, så det verken gir filer til eller avslutter for
/// den installerte appen. e2e og selvtesten (`temp_data`) kjører flere kopier samtidig og er utenfor,
/// med mindre testen ber om et eget navn ([`selftest::e2e_instance`]).
fn identity(base: &str, debug: bool, temp_data: bool, instance: Option<&str>) -> (String, bool) {
    let mut identifier = base.to_owned();
    for part in debug.then_some("dev").into_iter().chain(instance) {
        identifier.push('.');
        identifier.push_str(part);
    }
    (identifier, instance.is_some() || !temp_data)
}

#[cfg(target_os = "macos")]
mod mac {
    use std::fs::{self, File, OpenOptions, TryLockError};
    use std::io::{self, Write};
    use std::os::unix::net::UnixStream;
    use std::path::{Path, PathBuf};
    use std::time::{Duration, Instant};

    use crate::selftest;

    /// Så lenge venter en ny prosess på at eieren skal ta imot, før den gir opp.
    const WAIT: Duration = Duration::from_secs(10);

    enum Lock {
        /// Vår så lenge fila er åpen.
        Ours(File),
        Taken,
        /// Låsen kan ikke brukes, for eksempel på et filsystem uten låser.
        Unavailable(io::Error),
    }

    fn lock(path: &Path) -> Lock {
        let file = match OpenOptions::new().create(true).truncate(false).write(true).open(path) {
            Ok(file) => file,
            Err(e) => return Lock::Unavailable(e),
        };
        match file.try_lock() {
            Ok(()) => Lock::Ours(file),
            Err(TryLockError::WouldBlock) => Lock::Taken,
            Err(TryLockError::Error(e)) => Lock::Unavailable(e),
        }
    }

    /// Datamappen låsen ligger i: appens (`app_data_dir`), eller e2e sin midlertidige, som kopiene i
    /// en test deler.
    fn data_dir(identifier: &str) -> Option<PathBuf> {
        if selftest::temp_data() {
            let given = selftest::e2e_temp_data().map(PathBuf::from).filter(|dir| dir.is_dir());
            return Some(given.unwrap_or_else(std::env::temp_dir));
        }
        dirs::data_dir().map(|dir| dir.join(identifier))
    }

    /// Bli den eneste kopien. Eier en annen, får den argumentene våre og vi avslutter: denne
    /// funksjonen kommer da aldri tilbake, så pluginen settes aldri opp i en kopi nummer to (den
    /// ville slettet eierens sokkel når den ikke får svar). Går ikke låsen å bruke, starter appen
    /// som vanlig.
    pub(super) fn claim_or_hand_over(identifier: &str) {
        let Some(dir) = data_dir(identifier) else { return };
        let path = dir.join(format!("{identifier}.lock"));
        // Samme navn som i pluginen (`platform_impl/macos.rs`, 2.5.5, som derfor er låst i
        // `Cargo.toml`).
        let socket = PathBuf::from(format!("/tmp/{}_si.sock", identifier.replace(['.', '-'], "_")));
        let deadline = Instant::now() + WAIT;
        loop {
            match fs::create_dir_all(&dir).map_or_else(Lock::Unavailable, |()| lock(&path)) {
                // Holdes til prosessen dør.
                Lock::Ours(file) => return std::mem::forget(file),
                Lock::Unavailable(e) => {
                    return eprintln!("Kan ikke låse {}: {e}", path.display());
                }
                Lock::Taken => {}
            }
            // Eieren binder sokkelen en stund etter at den har tatt låsen, så prøv til den svarer.
            if hand_over(&socket).is_ok() {
                std::process::exit(0);
            }
            if Instant::now() >= deadline {
                eprintln!("SkoleCAS kjører alt, men tar ikke imot.");
                std::process::exit(1);
            }
            std::thread::sleep(Duration::from_millis(50));
        }
    }

    /// Argumentene i pluginens format: arbeidsmappen, to nullbytes, og argumentene skilt med en.
    fn hand_over(socket: &Path) -> io::Result<()> {
        let mut stream = UnixStream::connect(socket)?;
        let cwd = std::env::current_dir().unwrap_or_default();
        let args: Vec<_> = std::env::args_os().map(|a| a.to_string_lossy().into_owned()).collect();
        let message = format!("{}\0\0{}", cwd.to_string_lossy(), args.join("\0"));
        stream.write_all(message.as_bytes())
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn only_one_holds_the_lock_at_a_time() {
            let dir = tempfile::tempdir().unwrap();
            let path = dir.path().join("kopi.lock");
            let Lock::Ours(first) = lock(&path) else { panic!("den første får låsen") };
            assert!(matches!(lock(&path), Lock::Taken));
            drop(first);
            assert!(matches!(lock(&path), Lock::Ours(_)), "fri når eieren er borte");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::identity;

    #[test]
    fn a_development_build_never_shares_the_identity_of_the_installed_app() {
        let of = |debug, temp_data, instance| identity("no.x.app", debug, temp_data, instance);
        assert_eq!(of(false, false, None), ("no.x.app".to_owned(), true));
        assert_eq!(of(true, false, None), ("no.x.app.dev".to_owned(), true));
        // e2e og selvtesten er utenfor, med mindre testen gir kopiene et eget navn.
        assert!(!of(true, true, None).1);
        assert_eq!(of(true, true, Some("t1")), ("no.x.app.dev.t1".to_owned(), true));
    }
}
