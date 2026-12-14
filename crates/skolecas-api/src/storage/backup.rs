//! Sikkerhetskopien i datamappen: den økten skriver mens brukeren jobber, og den en tidligere
//! økt etterlot. Hver økt har sin egen fil (`skolecas_doc::Autosave`), så to vinduer aldri tilbyr
//! eller sletter hverandres kopi.

use skolecas_doc::{Autosave, DocError, Document};
use skolecas_expr::Message;
use std::path::Path;

use crate::errors::Reason;
use crate::storage::appdata::AppData;

#[derive(Default)]
pub(crate) struct Backup {
    /// Kopien en tidligere økt etterlot, til brukeren har tatt stilling til den. Den er overtatt
    /// som denne øktens egen kopi (`own`), så den kan hverken tilbys eller slettes av andre.
    found: Option<Document>,
    /// Innholdsnummeret i den siste kopien som er skrevet.
    written: Option<u64>,
    /// Denne øktens kopi. Opprettes første gang noe skal skrives, eller når en kopi overtas.
    own: Option<Autosave>,
}

impl Backup {
    /// Se etter en kopi en tidligere økt etterlot, og ta den over. Er det flere, tilbys den eldste;
    /// de andre blir liggende til neste oppstart.
    pub(crate) fn find(dir: &Path, files: &mut AppData) -> Backup {
        let mut backup = Backup::default();
        for orphan in skolecas_doc::orphans(dir) {
            match orphan.load() {
                Ok(document) => {
                    // Kan kopien ikke overtas, blir den liggende og tilbys neste gang.
                    if let Ok(own) = Autosave::create(dir)
                        && orphan.adopt(&own).is_ok()
                    {
                        backup.found = Some(document);
                        backup.own = Some(own);
                    }
                    break;
                }
                Err(DocError::Io { source, .. })
                    if source.kind() == std::io::ErrorKind::NotFound =>
                {
                    orphan.release();
                }
                Err(_) => {
                    // En skadet kopi flyttes til side, så den ikke meldes igjen.
                    let name = orphan.name().to_owned();
                    files.set_aside(dir, &name);
                    orphan.release();
                }
            }
        }
        backup
    }

    /// Kopien brukeren ikke har tatt stilling til.
    pub(crate) fn found(&self) -> Option<&Document> {
        self.found.as_ref()
    }

    /// Brukeren vil ikke ha den. `true` hvis det var en.
    pub(crate) fn decline(&mut self) -> bool {
        self.found.take().is_some()
    }

    /// Den er lastet inn og er nå innholdet `revision`, som kopien på disk fortsatt står for.
    pub(crate) fn restored(&mut self, revision: u64) {
        self.found = None;
        self.written = Some(revision);
    }

    /// Skal innholdet `revision` kopieres nå? Er alt lagret (`dirty` usann), fjernes kopien her.
    /// Innholdet `suspect` skrives ikke. Etter skrivingen meldes det med [`Backup::written`].
    pub(crate) fn due(
        &mut self,
        dirty: bool,
        revision: u64,
        suspect: Option<u64>,
    ) -> Result<bool, Message> {
        // En kopi brukeren ikke har tatt stilling til, skal ikke overskrives.
        if self.found.is_some() {
            return Ok(false);
        }
        if !dirty {
            if self.written.take().is_some() {
                self.discard()?;
            }
            return Ok(false);
        }
        Ok(self.written != Some(revision) && suspect != Some(revision))
    }

    /// Skriv kopien. Mappen og denne øktens kopi opprettes ved behov.
    pub(crate) fn write(&mut self, dir: &Path, document: &Document) -> Result<(), DocError> {
        let own = match &mut self.own {
            Some(own) => own,
            none => none.insert(Autosave::create(dir)?),
        };
        own.write(document)
    }

    /// Innholdet `revision` er kopiert.
    pub(crate) fn written(&mut self, revision: u64) {
        self.written = Some(revision);
    }

    /// Fjern denne øktens kopi. En fra en tidligere økt som brukeren ikke har tatt stilling til,
    /// blir liggende.
    pub(crate) fn remove(&mut self) -> Result<(), Message> {
        self.written = None;
        if self.found.is_some() {
            return Ok(());
        }
        self.discard()
    }

    fn discard(&self) -> Result<(), Message> {
        self.own.as_ref().map_or(Ok(()), |own| own.discard().map_err(Reason::reason))
    }

    /// Der denne øktens kopi ligger, når den er opprettet.
    #[cfg(test)]
    pub(crate) fn path(&self) -> Option<std::path::PathBuf> {
        self.own.as_ref().map(Autosave::path)
    }

    /// Innholdet `revision` skal ikke kopieres igjen.
    pub(crate) fn skip(&mut self, revision: u64) {
        self.written = Some(revision);
    }
}
