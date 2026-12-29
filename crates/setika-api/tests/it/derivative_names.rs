//! D335 (T9): grafen til `f'(x)` heter `f'` og er den deriverte av `f`, også etter redigering,
//! nytt navn, sletting og lagring.

use setika_api::{ObjectPatch, Session};

use crate::common::{answer, code, names, put, put_at, ten_digits};

fn shown(s: &Session, row: usize) -> String {
    s.cas_rows()[row - 1].result.first().map(|l| l.value.text.clone()).unwrap_or_default()
}

fn rename(s: &mut Session, name: &str, to: &str) -> setika_api::InputResult {
    let id = crate::common::id(s, name);
    let patch: ObjectPatch = serde_json::from_value(serde_json::json!({ "name": to })).unwrap();
    s.update_objects(&[id], &patch)
}

#[test]
fn the_graph_of_a_derivative_is_named_with_primes_and_follows_the_function() {
    let mut s = ten_digits();
    put(&mut s, "f(x) := x^3 - 3x");
    let d = put(&mut s, "f'(x)");
    assert_eq!(answer(&d), "f'(x) = 3*x^2 - 3");
    assert!(d.shown);
    let dd = put(&mut s, "f''(x)");
    assert_eq!(answer(&dd), "f''(x) = 6*x");
    assert_eq!(names(&s), ["f", "f'", "f''"]);
    // Bruk av `f'` betyr det samme som før.
    assert_eq!(answer(&put(&mut s, "f'(2)")), "9");
    assert_eq!(answer(&put(&mut s, "Løs(f'(x) = 0)")), "x = -1 ∨ x = 1");
    assert_eq!(answer(&put(&mut s, "Bunnpunkt(f')")), "A = (0, -3)");
    // `f` endres: `f'` følger.
    put_at(&mut s, 1, "f(x) := x^2");
    assert_eq!(shown(&s, 2), "f'(x) = 2*x");
    assert_eq!(shown(&s, 3), "f''(x) = 2");
    assert_eq!(shown(&s, 4), "4");
}

#[test]
fn an_equation_with_a_derivative_is_not_a_new_definition() {
    let mut s = ten_digits();
    put(&mut s, "f(x) := x^3 - 3x");
    // Før: `f'(x) = 0` definerte en ny `f'` lik 0, og `Løs` ga alle tall.
    let r = put(&mut s, "f'(x) = 0");
    assert_eq!(answer(&r), "3*x^2 - 3 = 0");
    assert!(!r.shown && r.defines.is_none());
    assert_eq!(answer(&put(&mut s, "Løs($2)")), "x = -1 ∨ x = 1");
    // `f'` er tatt av den deriverte av `f`.
    assert_eq!(code(&put(&mut s, "f'(x) := 2x")), Some("cas.alreadyDefined"));
    assert_eq!(code(&put(&mut s, "f' = 5")), Some("cas.nameTaken"));
    // Verktøyet Derivert skriver `f'(x) := Derivert(f)`: det er den deriverte, og er lov.
    let mut t = ten_digits();
    put(&mut t, "f(x) := x^2 - 4");
    let tool = put(&mut t, "f'(x) := Derivert(f)");
    assert_eq!((answer(&tool).as_str(), tool.defines.as_deref()), ("f'(x) = 2*x", Some("f'")));
    // Grafen heter fortsatt `f'`.
    assert_eq!(answer(&put(&mut s, "f'(x)")), "f'(x) = 3*x^2 - 3");
    // Uten noen `f` er `y'` et vanlig navn.
    let mut s = ten_digits();
    assert_eq!(answer(&put(&mut s, "y'(x) := 2x")), "y'(x) = 2*x");
    assert_eq!(answer(&put(&mut s, "y'(3)")), "6");
}

#[test]
fn editing_the_row_gives_the_name_the_new_text_has() {
    let mut s = ten_digits();
    put(&mut s, "f(x) := x^2");
    put(&mut s, "f'(x)");
    put(&mut s, "f'(2)");
    put_at(&mut s, 2, "f''(x)");
    assert_eq!(shown(&s, 2), "f''(x) = 2");
    assert_eq!(names(&s), ["f", "f''"]);
    // Ikke lenger den deriverte: navnet `f'` slippes, og `f'(2)` er fortsatt den deriverte.
    put_at(&mut s, 2, "x^2 + 1");
    assert_eq!(shown(&s, 2), "g(x) = x^2 + 1");
    assert_eq!(shown(&s, 3), "4");
    put_at(&mut s, 2, "f'(x)");
    assert_eq!(shown(&s, 2), "f'(x) = 2*x");
    // Slettet og skrevet på nytt.
    assert!(s.cas_delete(2));
    assert_eq!(names(&s), ["f"]);
    assert_eq!(answer(&put(&mut s, "f'(x)")), "f'(x) = 2*x");
    // En funksjon av t.
    let mut s = ten_digits();
    put(&mut s, "f(t) := t^2");
    assert_eq!(answer(&put(&mut s, "f'(t)")), "f'(t) = 2*t");
}

