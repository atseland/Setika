//! Låser utdata fra brøk- og heltallsskaleringen til det den regnet ut i api-laget (`conic.rs`)
//! før den flyttet. `fraction_snapshot.txt` er skrevet av den gamle koden.

use skolecas_num::fraction::{rational, scale_to_integers};

const DENOMINATOR: i64 = 10_000;
const EXACT: f64 = 1e-11;

#[test]
fn fractions_match_the_old_output() {
    let values = [
        0.0,
        1.0,
        -1.0,
        0.5,
        -0.75,
        1.0 / 3.0,
        2.0 / 3.0,
        0.333_333_333,
        0.1,
        0.1 + 0.2,
        1e-11,
        123.456,
        9999.0 / 10_000.0,
        1.0 / 10_001.0,
        std::f64::consts::PI,
        std::f64::consts::SQRT_2,
        1e12,
        1.5e12,
        f64::NAN,
        f64::INFINITY,
        -2.5e-12,
        7.000_000_000_001,
    ];
    let arrays: [[f64; 6]; 7] = [
        [1.0, 0.0, 1.0, 0.0, 0.0, -4.0],
        [0.25, 0.0, 0.5, 0.0, 0.0, -1.0],
        [2.0, 3.0, 4.0, 0.0, 0.0, -6.0],
        [0.5, 0.0, 1.0 / 3.0, 0.0, 0.0, -1.0],
        [1.0, 0.0, std::f64::consts::PI, 0.0, 0.0, 1.0],
        [0.0, 0.0, 0.0, 0.0, 0.0, 0.0],
        [0.0, 1e-14, 3.0, 0.0, 6.0, 9.0],
    ];
    let mut out = String::new();
    for v in values {
        out += &format!("rational {v:?} {:?}\n", rational(v, DENOMINATOR, EXACT));
    }
    for q in arrays {
        out += &format!("normalised {q:?} {:?}\n", scale_to_integers(q, DENOMINATOR, EXACT));
    }
    assert_eq!(out, include_str!("fraction_snapshot.txt"));
}
