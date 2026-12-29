//! Semikolon: grupper i kall (U1), delt forskrift, `Liste` og `Matrise` (docs/inntasting.md).

use setika_expr::{Expr, parse, to_latex, to_text};

fn error_code(input: &str) -> String {
    parse(input).expect_err(input).message.code.to_string()
}

fn round_trips(input: &str) {
    let parsed = parse(input).unwrap_or_else(|e| panic!("{input}: {e:?}"));
    let again = parse(&to_text(&parsed)).unwrap_or_else(|e| panic!("{}: {e:?}", to_text(&parsed)));
    assert_eq!(parsed, again, "{input} -> {}", to_text(&parsed));
}

#[test]
fn options_come_after_a_semicolon() {
    for input in [
        "Deriver(x^2; x)",
        "Deriver(x^2; x, 2)",
        "Integral(x^2; x, 0, 1)",
        "Grense(sin(x)/x; x, 0)",
        "Grense(1/x; x, 0, -)",
        "Taylor(sin(x); x, 0, 3)",
        "Numerisk(pi; 5)",
        "Sum(k^2; k, 1, 10)",
        "sum(k^2; k, 1, 10)",
        "Produkt(k; k, 1, 5)",
        "Løs(a x + y = 2, x - y = 0; a, x, y)",
        "RegLin(0, 1, 2; 1, 3, 4)",
        "RegPoly((0, 1), (1, 3), (2, 9); 2)",
    ] {
        round_trips(input);
    }
}

#[test]
fn the_semicolon_form_is_flat_for_fixed_commands() {
    let Expr::Call { args, .. } = parse("Integral(x^2; x, 0, 1)").unwrap() else { panic!() };
    assert_eq!(args.len(), 4);
    assert_eq!(to_text(&parse("Integral(x^2; x, 0, 1)").unwrap()), "Integral(x^2; x, 0, 1)");
}

#[test]
fn a_comma_before_the_options_names_the_correct_writing() {
    let error = parse("Deriver(x^2, x)").unwrap_err();
    assert_eq!(error.message.code, "parse.optionsSemicolon");
    assert!(format!("{:?}", error.message.params).contains("Deriver(x^2; x)"));
    assert_eq!(error_code("Integral(x^2, x, 0, 1)"), "parse.optionsSemicolon");
    assert_eq!(error_code("Taylor(sin(x), x, 0, 3)"), "parse.optionsSemicolon");
}

#[test]
fn a_semicolon_needs_a_command_with_options() {
    // Med et navn som tar så mange ledd, viser meldingen riktig form; ellers bare at det er feil.
    assert_eq!(error_code("Midtpunkt(A; B)"), "parse.noOptionsExample");
    assert_eq!(error_code("f(1; 2)"), "parse.noOptions");
    assert_eq!(error_code("Faktoriser(x^2; x)"), "parse.noOptions");
    // `Deriver(x; y; z)` og `Deriver(x, y; z)`: ingen rekkefølge av leddene går gjennom, så ingen
    // eksempel.
    assert_eq!(error_code("Deriver(x; y; z)"), "parse.semicolonOnce");
    assert_eq!(error_code("Deriver(x, y; z)"), "parse.optionsMain");
    assert_eq!(error_code("Deriver(x^2, x; 2)"), "parse.optionsMainExample");
}

fn example_of(input: &str) -> (String, String) {
    let error = parse(input).expect_err(input);
    let Some(setika_expr::Param::Text(example)) = error.message.params.get("example") else {
        panic!("{input}: ingen eksempel i {:?}", error.message)
    };
    (error.message.code.to_string(), example.clone())
}

/// Kan ikke leddene beholdes, har meldingen ingen eksempel (F1–F4 i W31).
#[test]
fn a_row_that_cannot_be_kept_has_no_example() {
    for input in [
        "Løs(x^2 = 4; x; 1)",
        "Deriver(x^3; 2; x)",
        "Deriver(x^3, 2; x)",
        "Taylor(sin(x); 0; x; 3)",
        "Løs({x + y = 5, 2x = 1}; {x, 1})",
    ] {
        let error = parse(input).expect_err(input);
        assert!(!error.message.params.contains_key("example"), "{input}: {:?}", error.message);
    }
}

