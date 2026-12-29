use crate::test_support::eval;
use serde_json::json;

use super::{BoundKey, Computed, Mode, Panel, Settings, Tab};
use crate::hypothesis::{TestOutcome, TestSettings};
use crate::{CasMode, CasResult, InputResult, Session};

fn settings(distribution: &str, params: &[(&str, &str)], mode: Mode, a: &str, b: &str) -> Settings {
    let params = params.iter().map(|(k, v)| ((*k).to_owned(), (*v).to_owned())).collect();
    Settings {
        distribution: distribution.to_owned(),
        params: [(distribution.to_owned(), params)].into(),
        mode,
        a: a.to_owned(),
        b: b.to_owned(),
        ..Settings::default()
    }
}

/// En økt som viser sannsynligheter med seks desimaler, så avrundingen ikke er poenget.
fn six_decimals() -> Session {
    let mut session = Session::new();
    let mut settings = session.settings();
    settings.rounding =
        setika_doc::Rounding { mode: setika_doc::RoundingMode::Decimals, digits: 6 };
    session.set_settings(settings);
    session
}

fn probability(computed: &Computed) -> f64 {
    assert_eq!(computed.error, None);
    computed.result.as_ref().expect("et resultat").probability
}

fn near(a: f64, b: f64, tol: f64) {
    assert!((a - b).abs() <= tol, "{a} != {b}");
}

#[test]
fn discrete_intervals() {
    let session = Session::new();
    let s = settings("binomial", &[("n", "10"), ("p", "0.5")], Mode::Left, "", "3");
    let r = session.probability(&s, None);
    near(probability(&r), 0.171875, 1e-14);
    let outcome = r.result.unwrap();
    assert_eq!(outcome.expression, "P(X ≤ 3)");
    assert_eq!(outcome.probability_text, "0.172");
    assert_eq!(outcome.chart.bars.len(), 11);
    assert_eq!(outcome.chart.bars.iter().filter(|b| b.selected).count(), 4);
    near(outcome.chart.bars[3].c, 0.171875, 1e-14);
    let moments = r.moments.unwrap();
    assert_eq!((moments.mean.as_str(), moments.variance.as_str()), ("5", "2.5"));

    let s = settings("binomial", &[], Mode::Right, "7", "");
    near(probability(&session.probability(&s, None)), 0.171875, 1e-14);
    let s = settings("binomial", &[], Mode::Between, "2.5", "7.9");
    let r = session.probability(&s, None);
    near(probability(&r), (1024.0 - 2.0 * 56.0) / 1024.0, 1e-13);
    assert_eq!(r.result.unwrap().expression, "P(3 ≤ X ≤ 7)");
}

#[test]
fn exact_ties_round_up() {
    let session = six_decimals();
    let _scope = crate::format::scope(Some(session.settings().rounding), false);
    for (b, expected) in [("7", "0.945313"), ("3", "0.171875")] {
        let s = settings("binomial", &[], Mode::Left, "", b);
        assert_eq!(session.probability(&s, None).result.unwrap().probability_text, expected);
    }
    assert_eq!(super::probability_text(120.0 / 1024.0), "0.117188");
    assert_eq!(super::probability_text(1.0), "1");
}

#[test]
fn wrong_arity_is_reported_as_such() {
    let mut session = Session::new();
    for input in ["Binomial(10, 0.5)", "InversNormal(0, 1)", "a = 1 + Poisson(3)"] {
        let InputResult::Error { error, .. } = eval(&mut session, input) else {
            panic!("{input} skulle avvises");
        };
        assert!(
            ["arity", "prob.commandArity"].contains(&error.code.as_str()),
            "{input}: {}",
            error.code
        );
    }
    assert!(session.objects().is_empty());
}

#[test]
fn normal_both_ways() {
    let session = Session::new();
    let s = settings("normal", &[], Mode::Between, "-1.96", "1.96");
    near(probability(&session.probability(&s, None)), 0.950_004_209_703_559, 1e-12);
    let r = session.probability(&settings("normal", &[], Mode::Left, "", ""), Some("0.975"));
    let outcome = r.result.unwrap();
    assert_eq!(outcome.b.text, "1.959964");
    assert!(outcome.solved && !outcome.inexact);
    let r = session.probability(&settings("normal", &[], Mode::Between, "", ""), Some("95 %"));
    let outcome = r.result.unwrap();
    assert_eq!((outcome.a.text.as_str(), outcome.b.text.as_str()), ("-1.959964", "1.959964"));
    let r = session.probability(&settings("normal", &[], Mode::Right, "", ""), Some("0.025"));
    assert_eq!(r.result.unwrap().a.text, "1.959964");
}

#[test]
fn bounds_keep_precision_for_narrow_distributions() {
    let session = Session::new();
    let s = settings("normal", &[("mu", "1000000"), ("sigma", "1")], Mode::Left, "", "");
    let outcome = session.probability(&s, Some("0.975")).result.unwrap();
    assert_eq!(outcome.b.text, "1000001.96");
    near(outcome.probability, 0.975, 1e-4);
    let s = settings("normal", &[("mu", "1000000"), ("sigma", "1")], Mode::Between, "", "");
    let outcome = session.probability(&s, None).result.unwrap();
    assert_eq!((outcome.a.text.as_str(), outcome.b.text.as_str()), ("999999", "1000001"));
}

