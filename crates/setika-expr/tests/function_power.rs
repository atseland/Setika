//! En potens på navnet til en funksjon eleven har definert, og så en parentes (`f^2(3)`), ble lest
//! som ganging: `f(x)^2*3`. Nå er det en feil som viser skrivemåten.

use setika_expr::{ParseContext, parse, parse_formula_with, parse_with, to_text};

fn context() -> ParseContext {
    let mut ctx = ParseContext::new();
    ctx.require_product_signs();
    ctx.define_function("f");
    ctx.define_function("g");
    ctx.define_function("f_1");
    ctx.define_variable("a");
    ctx
}

/// Feilkoden og forslaget (eller definisjonen) i feilen.
fn refused(input: &str) -> (String, String) {
    let error = parse_with(input, &context()).expect_err(input).message;
    let shown = error.text_param("suggestion").or_else(|| error.text_param("definition"));
    (error.code.to_string(), shown.unwrap_or_default().to_owned())
}

#[test]
fn a_power_on_a_function_name_shows_where_the_power_goes() {
    for (input, suggestion) in [
        ("f^2(3)", "f(3)^2"),
        ("f²(3)", "f(3)²"),
        ("f^2 (x + 1)", "f(x + 1)^2"),
        ("f^(n + 1)(x)", "f(x)^(n + 1)"),
        ("f^{2}(x)", "f(x)^(2)"),
        ("f^a(3)", "f(3)^a"),
        ("f^-2(3)", "f(3)^-2"),
        ("f^sqrt(2)(3)", "f(3)^sqrt(2)"),
        ("f'^2(3)", "f'(3)^2"),
        ("f_1^2(3)", "f_1(3)^2"),
        ("1 + 2f^2(3)*4", "f(3)^2"),
        ("Deriver(f^2(x))", "f(x)^2"),
        // Forslaget erstatter fram til `^3`, som gjelder kvadratet og ikke eksponenten.
        ("f^2(3)^3", "(f(3)^2)"),
        ("h(x) := f^2(x)", "f(x)^2"),
    ] {
        assert_eq!(refused(input), ("parse.functionPower".into(), suggestion.into()), "{input}");
    }
}

#[test]
fn minus_one_shows_the_inverse() {
    for input in ["f^(-1)(x)", "f^-1(x)", "f^{-1}(x)", "f⁻¹(x)", "Løs(f^(-1)(x) = 2)"] {
        assert_eq!(refused(input), ("parse.inverseNotation".into(), "Invers(f)".into()), "{input}");
    }
    for (input, definition) in [
        ("f^(-1)(5)", "g(x) := Invers(f)"),
        ("f⁻¹(a)", "g(x) := Invers(f)"),
        ("g^(-1)(5)", "h(x) := Invers(g)"),
        ("f'^(-1)(5)", "g(x) := Invers(f'(x))"),
    ] {
        assert_eq!(refused(input), ("parse.inverseCall".into(), definition.into()), "{input}");
    }
}

#[test]
fn the_suggestion_can_be_written() {
    for input in ["f^2(3)", "f²(3)", "f^(n + 1)(x)", "f^{2}(x)", "f^-2(3)", "f'^2(3)", "f^2(3)^3"]
    {
        let (_, suggestion) = refused(input);
        assert!(parse_with(&suggestion, &context()).is_ok(), "{input}: {suggestion}");
    }
}

#[test]
fn spreadsheet_formulas_have_the_same_rule() {
    let error = parse_formula_with("f^2(3)", &context()).expect_err("f^2(3)");
    assert_eq!(error.message.code, "parse.functionPower");
}

#[test]
fn numbers_builtins_and_written_signs_are_read_as_before() {
    for (input, text) in [
        ("a^2(x + 1)", "a^2*(x + 1)"),
        ("a^(-1)(x + 1)", "a^-1*(x + 1)"),
        ("2^2(3)", "2^2*3"),
        ("sin^2(3)", "sin(3)^2"),
        ("sin^(-1)(x)", "asin(x)"),
        ("f^2*(3)", "f^2*3"),
        ("f(3)^2", "f(3)^2"),
        ("a^f(3)", "a^f(3)"),
    ] {
        let read = parse_with(input, &context()).unwrap_or_else(|e| panic!("{input}: {e:?}"));
        assert_eq!(to_text(&read), text, "{input}");
    }
}

