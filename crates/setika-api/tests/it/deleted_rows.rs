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
/// `f(x) := a*x` uten a. Å slette rad 1, som f ikke bruker, endrer ikke f: raden får objektet
/// tilbake med stilen, fortsatt skjult, når den er rettet (E131), også fra en lagret fil.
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
    assert!(kept(&s).is_none(), "den gamle f står i figuren");
    assert!(s.cas_delete(1));
    // Angre gir rad 1 tilbake, og før omskrivingen står f som før.
    assert!(s.undo());
    assert_eq!(s.cas_rows().len(), 2);
    assert!(s.undo());
    let undone = kept(&s).expect("f står etter angre");
    assert_eq!((undone.line_width, undone.visible), (6.0, false));
    assert!(s.redo());
    assert!(s.cas_delete(1));
    // Lagret mens raden venter, og rettet etter åpning: stilen er der, og f er fortsatt skjult.
    let mut opened = reopened(&s);
    assert!(!eval(&mut opened, 1, "f(x) := 2x").shown);
    let object = opened.objects().into_iter().find(|o| o.name.as_deref() == Some("f")).expect("f");
    assert_eq!((object.line_width, object.visible), (6.0, false));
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

/// Meldingen etter sletting av en rad med en `$n` til en slettet rad, nevner `$n` slik eleven
/// skrev den.
#[test]
fn deleting_a_row_with_a_reference_to_a_deleted_row_names_it_as_written() {
    let mut s = ten_digits();
    eval(&mut s, 1, "7");
    eval(&mut s, 2, "$1 + 1");
    assert!(s.cas_delete(1));
    let report = s.cas_delete_reporting(1).expect("raden slettes");
    assert_eq!(report.name, "$1 + 1");
}

/// Motstykket til #161: en rad som bygger på raden som slettes, mister objektet som i et nytt
/// dokument (D366), vist eller skjult i Egenskaper, også med egne glidere, flere løsninger, et
/// punkt og et tall.
#[test]
fn deleting_the_row_a_row_uses_still_drops_its_object_shown_or_hidden() {
    use setika_api::{ObjectPatch, Sliders};
    let cases: [(&str, bool); 5] = [
        ("g(x) := x + $1", false),
        ("g(x) := a x + $1", true),
        ("Nullpunkt(x^2 - $1)", false),
        ("P := (1, $1)", false),
        ("b := $1 + 1", false),
    ];
    for (text, sliders) in cases {
        for hide in [false, true] {
            let mut s = ten_digits();
            eval(&mut s, 1, "4");
            eval(&mut s, 2, text);
            if !s.cas_rows()[1].shown {
                let shown = s.cas_show_with(2, true, Sliders::Create);
                assert!(matches!(shown, CasResult::Ok { .. }), "{text}: {shown:?}");
            }
            assert_eq!(s.cas_rows()[1].row_sliders.is_empty(), !sliders, "{text}");
            let id = s.cas_rows()[1].object.unwrap_or_else(|| panic!("{text}"));
            let before: Vec<u64> = s.objects().into_iter().map(|o| o.id).collect();
            if hide {
                s.update_objects(
                    &before,
                    &ObjectPatch { visible: Some(false), ..Default::default() },
                );
            }
            assert!(s.cas_delete(1));
            let left: Vec<u64> = s.objects().into_iter().map(|o| o.id).collect();
            assert!(!left.contains(&id), "{text} skjult {hide}: objektet står igjen");
            assert_eq!(code(&s.cas_rows()[0]), Some(GONE), "{text}");
            assert!(s.undo());
            let back: Vec<u64> = s.objects().into_iter().map(|o| o.id).collect();
            assert_eq!(back, before, "{text} skjult {hide}: angre gir alt tilbake");
        }
    }
}

/// Review S30 F4: `$01` i tekst i anførselstegn er tekst, ikke en referanse til en slettet rad.
#[test]
fn a_dollar_amount_in_text_is_not_a_deleted_row() {
    let mut s = ten_digits();
    let row = eval(&mut s, 1, "\"Pris $01\"");
    assert_eq!(row.error, None, "{row:?}");
    assert_eq!(row.input, "\"Pris $01\"");
}

/// Review S30 F2: bare en rad med en referanse til en slettet rad beholder det lagrede ved Enter,
/// og et mellomrom mellom to navn eller tall teller. `$1 + 1 2` lagres ikke (avvist), så
/// tilfellet er `x y` rettet til `xy`.
#[test]
fn enter_keeps_the_stored_text_only_for_a_deleted_reference_and_same_tokens() {
    let mut s = ten_digits();
    eval(&mut s, 1, "5");
    eval(&mut s, 2, "$1 + x y");
    let _ = s.cas_eval(2, "$1 + xy", CasMode::Exact);
    assert_eq!(s.cas_rows()[1].input, "$1 + xy");
    // Med en slettet referanse: uendret uten mellomrom står slettet; et nytt tall er ny tekst.
    let mut s = ten_digits();
    eval(&mut s, 1, "5");
    eval(&mut s, 2, "6");
    eval(&mut s, 3, "g(x) := x y + $1");
    assert!(s.cas_delete(1));
    assert_eq!(s.cas_rows()[1].input, "g(x) := x y + $1");
    let _ = s.cas_eval(2, "g(x) := x y+$1", CasMode::Exact);
    assert_eq!(code(&s.cas_rows()[1]), Some(GONE), "uendret, bare uten mellomrom");
    let _ = s.cas_eval(2, "g(x) := xy + $1", CasMode::Exact);
    assert_eq!(s.cas_rows()[1].input, "g(x) := xy + $1", "`xy` er ikke `x y`");
    assert_ne!(code(&s.cas_rows()[1]), Some(GONE));
}