#[test]
fn discrete_inverse() {
    let session = Session::new();
    let solve = |mode, p| {
        let r = session.probability(&settings("binomial", &[], mode, "", ""), Some(p));
        r.result.expect("et resultat")
    };
    assert_eq!(solve(Mode::Left, "0.171875").b.text, "3");
    assert!(!solve(Mode::Left, "0.171875").inexact);
    assert_eq!(solve(Mode::Right, "0.171875").a.text, "7");
    let between = solve(Mode::Between, "0.95");
    assert_eq!((between.a.text.as_str(), between.b.text.as_str()), ("2", "8"));
    assert!(between.inexact && between.probability >= 0.95);
}

#[test]
fn errors_name_the_field() {
    let session = Session::new();
    let field = |s: &Settings, target| session.probability(s, target).error.unwrap().field;
    assert_eq!(field(&settings("binomial", &[("p", "2")], Mode::Left, "", ""), None), "p");
    assert_eq!(field(&settings("binomial", &[("n", "2.5")], Mode::Left, "", ""), None), "n");
    assert_eq!(field(&settings("normal", &[("sigma", "0")], Mode::Left, "", ""), None), "sigma");
    assert_eq!(field(&settings("normal", &[], Mode::Between, "2", "1"), None), "b");
    assert_eq!(field(&settings("normal", &[], Mode::Left, "", "x+"), None), "b");
    assert_eq!(field(&settings("normal", &[], Mode::Left, "", ""), Some("1,2")), "probability");
}

#[test]
fn every_distribution_gives_finite_json() {
    let session = Session::new();
    for family in super::FAMILIES {
        for mode in [Mode::Left, Mode::Between, Mode::Right] {
            let mut s = settings(family.kind.id(), &[], mode, "", "");
            s.normal_approximation = true;
            let r = session.probability(&s, None);
            let p = probability(&r);
            assert!((0.0..=1.0).contains(&p), "{}", family.kind.id());
            let json = serde_json::to_string(&r).unwrap();
            // `null` i grafen betyr at et tall ikke var endelig.
            let chart = serde_json::to_string(&r.result.unwrap().chart).unwrap();
            assert!(!chart.contains("null"), "{}: {json}", family.kind.id());
        }
    }
    // Ytterpunkter: tetthet som går mot uendelig, momenter som ikke finnes, uendelige grenser
    // og veldig brede fordelinger.
    for (id, params, b) in [
        ("chiSquared", vec![("df", "1")], "1"),
        ("studentT", vec![("df", "1")], "inf"),
        ("binomial", vec![("n", "1000000000")], "500000000"),
        ("poisson", vec![("lambda", "1000000000")], "inf"),
    ] {
        let r = session.probability(&settings(id, &params, Mode::Left, "", b), None);
        probability(&r);
        let chart = &r.result.as_ref().unwrap().chart;
        assert!(chart.bars.len() <= 600);
        assert!(!serde_json::to_string(chart).unwrap().contains("null"), "{id}");
    }
}

#[test]
fn parameters_can_use_objects() {
    let mut session = Session::new();
    eval(&mut session, "q = 0.5");
    let s = settings("binomial", &[("p", "q")], Mode::Left, "", "3");
    near(probability(&session.probability(&s, None)), 0.171875, 1e-14);
}

/// To faner (D346): hver deloppgave har sin egen tilstand i begge delene, og den lagres og åpnes
/// med dokumentet sammen med fanen som vises.
#[test]
fn each_subtask_keeps_its_own_state_in_the_document() {
    let mut session = Session::new();
    assert_eq!(session.set_probability_panel(&Panel::default()), Ok(false));
    assert!(!session.dirty());
    let mut b = settings("normal", &[("mu", "100"), ("sigma", "15")], Mode::Right, "130", "");
    b.test.fields.insert("mu0".to_owned(), "50".to_owned());
    let mut d = settings("poisson", &[("lambda", "3")], Mode::Left, "", "2");
    d.test.kind = "binomial".to_owned();
    let panel = Panel {
        selected: "d".to_owned(),
        tabs: vec![
            Tab { letter: "b".to_owned(), settings: b.clone() },
            Tab { letter: "d".to_owned(), settings: d.clone() },
        ],
    };
    assert_eq!(session.set_probability_panel(&panel), Ok(true));
    assert!(session.dirty());

    let document = session.to_document().unwrap();
    let bytes = setika_doc::to_bytes(&document).unwrap();
    let mut other = Session::new();
    other.load_document(&setika_doc::from_bytes(&bytes).unwrap()).unwrap();
    let opened = other.probability_panel();
    assert_eq!(opened, panel);
    assert_eq!(opened.current(), Some(&d));
    assert_eq!(opened.tabs[0].settings, b);
    assert!(!other.dirty() && !other.document_state().can_undo);
    assert_eq!(other.set_probability_panel(&panel), Ok(false));
    assert!(!other.dirty());

    assert!(session.undo());
    assert_eq!(session.probability_panel(), Panel::default());
    session.new_document();
    assert_eq!(session.probability_panel(), Panel::default());
}

