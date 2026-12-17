//! Autolagring, gjenoppretting og listen over nylig brukte filer.

use setika_expr::msg;
use std::fs::{self, File, OpenOptions, TryLockError};
use std::io;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use serde::{Deserialize, Serialize};

use crate::file::write_atomic;
use crate::{DocError, Document, load, save};

/// Så mange filer huskes i listen over nylig brukte.
pub const MAX_RECENT_FILES: usize = 10;

const RECENT_FILE: &str = "recent.json";

fn create_dir(dir: &Path) -> Result<(), DocError> {
    fs::create_dir_all(dir).map_err(|source| DocError::Io { path: dir.to_owned(), source })
}

const COPY_PREFIX: &str = "autosave-";
const COPY_SUFFIX: &str = ".setika";
const LOCK_SUFFIX: &str = ".lock";

/// Sikkerhetskopien til én økt (ett vindu eller én prosess). Hver økt har sin egen fil,
/// `autosave-<id>.setika`, og eier den med en lås på `autosave-<id>.lock` som operativsystemet
/// slipper når økten slutter, også ved krasj. Dermed kan to økter (to vinduer, to maskiner mot
/// samme mappe) aldri tilby eller slette hverandres kopi: en kopi er foreldreløs først når låsen
/// kan tas ([`orphans`]).
#[derive(Debug)]
pub struct Autosave {
    dir: PathBuf,
    id: String,
    /// Holdes åpen så lenge økten lever.
    lock: Option<File>,
}

fn copy_path(dir: &Path, id: &str) -> PathBuf {
    dir.join(format!("{COPY_PREFIX}{id}{COPY_SUFFIX}"))
}

fn lock_path(dir: &Path, id: &str) -> PathBuf {
    dir.join(format!("{COPY_PREFIX}{id}{LOCK_SUFFIX}"))
}

impl Autosave {
    /// Gi økten en egen kopi og ta låsen på den. Mappen opprettes ved behov. Idene sorteres etter
    /// opprettelsestid, så den eldste foreldreløse kopien tilbys først.
    pub fn create(dir: &Path) -> Result<Autosave, DocError> {
        static COUNTER: AtomicU64 = AtomicU64::new(0);
        create_dir(dir)?;
        let io_error = |source| DocError::Io { path: dir.to_owned(), source };
        loop {
            let millis = web_time::SystemTime::now()
                .duration_since(web_time::UNIX_EPOCH)
                .map_or(0, |since| since.as_millis());
            let n = COUNTER.fetch_add(1, Ordering::Relaxed);
            let id = format!("{millis:015}-{}-{n}", std::process::id());
            let lock =
                match OpenOptions::new().write(true).create_new(true).open(lock_path(dir, &id)) {
                    Ok(lock) => lock,
                    Err(error) if error.kind() == io::ErrorKind::AlreadyExists => continue,
                    Err(error) => return Err(io_error(error)),
                };
            // Noen andre har allerede låst filen vi nettopp laget: ta et nytt navn. Har filsystemet
            // ingen låser, avgjør [`orphans`] eierskapet ved å se om prosessen med PID-en i navnet lever.
            if lock_retrying(|| lock.try_lock())
                .is_err_and(|e| matches!(e, TryLockError::WouldBlock))
            {
                continue;
            }
            return Ok(Autosave { dir: dir.to_owned(), id, lock: Some(lock) });
        }
    }

    /// Der kopien til denne økten ligger.
    pub fn path(&self) -> PathBuf {
        copy_path(&self.dir, &self.id)
    }

    /// Skriv kopien. Er den allerede der, erstattes den helt eller blir stående.
    pub fn write(&self, document: &Document) -> Result<(), DocError> {
        save(document, self.path())
    }

    /// Fjern kopien, f.eks. etter en vellykket lagring. Greit om den ikke finnes.
    pub fn discard(&self) -> Result<(), DocError> {
        let path = self.path();
        match fs::remove_file(&path) {
            Err(source) if source.kind() != io::ErrorKind::NotFound => {
                Err(DocError::Io { path, source })
            }
            _ => Ok(()),
        }
    }
}

