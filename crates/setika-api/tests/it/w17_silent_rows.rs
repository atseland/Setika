//! W17: CAS-rader som ga et stille uregnet eller rart svar: `Skjæring` uten skjæringspunkter,
//! en funksjonskommando med et navn som ikke finnes, navnet og teksten på et histogram, og et
//! celleområde i en CAS-rad.

use crate::common::{cas_row_value, rpc};
use serde_json::{json, to_value};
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
        // Like linjer har felles punkter overalt (E160).
        (8, "Skjæring(y = x, 2y = 2x)", Some("row.coincide")),
        (9, "d := Sirkel((0,0), 1)", None),
        (10, "Skjæring(c, d)", Some("row.coincide")),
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
        // D360 Q3 (E144b): også uttrykkskommandoene, for et navn motoren ikke vet noe om.
        (5, "Deriver(g)"),
        (6, "Integral(g)"),
        (7, "Grense(g)"),
        (8, "Taylor(g)"),
        // Konstruksjonskommandoene tar objekter: raden sto som et ekko med = (E138 (f), E141).
        (9, "Linje(g, (1, 2))"),
        (10, "SkjæringYAkse(g)"),
        (11, "Stigning(g)"),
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
        (11, "Deriver(t)"),
        (12, "Grense(u; u, 0)"),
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

/// E161: en skjæring som mister punktene sine når en graf endres, sier hvorfor. En vist rad
/// beholder punktene uten verdi og får en merknad; en skjult rad har ingen punkter og får feilen,
/// som en ny rad. Når grafen endres tilbake, kommer punktene igjen, og den skjulte raden er
/// fortsatt skjult.
#[test]
fn an_intersection_that_loses_its_points_says_why() {
    let note =
        |s: &Session, row: usize| s.cas_rows()[row - 1].note.as_ref().map(|n| n.code.clone());
    let error =
        |s: &Session, row: usize| s.cas_rows()[row - 1].error.as_ref().map(|n| n.code.clone());
    let mut s = Session::new();
    for (row, text) in
        [(1, "f(x) := 0"), (2, "g(x) := x^2 - 4"), (3, "Skjæring(f, g)"), (4, "Skjæring(f, g)")]
    {
        let _ = s.cas_eval(row, text, CasMode::Exact);
    }
    let _ = s.cas_show(4, false);
    let _ = s.cas_eval(2, "g(x) := x^2 + 4", CasMode::Exact);
    assert_eq!(error(&s, 3), None);
    assert_eq!(note(&s, 3).as_deref(), Some("row.noCrossing"));
    assert_eq!(error(&s, 4).as_deref(), Some("row.noCrossing"));
    let _ = s.cas_eval(2, "g(x) := x^2 - 4", CasMode::Exact);
    let rows = s.cas_rows();
    let lines: Vec<_> = rows[2].result.iter().map(|l| l.value.text.as_str()).collect();
    assert_eq!(lines, ["A = (-2, 0)", "B = (2, 0)"]);
    assert_eq!(rows[2].note, None);
    assert!(rows[3].error.is_none() && rows[3].output.is_some(), "{:?}", rows[3]);
    assert!(rows[2].shown && !rows[3].shown, "raden eleven skjulte, ble vist igjen");

    let mut s = Session::new();
    for (row, text) in [(1, "f(x) := sin(x)"), (2, "g(x) := 0.1x"), (3, "Skjæring(f, g)")] {
        let _ = s.cas_eval(row, text, CasMode::Exact);
    }
    let _ = s.cas_eval(2, "g(x) := 0.1x + 100", CasMode::Exact);
    assert_eq!(error(&s, 3), None);
    assert_eq!(note(&s, 3).as_deref(), Some("row.noPoints"));
}