/// Fanene må være slik baren kan lage dem; ellers lagres ingenting.
#[test]
fn tabs_that_the_bar_cannot_make_are_refused() {
    let tab = |letter: &str| Tab { letter: letter.to_owned(), settings: Settings::default() };
    let panel = |selected: &str, tabs: Vec<Tab>| Panel { selected: selected.to_owned(), tabs };
    let mut session = Session::new();
    for bad in [
        panel("", vec![]),
        panel("b", vec![tab("b"), tab("b")]),
        panel("", vec![tab(""), tab("b")]),
        panel("c", vec![tab("b")]),
        panel("B", vec![tab("B")]),
        panel("ab", vec![tab("ab")]),
    ] {
        assert!(session.set_probability_panel(&bad).is_err(), "{bad:?}");
    }
    assert!(!session.dirty());
    assert_eq!(session.set_probability_panel(&panel("b", vec![tab("b")])), Ok(true));
}

/// Sletting med «Angre» (D346): fanen tas ut som ett angresteg, og «Angre» legger den tilbake på
/// samme plass med det den hadde. Bilder alt satt inn i besvarelsen blir stående.
#[test]
fn a_deleted_subtask_comes_back_with_undo() {
    let mut session = Session::new();
    let b = settings("poisson", &[("lambda", "3")], Mode::Left, "", "2");
    let two = Panel {
        selected: "b".to_owned(),
        tabs: vec![
            Tab { letter: "a".to_owned(), settings: Settings::default() },
            Tab { letter: "b".to_owned(), settings: b },
        ],
    };
    session.set_probability_panel(&two).unwrap();
    session.answer_add_image(Some("b"), PNG, "bilde").unwrap();
    let mut removed = two.clone();
    removed.tabs.remove(1);
    removed.selected = "a".to_owned();
    assert_eq!(session.set_probability_panel(&removed), Ok(true));
    assert_eq!(session.answer_images(Some("b")).len(), 1, "bildet blir stående");
    // «Angre» i meldingen lagrer panelet slik det var.
    assert_eq!(session.set_probability_panel(&two), Ok(true));
    assert_eq!(session.probability_panel(), two);
    // Også angring i dokumentet gir fanen tilbake.
    session.set_probability_panel(&removed).unwrap();
    assert!(session.undo());
    assert_eq!(session.probability_panel(), two);
}

/// En PNG på 1 × 1 piksel.
const PNG: &str = "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mP8z8BQDwAEhQGAhKmMIQAAAABJRU5ErkJggg==";

#[test]
fn commands_in_algebra_and_cas() {
    let mut session = Session::new();
    let InputResult::Ok { object } = eval(&mut session, "Binomial(10, 0.5, 3, true)") else {
        panic!("kommandoen skulle gi et tall");
    };
    assert_eq!(object.decimal_value.unwrap().text, "0.172");
    assert_eq!(session.objects().len(), 1);
    for mode in [CasMode::Exact, CasMode::Numeric] {
        let CasResult::Ok { row } = session.cas_eval(1, "Binomisk(10, 0.5, 3, sann)", mode) else {
            panic!("CAS-raden skulle regnes ut");
        };
        assert_eq!(row.output.unwrap().text, "0.172", "{mode:?}");
        assert!(row.note.is_none(), "{mode:?}");
    }
    // R8: P(X = 2.5) = 0 står, med en merknad om at verdien ikke er et heltall.
    for input in ["Binomisk(10, 0.3, 2.5)", "2 Binomisk(10, 0.3, 2.5, usann)"] {
        let CasResult::Ok { row } = session.cas_eval(2, input, CasMode::Numeric) else {
            panic!("{input}");
        };
        assert_eq!(row.output.unwrap().text, "0", "{input}");
        assert_eq!(row.note.map(|n| n.code), Some("dist.notWhole".to_owned()), "{input}");
    }
    let crate::CalcResult::Ok { answer } = session.calculate("InversNormal(0, 1, 0.975)", &[])
    else {
        panic!("kalkulatoren skulle regne ut");
    };
    assert!(answer.decimal.text.starts_with("1.96"), "{:?}", answer.decimal);
}

#[test]
fn hypothesis_tests() {
    let session = Session::new();
    let test = |kind: &str, fields: serde_json::Value, alternative: &str| {
        let settings: TestSettings = serde_json::from_value(
            json!({ "kind": kind, "fields": fields, "alternative": alternative }),
        )
        .unwrap();
        session.hypothesis_test(&settings)
    };
    // t = 1 med én frihetsgrad gir p = 0.5.
    let r = test("tMean", json!({ "data": "0 2", "mu0": "0" }), "two").result.unwrap();
    near(r.statistic, 1.0, 1e-14);
    near(r.p_value, 0.5, 1e-12);
    assert!(!r.reject);
    assert_eq!(r.hypotheses.unwrap().alternative, "μ ≠ 0");
    let summary =
        json!({ "mean": "2.228138851986", "s": "3.3166247903554", "n": "11", "mu0": "0" });
    near(test("tMean", summary, "two").result.unwrap().p_value, 0.05, 1e-9);

    let r =
        test("zMean", json!({ "mean": "52", "sigma": "10", "n": "25", "mu0": "50" }), "greater");
    near(r.result.unwrap().p_value, 0.158_655_253_931_457_05, 1e-12);
    let r = test("proportion", json!({ "successes": "60", "n": "100", "p0": "0.5" }), "two");
    assert!(r.result.unwrap().reject);
    // L4-C-7: den eksakte binomiske testen gir S2-tallet der z-testen gir 0.0127.
    let r = test("binomial", json!({ "successes": "15", "n": "20", "p0": "0.5" }), "greater");
    let r = r.result.unwrap();
    near(r.p_value, 0.020_694_732_666_015_625, 1e-12);
    assert_eq!((r.symbol, r.statistic_text.as_str()), ("X", "15"));
    assert!(r.warnings.is_empty());
    assert_eq!(r.hypotheses.unwrap().alternative, "p > 0.5");
    let r = test("welch", json!({ "data1": "1; 2; 3", "data2": "1, 2, 3" }), "two");
    near(r.result.unwrap().p_value, 1.0, 1e-12);
    let r = test("chiFit", json!({ "observed": "10 20 30" }), "two").result.unwrap();
    near(r.p_value, (-5.0f64).exp(), 1e-12);
    let r = test("chiIndependence", json!({ "table": "10 20\n20 10" }), "two").result.unwrap();
    assert_eq!(r.df.as_deref(), Some("1"));
    assert_eq!(r.expected.unwrap()[0], ["15", "15"]);

    let field = |kind, fields| test(kind, fields, "two").error.unwrap().field;
    assert_eq!(field("tMean", json!({ "data": "1", "mu0": "0" })), "data");
    assert_eq!(field("tMean", json!({ "data": "1,5 2", "mu0": "0" })), "data");
    assert_eq!(
        field("proportion", json!({ "successes": "5", "n": "4", "p0": "0.5" })),
        "successes"
    );
    assert_eq!(field("binomial", json!({ "successes": "3", "n": "4", "p0": "1" })), "p0");
    assert_eq!(field("chiIndependence", json!({ "table": "1 2\n3" })), "table");
}