impl Drop for Autosave {
    /// Ved vanlig avslutning uten kopi ryddes låsfilen. Finnes en kopi (økten avsluttes med
    /// ulagrede endringer), blir begge liggende, og neste økt tilbyr kopien.
    fn drop(&mut self) {
        if !self.path().exists() {
            // Filen må være lukket før den kan fjernes på Windows.
            drop(self.lock.take());
            let _ = fs::remove_file(lock_path(&self.dir, &self.id));
        }
    }
}

/// En kopi etter en økt som ikke lever lenger.
#[derive(Debug)]
pub struct Orphan {
    dir: PathBuf,
    /// Filnavnet til kopien, f.eks. `autosave-…setika`.
    name: String,
    id: Option<String>,
    /// Låsen på kopien, så ingen annen økt tar den samtidig.
    lock: Option<File>,
}

impl Orphan {
    /// Filnavnet til kopien.
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Les kopien. En skadet kopi gir en feil.
    pub fn load(&self) -> Result<Document, DocError> {
        load(self.dir.join(&self.name))
    }

    /// Gjør kopien til `own` sin: flytt den dit og fjern låsfilen etter den gamle økten. Går
    /// flyttingen galt, blir kopien liggende der den er.
    pub fn adopt(self, own: &Autosave) -> io::Result<()> {
        fs::rename(self.dir.join(&self.name), own.path())?;
        self.release();
        Ok(())
    }

    /// Ferdig med kopien (flyttet til side eller overtatt): fjern låsfilen etter den gamle økten.
    pub fn release(mut self) {
        drop(self.lock.take());
        if let Some(id) = &self.id {
            let _ = fs::remove_file(lock_path(&self.dir, id));
        }
    }
}

/// PID-en i en id på formen `<15 sifre tidsstempel>-<pid>-<teller>`, som [`Autosave::create`]
/// lager. Alt annet er ikke vårt og gir `None`.
fn id_pid(id: &str) -> Option<u32> {
    let mut parts = id.split('-');
    let (millis, pid, n) = (parts.next()?, parts.next()?, parts.next()?);
    let digits = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit());
    if parts.next().is_some() || millis.len() != 15 || !digits(millis) || !digits(n) {
        return None;
    }
    if !digits(pid) {
        return None;
    }
    pid.parse().ok()
}

fn copy_id(name: &str) -> Option<&str> {
    let id = name.strip_prefix(COPY_PREFIX)?.strip_suffix(COPY_SUFFIX)?;
    id_pid(id).map(|_| id)
}

fn lock_id(name: &str) -> Option<&str> {
    let id = name.strip_prefix(COPY_PREFIX)?.strip_suffix(LOCK_SUFFIX)?;
    id_pid(id).map(|_| id)
}

/// Vanlig fil (ikke mappe eller lenke), uten å følge lenker.
fn is_regular_file(path: &Path) -> bool {
    fs::symlink_metadata(path).is_ok_and(|meta| meta.is_file())
}

/// Så gammel en låsfil må være før en annen økt rører den. Mellom at en økt lager låsfilen og
/// har tatt låsen (og lagt kopien), ser filen ut som en uten eier.
const LOCK_GRACE: std::time::Duration = std::time::Duration::from_secs(60);

fn is_young(path: &Path) -> bool {
    // Ukjent eller framtidig tidspunkt regnes som ung: da rører vi ikke filen.
    fs::symlink_metadata(path)
        .and_then(|meta| meta.modified())
        .ok()
        .and_then(|modified| modified.elapsed().ok())
        .is_none_or(|age| age < LOCK_GRACE)
}

