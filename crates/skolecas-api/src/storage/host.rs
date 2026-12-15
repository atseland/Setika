//! Appen rundt dokumentet: filer, nylig brukte, automatisk sikkerhetskopi og gjenoppretting.

use skolecas_expr::Message;
use skolecas_expr::msg;
use std::path::{Path, PathBuf};

use skolecas_doc::{DiskStamp, Document, FILE_EXTENSION, Language, RecentFiles};

use crate::assignments::exam::Exam;
use crate::errors::Reason;
use crate::storage::appdata::AppData;
use crate::storage::backup::Backup;
use crate::storage::deep;
use crate::storage::document;
use crate::{AppSettings, DocumentState, RecentDto, Session};

const RECENT_FILE: &str = "recent.json";

/// Feltet i sikkerhetskopien som sier hvilken fil dokumentet kom fra (se `Host::recovered_from`).
pub(crate) const RECOVERED_FROM: &str = "recoveredFrom";

pub(crate) const DOCUMENT_REPLACED: Message = msg!("file.documentReplaced");
/// Fila på disk er ikke lenger den dokumentet ble åpnet eller sist lagret som; grensesnittet kjenner
/// koden og spør brukeren (`ui/src/document/files.ts`).
pub const CHANGED_ON_DISK: Message = msg!("file.changedOnDisk");

/// Rydd bort etterlatte midlertidige filer fra avbrutte lagringer i mappen `path` ligger i.
fn remove_stale_temp_files_beside(path: &Path) {
    if let Some(folder) = path.parent().filter(|p| !p.as_os_str().is_empty()) {
        skolecas_doc::remove_stale_temp_files(folder);
    }
}

/// En økt med appens datamappe. Uten datamappe huskes ingenting mellom kjøringene.
pub struct Host {
    /// Oppgaven som er valgt. Alle kommandoene virker på den; se [`crate::assignments::tasks`].
    pub session: Session,
    /// De andre oppgavene og det som gjelder hele dokumentet.
    pub(crate) tasks: crate::assignments::tasks::Tasks,
    pub(crate) dir: Option<PathBuf>,
    recent: RecentFiles,
    pub(crate) backup: Backup,
    /// Filen dokumentet ble åpnet fra eller sist lagret til, og avtrykket av innholdet den da fikk.
    /// Gjelder bare så lenge stien er den samme som dokumentets ([`Host::path`]).
    disk: Option<(PathBuf, DiskStamp)>,
    /// Filen dokumentet kom fra før det ble gjenopprettet fra sikkerhetskopien. Dokumentet har ingen
    /// fil ([`Host::path`]), så Ctrl+S spør hvor, men velgeren starter i mappen til denne
    /// (forslag fra implementereren, T1-C-3). Aldri lagring uten valg.
    recovered_from: Option<PathBuf>,
    pub(crate) app: AppSettings,
    pub(crate) exam: Exam,
    /// Perspektivene som er lagret for alle dokumenter.
    pub(crate) perspectives: Vec<crate::Perspective>,
    /// Appens verktøybibliotek.
    pub(crate) library: crate::custom_tools::Shelf,
    /// Eksporten som pågår.
    pub(crate) animation: crate::render::animate::Exporter,
    /// De tidligere utregningene i kalkulatoren.
    pub(crate) history: crate::panels::calculator::History,
    /// Datamappens uleselige filer og meldingene til brukeren.
    pub(crate) files: AppData,
    /// Innholdsnummeret til et dokument som ikke lot seg skrive ut etter en panic.
    pub(crate) suspect: Option<u64>,
    /// Om `exam_start` tas imot; se [`Host::with_exam`].
    pub(crate) exam_enabled: bool,
    /// Objektene og radene `ui_snapshot` sist sendte, så neste svar kan nøye seg med endringene.
    pub(crate) sent: crate::snapshot::Sent,
}

impl Host {
    pub fn new(dir: Option<PathBuf>) -> Self {
        Self::build(dir, crate::contract::EXAM_MODE_ENABLED)
    }

