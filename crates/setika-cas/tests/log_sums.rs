//! Logaritmer med samme grunntall som til sammen er et brøktall, regnes ut (#262).

use setika_cas::simplify;
use setika_expr::{parse, to_text};

fn shown(input: &str) -> String {
    to_text(&simplify(&parse(input).expect(input)).expect(input))
}

#[test]
fn logs_that_add_up_to_a_number_are_worked_out() {
    for (input, expected) in [
        ("lg(5) + lg(20)", "2"),
        ("lg(4) + 2*lg(5)", "2"),
        ("lg(5)/2 + lg(20)/2", "1"),
        ("lg(2) + lg(5) - 1", "0"),
        ("lg(50) - lg(5)", "1"),
        ("ln(6) - ln(2) - ln(3)", "0"),
        ("ln(1/2) + ln(2)", "0"),
        ("log(6, 4) + log(6, 9)", "2"),
        ("log(4, 6) - log(4, 3)", "1/2"),
        ("x + lg(5) + lg(20)", "x + 2"),
        ("lg(5) + lg(20) + ln(2)", "2 + ln(2)"),
    ] {
        assert_eq!(shown(input), expected, "{input}");
    }
}

#[test]
fn other_logs_stay_as_written() {
    // Med en variabel i grunntallet er det ikke sikkert at logaritmen finnes.
    for input in [
        "log(x, 6) - log(x, 2) - log(x, 3)",
        "ln(2) + ln(3)",
        "lg(3) + lg(7)",
        "lg(20) + ln(5)",
        "lg(5) + 2*lg(20)",
    ] {
        assert_eq!(shown(input), input);
    }
}