/// E126: kommandoen skriver observatoren og frihetsgradene med så få siffer at CAS gir samme
/// p-verdi med ti siffer, ikke med alle sifrene i flyttallet.
#[test]
fn the_command_writes_the_statistic_short() {
    let mut session = Session::new();
    let mut settings = session.settings();
    settings.rounding =
        setika_doc::Rounding { mode: setika_doc::RoundingMode::Decimals, digits: 10 };
    session.set_settings(settings);
    for (kind, fields) in [
        ("tMean", json!({ "data": "1 2 4 7", "mu0": "2" })),
        ("zMean", json!({ "mean": "52.3", "sigma": "10", "n": "7", "mu0": "50" })),
        ("welch", json!({ "data1": "1 2 3 5", "data2": "2 4 6 9" })),
    ] {
        let settings: TestSettings =
            serde_json::from_value(json!({ "kind": kind, "fields": fields, "alternative": "two" }))
                .unwrap();
        let r = session.hypothesis_test(&settings).result.unwrap();
        let longest = r
            .command
            .split(|c: char| !(c.is_ascii_digit() || c == '.'))
            .map(str::len)
            .max()
            .unwrap();
        // Høyst tolv gjeldende siffer, ikke de 17 i flyttallet.
        assert!(longest <= 14, "{kind}: {}", r.command);
        let InputResult::Ok { object, .. } = eval(&mut session, &r.command) else {
            panic!("{kind}: {} ble avvist", r.command);
        };
        let value: f64 = object.decimal_value.expect("en verdi").text.parse().unwrap();
        near(value, r.p_value, 1e-9);
    }
}

/// D346: grafen under H₀ farger nøyaktig de utfallene p-verdien teller, og «I CAS:» gir samme
/// p-verdi, for alle testene og alle sidene.
#[test]
fn the_marked_area_and_the_command_give_the_p_value() {
    let mut session = six_decimals();
    let cases: &[(&str, serde_json::Value)] = &[
        ("binomial", json!({ "successes": "12", "n": "25", "p0": "0.3" })),
        ("binomial", json!({ "successes": "3", "n": "25", "p0": "0.3" })),
        ("binomial", json!({ "successes": "8", "n": "25", "p0": "0.3" })),
        ("proportion", json!({ "successes": "60", "n": "100", "p0": "0.5" })),
        ("zMean", json!({ "mean": "52", "sigma": "10", "n": "25", "mu0": "50" })),
        ("tMean", json!({ "data": "1 2 4 7", "mu0": "2" })),
        ("welch", json!({ "data1": "1 2 3 5", "data2": "2 4 6 9" })),
        ("chiFit", json!({ "observed": "10 20 30" })),
        ("chiIndependence", json!({ "table": "10 20\n20 10" })),
    ];
    for (kind, fields) in cases {
        for side in ["two", "less", "greater"] {
            let settings: TestSettings = serde_json::from_value(
                json!({ "kind": kind, "fields": fields, "alternative": side }),
            )
            .unwrap();
            let r = session.hypothesis_test(&settings).result.unwrap();
            let case = format!("{kind} {side}");
            if r.null.distribution == "binomial" {
                let marked: f64 = r.chart.bars.iter().filter(|b| b.selected).map(|b| b.p).sum();
                near(marked, r.p_value, 1e-9);
            }
            assert!(!r.chart.marks.is_empty(), "{case}");
            let InputResult::Ok { object, .. } = eval(&mut session, &r.command) else {
                panic!("{case}: {} ble avvist", r.command);
            };
            let value: f64 = object.decimal_value.expect("en verdi").text.parse().unwrap();
            near(value, r.p_value, 1e-5);
        }
    }
    // Utkastet: binomisk test for en andel, ensidig, med klammen over X ≥ 12.
    let settings: TestSettings = serde_json::from_value(json!({ "kind": "binomial",
        "fields": { "successes": "12", "n": "25", "p0": "0.3" }, "alternative": "greater" }))
    .unwrap();
    let r = Session::new().hypothesis_test(&settings).result.unwrap();
    assert_eq!(r.chart.marks[0].label, "P(X ≥ 12) ≈ 0.044");
    assert_eq!(r.command, "1 - Binomisk(25, 0.3, 11, sann)");
    assert_eq!(r.null.distribution, "binomial");
    assert!(r.reject);

    // Tosidig med tom nedre hale (ingen utfall under 0 er like usannsynlige som 7): bare den
    // øvre halen står i kommandoen og blant områdene, ikke `Binomisk(10, 0.3, -1, sann)`.
    let settings: TestSettings = serde_json::from_value(json!({ "kind": "binomial",
        "fields": { "successes": "7", "n": "10", "p0": "0.3" }, "alternative": "two" }))
    .unwrap();
    let r = Session::new().hypothesis_test(&settings).result.unwrap();
    assert_eq!(r.command, "1 - Binomisk(10, 0.3, 6, sann)");
    assert_eq!(r.chart.marks.len(), 1);
}

