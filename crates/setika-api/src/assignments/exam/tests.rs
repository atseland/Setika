use crate::test_support::eval;
use std::fs;
use std::path::PathBuf;

use super::record::{Record, clock, now};
use super::state::{EXAM_FILE, store};
use super::*;
use crate::exam_policy::ExamProfile;
use crate::storage::appdata::AppData;

fn folder(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("setika-exam-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    dir
}

#[test]
fn dates() {
    assert_eq!(clock(0, 0), "1970-01-01 00:00:00 (UTC+00:00)");
    assert_eq!(clock(1_791_018_000_000, 60), "2026-10-03 10:00:00 (UTC+01:00)");
    assert_eq!(clock(951_782_400_000, -90), "2000-02-28 22:30:00 (UTC-01:30)");
}

#[test]
fn an_exam_survives_a_restart_and_is_logged() {
    let dir = folder("restart");
    let mut host = Host::with_exam(Some(dir.clone()), true);
    eval(&mut host.session, "a = 1");
    let existing = dir.join("x.setika");
    fs::create_dir_all(&dir).unwrap();
    host.save_to(existing.clone()).unwrap();
    host.start_exam(true, 60).unwrap();
    assert!(host.session.objects().is_empty());
    assert!(host.start_exam(true, 60).is_err());

    host.exam_event(ExamEventKind::FocusLost);
    host.exam_event(ExamEventKind::FocusLost);
    host.exam_event(ExamEventKind::FocusGained);
    // Fokus tapt bak en filvelger føres for seg, ikke blant de andre fokustapene.
    host.exam_dialog(true);
    host.exam_event(ExamEventKind::FocusLost);
    host.exam_dialog(false);
    assert_eq!(host.open(existing).unwrap_err(), crate::exam_policy::NO_OPENING);
    assert!(host.recent_files().is_empty());

    let mut host = Host::with_exam(Some(dir.clone()), true);
    let status = host.exam_status();
    assert!(status.active && status.block_paste);
    assert_eq!((status.counts.focus_losses, status.counts.restarts), (1, 1));
    assert_eq!(status.counts.dialog_focus_losses, 1);
    let summary = host.end_exam().unwrap();
    assert_eq!(summary.counts.focus_losses, 1);
    assert!(host.exam_log().unwrap().contains("Fokus tapt: 1"));
    assert!(!Host::with_exam(Some(dir.clone()), true).exam_active());
    let _ = fs::remove_dir_all(dir);
}

#[test]
fn events_are_judged_by_when_they_happened() {
    let mut host = Host::with_exam(None, true);
    host.start_exam(false, 0).unwrap();
    let before = now();
    host.exam_dialog(true);
    std::thread::sleep(std::time::Duration::from_millis(3));
    let during = now();
    std::thread::sleep(std::time::Duration::from_millis(3));
    host.exam_dialog(false);
    std::thread::sleep(std::time::Duration::from_millis(3));
    // Meldt inn etter at velgeren er borte, men skjedd mens den var framme.
    let status = host.exam_event_at(ExamEventKind::FocusLost, during);
    assert_eq!((status.counts.focus_losses, status.counts.dialog_focus_losses), (0, 1));
    // Et nytt fokustap etterpå telles selv om vinduet aldri meldte at fokus kom tilbake.
    let status = host.exam_event(ExamEventKind::FocusLost);
    assert_eq!((status.counts.focus_losses, status.counts.dialog_focus_losses), (1, 1));
    let status = host.exam_event(ExamEventKind::FocusGained);
    assert_eq!(status.counts.file_dialogs, 1);
    let status = host.exam_event_at(ExamEventKind::FocusLost, before.saturating_sub(10));
    assert_eq!(status.counts.focus_losses, 2);
}

#[test]
fn a_dialog_still_open_when_the_exam_ends_is_timed_up_to_the_end() {
    let mut host = Host::with_exam(None, true);
    host.start_exam(false, 0).unwrap();
    host.exam_dialog(true);
    let summary = host.end_exam().unwrap();
    let kinds: Vec<_> = summary.events.iter().map(|e| e.kind).collect();
    use ExamEventKind as K;
    assert_eq!(kinds, [K::Started, K::FileDialogOpened, K::FileDialogClosed, K::Ended]);
    let elapsed = summary.events[2].at.saturating_sub(summary.events[1].at);
    assert_eq!(summary.counts.dialog_seconds, elapsed / 1000);
    // Kontroller hele sekunder uten å vente på systemklokka.
    let mut record = Record::default();
    record.push_at(K::FileDialogOpened, 123);
    record.push_at(K::FileDialogClosed, 2240);
    assert_eq!(record.counts().dialog_seconds, 2);
    // Velgeren lukkes etterpå; loggen røres ikke.
    host.exam_dialog(false);
    assert_eq!(host.exam_summary().unwrap().events.len(), 4);
}

#[test]
fn an_unarchived_log_is_picked_up_after_a_crash() {
    let dir = folder("unarchived");
    let record = Record { started: 1, ended: Some(2), ..Record::default() };
    store(&AppData::default(), &dir, &record).unwrap();
    let host = Host::with_exam(Some(dir.clone()), true);
    assert!(!host.exam_active());
    assert!(host.exam_status().log_pending);
    let mut again = Host::with_exam(Some(dir.clone()), true);
    assert!(again.exam_status().log_pending);
    again.exam_log_seen();
    assert!(!Host::with_exam(Some(dir.clone()), true).exam_status().log_pending);
    let _ = fs::remove_dir_all(dir);
}

#[test]
fn a_log_that_cannot_be_written_keeps_the_exam_going() {
    let dir = folder("unwritable");
    let mut host = Host::with_exam(Some(dir.clone()), true);
    host.start_exam(false, 0).unwrap();
    // En mappe der filen skal ligge, gjør at den ikke kan skrives.
    fs::remove_file(dir.join(EXAM_FILE)).unwrap();
    fs::create_dir(dir.join(EXAM_FILE)).unwrap();
    assert!(host.end_exam().is_err());
    assert!(host.exam_active());
    fs::remove_dir(dir.join(EXAM_FILE)).unwrap();
    assert_eq!(host.end_exam().unwrap().counts.restarts, 0);
    assert!(Host::with_exam(Some(dir.clone()), true).exam_log().unwrap().contains("avsluttet"));
    let _ = fs::remove_dir_all(dir);
}

#[test]
fn the_entrance_is_closed_while_the_exam_mode_is_off() {
    assert!(Host::new(None).exam_enabled, "slått på (D351)");
    let mut host = Host::with_exam(None, false);
    assert!(host.start_exam(false, 0).unwrap_err().code == "exam.disabled");
    assert_eq!(host.set_exam_profile("matematikk").unwrap_err().code, "exam.disabled");
    let rpc = crate::rpc::call(&mut host, "exam_start", serde_json::json!({ "blockPaste": false }));
    assert!(rpc.is_err());
    assert!(!host.exam_active());
}

#[test]
fn an_exam_left_active_on_disk_does_not_lock_the_student_in_while_it_is_off() {
    let dir = folder("off");
    let mut host = Host::with_exam(Some(dir.clone()), true);
    host.start_exam(false, 0).unwrap();
    assert!(Host::with_exam(Some(dir.clone()), true).exam_active());
    let off = Host::with_exam(Some(dir.clone()), false);
    assert!(!off.exam_active() && off.exam_rules().read_files);
    let _ = fs::remove_dir_all(dir);
}

/// KR1: en eksamensprofil (webappen med `?profil=`) stenger filene og eventuelt Steg for steg,
/// kan ikke byttes i økten, og står når motoren bygges opp igjen fra kopien.
#[test]
fn a_profile_locks_the_session_and_survives_a_restore() {
    let mut host = Host::with_exam(None, true);
    assert_eq!(host.exam_status().profile, None);
    assert!(host.exam_rules().read_files);
    assert_eq!(host.set_exam_profile("ukjent").unwrap_err().code, "exam.unknownProfile");

    let status = host.set_exam_profile(" Matematikk-uten-steg ").unwrap();
    assert_eq!(status.profile, Some(ExamProfile::MatematikkUtenSteg));
    assert!(!status.active, "en profil er ikke eksamensmodus");
    assert!(!status.rules.read_files && !status.rules.stored_text && !status.rules.step_by_step);
    assert_eq!(host.require_reading().unwrap_err().code, "exam.noOpening");
    let steps = crate::rpc::call(&mut host, "protocol", serde_json::json!({}));
    assert_eq!(steps.unwrap_err().code, "exam.noStepByStep");
    // Samme profil igjen (ny motor i samme fane) godtas, en annen ikke.
    assert!(host.set_exam_profile("matematikk-uten-steg").is_ok());
    assert_eq!(host.set_exam_profile("matematikk").unwrap_err().code, "exam.profileLocked");
    assert_eq!(
        host.start_exam_as(false, Some(ExamProfile::Matematikk), "1", 0).unwrap_err().code,
        "exam.profileLocked"
    );

    // Kopien (`restore` i webappen) lastes uten filvelger, også når filene er stengt.
    eval(&mut host.session, "a = 2");
    let copy = host.to_document().unwrap();
    let mut fresh = Host::with_exam(None, true);
    fresh.set_exam_profile("matematikk-uten-steg").unwrap();
    fresh.restore_copy(&copy).unwrap();
    assert!(fresh.session.objects().iter().any(|o| o.name.as_deref() == Some("a")));
    assert_eq!(fresh.exam_profile(), Some(ExamProfile::MatematikkUtenSteg));

    let mut open = Host::with_exam(None, true);
    open.set_exam_profile("matematikk").unwrap();
    assert!(open.exam_rules().step_by_step);
    assert!(crate::rpc::call(&mut open, "protocol", serde_json::json!({})).is_ok());
}

/// D352 og KR1 i appen: eksamensstarten tar profilen og kandidatnummeret i besvarelsen.
#[test]
fn exam_start_takes_profile_and_candidate_number() {
    let mut host = Host::with_exam(None, true);
    let start = serde_json::json!({
        "blockPaste": false, "profile": "matematikkUtenSteg", "candidate": " 4321 "
    });
    let reply = crate::rpc::call(&mut host, "exam_start", start).unwrap();
    assert_eq!(reply["profile"], "matematikkUtenSteg");
    let status = host.exam_status();
    assert!(status.active);
    assert_eq!(status.profile, Some(ExamProfile::MatematikkUtenSteg));
    assert!(!status.rules.step_by_step && !status.rules.close);
    assert_eq!(host.candidate(), "4321");
}

#[test]
fn exam_does_not_start_without_candidate_number() {
    for candidate in ["", "   "] {
        let mut host = Host::with_exam(None, true);
        let generation = host.tasks.generation();
        let start = serde_json::json!({ "blockPaste": false, "candidate": candidate });
        let error = crate::rpc::call(&mut host, "exam_start", start).unwrap_err();
        assert_eq!(error.code, "exam.noCandidate");
        assert!(!host.exam_status().active);
        assert_eq!(host.tasks.generation(), generation, "dokumentet er ikke byttet");
    }
    let mut host = Host::with_exam(None, true);
    let start = serde_json::json!({ "blockPaste": false });
    assert!(crate::rpc::call(&mut host, "exam_start", start).is_err());
}

#[test]
fn candidate_number_from_exam_start_is_in_the_backup_at_once() {
    let mut host = Host::with_exam(None, true);
    host.start_exam_as(false, None, "4321", 0).unwrap();
    assert!(host.dirty(), "sikkerhetskopien må skrives med kandidatnummeret");
}

#[test]
fn candidate_number_can_change_but_not_be_emptied_in_profile_and_exam() {
    use crate::assignments::delivery::HeaderDto;
    let header = |candidate: &str| HeaderDto {
        candidate: candidate.into(),
        subject: String::new(),
        date: String::new(),
    };
    let mut profiled = Host::with_exam(None, true);
    profiled.set_exam_profile("matematikk").unwrap();
    let mut examining = Host::with_exam(None, true);
    examining.start_exam_as(false, None, "1001", 0).unwrap();
    for host in [&mut profiled, &mut examining] {
        host.delivery_set_header(&header("5555")).unwrap();
        assert_eq!(host.exam_status().candidate, "5555");
        let error = host.delivery_set_header(&header("  ")).unwrap_err();
        assert_eq!(error.code, "exam.noCandidate");
        assert_eq!(host.exam_status().candidate, "5555");
    }
    // Utenfor eksamen og profil kan feltet tømmes som før.
    let mut free = Host::with_exam(None, true);
    free.delivery_set_header(&header("")).unwrap();
}
