//! Beta-review runde 2, gruppen R2-CAS (e6019582:docs/review/2026-12-13/beta/runde2/funn.md): det som
//! skjer i CAS-radene, ikke i motoren alene (tegnet foran svaret, svar som brukes videre).

use serde_json::{Value, to_value};
use setika_api::{CasMode, CasResult};

/// Radene kjørt i rekkefølge i én økt; linjene i svaret på den siste som `tegn verdi`, eller
/// feilkoden.
fn lines(rows: &[(&str, CasMode)]) -> Vec<String> {
    let mut session = crate::common::ten_digits();
    let mut last = Value::Null;
    for (i, (text, mode)) in rows.iter().enumerate() {
        let CasResult::Ok { row } = session.cas_eval(i + 1, text, *mode) else {
            panic!("{text}: kunne ikke leses")
        };
        last = to_value(row).unwrap();
    }
    if let Some(code) = last["error"]["code"].as_str() {
        return vec![format!("ERR {code}")];
    }
    last["result"]
        .as_array()
        .unwrap()
        .iter()
        .map(|l| {
            format!("{} {}", l["sign"].as_str().unwrap(), l["value"]["text"].as_str().unwrap())
        })
        .collect()
}

fn exact(rows: &[&str]) -> Vec<String> {
    lines(&rows.iter().map(|r| (*r, CasMode::Exact)).collect::<Vec<_>>())
}

fn first(rows: &[&str]) -> String {
    exact(rows).remove(0)
}

/// L2-C-4: et avrundet svar som brukes videre, gir `≈` og ikke `=` i radene som bruker det.
#[test]
fn rounded_answers_stay_approximate() {
    let failures: Vec<String> = [
        (&["N := 8*10^9*1.01^100", "N/8"][..], "approx"),
        (&["N := 8*10^9*1.01^100", "N"][..], "approx"),
        (&["8*10^9*1.01^100", "$1/8"][..], "approx"),
        (&["Numerisk(2^64)", "2*$1"][..], "approx"),
        (&["Numerisk(2^60) + 1"][..], "approx"),
        (&["Numerisk(20!)", "$1 - 20!"][..], "approx"),
        // Uendret: et desimaltall som er eksakt, og regning uten avrunding.
        (&["a := 0.1", "3a"][..], "equals"),
        (&["a := 1.5", "a*2"][..], "equals"),
        // D45: raden viser et avrundet svar, men gir den eksakte verdien videre.
        (&["a := 1/3 + 0.5", "6a"][..], "equals"),
        (&["Numerisk(1/4)", "4*$1"][..], "equals"),
        (&["2^64", "$1 + 1"][..], "equals"),
    ]
    .iter()
    .filter_map(|(rows, sign)| {
        let got = first(rows);
        (!got.starts_with(sign))
            .then(|| format!("{rows:?}\n    ventet: {sign} …\n    fikk:   {got}"))
    })
    .collect();
    assert!(failures.is_empty(), "{} avvik:\n{}", failures.len(), failures.join("\n"));
}

/// E35 (1), (6) og (7), D45: et avrundet svar gis videre eksakt når det er regnet av eksakte tall,
/// og ellers med 15 gjeldende siffer, ikke med de ti som vises. Et heltall med sifre som ikke kan
/// stemme, står på standardform.
#[test]
fn rounded_answers_are_used_with_their_digits() {
    let failures: Vec<String> = [
        (&["N := 8*10^9*1.01^100", "N/8"][..], "approx 2704813829"),
        (&["N := 8*10^9*1.01^100", "N - 21638510640"][..], "approx -4.627791254"),
        (&["8*10^9*1.01^100", "$1/8"][..], "approx 2704813829"),
        (&["N := 8*10^9*1.01^100", "round(N)"][..], "equals 21638510635"),
        (&["N := 8*10^9*1.01^100", "N^2"][..], "approx 4.682251425*10^20"),
        (&["Numerisk(2/3*10^20; 15)", "$1"][..], "approx 6.666666667*10^19"),
    ]
    .iter()
    .filter_map(|(rows, want)| {
        let got = first(rows);
        (got != *want).then(|| format!("{rows:?}\n    ventet: {want}\n    fikk:   {got}"))
    })
    .collect();
    assert!(failures.is_empty(), "{} avvik:\n{}", failures.len(), failures.join("\n"));
}

