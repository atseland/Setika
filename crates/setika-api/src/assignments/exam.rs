//! Eksamensmodus er slått på (brukerens valg D351); flagget er `contract::EXAM_MODE_ENABLED`.
//!
//! Eksamensmodus: nytt tomt dokument, ingen åpning av eksisterende filer, og en logg over når
//! vinduet mistet fokus. Tilstanden skrives til datamappen, så en omstart av appen verken
//! avslutter eksamen eller går ubemerket hen.
//!
//! Tilstanden og overgangene ligger i [`Exam`] (`exam/state.rs`), hendelsene og loggteksten i
//! `exam/record.rs`. Her står det eksamen gjør med resten av appen: dokumentet, utklippet,
//! standardvalgene og verktøybiblioteket.
//!
//! Dette er ikke en sikker eksamensnettleser; se `docs/eksamensmodus.md`.

use setika_expr::{Message, msg};

use crate::Host;
use crate::exam_policy::{ExamProfile, ExamRules, without_free_text};

mod record;
mod state;
#[cfg(test)]
mod tests;

pub use record::{ExamCounts, ExamEvent, ExamEventKind, ExamStatus, ExamSummary, exam_clock};
pub(crate) use state::Exam;

impl Host {
    pub fn exam_active(&self) -> bool {
        self.exam.is_active()
    }

    /// Hva eksamensmodus eller eksamensprofilen tillater nå.
    pub fn exam_rules(&self) -> ExamRules {
        match self.profile {
            Some(profile) if !self.exam_active() => ExamRules::profiled(profile),
            _ => self.exam.rules(),
        }
    }

    /// Eksamensprofilen som gjelder: fra eksamensstarten, ellers fra adressen (webappen).
    pub fn exam_profile(&self) -> Option<ExamProfile> {
        self.exam.status().profile.or(self.profile)
    }

    pub fn exam_status(&self) -> ExamStatus {
        let mut status = self.exam.status();
        status.profile = status.profile.or(self.profile);
        status.candidate = self.candidate().to_owned();
        status.rules = self.exam_rules();
        status
    }

    /// Lås økten til eksamensprofilen `name` (webappen med `?profil=`, KR1). Den kan ikke endres
    /// etterpå: samme profil igjen godtas (hver ny motor i samme fane får den), en annen avvises.
    pub fn set_exam_profile(&mut self, name: &str) -> Result<ExamStatus, Message> {
        if !self.exam_enabled {
            return Err(msg!("exam.disabled"));
        }
        let profile = ExamProfile::parse(name)?;
        if self.profile.is_some_and(|locked| locked != profile) {
            return Err(msg!("exam.profileLocked"));
        }
        self.profile = Some(profile);
        self.apply_defaults();
        self.sync_library();
        Ok(self.exam_status())
    }

    /// Start eksamensmodus uten profil, med kandidatnummeret 1001; for tester. Se
    /// [`Host::start_exam_as`].
    #[doc(hidden)]
    pub fn start_exam(
        &mut self,
        block_paste: bool,
        utc_offset_minutes: i32,
    ) -> Result<ExamStatus, Message> {
        self.start_exam_as(block_paste, None, "1001", utc_offset_minutes)
    }

    /// Start eksamensmodus med et nytt, tomt dokument, med `profile` og kandidatnummeret
    /// `candidate` i besvarelsen (D352). Grensesnittet har spurt om ulagrede endringer først.
    /// Avvises mens eksamensmodus er avskrudd for verten.
    pub fn start_exam_as(
        &mut self,
        block_paste: bool,
        profile: Option<ExamProfile>,
        candidate: &str,
        utc_offset_minutes: i32,
    ) -> Result<ExamStatus, Message> {
        if !self.exam_enabled {
            return Err(msg!("exam.disabled"));
        }
        if self.profile.is_some_and(|locked| Some(locked) != profile) {
            return Err(msg!("exam.profileLocked"));
        }
        let candidate = crate::assignments::delivery::header_field(candidate)?;
        // D352: eksamen starter ikke uten kandidatnummer, før loggen lages og dokumentet byttes.
        if candidate.trim().is_empty() {
            return Err(msg!("exam.noCandidate"));
        }
        self.begin_exam(block_paste, profile, utc_offset_minutes)?;
        self.tasks.header.candidate = candidate;
        // Sikkerhetskopien skal ha nummeret med en gang, som etter `delivery_set_header`.
        self.tasks.changed();
        Ok(self.exam_status())
    }