#[test]
fn a_new_name_for_the_function_renames_its_derivatives() {
    let mut s = ten_digits();
    put(&mut s, "f(x) := x^2");
    put(&mut s, "f'(x)");
    put(&mut s, "f'(2)");
    assert!(matches!(rename(&mut s, "f", "q"), setika_api::InputResult::Ok { .. }));
    assert_eq!(names(&s), ["q", "q'"]);
    assert_eq!(shown(&s, 2), "q'(x) = 2*x");
    assert_eq!(shown(&s, 3), "4");
    // Et annet objekt kan ikke ta navnet til den deriverte.
    put(&mut s, "g(x) := x^3");
    let other = names(&s).last().cloned().unwrap();
    let refused = rename(&mut s, &other, "q'");
    assert!(matches!(refused, setika_api::InputResult::Error { .. }), "{refused:?}");
    // Slettes funksjonen, går den deriverte med.
    assert!(s.cas_delete(1));
    assert!(!names(&s).iter().any(|n| n == "q'"));
}

#[test]
fn the_derivative_survives_saving_and_loading() {
    let mut s = ten_digits();
    put(&mut s, "f(x) := x^3 - 3x");
    put(&mut s, "f'(x)");
    put(&mut s, "f''(x)");
    let mut loaded = Session::new();
    loaded.load_document(&s.to_document().unwrap()).unwrap();
    assert_eq!(names(&loaded), ["f", "f'", "f''"]);
    assert_eq!(shown(&loaded, 2), "f'(x) = 3*x^2 - 3");
    assert_eq!(shown(&loaded, 3), "f''(x) = 6*x");
    put_at(&mut loaded, 1, "f(x) := x^4");
    assert_eq!(shown(&loaded, 2), "f'(x) = 4*x^3");
    assert_eq!(shown(&loaded, 3), "f''(x) = 12*x^2");
}

#[test]
fn an_equation_with_the_derivative_after_its_graph_is_an_equation() {
    let mut s = ten_digits();
    put(&mut s, "f(x) := x^3");
    put(&mut s, "f'(x)");
    let r = put(&mut s, "f'(x) = x");
    assert_eq!(answer(&r), "3*x^2 = x");
    assert!(code(&r).is_none() && r.defines.is_none());
    assert_eq!(answer(&put(&mut s, "f'(2)")), "12");
}

#[test]
fn a_function_after_its_own_primed_name_is_refused() {
    // `f'` definert før `f`: `f` kan ikke bli en funksjon, ellers ville `f'` vært to ting.
    let mut s = ten_digits();
    put(&mut s, "f'(x) := 2x");
    let r = put(&mut s, "f(x) := x^3");
    assert_eq!(code(&r), Some("cas.alreadyDefined"));
    let params = format!("{:?}", r.error.as_ref().unwrap().params);
    assert!(params.contains("\"f'\"") && params.contains("\"1\""), "{params}");
    assert_eq!(names(&s), ["f'"]);
    assert_eq!(answer(&put(&mut s, "f'(2)")), "4");
    // Rad 1 rettet til noe annet: da er `f` ledig.
    put_at(&mut s, 1, "g(x) := 2x");
    assert_eq!(shown(&s, 2), "f(x) = x^3");
}

#[test]
fn a_new_name_whose_derivative_is_taken_is_refused() {
    let mut s = ten_digits();
    put(&mut s, "q'(x) := 2x");
    put(&mut s, "f(x) := x^3");
    put(&mut s, "f'(x)");
    let refused = rename(&mut s, "f", "q");
    assert!(matches!(refused, setika_api::InputResult::Error { .. }), "{refused:?}");
    assert_eq!(names(&s), ["q'", "f", "f'"]);
    assert_eq!(answer(&put(&mut s, "q'(2)")), "4");
    assert_eq!(answer(&put(&mut s, "f'(2)")), "12");
}

/// `f'` uten argument er kjent når `f` er det, også før `f'` er tegnet. Før ga alle disse
/// `unknownName`, mens `Løs(f' = 0)` virket.
#[test]
fn a_derivative_without_an_argument_is_known_in_every_command() {
    for (row, expected) in [
        ("Nullpunkt(f')", "x = 0"),
        ("Integral(f'; -1, 2)", "3"),
        ("Deriver(f')", "2"),
        ("Grense(f'; 2)", "4"),
        ("Løs(f' = 4)", "x = 2"),
        ("h(x) := f'", "h(x) = 2*x"),
    ] {
        let mut s = ten_digits();
        put(&mut s, "f(x) := x^2");
        assert_eq!(answer(&put(&mut s, row)), expected, "{row}");
    }
    let mut s = ten_digits();
    assert_eq!(code(&put(&mut s, "Nullpunkt(f')")), Some("unknownName"));
}

/// Svaret er én linje med navnet én gang, også når mengden eller en delt forskrift følger med.
#[test]
fn a_derivative_with_a_domain_is_written_on_one_line() {
    let cases = [
        ("f(x) := x^2, x > 0", "f'(x)", "f'(x) = 2*x, x > 0"),
        ("f(x) := x^2, x > 0", "f''(x)", "f''(x) = 2, x > 0"),
        ("f(t) := t^2, 0 <= t <= 3", "f'(t)", "f'(t) = 2*t, 0 <= t <= 3"),
        ("f(x) := Hvis(x < 0, -x, 2x)", "f'(x)", "f'(x) := -1, x < 0; 2, x > 0"),
    ];
    for (definition, input, want) in cases {
        let mut s = ten_digits();
        put(&mut s, definition);
        put(&mut s, input);
        let lines: Vec<String> =
            s.cas_rows()[1].result.iter().map(|l| l.value.text.clone()).collect();
        assert_eq!(lines, [want], "{definition}, {input}");
    }
}