    /// Som [`Host::new`], men med eksamensmodus slått på eller av for denne verten. Appen bruker
    /// `new`, som følger `contract::EXAM_MODE_ENABLED`; testene av eksamenslogikken bruker `true`.
    /// Er den av, avvises `exam_start`, og en eksamen som sto aktiv i datamappen tas ikke opp
    /// igjen (eleven låses ikke inne). Filen `exam.json` røres ikke.
    /// Eksamensmodus er bevisst avskrudd (brukerens beslutning 2026-12-07), se `docs/eksamensmodus.md`.
    /// Bare for tester (`cfg(test)` eller featuren `exam-testing`), så ingen kaller i appen kan
    /// slå eksamen på utenom `EXAM_MODE_ENABLED`.
    #[cfg(any(test, feature = "exam-testing"))]
    pub fn with_exam(dir: Option<PathBuf>, exam_enabled: bool) -> Self {
        Self::build(dir, exam_enabled)
    }

    fn build(dir: Option<PathBuf>, exam_enabled: bool) -> Self {
        let mut files = AppData::default();
        let recent = dir.as_deref().map(|dir| {
            skolecas_doc::remove_stale_temp_files(dir);
            // Leses først for å oppdage en skadet liste.
            let _ = files.read::<RecentFiles>(dir, RECENT_FILE);
            RecentFiles::load(dir)
        });
        let recent = recent.unwrap_or_default();
        let backup = dir.as_deref().map(|dir| Backup::find(dir, &mut files)).unwrap_or_default();
        let app = dir.as_deref().map(|d| AppSettings::load(d, &mut files)).unwrap_or_default();
        let exam = Exam::resume(dir.as_deref(), &mut files, exam_enabled);
        let perspectives =
            dir.as_deref().map(|d| crate::perspectives::load(d, &mut files)).unwrap_or_default();
        let mut session = Session::new();
        session.set_defer_policy(Some(skolecas_geo::DeferPolicy::default()));
        let library = dir
            .as_deref()
            .map(|d| crate::custom_tools::load_library(d, &mut files))
            .unwrap_or_default();
        let first =
            msg!("task.defaultName", n = 1).in_language(app.language.unwrap_or_default().code());
        let mut host = Host {
            session,
            tasks: crate::assignments::tasks::Tasks::new(first),
            dir,
            recent,
            backup,
            disk: None,
            recovered_from: None,
            app,
            exam,
            exam_enabled,
            perspectives,
            library,
            animation: Default::default(),
            history: Default::default(),
            files,
            suspect: None,
            sent: Default::default(),
        };
        // Etter at eksamen er tatt opp igjen, så fritekst holdes utenfor.
        host.apply_defaults();
        host.sync_library();
        host
    }

    /// Språket brukeren har valgt.
    pub fn language(&self) -> Language {
        self.app.language.unwrap_or_default()
    }

    /// Appens egne valg som ikke ligger i dokumentet eller i `AppSettings`: perspektivene og
    /// verktøybiblioteket som hører til alle dokumenter. Webappen har ingen datamappe og tar dem med
    /// i kopien (`skolecas-web`); `restore_app_data` tar dem inn igjen. Ukjente felt beholdes.
    pub fn app_data_copy(&self) -> Result<serde_json::Value, Message> {
        Ok(serde_json::json!({
            "perspectives": self.perspectives,
            "library": self.library_json()?,
        }))
    }

    /// Ta inn det [`Host::app_data_copy`] ga. Det som ikke kan leses, hoppes over (se
    /// `perspectives::sanitize` og `Shelf::read`).
    pub fn restore_app_data(&mut self, copy: &serde_json::Value) {
        let found: Vec<crate::perspectives::Perspective> = copy
            .get("perspectives")
            .and_then(|v| serde_json::from_value(v.clone()).ok())
            .unwrap_or_default();
        self.perspectives = crate::perspectives::sanitize(found);
        self.set_library_json(copy.get("library"));
    }

    /// Navnet på et dokument som aldri er lagret, på brukerens språk.
    pub(crate) fn untitled(&self) -> String {
        msg!("word.untitled").in_language(self.language().code())
    }

