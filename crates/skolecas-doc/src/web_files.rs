//! Filene filkommandoene leser og skriver. På skrivebordet er det disken. I nettleseren
//! (WebAssembly) finnes ingen disk: filen brukeren valgte, legges her av `skolecas-web` før
//! kommandoen kjøres ([`web::put`]), og det kommandoen skrev, hentes ut etterpå og lastes ned
//! ([`web::take_written`]). Slik kjører filkommandoene samme kode i appen og i nettleseren.

use std::io;
use std::path::Path;

/// Inntil `max + 1` byte fra `path`, så kalleren ser om filen er for stor.
pub fn read_up_to(path: &Path, max: u64) -> io::Result<Vec<u8>> {
    #[cfg(target_arch = "wasm32")]
    {
        web::read_up_to(path, max)
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        use std::io::Read;
        let mut bytes = Vec::new();
        std::fs::File::open(path)?.take(max + 1).read_to_end(&mut bytes)?;
        Ok(bytes)
    }
}

/// Filene i nettleseren.
#[cfg(target_arch = "wasm32")]
pub mod web {
    use std::cell::RefCell;
    use std::collections::BTreeMap;
    use std::io;
    use std::path::{Path, PathBuf};

    thread_local! {
        /// Filer brukeren har valgt, som kommandoene kan lese.
        static CHOSEN: RefCell<BTreeMap<PathBuf, Vec<u8>>> = const { RefCell::new(BTreeMap::new()) };
        /// Det som er skrevet siden sist [`take_written`], i rekkefølge.
        static WRITTEN: RefCell<Vec<(PathBuf, Vec<u8>)>> = const { RefCell::new(Vec::new()) };
    }

    /// Gjør en fil brukeren har valgt, lesbar på `path`.
    pub fn put(path: PathBuf, bytes: Vec<u8>) {
        CHOSEN.with(|c| c.borrow_mut().insert(path, bytes));
    }

    /// Glem filen på `path`.
    pub fn remove(path: &Path) {
        CHOSEN.with(|c| c.borrow_mut().remove(path));
    }

    /// Alt som er skrevet siden forrige gang.
    pub fn take_written() -> Vec<(PathBuf, Vec<u8>)> {
        WRITTEN.with(|w| std::mem::take(&mut *w.borrow_mut()))
    }

    pub(crate) fn write(path: &Path, data: &[u8]) {
        WRITTEN.with(|w| w.borrow_mut().push((path.to_owned(), data.to_vec())));
    }

    pub(crate) fn read_up_to(path: &Path, max: u64) -> io::Result<Vec<u8>> {
        CHOSEN.with(|c| match c.borrow().get(path) {
            Some(bytes) => {
                let end = bytes.len().min(usize::try_from(max).unwrap_or(usize::MAX) + 1);
                Ok(bytes[..end].to_vec())
            }
            None => Err(io::ErrorKind::NotFound.into()),
        })
    }

    pub(crate) fn len(path: &Path) -> io::Result<u64> {
        CHOSEN.with(|c| match c.borrow().get(path) {
            Some(bytes) => Ok(bytes.len() as u64),
            None => Err(io::ErrorKind::NotFound.into()),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_at_most_one_byte_past_the_limit() {
        let path = std::env::temp_dir().join(format!("skolecas-read-up-to-{}", std::process::id()));
        std::fs::write(&path, b"0123456789").unwrap();
        assert_eq!(read_up_to(&path, 3).unwrap(), b"0123");
        assert_eq!(read_up_to(&path, 100).unwrap(), b"0123456789");
        let _ = std::fs::remove_file(&path);
        assert_eq!(read_up_to(&path, 3).unwrap_err().kind(), io::ErrorKind::NotFound);
    }
}