/// L2-C-3: et stort heltall som er avrundet, skrives på standardform, ikke med nuller i stedet
/// for sifrene som er borte (`2^35 ≈ 34359738370`).
#[test]
fn rounded_whole_numbers_use_standard_form() {
    let n = CasMode::Numeric;
    let e = CasMode::Exact;
    let failures: Vec<String> = [
        (&[("2^35", n)][..], "approx 3.435973837*10^10"),
        (&[("12345678901", n)][..], "approx 1.23456789*10^10"),
        (&[("-2^40", n)][..], "approx -1.099511628*10^12"),
        (&[("Numerisk(Numerisk(2^40))", e)][..], "approx 1.099511628*10^12"),
        (&[("N := 8*10^9*1.01^100", e), ("N", e)][..], "approx 2.163851064*10^10"),
        (&[("Numerisk(2^40)", e), ("2*$1", e)][..], "approx 2.199023256*10^12"),
        (
            &[("N := 8*10^9*1.01^100", e), ("Løs(x^2 = N^2)", e)][..],
            "gives x ≈ -2.163851064*10^10 ∨ x ≈ 2.163851064*10^10",
        ),
        (&[("N := 8*10^9*1.01^100", e), ("{N, 2}", e)][..], "approx {2.163851064*10^10, 2}"),
        // Et eksakt heltall i en rad med desimaltall står som heltall.
        (&[("1.5*10^10", e)][..], "equals 15000000000"),
        // E33: avrundet til et tall med én gjeldende siffer.
        (&[("Numerisk(9999999999.7)", e)][..], "approx 1*10^10"),
        // Uendret: eksakte heltall og tall med plass til alle sifrene. Et eksakt tall som vises
        // som det er, har `=` også i numerisk modus (D374).
        (&[("Numerisk(10^12)", e)][..], "equals 1000000000000"),
        (&[("10^12", n)][..], "equals 1000000000000"),
        (&[("37!/30!", n)][..], "equals 51889178880"),
        (&[("1.5*12345678901234", e)][..], "equals 18518518351851"),
    ]
    .iter()
    .filter_map(|(rows, want)| {
        let got = lines(rows).remove(0);
        (got != *want).then(|| format!("{rows:?}\n    ventet: {want}\n    fikk:   {got}"))
    })
    .collect();
    assert!(failures.is_empty(), "{} avvik:\n{}", failures.len(), failures.join("\n"));
}

/// L2-C-7: et lite tall i svaret skrives med tierpotens under 10^-7, som i `format.rs`, ikke
/// med 18 nuller. Verdien motoren regner videre med, er den samme.
#[test]
fn small_answers_use_powers_of_ten() {
    let n = CasMode::Numeric;
    let e = CasMode::Exact;
    let failures: Vec<String> = [
        (&[("6.63*10^-34*3*10^8/(500*10^-9)", e)][..], "equals 3.978*10^-19"),
        (&[("1.6*10^-19", n)][..], "equals 1.6*10^-19"),
        (&[("1/3*10^-20", n)][..], "approx 3.333333333*10^-21"),
        (&[("-0.5*10^-8", e)][..], "equals -5*10^-9"),
        (&[("a := 2.5*10^-9", e), ("3a", e)][..], "equals 7.5*10^-9"),
        (&[("a := 2.5*10^-9", e), ("3a", e), ("$2*10^9", e)][..], "equals 7.5"),
        // Under det minste normale flyttallet regnes verdien med høy presisjon.
        (&[("exp(-745)", n)][..], "approx 2.82235073*10^-324"),
        // Grensen og tall som ikke er små, er uendret.
        (&[("0.0000001", e)][..], "equals 0.0000001"),
        (&[("0.25*0.5", e)][..], "equals 0.125"),
    ]
    .iter()
    .filter_map(|(rows, want)| {
        let got = lines(rows).remove(0);
        (got != *want).then(|| format!("{rows:?}\n    ventet: {want}\n    fikk:   {got}"))
    })
    .collect();
    assert!(failures.is_empty(), "{} avvik:\n{}", failures.len(), failures.join("\n"));
}

/// L2-C-6: `Bytt` med verdien betingelsen unntar, tar bort grenen uten å regne den ut.
#[test]
fn substitution_skips_excluded_branches() {
    let failures: Vec<String> = [
        (&["Løs(a x^2 + x = 0; x)", "Bytt($1; a=0)"][..], "gives x = 0"),
        (&["Løs(a x = 1; x)", "Bytt($1; a=0)"][..], "equals {}"),
        (&["Løs(a x = 1; x)", "Bytt($1; a=3)"][..], "gives x = 1/3"),
        (&["Løs(a x^2 + x = 0; x)", "Bytt($1; a=1)"][..], "gives x = 0 ∨ x = -1"),
        // Et løsningspar i et system blir ikke til to løsninger; vist som `Løs` viser et par.
        (&["Løs({a x + y = 1, x - y = 0}; x, y)", "Bytt($1; a=2)"][..], "gives x = 1/3, y = 1/3"),
        (&["Løs({a x + y = 1, x - y = 0}; x, y)", "Bytt($1; a=-1)"][..], "equals {}"),
    ]
    .iter()
    .filter_map(|(rows, want)| {
        let got = first(rows);
        (got != *want).then(|| format!("{rows:?}\n    ventet: {want}\n    fikk:   {got}"))
    })
    .collect();
    assert!(failures.is_empty(), "{} avvik:\n{}", failures.len(), failures.join("\n"));
}

