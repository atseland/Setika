//! Autolagring, gjenoppretting og listen over nylig brukte filer.

use skolecas_expr::msg;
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

/// Navnet på kopien fra før hver økt fikk sin egen. En slik fil regnes som en foreldreløs kopi.
const LEGACY_COPY: &str = "autosave.skcas";
const COPY_PREFIX: &str = "autosave-";
const COPY_SUFFIX: &str = ".skcas";
const LOCK_SUFFIX: &str = ".lock";

/// Sikkerhetskopien til én økt (ett vindu eller én prosess). Hver økt har sin egen fil,
/// `autosave-<id>.skcas`, og eier den med en lås på `autosave-<id>.lock` som operativsystemet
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
            // En ny fil kan ikke være låst av andre. Støtter ikke filsystemet låser, brukes kopien
            // likevel; den kan da ikke skilles fra en foreldreløs ([`orphans`]).
            let _ = lock.try_lock();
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
    /// Filnavnet til kopien, f.eks. `autosave-…skcas`.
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

fn copy_id(name: &str) -> Option<&str> {
    name.strip_prefix(COPY_PREFIX)?.strip_suffix(COPY_SUFFIX).filter(|id| !id.is_empty())
}

fn lock_id(name: &str) -> Option<&str> {
    name.strip_prefix(COPY_PREFIX)?.strip_suffix(LOCK_SUFFIX).filter(|id| !id.is_empty())
}

/// Kopiene i `dir` som ingen levende økt eier, eldste først: kopien fra før hver økt fikk sin
/// egen, og dem der låsen kan tas. En kopi en annen økt eier, tas aldri med. En låsfil uten kopi
/// etter en økt som er slutt, ryddes bort. Hver kopi som gis, er låst til den overtas eller
/// slippes.
pub fn orphans(dir: &Path) -> Vec<Orphan> {
    let Ok(entries) = fs::read_dir(dir) else { return Vec::new() };
    let mut copies = Vec::new();
    let mut ids = std::collections::BTreeSet::new();
    for name in entries.flatten().filter_map(|e| e.file_name().into_string().ok()) {
        if name == LEGACY_COPY {
            copies.push(Orphan { dir: dir.to_owned(), name, id: None, lock: None });
        } else if let Some(id) = copy_id(&name).or_else(|| lock_id(&name)) {
            ids.insert(id.to_owned());
        }
    }
    for id in ids {
        let lock = match OpenOptions::new().write(true).open(lock_path(dir, &id)) {
            Ok(lock) => match lock.try_lock() {
                Ok(()) => Some(lock),
                // Eid av en levende økt.
                Err(TryLockError::WouldBlock) => continue,
                // Filsystemet har ingen låser: ingen kan eie den, så kopien regnes som foreldreløs.
                Err(TryLockError::Error(_)) => Some(lock),
            },
            // Ingen låsfil: ingen eier.
            Err(error) if error.kind() == io::ErrorKind::NotFound => None,
            Err(_) => continue,
        };
        let name = format!("{COPY_PREFIX}{id}{COPY_SUFFIX}");
        let orphan = Orphan { dir: dir.to_owned(), name, id: Some(id), lock };
        if copy_path(dir, orphan.id.as_deref().unwrap_or_default()).exists() {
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
