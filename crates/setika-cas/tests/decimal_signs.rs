//! #92: tilnærmede svar med negative tallfaktorer: fortegnet flyttes ut i summen, og tallet står
//! foran i produktet, som i eksakte svar.

use setika_cas::{Mode, decimalize, eval_command};
use setika_expr::{Expr, parse, to_text};

fn derivative_in_decimals(input: &str) -> String {
    let expr = parse(input).unwrap_or_else(|e| panic!("{input}: {e}"));
    let Expr::Call { name, args } = expr else { panic!("ikke en kommando: {input}") };
    let exact = eval_command(&name, &args, Mode::Exact).unwrap();
    to_text(&decimalize(&exact, 4).unwrap())
}

#[test]
fn a_negative_approximate_coefficient_moves_its_sign_into_the_sum() {
    assert_eq!(derivative_in_decimals("Deriver(x - 2*0.6^x)"), "1 + 1.022*0.6^x");
    assert_eq!(
        derivative_in_decimals("Deriver(x*0.6^x - 3*0.6^x)"),
        "-0.5108*x*0.6^x + 2.532*0.6^x"
    );
    assert_eq!(derivative_in_decimals("Deriver(4*0.6^x)"), "-2.043*0.6^x");
    assert_eq!(derivative_in_decimals("Deriver(x - 2*0.5^x)"), "1.386*0.5^x + 1");
}

/// Minustegnet foran en faktor går inn i tallet foran: `e^(-x*0.2)` blir `e^(-0.2*x)`, ikke
/// `e^(0.2*-x)`.
#[test]
fn a_minus_in_front_of_a_factor_joins_the_number() {
    let shown = |text: &str| to_text(&decimalize(&parse(text).unwrap(), 4).unwrap());
    assert_eq!(shown("e^(-x/5)"), "e^(-0.2*x)");
    assert_eq!(shown("-x/5"), "-0.2*x");
    assert_eq!(shown("1 - x/5"), "1 - 0.2*x");
    // Uten et tall i produktet står minus som før, ikke som `-1*`.
    assert_eq!(shown("2.5*e^(-k*x)"), "2.5*e^(-k*x)");
    assert_eq!(shown("0.5 - a*b"), "0.5 - a*b");
    assert_eq!(derivative_in_decimals("Deriver(0.5x + x*cos(x))"), "-x*sin(x) + cos(x) + 0.5");
}

/// Ledd av samme slag samles når tallet i minst ett av dem regnes ut: stigningstallet i tangenten til
/// `x + e^x` i 0.7 er 3.014, ikke `2.014*x + x`.
#[test]
fn like_terms_are_joined_when_a_number_in_them_is_computed() {
    let shown = |text: &str| to_text(&decimalize(&parse(text).unwrap(), 4).unwrap());
    assert_eq!(shown("y = e^0.7*x + x + 0.604"), "y = 3.014*x + 0.604");
    assert_eq!(shown("0.5*x + sqrt(2)*x"), "1.914*x");
    assert_eq!(shown("0.5*x - sqrt(2)*x + 1"), "-0.9142*x + 1");
    assert_eq!(shown("1 + 0.5*x - sqrt(2)*x"), "1 - 0.9142*x");
    assert_eq!(shown("x^2/3 + ln(2)*x^2 + x"), "1.026*x^2 + x");
    assert_eq!(shown("sqrt(2)*x*y + 0.5*x + x*y"), "2.414*x*y + 0.5*x");
    assert_eq!(shown("-sqrt(2)*x - x"), "-2.414*x");
    // Ulike ledd, tall som står som de er, og ledd som opphever hverandre, røres ikke.
    assert_eq!(shown("sqrt(2)*x + x^2"), "1.414*x + x^2");
    assert_eq!(shown("0.5*x + pi*x"), "0.5*x + π*x");
    assert_eq!(shown("0.5*a*x + 0.25*a*x"), "0.5*a*x + 0.25*a*x");
    assert_eq!(shown("sqrt(2)*x - 1.4142135623730951*x"), "1.414*x - 1.4142135623730951*x");
    // Leddene står i den rekkefølgen de kom, med det samlede leddet først i sin gruppe.
    assert_eq!(shown("sin(x) + sqrt(3)*x + 2*sin(x)*sqrt(2) + 1"), "3.828*sin(x) + 1.732*x + 1");
}

/// `1 + i` er en sum også etter utregningen. Den ble slått sammen på nytt uten stopp, så motoren
/// falt ned på `x + 1 + i` og på `CFaktoriser(x^2 + x + 1)`.
#[test]
fn a_complex_constant_beside_an_unknown_is_left_as_it_is() {
    let shown = |text: &str| to_text(&decimalize(&parse(text).unwrap(), 4).unwrap());
    assert_eq!(shown("x + 1 + i"), "x + 1 + i");
    assert_eq!(shown("x + sqrt(2) + pi"), "x + 4.556");
}
