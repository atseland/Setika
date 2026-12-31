//! Om en koeffisient er 0, om to kurver tangerer hverandre og om en sammenligning er sann,
//! avgjøres med eksakte tall (#225, #255), og `=` står bare foran det som er helt likt. Hver sak
//! er rader atskilt med ` ;; ` og det den siste raden viser.

use crate::common::{id, names, put, put_at, ten_digits, ten_digits_on};
use serde_json::{Value, to_value};
use setika_api::probability::{Mode, Settings};
use setika_api::{CasMode, CasResult, Session, SurfaceKind};
use std::collections::BTreeMap;

/// Svarene på en rad med tegnet foran (`= 2`, `≈ 1.414`, `→ x = 1`), eller feilkoden.
fn said(row: &Value) -> String {
    if let Some(code) = row["error"]["code"].as_str() {
        return code.to_owned();
    }
    let lines: Vec<String> = row["result"]
        .as_array()
        .unwrap()
        .iter()
        .map(|line| {
            let text = line["value"]["text"].as_str().unwrap();
            let sign = match line["sign"].as_str().unwrap() {
                "equals" => "= ",
                "approx" => "≈ ",
                _ => "",
            };
            format!("{sign}{text}")
        })
        .collect();
    if lines.is_empty() {
        return row["note"]["code"].as_str().unwrap_or("tomt").to_owned();
    }
    lines.join(" | ")
}

fn run(s: &mut Session, rows: &str) -> String {
    let mut shown = String::new();
    for text in rows.split(" ;; ") {
        let n = s.cas_rows().len() + 1;
        shown = match s.cas_eval(n, text, CasMode::Exact) {
            CasResult::Ok { row } => said(&to_value(row).unwrap()),
            CasResult::Error { error, .. } => error.code,
        };
    }
    shown
}

