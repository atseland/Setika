//! Glidere lages bare når det er bedt om, og raden som ba om dem, eier dem (G1).

use crate::common::eval;
use setika_api::{CasMode, CasResult, InputResult, Session};
use setika_geo::Sliders;

fn names(s: &Session) -> Vec<String> {
    s.objects().into_iter().filter_map(|o| o.name).collect()
}

fn texts(s: &Session) -> Vec<String> {
    s.objects().into_iter().map(|o| o.text).collect()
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
    // Knappen sender det samme med valget. Gliderne har skjulte navn og er raden sine.
    assert!(matches!(s.cas_show_with(1, true, Sliders::Create), CasResult::Ok { .. }));
    // Gliderne er objekter, men står ikke blant objektene eleven ser.
    assert_eq!(names(&s), ["f"]);
    assert_eq!(s.construction().objects().count(), 3);
    assert_eq!(s.cas_rows().len(), 1);
    let rows = s.cas_rows();
    let owned: Vec<&str> = rows[0].row_sliders.iter().map(|r| r.name.as_str()).collect();
    assert_eq!(owned, ["a", "b"]);
    assert!(s.undo());
    assert!(s.objects().is_empty());
    assert!(s.cas_rows()[0].row_sliders.is_empty());
}

#[test]
fn a_shown_row_edited_to_need_sliders_waits_for_them() {
    let mut s = Session::new();
    casted(s.cas_eval(1, "f(x) = x^2", CasMode::Keep));
    assert!(matches!(s.cas_show(1, true), CasResult::Ok { .. }));
    assert_eq!(texts(&s), ["f(x) = x^2"]);
    // Raden endres til å trenge en glider: den gamle grafen er borte, og ingen glider lages.
    let CasResult::Ok { row } = s.cas_eval(1, "f(x) = a x^2", CasMode::Keep) else { panic!() };
    assert!(texts(&s).is_empty());
    // Raden spør med «Lag glider a» (S1), og knappen gjør objektet til det raden sier.
    assert_eq!(row.undefined_names, ["a"]);
    assert!(matches!(s.cas_show_with(1, true, Sliders::Create), CasResult::Ok { .. }));
    assert_eq!(texts(&s), ["f(x) = a*x^2"]);
    assert!(s.cas_rows()[0].undefined_names.is_empty());
    // Ett angresteg fjerner grafen og glideren, og ett til gir den gamle tilbake.
    assert!(s.undo());
    assert!(texts(&s).is_empty());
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

/// Et tall under funksjonen viser gliderne til raden over og følger dem når de dras (#142, eierens
/// valg 2026-12-24); navnene er fortsatt frie i raden under (D14).
#[test]
fn a_number_below_follows_the_sliders_of_the_row_above() {
    let mut s = Session::new();
    s.cas_eval(1, "f(x) = a x^2 + b", CasMode::Exact);
    assert!(matches!(s.cas_show_with(1, true, Sliders::Create), CasResult::Ok { .. }));
    let at = s.cas_rows().len() + 1;
    let CasResult::Ok { row } = s.cas_eval(at, "f(2)", CasMode::Exact) else { panic!() };
    assert_eq!(row.output.unwrap().text, "5");
    let a = s.cas_rows()[0].row_sliders[0].id;
    assert!(s.set_slider(a, 2.0, None));
    let row = s.cas_rows().into_iter().find(|r| r.row == at).unwrap();
    assert_eq!(row.output.unwrap().text, "9");
    let CasResult::Ok { row } = s.cas_eval(at + 1, "a + b", CasMode::Exact) else { panic!() };
    assert_eq!(row.output.unwrap().text, "a + b");
}
