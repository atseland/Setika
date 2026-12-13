//! Beta-review runde 1, gruppen R-CAS (docs/review/2026-12-13/beta/runde1/funn.md): det som
//! skjer i CAS-radene, ikke i motoren alene (tilleggslinjen med desimaltall, `Bytt` på en rad,
//! gradmodus).

use serde_json::{Value, to_value};
use skolecas_api::{CasMode, CasResult, Session};
use skolecas_doc::AngleUnit;

/// Radene kjørt i rekkefølge i én økt; linjene i svaret på den siste som `tegn verdi [vilkår]`,
/// eller feilkoden.
fn lines(rows: &[(&str, CasMode)], degrees: bool) -> Vec<String> {
    let mut session = Session::new();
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
    let numeric = lines(&[("(sin(π + 10^-16) - sin(π))/10^-16", CasMode::Numeric)], false);
    assert_eq!(numeric, ["ERR cas.unreliableDecimal"]);
}