    /// Vindustittelen, med merke for ulagrede endringer.
    pub fn title(&self) -> String {
        let state = self.document_state();
        let name = state.name.unwrap_or_else(|| self.untitled());
        let mark = if state.dirty { " •" } else { "" };
        format!("{name}{mark} – SkoleCAS")
    }

    /// Tilstanden til den valgte oppgaven, med navnet og «ulagret» for hele dokumentet.
    pub fn document_state(&self) -> DocumentState {
        let mut state = self.session.document_state();
        let from_path =
            self.path().and_then(Path::file_stem).map(|s| s.to_string_lossy().into_owned());
        let title = &self.tasks.metadata.title;
        state.name = from_path.or_else(|| Some(title.clone()).filter(|t| !t.is_empty()));
        state.dirty = self.dirty();
        state
    }

    /// Filen dokumentet hører til.
    pub fn path(&self) -> Option<&Path> {
        self.session.path()
    }

    /// Oppdater sikkerhetskopien: skriv ulagrede endringer, fjern den når alt er lagret.
    pub fn autosave(&mut self) -> Result<(), Message> {
        let Some(dir) = self.dir.clone() else { return Ok(()) };
        let revision = self.document_revision();
        let dirty = self.dirty();
        if !self.backup.due(dirty, revision, self.suspect)? {
            return Ok(());
        }
        deep::run(self, |host| {
            let mut document = host.to_document()?;
            // Kopien husker filen, så en gjenoppretting kan peke tilbake til den (bare her: filene
            // brukeren lagrer, får ikke feltet).
            if let Some(origin) = host.path().or(host.recovered_from.as_deref()) {
                let origin = origin.to_string_lossy().into_owned();
                document.metadata.unknown.insert(RECOVERED_FROM.to_owned(), origin.into());
            }
            host.backup.write(&dir, &document).map_err(Reason::reason)
        })??;
        self.backup.written(revision);
        Ok(())
    }

    /// Navnet på dokumentet som kan gjenopprettes.
    pub fn recoverable(&self) -> Option<String> {
        self.backup.found().map(|d| {
            Some(d.metadata.title.clone())
                .filter(|t| !t.is_empty())
                .unwrap_or_else(|| self.untitled())
        })
    }

    /// Gjenopprett sikkerhetskopien (`accept`) eller forkast den.
    pub fn recover(&mut self, accept: bool) -> Result<(), Message> {
        if accept {
            self.restore(Host::load)
        } else if self.backup.decline() {
            self.discard_autosave()
        } else {
            Ok(())
        }
    }

    /// Last sikkerhetskopien inn med `load`. Den regnes ikke som besvart før det har gått bra,
    /// heller ikke hvis lastingen får panic; ellers ville neste autolagring skrive over den.
    fn restore(
        &mut self,
        load: impl FnOnce(&mut Host, &Document) -> Result<(), Message> + Send,
    ) -> Result<(), Message> {
        let Some(document) = self.backup.found().cloned() else { return Ok(()) };
        deep::run(self, |host| load(host, &document))??;
        self.document_replaced();
        // Feltet hører til kopien, ikke til dokumentet: det skal ikke inn i filene brukeren lagrer.
        self.recovered_from = self
            .tasks
            .metadata
            .unknown
            .remove(RECOVERED_FROM)
            .and_then(|v| v.as_str().map(PathBuf::from));
        // Gjenopprettet innhold har ingen fil ennå, så lagring spør hvor.
        self.mark_unsaved();
        self.backup.restored(self.document_revision());
        // Samme melding som ved åpning: kopien kan ha mistet Python-programmet.
        let name = Some(document.metadata.title.clone())
            .filter(|t| !t.is_empty())
            .unwrap_or_else(|| self.untitled());
        self.files.report_missing_programs(&name, &document);
        self.warn_if_newer();
        Ok(())
    }