/// Astra F1 (api): p-verdien vises med nok sifre til at den ikke motsier konklusjonen, også med
/// dokumentets avrunding (tre desimaler), slik appen kaller panelet.
#[test]
fn the_p_value_never_contradicts_the_conclusion() {
    let session = Session::new();
    let _format = session.format_scope();
    let test = |mean: &str| {
        let settings: TestSettings = serde_json::from_value(json!({
            "kind": "zMean",
            "fields": { "mean": mean, "sigma": "10", "n": "100", "mu0": "50" },
            "alternative": "greater",
        }))
        .unwrap();
        session.hypothesis_test(&settings).result.unwrap()
    };
    let shown = |r: &TestOutcome| r.p_value_text.parse::<f64>().unwrap();
    // z = 1.646 gir p = 0.0499 (forkastes) og z = 1.644 gir p = 0.0501 (beholdes).
    for mean in ["51.646", "51.644"] {
        let r = test(mean);
        assert_eq!(shown(&r) < r.alpha, r.reject, "{mean}: {}", r.p_value_text);
    }
    // Ellers følger p-verdien dokumentets avrunding.
    assert_eq!(test("52").p_value_text, "0.023");
}

/// D331: testens tall følger dokumentets avrunding (tre desimaler) også når panelet kaller
/// testen direkte, uten at kalleren har satt avrundingen.
#[test]
fn the_test_numbers_follow_the_documents_rounding() {
    let session = Session::new();
    let settings: TestSettings = serde_json::from_value(json!({
        "kind": "tMean",
        "fields": { "mean": "52", "s": "sqrt(10)", "n": "10", "mu0": "50" },
        "alternative": "two",
    }))
    .unwrap();
    let r = session.hypothesis_test(&settings).result.unwrap();
    assert_eq!(r.statistic_text, "2");
}

/// D340: «I CAS:» står for alle tre intervallene.
#[test]
fn every_interval_comes_with_its_command() {
    let session = Session::new();
    let command = |mode, a: &str, b: &str| {
        let s = settings("binomial", &[("n", "10"), ("p", "1/2")], mode, a, b);
        session.probability(&s, None).result.unwrap().command
    };
    assert_eq!(command(Mode::Left, "", "3").as_deref(), Some("Binomisk(10, 1/2, 3, sann)"));
    assert_eq!(command(Mode::Right, "3", "").as_deref(), Some("1 - Binomisk(10, 1/2, 2, sann)"));
    assert_eq!(
        command(Mode::Between, "3", "5").as_deref(),
        Some("Binomisk(10, 1/2, 5, sann) - Binomisk(10, 1/2, 2, sann)")
    );
    let s = settings("normal", &[], Mode::Right, "1", "");
    let normal = session.probability(&s, None).result.unwrap().command;
    assert_eq!(normal.as_deref(), Some("1 - Normal(0, 1, 1, sann)"));
}

#[test]
fn every_family_command_gives_the_panel_value() {
    for (family, mode) in setika_num::DistributionFamily::ALL
        .into_iter()
        .flat_map(|f| [Mode::Left, Mode::Between, Mode::Right].map(|m| (f, m)))
    {
        let mut session = six_decimals();
        let s = settings(family.id(), &[], mode, "", "");
        let computed = session.probability(&s, None);
        assert_eq!(computed.distribution, family.id());
        let outcome = computed.result.unwrap();
        let command = outcome.command.unwrap();
        let InputResult::Ok { object, .. } = eval(&mut session, &command) else {
            panic!("{command} ble avvist");
        };
        let value: f64 = object.decimal_value.expect("en verdi").text.parse().unwrap();
        near(value, outcome.probability, 1e-6);
        // Klammen over grafen viser det samme som svaret.
        let mark = &outcome.chart.marks[0].label;
        assert!(mark.starts_with(&outcome.expression), "{mark}");
        assert!(mark.ends_with(&outcome.probability_text), "{mark}");
    }
}