/// E38 (7) og U9: eksempelet i meldingen er raden slik eleven skrev den, i en form parseren tar.
#[test]
fn the_message_shows_the_students_row_in_an_accepted_form() {
    for (input, code, example) in [
        ("Integral(f; x; 0; 1)", "parse.semicolonTwice", "Integral(f; x, 0, 1)"),
        ("Deriver(x^2; x; 2)", "parse.semicolonTwice", "Deriver(x^2; x, 2)"),
        ("Grense(sin(x)/x; x; 0)", "parse.semicolonTwice", "Grense(sin(x)/x; x, 0)"),
        ("Deriver(x^2, x; 2)", "parse.optionsMainExample", "Deriver(x^2; x, 2)"),
        ("Integral(f, x; 0, 1)", "parse.optionsMainExample", "Integral(f; x, 0, 1)"),
        ("Midtpunkt(A; B)", "parse.noOptionsExample", "Midtpunkt(A, B)"),
        ("Tangent(f; 1)", "parse.noOptionsExample", "Tangent(f, 1)"),
        // Likningssett med klammer: `…; x, y`, med elevens egne likninger.
        ("Løs({x + y = 5, 2x = 1}; {x, y})", "parse.solveSystem", "Løs(x + y = 5, 2x = 1; x, y)"),
        ("NLøs({x + y = 5, 2x = 1}; {x, y})", "parse.solveSystem", "NLøs(x + y = 5, 2x = 1; x, y)"),
        ("Løs(x^2 = 4; x; 0; 3)", "parse.semicolonTwice", "Løs(x^2 = 4, 0 <= x <= 3; x)"),
        ("Løs(x^2 = 4; x; x > 0)", "parse.semicolonTwice", "Løs(x^2 = 4, x > 0; x)"),
        // E38 (7): et tall foran et navn står som eleven skrev det, og tomme valg har egen kode.
        ("Integral(2x; x; 0; 1)", "parse.semicolonTwice", "Integral(2x; x, 0, 1)"),
        ("Deriver(x^2;)", "parse.optionsEmpty", ""),
    ] {
        if example.is_empty() {
            assert_eq!(error_code(input), code, "{input}");
            continue;
        }
        let (found, shown) = example_of(input);
        assert_eq!((found.as_str(), shown.as_str()), (code, example), "{input}");
        assert!(parse(example).is_ok(), "{input}: eksempelet «{example}» tas ikke av parseren");
    }
}

#[test]
fn list_and_matrix_commands() {
    assert_eq!(parse("Liste(1, 2, 3)").unwrap(), parse("{1, 2, 3}").unwrap());
    assert_eq!(parse("Matrise(1, 2; 3, 4)").unwrap(), parse("[[1, 2], [3, 4]]").unwrap());
    assert_eq!(parse("l := Liste(1, 2)").unwrap(), parse("l := {1, 2}").unwrap());
    assert_eq!(error_code("Matrise(1, 2; 3)"), "parse.matrixRows");
    assert_eq!(error_code("Liste(1; 2)"), "parse.listSemicolon");
}

#[test]
fn piecewise_definition() {
    let input = "f(x) := x^2 - 1, x < -1; 1 - x^2, -1 <= x < 1; x^2 - 1, x >= 1";
    let Expr::Assign { name, params, pieces } = parse(input).unwrap() else { panic!() };
    assert_eq!(name, "f");
    assert_eq!(params, Some(vec!["x".to_owned()]));
    assert_eq!(pieces.len(), 3);
    assert!(pieces.iter().all(|p| p.condition.is_some()));
    round_trips(input);
    // Uten kolon, med likhetstegn.
    assert_eq!(
        parse("f(x) = x, x < 0; 2x, x >= 0").unwrap(),
        parse("f(x) := x, x < 0; 2x, x >= 0").unwrap()
    );
    // Hull er lov.
    assert!(parse("f(x) := x, x < 0; 2x, x > 1").is_ok());
    // Én bit med betingelse er som før.
    assert!(parse("f(x) := x^2, 0 <= x < 5").is_ok());
}

#[test]
fn overlapping_pieces_are_refused() {
    assert_eq!(error_code("f(x) := x, x < 1; 2x, x >= 0"), "parse.pieceOverlap");
    assert_eq!(error_code("f(x) := x, x <= 1; 2x, x >= 1"), "parse.pieceOverlap");
    assert!(parse("f(x) := x, x < 1; 2x, x >= 1").is_ok());
    // Symbolske grenser kan ikke kontrolleres; rekkefølgen beholdes.
    let Expr::Assign { pieces, .. } = parse("f(x) := x, x < k; 2x, x >= k").unwrap() else {
        panic!()
    };
    assert_eq!(pieces.len(), 2);
}

