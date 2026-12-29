//! Beta-review runde 3, gruppen R3-STATGEO (e6019582:docs/review/2026-12-13/beta/runde3/funn.md):
//! fordelinger regnet ut i CAS-svaret, og vinkelrader i vinkelenheten Standard.

use serde_json::{Value, to_value};
use setika_api::{CasMode, CasResult};
use setika_doc::AngleUnit;

/// Radene i én økt med vinkelenheten (`None`: Standard, slik et nytt dokument har det); hver rad
/// som `tegn verdi`, eller feilkoden.
fn rows(unit: Option<AngleUnit>, rows: &[&str]) -> Vec<String> {
    let mut session = crate::common::ten_digits();
    if let Some(unit) = unit {
        let mut settings = session.settings();
        settings.angle_unit = unit;
        session.set_settings(settings);
    }
    for (i, text) in rows.iter().enumerate() {
        let CasResult::Ok { .. } = session.cas_eval(i + 1, text, CasMode::Exact) else {
            panic!("{text}: kunne ikke leses")
        };
    }
    to_value(session.cas_rows())
        .unwrap()
        .as_array()
        .unwrap()
        .iter()
        .map(|row| {
            if let Some(code) = row["error"]["code"].as_str() {
                return format!("ERR {code}");
            }
            row["result"]
                .as_array()
                .unwrap()
                .iter()
                .map(|l: &Value| {
                    format!(
                        "{} {}",
                        l["sign"].as_str().unwrap(),
                        l["value"]["text"].as_str().unwrap()
                    )
                })
                .collect::<Vec<_>>()
                .join(" | ")
        })
        .collect()
}

fn last(unit: Option<AngleUnit>, texts: &[&str]) -> String {
    rows(unit, texts).pop().unwrap()
}

/// T2-G-1 og T4-G-1: en fordeling regnet ut i svaret beholder full presisjon til visningen. Med
/// `n` som variabel blir `1 − P(X ≤ 19)` ikke 0, og to måter å regne samme sannsynlighet på er
/// like. Et avrundet svar har `≈`.
#[test]
fn distributions_in_the_answer_keep_full_precision() {
    let radians = Some(AngleUnit::Radians);
    assert_eq!(
        last(radians, &["n:=20", "1-Binomisk(n,0.25,19,true)"]),
        "approx 9.094947018*10^-13"
    );
    assert_eq!(last(radians, &["1-Binomisk(20,0.25,19,true)"]), "approx 9.094947018*10^-13");
    // Under presisjonen til flyttall ved 1: `P(X > 16) = 0.1^17`, ikke 0.
    assert_eq!(last(radians, &["1-Binomisk(17,0.1,16,sann)"]), "equals 1*10^-17");
    assert_eq!(last(radians, &["1-Binomisk(17,0.1,15,sann)"]), "equals 1.54*10^-15");
    let sum = rows(
        radians,
        &["Sum(Binomisk(20,0.25,k,usann);k,0,4)", "Binomisk(20,0.25,4,sann)", "$1==$2"],
    );
    // Sjekken bruker avrundede svar og får `≈`, som andre rader som bygger på dem (L2-C-4).
    assert_eq!(sum, ["approx 0.4148415025", "approx 0.4148415025", "approx true"]);
    // Rader som bruker svaret, viser også ti sifre.
    let p = "approx 0.4148415025";
    assert_eq!(
        rows(radians, &["p:=Binomisk(20,0.25,4,sann)", "p", "$1", "{p,1-p}", "2*p"]),
        [
            "gives p ≈ 0.4148415025",
            p,
            p,
            "approx {0.4148415025, 0.5851584975}",
            "approx 0.8296830051"
        ]
    );
    assert_eq!(rows(radians, &["Sum(Binomisk(20,0.25,k,usann);k,0,4)", "$1"])[1], p);
    // Komplementene er også like.
    assert_eq!(
        last(
            radians,
            &["1-Sum(Binomisk(20,0.25,k,usann);k,0,4)", "1-Binomisk(20,0.25,4,sann)", "$1==$2"]
        ),
        "approx true"
    );
    // Et svar som er nøyaktig, har `=`.
    assert_eq!(last(radians, &["Binomisk(2,0.5,1,false)"]), "equals 0.5");
    assert_eq!(last(radians, &["n:=2", "Binomisk(n,0.5,1,false)"]), "equals 0.5");
    // E149: de inverse diskrete fordelingene gir et helt tall, som står med `=`.
    assert_eq!(last(radians, &["InversBinomisk(10, 0.5, 0.9)"]), "equals 7");
    assert_eq!(last(radians, &["InversPoisson(3, 0.95)"]), "equals 6");
    assert_eq!(last(radians, &["InversHypergeometrisk(20, 8, 5, 0.5)"]), "equals 2");
    assert!(last(radians, &["InversNormal(3, 1, 0.9)"]).starts_with("approx 4.28"));
}

