//! E85 (1): kravene et uttrykk stiller slik det er skrevet, som svaret ikke lenger viser.

use setika_expr::{parse, to_text};

fn lost(written: &str, answer: &str, domain: Option<&str>) -> Vec<String> {
    let domain = domain.map(|d| parse(d).unwrap());
    setika_cas::lost_conditions(&parse(written).unwrap(), &parse(answer).unwrap(), domain.as_ref())
        .iter()
        .map(to_text)
        .collect()
}

#[test]
fn simplifying_away_a_requirement_is_reported() {
    assert_eq!(lost("sqrt(x)^2", "x", None), ["x >= 0"]);
    assert_eq!(lost("e^(ln(x))", "x", None), ["x > 0"]);
    assert_eq!(lost("x/x", "1", None), ["x != 0"]);
    assert_eq!(lost("(x^2 - 1)/(x - 1)", "x + 1", None), ["x != 1"]);
    assert_eq!(lost("sqrt(a)^2 + b/b", "a + 1", None), ["a >= 0", "b != 0"]);
}

#[test]
fn requirements_still_shown_or_always_true_are_not_lost() {
    // Kravet står fortsatt i svaret.
    assert!(lost("sqrt(x)", "sqrt(x)", None).is_empty());
    assert!(lost("2 ln(x)", "2 ln(x)", None).is_empty());
    assert!(lost("1/x + 1/x", "2/x", None).is_empty());
    assert!(lost("ln(x^2)", "2 ln(abs(x))", None).is_empty());
    // Kravet holder alltid.
    assert!(lost("sqrt(x^2 + 1)^2", "x^2 + 1", None).is_empty());
    // Ingen ukjente.
    assert!(lost("sqrt(2)^2", "2", None).is_empty());
    // En oppgitt definisjonsmengde gir kravet.
    assert!(lost("sqrt(x)^2", "x", Some("x > 0")).is_empty());
    assert_eq!(lost("x/x", "1", Some("x >= 0")), ["x != 0"]);
}

/// Kravet brytes bare i nullpunktet til nevneren, også utenfor små hele tall og kvarte tall.
#[test]
fn requirements_are_found_where_the_denominator_is_zero() {
    assert_eq!(lost("(x^2 - 25)/(x - 5)", "x + 5", None), ["x != 5"]);
    assert_eq!(lost("(3x - 1)/(3x - 1)", "1", None), ["x != 1/3"]);
    assert_eq!(lost("(x^2 - 2)/(x^2 - 2)", "1", None), ["x^2 - 2 != 0"]);
    // Oppgitt definisjonsmengde som utelukker nullpunktet.
    assert!(lost("(x^2 - 25)/(x - 5)", "x + 5", Some("x < 5")).is_empty());
    // Kravet `≥ 0` brytes like ved nullpunktet.
    assert_eq!(
        lost("sqrt((x - 10)(x - 11))^2", "(x - 10)(x - 11)", None),
        ["(x - 11)*(x - 10) >= 0"]
    );
}