/// En funksjon med en egen verdi i ett punkt skrives som i boka: `x ≠ 2` på den ene biten og
/// `x = 2` på den andre.
#[test]
fn a_piece_can_be_one_point_or_everything_beside_it() {
    let read = |input: &str| to_text(&parse(input).unwrap_or_else(|e| panic!("{input}: {e}")));
    let shown = "f(x) := x + 2, x != 2; 3, x = 2";
    assert_eq!(read("f(x) := x + 2, x ≠ 2; 3, x = 2"), shown);
    assert_eq!(read("f(x) := x + 2, x != 2; 3, x = 2"), shown);
    round_trips(shown);
    assert_eq!(
        parse("f(x) := x, x < 1; 3, x = 1; 2x, x > 1").unwrap(),
        parse("f(x) := x, x < 1; 3, 1 <= x <= 1; 2x, x > 1").unwrap()
    );
    let latex = to_latex(&parse("f(x) := x, x < 1; 3, x = 1").unwrap());
    assert!(latex.contains("x = 1"), "{latex}");
    let latex = to_latex(&parse("f(x) := x + 2, x ≠ 2; 3, x = 2").unwrap());
    assert!(latex.contains(r"x \ne 2") && !latex.contains('<'), "{latex}");
    // Med én formel: alt utenom et punkt. `x = 2` alene er skrevet for å regne ut verdien.
    assert_eq!(read("f(x) = x + 2, x ≠ 2"), "f(x) = x + 2, x != 2");
    round_trips("f(x) = x + 2, x != 2");
    assert!(parse("f(x) := x + 2, x = 2").is_err());
    // Punktet hører til én bit.
    assert_eq!(error_code("f(x) := x + 2, x <= 2; 3, x = 2"), "parse.pieceOverlap");
    assert_eq!(error_code("f(x) := x + 2, x ≠ 2; 3, x = 2; 1, x = 2"), "parse.pieceOverlap");
    assert_eq!(error_code("f(x) := x + 2, x ≠ x; 3, x = 2"), "parse.domainShape");
}

#[test]
fn every_piece_of_a_piecewise_definition_needs_a_condition() {
    assert_eq!(error_code("f(x) := x, x < 0; 2x"), "parse.pieceCondition");
    assert_eq!(error_code("f(x) := x, x < 0; 2x, x > 1, 3"), "parse.pieceShape");
}

#[test]
fn the_list_commands_take_their_options_after_a_semicolon() {
    for input in [
        "Element(l; 2)",
        "Element(M; 1, 2)",
        "Del(l; 2)",
        "Del(l; 2, 3)",
        "Filtrer(l; x > 3)",
        "Filtrer(l; k < 3, k)",
        "Histogram(l; 4)",
        "Histogram(grenser; frekvenser)",
        "Punkter(xs; ys)",
        "Punkter(sted)",
        "Forklaringsgrad((0, 1), (1, 3), (2, 4); f)",
        "Forklaringsgrad(RegLin((0, 1), (1, 3)))",
        "Kombiner(l1, l2)",
    ] {
        round_trips(input);
    }
    for input in [
        "Element(l, 2)",
        "Element(M, 1, 2)",
        "Del(l, 2)",
        "Filtrer(l, x > 3)",
        "Filtrer(l, k < 3, k)",
        "Histogram(l, 4)",
        "Histogram(grenser, frekvenser)",
        "Punkter(xs, ys)",
    ] {
        assert_eq!(error_code(input), "parse.optionsSemicolon", "{input}");
    }
    let error = parse("Filtrer(l, x > 3)").unwrap_err();
    assert!(format!("{:?}", error.message.params).contains("Filtrer(l; x > 3)"));
}

#[test]
fn a_count_no_form_accepts_is_not_given_a_semicolon_suggestion() {
    // `Histogram(1; 2, 3, 4)` ville ikke virket heller: kallet blir stående og meldes av motoren.
    assert!(parse("Histogram(1, 2, 3, 4)").is_ok());
    assert!(parse("Sorter(3, 1, 2)").is_ok());
    // Løse tall er ingen liste: `Histogram(1; 2)` ville heller ikke virket.
    assert!(parse("Histogram(1, 2)").is_ok());
    assert!(parse("Del(3, 1)").is_ok());
    assert_eq!(error_code("Del(l, 1)"), "parse.optionsSemicolon");
}