#[test]
fn arrow_steps_move_one_bound_and_write_down_the_other() {
    let session = Session::new();
    let bounds = |s: &Settings| (s.a.clone(), s.b.clone());
    let s = settings("binomial", &[], Mode::Between, "", "");
    let next = session.probability_nudge(&s, BoundKey::B, true).unwrap();
    assert_eq!(bounds(&next), ("3".to_owned(), "8".to_owned()));
    // Grensene krysser ikke hverandre.
    let s = settings("binomial", &[], Mode::Between, "4", "4");
    assert_eq!(bounds(&session.probability_nudge(&s, BoundKey::A, true).unwrap()).0, "4");
    assert_eq!(bounds(&session.probability_nudge(&s, BoundKey::B, false).unwrap()).1, "4");
    // Bare grensen modusen bruker, skrives.
    let s = settings("normal", &[], Mode::Left, "", "");
    let next = session.probability_nudge(&s, BoundKey::B, true).unwrap();
    assert_eq!(bounds(&next), (String::new(), "1.1".to_owned()));
    // Små steg gir ingen avrundingsrester, og -0 skrives 0.
    let s = settings("normal", &[], Mode::Right, "0.1", "");
    assert_eq!(session.probability_nudge(&s, BoundKey::A, false).unwrap().a, "0");
    let s = settings("normal", &[], Mode::Right, "0.2", "");
    assert_eq!(session.probability_nudge(&s, BoundKey::A, true).unwrap().a, "0.3");
    // Uttrykk regnes ut; uleselig tekst og ugyldige parametre gir ingenting.
    let s = settings("binomial", &[], Mode::Left, "", "2 + 3");
    assert_eq!(session.probability_nudge(&s, BoundKey::B, true).unwrap().b, "6");
    let s = settings("binomial", &[], Mode::Left, "", "abc");
    assert_eq!(session.probability_nudge(&s, BoundKey::B, true), None);
    let s = settings("binomial", &[("p", "2")], Mode::Left, "", "3");
    assert_eq!(session.probability_nudge(&s, BoundKey::B, true), None);
}

#[test]
fn equals_only_when_rounding_kept_the_value() {
    let session = six_decimals();
    let _scope = crate::format::scope(Some(session.settings().rounding), false);
    let outcome = |s: &Settings| session.probability(s, None).result.unwrap();
    // 0.9453125 vises som 0.945313: avrundet.
    let o = outcome(&settings("binomial", &[("n", "10"), ("p", "0.5")], Mode::Left, "", "7"));
    assert!(!o.probability_exact);
    // 0.171875 står uavkortet med seks desimaler.
    let o = outcome(&settings("binomial", &[], Mode::Left, "", "3"));
    assert!(o.probability_exact);
    // 0.5 og 1 er eksakte.
    let o = outcome(&settings("normal", &[("mu", "0"), ("sigma", "1")], Mode::Left, "", "0"));
    assert!(o.probability_exact, "{o:?}");
    let o = outcome(&settings("binomial", &[], Mode::Between, "0", "10"));
    assert_eq!(o.probability_text, "1");
    assert!(o.probability_exact);
    // Kontinuerlig: P(X ≤ 1.959964) er 0.975000, men ikke nøyaktig.
    let o =
        outcome(&settings("normal", &[("mu", "0"), ("sigma", "1")], Mode::Left, "", "1.959964"));
    assert!(!o.probability_exact);
    // Tierpotens: 1/1024 = 9.765625e-4 er avrundet til fire siffer.
    assert!(!super::probability_exact(1.0 / 1024.0 / 16.0));
    assert!(super::probability_exact(0.0));
    // Et lite tall som rundes av, får `≈`, ikke `=`; 0 og et tall som står helt, får `=`.
    assert_eq!(super::value_text(1.23456789e-13), "1.23457·10^-13");
    assert!(!super::value_exact(1.23456789e-13));
    assert!(super::value_exact(0.0) && super::value_exact(0.5) && super::value_exact(1e-13));
}

#[test]
fn readout_signs_follow_rounding() {
    let session = Session::new();
    let s = settings("normal", &[("mu", "0"), ("sigma", "1")], Mode::Left, "", "0");
    let chart = session.probability(&s, None).result.unwrap().chart;
    let middle = &chart.readouts[chart.readouts.len() / 2];
    assert!(middle.contains("x = 0:") && middle.contains("P(X ≤ x) = 0.5"), "{middle}");
    // Dokumentets avrunding, tre desimaler som standard (D331).
    assert!(middle.contains("f(x) ≈ 0.399"), "{middle}");
}

/// E24: et tall der `kumulativ` skal stå, gir en melding i stedet for et svar som ser riktig ut,
/// også inne i andre uttrykk, i en tilordning, i kalkulatoren og i regnearket.
#[test]
fn a_number_as_the_cumulative_flag_is_an_error() {
    let mut session = Session::new();
    let error =
        |session: &mut Session, text: &str, mode: CasMode| match session.cas_eval(1, text, mode) {
            CasResult::Ok { row } => row.error.map(|e| e.code),
            other => panic!("{text}: {other:?}"),
        };
    for mode in [CasMode::Exact, CasMode::Numeric] {
        for text in [
            "Binomisk(10, 0.3, 3, 4)",
            "Binomisk(10, 0.3, 3, 1)",
            "Hypergeometrisk(20, 5, 4, 1, 3)",
            "Normal(0, 1, 1, 2)",
            "2*Binomisk(10, 0.3, 3, 4)",
            "q := Binomisk(10, 0.3, 3, 4)",
        ] {
            let code = error(&mut session, text, mode);
            assert!(
                code.as_deref().is_some_and(|c| c.starts_with("dist.flag")),
                "{text} {mode:?}: {code:?}"
            );
        }
        for text in [
            "Binomisk(10, 0.3, 3, sann)",
            "Binomisk(10, 0.3, 3, usann)",
            "Binomial(10, 0.3, 3, true)",
            "Binomial(10, 0.3, 3, false)",
        ] {
            assert_eq!(error(&mut session, text, mode), None, "{text} {mode:?}");
        }
    }
    assert!(matches!(
        session.calculate("Binomisk(10, 0.3, 3, 4)", &[]),
        crate::CalcResult::Error { .. }
    ));
    session.sheet_set("A1", "=Binomisk(10; 0.3; 3; 4)").unwrap();
    let cell = session.sheet_cell("A1").unwrap();
    assert!(!cell.text.starts_with("0."), "{}", cell.text);
}