/// Like sirkler og like linjer avgjøres med en toleranse som ikke vokser med avstanden fra
/// origo: to sirkler med samme sentrum langt ute og ulik radius, og to parallelle linjer en halv
/// enhet fra hverandre langt ute, faller ikke sammen.
#[test]
fn objects_far_from_the_origin_coincide_only_when_equal() {
    let mut host = Host::new(None);
    cas_row_value(&mut host, 1, "c := Sirkel((1000000000, 0), 1)");
    cas_row_value(&mut host, 2, "d := Sirkel((1000000000, 0), 2)");
    cas_row_value(&mut host, 3, "k := Sirkel((1000000000, 0), 1)");
    cas_row_value(&mut host, 4, "l := Linje((1000000000, 0), (1000000001, 0))");
    cas_row_value(&mut host, 5, "m := Linje((1000000000, 0.5), (1000000001, 0.5))");
    cas_row_value(&mut host, 6, "n := Linje((1000000002, 0), (1000000003, 0))");
    cas_row_value(&mut host, 7, "s := Linje((1000000000, 0), (1000000003, 1))");
    cas_row_value(&mut host, 8, "t := Linje((1000000000, 0.5), (1000000003, 1.5))");
    cas_row_value(&mut host, 9, "u := Linje((1000000006, 2), (1000000009, 3))");
    for (line, text, note) in [
        (10, "Skjæring(c, d)", "row.noCrossing"),
        (11, "Skjæring(c, k)", "row.coincide"),
        (12, "Skjæring(l, m)", "row.noCrossing"),
        (13, "Skjæring(l, n)", "row.coincide"),
        (14, "Skjæring(s, t)", "row.noCrossing"),
        (15, "Skjæring(s, u)", "row.coincide"),
    ] {
        let r = cas_row_value(&mut host, line, text);
        assert_eq!(r["note"]["code"].as_str(), Some(note), "{text}: {r}");
    }
}

/// E160: parallelle plan, en linje parallell med et plan og en kule og et plan som ikke møtes,
/// skjærer ikke hverandre. Plan og linjer som faller sammen, har felles punkter overalt og får en
/// egen merknad.
#[test]
fn parallel_planes_say_they_do_not_cross() {
    use crate::common::session_on;
    use setika_api::SurfaceKind;
    let mut s = session_on(SurfaceKind::Space);
    let rows = [
        "p: z = 0",
        "q: z = 1",
        "r: 2z = 0",
        "l := Linje((0, 0, 1), (1, 0, 1))",
        "m := Linje((0, 0, 0), (1, 0, 0))",
        "n := Linje((2, 0, 0), (3, 0, 0))",
        "k := Kule((0, 0, 0), 1)",
        "t: z = 5",
    ];
    for (i, text) in rows.iter().enumerate() {
        let _ = s.cas_eval(i + 1, text, CasMode::Exact);
    }
    for (text, expected) in [
        ("Skjæring(p, q)", Some("row.noCrossing")),
        ("Skjæring(l, p)", Some("row.noCrossing")),
        ("Skjæring(p, r)", Some("row.coincide")),
        ("Skjæring(m, p)", Some("row.coincide")),
        ("Skjæring(m, n)", Some("row.coincide")),
        ("Skjæring(k, t)", Some("row.noCrossing")),
        ("Skjæring(k, p)", None),
    ] {
        let row = s.cas_rows().len() + 1;
        let _ = s.cas_eval(row, text, CasMode::Exact);
        let r = &s.cas_rows()[row - 1];
        assert!(r.error.is_none(), "{text}: {:?}", r.error);
        assert_eq!(r.note.as_ref().map(|n| n.code.as_str()), expected, "{text}");
    }
}

