//! Sikkerhetskopien i datamappen: den økten skriver mens brukeren jobber, og den en tidligere
//! økt etterlot. Hver økt har sin egen fil (`setika_doc::Autosave`), så to vinduer aldri tilbyr
//! eller sletter hverandres kopi.

use setika_doc::{Autosave, DocError, Document};
use setika_expr::Message;
use std::path::Path;

use crate::errors::Reason;
use crate::storage::appdata::AppData;

#[derive(Default)]
pub(crate) struct Backup {
    /// Kopien en tidligere økt etterlot, til brukeren har tatt stilling til den.
    found: Option<Document>,
    /// Filen til `found`, overtatt fra økten som etterlot den, så den hverken tilbys eller slettes
    /// av andre. Ved gjenoppretting blir den øktens egen kopi (`own`); kopien av arbeidet som var
    /// åpent, røres ikke av at en annen kopi tilbys (E26 (1)).
    pending: Option<Autosave>,
    /// Innholdsnummeret i den siste kopien som er skrevet.
    written: Option<u64>,
    /// Denne øktens kopi. Opprettes første gang noe skal skrives, eller når en kopi overtas.
    own: Option<Autosave>,
}

impl Backup {
    /// Se etter en kopi en tidligere økt etterlot, og ta den over. Er det flere, tilbys den eldste;
    /// de neste tilbys etter hvert som brukeren tar stilling ([`Backup::look`]).
    pub(crate) fn find(dir: &Path, files: &mut AppData) -> Backup {
        let mut backup = Backup::default();
        backup.look(dir, files);
        backup
    }

    /// Se etter neste kopi en tidligere økt etterlot, når den forrige er besvart.
    pub(crate) fn look(&mut self, dir: &Path, files: &mut AppData) {
        if self.found.is_some() {
            return;
        }
        for orphan in setika_doc::orphans(dir) {
            match orphan.load() {
                Ok(document) => {
                    // Kan kopien ikke overtas, blir den liggende og tilbys neste gang.
                    if let Ok(adopted) = Autosave::create(dir)
                        && orphan.adopt(&adopted).is_ok()
                    {
                        self.found = Some(document);
                        self.pending = Some(adopted);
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
    }

    /// Kopien brukeren ikke har tatt stilling til.
    pub(crate) fn found(&self) -> Option<&Document> {
        self.found.as_ref()
    }

    /// Brukeren vil ikke ha den: filen slettes. `true` hvis det var en.
    pub(crate) fn decline(&mut self) -> Result<bool, Message> {
        if self.found.take().is_none() {
            return Ok(false);
        }
        if let Some(adopted) = self.pending.take() {
            adopted.discard().map_err(Reason::reason)?;
        }
        Ok(true)
    }

    /// Den er lastet inn og er nå innholdet `revision`, som kopien på disk fortsatt står for. Den
    /// blir øktens egen kopi. Den forrige egne kopien slippes uten å slettes: står den fortsatt på
    /// disk (arbeidet var verken lagret eller forkastet), tilbys den som en kopi etter et krasj.
    pub(crate) fn restored(&mut self, revision: u64) {
        self.found = None;
        if let Some(adopted) = self.pending.take() {
            self.own = Some(adopted);
        }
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

    /// Fjern denne øktens kopi. En fra en tidligere økt som brukeren ikke har tatt stilling til
    /// (`pending`), blir liggende.
    pub(crate) fn remove(&mut self) -> Result<(), Message> {
        self.written = None;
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
