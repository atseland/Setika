//! `Plan(likning)` er bare et plan når likningen er av første grad (E61 (9b)).

use setika_cas::space_measure;
use setika_expr::{Expr, parse};

fn distance(point: &str, plane: &str) -> Option<Expr> {
    space_measure("Avstand", &[parse(point).unwrap(), parse(plane).unwrap()]).unwrap()
}

#[test]
fn a_plane_from_an_equation_must_be_first_degree() {
    assert!(distance("(0, 0, 5)", "Plan(z = 1)").is_some());
    // Kulelikningen er ikke et plan; avstanden til kula (3) er ikke svaret.
    assert_eq!(distance("(0, 0, 5)", "Plan(x^2 + y^2 + z^2 = 4)"), None);
}

/// #83: avstanden fra et punkt med en bokstav til en linje i planet er forenklet, med faktoren
/// ut av absoluttverdien, så en definisjon `d(t) := Avstand((t, 3), m)` kan leses.
#[test]
fn a_distance_with_a_letter_is_simplified() {
    let shown = |point: &str, line: &str| {
        let found =
            space_measure("Avstand", &[parse(point).unwrap(), parse(line).unwrap()]).unwrap();
        setika_expr::to_text(&found.unwrap())
    };
    assert_eq!(shown("(t, 3)", "Linje((0, 2), (6, 0))"), "sqrt(10)*abs(t + 3)/10");
    assert_eq!(shown("(t, 3)", "y = 2 - x/3"), "sqrt(10)*abs(t + 3)/10");
    assert_eq!(shown("(t, 3)", "y = 2x + 1"), "2*sqrt(5)*abs(1 - t)/5");
    assert_eq!(shown("(1, 3)", "Linje((0, 2), (6, 0))"), "2*sqrt(10)/5");
}