/// T4-G-2: i gradmodus står motorens svar i radianer når fordelingen regnes ut; vinkelen regnes
/// ikke om til grader en gang til.
#[test]
fn distributions_with_angle_functions_of_variables_in_degrees() {
    let degrees = Some(AngleUnit::Degrees);
    let literal = last(degrees, &["Normal(10+5*sin(20),2,12,true)"]);
    assert!(literal.ends_with("0.5576246841"), "{literal}");
    assert_eq!(last(degrees, &["v:=20", "Normal(10+5*sin(v),2,12,true)"]), literal);
    // `asin` gir en vinkel: 30°, så P(X ≤ 30) = 0.5. Med tallet regnes vinkelen som flyttall og
    // kan få `≈`; med variabelen gir motoren 30 eksakt.
    for rows in [&["Normal(asin(0.5),5,30,true)"][..], &["w:=0.5", "Normal(asin(w),5,30,true)"]] {
        let got = last(degrees, rows);
        assert!(got.ends_with(" 0.5"), "{rows:?}: {got}");
    }
}

/// T2-C-2: med vinkelenheten Standard regnes det i radianer, men en vinkelrad vises i grader,
/// som vinkelen i figuren. Svaret radene under bruker, er fortsatt i radianer.
#[test]
fn angle_rows_read_in_degrees_in_standard() {
    let triangle = ["A=(0,0)", "B=(6,0)", "C=(2,3)", "D=(0,4)", "Vinkel(B,A,C)", "Vinkel(B,A,D)"];
    let mut texts = triangle.to_vec();
    texts.extend(["2*$6", "Vinkel((1,0),(0,1))"]);
    let standard = rows(None, &texts);
    assert_eq!(
        standard[4..],
        ["gives α ≈ 56.30993247°", "gives β = 90°", "equals π", "equals π/2"]
    );
    let degrees = rows(Some(AngleUnit::Degrees), &texts);
    assert_eq!(degrees[4..6], ["gives α ≈ 56.30993247°", "gives β = 90°"]);
    let radians = rows(Some(AngleUnit::Radians), &texts);
    assert_eq!(radians[4], "gives α = atan(3/2) | approx 0.9827937232");
    // E138 (e): vinkelen mellom to vektorer er også en målt vinkel og følger samme enhet.
    let vectors = ["u := Vektor((1, 2))", "v := Vektor((3, 1))", "Vinkel(u, v)"];
    assert_eq!(rows(None, &vectors)[2], "gives α = 45°");
    assert_eq!(rows(Some(AngleUnit::Degrees), &vectors)[2], "gives α = 45°");
    assert_eq!(rows(Some(AngleUnit::Radians), &vectors)[2], "gives α = π/4");
    // I rommet på samme måte.
    let mut s = crate::common::ten_digits();
    s.set_surface(setika_api::SurfaceKind::Space);
    for (i, text) in ["A:=(0,0,0)", "B:=(1,0,0)", "C:=(-1,1,0)", "Vinkel(B,A,C)"].iter().enumerate()
    {
        assert!(matches!(s.cas_eval(i + 1, text, CasMode::Exact), CasResult::Ok { .. }), "{text}");
    }
    let row = &to_value(s.cas_rows()).unwrap()[3]["result"][0];
    assert_eq!(row["value"]["text"], "α = 135°");
}
