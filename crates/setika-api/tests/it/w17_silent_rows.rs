//! W17: CAS-rader som ga et stille uregnet eller rart svar: `Skjæring` uten skjæringspunkter,
//! en funksjonskommando med et navn som ikke finnes, navnet og teksten på et histogram, og et
//! celleområde i en CAS-rad.

use crate::common::cas_row_value;
use serde_json::to_value;
use setika_api::{CasMode, CasResult, Host, Session};

fn code(host: &mut Host, line: usize, text: &str) -> String {
    let r = cas_row_value(host, line, text);
    r["error"]["code"].as_str().unwrap_or_else(|| panic!("{text} ga ingen feil: {r}")).to_owned()
}

/// E34 (4): en sirkel og en linje som ikke møtes, og to parallelle linjer, lager punkter uten
/// verdi. Raden står uten feil, så punktene kan få verdi når figuren dras, men sier hvorfor.
#[test]
fn figures_without_intersections_say_so_and_keep_their_points() {
    let mut host = Host::new(None);
    cas_row_value(&mut host, 1, "c := Sirkel((0,0), 1)");
    cas_row_value(&mut host, 2, "l := Linje((0,5),(1,5))");
    cas_row_value(&mut host, 3, "m := Linje((0,0),(1,0))");
    for (line, text, note) in [
        (4, "Skjæring(c, l)", Some("row.noCrossing")),
        (5, "S := Skjæring(c, l)", Some("row.noCrossing")),
        (6, "Skjæring(y = x, y = x + 1)", Some("row.noCrossing")),
        (7, "Skjæring(c, m)", None),
    ] {
        let r = cas_row_value(&mut host, line, text);
        assert!(r["error"].is_null(), "{text}: {r}");
        assert_eq!(r["note"]["code"].as_str(), note, "{text}: {r}");
        assert!(r["owns"].as_array().is_some_and(|o| !o.is_empty()), "{text}: {r}");
    }
}

#[test]
fn graphs_without_intersections_say_so() {
    let mut host = Host::new(None);
    cas_row_value(&mut host, 1, "f(x) := x^2");
    cas_row_value(&mut host, 2, "g(x) := x^2 + 1");
    assert_eq!(code(&mut host, 3, "Skjæring(f, g)"), "row.noCrossing");
    // Med navn foran.
    assert_eq!(code(&mut host, 4, "A := Skjæring(f, g)"), "row.noCrossing");
    // To parallelle linjer.
    cas_row_value(&mut host, 5, "p(x) := x");
    cas_row_value(&mut host, 6, "q(x) := x + 1");
    assert_eq!(code(&mut host, 7, "Skjæring(p, q)"), "row.noCrossing");
}

#[test]
fn graphs_with_an_intersection_still_answer() {
    let mut host = Host::new(None);
    cas_row_value(&mut host, 1, "f(x) := x^2");
    cas_row_value(&mut host, 2, "g(x) := x + 2");
    let r = cas_row_value(&mut host, 3, "Skjæring(f, g)");
    assert!(r["error"].is_null(), "{r}");
    assert_eq!(r["output"]["text"], "A = (-1, 1)", "{r}");
}

#[test]
fn a_function_command_on_an_unknown_name_is_an_unknown_name() {
    let mut host = Host::new(None);
    for (line, text) in [
        (1, "Asymptote(g)"),
        (2, "Nullpunkt(g)"),
        (3, "Ekstremalpunkt(g)"),
        (4, "B := Asymptote(g)"),
    ] {
        let r = cas_row_value(&mut host, line, text);
        assert_eq!(r["error"]["code"], "unknownName", "{text}: {r}");
        assert_eq!(r["error"]["params"]["name"], "g", "{text}: {r}");
    }
}

#[test]
fn a_function_command_on_known_names_and_expressions_is_unchanged() {
    let mut host = Host::new(None);
    for (line, text) in [
        (1, "g(x) := 1/x"),
        (2, "Asymptote(g)"),
        (3, "a := 3"),
        (4, "Deriver(a)"),
        (5, "Deriver(x^2)"),
        (6, "Nullpunkt(x^2 - 1)"),
        (7, "Deriver(x)"),
        // Uttrykkskommandoer og oppgitt variabel (Astra F2).
        (8, "Deriver(g)"),
        (9, "Integral(k; x)"),
        (10, "Deriver(u; u)"),
    ] {
        let r = cas_row_value(&mut host, line, text);
        assert!(r["error"].is_null(), "{text}: {r}");
    }
}

#[test]
fn a_histogram_is_named_and_written_as_one() {
    let mut host = Host::new(None);
    let r = cas_row_value(&mut host, 1, "Histogram({0, 10, 20}; {3, 5})");
    assert_eq!(r["defines"], "histogram1", "{r}");
    assert_eq!(r["output"]["text"], "histogram1 = Histogram({0, 10, 20}; {3, 5})", "{r}");
    let r = cas_row_value(&mut host, 2, "Boksplott({1, 2, 3, 4, 10})");
    assert_eq!(r["output"]["text"], "boksplott1 = Boksplott({1, 2, 3, 4, 10})", "{r}");
    // Et navn skrevet av eleven står som det er.
    let r = cas_row_value(&mut host, 3, "h := Histogram({0, 10, 20}; {3, 5})");
    assert_eq!(r["output"]["text"], "h = Histogram({0, 10, 20}; {3, 5})", "{r}");
}

#[test]
fn a_cell_range_says_cas_does_not_read_cells() {
    let CasResult::Error { error, .. } =
        Session::new().cas_eval(1, "RegEksp(A2:B5)", CasMode::Exact)
    else {
        panic!("raden skulle gi en feil")
    };
    let error = to_value(error).unwrap();
    assert_eq!(error["code"], "cellRange", "{error}");
    assert_eq!(error["params"]["range"], "A2:B5", "{error}");
}

/// Astra F1: en radreferanse er ikke et ukjent navn.
#[test]
fn a_row_reference_is_not_an_unknown_name() {
    let mut host = Host::new(None);
    cas_row_value(&mut host, 1, "x^2");
    for (line, text, answer) in
        [(2, "Deriver($1)", "2*x"), (3, "Integral($1)", "x^3/3"), (4, "Nullpunkt($1)", "x = 0")]
    {
        let r = cas_row_value(&mut host, line, text);
        assert!(r["error"].is_null(), "{text}: {r}");
        assert_eq!(r["output"]["text"], answer, "{text}: {r}");
    }
}

/// Astra F3: bare et avgjort «ingen» er `row.noCrossing`; et søk i utsnittet som ikke fant noe,
/// sier det.
#[test]
fn an_undecided_search_does_not_claim_the_graphs_miss_each_other() {
    let mut host = Host::new(None);
    cas_row_value(&mut host, 1, "f(x) := sin(x/100)");
    assert_eq!(code(&mut host, 2, "Skjæring(f, y = 0.5)"), "row.noPoints");
    // Kontrollen av W17: med løsningsnummer var søket like uavgjort.
    assert_eq!(code(&mut host, 3, "Skjæring(f, y = 0.5, 1)"), "row.noPoints");
}

/// Astra F4: løsning 2 av en skjæring som bare har ett punkt, er ikke «skjærer ikke».
#[test]
fn a_missing_solution_number_is_not_no_crossing() {
    let mut host = Host::new(None);
    cas_row_value(&mut host, 1, "f(x) := x^2");
    cas_row_value(&mut host, 2, "g(x) := 0");
    assert_eq!(code(&mut host, 3, "Skjæring(f, g, 2)"), "geo.noSuchSolution");
}