/// E163: `Skjæring(f, g)` under `Skjæring(f, g, 1)` lager bare punktene som ikke fantes, men viser
/// alle, også det som fantes fra før. Raden med nummer viser bare sitt eget.
#[test]
fn all_intersections_are_shown_also_those_that_existed() {
    let lines = |s: &Session, row: usize| -> Vec<String> {
        s.cas_rows()[row - 1].result.iter().map(|l| l.value.text.clone()).collect()
    };
    let mut s = Session::new();
    for (row, text) in
        [(1, "f(x) := x^2 - 4"), (2, "g(x) := 0"), (3, "Skjæring(f, g, 1)"), (4, "Skjæring(f, g)")]
    {
        let _ = s.cas_eval(row, text, CasMode::Exact);
    }
    assert_eq!(lines(&s, 3), ["A = (-2, 0)"]);
    assert_eq!(lines(&s, 4), ["A = (-2, 0)", "B = (2, 0)"]);
    // Raden definerer punktet den eier (B), selv om A står først (F2 i rettingsrunden).
    let defines = |s: &Session| -> Vec<Option<String>> {
        s.cas_rows().iter().map(|r| r.defines.clone()).collect()
    };
    assert_eq!(defines(&s)[2..], [Some("A".to_owned()), Some("B".to_owned())]);
    let mut s = Session::new();
    for (row, text) in
        [(1, "h(x) := x^3 - x"), (2, "l: y = 0"), (3, "Skjæring(h, l, 2)"), (4, "Skjæring(h, l)")]
    {
        let _ = s.cas_eval(row, text, CasMode::Exact);
    }
    assert_eq!(lines(&s, 3), ["A = (0, 0)"]);
    assert_eq!(lines(&s, 4), ["B = (-1, 0)", "A = (0, 0)", "C = (1, 0)"]);
    assert_eq!(defines(&s)[3], Some("B".to_owned()));
}

/// E164: en rad som viser punkter en annen rad eier, har ikke øye. Raden som eier dem, tegner dem,
/// og øyet her kunne ikke lage noen («fant ingen punkter»).
#[test]
fn a_row_showing_points_another_row_owns_has_no_eye() {
    let mut s = Session::new();
    let rows = [
        "f(x) := x^2 - 4",
        "g(x) := 0",
        "GrafSkjæring(f, g)",
        "Skjæring(f, g)",
        "Nullpunkt(f)",
        "Nullpunkt(f)",
    ];
    for (i, text) in rows.iter().enumerate() {
        let _ = s.cas_eval(i + 1, text, CasMode::Exact);
    }
    let eyes: Vec<bool> = s.cas_rows().iter().map(|r| !r.no_graph).collect();
    assert_eq!(eyes, [true, true, true, false, true, false]);
    // Skjules raden som eier punktene, har ingen rad dem, og øyet kan tegne dem.
    let _ = s.cas_show(5, false);
    assert!(!s.cas_rows()[5].no_graph);
    assert!(matches!(s.cas_show(6, true), CasResult::Ok { .. }));
}

/// E138 (c): figuren godtar kallet, men objektet har ingen verdi: raden sier «Ikke definert.»
/// i stedet for å stå som et stille ekko.
#[test]
fn a_figure_without_a_value_says_it_is_undefined() {
    let mut s = Session::new();
    let rows = [
        "A = (0, 0)",
        "B = (4, 0)",
        "C = (0, 3)",
        "poly := Mangekant(A, B, C)",
        "Hjørne(poly, 5)",
        "Kjeglesnitt((0, 0), (1, 0), (2, 0), (3, 0), (0, 1))",
        "Hjørne(poly, 2)",
    ];
    for (i, text) in rows.iter().enumerate() {
        let _ = s.cas_eval(i + 1, text, CasMode::Exact);
    }
    let notes: Vec<Option<String>> =
        s.cas_rows().iter().map(|r| r.note.as_ref().map(|n| n.code.clone())).collect();
    assert_eq!(notes[4].as_deref(), Some("cas.undefined"));
    assert_eq!(notes[5].as_deref(), Some("cas.undefined"));
    assert_eq!(notes[6], None);
    assert!(s.cas_rows().iter().all(|r| r.error.is_none()));
}

/// E151: to kuler har ingen skjæringskommando i rommet. Raden sto uten svar og uten melding.
#[test]
fn two_spheres_say_the_command_does_not_fit() {
    use crate::common::session_on;
    use setika_api::SurfaceKind;
    let mut s = session_on(SurfaceKind::Space);
    let _ = s.cas_eval(1, "k := Kule((0, 0, 0), 1)", CasMode::Exact);
    let _ = s.cas_eval(2, "j := Kule((1, 0, 0), 1)", CasMode::Exact);
    let _ = s.cas_eval(3, "Skjæring(k, j)", CasMode::Exact);
    let r = &s.cas_rows()[2];
    let error = r.error.as_ref().map(|e| e.code.as_str());
    assert_eq!(error, Some("geo.invalidDefinition"), "{:?}", r.error);
}

