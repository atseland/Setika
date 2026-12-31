//! #274: tangenten til en graf er eksakt i kommandoene som bruker den, med navn og skrevet inn, som
//! linjen med samme likning er.

use crate::common::{after, code, put, put_at};
use serde_json::to_value;
use setika_api::{CasRowDto, Host, Session};

/// Den siste raden med tegnet foran hvert svar, eller feilkoden.
fn said(row: &CasRowDto) -> String {
    if let Some(code) = code(row) {
        return code.to_owned();
    }
    let row = to_value(row).unwrap();
    let lines = row["result"].as_array().unwrap().iter().map(|line| {
        let sign = if line["sign"] == "approx" { "≈ " } else { "" };
        format!("{sign}{}", line["value"]["text"].as_str().unwrap())
    });
    lines.collect::<Vec<_>>().join(" | ")
}

fn last(rows: &[&str]) -> String {
    let (text, before) = rows.split_last().unwrap();
    said(&after(before, text))
}

const F: &str = "f(x) := x^2";
const Q: &str = "Q := (0, -2)";

#[test]
fn a_tangent_to_a_graph_is_exact_where_it_is_used() {
    let t = "t := Tangent(Q, f, 1)";
    for (rows, expected) in [
        (&[F, Q, "Skjæring(Tangent(Q, f, 1), y = 0)"][..], "A = (-sqrt(2)/2, 0)"),
        (&[F, Q, "Skjæring(Tangent(Q, f, 2), y = 0)"], "A = (sqrt(2)/2, 0)"),
        (&[F, Q, "Skjæring(Tangent(Q, f, 3), y = 0)"], "cas.tangentNumber"),
        (&[F, Q, t, "Skjæring(t, y = 0)"], "A = (-sqrt(2)/2, 0)"),
        (&[F, Q, t, "Stigning(t)"], "-2*sqrt(2)"),
        (&[F, Q, t, "Avstand(t, (0, 3))"], "5/3"),
        (&[F, Q, t, "Skjæring(Parallell(t, (1, 1)), y = 0)"], "A = (1 + sqrt(2)/4, 0)"),
        (&[F, "Skjæring(Tangent(1/3, f), y = 0)"], "A = (1/6, 0)"),
        (&[F, "Skjæring(Tangent(1, f), x = 0)"], "A = (0, -1)"),
        (&[F, "Skjæring(Tangent(1, f), Tangent(2, f))"], "A = (3/2, 2)"),
        (&[F, "Avstand(Tangent(1, f), (0, 3))"], "4*sqrt(5)/5"),
        (&["Skjæring(Tangent(1/3, x^2), y = 0)"], "A = (1/6, 0)"),
        (&["f(x) := e^x", "Skjæring(Tangent((0, 0), f, 1), x = 1)"], "A = (1, e)"),
        (&["f(x) := Hvis(x < 1, x^2, 2x - 1)", "Skjæring(Tangent(1/3, f), y = 0)"], "A = (1/6, 0)"),
        (
            &["f(x) := x^2, 0 <= x <= 2", "Skjæring(Tangent((0, -2), f, 1), y = 0)"],
            "A = (sqrt(2)/2, 0)",
        ),
        // Et konstruert punkt med eksakte koordinater.
        (
            &[F, "P := Midtpunkt((0, -1), (0, -3))", "Skjæring(Tangent(P, f, 1), y = 0)"],
            "A = (-sqrt(2)/2, 0)",
        ),
        (&["f(x) := 0", "Skjæring(Tangent(0, f), x = 0)"], "A = (0, 0)"),
    ] {
        assert_eq!(last(rows), expected, "{rows:?}");
    }
}

/// Desimaltall eleven skrev, gir desimaler, og en tangent funnet ved søk er ikke eksakt.
#[test]
fn a_tangent_that_is_not_exact_stays_decimal() {
    let g = "g(x) := e^x + x";
    for (rows, expected) in [
        (&["f(x) := 0.5x^2", "Skjæring(Tangent(1, f), y = 0)"][..], "A = (0.5, 0)"),
        (&["f(x) := 0.5x^2", "Skjæring(Tangent((0, -1), f, 1), y = 0)"], "A ≈ (-0.7071067812, 0)"),
        (
            &["a := 0.3", "f(x) := a*x^2", "Skjæring(Tangent(1/3, f), y = 1)"],
            "A ≈ (5.166666667, 1)",
        ),
        (&[F, "Skjæring(Tangent(0.5, f), y = 1)"], "A = (1.25, 1)"),
        (&[g, "Skjæring(Tangent((0, -3), g, 1), y = 0)"], "A ≈ (0.5024598963, 0)"),
        (&[g, "Stigning(Tangent((0, -3), g, 1))"], "≈ 5.97062576"),
    ] {
        assert_eq!(last(rows), expected, "{rows:?}");
    }
}

/// Punktet og funksjonen redigeres, hentes tilbake, lagres og åpnes.
#[test]
fn the_crossing_follows_the_tangent() {
    let mut host = Host::new(None);
    let s = &mut host.session;
    for row in [F, Q, "Skjæring(Tangent(Q, f, 1), y = 0)"] {
        put(s, row);
    }
    let shown = |s: &Session| said(&s.cas_rows()[2]);
    let first = "A = (-sqrt(2)/2, 0)";
    assert_eq!(shown(s), first);
    put_at(s, 2, "Q := (0, -3)");
    assert_eq!(shown(s), "A = (-sqrt(3)/2, 0)");
    put_at(s, 1, "f(x) := 2x^2");
    assert_eq!(shown(s), "A = (-sqrt(6)/4, 0)");
    put_at(s, 2, "Q := (0, 1)");
    assert_eq!(shown(s), "cas.noTangentFromPoint");
    for _ in 0..3 {
        assert!(s.undo());
    }
    assert_eq!(shown(s), first);
    assert!(s.redo());
    assert_eq!(shown(s), "A = (-sqrt(3)/2, 0)");
    assert!(s.undo());
    let path = std::env::temp_dir().join(format!("setika-tangent-{}.set", std::process::id()));
    host.save_to(path.clone()).unwrap();
    let mut other = Host::new(None);
    other.open(path.clone()).unwrap();
    std::fs::remove_file(&path).unwrap();
    assert_eq!(shown(&other.session), first);
}