/// Lever prosessen? `None` når det ikke kan avgjøres.
#[cfg(unix)]
fn process_alive(pid: u32) -> Option<bool> {
    let pid = rustix::process::Pid::from_raw(i32::try_from(pid).ok()?)?;
    match rustix::process::test_kill_process(pid) {
        Ok(()) => Some(true),
        Err(rustix::io::Errno::SRCH) => Some(false),
        // Finnes, men tilhører en annen bruker.
        Err(rustix::io::Errno::PERM) => Some(true),
        Err(_) => None,
    }
}

#[cfg(windows)]
fn process_alive(pid: u32) -> Option<bool> {
    use windows_sys::Win32::Foundation::{
        CloseHandle, ERROR_ACCESS_DENIED, ERROR_INVALID_PARAMETER, GetLastError,
    };
    use windows_sys::Win32::System::Threading::{
        GetExitCodeProcess, OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION,
    };
    const STILL_ACTIVE: u32 = 259;
    // SAFETY: rene Windows-kall med verdier vi eier; håndtaket lukkes før vi går ut.
    unsafe {
        let handle = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
        if handle.is_null() {
            return match GetLastError() {
                ERROR_INVALID_PARAMETER => Some(false),
                ERROR_ACCESS_DENIED => Some(true),
                _ => None,
            };
        }
        let mut code = 0u32;
        let ok = GetExitCodeProcess(handle, &mut code) != 0;
        CloseHandle(handle);
        ok.then_some(code == STILL_ACTIVE)
    }
}

/// Andre plattformer (WebAssembly): kan ikke avgjøres.
#[cfg(not(any(unix, windows)))]
fn process_alive(_pid: u32) -> Option<bool> {
    None
}

/// Så mange ganger en låsefeil (ikke «opptatt») prøves før filsystemet regnes som uten låser.
const LOCK_TRIES: usize = 3;

/// Ta låsen, og prøv igjen ved en feil som kan være forbigående (som et avbrutt systemkall), så en
/// økt ikke går uten lås av den grunn (E26 (5)). «Opptatt» og siste feil gis videre.
fn lock_retrying(
    mut try_lock: impl FnMut() -> Result<(), TryLockError>,
) -> Result<(), TryLockError> {
    let mut tries = 1;
    loop {
        match try_lock() {
            Err(TryLockError::Error(_)) if tries < LOCK_TRIES => tries += 1,
            result => return result,
        }
    }
}

/// Kan kopien overtas etter dette låseforsøket? Bare når låsen faktisk ble tatt, eller når
/// filsystemet ikke har låser og prosessen med PID-en i navnet bevislig er borte. Alt som ikke
/// kan avgjøres, gir nei: ukjent eierskap er ikke det samme som ingen eier.
fn takeable(lock: Result<(), TryLockError>, pid_alive: impl FnOnce() -> Option<bool>) -> bool {
    match lock {
        Ok(()) => true,
        Err(TryLockError::WouldBlock) => false,
        Err(TryLockError::Error(_)) => pid_alive() == Some(false),
    }
}