/// E141: en innebygd funksjon uten argument er ikke en graf. Radiusen i `Sirkel(M, r)` kan bli en
/// glider og får ikke «Ukjent navn».
#[test]
fn a_construction_on_a_bare_function_name_is_missing_an_argument() {
    let mut host = Host::new(None);
    let r = rpc(
        &mut host,
        "cas_eval",
        json!({ "row": 1, "text": "SkjæringYAkse(ln)", "mode": "exact" }),
    );
    assert_eq!(r["code"], "parse.missingArgument", "{r}");
    let r = cas_row_value(&mut host, 2, "Sirkel((0, 0), r)");
    assert_ne!(r["error"]["code"], "unknownName", "{r}");
}

/// E139: skjæringen med y-aksen er eksakt og står med «gir», ikke ≈.
#[test]
fn the_y_intercept_is_exact() {
    let mut host = Host::new(None);
    cas_row_value(&mut host, 1, "f(x) := x^2 - 4");
    let r = cas_row_value(&mut host, 2, "SkjæringYAkse(f)");
    assert_eq!(r["result"][0]["value"]["text"], "A = (0, -4)", "{r}");
    assert_eq!(r["result"][0]["sign"], "gives", "{r}");
    cas_row_value(&mut host, 3, "g(x) := x + sqrt(2)");
    let r = cas_row_value(&mut host, 4, "SkjæringYAkse(g)");
    assert_eq!(r["result"][0]["value"]["text"], "B = (0, sqrt(2))", "{r}");
    assert_eq!(r["result"][0]["sign"], "gives", "{r}");
}

/// E165: `P := Skjæring(f, g)` med to punkter gir det første navnet `P` og det andre et eget navn,
/// som `P := Skjæring(c, l)` for en sirkel og en linje. Motoren lot kallet stå, så raden viste
/// ekkoet «P = Skjæring(x^2 - 4, 0)», og `P` under var kallet.
#[test]
fn a_named_intersection_of_graphs_names_the_first_point() {
    let lines = |s: &Session, row: usize| -> Vec<String> {
        s.cas_rows()[row - 1].result.iter().map(|l| l.value.text.clone()).collect()
    };
    let mut s = Session::new();
    for (row, text) in [
        (1, "f(x) := x^2 - 2"),
        (2, "g(x) := 0"),
        (3, "P := Skjæring(f, g)"),
        (4, "P"),
        (5, "c := Sirkel((0, 0), 2)"),
        (6, "l := Linje((0, 0), (1, 0))"),
        (7, "Q := Skjæring(c, l)"),
        (8, "Q"),
    ] {
        let _ = s.cas_eval(row, text, CasMode::Exact);
    }
    assert_eq!(lines(&s, 3), ["P = (-sqrt(2), 0)", "A = (sqrt(2), 0)"]);
    assert_eq!(lines(&s, 4), ["(-sqrt(2), 0)"]);
    assert_eq!(lines(&s, 8), ["(-2, 0)"]);
}

/// D360 Q3 (E144b): knappene for derivasjon og integrasjon på raden `a` er `Deriver(a)` og
/// `Integral(a)`, og gir «Ukjent navn». `x` er variabelen.
#[test]
fn the_derivative_button_on_an_unknown_name_is_an_unknown_name() {
    let mut s = Session::new();
    for (row, text, mode, code) in [
        (1, "a", CasMode::Derivative, Some("unknownName")),
        (2, "a", CasMode::Integral, Some("unknownName")),
        (3, "x", CasMode::Derivative, None),
    ] {
        let error = match s.cas_eval(row, text, mode) {
            CasResult::Ok { row } => row.error.map(|e| e.code),
            CasResult::Error { error, .. } => Some(error.code),
        };
        assert_eq!(error.as_deref(), code, "{text} {mode:?}");
    }
}

