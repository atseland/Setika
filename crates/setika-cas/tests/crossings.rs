//! `exact_crossings`: om og hvor en linje møter en kurve av høyst andre grad, der flyttall ikke
//! skiller en berøring fra et par punkter eller ingen (#7, #219).

use setika_cas::exact_crossings;
use setika_expr::parse;

#[track_caller]
fn crossings(a: &str, b: &str) -> Option<Vec<(f64, f64)>> {
    exact_crossings([&parse(a).unwrap(), &parse(b).unwrap()])
}

#[track_caller]
fn count(a: &str, b: &str) -> usize {
    crossings(a, b).unwrap_or_else(|| panic!("{a}, {b}")).len()
}

#[test]
fn a_long_decimal_decides_whether_the_line_meets_the_conic() {
    for (line, curve, expected) in [
        ("y - 1.0000000000000001", "x^2 + 4*y^2 - 4", 0),
        ("y - 1", "x^2 + 4*y^2 - 4", 1),
        ("y - 0.9999999999999999", "x^2 + 4*y^2 - 4", 2),
        ("y - 0.9999999999999999*x", "x^2 - y^2 - 1", 2),
        ("y - x", "x^2 - y^2 - 1", 0),
        ("y - x - 1", "x^2 - y^2 - 1", 1),
        ("y - x - 0.25", "x - y^2", 1),
        ("y - x - 0.2500000000000001", "x - y^2", 0),
        // Koeffisienter med rot: en berøring er fortsatt én.
        ("y - sqrt(5)", "x^2 + y^2 - 5", 1),
        ("y - sqrt(2)*x - sqrt(3)", "x^2 + y^2 - 1", 1),
        ("y - pi", "x^2 + y^2 - pi^2", 1),
        // To sirkler, to linjer.
        ("(x - 2)^2 + y^2 - 1", "x^2 + y^2 - 1", 1),
        ("(x - 2.0000000000000001)^2 + y^2 - 1", "x^2 + y^2 - 1", 0),
        ("x^2 + y^2 - 4", "x^2 + y^2 - 1", 0),
        ("y - x", "y - 0.9999999999999999*x - 1", 1),
        ("y - x", "y - x - 1", 0),
    ] {
        assert_eq!(count(line, curve), expected, "{line}, {curve}");
        assert_eq!(count(curve, line), expected, "{curve}, {line}");
    }
}

#[test]
fn the_points_have_all_their_digits() {
    let mut found = crossings("y - 0.9999999999999*x", "x^2 - y^2 - 1").unwrap();
    found.sort_by(|a, b| a.0.total_cmp(&b.0));
    // x = 1/sqrt(1 - m²) med 1 - m² = 2·10⁻¹³ - 10⁻²⁶.
    let want = 2_236_067.977_499_845_6;
    assert!((found[1].0 - want).abs() < 1e-8, "{found:?}");
    assert!((found[0].0 + want).abs() < 1e-8, "{found:?}");
    assert_eq!(crossings("y - x", "y - 0.9999999999999999*x - 1"), Some(vec![(1e16, 1e16)]));
}

#[test]
fn other_curves_have_no_answer() {
    for (a, b) in [
        ("y - x^3", "y - 1"),
        ("y - sin(x)", "y - 1"),
        ("x^2 + y^2 - 4", "x^2 + 4*y^2 - 4"),
        ("y - x", "2*y - 2*x"),
        ("x^2 - y^2", "y - x"),
        ("y - a", "x^2 + y^2 - 4"),
    ] {
        assert_eq!(crossings(a, b), None, "{a}, {b}");
    }
}
