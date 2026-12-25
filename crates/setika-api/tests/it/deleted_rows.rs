//! Sletting av rader: `$n` til en slettet rad står som eleven skrev den og binder seg aldri til en
//! annen rad (#163), og en uvedkommende rad tar ikke objektet til en rad som venter (#161).

use setika_api::{CasMode, CasResult, CasRowDto, Session};

use crate::common::{code, put, ten_digits};

fn rows(s: &Session) -> Vec<(String, String)> {
    s.cas_rows()
        .iter()
        .map(|r| {
            let shown = r.error.as_ref().map(|e| e.code.clone());
            let shown =
                shown.unwrap_or_else(|| r.output.clone().map(|o| o.text).unwrap_or_default());
            (r.input.clone(), shown)
        })
        .collect()
}

fn pairs(list: &[(&str, &str)]) -> Vec<(String, String)> {
    list.iter().map(|(a, b)| ((*a).to_owned(), (*b).to_owned())).collect()
}

fn eval(s: &mut Session, row: usize, text: &str) -> CasRowDto {
    match s.cas_eval(row, text, CasMode::Exact) {
        CasResult::Ok { row } => *row,
        CasResult::Error { error, .. } => panic!("{text}: {error:?}"),
    }
}

fn reopened(s: &Session) -> Session {
    let mut loaded = ten_digits();
    loaded.load_document(&s.to_document().unwrap()).unwrap();
    loaded
}

const GONE: &str = "cas.rowDeleted";

/// #163: `-2`, `g(x) := x + $1`, slett rad 1. Raden står med `$1`, ikke `$0`, og sier at raden
/// den viste til, er slettet. Meldingen har navnet eleven skrev.
#[test]
fn a_reference_to_a_deleted_row_keeps_what_the_student_wrote() {
    let mut s = ten_digits();
    put(&mut s, "-2");
    put(&mut s, "g(x) := x + $1");
    assert!(s.cas_delete(1));
    assert_eq!(rows(&s), pairs(&[("g(x) := x + $1", GONE)]));
    let row = &s.cas_rows()[0];
    assert_eq!(
        row.error.as_ref().unwrap().params.get("name").map(|v| format!("{v:?}")),
        Some("Text(\"$1\")".to_owned())
    );
    assert!(row.output.is_none());
    // Mattefeltet får det samme som teksten.
    assert_eq!(row.input_latex.as_deref(), Some(r"g(x):=x+\$1"));
    // Lagret og åpnet: det samme.
    assert_eq!(rows(&reopened(&s)), pairs(&[("g(x) := x + $1", GONE)]));
    // Angre gir raden og referansen tilbake.
    s.undo();
    assert_eq!(rows(&s), pairs(&[("-2", "-2"), ("g(x) := x + $1", "g(x) = x - 2")]));
}

/// Den slettede referansen binder seg aldri til raden som flytter opp, heller ikke ved Enter på
/// raden uten endring, ved en ny sletting over eller ved lagring. Andre referanser i samme rad
/// får nye numre som før.
#[test]
fn a_reference_to_a_deleted_row_never_points_at_another_row() {
    let mut s = ten_digits();
    for text in ["-2", "7", "8", "g(x) := x + $1", "h(x) := x + $3 + $1", "$2 + 1"] {
        put(&mut s, text);
    }
    assert!(s.cas_delete(1));
    assert_eq!(
        rows(&s),
        pairs(&[
            ("7", "7"),
            ("8", "8"),
            ("g(x) := x + $1", GONE),
            ("h(x) := x + $2 + $1", GONE),
            ("$1 + 1", "8"),
        ])
    );
    // Enter på raden uten endring: den viser fortsatt til den slettede raden.
    let again = s.cas_eval(3, "g(x) := x + $1", CasMode::Exact);
    assert!(matches!(&again, CasResult::Error { error, .. } if error.code == GONE), "{again:?}");
    assert_eq!(code(&s.cas_rows()[2]), Some(GONE));
    // Mattefeltet sender teksten uten mellomrom.
    let again = s.cas_eval(3, "g(x):=x+$1", CasMode::Exact);
    assert!(matches!(&again, CasResult::Error { error, .. } if error.code == GONE), "{again:?}");
    // En ny sletting over: den slettede referansen står, den andre får nytt nummer.
    assert!(s.cas_delete(1));
    assert_eq!(
        rows(&s),
        pairs(&[
            ("8", "8"),
            ("g(x) := x + $1", GONE),
            ("h(x) := x + $1 + $1", GONE),
            ("$1 + 1", GONE)
        ])
    );
    assert_eq!(rows(&reopened(&s)), rows(&s));
    // Eleven skriver raden om: da er `$1` det eleven skrev nå.
    eval(&mut s, 2, "g(x) := x + $1 + 0");
    assert_eq!(rows(&s)[1], ("g(x) := x + $1 + 0".to_owned(), "g(x) = x + 8 + 0".to_owned()));
}

