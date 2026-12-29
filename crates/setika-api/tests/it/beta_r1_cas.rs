//! Beta-review runde 1, gruppen R-CAS (e6019582:docs/review/2026-12-13/beta/runde1/funn.md): det som
//! skjer i CAS-radene, ikke i motoren alene (tilleggslinjen med desimaltall, `Bytt` på en rad,
//! gradmodus).

use serde_json::{Value, to_value};
use setika_api::{CasMode, CasResult};
use setika_doc::AngleUnit;

/// Radene kjørt i rekkefølge i én økt; linjene i svaret på den siste som `tegn verdi [vilkår]`,
/// eller feilkoden.
fn lines(rows: &[(&str, CasMode)], degrees: bool) -> Vec<String> {
    let mut session = crate::common::ten_digits();
    if degrees {
        let mut settings = session.settings();
        settings.angle_unit = AngleUnit::Degrees;
        session.set_settings(settings);
    }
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
            let mut s =
                format!("{} {}", l["sign"].as_str().unwrap(), l["value"]["text"].as_str().unwrap());
            if let Some(c) = l["condition"]["text"].as_str() {
                s.push_str(&format!(" [{c}]"));
            }
            s
        })
        .collect()
}

fn exact(rows: &[&str]) -> Vec<String> {
    lines(&rows.iter().map(|r| (*r, CasMode::Exact)).collect::<Vec<_>>(), false)
}

/// L2-G-2: tilleggslinjen med desimaltall under et eksakt svar viser ikke et tall der
/// flyttallene har mistet sifrene.
#[test]
fn the_decimal_line_keeps_its_digits() {
    assert_eq!(
        exact(&["(1 + 10^-12)^(10^12)"]),
        ["equals (1000000000001/1000000000000)^1000000000000", "approx 2.718281828"]
    );
    let numeric = lines(&[("(1 + 10^-15)^(10^15)", CasMode::Numeric)], false);
    assert_eq!(numeric, ["approx 2.718281828"]);
    // Perioden er borte i flyttall, og `0.5^2000` er ikke 0.
    assert_eq!(exact(&["sin(10^30)"]), ["equals sin(1*10^30)"]);
    assert_eq!(exact(&["(1/2)^2000"]).last().unwrap(), "approx 8.709809816*10^-603");
    // Hele tall over 2^53 er utenfor flyttallene, ikke utenfor definisjonsmengden.
    assert_eq!(exact(&["gcd(10^18, 6)"]), ["equals 2"]);
    // Tallene i en matrise rundes som i en liste.
    assert_eq!(
        exact(&["Invers([[0.5, 1.5], [2, 3]])"]),
        ["approx [[-2, 1], [1.333333333, -0.3333333333]]"]
    );
    let numeric = lines(&[("(sin(π + 10^-16) - sin(π))/10^-16", CasMode::Numeric)], false);
    assert_eq!(numeric, ["ERR cas.unreliableDecimal"]);
}

/// L2-C-1: i en rad regnes `Sum(…)` ut før `Løs` får likningen, så antallet ledd må leses fra
/// raden slik den er skrevet.
#[test]
fn sum_equations_in_a_row_give_whole_counts() {
    assert_eq!(exact(&["Løs(Sum(2k; k, 1, n) = 110; n)"]), ["gives n = 10"]);
    assert_eq!(exact(&["Løs(GeometriskSum(2, 3, n) = 242)"]), ["gives n = 5"]);
    assert_eq!(exact(&["Løs(Sum(k; k, 1, n) >= 55; n)"]), ["gives n >= 10"]);
    assert_eq!(exact(&["Løs(AritmetiskLedd(3, 4, n) = 40)"]), ["ERR cas.countNotWhole"]);
    let numeric = lines(&[("Løs(Sum(2k; k, 1, n) = 110; n)", CasMode::Exact)], false);
    assert!(!numeric.iter().any(|l| l.contains("-11")), "{numeric:?}");
}

/// L2-C-3: i gradmodus får løsninger med `asin`/`acos`/`atan` en ≈-linje i grader, som i radianer.
#[test]
fn degree_solutions_get_a_decimal_line() {
    let degrees = |row: &str| lines(&[(row, CasMode::Exact)], true);
    assert_eq!(
        degrees("Løs(3sin(x) = 2, 0 <= x <= 360)"),
        ["gives x = asin(2/3) ∨ x = 180° - asin(2/3)", "gives x ≈ 41.8103149° ∨ x ≈ 138.1896851°"]
    );
    assert_eq!(
        degrees("Løs(tan(x) = 2, 0 <= x <= 360)"),
        ["gives x = atan(2) ∨ x = 180° + atan(2)", "gives x ≈ 63.43494882° ∨ x ≈ 243.4349488°"]
    );
    assert_eq!(
        degrees("Løs(sin(x) = 2/3, 0 <= x <= 90)"),
        ["gives x = asin(2/3)", "gives x ≈ 41.8103149°"]
    );
    // Uendret: eksakte vinkler trenger ingen ≈-linje.
    assert_eq!(degrees("Løs(2sin(x) = 1, 0 <= x <= 360)"), ["gives x = 30° ∨ x = 150°"]);
}