/// Kopiene i `dir` som ingen levende økt eier, eldste først: dem der låsen kan tas. En kopi en annen økt eier, tas aldri med. En låsfil uten kopi
/// etter en økt som er slutt, ryddes bort. Hver kopi som gis, er låst til den overtas eller
/// slippes.
pub fn orphans(dir: &Path) -> Vec<Orphan> {
    let Ok(entries) = fs::read_dir(dir) else { return Vec::new() };
    let mut copies = Vec::new();
    let mut ids = std::collections::BTreeSet::new();
    // Bare vanlige filer med navn vi selv har laget er våre;
    // alt annet i mappen, som et dokument kalt `autosave-eksamen.setika`, røres aldri.
    for entry in entries.flatten() {
        let Ok(name) = entry.file_name().into_string() else { continue };
        if !entry.file_type().is_ok_and(|kind| kind.is_file()) {
            continue;
        }
        if let Some(id) = copy_id(&name).or_else(|| lock_id(&name)) {
            ids.insert(id.to_owned());
        }
    }
    for id in ids {
        let lock_file = lock_path(dir, &id);
        let copy_exists = is_regular_file(&copy_path(dir, &id));
        let lock = if is_regular_file(&lock_file) {
            // En ung låsfil kan høre til en økt som ikke er ferdig med å ta den.
            if !copy_exists && is_young(&lock_file) {
                continue;
            }
            let Ok(lock) = OpenOptions::new().write(true).open(&lock_file) else { continue };
            if !takeable(lock_retrying(|| lock.try_lock()), || id_pid(&id).and_then(process_alive))
            {
                continue;
            }
            Some(lock)
        } else if fs::symlink_metadata(&lock_file).is_ok() {
            // Noe annet enn en vanlig fil på låsnavnet, også en lenke som peker ingen steder: ikke
            // vårt å røre (E26 (5)).
            continue;
        } else {
            // Ingen låsfil. En kopi har ellers alltid sin, så den kan være slettet under en økt som
            // lever (pause over `LOCK_GRACE` mellom `create_new` og `try_lock`, E26 (5)). Kopien tas
            // bare når prosessen med PID-en i navnet bevislig er borte.
            if id_pid(&id).and_then(process_alive) != Some(false) {
                continue;
            }
            None
        };
        let name = format!("{COPY_PREFIX}{id}{COPY_SUFFIX}");
        let orphan = Orphan { dir: dir.to_owned(), name, id: Some(id), lock };
        if copy_exists {
            copies.push(orphan);
        } else {
            orphan.release();
        }
    }
    copies
}

/// Flytt en uleselig fil til side som `navn.damaged`, så den hverken går tapt eller overskrives.
/// En eldre skadet kopi blir stående; da heter den nye `navn-2.damaged` og så videre.
pub fn set_aside(path: &Path) -> io::Result<PathBuf> {
    let stem = path.file_stem().unwrap_or_default().to_string_lossy().into_owned();
    for n in 1..1000 {
        let name = match n {
            1 => format!("{stem}.damaged"),
            _ => format!("{stem}-{n}.damaged"),
        };
        let to = path.with_file_name(name);
        // `symlink_metadata` regner også en lenke uten mål som opptatt.
        if fs::symlink_metadata(&to).is_err() {
            fs::rename(path, &to)?;
            return Ok(to);
        }
    }
    Err(io::Error::new(io::ErrorKind::AlreadyExists, msg!("file.tooManyDamaged")))
}

/// Nylig brukte filer, nyeste først.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct RecentFiles {
    files: Vec<PathBuf>,
}

impl RecentFiles {
    /// Les listen fra `dir`. En manglende eller skadet liste gir en tom liste.
    pub fn load(dir: &Path) -> Self {
        let mut recent: RecentFiles = fs::read(dir.join(RECENT_FILE))
            .ok()
            .and_then(|bytes| serde_json::from_slice(&bytes).ok())
            .unwrap_or_default();
        recent.files.truncate(MAX_RECENT_FILES);
        recent
    }

    /// Skriv listen til `dir`. Mappen opprettes ved behov.
    pub fn save(&self, dir: &Path) -> Result<(), DocError> {
        create_dir(dir)?;
        write_atomic(&dir.join(RECENT_FILE), &serde_json::to_vec_pretty(self)?)
    }

    /// Sett filen øverst i listen.
    pub fn add(&mut self, path: impl Into<PathBuf>) {
        let path = path.into();
        self.remove(&path);
        self.files.insert(0, path);
        self.files.truncate(MAX_RECENT_FILES);
    }

    pub fn remove(&mut self, path: &Path) {
        self.files.retain(|p| p != path);
    }