/// #161: `7`, `f(x) := x^2` med egen linjetykkelse, skjult i Egenskaper, skrevet om til
/// `f(x) := a*x` uten a. Å slette rad 1, som f ikke bruker, endrer ikke f: objektet står skjult
/// med stilen sin, og raden får det tilbake, fortsatt skjult, når den er rettet (E131).
#[test]
fn deleting_an_unrelated_row_keeps_the_object_of_a_hidden_row_waiting_for_a_name() {
    use setika_api::ObjectPatch;
    let mut s = ten_digits();
    eval(&mut s, 1, "7");
    eval(&mut s, 2, "f(x) := x^2");
    let f = s.cas_rows()[1].object.expect("f");
    let style = ObjectPatch { line_width: Some(6.0), visible: Some(false), ..Default::default() };
    s.update_objects(&[f], &style);
    assert!(!s.cas_rows()[1].shown);
    assert!(matches!(s.cas_eval(2, "f(x) := a*x", CasMode::Exact), CasResult::Ok { .. }));
    let kept = |s: &Session| s.objects().into_iter().find(|o| o.id == f);
    let before = kept(&s).expect("f står etter omskrivingen");
    assert!(s.cas_delete(1));
    let after = kept(&s).expect("f står etter slettingen");
    assert_eq!((after.line_width, after.visible), (6.0, false));
    assert_eq!(after.line_width, before.line_width);
    // Rettet: samme objekt, med stilen og fortsatt skjult.
    let row = eval(&mut s, 1, "f(x) := 2x");
    assert_eq!(row.object, Some(f), "samme objekt");
    assert!(!row.shown, "eleven skjulte f");
    let object = kept(&s).expect("f");
    assert_eq!((object.line_width, object.visible), (6.0, false));
    // Lagret og åpnet: det samme.
    let s = reopened(&s);
    let object = s.objects().into_iter().find(|o| o.name.as_deref() == Some("f")).expect("f");
    assert_eq!((object.line_width, object.visible), (6.0, false));
    assert!(!s.cas_rows()[0].shown);
}

/// Motstykket til #161: en rad eleven har skjult, som bygger på raden som slettes, mister objektet
/// som i et nytt dokument (D366).
#[test]
fn deleting_the_row_a_hidden_row_uses_still_drops_its_object() {
    use setika_api::ObjectPatch;
    let mut s = ten_digits();
    eval(&mut s, 1, "7");
    eval(&mut s, 2, "g(x) := x + $1");
    let g = s.cas_rows()[1].object.expect("g");
    s.update_objects(&[g], &ObjectPatch { visible: Some(false), ..Default::default() });
    assert!(s.cas_delete(1));
    assert!(s.objects().into_iter().all(|o| o.id != g), "g går med raden den bygget på");
    assert_eq!(code(&s.cas_rows()[0]), Some(GONE));
}