/// L2-G-4: grensene i en liste skal ikke ta bort gradtegnet.
#[test]
fn degree_bounds_in_a_list_keep_the_degree_sign() {
    let degrees = |row: &str| lines(&[(row, CasMode::Exact)], true);
    assert_eq!(degrees("Løs({sin(x) = 1/2, 0 <= x <= 180}; x)"), ["gives x = 30° ∨ x = 150°"]);
    // Et likningssystem uten vinkler får fortsatt ikke grader.
    assert_eq!(degrees("Løs({x + y = 3, x - y = 1}; x, y)"), ["gives x = 2, y = 1"]);
}

/// L2-C-8 (E33): `Arg` følger vinkelenheten som `atan`, også i et regnestykke.
#[test]
fn arg_follows_the_angle_unit() {
    let degrees = |row: &str| lines(&[(row, CasMode::Exact)], true);
    assert_eq!(degrees("Arg(1 + i)"), degrees("atan(1)"));
    assert_eq!(degrees("Arg(1 + i)"), ["equals 45°"]);
    assert_eq!(degrees("Arg(-1 - i)"), ["equals -135°"]);
    assert_eq!(degrees("2 Arg(sqrt(3) + i)"), ["equals 60°"]);
    assert_eq!(lines(&[("Arg(1 + i)", CasMode::Exact)], false), ["equals π/4"]);
}

/// E33: en invers vinkelfunksjon av sin egen funksjon med et tall gir vinkelen i hovedgrenen.
#[test]
fn an_inverse_of_its_own_function_gives_the_principal_angle() {
    let degrees = |row: &str| lines(&[(row, CasMode::Exact)], true);
    let radians = |row: &str| lines(&[(row, CasMode::Exact)], false);
    assert_eq!(degrees("asin(sin(40))"), ["equals 40°"]);
    assert_eq!(degrees("asin(sin(140))"), ["equals 40°"]);
    assert_eq!(degrees("acos(cos(-40))"), ["equals 40°"]);
    assert_eq!(degrees("atan(tan(200))"), ["equals 20°"]);
    assert_eq!(radians("asin(sin(2))"), ["equals π - 2"]);
    assert_eq!(radians("acos(cos(5))"), ["equals 2*π - 5"]);
    assert_eq!(radians("atan(tan(3))"), ["equals 3 - π"]);
    assert_eq!(radians("atan(tan(π/2))"), ["ERR cas.undefined"]);
}

/// E33 (L2-C-7): `e^(qπi)` med eksakte vinkelverdier regnes ut med Eulers formel.
#[test]
fn euler_gives_exact_values() {
    let radians = |row: &str| lines(&[(row, CasMode::Exact)], false);
    assert_eq!(radians("e^(iπ)"), ["equals -1"]);
    assert_eq!(radians("e^(iπ/2)"), ["equals i"]);
    assert_eq!(radians("e^(2πi)"), ["equals 1"]);
    assert_eq!(radians("e^(i x)"), ["equals e^(i*x)"]);
}

/// E64 (2): vinkler på 15° og 75° har eksakte verdier med røtter, i radianer og grader.
#[test]
fn fifteen_degrees_has_root_values() {
    let radians = |row: &str| lines(&[(row, CasMode::Exact)], false);
    let degrees = |row: &str| lines(&[(row, CasMode::Exact)], true);
    assert_eq!(radians("sin(π/12)"), ["equals sqrt(6)/4 - sqrt(2)/4"]);
    assert_eq!(radians("cos(π/12)"), ["equals sqrt(2)/4 + sqrt(6)/4"]);
    assert_eq!(radians("tan(π/12)"), ["equals 2 - sqrt(3)"]);
    assert_eq!(radians("tan(5π/12)"), ["equals 2 + sqrt(3)"]);
    assert_eq!(degrees("sin(15)"), ["equals sqrt(6)/4 - sqrt(2)/4"]);
    assert_eq!(degrees("cos(75)"), ["equals sqrt(6)/4 - sqrt(2)/4"]);
}

/// E64 (4): `Utvid` deler opp sin og cos av en sum også i gradmodus.
#[test]
fn expand_splits_angle_sums_in_degrees() {
    let degrees = |row: &str| lines(&[(row, CasMode::Exact)], true);
    assert_eq!(degrees("Utvid(sin(x + 30))"), ["equals cos(x)/2 + sqrt(3)*sin(x)/2"]);
    assert_eq!(degrees("Utvid(cos(x - 45))"), ["equals sqrt(2)*cos(x)/2 + sqrt(2)*sin(x)/2"]);
}