#[test]
fn loose_points_in_a_polyline_are_a_list() {
    assert_eq!(
        parse("Polylinje((1, 2), (3, 4), (5, 1))").unwrap(),
        parse("Polylinje({(1, 2), (3, 4), (5, 1)})").unwrap()
    );
    assert_eq!(
        parse("Polylinje(A, B, (4, 1))").unwrap(),
        parse("Polylinje({A, B, (4, 1)})").unwrap()
    );
    assert_eq!(parse("Polylinje(l)").unwrap(), Expr::call("Polylinje", vec![Expr::symbol("l")]));
}

/// E38 (7): eksemplene skriver et tall foran et navn eller en parentes uten `*`, men bare der det
/// leses likt.
#[test]
fn examples_write_numbers_before_names_as_typed() {
    let typed = |s: &str| setika_expr::typed_text(&parse(s).unwrap());
    assert_eq!(typed("2x + 1"), "2x + 1");
    assert_eq!(typed("f(x) = 2x + 3sin(x)"), "f(x) = 2x + 3sin(x)");
    assert_eq!(typed("2(x + 1)"), "2(x + 1)");
    assert_eq!(typed("1.5x"), "1.5x");
    // Står med `*`: eksponent, nevner, indeks og `e`.
    assert_eq!(typed("x^2*x"), "x^2*x");
    assert_eq!(typed("2/3*x"), "2/3*x");
    assert_eq!(typed("a_2*x"), "a_2*x");
    assert_eq!(typed("2e^x"), "2*e^x");
}

/// E152: en sum eller et produkt har ett ledd foran semikolonet; `Sum(1, 2; k, 1, 3)` summerte valgene.
#[test]
fn a_sum_has_one_term_before_the_semicolon() {
    for input in ["Sum(1, 2; k, 1, 3)", "Produkt(1, 2; k, 1, 3)", "sum(k, 2; k, 1, 3)"] {
        assert_eq!(error_code(input), "parse.optionsMain", "{input}");
    }
    round_trips("Sum(1, 2, 3)");
    round_trips("Løs(x + y = 3, x - y = 1; x, y)");
}

/// D-4 og E151: en sum og et produkt tar løpevariabelen og begge grensene. Med færre eller flere
/// valg ble valgene summert som et ledd, og svaret sto med `;`, også inne i et uttrykk.
#[test]
fn a_sum_takes_the_variable_and_both_bounds() {
    for input in [
        "Sum(k; k)",
        "Sum(k; k, 1)",
        "Sum(k^2; k, 1, 3, 4)",
        "Sum(k; 1, 3)",
        "Sum(k; 1, 10, k)",
        "Sum(1; 2)",
        "Sum({1, 2, 3}; {1, 1, 2})",
        "sum(k; k, 1)",
        "Produkt(k; k, 1)",
        "product(k; k, 1)",
        "1 + Sum(k; k, 1)",
        "S(n) := Sum(k; k, n)",
        "Løs(Sum(k; k, 1) = 3; k)",
        "{1, Produkt(k; k)}",
    ] {
        assert_eq!(error_code(input), "list.seriesOptions", "{input}");
    }
    assert_eq!(error_code("Sum(k; k, 1, 10; 2)"), "parse.semicolonOnce");
    for input in ["Sum(k; k, a, b)", "Sum(i; i, 1, n)", "1 + Produkt(k; k, 1, 3)", "Sum({1, 2})"] {
        round_trips(input);
    }
}

