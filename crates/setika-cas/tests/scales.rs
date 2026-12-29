//! Svaret skal ikke avhenge av om tallene er store eller små: `f(1000x)` har de samme punktene og
//! løsningene som `f(x)`, delt på 1000. Et fast steg i x så forbi alt som var smalere enn steget,
//! og ga galt svar uten varsel.

use setika_cas::{Mode, clear_approximation, eval_command, was_approximated};
use setika_expr::{Expr, parse, to_text};

fn answer(input: &str) -> String {
    let expr = parse(input).unwrap_or_else(|e| panic!("{input}: {e}"));
    let Expr::Call { name, args } = expr else { panic!("ikke en kommando: {input}") };
    clear_approximation();
    match eval_command(&name, &args, Mode::Exact) {
        Ok(e) => format!("{}{}", if was_approximated() { "≈ " } else { "" }, to_text(&e)),
        Err(e) => e.message().code.to_string(),
    }
}

fn table(cases: &[(&str, &str)]) {
    let failures: Vec<String> = cases
        .iter()
        .map(|(input, expected)| (input, expected, answer(input)))
        .filter(|(_, expected, got)| *expected != got)
        .map(|(input, expected, got)| format!("{input}\n    ventet: {expected}\n    fikk:   {got}"))
        .collect();
    assert!(failures.is_empty(), "{} avvik:\n{}", failures.len(), failures.join("\n"));
}

#[test]
fn points_close_to_a_pole_or_an_end_are_found() {
    table(&[
        // f'(x) = 1 - 1/(10⁴x) er 0 i 10⁻⁴, svært nær enden av definisjonsmengden.
        ("Bunnpunkt(x - ln(x)/10000)", "{(1/10000, 1/10000 + ln(10)/2500)}"),
        ("Terrassepunkt(x - ln(x)/10000)", "{}"),
        ("Toppunkt(sqrt(x) - 1000x)", "{(1/4000000, 1/4000)}"),
        ("Ekstremalpunkt(e^(-(100000x)^2))", "{Toppunkt = (0, 1)}"),
        ("Terrassepunkt(cbrt(100000x) - 100000x)", "{}"),
        ("Vendepunkt(x^2*ln(1000x))", "{(1/(1000*e^(3/2)), -3/(2000000*e^3))}"),
    ]);
}

#[test]
fn an_inequality_is_tested_where_the_values_can_be_told_apart() {
    table(&[
        // Verdiene blir 0 eller uendelig i flyttall langt fra null.
        ("Løs(e^(-x^2) > 0)", "{Alle(x)}"),
        ("Løs(e^(1000x) > 0)", "{Alle(x)}"),
        ("Løs(x*e^(-1000x) <= 0)", "{x <= 0}"),
        ("Løs(e^(2000x) - 3e^(1000x) > 1)", "{x > ln(3/2 + sqrt(13)/2)/1000}"),
        ("Løs(1/(1 + e^(-1000x)) > 1/2)", "{x > 0}"),
        ("Løs(x^2 + e^x > 0)", "{Alle(x)}"),
        ("Løs(3^x + x^2 < 0)", "{}"),
        ("Løs(sqrt(x) + e^x > 0)", "{x >= 0}"),
    ]);
}

/// `∛(x²)` er `x^(2/3)`, som er positiv også for negative `x`, og fører ikke til et søk.
#[test]
fn the_cube_root_of_a_square_is_a_power() {
    table(&[
        ("Ekstremalpunkt(cbrt(x^2) - x)", "{Bunnpunkt = (0, 0), Toppunkt = (8/27, 4/27)}"),
        ("Ekstremalpunkt(x - 3*cbrt((x - 1)^2))", "{Toppunkt = (1, 1), Bunnpunkt = (9, -3)}"),
        (
            "Ekstremalpunkt((2x^3 - x)/cbrt(x))",
            "{Bunnpunkt = (-sqrt(2)/4, -3/8), Bunnpunkt = (sqrt(2)/4, -3/8)}",
        ),
        ("Løs(x^(2/3) = x)", "{x = 0, x = 1}"),
        ("Løs(sqrt(x) = cbrt(x))", "{x = 0, x = 1}"),
        ("Løs((x - 1)^(2/3) = x - 1)", "{x = 1, x = 2}"),
        ("Løs(x^(2/3) - x > 0)", "{x < 0, 0 < x < 1}"),
        ("Forenkle(cbrt(x^2))", "x^(2/3)"),
        ("Forenkle(cbrt(x)^2)", "x^(2/3)"),
    ]);
}

/// En odde rot av noe negativt vokser mot minus uendelig, uansett konstanten ved siden av.
#[test]
fn odd_roots_grow_in_both_directions() {
    table(&[
        ("Grense(x^(2/3) - 1000; x, -∞)", "∞"),
        ("Grense(cbrt(x) - 1000; x, -∞)", "-∞"),
        ("Grense(1/x^(2/3) - 1000; x, 0)", "∞"),
        ("Asymptote(1/x^(2/3) - 1000)", "{x = 0, y = -1000}"),
    ]);
}

/// En falsk rot er falsk også når den nesten stemmer, og et vilkår som er oppfylt med svært lite,
/// er oppfylt.
#[test]
fn a_small_difference_is_not_zero() {
    table(&[
        // x² ≥ 1 og x = 1 + 10⁻⁸ samtidig: begge leddene er positive, så summen er aldri 0.
        ("Løs(sqrt(x^2 - 1) + abs(x - 1 - 10^(-8)) = 0)", "{}"),
        ("Løs(sqrt(x^2 + 10^(-14)) = x)", "{}"),
        ("Løs(sqrt(x) = -10^(-9)*x)", "{x = 0}"),
        (
            "Løs({sqrt(x) = y, y = x + 10^(-7)})",
            "{{x = 4999999/10000000 - sqrt(24999990)/10000, \
             y = sqrt(4999999/10000000 - sqrt(24999990)/10000)}, \
             {x = 4999999/10000000 + sqrt(24999990)/10000, \
             y = sqrt(4999999/10000000 + sqrt(24999990)/10000)}}",
        ),
    ]);
}

/// Tapte siffer i flere ledd etter hverandre blir til avrunding som ikke er et fortegn: roten står som
/// `216√323·cos(…) + 1944`, trekkes fra 3 og settes i en nevner.
#[test]
fn rounding_is_not_a_sign() {
    for (input, count) in
        [("Løs(sqrt(x/2)/cbrt(3 - x) = 3)", 1), ("Løs(sqrt(2*x)/cbrt(3 - x) = 6)", 1)]
    {
        let shown = answer(input);
        assert_eq!(shown.matches("x = ").count(), count, "{input}: {shown}");
    }
}
