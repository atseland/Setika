//! #274: svaret på en `Løs`, hentet med navn, `$n`, `ans` eller som et kall i kallet, er alternativer.
//! Som et likningssett ville alle løsningene gjelde samtidig, og svaret ble tomt.

use crate::common::{after, answer, code, put, put_at, ten_digits};
use setika_api::{CalcResult, CalcReuse, Host, Session};

/// Svaret på den siste raden, eller feilkoden.
fn last(rows: &[&str]) -> String {
    let (text, before) = rows.split_last().unwrap();
    let row = after(before, text);
    code(&row).map_or_else(|| answer(&row), str::to_owned)
}

#[test]
fn a_named_solution_is_read_as_a_statement() {
    let u = "u := Løs(x^2 = 4)";
    for (rows, expected) in [
        (&[u, "Løs(u; x)"][..], "x = -2 ∨ x = 2"),
        (&[u, "Løs(u)"], "x = -2 ∨ x = 2"),
        (&[u, "KLøs(u; x)"], "x = -2 ∨ x = 2"),
        (&[u, "Løs(u og x > 0; x)"], "x = 2"),
        (&[u, "Løs(u, x > 0; x)"], "x = 2"),
        (&[u, "Løs(u og x > 5; x)"], "{}"),
        (&[u, "Løs(u eller x = 7; x)"], "x = -2 ∨ x = 2 ∨ x = 7"),
        (&[u, "v := u", "Løs(v; x)"], "x = -2 ∨ x = 2"),
        (&[u, "w := u og x > 0", "Løs(w; x)"], "x = 2"),
        (&["Løs(x^2 = 4)", "Løs($1; x)"], "x = -2 ∨ x = 2"),
        (&["Løs(x^2 = 4)", "Løs($1 og x > 0; x)"], "x = 2"),
        (&["Løs(Løs(x^2 = 4) og x > 0; x)"], "x = 2"),
        (&["u := Løs(x^2 > 4)", "Løs(u; x)"], "x < -2 ∨ x > 2"),
        (&["u := Løs(x^2 > 4)", "Løs(u og x > 0; x)"], "x > 2"),
        (&["u := Løs(x^2 < 4)", "Løs(u; x)"], "-2 < x < 2"),
        (&["u := Løs((x-1)(x-2)(x-3) = 0)", "Løs(u og x >= 2; x)"], "x = 2 ∨ x = 3"),
        (&["u := Nullpunkt(x^2 - 4)", "Løs(u; x)"], "x = -2 ∨ x = 2"),
        (&["u := Løs(x^2 = 0)", "Løs(u; x)"], "x = 0"),
        // Ingen løsning, og alle tall.
        (&["u := Løs(x^2 = -4)", "Løs(u; x)"], "{}"),
        (&["u := Løs(x^2 = -4)", "Løs(u eller x = 1; x)"], "x = 1"),
        (&["u := Løs(x = x)", "Løs(u og x > 2; x)"], "x > 2"),
        // Komplekse løsninger er ikke reelle.
        (&["u := KLøs(x^2 = -4)", "KLøs(u; x)"], "x = -2*i ∨ x = 2*i"),
        (&["u := KLøs(x^2 = -4)", "Løs(u; x)"], "cas.nonReal"),
        // Løsninger for alle hele tall k kan ikke skrives som likninger: heller en feil enn `{}`.
        (&["u := Løs(sin(x) = 1/2)", "Løs(u; x)"], "cas.cannotSolve"),
    ] {
        assert_eq!(last(rows), expected, "{rows:?}");
    }
}

#[test]
fn a_solved_system_is_read_as_one_requirement_per_solution() {
    let u = "u := Løs(x^2 + y^2 = 5, x - y = 1; x, y)";
    let both = "(x = -1, y = -2) ∨ (x = 2, y = 1)";
    assert_eq!(last(&[u, "Løs(u; x, y)"]), both);
    assert_eq!(last(&[u, "Løs($1; x, y)"]), both);
    let one = "u := Løs(x + y = 3, x - y = 1; x, y)";
    assert_eq!(last(&[one, "Løs(u; x, y)"]), "x = 2, y = 1");
    let line = "Løs(u, y = x + 1; x, y)";
    assert_eq!(last(&["u := Løs(x^2 = 4)", line]), "(x = -2, y = -1) ∨ (x = 2, y = 3)");
}

/// En liste eleven har skrevet, er et likningssett, også med navn. En liste med tall er ingen av
/// delene.
#[test]
fn a_written_list_is_still_a_system() {
    assert_eq!(last(&["u := {x > 1, x < 5}", "Løs(u; x)"]), "1 < x < 5");
    assert_eq!(last(&["u := {x + y = 3, x - y = 1}", "Løs(u; x, y)"]), "x = 2, y = 1");
    assert_eq!(last(&["Løs({x + y - 3, x - y - 1}; x, y)"]), "x = 2, y = 1");
    assert_eq!(last(&["Løs({1, 2}; x)"]), "cas.notList");
    assert_eq!(last(&["Løs({0, 0}; x)"]), "cas.notList");
    assert_eq!(last(&["Løs({1, x + y - 2, x - y}; x, y)"]), "cas.notList");
    // `0` ved siden av likninger er `0 = 0`, som et ledd som er forkortet bort (#277).
    for zero in ["{0, x + y - 2, x - y}", "{x + y - 2, x - y, 1 - 1}"] {
        assert_eq!(last(&[&format!("Løs({zero}; x, y)")]), "x = 1, y = 1", "{zero}");
    }
    assert_eq!(last(&["Løs({0, x - 2}; x)"]), "x = 2");
    assert_eq!(last(&["u := {1, 2}", "Løs(u; x)"]), "cas.notList");
}

/// Raden over redigeres, slettes, hentes tilbake, lagres og åpnes.
#[test]
fn the_solution_follows_the_row_above() {
    let mut host = Host::new(None);
    let s = &mut host.session;
    put(s, "u := Løs(x^2 = 4)");
    put(s, "Løs(u og x > 0; x)");
    let second = |s: &Session| answer(&s.cas_rows()[1]);
    assert_eq!(second(s), "x = 2");
    put_at(s, 1, "u := {x > 1, x < 5}");
    assert_eq!(second(s), "1 < x < 5");
    put_at(s, 1, "u := Løs(x^2 > 9)");
    assert_eq!(second(s), "x > 3");
    assert!(s.undo());
    assert!(s.undo());
    assert_eq!(second(s), "x = 2");
    assert!(s.redo());
    assert_eq!(second(s), "1 < x < 5");
    assert!(s.undo());
    let path = std::env::temp_dir().join(format!("setika-losninger-{}.set", std::process::id()));
    host.save_to(path.clone()).unwrap();
    let mut other = Host::new(None);
    other.open(path.clone()).unwrap();
    std::fs::remove_file(&path).unwrap();
    assert_eq!(second(&other.session), "x = 2");
}

#[test]
fn an_earlier_answer_in_the_calculator_is_alternatives() {
    let s = ten_digits();
    let run = |text: &str, answers: &[CalcReuse]| match s.calculate(text, answers) {
        CalcResult::Ok { answer } => answer,
        CalcResult::Error { error, .. } => panic!("{text}: {error:?}"),
    };
    let first = run("Løs(x^2 = 4; x)", &[]).reuse;
    assert_eq!(run("Løs(ans og x > 0; x)", &[first]).exact.text, "x = 2");
    let first = run("Løs(x^2 > 4; x)", &[]).reuse;
    assert_eq!(run("Løs(ans og x > 0; x)", &[first]).exact.text, "x > 2");
}
