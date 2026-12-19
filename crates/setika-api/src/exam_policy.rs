//! Eksamensmodus er slått på (brukerens valg D351); flagget er `contract::EXAM_MODE_ENABLED`.
//!
//! Det eksamensmodus tillater, samlet ett sted: hva som er stengt ([`ExamRules`]), hvilke
//! filkommandoer som kan kjøres, hva som skjer med vinduet ([`window`]) og hvilken fritekst fra før
//! eksamen som holdes utenfor. Loggen og tilstanden ligger i [`crate::assignments::exam`]. Motoren, skallet og
//! grensesnittet spør her og avgjør ingenting selv.
//!
//! Regelen for filer er at **ingen kommando som leser en fil, kjører mens en eksamen pågår**. Den
//! håndheves to steder: en slik kommando avvises før filvelgeren vises, og en eksamen kan ikke
//! starte mens en filkommando pågår. Tabellen over filkommandoer (`files.rs`) sier for hver om den
//! leser eller skriver; en kommando som ikke står der, regnes som en som leser.

use setika_expr::Message;
use setika_expr::msg;
use std::path::PathBuf;
use std::sync::Mutex;

use serde::{Deserialize, Serialize};

use crate::rpc::{FileChooser, lock};
use crate::storage::files;
use crate::{AppSettings, DocSettings, Host};

pub(crate) const NO_OPENING: Message = msg!("exam.noOpening");
pub(crate) const NO_CLOSING: Message = msg!("exam.noClosing");
pub(crate) const FILES_BUSY: Message = msg!("exam.filesBusy");

pub mod window;

/// Hva som er tillatt akkurat nå. Grensesnittet får reglene med statusen og viser det de sier.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExamRules {
    /// Filer kan åpnes og leses inn, og listen over nylig brukte vises.
    pub read_files: bool,
    /// Tekst lagret utenfor dokumentet er framme: aksetitlene i standardvalgene og
    /// verktøybiblioteket.
    pub stored_text: bool,
    /// Dokumentet og vinduet kan lukkes.
    pub close: bool,
    /// Bare tekst kopiert inne i appen kan limes inn.
    pub guard_paste: bool,
    /// Steg for steg (konstruksjonsforklaringen) kan vises.
    pub step_by_step: bool,
}

impl ExamRules {
    pub(crate) const FREE: ExamRules = ExamRules {
        read_files: true,
        stored_text: true,
        close: true,
        guard_paste: false,
        step_by_step: true,
    };

    /// Reglene under en eksamen; `block_paste` og profilen er valgt ved starten.
    pub(crate) fn examining(block_paste: bool, profile: Option<ExamProfile>) -> ExamRules {
        ExamRules {
            read_files: false,
            stored_text: false,
            close: false,
            guard_paste: block_paste,
            step_by_step: profile.is_none_or(ExamProfile::step_by_step),
        }
    }

    /// Reglene i en eksamensprofil uten eksamensmodus (webappen med `?profil=`): det som gir
    /// tilgang utenfra er stengt, resten er som ellers. Vinduet styres av eksamensnettleseren.
    pub(crate) fn profiled(profile: ExamProfile) -> ExamRules {
        ExamRules {
            read_files: false,
            stored_text: false,
            close: true,
            guard_paste: false,
            step_by_step: profile.step_by_step(),
        }
    }
}

/// En eksamensprofil (KR1, `docs/eksamensmodus.md` «Eksamensprofil»): hva som er stengt i økten.
/// Nettverk og `pip` fra Python er alltid stengt (`ui/src/python/sandbox.ts` og CSP-en). Python er
/// på i begge (programmering er i læreplanene).
/// I kontrakten heter de `matematikk` og `matematikkUtenSteg`; i adressen [`ExamProfile::name`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ExamProfile {
    /// Alt i appen unntatt det som gir tilgang utenfra.
    Matematikk,
    /// Som `Matematikk`, men uten Steg for steg.
    MatematikkUtenSteg,
}

impl ExamProfile {
    pub const ALL: [ExamProfile; 2] = [ExamProfile::Matematikk, ExamProfile::MatematikkUtenSteg];

    /// Navnet i adressen (`?profil=`) og for eksamensvakten.
    pub fn name(self) -> &'static str {
        match self {
            ExamProfile::Matematikk => "matematikk",
            ExamProfile::MatematikkUtenSteg => "matematikk-uten-steg",
        }
    }

    /// Profilen med navnet `name`; store og små bokstaver og mellomrom rundt teller ikke.
    pub fn parse(name: &str) -> Result<ExamProfile, Message> {
        let name = name.trim().to_lowercase();
        ExamProfile::ALL
            .into_iter()
            .find(|p| p.name() == name)
            .ok_or_else(|| msg!("exam.unknownProfile", name = name))
    }

    fn step_by_step(self) -> bool {
        self == ExamProfile::Matematikk
    }
}

impl Default for ExamRules {
    fn default() -> Self {
        ExamRules::FREE
    }
}

/// Hva en filkommando gjør med filen brukeren velger.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Access {
    /// Innholdet i en fil som finnes fra før, kommer inn i appen.
    Reads,
    /// Arbeidet skrives ut.
    Writes,
}

/// Så lenge denne lever, pågår en filkommando, og ingen eksamen kan starte.
pub(crate) struct FileCommand<'a>(&'a Mutex<Host>);

impl<'a> FileCommand<'a> {
    /// Avviser en kommando eksamen ikke tillater, under samme lås som den teller den.
    pub(crate) fn begin(host: &'a Mutex<Host>, command: &str) -> Result<Self, Message> {
        let mut found = lock(host);
        if files::access(command) != Some(Access::Writes) {
            found.require_reading()?;
        }
        found.exam.file_started();
        Ok(FileCommand(host))
    }
}

