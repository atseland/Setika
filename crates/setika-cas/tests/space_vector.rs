//! `Vektor(a, b, c)` med komponentene i kallet er vektoren `[a, b, c]`, som `Vektor((a, b, c))`
//! (#8 (d)).

use setika_cas::lower_vectors as lower;
use setika_expr::{parse, to_text};

fn lowered(input: &str) -> String {
    let expr = parse(input).unwrap_or_else(|e| panic!("{input}: {e}"));
    to_text(&lower(&expr).unwrap_or_else(|e| panic!("{input}: {}", e.message().code)))
}

#[test]
fn a_vector_written_with_three_numbers_is_the_vector() {
    let table = [
        ("Vektor(1, 2, 3)", "[1, 2, 3]"),
        ("Vektor(1/2, 2, -3)", "[1/2, 2, -3]"),
        ("2 * Vektor(1, 2, 3)", "[2*1, 2*2, 2*3]"),
        ("Vektor(1, 2, 3) + Vektor(1, 1, 1)", "[1 + 1, 2 + 1, 3 + 1]"),
    ];
    for (input, expected) in table {
        assert_eq!(lowered(input), expected, "{input}");
    }
}

#[test]
fn other_vector_calls_are_unchanged() {
    // To punkter: vektoren fra det ene til det andre; ett tallpar: vektoren fra origo.
    assert_eq!(lowered("Vektor((1, 2), (4, 6))"), "[4 - 1, 6 - 2]");
    // Med en liste blant komponentene er det ingen vektor å lage.
    assert_eq!(lowered("Vektor({1, 2}, 2, 3)"), "Vektor({1, 2}, 2, 3)");
}

/// #198: feilen sier at det er en vektor, ikke at det mangler et punkt.
#[test]
fn a_number_and_a_vector_cannot_be_added() {
    let code = |input: &str| lower(&parse(input).unwrap()).unwrap_err().message().code;
    for input in ["[1, 2] + 1", "1 + [1, 2]", "[1, 2, 3] - 1"] {
        assert_eq!(code(input), "geo.scalarPlusVector", "{input}");
    }
    assert_eq!(lowered("[1, 2] + [3, 4]"), "[1 + 3, 2 + 4]");
}
