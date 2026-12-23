//! Enheter (#70, eierens valg Q8): CAS regner ikke med enheter. Et vanlig enhetsnavn rett etter et
//! tall gir `parse.units` uten forslag, ikke «Ukjent navn cm. Mente du c*m?» (docs/inntasting.md).

use setika_expr::{Expr, Param, ParseContext, ParseError, parse_with};

/// Som CAS-feltet: gangetegn kreves mellom bokstaver (Q2).
fn parse(input: &str) -> Result<Expr, ParseError> {
    let mut ctx = ParseContext::new();
    ctx.require_product_signs();
    parse_with(input, &ctx)
}

fn error(input: &str) -> (String, bool, (usize, usize)) {
    let e = parse(input).expect_err(input);
    let suggestion = matches!(e.message.params.get("suggestion"), Some(Param::Text(_)));
    (e.message.code.to_string(), suggestion, (e.span.start, e.span.end))
}

#[test]
fn a_unit_after_a_number_says_cas_has_no_units() {
    for (input, span) in [
        ("40 cm*25 cm", (3, 5)),
        ("40cm*25cm", (2, 4)),
        ("5 kg", (2, 4)),
        ("2 mg", (2, 4)),
        ("3 dL+2 dL", (2, 4)),
        ("100 kr", (4, 6)),
        ("3 km/2", (2, 4)),
        ("1.5 mm", (4, 6)),
        ("2 kWh", (2, 5)),
        ("3 dl", (2, 4)),
        ("2 ml+5 cl", (2, 4)),
    ] {
        let (code, suggestion, at) = error(input);
        assert_eq!(code, "parse.units", "{input}");
        assert!(!suggestion, "{input}: ingen rett-knapp");
        assert_eq!(at, span, "{input}");
    }
}

#[test]
fn other_products_are_as_before() {
    // Én bokstav er et variabelnavn, og et ord uten tall foran er et ukjent navn med forslag.
    for input in ["2m", "3g", "5 m", "2 h", "4L"] {
        parse(input).unwrap_or_else(|e| panic!("{input}: {e:?}"));
    }
    for input in ["ab", "2 ab", "cm", "x*cm", "2*cm"] {
        let (code, suggestion, _) = error(input);
        assert_eq!(code, "parse.product", "{input}");
        assert!(suggestion, "{input}");
    }
}

#[test]
fn defined_letters_are_a_product_as_before() {
    // `m` og `g` som glidere: `3mg` er 3·m·g, og forslaget `m*g` står.
    let mut ctx = ParseContext::new();
    ctx.require_product_signs();
    ctx.define_variable("m");
    ctx.define_variable("g");
    let e = parse_with("3mg", &ctx).expect_err("3mg");
    assert_eq!(e.message.code.to_string(), "parse.product");
    assert!(matches!(e.message.params.get("suggestion"), Some(Param::Text(_))));
}

#[test]
fn a_built_in_function_that_is_a_unit_after_a_number_says_cas_has_no_units() {
    // `min` og `sec` er innebygde funksjoner og ble produktet `20·min` (#111, eierens valg O1).
    for (input, span) in [
        ("20 min", (3, 6)),
        ("20min", (2, 5)),
        ("20 min + 5", (3, 6)),
        ("1.5 min", (4, 7)),
        ("30 sec", (3, 6)),
        ("(20 min)", (4, 7)),
    ] {
        let (code, suggestion, at) = error(input);
        assert_eq!(code, "parse.units", "{input}");
        assert!(!suggestion, "{input}: ingen rett-knapp");
        assert_eq!(at, span, "{input}");
    }
    // Med noe å virke på er det et kall som før.
    for input in ["20 min(3, 4)", "2 sec x", "2 sec(x)", "min(2, 3)", "2*sec(x)", "2 max"] {
        let result = parse(input);
        assert!(
            !matches!(&result, Err(e) if e.message.code == "parse.units"),
            "{input}: {result:?}"
        );
    }
}
