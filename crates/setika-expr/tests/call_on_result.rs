//! KR12, G4: en parentes rett etter et kommandosvar ser ut som et kall, men ble ganging uten et
//! ord om det (`Deriver(f(x); x)(2)`). Egne uttrykk, ikke oppgavenes.

use setika_expr::{Expr, ParseContext, ParseError, parse_with, to_text};

/// Som i appen: gangetegn kreves der motoren ellers måtte gjette (Q14, G4).
fn parse(input: &str) -> Result<Expr, ParseError> {
    let mut ctx = ParseContext::new();
    ctx.require_product_signs();
    parse_with(input, &ctx)
}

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
        ("a*(x + 1)", "a*(x + 1)"),
        ("sqrt(2)(x + 1)", "sqrt(2)*(x + 1)"),
        ("2(x + 1)", "2*(x + 1)"),
        ("Deriver(x^3; x)*(2)", "Deriver(x^3; x)*2"),
    ] {
        assert_eq!(to_text(&parse(input).unwrap()), text, "{input}");
    }
}

/// G4 (brukerens valg 2026-12-20): et navn foran `(` som ikke er en funksjon, krever `*`, og
/// forslaget dekker navnet og parentesen.
#[test]
fn a_name_before_a_parenthesis_needs_a_product_sign() {
    for (input, suggestion) in [
        ("a(x + 1)", "a*(x + 1)"),
        ("p(1-p)", "p*(1-p)"),
        ("t(3)", "t*(3)"),
        ("P(2)", "P*(2)"),
        ("h(3)", "h*(3)"),
        ("N_0(1 + r)", "N_0*(1 + r)"),
        ("K0 (1 + r)", "K0*(1 + r)"),
        ("x(x - 1)", "x*(x - 1)"),
        ("x(sin(t))", "x*(sin(t))"),
        ("x(t + 1)", "x*(t + 1)"),
        ("x(Vektor((3, 4)) + 1)", "x*(Vektor((3, 4)) + 1)"),
        ("Løs(q(1 - q) = 0; q)", "q*(1 - q)"),
        ("λ(2)", "λ*(2)"),
    ] {
        let error = parse(input).expect_err(input);
        assert_eq!(error.message.code, "parse.notAFunction", "{input}");
        assert_eq!(error.message.text_param("suggestion"), Some(suggestion), "{input}");
        let fixed =
            format!("{}{suggestion}{}", &input[..error.span.start], &input[error.span.end..]);
        assert!(parse(&fixed).is_ok(), "{input} → {fixed}");
    }
    // En funksjon i dokumentet er et kall.
    let mut ctx = ParseContext::new();
    ctx.require_product_signs();
    ctx.define_function("h");
    assert_eq!(to_text(&parse_with("h(3)", &ctx).unwrap()), "h(3)");
    ctx.define_variable("a");
    assert_eq!(error_code_with("a(2)", &ctx), "parse.notAFunction");
    // Definisjoner er som før.
    for input in ["f(x) := x^2", "f(x) = x^2", "a(1) := 2"] {
        assert!(parse(input).is_ok(), "{input}");
    }
}

fn error_code_with(input: &str, ctx: &ParseContext) -> String {
    parse_with(input, ctx).expect_err(input).message.code.to_string()
}

#[test]
fn a_coordinate_of_a_written_vector_is_a_call() {
    for input in [
        "x([1, 2])",
        "z([1, 2, 3])",
        "x(Vektor((3, 4)))",
        "y(Punkt([1, 2]))",
        "x(Vektor((3, 4)))^2",
    ] {
        let parsed = parse(input).unwrap();
        let call = match &parsed {
            Expr::Binary { lhs, .. } => lhs.as_ref(),
            other => other,
        };
        assert!(
            matches!(call, Expr::Call { name, .. } if name == "x" || name == "y" || name == "z"),
            "{input}: {parsed:?}"
        );
    }
    // `x [1, 2]` uten parentes er fortsatt et produkt.
    assert!(!matches!(parse("x [1, 2]").unwrap(), Expr::Call { .. }));
}

/// Et koordinatkall binder som et kall: det finnes ikke lenger noe produkt å falle tilbake til.
#[test]
fn a_coordinate_call_binds_as_a_call() {
    for (input, text) in [
        ("x(Vektor((3, 4)))^2", "x([3, 4])^2"),
        ("1/x(Vektor((3, 4)))", "1/x([3, 4])"),
        ("2^x(Vektor((3, 4)))", "2^x([3, 4])"),
        ("x(Vektor((3, 4)))/2", "x([3, 4])/2"),
    ] {
        assert_eq!(to_text(&parse(input).unwrap()), text, "{input}");
    }
}
