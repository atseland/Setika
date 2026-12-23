//! Visningsrekkefølge: symboler utenfor inndata kommer etter, alfabetisk; uten rekkefølge er alt
//! alfabetisk som før.

use setika_cas::{simplify, with_display_order};
use setika_expr::{parse, to_text};

fn shown(question: &str, answer: &str) -> String {
    let question = parse(question).unwrap();
    let answer = parse(answer).unwrap();
    with_display_order(&question, || to_text(&simplify(&answer).unwrap()))
}

#[test]
fn symbols_outside_the_input_come_last_alphabetically() {
    assert_eq!(shown("q p", "d c p q"), "q*p*c*d");
}

#[test]
fn without_an_order_everything_is_alphabetical() {
    assert_eq!(shown("1", "q p"), "p*q");
}

#[test]
fn numbers_and_constants_come_before_symbols() {
    assert_eq!(shown("r", "2 r π"), "2*π*r");
}

#[test]
fn the_order_is_restored_after_the_call() {
    assert_eq!(shown("q p", "q p"), "q*p");
    assert_eq!(shown("1", "q p"), "p*q");
}

/// #96: i et produkt står variabelen bak bokstavkoeffisientene, også når eleven skrev variabelen
/// først i raden: `b x^2 + c x` vises ikke som `x²b + xc`. Variabler er parameterne i en
/// definisjon og koordinatene x, y og z; seg imellom står de som skrevet.
#[test]
fn the_variable_comes_after_the_coefficients_in_a_product() {
    assert_eq!(
        shown("q(x) := a x^3 + b x^2 + c x + d", "a x^3 + b x^2 + c x + d"),
        "a*x^3 + b*x^2 + c*x + d"
    );
    assert_eq!(shown("k(x) := 2x^2 + b x", "2x^2 + b x"), "2*x^2 + b*x");
    assert_eq!(shown("b x^2 + c x", "b x^2 + c x"), "b*x^2 + c*x");
    assert_eq!(shown("f(t) := t^2 + k t", "t^2 + k t"), "t^2 + k*t");
    assert_eq!(shown("x y", "x y"), "x*y");
    assert_eq!(shown("y x", "y x"), "y*x");
    assert_eq!(shown("t a", "t a"), "t*a");
}
