//! KR12, G4: en parentes rett etter et kommandosvar ser ut som et kall, men ble ganging uten et
//! ord om det (`Deriver(f(x); x)(2)`). Egne uttrykk, ikke oppgavenes.

use setika_expr::{parse, to_text};

fn error_code(input: &str) -> String {
    parse(input).expect_err(input).message.code.to_string()
}

#[test]
fn a_parenthesis_after_a_command_result_is_an_error() {
    for input in [
        "Deriver(x^3; x)(2)",
        "Lengde([3, 4])(5)",
        "Faktoriser(x^2 - 1)(x + 2)",
        // Inni et produkt, en potens, en brøk og etter fortegn.
        "2*Deriver(x^3; x)(2)",
        "1/Lengde([3, 4])(5)",
        "-Deriver(x^3; x)(2)",
        "3^Deriver(x^3; x)(2)",
        "Løs(2*Deriver(x^3; x)(2) = 1; x)",
    ] {
        assert_eq!(error_code(input), "parse.callOnResult", "{input}");
    }
}

#[test]
fn other_products_with_a_parenthesis_stay_products() {
    for (input, text) in [
        ("(x + 1)(x - 1)", "(x + 1)*(x - 1)"),
        ("a(x + 1)", "a*(x + 1)"),
        ("sqrt(2)(x + 1)", "sqrt(2)*(x + 1)"),
        ("2(x + 1)", "2*(x + 1)"),
        ("Deriver(x^3; x)*(2)", "Deriver(x^3; x)*2"),
    ] {
        assert_eq!(to_text(&parse(input).unwrap()), text, "{input}");
    }
}

#[test]
fn a_coordinate_of_a_written_vector_is_a_call() {
    for input in ["x([1, 2])", "z([1, 2, 3])", "x(Vektor((3, 4)))", "y(Punkt([1, 2]))"] {
        let parsed = parse(input).unwrap();
        assert!(matches!(parsed, setika_expr::Expr::Call { .. }), "{input}: {parsed:?}");
    }
    // `x [1, 2]` uten parentes er fortsatt et produkt.
    assert!(!matches!(parse("x [1, 2]").unwrap(), setika_expr::Expr::Call { .. }));
    // Bare når kallet er hele argumentet; en innebygd funksjon gir et tall og er ganging.
    for input in ["x(Vektor((3, 4)) + 1)", "x(sin(t))", "x(t + 1)", "x(Vektor((3, 4)))^2"] {
        let parsed = parse(input).unwrap();
        assert!(!matches!(parsed, setika_expr::Expr::Call { .. }), "{input}: {parsed:?}");
    }
}

/// Et koordinatkall som kan bli ganging, lages ikke der kall og produkt binder ulikt med naboene.
#[test]
fn a_coordinate_call_keeps_the_order_of_operations_of_a_product() {
    for (input, text) in [
        ("x(Vektor((3, 4)))^2", "x*[3, 4]^2"),
        ("1/x(Vektor((3, 4)))", "1/x*[3, 4]"),
        ("2^x(Vektor((3, 4)))", "2^x*[3, 4]"),
        ("x(Vektor((3, 4)))/2", "x([3, 4])/2"),
    ] {
        assert_eq!(to_text(&parse(input).unwrap()), text, "{input}");
    }
}
