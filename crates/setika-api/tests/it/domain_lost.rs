//! E85 (1): en rad der forenklingen tar bort et krav, sier det i en merknad, og en definisjon
//! regner videre med uttrykket slik det er skrevet.

use serde_json::{Value, to_value};
use setika_api::{CasMode, CasResult};

/// Radene i én økt; merknaden (koden og teksten) og svaret eller feilkoden på hver rad.
fn rows(texts: &[&str]) -> Vec<(Option<String>, String)> {
    rows_in(setika_doc::AngleUnit::Radians, texts)
}

fn rows_in(unit: setika_doc::AngleUnit, texts: &[&str]) -> Vec<(Option<String>, String)> {
    let mut session = crate::common::ten_digits();
    let mut settings = session.settings();
    settings.angle_unit = unit;
    session.set_settings(settings);
    for (i, text) in texts.iter().enumerate() {
        let CasResult::Ok { .. } = session.cas_eval(i + 1, text, CasMode::Exact) else {
            panic!("{text}: kunne ikke leses")
        };
    }
    to_value(session.cas_rows())
        .unwrap()
        .as_array()
        .unwrap()
        .iter()
        .map(|r: &Value| {
            let note = r["note"]["code"]
                .as_str()
                .map(|code| format!("{code}: {}", r["note"]["message"].as_str().unwrap_or("")));
            let answer = match r["error"]["code"].as_str() {
                Some(code) => format!("ERR {code}"),
                None => r["output"]["text"].as_str().unwrap_or("").to_owned(),
            };
            (note, answer)
        })
        .collect()
}

fn says(note: &Option<String>, condition: &str) -> bool {
    note.as_deref().is_some_and(|n| {
        n.starts_with("cas.domainLost") && n.contains(&format!("når {condition}."))
    })
}

#[test]
fn a_simplification_that_removes_a_requirement_says_so() {
    let got = rows(&[
        "Forenkle(sqrt(x)^2)",
        "e^(ln(x))",
        "Faktoriser((x^2 - 1)/(x - 1))",
        "Utvid((x^2 - 1)/(x - 1))",
        "x/x",
    ]);
    for ((note, answer), condition) in got.iter().zip(["x ≥ 0", "x > 0", "x ≠ 1", "x ≠ 1", "x ≠ 0"])
    {
        assert!(says(note, condition), "{answer}: {note:?}");
    }
}

#[test]
fn a_definition_keeps_the_requirement_it_was_written_with() {
    let got = rows(&["h(x) := x/x", "h(0)", "h(2)"]);
    assert!(says(&got[0].0, "x ≠ 0"), "{got:?}");
    assert_eq!(got[1].1, "ERR cas.undefined", "{got:?}");
    assert_eq!(got[2].1, "1", "{got:?}");
}

/// Definisjonen som regnes videre med, er motorens form (radianer), ikke gradformen som vises:
/// `sin(x)` blir ikke `sin(180 x/π)` i noen av vinkelmodusene.
#[test]
fn a_definition_kept_as_written_keeps_its_angles() {
    use setika_doc::AngleUnit;
    for (unit, at) in [(AngleUnit::Radians, "π/2"), (AngleUnit::Degrees, "90")] {
        let got = rows_in(
            unit,
            &[
                "f(x) := sin(x) + x/x",
                &format!("f({at})"),
                "g(x) := f(x) + x/x",
                &format!("g({at})"),
                "f(0)",
            ],
        );
        assert!(says(&got[0].0, "x ≠ 0"), "{unit:?}: {got:?}");
        assert_eq!(got[1].1, "2", "{unit:?}: {got:?}");
        assert_eq!(got[3].1, "3", "{unit:?}: {got:?}");
        assert_eq!(got[4].1, "ERR cas.undefined", "{unit:?}: {got:?}");
    }
}

#[test]
fn no_note_when_nothing_is_lost() {
    for texts in [
        &["sqrt(x)"][..],
        &["1/x"],
        &["2 ln(x)"],
        &["sqrt(x^2 + 1)^2"],
        &["p(x) := sqrt(x)^2, x > 0"],
        &["a := 3", "sqrt(a)^2"],
        &["Løs(x/x = 1)"],
        &["Deriver(sqrt(x)^2)"],
    ] {
        let got = rows(texts);
        let last = got.last().unwrap();
        assert!(
            last.0.as_deref().is_none_or(|n| !n.starts_with("cas.domainLost")),
            "{texts:?}: {last:?}"
        );
    }
}