    /// Ta inn en kopi av dokumentet i en motor som er startet på nytt. I nettleseren stopper en
    /// panic hele motoren (WebAssembly), og `skolecas-web` bygger den opp igjen fra kopien. Som
    /// ved gjenoppretting regnes innholdet som ulagret.
    pub fn restore_copy(&mut self, document: &Document) -> Result<(), Message> {
        deep::run(self, |host| host.load(document))??;
        self.document_replaced();
        self.mark_unsaved();
        Ok(())
    }

    /// Erstatt alle oppgavene med dem i `document`. Ved feil endres ingenting.
    pub fn load(&mut self, document: &Document) -> Result<(), Message> {
        let sessions = self.sessions_of(document)?;
        self.replace_tasks(sessions, document);
        Ok(())
    }

    /// Fjern sikkerhetskopien, f.eks. når brukeren lukker uten å lagre. En kopi fra forrige
    /// kjøring som brukeren ikke har tatt stilling til, blir liggende; bare [`Host::recover`]
    /// avgjør den.
    pub fn discard_autosave(&mut self) -> Result<(), Message> {
        self.backup.remove()
    }

    /// Brukeren lukker uten å lagre: fjern sikkerhetskopien, og ikke skriv den på nytt for det
    /// samme innholdet.
    pub(crate) fn abandon_changes(&mut self) -> Result<(), Message> {
        self.discard_autosave()?;
        self.backup.skip(self.document_revision());
        Ok(())
    }

    /// Jobber som hører til det forrige dokumentet, forkastes.
    fn document_replaced(&mut self) {
        self.recovered_from = None;
        self.animation.clear();
        self.suspect = None;
    }

    /// Nummeret på oppgaven som er åpen; et annet etter «Ny», «Åpne» og bytte av oppgave.
    /// Import til oppgaven sjekkes mot dette.
    pub(crate) fn document(&self) -> u64 {
        self.session.view_state().generation
    }

    /// Avvis arbeid som ble bestilt for en oppgave som siden er byttet ut.
    pub(crate) fn same_document(&self, document: u64) -> Result<(), Message> {
        if self.document() == document { Ok(()) } else { Err(DOCUMENT_REPLACED) }
    }

    /// Nummeret på hele dokumentet; et annet etter «Ny» og «Åpne», men ikke ved bytte av
    /// oppgave. «Lagre som» sjekkes mot dette.
    pub(crate) fn whole_document(&self) -> u64 {
        self.tasks.generation()
    }

    /// Avvis en lagring som ble bestilt for et dokument som siden er byttet ut.
    pub(crate) fn same_whole_document(&self, document: u64) -> Result<(), Message> {
        if self.whole_document() == document { Ok(()) } else { Err(DOCUMENT_REPLACED) }
    }

    fn remember(&mut self, path: &Path) {
        self.recent.add(path);
        if let Some(dir) = &self.dir
            && !self.files.is_locked(dir, RECENT_FILE)
        {
            // Listen er en bekvemmelighet; at den ikke kan skrives, stopper ingenting.
            let _ = self.recent.save(dir);
        }
    }

    /// Mappen «Lagre som» starter i: den dokumentet ligger i, eller den det lå i før det ble
    /// gjenopprettet fra sikkerhetskopien.
    pub(crate) fn save_dialog_dir(&self) -> Option<PathBuf> {
        let file = self.path().or(self.recovered_from.as_deref())?;
        file.parent().map(Path::to_path_buf)
    }

    /// Navnet «Lagre som» foreslår.
    pub fn suggested_file_name(&self) -> String {
        let name = self.document_state().name.unwrap_or_else(|| self.untitled());
        format!("{name}.{FILE_EXTENSION}")
    }

    /// Navnet «Lagre som kopi …» foreslår: «navn (kopi)», så Enter i velgeren ikke skriver over
    /// fila dokumentet kom fra.
    pub fn copy_file_name(&self) -> String {
        let name = self.document_state().name.unwrap_or_else(|| self.untitled());
        let copy = msg!("word.copyOf", name = name).in_language(self.language().code());
        format!("{copy}.{FILE_EXTENSION}")
    }