    fn begin_exam(
        &mut self,
        block_paste: bool,
        profile: Option<ExamProfile>,
        utc_offset_minutes: i32,
    ) -> Result<ExamStatus, Message> {
        if self.exam_active() {
            return Err(msg!("exam.alreadyActive"));
        }
        if self.backup.found().is_some() {
            return Err(msg!("exam.recoveryFirst"));
        }
        self.exam.require_no_files()?;
        let record = Exam::prepare(
            &self.files,
            self.dir.as_deref(),
            block_paste,
            profile,
            utc_offset_minutes,
        )?;
        // Det nye dokumentet skal ikke få fritekst fra appens standardvalg.
        self.session.set_defaults(without_free_text(&self.app.defaults));
        self.new_document()?;
        // Formler kopiert og utregninger gjort før eksamen skal ikke kunne hentes fram under den.
        self.session.clipboard.clear();
        self.history.forget();
        self.exam.begin(record);
        // Biblioteket skjules under eksamen.
        self.sync_library();
        Ok(self.exam_status())
    }

    /// Kandidatnummeret i besvarelsen; tomt når det ikke er skrevet inn.
    pub fn candidate(&self) -> &str {
        &self.tasks.header.candidate
    }

    /// I eksamensmodus og i en eksamensprofil leveres ingen besvarelse uten kandidatnummer (D352).
    /// Svaret er kandidatnummeret slik det kan stå i et filnavn, eller ingenting utenfor eksamen.
    pub(crate) fn require_candidate(&self) -> Result<Option<String>, Message> {
        if !self.exam_active() && self.profile.is_none() {
            return Ok(None);
        }
        let candidate = self.candidate().trim();
        if candidate.is_empty() {
            return Err(msg!("exam.noCandidate"));
        }
        // Tegn som ikke kan stå i et filnavn i Windows, macOS eller Linux, blir `_`.
        let safe = candidate
            .chars()
            .map(|c| if c.is_alphanumeric() || matches!(c, '-' | '_' | '.') { c } else { '_' })
            .collect();
        Ok(Some(safe))
    }

    /// Meld en hendelse fra vinduet eller grensesnittet.
    pub fn exam_event(&mut self, kind: ExamEventKind) -> ExamStatus {
        self.exam_event_at(kind, exam_clock())
    }

    /// Meld en hendelse som skjedde ved `at` (se [`exam_clock`]).
    pub fn exam_event_at(&mut self, kind: ExamEventKind, at: u64) -> ExamStatus {
        self.exam.observe(kind, at, &self.files, self.dir.as_deref());
        self.exam_status()
    }

    /// En filvelger kommer fram (`open`) eller forsvinner. Flere kan være framme samtidig.
    pub(crate) fn exam_dialog(&mut self, open: bool) {
        self.exam.dialog(open, &self.files, self.dir.as_deref());
    }

    /// Avslutt eksamensmodus. Dokumentet blir stående, så det kan lagres. Loggen skrives til
    /// datamappen før eksamen regnes som avsluttet.
    pub fn end_exam(&mut self) -> Result<ExamSummary, Message> {
        let summary = self.exam.end(&self.files, self.dir.as_deref())?;
        self.apply_defaults();
        self.sync_library();
        Ok(summary)
    }

    /// Oppsummeringen av den sist avsluttede eksamenen. Ingen mens en ny pågår.
    pub fn exam_summary(&self) -> Option<ExamSummary> {
        self.exam.summary()
    }

    /// Loggen er lagret eller lukket: den meldes ikke av seg selv igjen, men beholdes.
    pub fn exam_log_seen(&mut self) {
        self.exam.log_seen();
    }

    /// Loggen fra den sist avsluttede eksamenen, på brukerens språk.
    pub fn exam_log(&self) -> Option<String> {
        self.exam.log(self.language())
    }
}
