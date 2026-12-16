//! Semikolonregelen for listekommandoene (Q1, Q2 og A6 i docs/inntasting.md): valgene står etter
//! semikolon, kommaformen gir en feil med riktig skrivemåte, og et kall som ikke finnes, står
//! aldri uregnet.

use crate::common::run_rows;
use serde_json::{Value, to_value};
use setika_api::CasMode;

/// Feilkoden til siste rad (lesefeil eller regnefeil), eller `ok`.
fn code(rows: &[&str]) -> String {
    let mut session = crate::common::ten_digits();
    let mut last = String::new();
    for (i, text) in rows.iter().enumerate() {
        let value: Value = to_value(session.cas_eval(i + 1, text, CasMode::Exact)).unwrap();
        last = match value["code"].as_str().or_else(|| value["row"]["error"]["code"].as_str()) {
            Some(code) => code.to_owned(),
            None => "ok".to_owned(),
        };
    }
    last
}

#[test]
fn the_options_of_the_list_commands_stand_after_a_semicolon() {
    for (row, expected) in [
        ("Element({4, 7, 9}; 2)", "7"),
        ("Element(Matrise(1, 2; 3, 4); 1, 2)", "2"),
        ("Del({4, 5, 6, 7}; 2)", "{4, 5}"),
        ("Del({4, 5, 6, 7}; 2, 3)", "{5, 6}"),
        ("Filtrer({1, 5, 2, 8}; x > 3)", "{5, 8}"),
        ("Filtrer({1, 5, 2, 8}; k < 3, k)", "{1, 2}"),
        ("Kombiner({1, 2}, {3})", "{1, 2, 3}"),
    ] {
        assert_eq!(run_rows(&[row]), expected, "{row}");
    }
    assert_eq!(code(&["Histogram({1, 2, 3, 4}; 2)"]), "ok");
    assert_eq!(code(&["Histogram({0, 10, 20, 50}; {5, 8, 3})"]), "ok");
    assert_eq!(run_rows(&["Punkter({1, 2, 3}; {2, 4, 8})"]), "liste1 = {(1, 2), (2, 4), (3, 8)}");
}

#[test]
fn a_comma_before_the_options_names_the_semicolon_form() {
    for row in [
        "Element({4, 7, 9}, 2)",
        "Element(Matrise(1, 2; 3, 4), 1, 2)",
        "Del({4, 5, 6, 7}, 2)",
        "Del({4, 5, 6, 7}, 2, 3)",
        "Filtrer({1, 5, 2, 8}, x > 3)",
        "Filtrer({1, 5, 2, 8}, k < 3, k)",
        "Histogram({1, 2, 3, 4}, 2)",
        "Histogram({0, 10, 20, 50}, {5, 8, 3})",
        "Punkter({1, 2, 3}, {2, 4, 8})",
        "Forklaringsgrad({(0, 1), (1, 3)}, f)",
        "Forklaringsgrad((0, 1), (1, 3), (2, 4), f)",
    ] {
        assert_eq!(code(&["f(x) := 2x", row]), "parse.optionsSemicolon", "{row}");
    }
}

#[test]
fn loose_points_work_for_polyline_and_r_squared() {
    assert_eq!(code(&["Polylinje((1, 2), (3, 4), (5, 1))"]), "ok");
    assert_eq!(code(&["A = (0, 0)", "Polylinje(A, (4, 1))"]), "ok");
    let expected = run_rows(&["f(x) := 1.5x + 1", "Forklaringsgrad({(0, 1), (1, 3), (2, 4)}; f)"]);
    assert_eq!(expected, "0.946428571429");
    assert_eq!(
        run_rows(&["f(x) := 1.5x + 1", "Forklaringsgrad((0, 1), (1, 3), (2, 4); f)"]),
        expected
    );
    // Regresjonen alene gir fortsatt forklaringsgraden.
    assert_eq!(
        run_rows(&["Forklaringsgrad(RegLin((0, 1), (1, 3), (2, 4)))"]),
        run_rows(&["Forklaringsgrad(RegLin({(0, 1), (1, 3), (2, 4)}))"])
    );
}

#[test]
fn a_list_command_with_the_wrong_arguments_is_an_error_never_a_call_left_as_written() {
    for row in [
        "Sorter(3, 1, 2)",
        "Snu(1, 2, 3)",
        "Unik(2, 1, 2)",
        "Boksplott(1, 2, 3, 4)",
        "Histogram(1, 2, 3, 4)",
        "Histogram(1, 2)",
        "Del(3, 1)",
        "Sorter(3)",
        "Snu(3)",
        "Unik(3)",
        "Boksplott(3)",
        "Histogram(3)",
        "Del(3; 1)",
        "Filtrer(3; x > 1)",
        "l := Sorter(3, 1, 2)",
        "1 + Snu(1, 2, 3)",
    ] {
        assert_eq!(code(&[row]), "list.required", "{row}");
    }
    // Et navn brukeren har definert selv, er ikke kommandoen.
    assert_eq!(run_rows(&["Sorter(a, b, c) := a + b + c", "Sorter(1, 2, 3)"]), "6");
}

/// `sum` og `product` er oppsummeringene `Sum` og `Produkt` (A3), også med ukjente: kravene i
/// leddene følger med inn i `Løs` (E43), og en funksjon får samme forskrift.
#[test]
fn lowercase_sum_and_product_are_the_summaries() {
    assert_eq!(run_rows(&["Løs(sum(x/x, x) = 1; x)"]), "{}");
    assert_eq!(run_rows(&["Løs(sum(x/x, x) = 3; x)"]), "x = 2");
    assert_eq!(run_rows(&["Løs(product(x/x, x) = 0; x)"]), "{}");
    assert_eq!(run_rows(&["f(x) := sum(x, 1)"]), "f(x) = x + 1");
    assert_eq!(run_rows(&["h(x) := max(x, 1)"]), "h(x) = max(x, 1)");
}