    /// Lagre til `path`. Er det filen dokumentet kom fra, og den er endret på disk siden (av en
    /// annen økt, eller en annen maskin via en synkronisert mappe), skrives ingenting og
    /// [`CHANGED_ON_DISK`] gis. Skal fila likevel overskrives, bruk [`Host::save_over`].
    pub fn save_to(&mut self, path: PathBuf) -> Result<(), Message> {
        self.check_unchanged_on_disk(&path)?;
        self.save_over(path)
    }

    /// Lagre til en fil brukeren har valgt, uten å se om den er endret på disk: filvelgeren har
    /// spurt om å erstatte den, eller brukeren har svart at den skal overskrives.
    pub fn save_over(&mut self, path: PathBuf) -> Result<(), Message> {
        deep::run(self, |host| host.write_to(&path))??;
        self.remember(&path);
        self.discard_autosave()
    }

    /// Er fila på disk den dokumentet ble åpnet eller sist lagret som? Sammenligner innholdet, ikke
    /// endringstiden, og bare for fila dokumentet hører til. Mangler fila, går lagringen an (ingenting
    /// å overskrive). Kan den ikke leses, regnes den som endret: brukeren spørres heller enn at noe
    /// ukjent skrives over.
    fn check_unchanged_on_disk(&self, path: &Path) -> Result<(), Message> {
        let Some((known, stamp)) = &self.disk else { return Ok(()) };
        if known != path || self.path() != Some(path) {
            return Ok(());
        }
        match skolecas_doc::disk_stamp(path) {
            Ok(None) => Ok(()),
            Ok(Some(now)) if now == *stamp => Ok(()),
            _ => Err(CHANGED_ON_DISK),
        }
    }

    /// Skriv alle oppgavene til `path`. Kan noe ikke åpnes igjen, blir den gamle fila stående.
    fn write_to(&mut self, path: &Path) -> Result<(), Message> {
        self.session.end_gesture();
        for (_, session) in self.sessions() {
            for construction in session.constructions() {
                document::check_saveable(construction)?;
            }
        }
        let mut out = self.to_document()?;
        if let Some(stem) = path.file_stem() {
            out.metadata.title = stem.to_string_lossy().into_owned();
        }
        let stamp = skolecas_doc::save_stamped(&out, path).map_err(Reason::reason)?;
        self.tasks.metadata = out.metadata;
        self.kept_in(path);
        self.disk = Some((path.to_owned(), stamp));
        remove_stale_temp_files_beside(path);
        Ok(())
    }

    pub fn open(&mut self, path: PathBuf) -> Result<(), Message> {
        self.require_reading()?;
        let opened = deep::run(self, |host| {
            let (source, stamp) = skolecas_doc::load_stamped(&path).map_err(Reason::reason)?;
            host.load(&source)?;
            host.kept_in(&path);
            host.disk = Some((path.clone(), stamp));
            Ok::<_, Message>(source)
        });
        let source = match opened.and_then(|r| r) {
            Ok(source) => source,
            Err(e) => {
                if !path.exists() {
                    self.recent.remove(&path);
                }
                return Err(e);
            }
        };
        self.document_replaced();
        self.remember(&path);
        remove_stale_temp_files_beside(&path);
        let name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        self.files.report_missing_programs(&name, &source);
        self.warn_if_newer();
        self.discard_autosave()
    }

    pub fn new_document(&mut self) -> Result<(), Message> {
        self.reset_tasks();
        self.document_replaced();
        self.discard_autosave()
    }

    pub fn recent_files(&self) -> Vec<RecentDto> {
        if !self.exam_rules().read_files {
            return Vec::new();
        }
        self.recent
            .files()
            .iter()
            .map(|p| RecentDto {
                path: p.to_string_lossy().into_owned(),
                name: p.file_stem().map_or_else(String::new, |s| s.to_string_lossy().into_owned()),
            })
            .collect()
    }

    /// Stien i listen over nylig brukte som svarer til teksten.
    pub fn recent_path(&self, path: &str) -> Option<PathBuf> {
        self.recent.files().iter().find(|p| p.to_string_lossy() == path).cloned()
    }
}

#[cfg(test)]
mod tests {
    use crate::test_support::eval;
    use std::fs;
    use std::sync::Mutex;

