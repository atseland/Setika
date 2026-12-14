//! Glidere lages bare når det er bedt om, og filer som alt har dem åpnes som før.

use crate::common::eval;
use std::path::PathBuf;

use skolecas_api::{CasMode, CasResult, Host, InputResult, Session};
use skolecas_geo::Sliders;

fn names(s: &Session) -> Vec<String> {
    s.objects().into_iter().filter_map(|o| o.name).collect()
}

fn texts(s: &Session) -> Vec<String> {
    s.objects().into_iter().map(|o| o.text).collect()
}

/// Filen har innholdet fra versjonen som laget glidere uten å spørre: `f(x)=a x^2+b` og
/// `P = (a, f(a))` med gliderne `a` og `b`. Den er flyttet til filformat 3.0 (én oppgave),
/// siden eldre filer ikke leses lenger.
fn old_file() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/data/auto_sliders.skcas")
}

#[test]
fn a_saved_file_with_automatic_sliders_opens_as_before() {
    let mut host = Host::new(None);
    host.open(old_file()).unwrap();
    let s = &mut host.session;
    assert_eq!(texts(s), ["f(x) = a*x^2 + b", "a = 1", "b = 1", "P = (a, f(a))"]);
    let a = s.objects().into_iter().find(|o| o.name.as_deref() == Some("a")).unwrap();
    let slider = a.slider.expect("a er fortsatt en glider");
    assert_eq!((slider.min, slider.max, slider.step), (-5.0, 5.0, 0.1));
    // Gliderne driver fortsatt funksjonen og punktet.
    assert!(s.set_slider(a.id, 2.0, None));
    let p = s.objects().into_iter().find(|o| o.name.as_deref() == Some("P")).unwrap();
    assert_eq!(p.decimal_value.expect("har verdi").text, "(2, 9)");
    // En ny inntasting som bruker navnene, trenger ikke noe valg.
    assert!(matches!(eval(s, "g(x) = a x + b"), InputResult::Ok { .. }));
}

fn casted(result: CasResult) -> String {
    match result {
        CasResult::Ok { row } => row.output.map(|o| o.text).unwrap_or_default(),
        CasResult::Error { error, .. } => panic!("{error:?}"),
    }
}

#[test]
fn showing_a_cas_row_asks_before_it_makes_sliders() {
    let mut s = Session::new();
    casted(s.cas_eval(1, "f(x) = a x^2 + b", CasMode::Keep));
    let refused = s.cas_show(1, true);
    let CasResult::Error { error, .. } = refused else { panic!("ikke avvist") };
    assert_eq!(error.code, "geo.undefinedNames");
    assert!(s.objects().is_empty());
    // Knappen sender det samme med valget.
    assert!(matches!(s.cas_show_with(1, true, Sliders::Create), CasResult::Ok { .. }));
    assert_eq!(names(&s), ["f", "a", "b"]);
    assert!(s.undo());
    assert!(s.objects().is_empty());
}

#[test]
fn a_shown_row_edited_to_need_sliders_keeps_its_object() {
    let mut s = Session::new();
    casted(s.cas_eval(1, "f(x) = x^2", CasMode::Keep));
    assert!(matches!(s.cas_show(1, true), CasResult::Ok { .. }));
    assert_eq!(texts(&s), ["f(x) = x^2"]);
    // Raden endres til å trenge en glider; objektet i grafikken står som det var, uten glider.
    let CasResult::Ok { row } = s.cas_eval(1, "f(x) = a x^2", CasMode::Keep) else { panic!() };
    assert_eq!(texts(&s), ["f(x) = x^2"]);
    // Raden spør med «Lag glider a» (S1), og knappen gjør objektet til det raden sier.
    assert_eq!(row.undefined_names, ["a"]);
    assert!(matches!(s.cas_show_with(1, true, Sliders::Create), CasResult::Ok { .. }));
    assert_eq!(texts(&s), ["f(x) = a*x^2", "a = 1"]);
    assert!(s.cas_rows()[0].undefined_names.is_empty());
    // Ett angresteg tar tilbake objektet og fjerner glideren.
    assert!(s.undo());
    assert_eq!(texts(&s), ["f(x) = x^2"]);
}

/// Å skrive raden er en dokumentendring; at visningen avvises, er det ikke. «Gjør om» står igjen
/// etter avvisningen, selv om den er prøvd ut og rullet tilbake inne i motoren.
#[test]
fn a_refused_input_changes_nothing_at_all() {
    let mut s = Session::new();
    assert!(matches!(eval(&mut s, "k = 2"), InputResult::Ok { .. }));
    let texts_wanted = ["g(x) = a x^2 + b", "m = c + 1", "h(x) = k x + n"];
    for (i, text) in texts_wanted.iter().enumerate() {
        s.cas_eval(i + 2, text, CasMode::Exact);
    }
    let last = texts_wanted.len() + 2;
    s.cas_eval(last, "1 + 1", CasMode::Exact);
    assert!(s.undo());
    let before = s.document_state();
    assert!(before.can_redo && before.can_undo);
    let objects = texts(&s);
    for (i, text) in texts_wanted.iter().enumerate() {
        let refused = s.cas_show_with(i + 2, true, Sliders::Reject);
        assert!(matches!(refused, CasResult::Error { .. }), "{text}: {refused:?}");
        let after = s.document_state();
        assert_eq!(after.revision, before.revision, "{text}");
        assert_eq!(after.dirty, before.dirty, "{text}");
        assert!(after.can_redo, "{text}: gjør om er tapt");
        assert_eq!(texts(&s), objects, "{text}");
    }
    // Gjør om virker fortsatt.
    assert!(s.redo());
}

#[test]
fn a_row_reaches_the_sliders_through_a_figure_function() {
    let mut s = Session::new();
    s.cas_eval(1, "f(x) = a x^2 + b", CasMode::Exact);
    assert!(matches!(s.cas_show_with(1, true, Sliders::Create), CasResult::Ok { .. }));
    let at = s.cas_rows().len() + 1;
    let CasResult::Ok { row } = s.cas_eval(at, "f(2)", CasMode::Exact) else { panic!() };
    assert_eq!(row.output.unwrap().text, "5");
    let a = s.objects().into_iter().find(|o| o.name.as_deref() == Some("a")).unwrap().id;
    assert!(s.set_slider(a, 2.0, None));
    let row = s.cas_rows().into_iter().find(|r| r.row == at).unwrap();
    assert_eq!(row.output.unwrap().text, "9");
}
