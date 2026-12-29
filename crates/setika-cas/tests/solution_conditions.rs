//! Vilkårene i en likning eller et system står på svaret, og en mengde følger med inn i `Løs`.

use setika_cas::{Mode, eval_command};
use setika_expr::{Expr, parse};

fn shown(input: &str) -> String {
    let Expr::Call { name, args } = parse(input).unwrap() else { panic!("{input}") };
    eval_command(&name, &args, Mode::Exact)
        .map_or_else(|e| format!("!{}", e.message().code), |e| setika_cas::display_text(&e))
}

fn table(rows: &[(&str, &str)]) {
    let wrong: Vec<String> = rows
        .iter()
        .map(|(input, expected)| (input, expected, shown(input)))
        .filter(|(_, expected, got)| *expected != got)
        .map(|(input, expected, got)| format!("{input}\n  ventet: {expected}\n  fikk:   {got}"))
        .collect();
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

/// Et vilkår om en annen bokstav enn den ukjente løses ikke bort og gjøres ikke strengere.
#[test]
fn a_condition_on_another_letter_stays_on_the_answer() {
    table(&[
        // `ln(a)` krever `a > 0`, også der kvadratet aldri er negativt.
        ("Løs({x = a, ln(a)^2 >= 0}; x)", "{x = a når a > 0}"),
        ("Løs({x = 2, sin(a) > 0}; x)", "{x = 2 når sin(a) > 0}"),
        // `a = 0` er utelukket av systemet, så alle `x` er ingen løsning.
        ("Løs(a*x = 0, x > 0, a > 0; x)", "{}"),
    ]);
}

/// `Løs(uttrykk, vilkår)` er `Løs(uttrykk = 0, vilkår)`, som `Løs(uttrykk)` er `Løs(uttrykk = 0)`.
#[test]
fn an_expression_with_a_condition_is_set_equal_to_zero() {
    table(&[
        ("Løs(x^2 - 4)", "x = -2 ∨ x = 2"),
        ("Løs(x^2 - 4, x > 0)", "x = 2"),
        ("Løs({x^2 - 4, x > 0})", "x = 2"),
        ("Løs({x^2 - 4, x > 0}; x)", "x = 2"),
    ]);
}
