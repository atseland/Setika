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

/// E147: punktene søket fant i en definisjonsmengde, er byttet ut med eksakte, og da er lista
/// ikke lenger fra søket. Finnes ikke eksakte punkter, eller ingen punkter, står merknaden.
#[test]
fn exact_points_in_a_domain_have_no_search_note() {
    let mut s = Session::new();
    note(&mut s, "f(x) := x^3 - 6x^2 + 9x, 0 <= x <= 5");
    assert_eq!(note(&mut s, "Ekstremalpunkt(f)"), None);
    assert_eq!(note(&mut s, "Vendepunkt(f)"), None);
    note(&mut s, "k(x) := sin(x) + x/3, 0 <= x <= 10");
    assert_eq!(note(&mut s, "Ekstremalpunkt(k)"), None);
    note(&mut s, "p(x) := 2sin(pi/6*x) + 1, 0 <= x <= 24");
    assert_eq!(note(&mut s, "Nullpunkt(p)"), None);
    note(&mut s, "q(x) := sin(x) - x/10, 0 <= x <= 10");
    assert_eq!(note(&mut s, "Nullpunkt(q)"), Some("cas.searchedPoints".to_string()));
    note(&mut s, "g(x) := sin(x) + x^2/50, -10 <= x <= 10");
    assert_eq!(note(&mut s, "Ekstremalpunkt(g)"), Some("cas.searchedPoints".to_string()));
    // Også «ingen punkter» kan være vist: `cos(x) + 2` er aldri 0.
    note(&mut s, "m(x) := sin(x) + 2x, 0 <= x <= 10");
    assert_eq!(note(&mut s, "Ekstremalpunkt(m)"), None);
}