/// E151: rader som sto uten svar og uten melding.
#[test]
fn rows_without_answer_or_message_get_one() {
    let mut host = Host::new(None);
    for (line, text, error) in [
        (1, "ErParallell((1, 2), (2, 4))", "geo.arguments"),
        (2, "Tekst(\"hei\", 3)", "geo.invalidDefinition"),
        (3, "Min(x^2, -1 <= x <= 2)", "list.summaryInterval"),
    ] {
        assert_eq!(code(&mut host, line, text), error, "{text}");
    }
    // Feil antall valg stoppes før raden blir til (D-4).
    for text in ["Sum({1, 2, 3}; {1, 1, 2})", "Sum(1; 2)", "f(x) := 2 + Sum(x^k; k, 1)"] {
        let r = rpc(&mut host, "cas_eval", json!({ "row": 4, "text": text, "mode": "exact" }));
        assert_eq!(r["code"], "list.seriesOptions", "{text}: {r}");
    }
    let r = cas_row_value(&mut host, 4, "Sum(k^2; k, 1, 10)");
    assert_eq!(r["output"]["text"], "385", "{r}");
    cas_row_value(&mut host, 5, "w := Vektor((0, 1))");
    for (line, text, truth) in [
        (6, "ErParallell(Vektor((1, 0)), Vektor((2, 0)))", true),
        (7, "ErVinkelrett([1, 0], [0, 3])", true),
        (8, "ErParallell(w, Vektor((1, 0)))", false),
        (9, "ErParallell(w, [0, 2])", true),
    ] {
        let r = cas_row_value(&mut host, line, text);
        assert_eq!(r["boolean"].as_bool(), Some(truth), "{text}: {r}");
    }
    // Et ledd som ikke forenkles til 0, er ikke bevist ulik 0 (`√(5 + 2√6)` er `√2 + √3`).
    for (line, text) in [
        (10, "ErParallell([sqrt(2) + sqrt(3), 1], [sqrt(5 + 2*sqrt(6)), 1])"),
        (11, "ErVinkelrett([sqrt(2) + sqrt(3), 1], [1, -sqrt(5 + 2*sqrt(6))])"),
    ] {
        assert_eq!(code(&mut host, line, text), "geo.predicateUndecided", "{text}");
    }
    let r = cas_row_value(&mut host, 12, "ErParallell([1, 2], [2, 5])");
    assert_eq!(r["boolean"].as_bool(), Some(false), "{r}");
    // Logaritmer som til sammen er 0, regnes ut (#262).
    for text in [
        "ErParallell([ln(2) + ln(3), 1], [ln(6), 1])",
        "ErVinkelrett([ln(2) + ln(3), 1], [1, -ln(6)])",
    ] {
        let r = cas_row_value(&mut host, 12, text);
        assert_eq!(r["boolean"].as_bool(), Some(true), "{text}: {r}");
    }
    // Avrundingen vokser med tallene: en grense i absolutt verdi gir her «usann».
    let text =
        "ErParallell([sqrt(2) + sqrt(3), sqrt(5 + 2*sqrt(6))], [100000000000, 100000000000])";
    assert_eq!(code(&mut host, 13, text), "geo.predicateUndecided", "{text}");
}

/// #73 fra CAS: to boksplott-rader står over hverandre. Rettes tallene i den første raden, står
/// den fortsatt nederst; slettes den, flytter den andre ned.
#[test]
fn box_plot_rows_keep_their_place_when_one_is_edited() {
    let mut s = Session::new();
    let mid = |s: &Session, name: &str| {
        let o = s.construction().objects().find(|o| o.name == name).expect(name);
        let setika_geo::GeoValue::Locus(lines) = &o.value else { panic!("{:?}", o.value) };
        lines[2][0].y.midpoint(lines[2][1].y)
    };
    s.cas_eval(1, "Boksplott({10, 12, 15, 18, 22})", CasMode::Exact);
    s.cas_eval(2, "Boksplott({8, 9, 11, 14, 25})", CasMode::Exact);
    assert_eq!((mid(&s, "boksplott1"), mid(&s, "boksplott2")), (1., 3.));
    s.cas_eval(1, "Boksplott({10, 12, 16, 18, 22})", CasMode::Exact);
    assert_eq!((mid(&s, "boksplott1"), mid(&s, "boksplott2")), (1., 3.));
    assert!(s.cas_delete(1));
    assert_eq!(mid(&s, "boksplott2"), 1.);
}