/// E38 (19): et desimaltall blant argumentene gir ikke flyttallsstøy, så rader under regner videre
/// med den eksakte sannsynligheten (`1/0.125` er 8, ikke 7.99…).
#[test]
fn distributions_with_decimals_have_no_float_noise() {
    let mut session = Session::new();
    for mode in [CasMode::Exact, CasMode::Numeric] {
        let CasResult::Ok { row } = session.cas_eval(1, "Binomisk(3, 0.5, 3, false)", mode) else {
            panic!()
        };
        assert_eq!(row.error, None);
        let CasResult::Ok { row } = session.cas_eval(2, "floor(1/$1)", CasMode::Exact) else {
            panic!()
        };
        assert_eq!(row.output.unwrap().text, "8", "{mode:?}");
    }
    let CasResult::Ok { row } = session.cas_eval(1, "2*Binomisk(3, 0.5, 3, false)", CasMode::Exact)
    else {
        panic!()
    };
    assert_eq!(row.output.unwrap().text, "0.25");
}

// E37 (5): kalkulatoren regner ut fordelinger som motoren lar stå inne i et uttrykk, som CAS-radene.
#[test]
fn the_calculator_computes_distributions_inside_a_sum() {
    let session = Session::new();
    let crate::CalcResult::Ok { answer } =
        session.calculate("Sum(Binomisk(3, 0.5, k, false); k, 0, 3)", &[])
    else {
        panic!("{:?}", session.calculate("Sum(Binomisk(3, 0.5, k, false); k, 0, 3)", &[]))
    };
    assert_eq!(answer.decimal.text, "1", "{answer:?}");
}

/// R1: kommandoen panelet viser, gir samme tall i CAS også langt ute i halen, der `1 − F(x)` og
/// `F(b) − F(a)` ellers blir 0 fordi to nesten like tall trekkes fra hverandre.
#[test]
fn the_command_gives_the_panels_value_far_out_in_the_tail() {
    let mut session = Session::new();
    let mut row = 0;
    let mut check = |session: &mut Session, command: &str, expected: f64| {
        row += 1;
        let CasResult::Ok { row } = session.cas_eval(row, command, CasMode::Numeric) else {
            panic!("{command} ble avvist");
        };
        // Raden viser tre gjeldende sifre (`8.67*10^-19`).
        let text = row.output.unwrap().text.replace("*10^", "e");
        let value: f64 = text.parse().unwrap_or_else(|_| panic!("{command}: {text}"));
        assert!(expected > 0.0, "{command}: panelet ga 0");
        assert!((value - expected).abs() <= 1e-2 * expected, "{command}: {value} mot {expected}");
    };
    type Case<'a> = (&'a str, &'a [(&'a str, &'a str)], Mode, &'a str, &'a str);
    let cases: &[Case] = &[
        ("binomial", &[("n", "60"), ("p", "0.5")], Mode::Right, "60", ""),
        ("binomial", &[("n", "60"), ("p", "0.5")], Mode::Between, "59", "60"),
        ("binomial", &[("n", "200"), ("p", "0.137")], Mode::Right, "120", ""),
        (
            "hypergeometric",
            &[("population", "200"), ("successes", "50"), ("draws", "50")],
            Mode::Right,
            "45",
            "",
        ),
        ("poisson", &[("lambda", "2")], Mode::Right, "30", ""),
        ("normal", &[("mu", "0"), ("sigma", "1")], Mode::Right, "10", ""),
        ("normal", &[("mu", "0"), ("sigma", "1")], Mode::Between, "9", "10"),
        ("exponential", &[("lambda", "1")], Mode::Right, "50", ""),
        ("studentT", &[("df", "3")], Mode::Right, "1000", ""),
        ("chiSquared", &[("df", "2")], Mode::Right, "100", ""),
    ];
    for (distribution, params, mode, a, b) in cases {
        let s = settings(distribution, params, *mode, a, b);
        let r = session.probability(&s, None).result.unwrap();
        check(&mut session, &r.command.unwrap(), r.probability);
    }
    let tests = [
        json!({ "kind": "binomial", "fields": { "successes": "60", "n": "60", "p0": "0.5" }, "alternative": "greater" }),
        json!({ "kind": "binomial", "fields": { "successes": "60", "n": "60", "p0": "0.5" }, "alternative": "two" }),
        json!({ "kind": "zMean", "fields": { "mean": "60", "sigma": "10", "n": "100", "mu0": "50" }, "alternative": "two" }),
    ];
    for t in tests {
        let settings: TestSettings = serde_json::from_value(t).unwrap();
        let r = session.hypothesis_test(&settings).result.unwrap();
        check(&mut session, &r.command, r.p_value);
    }
}

