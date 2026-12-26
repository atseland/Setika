//! #184: en loddrett asymptote i en avgrenset definisjonsmengde er eksakt der polen er det, og
//! en pol som er en rot (`x = sqrt(2)`) finnes også der.

use setika_cas::{Mode, caveat, clear_approximation, eval_command, was_approximated};
use setika_expr::{parse, to_text};

fn asymptote(f: &str) -> (String, bool, bool) {
    let def = parse(&format!("f(x) := {f}")).unwrap_or_else(|e| panic!("{f}: {e}"));
    clear_approximation();
    let shown = match eval_command("Asymptote", &[def], Mode::Exact) {
        Ok(e) => to_text(&e),
        Err(e) => e.message().code.to_string(),
    };
    (shown, was_approximated(), caveat().searched)
}

#[test]
fn a_pole_inside_the_given_domain_is_exact() {
    for (f, want) in [
        ("(x - 1)/(x - 2), 0 <= x <= 5", "x = 2"),
        ("1/(x + 3), -5 <= x <= 0", "x = -3"),
        ("1/(x^2 - 2), 0 <= x <= 5", "x = sqrt(2)"),
        ("1/((x - 1)(x - 4)), 0 <= x <= 3", "x = 1"),
    ] {
        assert_eq!(asymptote(f), (format!("{{{want}}}"), false, false), "{f}");
    }
}