/// Kjører hver sak i en ny økt og viser alle avvikene samlet.
fn check(cases: &[(&str, &str)]) {
    let wrong: Vec<String> = cases
        .iter()
        .filter_map(|(rows, expected)| {
            let shown = run(&mut ten_digits(), rows);
            (shown != *expected).then(|| format!("{rows}\n  ventet {expected}\n  fikk   {shown}"))
        })
        .collect();
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// Uendelig ved enden: integralet finnes når potensen er mindre enn 1, samme hvor nær 1 den er (#247).
#[test]
fn integrals_with_an_open_end_are_decided_by_the_order_there() {
    check(&[
        ("Integral(1/x^(10/11); x, 0, 1)", "= 11"),
        ("Integral(1/x^(99/100); x, 0, 1)", "= 100"),
        ("Integral(1/x; x, 0, 1)", "cas.divergentIntegral"),
        ("Integral(1/x^(11/10); x, 0, 1)", "cas.divergentIntegral"),
        ("Integral(1/x^(10/11); x, 0, b)", "= 11*b^(1/11)"),
        ("Integral(1/x^(10/11); x, -1, 1)", "= 22"),
    ]);
}

/// Kravet `(n-1)! ≠ 0` er alltid oppfylt og står ikke i svaret, og sidene til en ulikhet er
/// ikke entydige (#247).
#[test]
fn an_answer_has_no_condition_that_is_always_met() {
    check(&[
        ("Løs(n!/(n-1)! = n; n)", "{n ∈ ℝ når n ≥ 1}"),
        ("Høyreside(x < 2)", "cas.sideNotEquation"),
        ("Venstreside(x + 1 >= 2)", "cas.sideNotEquation"),
        ("Høyreside(x + 1 = 2)", "= 2"),
    ]);
}

/// Sum, Antall og de andre tar en liste, også gjennom en funksjon (#247).
#[test]
fn a_summary_of_a_function_is_refused() {
    check(&[
        ("Sum(x^2)", "list.summaryFunction"),
        ("f(x) := x^2 ;; Sum(f)", "list.summaryFunction"),
        ("f(x) := x^2 ;; Antall(f)", "list.summaryFunction"),
        ("f(x) := x^2 ;; Snitt(f(x))", "list.summaryFunction"),
        ("f(l) := Produkt(l)", "list.summaryFunction"),
        ("f(x) := x^2 ;; Median(f)", "list.summaryFunction"),
        ("f(x) := Sum({1, x, 2}) ;; f(3)", "= 6"),
        ("f(x) := x^2 ;; Sum(f({1,2,3}))", "= 14"),
        ("Sum({})", "= 0"),
        ("Antall({})", "= 0"),
        ("Antall({0})", "= 1"),
    ]);
}

/// En koeffisient som nesten forsvinner mot store tall, er med, og en som er 0, er borte (#225).
#[test]
fn a_small_coefficient_beside_long_ones_is_kept() {
    check(&[
        ("x^2 + (10^15 + sqrt(2))x = 10^15x + y", "≈ c: (x + 0.7071067812)^2 = (y + 0.5)"),
        ("x^2 + (10^17 + π)x = 10^17x + y", "≈ c: (x + 1.570796327)^2 = (y + 2.4674011)"),
        ("x^2 + sqrt(2)*sqrt(3)*x - sqrt(6)*x = y", "eq1: x^2 = y"),
        ("a := 10^15 + sqrt(2) ;; x^2 + a*x = 10^15x + y", "≈ c: (x + 0.7071067812)^2 = (y + 0.5)"),
    ]);
}

/// Kurver som nesten tangerer, har ingen eller to punkter, og en ekte tangering har ett (#225).
#[test]
fn a_near_touch_is_no_touch() {
    check(&[
        ("a: x^2+y^2=1 ;; b: x^2/4+(y-2)^2=1 ;; Skjæring(a,b)", "A = (0, 1)"),
        ("a: x^2+y^2=1 ;; b: x^2/4+(y-2.0000000000000001)^2=1 ;; Skjæring(a,b)", "row.noCrossing"),
        (
            "a: x^2+y^2=1 ;; b: x^2/4+(y-1.9999999999999999)^2=1 ;; Skjæring(a,b)",
            "A ≈ (-1.264911064·10^-8, 1) | B ≈ (1.264911064·10^-8, 1)",
        ),
        ("a: x^2+y^2=1 ;; b: x^2/4+y^2=1 ;; Skjæring(a,b)", "A = (0, -1) | B = (0, 1)"),
        (
            "a: x^2+y^2=1 ;; b: x^2/4+y^2=0.9999999999999999 ;; Skjæring(a,b)",
            "A ≈ (-1.154700538·10^-8, -1) | B ≈ (-1.154700538·10^-8, 1) | C ≈ (1.154700538·10^-8, -1) | D ≈ (1.154700538·10^-8, 1)",
        ),
        ("a: x^2+y^2=1 ;; b: x^2/4+y^2=1.0000000000000001 ;; Skjæring(a,b)", "row.noCrossing"),
        (
            "a: x^2+y^2=2 ;; b: x^2/4+(y-sqrt(2)-1)^2=1 ;; Skjæring(a,b)",
            "A ≈ (8.659560562·10^-17, 1.414213562)",
        ),
        ("a: x^2+y^2=2 ;; b: x^2/4+(y-sqrt(2)-1-10^(-17))^2=1 ;; Skjæring(a,b)", "row.noCrossing"),
        ("a: x^2+y^2=π^2 ;; b: x^2/4+(y-π-1-10^(-17))^2=1 ;; Skjæring(a,b)", "row.noCrossing"),
        (
            "a: x^2-y^2=1 ;; b: 2-x = y^2+1 ;; Skjæring(a,b)",
            "A = (-2, -sqrt(3)) | B = (-2, sqrt(3)) | C = (1, 0)",
        ),
    ]);
}

/// Et navngitt punkt og en styrelinje med et langt tall gir kurven hele tallet (#225).
#[test]
fn curves_use_the_whole_number_of_a_named_point() {
    check(&[
        ("P := (1, 0) ;; c := Sirkel(P, 1) ;; Skjæring(c, x=0)", "A = (0, 0)"),
        (
            "P := (1.00000000000000001, 0) ;; c := Sirkel(P, 1) ;; Skjæring(c, x=0)",
            "row.noCrossing",
        ),
        (
            "P := (0.99999999999999999, 0) ;; c := Sirkel(P, 1) ;; Skjæring(c, x=0)",
            "A ≈ (0, -4.472135955·10^-9) | B ≈ (0, 4.472135955·10^-9)",
        ),
        ("P := (1.00000000000000001, 0) ;; x(P) - 1", "= 1*10^-17"),
        (
            "q := Parabel((0,1), y=-1.00000000000000001) ;; Skjæring(q, y=0)",
            "A ≈ (-4.472135955·10^-9, 0) | B ≈ (4.472135955·10^-9, 0)",
        ),
        ("f(x) := (x-1)(x-1.00000001) ;; Nullpunkt(f)", "A = (1, 0) | B = (1.00000001, 0)"),
        ("a := 10^16 + 1 - 10^16 ;; Sirkel((0,0), a)", "c: x^2 + y^2 = 1"),
    ]);
}

/// En løsning og en sannhetsverdi vises likt gjennom `$1` og et navn, og ≈ står bare når
/// svaret bygger på avrundede tall (#255).
#[test]
fn an_inequality_and_a_truth_are_shown_the_same_by_name() {
    check(&[
        ("Løs(x^2 > 4) ;; $1", "x < -2 ∨ x > 2"),
        ("u := Løs((x-1)(x-3) > 0) ;; u", "x < 1 ∨ x > 3"),
        ("p := 2 > 3 ;; p", "false"),
        ("p := 2 < 3 ;; p", "true"),
        ("p := 0 = 0 ;; p", "true"),
        ("p := x > 1/3 ;; p", "x > 1/3"),
        ("sqrt(2) == 1.414", "false"),
        ("sqrt(2)*sqrt(2) == 2", "true"),
        ("sin(30°) == 0.5", "true"),
        ("p := sqrt(2) == 1.414 ;; p", "false"),
        ("sqrt(2)*1.0 ;; Numerisk(sqrt(2)) ;; $2 == sqrt(2)", "≈ true"),
    ]);
}

/// Det som er summert med desimaltall, får ≈, og det som er helt likt, får = (#255).
#[test]
fn rounded_sums_are_not_called_equal() {
    check(&[
        ("Forklaringsgrad(RegLin({(1,1),(2,2),(3,4)}))", "≈ 0.964285714286"),
        ("f := RegLin({(1,1),(2,2),(3,4)}) ;; Forklaringsgrad(f)", "≈ 0.964285714286"),
        ("f := RegLin({(1,1),(2,2),(3,4)}) ;; r := Forklaringsgrad(f)", "r ≈ 0.964285714286"),
        ("f := RegLin({(1,1),(2,2),(3,3)}) ;; Forklaringsgrad(f)", "= 1"),
        ("Sum(1/k; k,1,2000)", "≈ 8.17836810361"),
        ("Sum(k; k,1,2000)", "= 2001000"),
    ]);
}

/// `f^(-1)` uten argument kan bety to ting (#255).
#[test]
fn the_inverse_notation_alone_is_ambiguous() {
    check(&[
        ("f(x) := x^3+1 ;; f^(-1)", "parse.inverseAlone"),
        ("f(x) := x^3+1 ;; f^(-1)(9)", "parse.inverseCall"),
        ("sin^(-1)", "parse.inverseAlone"),
    ]);
}

/// Hele tallet i punktet følger med når raden endres, angres, lagres og slettes.
#[test]
fn the_long_number_of_a_point_survives_editing() {
    let mut s = ten_digits();
    run(&mut s, "P := (1.00000000000000001, 0) ;; c := Sirkel(P, 1) ;; Skjæring(c, x=0)");
    let points = |s: &Session| said(&to_value(&s.cas_rows()[2]).unwrap());
    let (none, two) =
        ("row.noCrossing", "A ≈ (0, -4.472135955·10^-9) | B ≈ (0, 4.472135955·10^-9)");
    assert_eq!(points(&s), none);
    put_at(&mut s, 1, "P := (0.99999999999999999, 0)");
    assert_eq!(points(&s), two);
    assert!(s.undo());
    assert_eq!(points(&s), none);
    assert!(s.redo());
    let mut opened = Session::new();
    opened.load_document(&s.to_document().unwrap()).unwrap();
    assert_eq!(points(&opened), two);
    assert!(opened.cas_delete(2));
    assert!(!names(&opened).contains(&"c".to_owned()));
}

/// `$1` og navnet følger raden når den endres, også fra to intervaller til ett og til ingen.
#[test]
fn a_named_truth_follows_its_row() {
    let mut s = ten_digits();
    run(&mut s, "p := 2 > 3 ;; p ;; Løs(x^2 > 4) ;; $3");
    let shown = |s: &Session, row: usize| said(&to_value(&s.cas_rows()[row - 1]).unwrap());
    assert_eq!((shown(&s, 2), shown(&s, 4)), ("false".into(), "x < -2 ∨ x > 2".into()));
    put_at(&mut s, 1, "p := 4 > 3");
    put_at(&mut s, 3, "Løs(x^2 < 4)");
    assert_eq!((shown(&s, 2), shown(&s, 4)), ("true".into(), "-2 < x < 2".into()));
    put_at(&mut s, 3, "Løs(x^2 < 0)");
    assert_eq!(shown(&s, 4), shown(&s, 3));
    assert!(s.undo() && s.undo() && s.undo());
    assert_eq!((shown(&s, 2), shown(&s, 4)), ("false".into(), "x < -2 ∨ x > 2".into()));
}

/// Det er opphavet som avgjør hvordan ei liste med ulikheter vises: svaret fra `Løs` har ∨ mellom
/// intervallene, også gjennom `$1` og navn, og ei liste eleven har skrevet, står som liste (#247).
#[test]
fn a_written_list_is_no_solution() {
    let written = "{x > 0, x < 1}";
    check(&[
        ("{x > 0, x < 1}", written),
        ("{x > 0, x < 1} ;; $1", written),
        ("l := {x > 0, x < 1}", "l = {x > 0, x < 1}"),
        ("l := {x > 0, x < 1} ;; l", written),
        ("l := {x > 0, x < 1} ;; $1", written),
        ("l := {x > 0, x < 1} ;; Element(l; 1)", "x > 0"),
        ("l := {x > 0, x < 1} ;; Antall(l)", "= 2"),
        ("{x > 0}", "{x > 0}"),
        ("Løs(x^2 > 4) ;; m := $1 ;; m", "x < -2 ∨ x > 2"),
        ("Løs(x^2 > 4) ;; $1 ;; $2", "x < -2 ∨ x > 2"),
        ("u := Løs(x^2 > 4) ;; u", "x < -2 ∨ x > 2"),
        ("u := Løs(x^2 > 4) ;; Element(u; 2)", "x > 2"),
        ("u := Løs(x^2 > 4) ;; Antall(u)", "= 2"),
        ("Løs(x^2 > 2) ;; Numerisk($1)", "≈ x < -1.414213562 ∨ x > 1.414213562"),
    ]);
}

/// Løsningene som er vinkler, har gradtegn også når en rad gjentar dem (#267 N4).
#[test]
fn repeated_angles_keep_the_degree_sign() {
    let both = "x = 30° ∨ x = 150°";
    let asked = "Løs(sin(x) = 1/2, 0 <= x <= 360)";
    let shown = |rows: &str, degrees: bool| {
        let mut s = ten_digits();
        let settings = setika_api::DocSettings {
            angle_unit: match degrees {
                true => setika_doc::AngleUnit::Degrees,
                false => setika_doc::AngleUnit::Radians,
            },
            ..Default::default()
        };
        s.set_settings(settings);
        run(&mut s, rows)
    };
    for rows in ["$1", "m := $1 ;; m", "$1 ;; $2", "Numerisk($1)"] {
        assert_eq!(shown(&format!("{asked} ;; {rows}"), true), both, "{rows}");
    }
    assert_eq!(shown(&format!("u := {asked} ;; u"), true), both);
    assert_eq!(shown("Løs(x^2 = 900) ;; $1", true), "x = -30 ∨ x = 30");
    assert_eq!(shown("{x = 30, sin(x) = 1/2} ;; $1", true), "{x = 30, sin(x) = 1/2}");
    assert_eq!(shown("Løs(sin(x) = 1/2, 0 <= x <= 2π) ;; $1", false), "x = π/6 ∨ x = 5*π/6");
}

/// Opphavet følger raden når den endres, angres, lagres og slettes, også når de to listene er like.
#[test]
fn a_list_and_a_solution_with_the_same_value_are_told_apart() {
    let mut s = ten_digits();
    run(&mut s, "l := Løs(x^2 > 4) ;; l ;; $1 ;; $2");
    let shown = |s: &Session| -> Vec<String> {
        s.cas_rows()[1..].iter().map(|r| said(&to_value(r).unwrap())).collect()
    };
    let solved = vec!["x < -2 ∨ x > 2"; 3];
    let written = vec!["{x < -2, x > 2}"; 3];
    assert_eq!(shown(&s), solved);
    put_at(&mut s, 1, "l := {x < -2, x > 2}");
    assert_eq!(shown(&s), written);
    let mut opened = Session::new();
    opened.load_document(&s.to_document().unwrap()).unwrap();
    assert_eq!(shown(&opened), written);
    assert!(s.undo());
    assert_eq!(shown(&s), solved);
    let mut opened = Session::new();
    opened.load_document(&s.to_document().unwrap()).unwrap();
    assert_eq!(shown(&opened), solved);
    assert!(opened.cas_delete(1));
    assert!(shown(&opened).iter().all(|r| !r.contains('∨')), "{:?}", shown(&opened));
}

/// Koordinaten som ikke flyttes, beholder det skrevne tallet når et punkt flyttes loddrett eller
/// vannrett, og med null forskyvning (#255).
#[test]
fn a_coordinate_that_stands_still_keeps_its_number() {
    let long = "1.00000000000000001";
    let start = format!("P := ({long}, 0.12345678901234567)");
    let mut s = ten_digits();
    run(&mut s, &format!("{start} ;; Q := ({long}, 3) ;; t := Linjestykke(P, Q)"));
    let point = |s: &Session, row: usize| s.cas_rows()[row - 1].input.clone();
    let (p, t) = (id(&s, "P"), id(&s, "t"));
    assert!(s.nudge_point(p, [0.0, 0.0, 0.0], 0.01));
    assert!(s.drag_object(p, 0.0, 0.0, 1));
    assert_eq!(point(&s, 1), start);
    // Loddrett, vannrett tilbake igjen, og begge veier.
    assert!(s.nudge_point(p, [0.0, 1.0, 0.0], 0.01));
    assert_eq!(point(&s, 1), format!("P := ({long}, 1.12)"));
    assert!(s.undo());
    assert_eq!(point(&s, 1), start);
    assert!(s.nudge_point(p, [1.0, 0.0, 0.0], 0.01));
    assert_eq!(point(&s, 1), "P := (2, 0.12345678901234567)");
    assert!(s.undo());
    // Hele linjestykket flyttes med begge endepunktene.
    assert!(s.drag_object(t, 0.0, 2.0, 2) && s.drag_object(t, 0.0, 1.0, 2));
    assert_eq!(point(&s, 2), format!("Q := ({long}, 4)"));
    assert!(point(&s, 1).starts_with(&format!("P := ({long}, 1.12345678901234")));
    let mut opened = Session::new();
    opened.load_document(&s.to_document().unwrap()).unwrap();
    assert_eq!(point(&opened, 2), format!("Q := ({long}, 4)"));
    let q = id(&opened, "Q");
    assert!(opened.move_point(q, 1.0, 0.0, 0.01, None));
    assert_eq!(point(&opened, 2), format!("Q := ({long}, 0)"));
    assert!(opened.move_point(q, 0.0, 0.0, 0.01, None));
    assert_eq!(point(&opened, 2), "Q := (0, 0)");
}

/// Det samme i rommet.
#[test]
fn a_coordinate_in_space_that_stands_still_keeps_its_number() {
    let mut s = ten_digits_on(SurfaceKind::Space);
    run(&mut s, "P := (1.00000000000000001, 0.12345678901234567, 2)");
    let p = id(&s, "P");
    let shown = |s: &Session| s.cas_rows()[0].input.clone();
    assert!(s.nudge_point(p, [0.0, 0.0, 1.0], 0.01));
    assert_eq!(shown(&s), "P := (1.00000000000000001, 0.12345678901234567, 3)");
    assert!(s.nudge_point(p, [0.0, 1.0, 0.0], 0.01));
    assert_eq!(shown(&s), "P := (1.00000000000000001, 1.12, 3)");
    assert!(s.undo() && s.undo());
    assert_eq!(shown(&s), "P := (1.00000000000000001, 0.12345678901234567, 2)");
}

/// Et tall i et felt regnes eksakt, både skrevet i feltet og hentet fra en rad (#255).
#[test]
fn a_field_reads_the_whole_number() {
    let mut s = ten_digits();
    put(&mut s, "a := 10^16 + 0.5 - 10^16");
    let probability = |p: &str| {
        let params = [("n", "10"), ("p", p)].map(|(k, v)| (k.to_owned(), v.to_owned()));
        let settings = Settings {
            distribution: "binomial".into(),
            params: BTreeMap::from([("binomial".into(), BTreeMap::from(params))]),
            mode: Mode::Left,
            b: "5".into(),
            ..Settings::default()
        };
        s.probability(&settings, None).result.map(|r| r.probability)
    };
    let half = probability("0.5");
    assert!(half.is_some());
    assert_eq!(probability("a"), half);
    assert_eq!(probability("10^16 + 0.5 - 10^16"), half);
    assert_eq!(probability("10^16 + 2 - 10^16"), None);
}

/// En sammenligning med en fordeling er sann eller usann, ikke 1 eller 0, og avgjøres med brøken når
/// den finnes (#267).
#[test]
fn a_comparison_with_a_distribution_is_a_truth() {
    check(&[
        ("Normalfordeling(0, 1, 1) > 0.5", "≈ true"),
        ("0.5 < Normalfordeling(0, 1, 1)", "≈ true"),
        ("2*Normalfordeling(0, 1, 1) < 0.5", "≈ false"),
        ("0.1 < Normalfordeling(0, 1, 1) < 0.9", "≈ true"),
        ("Normalfordeling(0, 1, 1) > 0.5 og 1 < 0", "≈ false"),
        ("Normalfordeling(0, 1, 1) > Normalfordeling(0, 1, 2)", "≈ false"),
        ("Normalfordeling(0, 1, 1) > 0.5 ;; $1", "≈ true"),
        ("t := Normalfordeling(0, 1, 1) > 0.5 ;; t", "≈ true"),
        ("p := Normalfordeling(0, 1, 1) ;; 0.1 < p < 0.9", "≈ true"),
        // Likhet leses med sifrene som vises, ulikhet med alle.
        ("Normalfordeling(0, 1, 1) == 0.8413447461", "≈ true"),
        ("Normalfordeling(0, 1, 1) != 0.8413447461", "≈ false"),
        ("Normalfordeling(0, 1, 1) == 0.84", "≈ false"),
        ("Binomisk(60, 0.5, 59, sann) < 1", "≈ true"),
        ("1 - Binomisk(60, 0.5, 59, sann) > 0", "≈ true"),
        ("Binomisk(3, 1/3, 1) == 4/9", "true"),
        ("Binomisk(3, 1/3, 1) > 4/9", "false"),
        ("f(p) := Binomisk(3, p, 1) ;; f(1/3) == 4/9", "true"),
        ("Normalfordeling(0, -1, 1) > 0.5", "prob.sigmaPositive"),
    ]);
}

/// Hvert delutsagn avgjøres med tallene det selv bygger på: fordelingen i det ene runder ikke av
/// tallene i det andre.
#[test]
fn an_exact_part_of_a_statement_is_decided_exactly() {
    let p = "p := Normalfordeling(0, 1, 1)";
    let exact = "1/3 == 0.3333333333";
    check(&[
        (&format!("Normalfordeling(0, 1, 1) > 0 og {exact}"), "≈ false"),
        (&format!("{p} ;; p > 0 og {exact}"), "≈ false"),
        (&format!("{p} ;; $1 > 0 og {exact}"), "≈ false"),
        (&format!("{p} ;; p > 0.9 eller {exact}"), "≈ false"),
        (&format!("{p} ;; p > 0.5 eller {exact}"), "≈ true"),
        (&format!("{p} ;; t := (p > 0 og {exact}) ;; t"), "≈ false"),
        (&format!("n := Numerisk(1/3) ;; n > 0 og {exact}"), "≈ false"),
        ("n := Numerisk(1/3) ;; n == 1/3 og 1/3 != 0.3333333333", "≈ true"),
    ]);
}

/// Et tilnærmet tall sammenlignes likt skrevet inn, gjennom et navn og gjennom `$n`.
#[test]
fn an_approximate_number_compares_the_same_through_names() {
    for (value, comparisons) in [
        (
            "Normalfordeling(0, 1, 1)",
            vec![
                ("< 0.8413447461", "≈ true"),
                (">= 0.8413447461", "≈ false"),
                ("== 0.8413447461", "≈ true"),
            ],
        ),
        ("Normalfordeling(0, 1, 8)", vec![("< 1", "≈ true"), ("== 1", "≈ true")]),
        (
            "Integral(sin(x^2); x, 0, 1)",
            vec![("<= 0.3102683017", "≈ false"), ("== 0.3102683017", "≈ true")],
        ),
        ("Numerisk(1/3)", vec![("< 1/3", "≈ false"), ("== 1/3", "≈ true")]),
    ] {
        for (comparison, answer) in comparisons {
            check(&[
                (&format!("{value} {comparison}"), answer),
                (&format!("p := {value} ;; p {comparison}"), answer),
                (&format!("p = {value} ;; p {comparison}"), answer),
                (&format!("{value} ;; $1 {comparison}"), answer),
                (&format!("p := {value} ;; q := p + 0 ;; q {comparison}"), answer),
                (&format!("p := {value} ;; t := p {comparison} ;; t"), answer),
                (&format!("p := {value} ;; p {comparison} ;; $2"), answer),
            ]);
        }
    }
}

/// `nCr(n, 2)` er et polynom i `n`, så likningen løses eksakt i de hele tallene (#267).
#[test]
fn equations_with_counting_are_solved_exactly() {
    check(&[
        ("Løs(nCr(n, 2) = n*(n-1)/2; n)", "cas.holdsWhereCounted"),
        ("Løs(nPr(n, 2) = n^2 - n; n)", "cas.holdsWhereCounted"),
        ("Løs(nCr(n, 2) = n*(n-1)/2 + 1; n)", "= {}"),
        ("Løs(nCr(n, 2) = 10; n)", "n = 5"),
        ("Løs(nCr(n, 2) = 11; n)", "= {}"),
        ("Løs(nCr(n, 2) = 0; n)", "n = 0 ∨ n = 1"),
        ("Løs(nPr(n, 2) = 20; n)", "n = 5"),
        ("Løs(nCr(n + 1, 2) = 10; n)", "n = 4"),
        ("Løs(nCr(n, 2) = 2n; n)", "n = 0 ∨ n = 5"),
        ("Løs(nCr(n, 2) = 10, 0 <= n <= 4; n)", "= {}"),
        ("Løs(nCr(n, 2)/n = 2; n)", "n = 5"),
    ]);
}

/// Kravet om hele tall gjelder likningen slik den er skrevet, også når leddet med `nCr` forkortes
/// bort på veien, og for ulikheter, systemer og `gcd` (#271).
#[test]
fn cancelled_counting_still_needs_whole_numbers() {
    check(&[
        ("Løs(nCr(n, 2)/n = nCr(n, 2)/n; n)", "cas.holdsWhereCounted"),
        ("Løs(nCr(n, 2) = nCr(n, 2); n)", "cas.holdsWhereCounted"),
        ("Løs(nCr(n, 2)/n = (n - 1)/2; n)", "cas.holdsWhereCounted"),
        ("Løs(gcd(n, 2) = gcd(n, 2); n)", "cas.holdsWhereCounted"),
        ("Løs(nCr(n, 2) - nCr(n, 2) + n = 2.5; n)", "= {}"),
        ("Løs(nCr(n, 2) - nCr(n, 2) + n = 3; n)", "n = 3"),
        ("Løs(nCr(n, 2) - nCr(n, 2) + n = -3; n)", "= {}"),
        ("Løs(nCr(5, k) - nCr(5, k) + k = 1/2; k)", "= {}"),
        ("Løs(gcd(n, 2) - gcd(n, 2) + n = 2.5; n)", "= {}"),
        ("Løs(nCr(n/2, 2) + nCr(n, 2) = nCr(n/2, 2) + 10; n)", "= {}"),
        ("Løs(nCr(n, 2) - nCr(n, 2) + n = 2.5, m = n + 1; n, m)", "= {}"),
        ("Løs(nCr(n, 2) = 10 eller n = 2.5; n)", "n = 5 ∨ n = 2.5"),
        ("Løs(nCr(n, 2) = 10 og n > 0; n)", "n = 5"),
        ("Løs(nCr(n, 2) - nCr(n, 2) + n > 2.5; n)", "cas.countedSpan"),
        ("Løs(nCr(n, 2) >= nCr(n, 2); n)", "cas.countedSpan"),
        ("Løs(nCr(n, 2) - nCr(n, 2) + a*n = 2; n)", "cas.cannotSolve"),
        ("Løs(nCr(6, 2)*x = 30; x)", "x = 2"),
    ]);
}

/// En sannsynlighet flyttallet runder til 0 eller 1, er det ikke, og svaret står aldri som
/// eksakt (#271).
#[test]
fn a_probability_beyond_the_floats_is_not_zero_or_one() {
    check(&[
        ("Normalfordeling(0, 1, 40)", "≈ 1"),
        ("Normalfordeling(0, 1, 40) < 1", "≈ true"),
        ("Normalfordeling(0, 1, 40) >= 1", "≈ false"),
        ("1 - Normalfordeling(0, 1, 40) > 0", "≈ true"),
        ("2*Normalfordeling(0, 1, 40) < 2", "≈ true"),
        ("Normalfordeling(0, 1, -40)", "≈ 3.655893541*10^-350"),
        ("Normalfordeling(0, 1, -40) > 0", "≈ true"),
        ("Normalfordeling(0, 1, -40) == 0", "≈ false"),
        // Det minste flyttallet har bare to riktige sifre igjen her.
        ("Normalfordeling(0, 1, -38.3)", "≈ 3.064075416*10^-321"),
        ("Normalfordeling(0, 1, -38.4)", "≈ 6.601599854*10^-323"),
        ("p := Normalfordeling(0, 1, -40) ;; p > 0", "≈ true"),
        ("p := Normalfordeling(0, 1, 40) ;; 1 - p", "≈ 3.655893541*10^-350"),
        ("Normalfordeling(0, 1, 10^99)", "≈ 1"),
        ("Normalfordeling(0, 1, 10^99) < 1", "≈ true"),
        ("Normalfordeling(0, 1, -10^99)", "≈ 0"),
        ("Uniform(0, 1, 2)", "= 1"),
        ("Binomisk(5, 0.2, 5, sann)", "= 1"),
        ("Normalfordeling(0, 1, 0)", "= 0.5"),
    ]);
}

/// En sannsynlighet nærmere 0 eller 1 enn `10^-1000` har ingen sifre å regne med: den vises og
/// sammenlignes, men et svar som trenger sifrene, er en feil (#274).
#[test]
fn a_probability_without_digits_is_never_replaced_by_a_number() {
    let p = "p := Normalfordeling(0, 1, -80) ;; q := Normalfordeling(0, 1, -90) ;; ";
    let one = "p := Normalfordeling(0, 1, 80) ;; ";
    let named = |rows: &[(&str, &str)], before: &str| -> Vec<(String, String)> {
        rows.iter().map(|(row, said)| (format!("{before}{row}"), (*said).to_owned())).collect()
    };
    let mut cases = named(
        &[
            ("p/q", "prob.beyondDigits"),
            ("p - q", "≈ 0"),
            ("p - q > 0", "≈ true"),
            ("p > q", "≈ true"),
            ("p < q", "≈ false"),
            ("p == q", "≈ false"),
            ("p == p", "≈ true"),
            ("p - p", "= 0"),
            ("p/p", "= 1"),
            ("0*p", "= 0"),
            ("2p", "≈ 0"),
            ("r := 2p ;; r > p", "≈ true"),
            ("r := 2p ;; r/p", "= 2"),
            ("$1/$2", "prob.beyondDigits"),
            ("$1 > $2", "≈ true"),
            ("p + 1/2", "≈ 0.5"),
            ("p < 0.05", "≈ true"),
            ("p > 0 og q > 0", "≈ true"),
            ("t := p > 0 ;; t", "≈ true"),
            ("p*10^2000", "prob.beyondDigits"),
            ("1/p", "prob.beyondDigits"),
            ("ln(p)", "prob.beyondDigits"),
            ("Løs(x = p)", "prob.beyondDigits"),
            ("{p, 2}", "≈ {0, 2}"),
            ("Numerisk(p)", "≈ 0"),
            ("Numerisk(p/q)", "prob.beyondDigits"),
            ("Numerisk(p > 0)", "≈ true"),
            ("Numerisk(p > 0 og p >= 1)", "≈ false"),
            // Tallet ved siden av er også utenfor flyttallene (#277).
            ("p > 10^(-1500)", "≈ true"),
            ("10^(-1500) > p", "≈ false"),
            ("p < 10^(-1300)", "≈ true"),
            ("p > -10^(-1500)", "≈ true"),
            ("p > sqrt(2)*10^(-1500)", "≈ true"),
            ("p*10^(-1500) > 0", "≈ true"),
            ("p - 10^(-1500)", "prob.beyondDigits"),
        ],
        p,
    );
    cases.extend(named(
        &[
            ("1 - p", "≈ 0"),
            ("1 - p > 0", "≈ true"),
            ("p == 1", "≈ false"),
            ("p >= 1", "≈ false"),
            ("p^2", "≈ 1"),
            ("1 - p^10 > 0", "≈ true"),
            ("p < Normalfordeling(0, 1, 90)", "≈ true"),
            ("p < 1 - 10^(-1500)", "≈ true"),
            ("p > 1 - 10^(-1300)", "≈ true"),
            ("1 - p == Normalfordeling(0, 1, -80)", "prob.beyondDigits"),
        ],
        one,
    ));
    let cases: Vec<(&str, &str)> = cases.iter().map(|(a, b)| (a.as_str(), b.as_str())).collect();
    check(&cases);
    check(&[
        ("Normalfordeling(0, 1, -80)/Normalfordeling(0, 1, -90)", "prob.beyondDigits"),
        ("f(z) := Normalfordeling(0, 1, z) ;; f(-80)/f(-81)", "prob.beyondDigits"),
        ("f(z) := Normalfordeling(0, 1, z) ;; f(-80) > f(-81)", "≈ true"),
        ("Binomisk(10000, 0.5, 0)/Binomisk(10001, 0.5, 0)", "prob.beyondDigits"),
        ("Poisson(5000, 0) > Poisson(5001, 0)", "≈ true"),
        ("Normalfordeling(0, 1, -40) > Normalfordeling(0, 1, -80)", "≈ true"),
        // Flyttallet har ikke alle sifrene i et så stort tall.
        ("Normalfordeling(0, 1, 1)*10^5", "≈ 84134.47461"),
        ("Normalfordeling(0, 1, 1)*10^17", "≈ 84134474606854300.0"),
        ("Binomisk(10, 0.5, 3, sann)*10^15", "= 171875000000000"),
    ]);
}

/// Raden under følger når halen redigeres, slettes, hentes tilbake, lagres og åpnes.
#[test]
fn a_row_on_a_probability_without_digits_follows_it() {
    let mut host = setika_api::Host::new(None);
    let s = &mut host.session;
    run(s, "p := Normalfordeling(0, 1, -80) ;; q := Normalfordeling(0, 1, -90) ;; p/q ;; p > q");
    let shown = |s: &Session, i: usize| said(&to_value(&s.cas_rows()[i]).unwrap());
    let both = |s: &Session| (shown(s, 2), shown(s, 3));
    let far = ("prob.beyondDigits".to_owned(), "≈ true".to_owned());
    assert_eq!(both(s), far);
    put_at(s, 2, "q := Normalfordeling(0, 1, 0)");
    assert_eq!(both(s), ("≈ 0".to_owned(), "≈ false".to_owned()));
    put_at(s, 2, "q := 0");
    assert_ne!(shown(s, 2), "≈ 0");
    assert_eq!(shown(s, 3), "≈ true");
    assert!(s.undo());
    assert!(s.undo());
    assert_eq!(both(s), far);
    assert!(s.redo());
    assert_eq!(shown(s, 2), "≈ 0");
    assert!(s.undo());
    let path = std::env::temp_dir().join(format!("setika-haler-{}.set", std::process::id()));
    host.save_to(path.clone()).unwrap();
    let mut other = setika_api::Host::new(None);
    other.open(path.clone()).unwrap();
    std::fs::remove_file(&path).unwrap();
    assert_eq!(both(&other.session), far);
}

/// Løsningen av en ulikhet står likt på raden med navn og der navnet hentes (#271).
#[test]
fn a_named_solution_reads_like_the_fetched_one() {
    check(&[
        ("u := Løs(x^2 > 4)", "u: x < -2 ∨ x > 2"),
        ("u := Løs(x^2 > 4) ;; u", "x < -2 ∨ x > 2"),
        ("u := Løs(x^2 > 4) ;; v := u", "v: x < -2 ∨ x > 2"),
        ("u := Løs(x^2 < 4)", "u: -2 < x < 2"),
        ("u := Løs(x^2 < 4) ;; u", "-2 < x < 2"),
        ("u := {x > 2, x < -2}", "u = {x > 2, x < -2}"),
        ("u := Løs(x^2 = 4)", "u = {x = -2, x = 2}"),
        ("u := Løs(x^2 < -1)", "u = {}"),
    ]);
}

/// Koeffisienter som bare finnes avrundet, er tilnærmet også når alle sifrene vises, og tallene
/// sammenlignes slik de vises (#267).
#[test]
fn rounded_regressions_are_not_called_equal() {
    let mut s = Session::new();
    let mut settings = s.settings();
    settings.rounding =
        setika_doc::Rounding { mode: setika_doc::RoundingMode::Decimals, digits: 12 };
    s.set_settings(settings);
    let mut last = |rows: &str| {
        for i in (1..=s.cas_rows().len()).rev() {
            s.cas_delete(i);
        }
        run(&mut s, rows)
    };
    let thirds = "f := RegLin({(0, 1/3), (1, 11/6), (2, 10/3)})";
    assert_eq!(last(thirds), "f ≈ 1.5*x + 0.333333333333");
    assert_eq!(last(&format!("{thirds} ;; f")), "≈ 1.5*x + 0.333333333333");
    assert_eq!(last(&format!("{thirds} ;; f(1) == 11/6")), "≈ true");
    // Nøyaktig 0.6 og 0.1, også uten at linjen går gjennom punktene.
    let exact = "f := RegLin({(0, 0), (1, 1), (2, 1), (3, 2)})";
    assert_eq!(last(exact), "f = 0.6*x + 0.1");
    assert_eq!(last(&format!("{exact} ;; f(1)")), "= 0.7");
    assert_eq!(last(&format!("{exact} ;; f(1) == 0.7")), "true");
    assert_eq!(last("f := RegPoly({(0, 0), (1, 1), (2, 4)}; 2)"), "f = x^2");
    // R² er 27/28.
    let data = "{(1, 1), (2, 3), (3, 4)}";
    let r = format!("Forklaringsgrad({data}; RegLin({data}))");
    assert_eq!(last(&format!("{r} == 27/28")), "≈ true");
    assert_eq!(last(&format!("r := {r} ;; r == 27/28")), "≈ true");
    assert_eq!(last(&format!("{r} == 26/27")), "≈ false");
    assert_eq!(last("Numerisk(1/3) == 1/3"), "≈ true");
    assert_eq!(last("Numerisk(1/3; 3) == 1/3"), "≈ false");
}

/// En koeffisient som er rundet til 1, skrives ikke (#267).
#[test]
fn a_factor_rounded_to_one_is_left_out() {
    check(&[
        ("1.00000000001*x", "≈ x"),
        ("-1.00000000001*x", "≈ -x"),
        ("y = 1.00000000001x", "≈ l: y = x"),
        ("y = 2 - 1.00000000001x", "≈ l: y = 2 - x"),
        ("g := 1.00000000001x", "≈ g = x"),
        ("1.00000000001*2^x", "≈ 2^x"),
        ("x/1.00000000001", "≈ x"),
        ("2*1.00000000001*x", "≈ 2*x"),
        ("f(x) := 1.00000000001x ;; f(1) == 1", "false"),
        ("1.5*x", "= 1.5*x"),
    ]);
}

/// En linje der sifrene i punktene faller bort, er tilnærmet (#267).
#[test]
fn a_line_that_loses_digits_is_approximate() {
    check(&[
        ("Linje((0, 0), (1.0000000000001, 1))", "≈ l: y = x"),
        ("Linje((0, 0), (1.00000000001, 2))", "≈ l: y = 2x"),
        ("A := (1.0000000000001, 1) ;; Linje((0, 0), A)", "≈ l: y = x"),
        ("Linje((1.0000000000001, 0), (1.0000000000001, 1))", "≈ l: x = 1"),
        ("Midtnormal((0, 0), (1.0000000000001, 1))", "≈ l: y = -x + 1"),
        ("Linje((0, 0), (0.1, 0.3))", "l: y = 3x"),
        ("Linje((0, 0), (3, 1))", "l: y = x/3"),
        ("Linje((0, 0), (sqrt(2), 1))", "l: y = sqrt(2)*x/2"),
    ]);
}

/// Et navn for et navn er det samme utsagnet: det arver sannheten utsagnet alt har, gjennom flere
/// ledd, `$n` og `Numerisk`, og når rad 2 skrives om (#275).
#[test]
fn a_name_for_a_name_keeps_the_truth() {
    const P: &str = "p := Normalfordeling(0, 1, 1)";
    const EXACT: &str = "t := p > 0 og 1/3 == 0.3333333333";
    const DIGITS: &str = "t := p == 0.8413447461";
    for (statement, truth) in [(EXACT, "≈ false"), (DIGITS, "≈ true")] {
        for alias in ["t", "$2", "u := t ;; u", "u := t ;; v := u ;; v", "u := t ;; $3"] {
            check(&[(format!("{P} ;; {statement} ;; {alias}").as_str(), truth)]);
        }
        check(&[(format!("{P} ;; {statement} ;; u := $2 ;; v := u ;; v").as_str(), truth)]);
        check(&[(format!("{P} ;; {statement} ;; u := t ;; Numerisk(u)").as_str(), truth)]);
    }
    let mut s = ten_digits();
    assert_eq!(run(&mut s, &format!("{P} ;; {EXACT} ;; u := t ;; v := u ;; v")), "≈ false");
    let last = |s: &Session| said(&to_value(&s.cas_rows()[4]).unwrap());
    put_at(&mut s, 2, DIGITS);
    assert_eq!(last(&s), "≈ true");
    put_at(&mut s, 2, "t := 1/3 == 0.3333333333");
    assert_eq!(last(&s), "false");
    s.undo();
    s.undo();
    assert_eq!(last(&s), "≈ false");
    // Et navn for noe annet enn et utsagn er som før.
    check(&[
        ("a := 3 ;; b := a ;; b", "= 3"),
        ("a := 3 ;; b := a ;; b == 3", "true"),
        ("b := q ;; b", "= q"),
    ]);
}

/// #277: vilkåret i `Hvis` avgjøres med samme regel som sammenligningen i en egen rad, og svaret er
/// tilnærmet når den sier at to tall er like.
#[test]
fn a_condition_follows_the_comparison_in_its_own_row() {
    let p = "p := Normalfordeling(0, 1, 1) ;; ";
    let far = "p := Normalfordeling(0, 1, -80) ;; ";
    let cases: Vec<(String, &str)> = [
        (p, "Hvis(p == 0.8413447461, 1, 2)", "≈ 1"),
        (p, "Hvis(p != 0.8413447461, 1, 2)", "≈ 2"),
        (p, "Hvis(p == 0.84, 1, 2)", "= 2"),
        (p, "Hvis(p < 0.8413447461, 1, 2)", "= 1"),
        (p, "Hvis(p > 0.5, 1, 2)", "= 1"),
        (p, "Hvis(p == 0.8413447461 og p > 0, 1, 2)", "≈ 1"),
        (p, "Hvis(p < 0.5, 1, p == 0.8413447461, 2, 3)", "≈ 2"),
        (p, "Hvis(p == 0.8413447461, 1)", "≈ 1"),
        (p, "Hvis($1 == 0.8413447461, 1, 2)", "≈ 1"),
        (p, "t := p == 0.8413447461 ;; Hvis(t, 1, 2)", "≈ 1"),
        (p, "h := Hvis(p == 0.8413447461, 1, 2) ;; h + 1", "≈ 2"),
        (p, "f(x) := Hvis(p == 0.8413447461, x, 2x) ;; f(3)", "≈ 3"),
        (p, "3*Hvis(p == 0.8413447461, 1, 2)", "≈ 3"),
        ("", "Hvis(Normalfordeling(0, 1, 1) == 0.8413447461, 1, 2)", "≈ 1"),
        (far, "Hvis(p > 0, 1, 2)", "= 1"),
        (far, "Hvis(p == 0, 1/p, 3)", "= 3"),
        (far, "Hvis(p > 10^(-1500), 1, 2)", "= 1"),
        // Eksakte tall avgjøres som før.
        ("a := 0.5 ;; ", "Hvis(a == 1/2, 1, 2)", "= 1"),
        ("q := sqrt(2) ;; ", "Hvis(q == 1.414213562, 1, 2)", "= 2"),
    ]
    .into_iter()
    .map(|(above, row, said)| (format!("{above}{row}"), said))
    .collect();
    let cases: Vec<(&str, &str)> =
        cases.iter().map(|(rows, said)| (rows.as_str(), *said)).collect();
    check(&cases);
    // Grafen er den samme funksjonen som raden viser.
    let mut s = ten_digits();
    run(&mut s, &format!("{p}f(x) := Hvis(p == 0.8413447461, x, 2x)"));
    let at = |s: &Session, call: &str| {
        s.construction().eval(&setika_expr::parse(call).unwrap()).expect("et tall")
    };
    assert_eq!(at(&s, "f(3)"), 3.0);
    // Figurene også, og når tallet i vilkåret skrives om.
    let circles = [(p, "p == 0.8413447461", 1.0), (p, "p == 0.84", 2.0), (far, "p > 0", 1.0)];
    for (above, test, radius) in circles {
        let direct = format!("{above}k: Sirkel((0, 0), Hvis({test}, 1, 2))");
        let named = format!("{above}h := Hvis({test}, 1, 2) ;; k: Sirkel((0, 0), h)");
        for rows in [direct, named] {
            let mut s = ten_digits();
            run(&mut s, &rows);
            assert_eq!(at(&s, "Radius(k)"), radius, "{rows}");
        }
    }
    let row = s.cas_rows().len();
    put_at(&mut s, row, "f(x) := Hvis(p == 0.84, x, 2x)");
    assert_eq!(at(&s, "f(3)"), 6.0);
    s.undo();
    assert_eq!(at(&s, "f(3)"), 3.0);
}

/// #277: `ErParallell` og `ErVinkelrett` avgjøres med tallene linjene er skrevet med, ikke med
/// flyttallene i figuren.
#[test]
fn parallel_lines_are_decided_by_the_numbers_as_written() {
    let near = "l: y = x/3 ;; m: y = 0.3333333333*x + 1 ;; ";
    let across = "l: y = x/3 ;; m: y = -3.0000000001*x ;; ";
    let through = "A := (sqrt(2), 1/7) ;; B := (2, 5/3) ;; l: Linje(A, B) ;; ";
    let cases = [
        format!("{near}ErParallell(l, m)"),
        format!("{across}ErVinkelrett(l, m)"),
        "ErParallell([1, 2], [1, 2.0000000001])".into(),
        "ErVinkelrett([1, 2], [-2.0000000001, 1])".into(),
        format!("{through}m: Normal(l, (4, 1)) ;; ErParallell(l, m)"),
        "l: x = 3 ;; m: y = 2 ;; ErParallell(l, m)".into(),
    ];
    for rows in &cases {
        check(&[(rows, "false")]);
    }
    let cases = [
        "l: y = x/3 ;; m: 3y = x + 1 ;; ErParallell(l, m)".into(),
        format!("{through}m: Parallell(l, (4, 1)) ;; ErParallell(l, m)"),
        format!("{through}m: Normal(l, (4, 1)) ;; ErVinkelrett(l, m)"),
        "l: x = 3 ;; m: y = 2 ;; ErVinkelrett(l, m)".into(),
        "u := [1, 2] ;; l: y = 2x ;; ErParallell(u, l)".into(),
    ];
    for rows in &cases {
        check(&[(rows, "true")]);
    }
    // Svaret følger linjen når den skrives om.
    let mut s = ten_digits();
    assert_eq!(run(&mut s, &format!("{near}ErParallell(l, m)")), "false");
    let last = |s: &Session| said(&to_value(&s.cas_rows()[2]).unwrap());
    put_at(&mut s, 2, "m: y = x/3 + 1");
    assert_eq!(last(&s), "true");
    s.undo();
    assert_eq!(last(&s), "false");
}

/// #278: et vilkår i `Hvis` leser parameteren og løpevariabelen som egne navn, også når navnet er
/// definert utenfor.
#[test]
fn a_condition_never_reads_an_outer_name_for_a_local_one() {
    let p = "p := Normalfordeling(0, 1, 1) ;; ";
    let f = format!("{p}f(p) := Hvis(p > 0, p, -p) ;; ");
    let cases = [
        (format!("{f}f(-2)"), "= 2"),
        (format!("{f}f({{-2, 0, 2}})"), "= {2, 0, 2}"),
        (format!("{f}Løs(f(p) = 2; p)"), "p = -2 ∨ p = 2"),
        (format!("{p}Bytt(Hvis(p > 0, 1, 2); p = -3)"), "= 2"),
        (format!("{p}Sum(Hvis(p > 2, p, 0); p, 1, 5)"), "= 12"),
        (format!("{p}Integral(Hvis(p > 2, 1, 0); p, 0, 5)"), "= 3"),
        (format!("{p}Løs(Hvis(p > 2, p, 0) = 3; p)"), "p = 3"),
    ];
    let cases: Vec<(&str, &str)> = cases.iter().map(|(rows, say)| (rows.as_str(), *say)).collect();
    check(&cases);
    // Også når navnet defineres, skrives om og slettes etterpå.
    let mut s = ten_digits();
    run(&mut s, "p := 1 ;; f(p) := Hvis(p > 0, p, -p) ;; f(-2)");
    let last = |s: &Session| said(&to_value(s.cas_rows().last().unwrap()).unwrap());
    put_at(&mut s, 1, "p := Normalfordeling(0, 1, 1)");
    assert_eq!(last(&s), "= 2");
    s.undo();
    assert_eq!(last(&s), "= 2");
}

/// #278: en verdi satt inn i en funksjon gir samme svar som sammenligningen i en egen rad, også i
/// figuren, og en fordeling rett i vilkåret er ikke hele tallinja.
#[test]
fn a_value_put_into_a_function_is_decided_like_the_comparison() {
    let p = "p := Normalfordeling(0, 1, 1) ;; ";
    let f = format!("{p}f(x) := Hvis(x == p, 1, 2) ;; ");
    let direct = "f(x) := Hvis(x == Normalfordeling(0, 1, 1), 1, 2) ;; ";
    let cases = [
        (format!("{p}0.8413447461 == p"), "≈ true"),
        (format!("{f}f(0.8413447461)"), "≈ 1"),
        (format!("{f}f(0.8413447461) + 1"), "≈ 2"),
        (format!("{f}f({{0.8413447461, 1}})"), "≈ {1, 2}"),
        (format!("{f}Bytt(f(x); x = 0.8413447461)"), "≈ 1"),
        (format!("{f}g(x) := f(x) + 1 ;; g(0.8413447461)"), "≈ 2"),
        (format!("{f}f(0.84)"), "= 2"),
        (format!("{f}f(0)"), "= 2"),
        (format!("{direct}f(3)"), "= 2"),
        (format!("{direct}f(0.8413447461)"), "≈ 1"),
    ];
    let cases: Vec<(&str, &str)> = cases.iter().map(|(rows, say)| (rows.as_str(), *say)).collect();
    check(&cases);
    let mut s = ten_digits();
    run(&mut s, &format!("{f}k: Sirkel((0, 0), f(0.8413447461))"));
    let radius = |s: &Session| {
        s.construction().eval(&setika_expr::parse("Radius(k)").unwrap()).expect("et tall")
    };
    assert_eq!(radius(&s), 1.0);
    put_at(&mut s, 3, "k: Sirkel((0, 0), f(0.84))");
    assert_eq!(radius(&s), 2.0);
}

/// #278: likningen til et kjeglesnitt er eksakt bare når tallene i definisjonen bekrefter den. Et
/// bilde av et kjeglesnitt (speilet, dreid, forskjøvet) har den eksakte likningen til originalen.
#[test]
fn the_equation_of_a_conic_is_exact_only_when_confirmed() {
    let near = "A := (0, 4.000000000001) ;; k := Ellipse((-3, 0), (3, 0), A) ;; ";
    let whole = "A := (0, 4) ;; k := Ellipse((-3, 0), (3, 0), A) ;; ";
    let conic = "q := Ellipse((-3, 0), (3, 0), 5) ;; ";
    let roots = "k := Ellipse((-sqrt(3), 0), (sqrt(3), 0), (0, 1)) ;; ";
    let cases = [
        (format!("{near}k"), "≈ x^2/25 + y^2/16 = 1"),
        (format!("{near}Løs(Bytt(k; x, 5); y)"), "y ≈ -2.26*10^-6 ∨ y ≈ 2.26*10^-6"),
        (format!("{whole}k"), "x^2/25 + y^2/16 = 1"),
        (format!("{whole}Løs(Bytt(k; x, 5); y)"), "y = 0"),
        (format!("{roots}Løs(Bytt(k; x, 2); y)"), "y = 0"),
        (format!("{conic}k := Speil(q, y = x) ;; Løs(Bytt(k; y, 5); x)"), "x = 0"),
        (format!("{conic}k := Forskyv(q, [1/3, 2]) ;; k"), "(x - 1/3)^2/25 + (y - 2)^2/16 = 1"),
        (format!("{conic}k := Roter(q, (0, 0), 90°) ;; k"), "x^2/16 + y^2/25 = 1"),
        // Vektoren mellom to punkter skrevet i kallet, og en vektor som selv er et bilde.
        (
            format!("{conic}u := Vektor((0, 0), (2, 1)) ;; k := Forskyv(q, u) ;; k"),
            "(x - 2)^2/25 + (y - 1)^2/16 = 1",
        ),
        (
            format!("{conic}u := [2, 1] ;; v := Speil(u, (1, 1)) ;; k := Forskyv(q, v) ;; k"),
            "(x + 2)^2/25 + (y + 1)^2/16 = 1",
        ),
        (
            format!("{conic}u := Vektor((0, 0), (2.000000000001, 1)) ;; k := Forskyv(q, u) ;; k"),
            "≈ (x - 2)^2/25 + (y - 1)^2/16 = 1",
        ),
    ];
    for (rows, expected) in &cases {
        let (shown, expected) = (run(&mut ten_digits(), rows), *expected);
        // Sifrene i en tilnærmet løsning følger innstillingen; her er det antallet som teller.
        match expected.contains("10^-6") {
            true => assert_eq!(shown.matches('≈').count(), 2, "{rows}: {shown}"),
            false => assert_eq!(shown, expected, "{rows}"),
        }
    }
}

/// #278: en dreid linje like under eller over parabelen berører den ikke.
#[test]
fn a_moved_line_beside_a_curve_does_not_touch_it() {
    let moved = |y: &str| {
        format!("f(x) := x^2 ;; l: y = {y} ;; A := (0, {y}) ;; m := Roter(l, A, atan(0)) ;; ")
    };
    let under = format!("{}Skjæring(f, m)", moved("-1/10^13"));
    let touching = format!("{}Skjæring(f, m)", moved("0"));
    check(&[(&under, "row.noCrossing"), (&touching, "B = (0, 0)")]);
    let over = run(&mut ten_digits(), &format!("{}Skjæring(f, m)", moved("1/10^13")));
    assert!(over.contains("B ") && over.contains("C "), "{over}");
    let mut s = ten_digits();
    run(&mut s, &touching);
    let last = |s: &Session| said(&to_value(s.cas_rows().last().unwrap()).unwrap());
    put_at(&mut s, 2, "l: y = -1");
    put_at(&mut s, 3, "A := (0, -1)");
    assert_eq!(last(&s), "row.noCrossing");
}

/// #278: `$n` står for uttrykket slik det er skrevet når forkortingen tok bort et krav. Raden viser
/// det samme som før.
#[test]
fn a_fetched_answer_keeps_the_conditions_it_was_written_with() {
    check(&[
        ("x/x + x", "= x + 1"),
        ("x/x + x ;; $1", "= x + 1"),
        ("x/x + x ;; Løs($1 = 1)", "= {}"),
        ("x/x + x ;; Løs($1 = 3)", "x = 2"),
        ("x/x + x ;; $1 + 1", "= x + 2"),
        ("x/x + x ;; Bytt($1; x = 0)", "cas.undefinedAt"),
        ("Forenkle(x/x + x) ;; Løs($1 = 1)", "= {}"),
        ("Faktoriser((x^2 - 1)/(x - 1)) ;; Løs($1 = 2)", "= {}"),
        ("x^2/x = 0 ;; Løs($1)", "= {}"),
        ("x^2/x = 2 ;; Løs($1)", "x = 2"),
        ("(x^2 - 1)/(x - 1) ;; f(x) := $1 ;; f(1)", "cas.undefinedAt"),
        ("sqrt(x)^2 ;; Løs($1 = -1)", "= {}"),
        ("x + x ;; Løs($1 = 0)", "x = 0"),
    ]);
    let mut s = ten_digits();
    run(&mut s, "x/x + x ;; Løs($1 = 1)");
    let last = |s: &Session| said(&to_value(&s.cas_rows()[1]).unwrap());
    put_at(&mut s, 1, "1 + x");
    assert_eq!(last(&s), "x = 0");
    s.undo();
    assert_eq!(last(&s), "= {}");
}

/// #280: en omskriving inne i et uttrykk tar ikke kravene med seg bort, verken gjennom `$n`, et navn,
/// en funksjon eller rett inn i `Løs`. Det raden viser, er det samme som før.
#[test]
fn a_rewrite_inside_an_expression_keeps_its_conditions() {
    check(&[
        ("Forenkle((x^2 - 1)/(x - 1)) + 1", "f(x) = x + 2"),
        ("Forenkle((x^2 - 1)/(x - 1)) + 1 ;; Løs($1 = 3)", "= {}"),
        ("Forenkle((x^2 - 1)/(x - 1)) + 1 ;; Løs($1 = 4)", "x = 2"),
        ("Faktoriser(x^2 - 1)/(x - 1) ;; Løs($1 = 2)", "= {}"),
        ("u := Forenkle((x^2 - 1)/(x - 1)) + 1", "u = x + 2"),
        ("u := Forenkle((x^2 - 1)/(x - 1)) + 1 ;; Løs(u = 3)", "= {}"),
        ("u := (x^2 - 1)/(x - 1) ;; Forenkle(u) + 1 ;; Løs($2 = 3)", "= {}"),
        ("f(x) := Forenkle((x^2 - 1)/(x - 1)) ;; f(1)", "cas.undefinedAt"),
        ("f(x) := Utvid(x^2/x) + 1 ;; f(0)", "cas.undefinedAt"),
        ("f(x) := Utvid(x^2/x) + 1 ;; f(2)", "= 3"),
        ("f(x) := Hvis(x < 5, Forenkle(x^2/x) + 1, 7) ;; f(0)", "cas.undefinedAt"),
        ("f(x) := Forenkle(sqrt(x)^2) + 1 ;; Løs(f(x) = 0)", "= {}"),
        ("Løs(Forenkle((x^2 - 1)/(x - 1)) = 2)", "= {}"),
        ("Løs(Forenkle((x^2 - 4)/(x - 2)) > 0)", "-2 < x < 2 ∨ x > 2"),
        ("Bytt(Forenkle((x^2 - 1)/(x - 1)); x = 1)", "cas.undefinedAt"),
        ("Høyreside(y = Forenkle(x^2/x)) ;; Løs($1 = 0)", "= {}"),
        ("Deriver(x^3) + x/x ;; Løs($1 = 1)", "= {}"),
        // Formen eleven ba om, står når ingen krav er i fare.
        ("Bytt(Faktoriser(x^2 - 1); x = a)", "= (a - 1)*(a + 1)"),
        ("Høyreside(Faktoriser(y = x^2 - 1))", "= (x - 1)*(x + 1)"),
        ("Løs(Faktoriser(x^2 - 5x + 6) = 0)", "x = 2 ∨ x = 3"),
    ]);
}

/// #278: vektorer, linjer og plan avgjøres med tallene slik de er skrevet, også når typene er
/// blandet, i rommet og når argumentet er skrevet rett inn. Nullvektoren har ingen retning.
#[test]
fn directions_of_every_kind_are_decided_by_the_numbers_as_written() {
    let u = "u := [1, 2] ;; ";
    let cases = [
        (format!("{u}l: y = 2.0000000001x ;; ErParallell(u, l)"), "false"),
        (format!("{u}l: y = 2x ;; ErParallell(l, u)"), "true"),
        ("l: y = 2x ;; ErParallell([1, 2], l)".into(), "true"),
        ("l: y = 2x ;; ErParallell([1, 2.0000000001], l)".into(), "false"),
        ("v := [1, -0.5000000001] ;; l: y = 2x ;; ErVinkelrett(v, l)".into(), "false"),
        ("v := [1, -1/2] ;; l: y = 2x ;; ErVinkelrett(v, l)".into(), "true"),
        ("l: y = sin(30°)x ;; ErParallell([2, 1], l)".into(), "true"),
        ("l: y = 2x ;; m := Roter(l, (0, 0), 90°) ;; ErVinkelrett(l, m)".into(), "true"),
        ("u := [0, 0] ;; l: y = 2x ;; ErParallell(u, l)".into(), "cas.usage"),
        // Midt i et regnestykke og i et vilkår.
        (format!("{u}l: y = 2.0000000001x ;; 1 + ErParallell(u, l)"), "= 1"),
        (format!("{u}l: y = 2x ;; Hvis(ErParallell(u, l), 5, 6)"), "= 5"),
    ];
    let cases: Vec<(&str, &str)> = cases.iter().map(|(rows, say)| (rows.as_str(), *say)).collect();
    check(&cases);
    let line = "l := Linje((0, 0, 0), [1, 2, 3]) ;; ";
    let plane = "p: x + y + z = 1 ;; ";
    let on = "m := Linje((1, 0, 0), ";
    let cases = [
        (format!("{line}{on}[1, 2, 3.0000000001]) ;; ErParallell(l, m)"), "false"),
        (format!("{line}{on}[2, 4, 6]) ;; ErParallell(l, m)"), "true"),
        (format!("{line}ErParallell([1, 2, 3.0000000001], l)"), "false"),
        (format!("{plane}ErParallell(p, x + y + 1.0000000001z = 2)"), "false"),
        (format!("{plane}ErParallell(p, 2x + 2y + 2z = 7)"), "true"),
        (format!("{plane}{on}[1, -1, 0.0000000001]) ;; ErParallell(p, m)"), "false"),
        (format!("{plane}{on}[1, 1, 1]) ;; ErVinkelrett(p, m)"), "true"),
        (format!("{plane}{on}[1, 1, 1.0000000001]) ;; ErVinkelrett(p, m)"), "false"),
    ];
    check_in_space(&cases);
    let mut s = ten_digits();
    run(&mut s, "a := 2 ;; u := [1, 2] ;; l: y = a*x ;; ErParallell(u, l)");
    let last = |s: &Session| said(&to_value(s.cas_rows().last().unwrap()).unwrap());
    assert_eq!(last(&s), "true");
    put_at(&mut s, 1, "a := 2.0000000001");
    assert_eq!(last(&s), "false");
    s.undo();
    assert_eq!(last(&s), "true");
    put_at(&mut s, 2, "u := [0, 0]");
    assert_eq!(last(&s), "cas.usage");
}

/// [`check`] på 3D-flaten.
fn check_in_space(cases: &[(String, &str)]) {
    for (rows, expected) in cases {
        assert_eq!(run(&mut ten_digits_on(SurfaceKind::Space), rows), *expected, "{rows}");
    }
}

/// #278: er retningene bare kjent som avrundede tall, sier raden at det ikke kan avgjøres, uten når
/// svaret følger av hvordan figurene er laget.
#[test]
fn directions_known_only_as_rounded_numbers_are_not_guessed() {
    let measured = "f(x) := ln(x) + x^2 ;; g(x) := 3 - x ;; P := Skjæring(f, g) ;; O := (0, 0) ;; \
                    l := Linje(O, P) ;; m := Parallell(l, (1, 5)) ;; ";
    let cases = [
        (format!("{measured}ErParallell(l, m)"), "≈ true"),
        (format!("{measured}n := Normal(l, (1, 5)) ;; ErVinkelrett(m, n)"), "≈ true"),
        (format!("{measured}ErParallell(l, [1, 2])"), "≈ false"),
        (format!("{measured}w := [x(P), y(P)] ;; ErParallell(l, w)"), "geo.predicateRounded"),
        (
            "u := [Normalfordeling(0, 1, 1), 1] ;; l: y = x/Normalfordeling(0, 1, 1) ;; \
             ErParallell(u, l)"
                .into(),
            "geo.predicateRounded",
        ),
    ];
    let cases: Vec<(&str, &str)> = cases.iter().map(|(rows, say)| (rows.as_str(), *say)).collect();
    check(&cases);
}

/// #278: figurer som nesten faller sammen, gjør det ikke. Er de bare kjent som avrundede tall, avgjør
/// måten de er laget på, og ellers sier raden at det ikke kan avgjøres.
#[test]
fn figures_coincide_only_when_the_numbers_as_written_say_so() {
    let line = "l: y = x ;; ";
    let circle = "k: x^2 + y^2 = 4 ;; ";
    let conic = "k: x^2/4 + y^2 = 1 ;; ";
    let measured = "f(x) := ln(x) + x^2 ;; g(x) := 3 - x ;; P := Skjæring(f, g) ;; O := (0, 0) ;; \
                    l := Linje(O, P) ;; ";
    let (same, apart, close) = ("row.coincide", "row.noCrossing", "space.crossingTooClose");
    let cases = [
        (format!("{line}m: 2y = 2x ;; Skjæring(l, m)"), same),
        (format!("{line}m: y = x + 0.0000000001 ;; Skjæring(l, m)"), apart),
        (format!("{line}Skjæring(l, y = x + 1/10^13)"), apart),
        ("l: y = sqrt(2)x ;; m: sqrt(2)y = 2x ;; Skjæring(l, m)".into(), same),
        (format!("{circle}m := Sirkel((0, 0), 2) ;; Skjæring(k, m)"), same),
        (format!("{circle}m := Sirkel((0, 0), 2.0000000001) ;; Skjæring(k, m)"), apart),
        (format!("{conic}m: x^2 + 4y^2 = 4 ;; Skjæring(k, m)"), same),
        (format!("{conic}m: x^2 + 4y^2 = 4.0000000001 ;; Skjæring(k, m)"), apart),
        (format!("{conic}m: (x - 0.0000000001)^2/4 + y^2 = 1 ;; Skjæring(k, m)"), close),
        (format!("{conic}m: x^2/4 + (y - 7)^2 = 1 ;; Skjæring(k, m)"), apart),
        (format!("{measured}m := Parallell(l, P) ;; Skjæring(l, m)"), same),
        (format!("{measured}m := Parallell(l, (1, 5)) ;; Skjæring(l, m)"), apart),
        (format!("{measured}M := Midtpunkt(O, P) ;; m := Linje(O, M) ;; Skjæring(l, m)"), same),
        (format!("{measured}Q := (x(P), y(P)) ;; m := Linje(O, Q) ;; Skjæring(l, m)"), close),
    ];
    let cases: Vec<(&str, &str)> = cases.iter().map(|(rows, say)| (rows.as_str(), *say)).collect();
    check(&cases);
    let plane = "p: x + y + z = 1 ;; ";
    let line = "l := Linje((0, 0, 0), [1, 2, 3]) ;; ";
    let ball = "k := Kule((0, 0, 0), 1) ;; ";
    let cases = [
        (format!("{plane}q: 3x + 3y + 3z = 3.0000000001 ;; Skjæring(p, q)"), apart),
        (format!("{plane}q: 3x + 3y + 3z = 3 ;; Skjæring(p, q)"), same),
        (format!("{plane}Skjæring(p, 2x + 2y + 2z = 2)"), same),
        (format!("{plane}Skjæring(p, 2x + 2y + 2z = 2, 3x + 3y + 3z = 3)"), same),
        (format!("{plane}m := Linje((1, 0, 0), [1, -1, 0]) ;; Skjæring(p, m)"), same),
        (format!("{plane}m := Linje((1, 0, 1/10^10), [1, -1, 0]) ;; Skjæring(p, m)"), apart),
        (format!("{line}m := Linje((1, 2, 3), [2, 4, 6]) ;; Skjæring(l, m)"), same),
        (format!("{line}m := Linje((1, 2, 3.0000000001), [1, 2, 3]) ;; Skjæring(l, m)"), apart),
        (format!("{ball}m: x^2 + y^2 + z^2 = 1 ;; Skjæring(k, m)"), same),
        (format!("{ball}m := Kule((0, 0, 0), 1.0000000001) ;; Skjæring(k, m)"), apart),
        (format!("{ball}m := Kule((2.0000000001, 0, 0), 1) ;; Skjæring(k, m)"), apart),
        (format!("{ball}m := Kule((2, 0, 0), 1) ;; Skjæring(k, m)"), "space.twoSpheres"),
        (format!("{ball}m := Kule((1/2, 0, 0), 1) ;; Skjæring(k, m)"), "space.twoSpheres"),
        (format!("{ball}m := Kule((5, 0, 0), 1) ;; Skjæring(k, m)"), apart),
    ];
    check_in_space(&cases);
    let mut s = ten_digits();
    run(&mut s, "l: y = x ;; m: y = x + 0.0000000001 ;; Skjæring(l, m)");
    let last = |s: &Session| said(&to_value(s.cas_rows().last().unwrap()).unwrap());
    put_at(&mut s, 2, "m: y = x + 0");
    assert_eq!(last(&s), same);
    s.undo();
    assert_eq!(last(&s), apart);
}

/// #278: ligger punktet bare nesten på grafen, er tangenten tilnærmet, og en brøk er ikke avrundet.
#[test]
fn a_point_beside_a_graph_gives_no_exact_tangent() {
    check(&[
        ("f(x) := x^2 ;; Tangent((1, 1.0000000001), f)", "≈ l: y = 2*x - 1"),
        ("f(x) := x^2 ;; Tangent((1, 1 + 1/10^10), f)", "cas.noTangentFromPoint"),
        ("f(x) := x^2 ;; Tangent((1.5, 2.25), f)", "l: y = 3*x - 2.25"),
        ("f(x) := 1/x ;; Tangent((3, 1/3), f)", "l: y = 2/3 - x/9"),
        ("f(x) := e^x ;; P := (1, f(1)) ;; Tangent(P, f)", "l: y = e*x"),
    ]);
}

/// #280: raden og figuren er enige om punktet ligger på kurven, også når det har et navn, så
/// stigningstallet og skjæringen hører til linja raden viser.
#[test]
fn the_row_and_the_figure_agree_on_a_point_beside_the_curve() {
    let f = "f(x) := x^2 ;; P := (1, 1 - 1/10^10) ;; l := Tangent(P, f)";
    let k = "k := Sirkel((0, 0), 1) ;; P := ";
    let cases = [
        (format!("{f} ;; Stigning(l)"), "= 99999/50000 | ≈ 1.99998"),
        (
            format!("{f} ;; Skjæring(l, f)"),
            "A = (99999/100000, 9999800001/10000000000) | A ≈ (0.99999, 0.9999800001)",
        ),
        (f.replace(" - 1/", " + 1/"), "cas.noTangentFromPoint"),
        (f.replace("1 - 1/10^10", "0.9999999999"), "≈ l: y = 2*x - 1"),
        (f.replace("1 - 1/10^10", "1") + " ;; Stigning(l)", "= 2"),
        (format!("{k}(1 - 1/10^10, 0) ;; Tangent(P, k)"), "cas.noTangentFromPoint"),
        (format!("{k}(3/5, 4/5) ;; Tangent(P, k)"), "l: y = 5/4 - 3*x/4"),
        (format!("{k}(0.70710678, 0.70710678) ;; Tangent(P, k)"), "≈ l: y = 1.41421356 - x"),
    ];
    let cases: Vec<(&str, &str)> =
        cases.iter().map(|(rows, shown)| (rows.as_str(), *shown)).collect();
    check(&cases);
}

/// Et linjestykke på en linje har uendelig mange punkter felles med den. To linjestykker på samme
/// linje kan også møtes bare i et endepunkt, eller ikke i det hele tatt (#280).
#[test]
fn segments_on_the_same_line_share_a_stretch_an_end_or_nothing() {
    let (stretch, apart) = ("row.coincide", "row.noCrossing");
    let s = "s := Linjestykke((0, 0), (2, 2)) ;; ";
    let cases = [
        ("l: y = x ;; Skjæring(s, l)", stretch),
        ("l: y = x ;; Skjæring(l, s)", stretch),
        ("Skjæring(2y = 2x, s)", stretch),
        ("Skjæring(s, Linje((3, 3), (5, 5)))", stretch),
        ("Skjæring(s, Linjestykke((1, 1), (3, 3)))", stretch),
        ("Skjæring(Linjestykke((3, 3), (1, 1)), s)", stretch),
        ("Skjæring(s, Stråle((1, 1), (0, 0)))", stretch),
        ("Skjæring(s, Linjestykke((2, 2), (3, 3)))", "A = (2, 2)"),
        ("Skjæring(Linjestykke((3, 3), (2, 2)), s)", "A = (2, 2)"),
        ("Skjæring(s, Stråle((2, 2), (3, 3)))", "A = (2, 2)"),
        ("Skjæring(Stråle((0, 0), (-1, -1)), s)", "A = (0, 0)"),
        ("Skjæring(s, Linjestykke((2.1, 2.1), (3, 3)))", apart),
        ("Skjæring(s, Stråle((-1, -1), (-2, -2)))", apart),
        ("Skjæring(s, y = x + 1)", apart),
        ("Skjæring(s, Linjestykke((2 + 1/10^12, 2 + 1/10^12), (3, 3)))", apart),
        ("Skjæring(s, Linjestykke((2 - 1/10^12, 2 - 1/10^12), (3, 3)))", stretch),
        ("Skjæring(s, Forskyv(s, Vektor((0, 0), (2, 2))))", "A = (2, 2)"),
        ("Skjæring(s, Speil(s, (2, 2)))", "A = (2, 2)"),
    ];
    let cases: Vec<(String, &str)> =
        cases.into_iter().map(|(rows, shown)| (format!("{s}{rows}"), shown)).collect();
    let whole: Vec<(&str, &str)> =
        cases.iter().map(|(rows, shown)| (rows.as_str(), *shown)).collect();
    check(&whole);
    check(&[
        // Sidene i en mangekant og punktene de er laget av.
        (
            "A := (0, 0) ;; B := (4, 0) ;; T := Mangekant(A, B, (0, 3)) ;; Skjæring(Linjestykke(A, B), y = 0)",
            stretch,
        ),
        (
            "A := (0, 0) ;; B := (3, 1) ;; M := Midtpunkt(A, B) ;; Skjæring(Linjestykke(A, M), Linjestykke(M, B))",
            "C = (3/2, 1/2)",
        ),
        (
            "Skjæring(Linjestykke((0, 0), (1/3, 1/3)), Linjestykke((1/3, 1/3), (1, 1)))",
            "A = (1/3, 1/3)",
        ),
        (
            "A := (0, 0) ;; B := (3, 1) ;; l := Linjestykke(A, B) ;; C := PunktPå(l, 0.3) ;; Skjæring(Linjestykke(A, C), Linjestykke(C, B))",
            "D ≈ (0.9, 0.3)",
        ),
        (
            "A := (0, 0) ;; B := (3, 1) ;; l := Linjestykke(A, B) ;; C := PunktPå(l, 0.3) ;; Skjæring(Linjestykke(A, C), l)",
            stretch,
        ),
        // En graf på linjen til linjestykket.
        ("f(x) := x ;; Skjæring(f, Linjestykke((0, 0), (2, 2)))", "geo.graphsOverlap"),
        ("f(x) := x, 0 <= x <= 1 ;; Skjæring(f, Linjestykke((1, 1), (2, 2)))", "A = (1, 1)"),
        ("f(x) := x, x < 1 ;; Skjæring(f, Linjestykke((1, 1), (2, 2)))", apart),
        ("f(x) := x, 0 <= x <= 1 ;; Skjæring(f, Stråle((2, 2), (3, 3)))", apart),
        ("f(x) := abs(x) ;; Skjæring(Linjestykke((-2, -2), (0, 0)), f)", "A = (0, 0)"),
        ("f(x) := abs(x) ;; Skjæring(f, Linjestykke((-2, -2), (-1, -1)))", apart),
        ("f(x) := abs(x) ;; Skjæring(f, Linjestykke((-2, -2), (1, 1)))", "geo.graphsOverlap"),
    ]);
}

/// Et punkt er med bare når det ligger på begge figurene med tallene slik de er skrevet: i biten av
/// funksjonen som gjelder der, og på begge linjestykkene i alle koordinatene (#281).
#[test]
fn a_shared_end_lies_on_both_figures() {
    let (apart, overlap) = ("row.noCrossing", "geo.graphsOverlap");
    let f = "f(x) := x, x <= 1 ;; Skjæring(f, Linjestykke";
    let jump = "f(x) := Hvis(x < 1, x, 5) ;; Skjæring(f, Linjestykke";
    let corner = "f(x) := abs(x) ;; Skjæring(f, Linjestykke";
    let cases = [
        (format!("{jump}((1, 1), (6, 6)))"), "A = (5, 5)"),
        (format!("{jump}((6, 6), (1, 1)))"), "A = (5, 5)"),
        (format!("{jump}((1, 1), (4, 4)))"), apart),
        (format!("{jump}((1 - 1/10^12, 1 - 1/10^12), (4, 4)))"), overlap),
        ("Skjæring(Hvis(x < 1, x, 5), Linjestykke((1, 1), (6, 6)))".into(), "A = (5, 5)"),
        (format!("{f}((1, 1), (2, 2)))"), "A = (1, 1)"),
        (format!("{f}((1 - 1/10^12, 1 - 1/10^12), (2, 2)))"), overlap),
        (format!("{f}((1 + 1/10^12, 1 + 1/10^12), (2, 2)))"), apart),
        (
            "f(x) := x, x <= sqrt(2) ;; Skjæring(f, Linjestykke((sqrt(2), sqrt(2)), (2, 2)))"
                .into(),
            "A ≈ (1.414213562, 1.414213562)",
        ),
        (
            "f(x) := x, 0 <= x <= 1 ;; Skjæring(f, Linjestykke((1 + 1/10^12, 1 + 1/10^12), (2, 2)))".into(),
            apart,
        ),
        (
            "f(x) := x, 0 <= x <= 1 ;; Skjæring(f, Linjestykke((-2, -2), (1/10^12, 1/10^12)))".into(),
            overlap,
        ),
        ("f(x) := x, x <= 1 ;; g(x) := x, x >= 1 ;; Skjæring(f, g)".into(), "A ≈ (1, 1)"),
        ("f(x) := x, x <= 1 ;; g(x) := x, x >= 1 + 1/10^17 ;; Skjæring(f, g)".into(), apart),
        (format!("{corner}((-2, -2), (1/10^12, 1/10^12)))"), overlap),
        (format!("{corner}((-2, -2), (-1/10^12, -1/10^12)))"), apart),
        (
            "Skjæring(Linjestykke((0, 0), (1, 0)), Linjestykke((1, 1/10^12), (2, 1/10^12)))".into(),
            apart,
        ),
        ("Skjæring(Linjestykke((0, 0), (1, 0)), Linjestykke((1, 0), (2, 0)))".into(), "A = (1, 0)"),
        // En implisitt kurve som følger linjen bare på den ene siden.
        ("Skjæring(Linjestykke((-2, -2), (-1, -1)), abs(y) = x)".into(), apart),
        ("Skjæring(Linjestykke((-2, -2), (0, 0)), abs(y) = x)".into(), "A = (0, 0)"),
        ("Skjæring(Linjestykke((-2, -2), (2, 2)), abs(y) = x)".into(), overlap),
    ];
    let cases: Vec<(&str, &str)> =
        cases.iter().map(|(rows, shown)| (rows.as_str(), *shown)).collect();
    check(&cases);
}

/// Definisjonsmengden følger med når grensen er et navn (#281).
#[test]
fn a_named_bound_limits_the_crossings() {
    let f = "a := 1 ;; f(x) := x^2, x <= a ;; ";
    let cases = [
        ("Skjæring(f, y = 4)", "A = (-2, 4)"),
        ("Skjæring(f(x), y = 4)", "A = (-2, 4)"),
        ("Skjæring(f, x = 2)", "row.noCrossing"),
        ("Skjæring(f, x = 1)", "A = (1, 1)"),
        ("Skjæring(f, x + 1)", "A = (1/2 - sqrt(5)/2, 3/2 - sqrt(5)/2)"),
        ("g(x) := f(x) + 1 ;; Skjæring(g, y = 5)", "A = (-2, 5)"),
        ("g(x) := f(x) - 4 ;; Nullpunkt(g)", "A = (-2, 0)"),
        ("Sirkel((0, 0), f(1))", "c: x^2 + y^2 = 1"),
        ("Sirkel((0, 0), f(2))", "cas.undefined"),
    ];
    let cases: Vec<(String, &str)> =
        cases.into_iter().map(|(rows, shown)| (format!("{f}{rows}"), shown)).collect();
    let mut cases: Vec<(&str, &str)> =
        cases.iter().map(|(rows, shown)| (rows.as_str(), *shown)).collect();
    cases.extend([
        ("a := 3 ;; f(x) := x^2, x <= a ;; Skjæring(f, y = 4)", "A = (-2, 4) | B = (2, 4)"),
        ("a := 2 ;; f(x) := x^2, x < a ;; Skjæring(f, y = 4)", "A = (-2, 4)"),
        ("a := 0 ;; f(x) := x^2, x >= a ;; Skjæring(f, y = 0)", "A = (0, 0)"),
        (
            "a := 1 ;; f(x) := x, x <= a ;; Skjæring(f, Linjestykke((3, 3), (4, 4)))",
            "row.noCrossing",
        ),
        ("a := 1 ;; f(x) := x, x <= a ;; Skjæring(f, Linjestykke((1, 1), (4, 4)))", "A = (1, 1)"),
    ]);
    check(&cases);
}

/// En endret grense gir et nytt svar i radene under, og en slettet rad gir ikke punktet fra før.
#[test]
fn an_edited_bound_moves_the_crossings() {
    let mut s = ten_digits();
    let rows = "a := 1 ;; f(x) := x, x <= a ;; Skjæring(f, Linjestykke((1, 1), (4, 4)))";
    assert_eq!(run(&mut s, rows), "A = (1, 1)");
    let third = |s: &Session| said(&to_value(&s.cas_rows()[2]).unwrap());
    for (bound, shown) in
        [("a := 0", "row.noCrossing"), ("a := 2", "geo.graphsOverlap"), ("a := 1", "A = (1, 1)")]
    {
        put_at(&mut s, 1, bound);
        assert_eq!(third(&s), shown, "{bound}");
    }
}

/// En linje som er en del av kurven, har uendelig mange punkter felles med den (#281).
#[test]
fn a_line_that_is_part_of_a_conic() {
    let (stretch, two) = ("row.coincide", "A = (0, 0)");
    check(&[
        ("Skjæring(y = x, x^2 - y^2 = 0)", stretch),
        ("Skjæring(x^2 - y^2 = 0, y = x)", stretch),
        ("Skjæring(y = 2x, (y - 2x)*(x - 1) = 0)", stretch),
        ("Skjæring(x = 1, (y - 2x)*(x - 1) = 0)", stretch),
        ("Skjæring(y = x, (y - x)^2 = 0)", stretch),
        ("Skjæring(y = sqrt(2)*x, 2x^2 - y^2 = 0)", stretch),
        ("Skjæring(Linjestykke((0, 0), (1, 1)), x^2 - y^2 = 0)", stretch),
        ("Skjæring(Stråle((1, 1), (0, 0)), x^2 - y^2 = 0)", stretch),
        ("Skjæring(y = x, x^3 - y^3 = 0)", "geo.graphsOverlap"),
        ("Skjæring(y = 0, x^2 - y^2 = 0)", two),
        ("Skjæring(y = (1 + 1/10^12)*x, x^2 - y^2 = 0)", two),
        ("Skjæring(y = x + 1, x^2 - y^2 = 0)", "A = (-1/2, 1/2)"),
    ]);
}

/// Det samme i rommet, også med et linjestykke i et plan (#280).
#[test]
fn segments_on_the_same_line_in_space() {
    let (stretch, apart) = ("row.coincide", "row.noCrossing");
    let s = "Linjestykke((0, 0, 0), (1/3, 1, 2))";
    let cases = [
        (format!("Skjæring({s}, Linje((0, 0, 0), (1, 3, 6)))"), stretch),
        (format!("Skjæring(Linje((0, 0, 0), (1, 3, 6)), {s})"), stretch),
        (format!("Skjæring({s}, Linjestykke((1/6, 1/2, 1), (1, 3, 6)))"), stretch),
        (format!("Skjæring({s}, Linjestykke((1, 3, 6), (1/3, 1, 2)))"), "A = (1/3, 1, 2)"),
        (format!("Skjæring({s}, Linjestykke((2/3, 2, 4), (1, 3, 6)))"), apart),
        ("Skjæring(Linjestykke((0, 0, 0), (1, 1, 0)), z = 0)".into(), stretch),
        ("Skjæring(z = 0, Linjestykke((0, 0, 0), (1, 1, 0)))".into(), stretch),
        ("Skjæring(z = 0, Linjestykke((0, 0, 1), (1, 1, 1)))".into(), apart),
    ];
    let wrong: Vec<String> = cases
        .iter()
        .filter_map(|(row, expected)| {
            let mut s = ten_digits_on(SurfaceKind::Space);
            let shown = run(&mut s, row);
            (shown != *expected).then(|| format!("{row}\n  ventet {expected}\n  fikk   {shown}"))
        })
        .collect();
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// #281: et linjestykke med navn er lengden sin i regning. Punktet en kommando lager av det i rommet,
/// er likevel punktet, uten kallet med lengdene i, verken som svar eller som desimalform.
#[test]
fn a_point_from_a_named_segment_in_space() {
    let mut s = ten_digits_on(SurfaceKind::Space);
    run(&mut s, "s := Linjestykke((0, 0, 0), (3, 3, 0)) ;; t := Linjestykke((0, 2, 0), (2, 0, 0))");
    run(&mut s, "Skjæring(s, t) ;; Midtpunkt(s) ;; M := Midtpunkt(s) ;; Avstand(M, (0, 0, 0))");
    run(&mut s, "Avstand($4, (0, 0, 0)) ;; M + [1, 1, 1]");
    let shown = |s: &Session| {
        s.cas_rows()[2..].iter().map(|row| said(&to_value(row).unwrap())).collect::<Vec<_>>()
    };
    let middle = "(3/2, 3/2, 0)";
    let far = "= 3*sqrt(2)/2";
    let named = format!("B = {middle}");
    let expected = ["A = (1, 1, 0)", &named, middle, far, far, "C = (5/2, 5/2, 1)"];
    assert_eq!(shown(&s), expected);
    put_at(&mut s, 1, "s := Linjestykke((0, 0, 0), (1/2, 1/2, 0))");
    let after = shown(&s);
    assert_eq!(after[..3], ["row.noCrossing", "B = (1/4, 1/4, 0)", "(1/4, 1/4, 0)"]);
    put_at(&mut s, 1, "s := Linjestykke((0, 0, 0), (3, 3, 0))");
    assert_eq!(shown(&s), expected);
    // Punktene går med linjestykket, og målene som er igjen, har ikke noe gammelt svar.
    s.cas_delete(1);
    let left: Vec<_> = s.cas_rows()[1..].iter().map(|row| row.error.is_some()).collect();
    assert_eq!(left, [true, true]);
}

/// En linje to kurver har felles, er uendelig mange punkter, aldri et tilfeldig av dem (#282).
#[test]
fn a_line_in_two_curves_is_reported() {
    let shared = "row.coincide";
    check(&[
        ("Skjæring(x^2 - y^2 = 0, (y - x)*(x - 1) = 0)", shared),
        ("Skjæring((y - x)*(x - 1) = 0, x^2 - y^2 = 0)", shared),
        ("Skjæring((y - sqrt(2)*x)*(x - 1) = 0, y^2 - 2*x^2 = 0)", shared),
        ("Skjæring(y = 1, (y - 1)^2 = 0)", shared),
        ("Skjæring((x - 1)^2 = 0, (x - 1)*(y - 2) = 0)", shared),
        // Nesten samme linje er to.
        (
            "Skjæring((x - 1)*(y - 2) = 0, (x - 3)*(y + x) = 0)",
            "A = (-2, 2) | B = (1, -1) | C = (3, 2)",
        ),
        (
            "Skjæring(x^2 - y^2 = 0, (y - 2)*(x - 1) = 0)",
            "A = (-2, 2) | B = (1, -1) | C = (1, 1) | D = (2, 2)",
        ),
    ]);
}

/// Slutter linjestykket før kurven, møtes de ikke, uansett hvor nær det er (#282).
#[test]
fn an_end_beside_a_curve_is_decided_exactly() {
    let apart = "row.noCrossing";
    let graph = "f(x) := x^2 ;; Skjæring(f, Linjestykke((0, 1), (1/2, 1/4";
    check(&[
        (&format!("{graph} + 1/10^12)))"), apart),
        (&format!("{graph})))"), "A = (1/2, 1/4)"),
        (&format!("{graph} - 1/10^12)))"), "A ≈ (0.5, 0.25)"),
        (
            "Skjæring(Linjestykke((0, 1), (1/2, 1/4 + 1/10^12)), Linjestykke((0, 1/4), (1, 1/4)))",
            apart,
        ),
        ("Skjæring(x^2 + y^2 = 1, Linjestykke((2, 0), (1 + 1/10^12, 0)))", apart),
        ("Skjæring(x^2 + y^2 = 1, Linjestykke((2, 0), (1, 0)))", "A = (1, 0)"),
        ("f(x) := x^2 ;; Skjæring(f, Linjestykke((1, 5), (1, 1 + 1/10^12)))", apart),
        ("f(x) := x^2 ;; Skjæring(f, Linjestykke((1, 5), (1, 1)))", "A = (1, 1)"),
    ]);
}

/// En periodisk graf og et linjestykke møtes endelig mange ganger, og alle er med (#282).
#[test]
fn a_periodic_graph_meets_a_long_segment_everywhere() {
    check(&[
        ("Skjæring(abs(sin(x)), Linjestykke((0, 0), (pi, 0)))", "A = (0, 0) | B = (π, 0)"),
        (
            "Skjæring(sin(x), Linjestykke((0, 0), (4*pi, 0)))",
            "A = (0, 0) | B = (π, 0) | C = (2*π, 0) | D = (3*π, 0) | E = (4*π, 0)",
        ),
        (
            "Skjæring(sin(x), Linjestykke((4*pi, 0), (1, 0)))",
            "A = (π, 0) | B = (2*π, 0) | C = (3*π, 0) | D = (4*π, 0)",
        ),
    ]);
}