impl Drop for FileCommand<'_> {
    fn drop(&mut self) {
        let mut found = lock(self.0);
        found.exam.file_finished();
    }
}

/// Filvelgeren, med beskjed til eksamensloggen mens den er framme.
pub(crate) struct Watched<'a> {
    pub(crate) host: &'a Mutex<Host>,
    pub(crate) chooser: &'a dyn FileChooser,
}

struct Shown<'a>(&'a Mutex<Host>);

impl Drop for Shown<'_> {
    fn drop(&mut self) {
        lock(self.0).exam_dialog(false);
    }
}

impl Watched<'_> {
    fn show<T>(&self, ask: impl FnOnce(&dyn FileChooser) -> T) -> T {
        lock(self.host).exam_dialog(true);
        let _shown = Shown(self.host);
        ask(self.chooser)
    }
}

impl FileChooser for Watched<'_> {
    fn open_path(&self) -> Option<PathBuf> {
        self.show(|c| c.open_path())
    }

    fn save_path(&self, suggested: &str) -> Option<PathBuf> {
        self.show(|c| c.save_path(suggested))
    }

    fn save_path_in(&self, dir: Option<&std::path::Path>, suggested: &str) -> Option<PathBuf> {
        self.show(|c| c.save_path_in(dir, suggested))
    }

    fn open_tools_path(&self) -> Option<PathBuf> {
        self.show(|c| c.open_tools_path())
    }

    fn save_tools_path(&self, suggested: &str) -> Option<PathBuf> {
        self.show(|c| c.save_tools_path(suggested))
    }

    fn open_csv_path(&self) -> Option<PathBuf> {
        self.show(|c| c.open_csv_path())
    }

    fn save_csv_path(&self, suggested: &str) -> Option<PathBuf> {
        self.show(|c| c.save_csv_path(suggested))
    }

    fn open_python_path(&self) -> Option<PathBuf> {
        self.show(|c| c.open_python_path())
    }

    fn save_python_path(&self, suggested: &str) -> Option<PathBuf> {
        self.show(|c| c.save_python_path(suggested))
    }

    // Ingen dialog: webviewen skriver ut uten panel.
    fn print_pdf(&self) -> Result<Vec<u8>, Message> {
        self.chooser.print_pdf()
    }
}

/// Dokumentvalgene uten teksten eleven kan ha skrevet inn i dem.
pub(crate) fn without_free_text(defaults: &DocSettings) -> DocSettings {
    let mut out = defaults.clone();
    out.space_axes = Default::default();
    out.graphics.x_label.clear();
    out.graphics.y_label.clear();
    out
}

impl Host {
    /// Kan en fil leses inn nå?
    pub(crate) fn require_reading(&self) -> Result<(), Message> {
        if self.exam_rules().read_files { Ok(()) } else { Err(NO_OPENING) }
    }

    /// Avviser Steg for steg når profilen stenger det (KR1).
    pub(crate) fn require_step_by_step(&self) -> Result<(), Message> {
        if self.exam_rules().step_by_step { Ok(()) } else { Err(msg!("exam.noStepByStep")) }
    }

    /// Skjules tekst lagret utenfor dokumentet (aksetitler, verktøy)?
    pub(crate) fn exam_hides_stored_text(&self) -> bool {
        !self.exam_rules().stored_text
    }

    /// Appens valg slik de kan vises nå.
    pub(crate) fn visible_settings(&self) -> AppSettings {
        let mut out = self.app.clone();
        if self.exam_hides_stored_text() {
            out.defaults = without_free_text(&out.defaults);
        }
        out
    }

    /// Nye valg fra grensesnittet. Det som er skjult for det, beholdes slik det var lagret.
    pub(crate) fn keeping_hidden_text(&self, mut new: AppSettings) -> AppSettings {
        if self.exam_hides_stored_text() {
            let old = &self.app.defaults;
            new.defaults.space_axes.clone_from(&old.space_axes);
            new.defaults.graphics.x_label.clone_from(&old.graphics.x_label);
            new.defaults.graphics.y_label.clone_from(&old.graphics.y_label);
        }
        new
    }

    /// Gi øktene valgene nye dokumenter skal få. Noen av dem gjelder hele dokumentet, så de tas
    /// i bruk straks bare når alle oppgavene er urørte; ellers ville oppgavene fått ulike valg.
    pub(crate) fn apply_defaults(&mut self) {
        let defaults = self.visible_settings().defaults;
        let language = self.language();
        let mut untouched = true;
        self.each_session(|session| untouched &= session.untouched());
        self.each_session(|session| {
            session.store_defaults(defaults.clone(), untouched);
            session.set_language(language);
        });
    }

    /// Dokumentet kan ikke lukkes under eksamen; forsøket loggføres.
    pub(crate) fn refuse_closing(&mut self) -> Result<(), Message> {
        if self.exam_rules().close {
            return Ok(());
        }
        self.exam_event(crate::ExamEventKind::CloseAttempt);
        Err(NO_CLOSING)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rpc::FILE_COMMANDS;

    #[test]
    fn an_unknown_file_command_is_refused_during_an_exam() {
        let host = Mutex::new(Host::with_exam(None, true));
        assert!(FileCommand::begin(&host, "ny_import").is_ok());
        lock(&host).start_exam(false, 0).unwrap();
        assert!(FileCommand::begin(&host, "ny_import").is_err());
        for command in FILE_COMMANDS {
            let allowed = FileCommand::begin(&host, command).is_ok();
            assert_eq!(allowed, files::access(command) == Some(Access::Writes), "{command}");
        }
    }
}
