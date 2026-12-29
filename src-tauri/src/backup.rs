//! Når den automatiske sikkerhetskopien feiler, får eleven vite det én gang, og igjen først etter at
//! en kopi er tatt.

use crate::engine::Observed;

/// Om eleven alt har fått vite at kopien ikke blir tatt.
#[derive(Default)]
pub(crate) struct BackupWarning {
    told: bool,
    exam: bool,
}

impl BackupWarning {
    /// Skal eleven varsles etter meldingen `seen` kommer fra?
    pub(crate) fn due(&mut self, seen: &Observed) -> bool {
        // Start og slutt på en eksamen laster grensesnittet på nytt, og da er varselet borte.
        if std::mem::replace(&mut self.exam, seen.exam) != seen.exam {
            self.told = false;
        }
        match seen.backup {
            // Er alt lagret, mangler ingen kopi: det er bare den gamle som ikke ble slettet, eller
            // ingenting å ta kopi av.
            Some(ok) if seen.dirty => !std::mem::replace(&mut self.told, !ok) && !ok,
            _ => false,
        }
    }
}

#[cfg(test)]
mod tests {
    use setika_api::Language;

    use super::*;

    fn seen(backup: Option<bool>) -> Observed {
        let (title, language) = (String::new(), Language::Nb);
        Observed { exam: false, title, language, dirty: true, backup }
    }

    #[test]
    fn one_warning_until_a_backup_has_worked_again() {
        let mut warning = BackupWarning::default();
        let mut due = |backup| warning.due(&seen(backup));
        assert!(!due(Some(true)));
        assert!(due(Some(false)));
        assert!(!due(Some(false)));
        // Andre kommandoer sier ingenting om kopien.
        assert!(!due(None));
        assert!(!due(Some(false)));
        assert!(!due(Some(true)));
        assert!(due(Some(false)));
    }

    #[test]
    fn a_saved_document_neither_warns_nor_counts_as_a_backup() {
        let mut warning = BackupWarning::default();
        let saved = |ok| Observed { dirty: false, ..seen(Some(ok)) };
        assert!(!warning.due(&saved(false)));
        assert!(warning.due(&seen(Some(false))));
        assert!(!warning.due(&saved(true)));
        assert!(!warning.due(&seen(Some(false))));
    }

    #[test]
    fn the_exam_starts_with_a_new_warning() {
        let mut warning = BackupWarning::default();
        let exam = |backup| Observed { exam: true, ..seen(backup) };
        assert!(warning.due(&seen(Some(false))));
        assert!(!warning.due(&exam(None)));
        assert!(warning.due(&exam(Some(false))));
        assert!(!warning.due(&exam(Some(false))));
    }
}
