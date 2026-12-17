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