    pub fn files(&self) -> &[PathBuf] {
        &self.files
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn unsupported() -> Result<(), TryLockError> {
        Err(TryLockError::Error(io::Error::from(io::ErrorKind::Unsupported)))
    }

    #[test]
    fn unknown_ownership_is_never_taken() {
        assert!(takeable(Ok(()), || unreachable!()));
        assert!(!takeable(Err(TryLockError::WouldBlock), || unreachable!()));
        // Uten låser: bare når prosessen bevislig er borte.
        assert!(takeable(unsupported(), || Some(false)));
        assert!(!takeable(unsupported(), || Some(true)));
        assert!(!takeable(unsupported(), || None));
    }

    #[test]
    fn a_passing_lock_error_is_tried_again() {
        let failing = || TryLockError::Error(io::Error::from(io::ErrorKind::Interrupted));
        let mut answers = vec![Ok(()), Err(failing())];
        assert!(lock_retrying(|| answers.pop().unwrap()).is_ok(), "én feil, så låst");
        let mut calls = 0;
        let result = lock_retrying(|| {
            calls += 1;
            Err(failing())
        });
        assert!(matches!(result, Err(TryLockError::Error(_))) && calls == LOCK_TRIES);
        let mut calls = 0;
        let busy = lock_retrying(|| {
            calls += 1;
            Err(TryLockError::WouldBlock)
        });
        assert!(matches!(busy, Err(TryLockError::WouldBlock)) && calls == 1, "opptatt er svaret");
    }

    #[test]
    fn only_generated_names_count() {
        let id = "000001781000000-4242-7";
        assert_eq!(copy_id(&format!("autosave-{id}.setika")), Some(id));
        assert_eq!(lock_id(&format!("autosave-{id}.lock")), Some(id));
        assert_eq!(id_pid(id), Some(4242));
        for name in [
            "autosave-eksamen.setika",
            "autosave-.setika",
            "autosave-1-2-3.setika",
            "autosave-000001781000000-4242.setika",
            "autosave-000001781000000-4242-7-8.setika",
            "autosave-000001781000000-x-7.setika",
            "autosave-000001781000000--7.setika",
        ] {
            assert_eq!(copy_id(name), None, "{name}");
            assert_eq!(lock_id(&name.replace(".setika", ".lock")), None, "{name}");
        }
    }

    /// PID-en til en prosess som har avsluttet.
    #[cfg(any(unix, windows))]
    fn dead_pid() -> u32 {
        let mut child = std::process::Command::new(std::env::current_exe().unwrap())
            .arg("--list")
            .stdout(std::process::Stdio::null())
            .spawn()
            .unwrap();
        let pid = child.id();
        child.wait().unwrap();
        pid
    }

    // E26 (5): en kopi uten låsfil kan høre til en økt som lever; en lenke som låsfil er ingen lås.
    #[cfg(unix)]
    #[test]
    fn a_copy_without_its_lock_file_is_taken_only_from_a_process_that_is_gone() {
        let dir = std::env::temp_dir().join(format!("setika-orphans-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let live = format!("000001781000000-{}-1", std::process::id());
        let gone = format!("000001781000000-{}-1", dead_pid());
        let linked = format!("000001781000000-{}-2", dead_pid());
        for id in [&live, &gone, &linked] {
            fs::write(copy_path(&dir, id), b"kopi").unwrap();
        }
        std::os::unix::fs::symlink(dir.join("finnes-ikke"), lock_path(&dir, &linked)).unwrap();
        let found: Vec<String> = orphans(&dir).iter().map(|o| o.name().to_owned()).collect();
        assert_eq!(found, [format!("autosave-{gone}.setika")]);
        assert!(fs::symlink_metadata(lock_path(&dir, &linked)).is_ok(), "lenken står");
        let _ = fs::remove_dir_all(&dir);
    }

    #[cfg(any(unix, windows))]
    #[test]
    fn dead_and_live_processes_are_told_apart() {
        assert_eq!(process_alive(std::process::id()), Some(true));
        // En avsluttet barneprosess (og dens PID) er borte.
        assert_eq!(process_alive(dead_pid()), Some(false));
    }
}
