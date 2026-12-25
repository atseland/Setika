//! #48: en rad som feiler, eier ikke navnet. `m(x) := x = 3` er ingen funksjon av x, så `m` er
//! like udefinert under som et navn ingen rad har skrevet, og en ny rad kan definere `m`. Rettes
//! raden, eier den navnet igjen. Også etter redigering og sletting i samme økt.

use crate::common::ten_digits;
use setika_api::{CasMode, CasResult, Session};

/// Hver rad: svaret, eller `ERR <kode>`.
fn shown(s: &Session) -> Vec<String> {
    s.cas_rows()
        .into_iter()
        .map(|row| {
            let row = serde_json::to_value(row).unwrap();
            match row["error"]["code"].as_str() {
                Some(code) => format!("ERR {code}"),
                None => row["output"]["text"].as_str().unwrap_or("").to_owned(),
            }
        })
        .collect()
}

fn write(s: &mut Session, row: usize, text: &str) {
    let _ = s.cas_eval(row, text, CasMode::Exact);
}

/// Koden når raden ikke kan leses; da lagres den ikke.
fn unread(s: &mut Session, row: usize, text: &str) -> String {
    match s.cas_eval(row, text, CasMode::Exact) {
        CasResult::Error { error, .. } => {
            serde_json::to_value(error).unwrap()["code"].as_str().unwrap().to_owned()
        }
        CasResult::Ok { .. } => panic!("{text} ble lest"),
    }
}

#[test]
fn a_failed_row_does_not_own_its_name() {
    let mut s = ten_digits();
    write(&mut s, 1, "m(x) := x = 3");
    // Som et navn ingen rad har definert (D357).
    assert_eq!(unread(&mut ten_digits(), 1, "q(1)"), "parse.notAFunction");
    assert_eq!(unread(&mut s, 2, "m(1)"), "parse.notAFunction");

    // En ny rad definerer navnet.
    write(&mut s, 2, "m(x) := 2x");
    write(&mut s, 3, "m(1)");
    assert_eq!(shown(&s), ["ERR row.verticalLineEquation", "m(x) = 2*x", "2"]);

    // Rettes den første raden, eier den navnet igjen.
    write(&mut s, 1, "m(x) := x + 5");
    assert_eq!(shown(&s), ["m(x) = x + 5", "ERR cas.alreadyDefined", "6"]);

    // Feiler den igjen, går navnet tilbake til raden under.
    write(&mut s, 1, "m(x) := x = 3");
    assert_eq!(shown(&s), ["ERR row.verticalLineEquation", "m(x) = 2*x", "2"]);

    // Den feilede raden slettes: navnet står.
    assert!(s.cas_delete(1));
    assert_eq!(shown(&s), ["m(x) = 2*x", "2"]);

    // Eieren slettes: navnet er udefinert igjen.
    assert!(s.cas_delete(1));
    assert_eq!(shown(&s), ["ERR parse.notAFunction"]);
}

#[test]
fn a_failed_row_under_a_shown_owner_stays_out_of_the_graphics() {
    let mut s = ten_digits();
    write(&mut s, 1, "m(x) := 2x");
    write(&mut s, 2, "m(x) := x = 3");
    assert_eq!(shown(&s), ["m(x) = 2*x", "ERR row.verticalLineEquation"]);
    // Raden over endres til feil: raden under er nå bare feil på egen hånd.
    write(&mut s, 1, "m(x) := x = 4");
    assert_eq!(shown(&s), ["ERR row.verticalLineEquation", "ERR row.verticalLineEquation"]);
    write(&mut s, 3, "m(x) := 3x");
    write(&mut s, 4, "m(2)");
    assert_eq!(shown(&s)[2..], ["m(x) = 3*x", "6"]);
    let shown_objects = s.cas_rows().iter().filter(|r| r.object.is_some()).count();
    assert_eq!(shown_objects, 1, "bare m(x) := 3x har et objekt");
}