/// #255: `f^(-1)` uten argument ble lest som `1/f(x)`, og `sin^(-1)` som `1/sin`.
#[test]
fn minus_one_without_an_argument_shows_both_readings() {
    for (input, inverse, reciprocal) in [
        ("f^(-1)", "Invers(f)", "1/f(x)"),
        ("f^-1", "Invers(f)", "1/f(x)"),
        ("f⁻¹", "Invers(f)", "1/f(x)"),
        ("Deriver(f^{-1})", "Invers(f)", "1/f(x)"),
        ("f'^(-1) + 1", "Invers(f'(x))", "1/f'(x)"),
        ("sin^(-1)", "asin(x)", "1/sin(x)"),
        ("2*sin⁻¹ + 1", "asin(x)", "1/sin(x)"),
        ("ln^(-1)", "Invers(ln(x))", "1/ln(x)"),
    ] {
        let error = parse_with(input, &context()).expect_err(input).message;
        assert_eq!(&*error.code, "parse.inverseAlone", "{input}");
        assert_eq!(error.text_param("inverse"), Some(inverse), "{input}");
        assert_eq!(error.text_param("reciprocal"), Some(reciprocal), "{input}");
    }
    // Med argumentet er det den inverse, og andre potenser er entydige.
    for (input, text) in [
        ("sin^(-1)(0.5)", "asin(0.5)"),
        ("sin^-1 0.5", "asin(0.5)"),
        ("sin^(-1) x", "asin(x)"),
        ("f^(-2)", "f^-2"),
        ("f(x)^(-1)", "f(x)^-1"),
        ("a^(-1)", "a^-1"),
    ] {
        assert_eq!(to_text(&parse_with(input, &context()).expect(input)), text, "{input}");
    }
}

/// #267: `ln^(-1)(x)` ble lest som `1/ln(x)`. Bare de trigonometriske har skrivemåten i lærebøkene.
#[test]
fn minus_one_on_other_functions_is_not_read() {
    for (input, code, name, shown) in [
        ("ln^(-1)(x)", "parse.inverseNotation", "ln", "Invers(ln(x))"),
        ("ln⁻¹ x", "parse.inverseNotation", "ln", "Invers(ln(x))"),
        ("2 + log_2^(-1)(x)", "parse.inverseNotation", "log_2", "Invers(log_2(x))"),
        ("sqrt^-1(x)", "parse.inverseNotation", "sqrt", "Invers(sqrt(x))"),
        ("exp^(-1)(3)", "parse.inverseCall", "exp", "g(3)"),
        ("ln^(-1)(2x)", "parse.inverseCall", "ln", "g(2*x)"),
        ("log_2^(-1)", "parse.inverseAlone", "log_2", "Invers(log_2(x))"),
    ] {
        let error = parse(input).expect_err(input).message;
        assert_eq!(&*error.code, code, "{input}");
        assert_eq!(error.text_param("name"), Some(name), "{input}");
        let given = ["suggestion", "call", "inverse"].iter().find_map(|p| error.text_param(p));
        assert_eq!(given, Some(shown), "{input}");
    }
    for (input, text) in [("ln^2(x)", "ln(x)^2"), ("ln^(-2)(x)", "ln(x)^-2")] {
        assert_eq!(to_text(&parse(input).expect(input)), text);
    }
}

/// #267: navnet på en innebygd funksjon alene ble lest som et ukjent navn.
#[test]
fn a_function_name_needs_an_argument() {
    for (input, name) in [
        ("sin", "sin"),
        ("sin^2", "sin"),
        ("2/sin", "sin"),
        ("(ln)^2", "ln"),
        ("log(sin)", "sin"),
        ("Invers(ln)", "ln"),
        ("log_2", "log_2"),
        ("x + sqrt", "sqrt"),
        ("f(x) := sin", "sin"),
        ("sin == 3", "sin"),
        ("max + 1", "max"),
    ] {
        let error = parse(input).expect_err(input).message;
        assert_eq!(&*error.code, "parse.missingArgument", "{input}");
        assert_eq!(error.text_param("name"), Some(name), "{input}");
    }
    for input in ["sin = 3", "max = 3"] {
        assert_eq!(&*parse(input).expect_err(input).message.code, "parse.reservedName", "{input}");
    }
}