/// #69: forslaget i semikolonmeldingen skal kunne kjøres. Et intervall i en punktkommando gir
/// meldingen om definisjonsmengden med en gang, et ukjent kommandonavn sier at det er ukjent, og
/// `Maks` med bokstaver foreslår ikke `max` med flere ledd.
#[test]
fn a_semicolon_suggestion_does_not_lead_to_a_new_error() {
    for input in [
        "Ekstremalpunkt(h(x); -1; 5)",
        "Toppunkt(h; -1; 5)",
        "Bunnpunkt(x^2; 0; 4)",
        "Nullpunkt(x^2 - 1; -1; 1)",
        "Vendepunkt(x^3; -1; 2)",
        "Terrassepunkt(x^3; -1; 2)",
        "Ekstremalpunkt(x^2; 1; -1; 5)",
    ] {
        assert_eq!(error_code(input), "cas.intervalRemoved", "{input}");
    }
    // Med ett semikolon foreslås ikke et intervall med komma; kommandoen sier selv fra om det.
    for input in ["Toppunkt(h, -1; 5)", "Ekstremalpunkt(h(x), -1; 5)"] {
        let error = parse(input).expect_err(input);
        assert!(!error.message.params.contains_key("example"), "{input}: {:?}", error.message);
    }
    for input in ["Minimum(k(x); x)", "Tull(1; 2)", "Tull(1; 2; 3)"] {
        assert_eq!(error_code(input), "cas.unknownCommand", "{input}");
    }
    assert_eq!(error_code("Løøs(x^2 = 4; x)"), "cas.unknownCommandNear");
    assert_eq!(error_code("Maks(k(x); x)"), "parse.noOptions");
    assert_eq!(error_code("Maks({1, 2}; 3)"), "parse.noOptions");
    assert_eq!(
        example_of("Maks({1, 2}; {3, 4})"),
        ("parse.noOptionsExample".to_owned(), "Maks({1, 2}, {3, 4})".to_owned())
    );
    // Et eget navn som holder et uttrykk, er ingen ukjent kommando.
    let mut ctx = setika_expr::ParseContext::new();
    ctx.define_holding("Fart");
    let held = setika_expr::parse_with("Fart(2; 3)", &ctx).expect_err("semikolon");
    assert_ne!(held.message.code, "cas.unknownCommand");
    assert_eq!(
        example_of("Maks(3; 2)"),
        ("parse.noOptionsExample".to_owned(), "Maks(3, 2)".to_owned())
    );
    // Med semikolon der kommandoen tar valg, står kallet som før.
    round_trips("Toppunkt(x^2; x)");
    round_trips("Minimum(2)");
}

/// #79: `round(3.567, 1)` sto urørt som et svar. De innebygde funksjonene som tar ett tall, gir en
/// feil med flere eller ingen; `round` med to sier hva den gjør og viser til `Numerisk`.
#[test]
fn a_one_number_function_with_more_arguments_is_an_error() {
    assert_eq!(error_code("round(3.567, 1)"), "parse.roundDigits");
    assert_eq!(error_code("round(2/3; 2)"), "parse.roundDigits");
    for input in ["floor(3.5, 1)", "ceil()", "sign(3, 1)", "factorial(3, 1)", "round(1, 2, 3)"] {
        assert_eq!(error_code(input), "arity", "{input}");
    }
    for input in ["round(3.567)", "round(max(1, 2))", "floor((1 + 2)/2)", "round({1.2, 2.7})"] {
        round_trips(input);
    }
    // Regnearket har sin egen `round` med to ledd.
    let ctx = setika_expr::ParseContext::default();
    assert!(setika_expr::parse_formula_with("round(3.567, 1)", &ctx).is_ok());
}

/// #89: `KL = Vektor(K, L)` med punktene K og L ble en definisjon av `Avstand`, fordi `KL` er
/// lengden (D12). Raden gir en feil med forslaget `KL := …`; `:=`, `==` og `KL` i et uttrykk er
/// som før.
#[test]
fn two_point_letters_before_equals_suggest_a_definition() {
    let mut ctx = setika_expr::ParseContext::new();
    ctx.require_product_signs();
    ctx.define_point("K");
    ctx.define_point("L");
    for (input, suggestion) in [
        ("KL = Vektor(K, L)", "KL := Vektor(K, L)"),
        ("LK=K-L", "LK := K-L"),
        ("KL = 5", "KL := 5"),
        ("(KL) = Vektor(K, L)", "KL := Vektor(K, L)"),
        ("((KL)) = 5", "KL := 5"),
    ] {
        let error = setika_expr::parse_with(input, &ctx).expect_err(input);
        assert_eq!(error.message.code, "parse.pointPairName", "{input}");
        let Some(setika_expr::Param::Text(given)) = error.message.params.get("suggestion") else {
            panic!("{input}: {:?}", error.message)
        };
        assert_eq!(given, suggestion, "{input}");
        assert_eq!((error.span.start, error.span.end), (0, input.len()), "{input}");
    }
    for input in
        ["KL := Vektor(K, L)", "KL == 5", "KL", "Løs(KL = x)", "2KL = 5", "(KL + 1) = 5", "(KL)"]
    {
        let parsed = setika_expr::parse_with(input, &ctx);
        assert!(!parsed.is_err_and(|e| e.message.code == "parse.pointPairName"), "{input}");
    }
}