/// L2-C-8: eksempelet i feilmeldingen viser radreferansen slik eleven skrev den.
#[test]
fn error_examples_show_row_references() {
    let mut session = crate::common::ten_digits();
    let CasResult::Ok { .. } = session.cas_eval(1, "Løs(x^2=a; x)", CasMode::Exact) else {
        panic!()
    };
    let result = to_value(session.cas_eval(2, "Bytt($1, a=4)", CasMode::Exact)).unwrap();
    let text = result.to_string();
    assert!(text.contains("Bytt($1; a = 4)") && !text.contains("Zref"), "{text}");
}

/// L2-C-4: også når radene spilles av etter en endring i en annen rad, beholdes `≈`.
#[test]
fn rounded_answers_stay_approximate_after_an_edit() {
    let mut session = crate::common::ten_digits();
    for (i, text) in ["N := 8*10^9*1.01^100", "a := 2", "N/8"].iter().enumerate() {
        let CasResult::Ok { .. } = session.cas_eval(i + 1, text, CasMode::Exact) else {
            panic!("{text}")
        };
    }
    let CasResult::Ok { .. } = session.cas_eval(2, "a := 3", CasMode::Exact) else { panic!() };
    let CasResult::Ok { row } = session.cas_eval(3, "N/8", CasMode::Exact) else { panic!() };
    let row = to_value(row).unwrap();
    assert_eq!(row["result"][0]["sign"], "approx", "{row}");
}

/// Rettingsrunde 1 (GPT-review av grenen): `Numerisk(…; sifre)` beholder sifrene eleven ba om
/// og rundes ikke av på nytt (V5); et eksakt heltall som ikke er avrundet, står som heltall
/// uansett hvordan det er skrevet (V6); et uttrykk som ikke er avrundet, får ikke `≈` (V8).
/// Et avrundet svar gir fortsatt `≈` videre (L2-C-4).
#[test]
fn numeric_keeps_what_was_asked() {
    let wanted = [
        (&["Numerisk(1/3; 15)"][..], "approx 0.333333333333333"),
        (&["Numerisk(2/3*10^20; 15)"][..], "approx 6.66666666666667*10^19"),
        (&["Numerisk(2/3; 12)"][..], "approx 0.666666666667"),
        (&["Numerisk(3*10^12)"][..], "equals 3000000000000"),
        (&["Numerisk(10^12)"][..], "equals 1000000000000"),
        (&["Numerisk(-3*10^12)"][..], "equals -3000000000000"),
        (&["Numerisk(9999999999.7)"][..], "approx 1*10^10"),
        (&["Numerisk(1/3; 15)", "3*$1"][..], "approx 1"),
        // E162: regnet videre i samme rad blir tallet en brøk, som skrives med desimaler.
        (&["Numerisk(1/3; 15) + 1"][..], "approx 1.333333333"),
        (&["2*Numerisk(pi; 12)"][..], "approx 6.283185307"),
        (&["Numerisk(sqrt(2)*x)"][..], "approx 1.414213562*x"),
        (&["Numerisk(sqrt(2)*x)", "2*$1"][..], "approx 2.828427124*x"),
    ];
    let not_approximate =
        [&["Numerisk(x + 1)"][..], &["Numerisk(x + 1)", "2*$1"], &["Numerisk(2x^2 - 1)"]];
    let failures: Vec<String> = wanted
        .iter()
        .filter_map(|(rows, want)| {
            let got = first(rows);
            (got != *want).then(|| format!("{rows:?}\n    ventet: {want}\n    fikk:   {got}"))
        })
        .chain(not_approximate.iter().filter_map(|rows| {
            let got = first(rows);
            got.starts_with("approx")
                .then(|| format!("{rows:?}\n    ventet: ikke ≈\n    fikk:   {got}"))
        }))
        .collect();
    assert!(failures.is_empty(), "{} avvik:\n{}", failures.len(), failures.join("\n"));
    // Også i numerisk modus står sifrene eleven ba om.
    let numeric = lines(&[("Numerisk(1/3; 15)", CasMode::Numeric)]);
    assert_eq!(numeric, ["approx 0.333333333333333"]);
}
