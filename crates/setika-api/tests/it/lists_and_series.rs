//! Lister, rekker, følger og fordelinger gir det samme svaret uansett hvordan uttrykket kommer inn:
//! skrevet rett inn, som funksjon ved navn, som regning med en liste eller som raden over.

use std::time::Duration;

use setika_api::{CasMode, CasResult, ResultSign, Session};

/// Svaret i den siste raden, med `≈` foran når det er avrundet, eller feilkoden.
fn last(rows: &[&str]) -> String {
    let mut s = Session::new();
    let mut answer = String::new();
    for (i, line) in rows.iter().enumerate() {
        answer = match s.cas_eval(i + 1, line, CasMode::Exact) {
            CasResult::Ok { row } => match (row.output, row.error) {
                (_, Some(error)) => error.code,
                (Some(output), None) => {
                    let rounded = row.result.first().is_some_and(|l| l.sign == ResultSign::Approx);
                    format!("{}{}", if rounded { "≈ " } else { "" }, output.text)
                }
                _ => "tom".into(),
            },
            other => format!("{other:?}"),
        };
    }
    answer
}

fn check(cases: &[(&[&str], &str)]) {
    let wrong: Vec<String> = cases
        .iter()
        .map(|(rows, expected)| (rows, expected, last(rows)))
        .filter(|(_, expected, got)| *expected != got)
        .map(|(rows, expected, got)| format!("{rows:?}: {got}, ikke {expected}"))
        .collect();
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

const S: &str = "S(x) = Rekke(x^k; k, 0, ∞)";

#[test]
fn a_series_has_no_value_where_its_formula_fails() {
    check(&[
        (&[S, "S(1/3)"], "3/2"),
        (&[S, "S(4)"], "cas.undefinedAt"),
        (&[S, "2*S(-1) + 1"], "cas.undefinedAt"),
        (&["Rekke(x^k; k, 0, ∞)", "Bytt($1; x = 5)"], "cas.formulaNotValid"),
        // Et endelig antall ledd har en sum for alle kvotienter.
        (&["f(k) = GeometriskSum(1, k, 5)", "f(1)"], "5"),
        (&["f(k) = GeometriskSum(1, k, 5)", "f(2)"], "31"),
        (&["Løs(GeometriskSum(1, k, 4) = 4)"], "k = 1"),
        (&["f(x) = Sum(x^k; k, 0, n)", "f(1)"], "n + 1"),
    ]);
}

#[test]
fn commands_compute_on_an_answer_with_a_condition() {
    check(&[
        (&["Integral(Rekke(x^k; k, 0, ∞); 0, 1/2)"], "ln(2)"),
        (&[S, "S'(1/2)"], "4"),
        (&[S, "S'(4)"], "cas.undefinedAt"),
        (&[S, "Løs(S'(x) = 4)"], "x = 1/2"),
        (&[S, "Integral(S; 0, 3)"], "cas.integralOutsideDomain"),
        (&[S, "Grense(S; 1/2)"], "2"),
        (&[S, "Grense(S; 4)"], "cas.undefinedAt"),
        (&[S, "Asymptote(S)"], "x = 1"),
        (&[S, "Tangent(1/2, S)"], "l: y = 4*x"),
        (&[S, "Tangent(4, S)"], "cas.undefined"),
    ]);
    // Vilkåret følger med den deriverte og den antideriverte.
    for command in ["Deriver", "Integral"] {
        let answer = last(&[&format!("{command}(Rekke(x^k; k, 0, ∞))")]);
        assert!(answer.ends_with("når |x| < 1"), "{answer}");
    }
}

#[test]
fn a_function_given_by_name_is_the_term() {
    let f = "f(x) = x^2 + 1";
    check(&[
        (&[f, "Sum(f; x, 1, 3)"], "17"),
        (&[f, "Sum(f; k, 1, 3)"], "17"),
        (&[f, "Sum(f/2; k, 1, 3)"], "17/2"),
        (&[f, "Sum(f'; k, 1, 3)"], "12"),
        (&[f, "Produkt(f; x, 1, 3)"], "100"),
        (&[f, "Følge(f; 1 <= x <= 3)"], "{2, 5, 10}"),
        (&[f, "Zip(f; x, {1, 2})"], "{2, 5}"),
        (&["Sum(Deriver(x^2); x, 1, 3)"], "12"),
        (&["f(x) = a*x^2", "Sum(f; a, 1, 3)"], "cas.ambiguousVariable"),
        (&["f(x) = x^2, x > 2", "Sum(f; x, 1, 3)"], "cas.undefinedAt"),
    ]);
}

#[test]
fn arithmetic_on_a_list_is_a_list() {
    let l = "L = {3, 5, 10}";
    check(&[
        (&[l, "Antall(L^2)"], "3"),
        (&[l, "Snitt((L - Snitt(L))^2)"], "26/3"),
        (&[l, "Median(2L)"], "10"),
        (&[l, "Sum(L*L)"], "134"),
        (&[l, "Snu(L + 1)"], "{11, 6, 4}"),
        (&[l, "Filtrer(2L; x > 8)"], "{10, 20}"),
        (&[l, "Unik(L - L)"], "{0}"),
        (&["Antall({1, 2} + {3, 4})"], "2"),
        (&["X = {1, 2, 3}", "P = {0.5, 0.2, 0.3}", "Sum(X*P)"], "1.8"),
    ]);
}

#[test]
fn a_filter_says_when_a_condition_has_no_answer() {
    check(&[
        (&["Filtrer({1, 6, 2}; x > 3)"], "{6}"),
        (&["Filtrer({1, 6, 2}; k > 3, k)"], "{6}"),
        (&["Filtrer({0, 1}; 1/x > 0)"], "cas.undefinedAt"),
        (&["Filtrer({1, a, 3}; x > 2)"], "list.filterUndecided"),
        (&["Filtrer({1, 6, 2}; x > 3, k)"], "list.filterForm"),
        // `Z` i vilkåret er leddet, også når figuren har et punkt med det navnet.
        (&["l = {(1, 2), (-3, 4)}", "Z = (1, 1)", "Filtrer(l; x(Z) > 0, Z)"], "liste1 = {(1, 2)}"),
    ]);
}

#[test]
fn equal_expressions_are_one_item() {
    check(&[
        (&["Unik({a + a, 2a})"], "{2*a}"),
        (&["Unik({a + 1, 1 + a, a})"], "{a + 1, a}"),
        (&["Unik({1/2, 2/4, 2})"], "{1/2, 2}"),
    ]);
}

#[test]
fn the_factorial_command_is_the_factorial_sign() {
    check(&[
        (&["Løs(Fakultet(n) = 720)"], "n = 6"),
        (&["Løs(Fakultet(n)/Fakultet(n - 2) = 42)"], "n = 7"),
        (&["Fakultet(5)"], "120"),
    ]);
}

#[test]
fn a_nonlinear_sequence_gets_its_late_terms() {
    let a = "a(n) = Følge(a(n - 1)/2 + 1/a(n - 1), a(1) = 1)";
    check(&[(&[a, "a(3)"], "17/12"), (&[a, "a(400)"], "≈ 1.414")]);
}

#[test]
fn a_probability_close_to_one_is_not_one() {
    let p = "p = Normalfordeling(0, 1, 9)";
    check(&[
        (&["Normalfordeling(0, 1, 9)"], "≈ 1"),
        (&["2*Normalfordeling(0, 1, 9)"], "≈ 2"),
        (&["sqrt(Normalfordeling(0, 1, 9))"], "≈ 1"),
        (&["Binomisk(50, 0.1, 30, sann)"], "≈ 1"),
        // Alle utfallene er med: sannsynligheten er nøyaktig 1.
        (&["Binomisk(50, 0.1, 50, sann)"], "1"),
        (&[p, "p"], "≈ 1"),
    ]);
    for rows in [&[p, "1 - p"][..], &["f(x) = 1 - Normalfordeling(0, 1, x)", "f(9)"]] {
        let answer = last(rows);
        assert_eq!(answer, "≈ 1.13*10^-19");
    }
    // Uten tid til å regne med alle sifrene er svaret en feil, ikke flyttallet 1.
    let hurried =
        setika_cas::with_time_limit(Duration::ZERO, || last(&["sqrt(Normalfordeling(0, 1, 9))"]));
    assert_eq!(hurried, "cas.tooLarge");
}

#[test]
fn a_long_list_of_probabilities_or_roots_gets_an_answer() {
    check(&[
        (&["1 - Sum(Binomisk(1000, 0.3, k); k, 0, 400)"], "≈ 7.03*10^-12"),
        (&["Standardavvik(Følge(sqrt(k); 1 <= k <= 50))"], "≈ 1.626"),
        (&["Standardavvik(Følge(k; 1 <= k <= 200))"], "sqrt(13333)/2"),
        (&["Standardavvik({sqrt(2), 2, 1})"], "sqrt(10/9 - 2*sqrt(2)/3)"),
        (&["Produkt(1 + e^(-k); k, 1, 1000)"], "≈ 1.678"),
        (&["Produkt(cos(k); k, 1, 1000)"], "≈ -8.78*10^-300"),
    ]);
}

#[test]
fn a_product_with_a_letter_as_its_limit_is_a_factorial_or_a_power() {
    let q = "q(n) = Produkt(2k - 1; k, 1, n)";
    check(&[
        (&["Produkt(k; k, 1, n)"], "n!"),
        (&["Produkt(3k; k, 1, n)"], "3^n*n!"),
        (&["Produkt((k + 1)/k; k, 1, n)"], "n + 1"),
        (&["p(n) = Produkt(k; k, 1, n)", "p(5)"], "120"),
        // Ingen lukket form: kallet står til grensen er et tall.
        (&[q, "q(4)"], "105"),
        // En faktor blir null eller udefinert på veien, så formelen brukes ikke.
        (&["Produkt(k; k, 0, n)"], "Produkt(k; k, 0, n)"),
        (&["Produkt(k; k, 1, ∞)"], "cas.productIntegers"),
        (&["Produkt(k; k, -∞, 3)"], "cas.seriesBoundsInteger"),
        (&["Sum(k; k, -∞, 3)"], "cas.seriesBoundsInteger"),
    ]);
}

#[test]
fn factorials_that_are_near_each_other_are_shortened() {
    check(&[
        (&["(-1)!"], "cas.undefined"),
        (&["f(n) = n!", "f(-2)"], "cas.undefinedAt"),
        (&["3000!/2998!"], "8997000"),
        (&["n!/(n - 1)!"], "n"),
        (&["(n - 1)!/n!"], "1/n"),
        (&["(n!)^2/(n - 1)!"], "n*n!"),
        (&["n!/m!"], "n!/m!"),
        (&["Løs(n!/(n - 2)! = 56)"], "n = 8"),
        // n = 0 gir (-1)!, som ikke finnes, så den er ingen løsning.
        (&["Løs(n!/(n - 1)! = 0)"], "cas.noSolutionTryInterval"),
    ]);
}

#[test]
fn a_regression_is_found_by_name_and_by_row() {
    let l = "L = {(1, 2), (2, 4), (3, 5)}";
    let fit = "≈ 0.964";
    check(&[
        (&[l, "g(x) = RegLin(L)", "Forklaringsgrad(L; g)"], fit),
        (&[l, "g = RegLin(L)", "Forklaringsgrad(L; g)"], fit),
        (&[l, "g = RegLin(L)", "Forklaringsgrad($2)"], fit),
        (&[l, "RegLin(L)", "Forklaringsgrad($2)"], fit),
        (&[l, "h = 2t + 1", "Forklaringsgrad(L; h)"], "≈ -0.286"),
        (&["2x", "Forklaringsgrad($1)"], "fit.input"),
    ]);
}

#[test]
fn a_regression_on_equal_values_is_that_value() {
    for command in ["RegLin", "RegEksp", "RegPot", "RegLog"] {
        let row = format!("{command}({{(1, 7), (2, 7), (3, 7), (4, 7)}})");
        assert_eq!(last(&[&row]), "f(x) = 7", "{command}");
    }
}