    use super::*;
    use crate::rpc::{self, ENGINE_PANIC};

    // Lastingen går på en egen tråd; en panic der skal nå vernet, og kopien skal bli liggende.
    #[test]
    fn a_panic_while_restoring_keeps_the_backup() {
        let dir = std::env::temp_dir().join(format!("skolecas-restore-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        let mut first = Host::new(Some(dir.clone()));
        eval(&mut first.session, "a = 1");
        first.autosave().unwrap();
        drop(first);
        let host = Mutex::new(Host::new(Some(dir.clone())));
        let result = rpc::guarded(&host, |h| h.restore(|_, _| panic!("testpanikk")));
        assert!(result.unwrap_err().is(ENGINE_PANIC));
        assert!(!host.is_poisoned());
        let mut host = rpc::lock(&host);
        assert!(host.recoverable().is_some(), "sikkerhetskopien regnes ikke som besvart");
        host.recover(true).unwrap();
        assert_eq!(host.session.objects().len(), 1);
        let _ = fs::remove_dir_all(dir);
    }

    // Webappen har ingen datamappe: perspektiver og bibliotek følger kopien og må komme tilbake.
    #[test]
    fn app_data_survives_a_copy_and_restore() {
        use crate::perspectives::Scope;
        use crate::settings::{LayoutState, PanelSize};
        let mut first = Host::new(None);
        let layout = LayoutState {
            app: "cas".into(),
            perspective: false,
            panels: vec![PanelSize { id: "cas".into(), size: 1.0 }],
        };
        first.save_perspective("Min visning", Scope::App, layout).unwrap();
        let copy = first.app_data_copy().unwrap();
        let mut second = Host::new(None);
        assert!(second.perspectives().app.is_empty());
        second.restore_app_data(&copy);
        let names: Vec<_> = second.perspectives().app.into_iter().map(|p| p.name).collect();
        assert_eq!(names, ["Min visning"]);
        // Skrot i kopien gir tomt, ikke feil.
        second.restore_app_data(&serde_json::json!({ "perspectives": 5, "library": "x" }));
        assert!(second.perspectives().app.is_empty());
    }

    // Webappen: en omlastet, tom side er ikke ulagret; har den innhold, er den det.
    #[test]
    fn a_restored_blank_document_is_not_unsaved() {
        let mut blank = Host::new(None);
        eval(&mut blank.session, "a = 1");
        blank.new_document().unwrap();
        let mut restored = Host::new(None);
        restored.restore_copy(&blank.to_document().unwrap()).unwrap();
        restored.forget_changes_if_blank();
        assert!(!restored.dirty());

        let mut used = Host::new(None);
        eval(&mut used.session, "a = 1");
        let mut restored = Host::new(None);
        restored.restore_copy(&used.to_document().unwrap()).unwrap();
        restored.forget_changes_if_blank();
        assert!(restored.dirty());
    }

    // Oppgavelisten og dokumenthodet er innhold, selv uten noe i oppgavene.
    #[test]
    fn a_restored_task_list_or_header_is_unsaved() {
        let renamed: fn(&mut Host) = |host| {
            let id = host.active_task_id();
            host.task_rename(id, "Oppgave 1a").unwrap();
        };
        let added: fn(&mut Host) = |host| {
            host.task_add(None).unwrap();
        };
        let candidate: fn(&mut Host) = |host| host.tasks.header.candidate = "1234".to_owned();
        let subject: fn(&mut Host) = |host| host.tasks.header.subject = "R1".to_owned();
        let date: fn(&mut Host) = |host| host.tasks.header.date = "15.12.2026".to_owned();
        for (what, change) in [
            ("navn", renamed),
            ("oppgave", added),
            ("kandidat", candidate),
            ("fag", subject),
            ("dato", date),
        ] {
            let mut used = Host::new(None);
            change(&mut used);
            let mut restored = Host::new(None);
            restored.restore_copy(&used.to_document().unwrap()).unwrap();
            restored.forget_changes_if_blank();
            assert!(restored.dirty(), "{what}");
        }
    }

    fn temp_file(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("skolecas-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir.join("Øving æøå.skcas")
    }

    // L5-G-1: en økt som fortsetter etter at en annen har lagret samme fil (to vinduer, eller en
    // annen maskin via en synkronisert mappe), skal ikke skrive over uten å spørre.
    #[test]
    fn saving_over_a_file_changed_on_disk_asks_first() {
        let path = temp_file("endret");
        let mut a = Host::new(None);
        a.save_to(path.clone()).unwrap();
        let mut b = Host::new(None);
        b.open(path.clone()).unwrap();
        eval(&mut a.session, "p = 1");
        a.save_to(path.clone()).unwrap();
        let from_a = fs::read(&path).unwrap();

        eval(&mut b.session, "q = 2");
        assert_eq!(b.save_to(path.clone()).unwrap_err(), CHANGED_ON_DISK);
        assert_eq!(fs::read(&path).unwrap(), from_a, "fila er urørt");
        assert!(b.dirty(), "endringene i B er fortsatt ulagret");

        // «Skriv over» går gjennom, og B kan så lagre videre uten nytt spørsmål.
        b.save_over(path.clone()).unwrap();
        eval(&mut b.session, "r = 3");
        b.save_to(path.clone()).unwrap();
        let _ = fs::remove_dir_all(path.parent().unwrap());
    }

    // Innholdet avgjør, ikke endringstiden: en synkroniseringsklient som bare rører fila, gir ikke
    // falsk alarm. En fil som er borte, kan lagres på nytt.
    #[test]
    fn touching_or_removing_the_file_does_not_block_saving() {
        let path = temp_file("rort");
        let mut host = Host::new(None);
        eval(&mut host.session, "a = 1");
        host.save_to(path.clone()).unwrap();
        let bytes = fs::read(&path).unwrap();
        fs::write(&path, &bytes).unwrap();
        eval(&mut host.session, "b = 2");
        host.save_to(path.clone()).unwrap();
        fs::remove_file(&path).unwrap();
        eval(&mut host.session, "c = 3");
        host.save_to(path.clone()).unwrap();
        let _ = fs::remove_dir_all(path.parent().unwrap());
    }

    // L5-C-5: en lagring som ble avbrutt, etterlot en `.skcas-…tmp` ved siden av dokumentet.
    #[test]
    fn saving_removes_stale_temp_files_beside_the_document() {
        let path = temp_file("tmp");
        let stale = path.with_file_name(".skcas-1-1.tmp");
        let file = fs::File::create(&stale).unwrap();
        file.set_modified(std::time::SystemTime::now() - std::time::Duration::from_secs(7200))
            .unwrap();
        let mut host = Host::new(None);
        host.save_to(path.clone()).unwrap();
        assert!(!stale.exists() && path.exists());
        let _ = fs::remove_dir_all(path.parent().unwrap());
    }

    // En fil som ikke kan leses (her: ikke lenger et arkiv av tillatt størrelse), regnes som endret.
    #[test]
    fn an_unreadable_file_counts_as_changed() {
        let path = temp_file("uleselig");
        let mut host = Host::new(None);
        host.save_to(path.clone()).unwrap();
        fs::remove_file(&path).unwrap();
        fs::create_dir(&path).unwrap();
        assert_eq!(host.save_to(path.clone()).unwrap_err(), CHANGED_ON_DISK);
        let _ = fs::remove_dir_all(path.parent().unwrap());
    }

    // Webappen bygger motoren opp igjen fra en kopi etter en panic (`skolecas-web`).
    #[test]
    fn a_restored_copy_has_the_objects_and_counts_as_unsaved() {
        let mut first = Host::new(None);
        eval(&mut first.session, "a = 1");
        let bytes = skolecas_doc::to_bytes(&first.to_document().unwrap()).unwrap();
        let mut copy = Host::new(None);
        copy.restore_copy(&skolecas_doc::from_bytes(&bytes).unwrap()).unwrap();
        assert_eq!(copy.session.objects().len(), 1);
        assert!(copy.dirty());
    }
}
