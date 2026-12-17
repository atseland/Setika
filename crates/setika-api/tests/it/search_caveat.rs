//! E20a og E20b: en CAS-rad med røtter eller punkter fra det numeriske søket, eller en
//! faktorisering som ga opp, sier det i merknaden under svaret. Merknaden vises, leses opp og
//! eksporteres med raden (`CasRowDto::note`).

use setika_api::{CasMode, CasResult, Session};

fn note(s: &mut Session, line: &str) -> Option<String> {
    let n = s.cas_rows().len() + 1;
    let CasResult::Ok { row } = s.cas_eval(n, line, CasMode::Exact) else { panic!("{line}") };
    assert!(row.error.is_none(), "{line}: {:?}", row.error);
    row.note.map(|n| n.code)
}

#[test]
fn rows_found_by_the_search_say_there_may_be_more() {
    let mut s = Session::new();
    let solutions = Some("cas.searchedSolutions".to_string());
    let points = Some("cas.searchedPoints".to_string());
    assert_eq!(note(&mut s, "Løs(sin(x) = x/10)"), solutions);
    // Samme spørsmål igjen kommer fra motorens hukommelse og har samme merknad.
    assert_eq!(note(&mut s, "Løs(sin(x) = x/10)"), solutions);
    assert_eq!(note(&mut s, "Nullpunkt(sin(x) - x/10)"), points);
    assert_eq!(note(&mut s, "f(x) := sin(x) + x^2/50"), None);
    assert_eq!(note(&mut s, "Toppunkt(f)"), points);
    assert_eq!(note(&mut s, "A := Nullpunkt(sin(x) - x/10)"), points);
}

/// U1: `Skjæring` lager punktene i grafikken. Løser ikke motoren systemet uten søket, er lista
/// ikke vist komplett, og raden sier det som `Nullpunkt`.
#[test]
fn intersections_found_by_the_search_say_there_may_be_more() {
    let mut s = Session::new();
    let points = Some("cas.searchedPoints".to_string());
    note(&mut s, "f(x) := sin(x)");
    note(&mut s, "g(x) := x/10");
    assert_eq!(note(&mut s, "Skjæring(f, g)"), points);
    assert_eq!(note(&mut s, "S := Skjæring(f, g)"), points);
    assert_eq!(note(&mut s, "Skjæring(y = e^x, y = 3x)"), points);
    // Eksakte og bevist komplette lister har ingen merknad.
    note(&mut s, "h(x) := x^3 - 2x");
    assert_eq!(note(&mut s, "Skjæring(h, y = 1)"), None);
    // Periodiske skjæringer er en eksakt familie; punktene i utsnittet er alle.
    note(&mut s, "p(x) := sin(x)");
    assert_eq!(note(&mut s, "Skjæring(p, y = 0)"), None);
    note(&mut s, "c := Sirkel((0, 0), 2)");
    assert_eq!(note(&mut s, "Skjæring(c, Linje((0, 0), (1, 1)))"), None);
}

#[test]
fn complete_lists_have_no_search_note() {
    let mut s = Session::new();
    // Et polynom har tellbare røtter: svaret er tilnærmet, men ikke ufullstendig.
    assert_eq!(note(&mut s, "Løs(x^5 - x + 1 = 0)"), Some("solve.approximate".to_string()));
    assert_eq!(note(&mut s, "Nullpunkt(x^5 - x + 1)"), None);
    assert_eq!(note(&mut s, "Ekstremalpunkt(x^3 - 3x)"), None);
    assert_eq!(note(&mut s, "Løs(x^2 = 2)"), None);
}

#[test]
fn a_factorisation_that_gave_up_says_so() {
    let mut s = Session::new();
    assert_eq!(note(&mut s, "Faktoriser(x^3 y^3 + 1)"), Some("cas.factorUnproven".to_string()));
    assert_eq!(note(&mut s, "Faktoriser(x^4 + 1)"), None);
    assert_eq!(note(&mut s, "Faktoriser(x^2 - 5x + 6)"), None);
}
