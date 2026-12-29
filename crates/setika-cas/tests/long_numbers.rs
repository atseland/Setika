//! Tall av lange summer regnes videre uten å ganges ut eller settes på felles brøkstrek (#230):
//! det ga tusenvis av ledd, flere sekunders venting eller `cas.tooLarge`.

use setika_cas::{decimalize, longest_chain, simplify};
use setika_expr::{parse, to_text};

fn exact(source: &str) -> String {
    to_text(&simplify(&parse(source).unwrap()).unwrap())
}

fn value(source: &str) -> f64 {
    let answer = simplify(&parse(source).unwrap()).unwrap();
    assert!(longest_chain(&answer) <= 100, "{source}: {} ledd", longest_chain(&answer));
    to_text(&decimalize(&answer, 15).unwrap()).parse().unwrap()
}

fn sum(n: i64, term: impl Fn(i64) -> String) -> String {
    (1..=n).map(term).collect::<Vec<_>>().join(" + ")
}

#[test]
fn long_sums_can_be_used_further() {
    let s = sum(60, |k| format!("e^(-({k}/30)^2)"));
    let v: f64 = (1..=60).map(|k| (-(f64::from(k) / 30.0).powi(2)).exp()).sum();
    for (source, expected) in [
        (format!("({s})^2"), v * v),
        (format!("({s})^3"), v.powi(3)),
        (format!("1/({s})"), 1.0 / v),
        (format!("({s})/({s} + 1)"), v / (v + 1.0)),
        (format!("({s} + 1)*({s} - 2)"), (v + 1.0) * (v - 2.0)),
    ] {
        let got = value(&source);
        assert!((got - expected).abs() < 1e-9 * expected.abs(), "{got} mot {expected}");
    }
}

/// Hvert ledd forenkles for seg, så leddene fortsatt kan trekkes sammen.
#[test]
fn a_long_sum_of_fractions_has_no_common_denominator() {
    assert_eq!(exact(&sum(99, |k| format!("1/(sqrt({k}) + sqrt({}))", k + 1))), "9");
    let expected: f64 = (1..=60).map(|k| 1.0 / (1.0 + f64::from(k).sqrt())).sum();
    let got = value(&sum(60, |k| format!("1/(1 + sqrt({k}))")));
    assert!((got - expected).abs() < 1e-9, "{got} mot {expected}");
}

/// En lang nevner som er 0, oppdages selv om leddene ikke trekkes sammen av seg selv.
#[test]
fn a_long_denominator_that_is_zero_is_undefined() {
    let powers = [1, 10, 45, 120, 210, 252, 210, 120, 45, 10, 1];
    let expanded: Vec<_> = powers.iter().enumerate().map(|(n, c)| format!("{c}*π^{n}")).collect();
    let source = format!("1/((1 + π)^10 - ({}))", expanded.join(" + "));
    assert!(simplify(&parse(&source).unwrap()).is_err());
}

/// Korte summer går opp i hverandre og ganges ut som før.
#[test]
fn short_sums_are_still_multiplied_out() {
    assert_eq!(exact("(1 + sqrt(5))^30*(1 - sqrt(5))^30"), "1152921504606846976");
    assert_eq!(exact("1/(1 + sqrt(2) + sqrt(3))"), "1/2 - sqrt(6)/4 + sqrt(2)/4");
    assert_eq!(exact("(sqrt(2) + sqrt(3))^4"), "49 + 20*sqrt(6)");
}