/// D18: et søk uten treff er en feil, ikke `{}`. Uten et vist svar står det ikke at punktet mangler.
#[test]
fn an_empty_search_for_points_is_an_error() {
    let shown = |s: &mut Session, line: &str| {
        let row = crate::common::put(s, line);
        match crate::common::code(&row) {
            Some(code) => format!("ERR {code}"),
            None => crate::common::answer(&row),
        }
    };
    let mut s = Session::new();
    crate::common::put(&mut s, "f(x) := x^3 + x + cos(x)/2, -1 <= x <= 1");
    for (line, answer) in [
        ("Ekstremalpunkt(f)", "ERR cas.noPointsFound"),
        ("Ekstremalpunkt(x^3 + x + cos(x)/2)", "ERR cas.noPointsFound"),
        ("Toppunkt(e^x + x^2)", "ERR cas.noPointsFound"),
        // Vist: `1/cos(x)^2`, `e^x + 2` og `3x^2 + e^x` er aldri 0.
        ("Ekstremalpunkt(x^3 + e^x)", "{}"),
        ("Ekstremalpunkt(tan(x))", "{}"),
        ("Vendepunkt(e^x + x^2)", "{}"),
        // Knekken er et punkt også når likningen ikke lar seg løse.
        ("Bunnpunkt(0.3e^(x^4 - 2x^2) + 3abs(0.5x))", "{(0, 0.3)}"),
    ] {
        assert_eq!(shown(&mut s, line), answer, "{line}");
    }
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
    // Periodiske skjæringer er en eksakt familie med uendelig mange punkter; raden viser dem i
    // utsnittet og sier det (E158).
    let periodic = Some("cas.periodicPoints".to_string());
    note(&mut s, "p(x) := sin(x)");
    assert_eq!(note(&mut s, "Skjæring(p, y = 0)"), periodic);
    note(&mut s, "q(x) := 0");
    assert_eq!(note(&mut s, "Skjæring(p, q)"), periodic);
    // `Nullpunkt` skriver familien selv i svaret.
    assert_eq!(note(&mut s, "Nullpunkt(p)"), None);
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

/// E158: desimaltall i en av grafene endrer ikke at søket bare så utsnittet, heller ikke når
/// svaret står med desimaler.
#[test]
fn decimals_keep_the_search_note() {
    let points = Some("cas.searchedPoints".to_string());
    let mut s = Session::new();
    note(&mut s, "f(x) := sin(x)");
    note(&mut s, "g(x) := 0.1x");
    assert_eq!(note(&mut s, "Skjæring(f, g)"), points);
    let mut s = Session::new();
    let mut settings = s.settings();
    settings.answer_form = setika_doc::AnswerForm::Decimal;
    s.set_settings(settings);
    note(&mut s, "f(x) := sin(x)");
    note(&mut s, "g(x) := x/10");
    assert_eq!(note(&mut s, "Skjæring(f, g)"), points);
}

/// `Skjæring(f, g)` etter `GrafSkjæring(f, g)` gir punktene (med merknaden), ikke «skjærer
/// ikke», også når bare grafikken kan svare (`0.1x`).
#[test]
fn intersections_after_the_graph_search_are_not_lost() {
    for g in ["0.1x", "x/10"] {
        let mut s = Session::new();
        note(&mut s, "f(x) := sin(x)");
        note(&mut s, &format!("g(x) := {g}"));
        note(&mut s, "GrafSkjæring(f, g)");
        let CasResult::Ok { row } = s.cas_eval(4, "Skjæring(f, g)", CasMode::Exact) else {
            panic!("{g}")
        };
        assert!(row.error.is_none(), "{g}: {:?}", row.error);
        assert_eq!(row.result.len(), 7, "{g}: {:?}", row.result);
        assert_eq!(row.note.map(|n| n.code).as_deref(), Some("cas.searchedPoints"), "{g}");
    }
}

/// R1: ett punkt med nummer, eller i et valgt intervall, er ikke uendelig mange.
#[test]
fn one_point_of_a_family_has_no_family_note() {
    for (call, expected) in [
        ("Skjæring(f, g)", Some("cas.periodicPoints")),
        ("GrafSkjæring(f, g)", Some("cas.periodicPoints")),
        ("Skjæring(f, g, 1)", None),
        ("GrafSkjæring(f, g, 1)", None),
        ("GrafSkjæring(f, g, 1, -1, 1)", None),
        ("Skjæring(f, y = 0, 1)", None),
    ] {
        let mut s = Session::new();
        note(&mut s, "f(x) := sin(x)");
        note(&mut s, "g(x) := 0");
        assert_eq!(note(&mut s, call).as_deref(), expected, "{call}");
    }
}

/// #272: to rader med samme skjæring har hvert sitt sett punkter. Begge følger grafene, og å
/// skjule, slette eller skrive om den ene rører ikke den andre.
#[test]
fn two_rows_with_the_same_points_do_not_touch_each_other() {
    let lines = |s: &Session, row: usize| -> Vec<String> {
        let row = &s.cas_rows()[row - 1];
        assert!(row.error.is_none(), "{:?}", row.error);
        row.result.iter().map(|l| l.value.text.clone()).collect()
    };
    for call in ["Skjæring(f, g)", "Nullpunkt(f)", "Ekstremalpunkt(f)"] {
        let mut s = Session::new();
        note(&mut s, "f(x) := x^3 - 3x + 1");
        note(&mut s, "g(x) := x/10");
        note(&mut s, call);
        note(&mut s, call);
        note(&mut s, &format!("S := {call}"));
        let count = s.cas_rows()[2].owns.len();
        for row in 3..=5 {
            assert_eq!(lines(&s, row).len(), lines(&s, 3).len(), "{call}: {:?}", lines(&s, row));
            assert_eq!(s.cas_rows()[row - 1].owns.len(), count, "{call}");
        }
        let _ = s.cas_eval(1, "f(x) := x^3 - 4x + 1", CasMode::Exact);
        let (fourth, named) = (lines(&s, 4), lines(&s, 5));
        assert!(matches!(s.cas_show(3, false), CasResult::Ok { .. }));
        assert_eq!((lines(&s, 4), lines(&s, 5)), (fourth.clone(), named.clone()), "{call}");
        assert!(s.cas_rows()[3].shown && s.cas_rows()[4].shown);
        let points = |s: &Session| {
            s.construction()
                .objects()
                .filter(|o| o.style.visible && o.kind == setika_geo::ObjectKind::Point)
                .count()
        };
        assert_eq!(points(&s), 2 * count, "{call}");
        assert!(matches!(s.cas_show(3, true), CasResult::Ok { .. }));
        assert_eq!(points(&s), 3 * count, "{call}");
        let _ = s.cas_eval(3, "3", CasMode::Exact);
        assert_eq!(lines(&s, 5).len(), named.len(), "{call}");
        assert_eq!(points(&s), 2 * count, "{call}");
        assert!(s.cas_delete(5));
        assert_eq!(lines(&s, 4).len(), fourth.len(), "{call}");
        assert_eq!(points(&s), count, "{call}");
        assert!(s.undo() && s.undo());
        assert_eq!(points(&s), 3 * count, "{call}");
    }
}

/// R2: punktene følger utsnittet, også i den andre av to like rader.
#[test]
fn intersections_after_the_graph_search_follow_the_view() {
    use setika_api::ViewUpdate;
    use setika_doc::ViewportBounds;
    let mut s = Session::new();
    note(&mut s, "f(x) := sin(x)");
    note(&mut s, "g(x) := 0");
    note(&mut s, "GrafSkjæring(f, g)");
    note(&mut s, "Skjæring(f, g)");
    // Verdiene uten navnet foran.
    let values = |s: &Session, row: usize| -> Vec<String> {
        let result = &s.cas_rows()[row].result;
        result.iter().map(|l| l.value.text[1..].to_owned()).collect()
    };
    let generation = s.view_state().generation;
    let bounds = ViewportBounds { xmin: 20.0, xmax: 28.0, ymin: -3.0, ymax: 3.0 };
    let update = ViewUpdate { generation, graphics: Some(bounds), ..Default::default() };
    assert!(s.set_view_state(update).accepted);
    assert!(values(&s, 2)[0].starts_with(" ≈ (21.99"), "{:?}", values(&s, 2));
    assert_eq!(values(&s, 3), values(&s, 2));
}

/// K1: en liste som er kuttet ved grensen for punkter, viser ikke alle i utsnittet.
#[test]
fn a_cut_list_of_a_family_says_there_may_be_more() {
    use setika_api::ViewUpdate;
    use setika_doc::ViewportBounds;
    let mut s = Session::new();
    let generation = s.view_state().generation;
    let bounds = ViewportBounds { xmin: -100.0, xmax: 100.0, ymin: -3.0, ymax: 3.0 };
    let update = ViewUpdate { generation, graphics: Some(bounds), ..Default::default() };
    assert!(s.set_view_state(update).accepted);
    note(&mut s, "f(x) := sin(x)");
    note(&mut s, "g(x) := 0");
    for call in ["GrafSkjæring(f, g)", "Skjæring(f, g)"] {
        let n = s.cas_rows().len() + 1;
        let CasResult::Ok { row } = s.cas_eval(n, call, CasMode::Exact) else { panic!("{call}") };
        assert_eq!(row.result.len(), setika_geo::MAX_SUGGESTED, "{call}");
        assert_eq!(row.note.map(|n| n.code).as_deref(), Some("cas.searchedPoints"), "{call}");
    }
}

/// K2: to rader med de samme punktene står i samme svarform.
#[test]
fn the_same_points_follow_the_answer_form() {
    let mut s = Session::new();
    let mut settings = s.settings();
    settings.answer_form = setika_doc::AnswerForm::Decimal;
    s.set_settings(settings);
    note(&mut s, "f(x) := x^2");
    note(&mut s, "g(x) := 2");
    note(&mut s, "GrafSkjæring(f, g)");
    note(&mut s, "Skjæring(f, g)");
    let rows = s.cas_rows();
    let lines = |i: usize| -> Vec<String> {
        rows[i].result.iter().map(|l| l.value.text[1..].to_owned()).collect()
    };
    assert_eq!(lines(3), lines(2));
    assert!(lines(3)[0].contains("1.414"), "{:?}", lines(3));
}

/// #207: kan ikke figuren skille to løsninger, står ett punkt med ≈ og merknaden. Med en berøring,
/// eller når raden ber om ett punkt med nummer, står den ikke.
#[test]
fn solutions_the_figure_cannot_separate_are_noted() {
    let mut s = Session::new();
    let mut settings = s.settings();
    settings.angle_unit = setika_doc::AngleUnit::Radians;
    s.set_settings(settings);
    let points = Some("cas.searchedPoints".to_string());
    note(&mut s, "f(x) := (x-1)*(x-1-1/10^17)");
    for call in ["Nullpunkt(f)", "Skjæring(f, y = 0)"] {
        assert_eq!(note(&mut s, call), points, "{call}");
        let rows = s.cas_rows();
        let last = &rows.last().unwrap().result.last().unwrap().value.text;
        assert!(last.contains('≈'), "{call}: {last}");
    }
    assert_eq!(note(&mut s, "Skjæring(f, y = 0, 1)"), None);
    // En linje mot en sirkel avgjøres fra likningene: begge punktene er funnet (#219).
    assert_eq!(note(&mut s, "Skjæring(x^2 + y^2 = 1, y = 1 - 1/10^18)"), None);
    assert_eq!(s.cas_rows().last().unwrap().owns.len(), 2);
    assert_eq!(note(&mut s, "Skjæring(x^2 + y^2 = 1, y = 1)"), None);
    note(&mut s, "g(x) := (x-1)^2");
    assert_eq!(note(&mut s, "Nullpunkt(g)"), None);
    note(&mut s, "h(x) := sin(x) - 1 + 1/10^18, 0 <= x <= 7");
    let found = note(&mut s, "Nullpunkt(h)");
    assert_eq!((found, s.cas_rows().last().unwrap().owns.len()), (points, 1));
    assert_eq!(note(&mut s, "Skjæring(g, y = 0)"), None);
}

/// #207: et desimaltall med mange siffer følger med til raden under, så begge nullpunktene står.
#[test]
fn a_long_decimal_keeps_its_digits_in_the_rows_below() {
    let mut s = Session::new();
    let mut settings = s.settings();
    settings.angle_unit = setika_doc::AngleUnit::Radians;
    s.set_settings(settings);
    note(&mut s, "f(x) := sin(x) - 0.9999999999999999, 0 <= x <= 7");
    note(&mut s, "Nullpunkt(f)");
    assert_eq!(s.cas_rows()[1].owns.len(), 2);
    note(&mut s, "g(x) := x - 0.9999999999999999");
    note(&mut s, "1/g(1)");
    assert_eq!(s.cas_rows()[3].result[0].value.text, "1*10^16");
}