/// K2: kommandoen bruker tallene testen regnet med, ikke avrundede, så den gir samme konklusjon.
#[test]
fn the_command_keeps_the_numbers_the_test_used() {
    let session = Session::new();
    let settings: TestSettings = serde_json::from_value(json!({
        "kind": "binomial",
        "fields": { "successes": "1", "n": "1", "p0": "0.049999999999" },
        "alternative": "greater",
    }))
    .unwrap();
    let r = session.hypothesis_test(&settings).result.unwrap();
    assert!(r.reject, "p = p₀ < α");
    assert_eq!(r.command, "1 - Binomisk(1, 0.049999999999, 0, sann)");
}

/// R2: halene og klammene synes også når observasjonen ligger langt utenfor standardutsnittet.
#[test]
fn the_tails_show_however_far_out_the_observation_is() {
    let session = Session::new();
    let tests = [
        json!({ "kind": "tMean", "fields": { "data": "39 41", "mu0": "0" }, "alternative": "two" }),
        json!({ "kind": "zMean", "fields": { "mean": "60", "sigma": "10", "n": "100", "mu0": "50" }, "alternative": "greater" }),
    ];
    for t in tests {
        let settings: TestSettings = serde_json::from_value(t.clone()).unwrap();
        let r = session.hypothesis_test(&settings).result.unwrap_or_else(|| panic!("{t}"));
        let expected = if t["alternative"] == "two" { 2 } else { 1 };
        assert_eq!(r.chart.marks.len(), expected, "{t}");
        assert_eq!(r.chart.shades.len(), expected, "{t}");
    }
    // Fordelinger: P(X ≥ 30) for Poisson med λ = 2 får stolper og klamme.
    let s = settings("poisson", &[("lambda", "2")], Mode::Right, "30", "");
    let r = session.probability(&s, None).result.unwrap();
    assert_eq!(r.chart.marks.len(), 1);
    assert!(r.chart.bars.iter().any(|b| b.selected));
}

/// S1: et avrundet tall i boksen har `≈` foran; eksakte tall står uten.
#[test]
fn rounded_numbers_in_the_box_have_approx() {
    let session = Session::new();
    let moments = |distribution: &str, params: &[(&str, &str)]| {
        let s = settings(distribution, params, Mode::Left, "", "3");
        let m = session.probability(&s, None).moments.unwrap();
        [m.mean, m.variance, m.deviation]
    };
    assert_eq!(moments("binomial", &[("n", "10"), ("p", "0.5")]), ["5", "2.5", "≈ 1.581"]);
    assert_eq!(
        moments("hypergeometric", &[("population", "50"), ("successes", "20"), ("draws", "10")]),
        ["4", "≈ 1.959", "≈ 1.4"]
    );
    let mut s = settings("binomial", &[("n", "10"), ("p", "0.5")], Mode::Left, "", "3");
    s.normal_approximation = true;
    let approx = session.probability(&s, None).result.unwrap().approximation.unwrap();
    assert!(approx.text.starts_with("≈ "), "{}", approx.text);
    let test = |t: serde_json::Value| {
        let settings: TestSettings = serde_json::from_value(t).unwrap();
        session.hypothesis_test(&settings).result.unwrap()
    };
    let r = test(
        json!({ "kind": "tMean", "fields": { "data": "1 2 4", "mu0": "0" }, "alternative": "two" }),
    );
    let sample: Vec<_> = r.sample.iter().map(|q| (q.symbol.as_str(), q.text.as_str())).collect();
    assert_eq!(sample, [("x̄", "≈ 2.333"), ("s", "≈ 1.528"), ("n", "3")]);
    assert_eq!(r.statistic_text, "≈ 2.646");
    let r = test(
        json!({ "kind": "binomial", "fields": { "successes": "12", "n": "25", "p0": "0.3" }, "alternative": "greater" }),
    );
    assert_eq!(r.sample[0].text, "0.48");
}

/// Bare grensene intervallet viser, må kunne leses (S5): «2,5» i a sperrer P(a ≤ X ≤ b), men ikke
/// P(X ≤ b), der feltet a ikke finnes.
#[test]
fn a_bound_that_is_not_shown_does_not_block_the_answer() {
    let s = Session::new();
    let run = |mode: Mode, a: &str, b: &str| {
        let settings = Settings { mode, a: a.into(), b: b.into(), ..Settings::default() };
        s.probability(&settings, None)
    };
    for bad in ["2,5", "abc"] {
        for (mode, a, b) in [(Mode::Left, bad, "4"), (Mode::Right, "4", bad)] {
            let shown = run(mode, a, b);
            assert!(shown.error.is_none(), "{mode:?} {bad}: {:?}", shown.error);
            let empty = |text: &str| if text == bad { String::new() } else { text.to_owned() };
            let without = run(mode, &empty(a), &empty(b));
            assert_eq!(shown.result, without.result, "{mode:?} {bad}");
        }
        for (mode, a, b, field) in [
            (Mode::Left, "4", bad, "b"),
            (Mode::Right, bad, "4", "a"),
            (Mode::Between, bad, "4", "a"),
            (Mode::Between, "4", bad, "b"),
        ] {
            assert_eq!(run(mode, a, b).error.map(|e| e.field).as_deref(), Some(field), "{mode:?}");
        }
    }
}
