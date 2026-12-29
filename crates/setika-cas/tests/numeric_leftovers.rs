//! Kjente numeriske rester etter kodegjennomgangen 3. desember 2026 (e6019582:docs/review/2026-12-03,
//! STATUS.md «Kjente rester», CAS-3 og CAS-6).

mod common;

use setika_cas::{CasError, Mode, eval_command};
use setika_expr::{EmptyEnv, Expr, eval_f64, parse, to_text};

fn run(input: &str) -> Result<String, CasError> {
    let expr = parse(input).unwrap_or_else(|e| panic!("{input}: {e}"));
    let Expr::Call { name, args } = expr else { panic!("ikke en kommando: {input}") };
    let args = common::on_domain(&name, args);
    // Under nextest måles tidsbudsjettet i CPU-tid (`budget::clock`), så last fra andre prosesser
    // gir ikke `cas.tooLarge`.
    eval_command(&name, &args, Mode::Exact).map(|e| to_text(&e))
}

fn shown(input: &str) -> String {
    run(input).unwrap_or_else(|e| format!("FEIL: {e}"))
}

fn exact(table: &[(&str, &str)]) {
    let failures: Vec<String> = table
        .iter()
        .filter(|(input, expected)| shown(input) != *expected)
        .map(|(i, e)| format!("{i}\n    ventet: {e}\n    fikk:   {}", shown(i)))
        .collect();
    assert!(failures.is_empty(), "{} avvik:\n{}", failures.len(), failures.join("\n"));
}

/// Svaret skal være en feilmelding (eller den tomme mengden), aldri et punkt.
fn no_answer(inputs: &[&str]) {
    let failures: Vec<String> = inputs
        .iter()
        .filter_map(|i| match run(i) {
            Ok(got) if got != "{}" => Some(format!("{i} => {got}")),
            _ => None,
        })
        .collect();
    assert!(failures.is_empty(), "{} gale svar:\n{}", failures.len(), failures.join("\n"));
}

// Spisser utenfor origo.

#[test]
fn cusps_away_from_the_origin_are_minima() {
    exact(&[
        ("Ekstremalpunkt(abs(x - 1)^(1/6), -5, 5)", "{Bunnpunkt = (1, 0)}"),
        // Den deriverte skrives ut som `e^(2x)/6 - e^x/3`, som er ren avrundingsstøy ved spissen.
        ("Ekstremalpunkt(abs(e^x - 2)^(1/6), -5, 5)", "{Bunnpunkt = (ln(2), 0)}"),
        ("Ekstremalpunkt(abs(e^x - 2), -5, 5)", "{Bunnpunkt = (ln(2), 0)}"),
        ("Ekstremalpunkt(sqrt(abs(e^x - 2)), -5, 5)", "{Bunnpunkt = (ln(2), 0)}"),
        // Så bratt at avstanden til spissverdien ennå er stor helt inntil.
        ("Ekstremalpunkt(abs(x - 1)^(1/20))", "{Bunnpunkt = (1, 0)}"),
        ("Ekstremalpunkt(abs(x - 1)^(1/40), 0, 3)", "{Bunnpunkt = (1, 0)}"),
    ]);
}

/// Der spissen bare finnes numerisk, er verdien der likevel kjent: argumentet er null.
#[test]
fn a_numeric_cusp_has_the_exact_value_in_the_cusp() {
    exact(&[
        // Et eksakt nullpunkt i intervallet er eksakt også som spiss.
        ("Ekstremalpunkt(abs(cos(x))^(1/6), 1, 2)", "{Bunnpunkt = (π/2, 0)}"),
        // `x = 0` i enden er et toppunkt: der snur argumentet, som er negativt.
        ("Ekstremalpunkt(abs(e^x - x - 2)^(1/6), 0, 3)", "{Bunnpunkt = (1.14619322062, 0)}"),
    ]);
}

#[test]
fn jumps_are_still_not_extrema() {
    exact(&[
        ("Ekstremalpunkt(x^2 + abs(x - 1)/(x - 1), 0.5, 2)", "{}"),
        ("Ekstremalpunkt(abs(x - 1)^(1/6) + 3, -5, 5)", "{Bunnpunkt = (1, 3)}"),
    ]);
}

// Hull og små verdier.

#[test]
fn holes_in_tiny_functions_are_not_roots() {
    no_answer(&[
        "Nullpunkt((x - sqrt(2))/(10^12 (x^2 - 2)), 0, 3)",
        "Nullpunkt((x - sqrt(2))/(10^13 (x^2 - 2)), 0, 3)",
        "Løs((x - sqrt(2))/(10^13 (x^2 - 2)) = 0, 0 <= x <= 3; x)",
        "Løs((x - sqrt(2))/(10^13 (x^2 - 2)) = 0)",
        "Løs((x - sqrt(2))^2/(x^2 - 2) = 0, 0 <= x <= 3; x)",
        "Løs((x - 1)^2/(x - 1) = 0, 0 <= x <= 3; x)",
        "Løs((x - pi)^2/sin(x) = 0, 1 <= x <= 5; x)",
        "Løs((x - 1)^3/(x - 1)^2 = 0, 0 <= x <= 3; x)",
    ]);
}

#[test]
fn small_positive_functions_have_no_roots() {
    no_answer(&[
        "Løs((x^2 + 1)*e^(-40) = 0)",
        "Nullpunkt(((x - 0.3)^2 + 1)*e^(-40), -1, 1)",
        "Nullpunkt(cos(x)^2*e^(-40) + e^(-45), 0, 3)",
        "Nullpunkt(sqrt(x - 1)/10^13 + 10^(-14), 0, 3)",
    ]);
}

#[test]
fn real_roots_near_poles_and_edges_survive_the_hole_check() {
    exact(&[
        ("Løs((x - 10^(-11))/x = 0, -1 <= x <= 1; x)", "{x = 1/100000000000}"),
        ("Løs((x - 1)/(x - 1.001) = 0, 0 <= x <= 3; x)", "{x = 1}"),
        ("Nullpunkt(sqrt(x - 1)/10^13, 0, 3)", "{x = 1}"),
        ("Nullpunkt((x - sqrt(2))*e^(-30), 0, 3)", "{x = sqrt(2)}"),
        ("Nullpunkt((x - 0.3)^2*e^(-40), -1, 1)", "{x = 3/10}"),
        ("Nullpunkt(sqrt(x) - x, -1, 2)", "{x = 0, x = 1}"),
    ]);
}

fn refused_with(inputs: &[&str], code: &str) {
    for input in inputs {
        match run(input) {
            Err(e) => assert_eq!(e.message().code, code, "{input}"),
            Ok(got) => panic!("{input} => {got}"),
        }
    }
}

// CAS-3.

/// Overløp etter to tierpotenser: da finnes det ikke nok prøver til å si at noe vokser.
#[test]
fn cas3_overflow_is_not_divergence() {
    for input in ["Grense((1 + 1/x)^(x^2)/e^x; x, inf)", "Grense((1 + 2/x)^(x^2)/e^(2x); x, inf)"] {
        let got = run(input);
        assert!(got.is_err(), "{input}: {got:?}");
    }
    exact(&[("Grense(ln(x); x, 0)", "-∞"), ("Grense((1 + 1/x)^x; x, inf)", "e")]);
}

// CAS-6.

fn close(input: &str, expected: f64) {
    match run(input) {
        Err(_) => {}
        Ok(got) => {
            let v = eval_f64(&parse(&got).unwrap(), &EmptyEnv).unwrap();
            assert!((v - expected).abs() <= 1e-9 * expected.abs(), "{input}: {got} != {expected}");
        }
    }
}

/// En smal topp sammen med annet innhold: den deriverte har ingen eksakte nullpunkter, og begge
/// oppdelingene overså toppen.
#[test]
fn cas6_narrow_peaks_beside_other_content() {
    let peak = (std::f64::consts::PI / 1e6).sqrt();
    let narrow = (std::f64::consts::PI / 1e8).sqrt();
    let c = "(x - 7.123456)";
    for (input, expected) in [
        (
            format!("Integral(e^(-10^6 {c}^2) + 1/(1 + x^2); x, -900, 1000)"),
            peak + 1000f64.atan() + 900f64.atan(),
        ),
        (
            format!("Integral(e^(-10^6 {c}^2) + e^(-x^2); x, -900, 1000)"),
            peak + std::f64::consts::PI.sqrt(),
        ),
        (format!("Integral(e^(-10^6 {c}^2) + x/10; x, -900, 1000)"), peak + 9500.0),
        (format!("Integral(e^(-10^8 {c}^2) + sin(x); x, 0, 1000)"), narrow + 1.0 - 1000f64.cos()),
        (format!("Integral(e^(-10^8 {c}^2) + floor(x); x, 0, 10)"), narrow + 45.0),
        (format!("Integral(e^(-10^8 {c}^2) + abs(x); x, -900, 1000)"), narrow + 905000.0),
        (
            format!("Integral(e^(-10^6 {c}^2 + sin(x)/10^9) + 1; x, -900, 1000)"),
            peak * (1.0 + 7.123456f64.sin() / 1e9) + 1900.0,
        ),
    ] {
        assert!(run(&input).is_ok(), "{input}: {}", shown(&input));
        close(&input, expected);
    }
}

// Funksjoner som er null på et helt intervall.

/// Meldingskoden og grensene i avslaget.
fn stretch(input: &str, code: &str, from: &str, to: &str) {
    let Err(e) = run(input) else { panic!("{input}: {}", shown(input)) };
    let message = e.message();
    assert_eq!(message.code, code, "{input}");
    let expected = setika_expr::msg!("cas.zeroOnInterval", from = from, to = to);
    assert_eq!(message.params, expected.params, "{input}");
}

#[test]
fn a_function_that_is_zero_on_a_stretch_says_so() {
    for (input, from, to) in [
        ("Nullpunkt(nroot(abs(x) - x, 3), -5.5, 6.25)", "0", "6.25"),
        ("Nullpunkt(abs(x - 1) + abs(x - 2) - 1, -5, 5)", "1", "2"),
        ("Nullpunkt(floor(x) - 1, -3, 3)", "1", "2"),
        // Før: bare `x = -2`, selv om hele `[-5, 1]` er nullpunkter.
        ("Nullpunkt(max(x - 1, 0) (x + 2), -5, 5)", "-5", "1"),
        ("Nullpunkt(max(x, 0) max(-x, 0), -3, 3)", "-3", "0"),
        ("Nullpunkt(x - x, 0, 1)", "0", "1"),
    ] {
        stretch(input, "cas.zeroOnInterval", from, to);
    }
    // E33: ulikhetene gir stykket eksakt, så meldingen trengs ikke her.
    assert_eq!(shown("Løs(abs(x) = x, -5 <= x <= 5; x)"), "{0 <= x <= 5}");
    stretch("Løs(sign(x) = 1, -3 <= x <= 3; x)", "cas.holdsOnInterval", "0", "3");
}

/// Underflyt gir prøver med verdien null uten at funksjonen er det.
#[test]
fn underflow_is_not_a_zero_stretch() {
    for input in [
        "Nullpunkt(e^(-x^2), 30, 40)",
        "Nullpunkt(abs(e^(-x^2)), 30, 40)",
        "Nullpunkt(sign(e^(-x^2)), 30, 40)",
        "Nullpunkt(max(0, e^(-x^2)), 30, 40)",
        "Nullpunkt(max(e^(-x^2), 0), 30, 40)",
        "Nullpunkt(floor(-e^(-x^2)), 30, 40)",
        // Argumentet er negativt, men underflyter til `-0`.
        "Nullpunkt(abs((x - 100) e^(-x^2)) - (x - 100) e^(-x^2), 30, 40)",
        "Nullpunkt(abs(x) - x, -5, -1)",
    ] {
        if let Err(e) = run(input) {
            // Med definisjonsmengden på funksjonen løses likningen først eksakt, og en ulikhet som
            // `|u| - u = 0` har da uendelig mange løsninger utenfor mengden.
            let code = e.message().code;
            assert!(
                code == "cas.noSolutionInInterval" || code == "cas.infinitelyManySolutions",
                "{input}: {code}"
            );
        } else {
            assert_eq!(shown(input), "{}", "{input}");
        }
    }
}

// Endepunkter.

/// Et intervall velger ut punktene til funksjonen selv, endepunktene medregnet, også der
/// flyttallene bare nesten treffer dem. `(0, 0)` er et bunnpunkt for `|sin x|`; før manglet
/// `(π, 0)` i andre enden. Periodiske funksjoner har eksakte punkter i intervallet (generell
/// løsning med heltallsparameter), ikke desimaltall.
#[test]
fn local_extrema_exclude_both_endpoints() {
    exact(&[
        ("Ekstremalpunkt(abs(sin(x)), 0, pi)", "{Toppunkt = (π/2, 1)}"),
        ("Ekstremalpunkt(abs(sin(x)), -pi, 0)", "{Toppunkt = (-π/2, 1)}"),
        ("Ekstremalpunkt(sin(x), 0, pi/2)", "{}"),
        ("Ekstremalpunkt(sin(x), pi/2, 3)", "{}"),
        ("Ekstremalpunkt(e^x - 2x, 0, ln(2))", "{}"),
        ("Nullpunkt(sin(x), 0, pi)", "{x = 0, x = π}"),
        ("Nullpunkt(cos(x), 0, pi/2)", "{x = π/2}"),
        // Lukket definisjonsmengde: der `f` er størst eller minst fordi intervallet slutter, er
        // endepunktet et topp- eller bunnpunkt.
        ("Ekstremalpunkt(x^2, 1, 3)", "{}"),
        ("Ekstremalpunkt(x, 0, 1)", "{}"),
        ("Ekstremalpunkt(sqrt(x), 0, 3)", "{}"),
    ]);
    no_answer(&["Nullpunkt(x - 1, 0, 1 - 10^(-8))", "Nullpunkt(sin(x)/(x - pi), 1, pi)"]);
}

// Høye potenser av røtter og flate polynomknekker.

/// Nevneren i den deriverte er én generator i potens over 100, og trenger ingen faktorisering.
#[test]
fn small_root_exponents_are_not_too_large() {
    exact(&[
        ("Ekstremalpunkt(abs(x - 1)^(1/100), -5, 5)", "{Bunnpunkt = (1, 0)}"),
        ("Ekstremalpunkt(abs(x - 1)^(1/100))", "{Bunnpunkt = (1, 0)}"),
        ("Ekstremalpunkt(abs(x - 1)^(1/51), -5, 5)", "{Bunnpunkt = (1, 0)}"),
        ("Deriver(abs(x - 1)^(1/100))", "(x/100 - 1/100)/abs(x - 1)^(199/100)"),
    ]);
}

/// Flate knekkpunkter i polynomer regnes eksakt i tusenvis av punkter. Med brøkregning tok de
/// 3,5–4 s mot et budsjett på 4 s, og de to siste ble avvist som for store.
#[test]
fn flat_polynomial_kinks_are_well_within_the_budget() {
    exact(&[
        ("Ekstremalpunkt(sqrt(abs(x^2 - 2x + 1)), 0, 3)", "{Bunnpunkt = (1, 0)}"),
        ("Ekstremalpunkt(abs(x^4 - 4x^3 + 6x^2 - 4x + 1)^(1/3), 0, 3)", "{Bunnpunkt = (1, 0)}"),
        ("Ekstremalpunkt(abs(x^2 - 2)^5, 0, 3)", "{Bunnpunkt = (sqrt(2), 0)}"),
        ("Ekstremalpunkt(abs((x - 1)^5), 0, 3)", "{Bunnpunkt = (1, 0)}"),
        ("Ekstremalpunkt(abs(x^2 - 2)^7, 0, 3)", "{Bunnpunkt = (sqrt(2), 0)}"),
    ]);
}

// Begrensninger som står i LIMITATIONS.md.

/// Verdier under `10^-12` i en lukket kant, og dumper som går ned til flyttallsstøyen, kan ikke
/// skilles fra avrunding og meldes fortsatt som nullpunkter.
#[test]
fn offsets_below_rounding_noise_are_still_reported_as_roots() {
    // `NLøs` løser eksakt først: `sqrt(x - 1) = -10^(-13)` har ingen reell løsning, så den tomme
    // mengden er riktig. Et numerisk søk alene kunne bare meldt `x = 1`.
    exact(&[("Løs(sqrt(x - 1) + 10^(-13) = 0, 0 <= x <= 3; x)", "{}")]);
    // Det numeriske søket i et valgt intervall (biblioteket; kommandoen har ikke intervallet) kan
    // ikke skille et tillegg under `10^-12` fra avrunding. Med definisjonsmengden på funksjonen
    // løses likningen eksakt først og har da ingen reelle røtter.
    let f = parse("(x - 0.3)^2 + 10^(-18)").unwrap();
    let found = setika_cas::roots(&f, "x", Some((-1.0, 1.0))).unwrap();
    assert_eq!(found.iter().map(to_text).collect::<Vec<_>>(), ["x = 0.3"]);
    assert_eq!(shown("Nullpunkt((x - 0.3)^2 + 10^(-18), -1, 1)"), "{}");
}

// Andre ekstremalpunkter tett ved en knekk.

#[test]
fn a_minimum_close_beside_a_kink_is_not_replaced_by_the_kink() {
    exact(&[
        (
            "Ekstremalpunkt((x - 1 - 10^(-4))^2 + abs(x - 1)/10^5, 0, 3)",
            "{Bunnpunkt = (200019/200000, 39/40000000000)}",
        ),
        (
            "Ekstremalpunkt((x - 1 - 10^(-5))^2 + abs(x - 1)/10^6, 0, 3)",
            "{Bunnpunkt = (2000019/2000000, 39/4000000000000)}",
        ),
        // Flate knekkpunkter har støy tett ved, og den skal fortsatt forkastes.
        ("Ekstremalpunkt(abs(e^x - 2)^3, -5, 5)", "{Bunnpunkt = (ln(2), 0)}"),
        ("Ekstremalpunkt(abs(ln(x) - 1)^3, 1, 5)", "{Bunnpunkt = (e, 0)}"),
    ]);
}

// Dokumenterte begrensninger (LIMITATIONS.md). Testene låser oppførselen, også der den er gal.

#[test]
fn an_extremum_inside_the_kink_margin_is_reported_in_the_kink() {
    exact(&[(
        "Ekstremalpunkt((x - 1 - 10^(-7))^2 + abs(x - 1)/10^8, 0, 3)",
        "{Bunnpunkt = (1, 1/100000000000000)}",
    )]);
}

#[test]
fn a_flat_kink_found_numerically_is_a_minimum() {
    // Bunnpunktet i `(1.14619322062, 0)` må finnes selv om den deriverte er avrundingsstøy rundt det.
    exact(&[("Ekstremalpunkt(abs(e^x - x - 2)^3, 0, 3)", "{Bunnpunkt = (1.14619322062, 0)}")]);
}

#[test]
fn a_very_flat_cusp_is_not_a_jump() {
    exact(&[("Ekstremalpunkt(abs(x - 1)^(1/200), -5, 5)", "{Bunnpunkt = (1, 0)}")]);
}

#[test]
fn a_real_root_beside_a_pole_is_confirmed_symbolically() {
    // Roten er `1 + e^(-28)`, omtrent `7·10^-13` fra kanten.
    exact(&[("Løs(ln(x - 1) + 28 = 0, 0 <= x <= 3; x)", "{x = (1 + e^28)/e^28}")]);
}

/// En smal topp der et indre uttrykk (`ln(x/c)`, `sqrt(x) - 3`, `ln(x) - 2`) er null eller snur,
/// ved siden av innhold uten kjente topper. Ga før svar uten toppen.
#[test]
fn cas6_narrow_peaks_in_composed_expressions() {
    let width = (std::f64::consts::PI / 1e8).sqrt();
    // Arealet under `e^(-10^8 ln(x/c)^2)` er `c·sqrt(π/10^8)·e^(1/(4·10^8))`.
    let log_peak = |c: f64| c * width * (0.25e-8f64).exp();
    for (input, expected) in [
        (
            "Integral(e^(-10^8 ln(x/7.123456)^2) + abs(x)/10^6; x, 1, 1000)",
            log_peak(7.123456) + (1e6 - 1.0) / 2e6,
        ),
        (
            "Integral((x/7.123456)^(10^4 ln(7.123456/x)) + abs(x)/10^6; x, 1, 1000)",
            7.123456 * (std::f64::consts::PI / 1e4).sqrt() * (0.25e-4f64).exp() + (1e6 - 1.0) / 2e6,
        ),
        // Toppen ligger der `ln(x) - 2` er null, med uttrykket i en nevner.
        (
            "Integral(1/(1 + 10^10 (ln(x) - 2)^2) + abs(x)/10^6; x, 1, 1000)",
            // Halene gjør at det ikke finnes en kort formel; regnet uavhengig med substitusjon.
            0.500_231_641_396,
        ),
    ] {
        assert!(run(input).is_ok(), "{input}: {}", shown(input));
        close(input, expected);
    }
}

/// Integralet finnes, men avrundingen i `atan(x) - 1` er for stor for feilkravet. Meldingen
/// skal ikke påstå at det divergerer.
#[test]
fn a_narrow_peak_with_cancellation_is_refused_as_imprecise() {
    refused_with(
        &["Integral(e^(-10^12 (atan(x) - 1)^2 - 1); x, -900, 1000)"],
        "cas.integralImprecise",
    );
}

/// Integrerbare singulariteter inne i intervallet som kvadraturen ikke klarer, divergerer ikke.
#[test]
fn integrable_singularities_are_not_called_divergent() {
    // Med kjent nullpunkt deles integralet ved abs og regnes eksakt (G3).
    exact(&[("Integral(1/sqrt(abs(x - sqrt(2))); x, 0, 3)", "2*2^(1/4) + 2*sqrt(3 - sqrt(2))")]);
    refused_with(&["Integral(1/sqrt(abs(e^x - x - 2)); x, 0, 3)"], "cas.integralImprecise");
}

#[test]
fn real_divergence_is_still_called_divergent() {
    for input in [
        "Integral(1/abs(x - sqrt(2)); x, 0, 3)",
        "Integral(1/(x - sqrt(2))^2; x, 0, 3)",
        "Integral(1/abs(sin(x) - x/2); x, 1, 3)",
        "Integral(1/abs(cos(x) - x)^(3/2); x, 0, 3)",
        "Integral(1/abs(e^x - x - 2); x, 0, 3)",
        "Integral(1/x; x, 0, 1)",
    ] {
        assert_eq!(run(input), Err(CasError::DivergentIntegral), "{input}");
    }
}

#[test]
fn narrow_peaks_beyond_sixty_are_not_discarded() {
    // Integral over én periode er π + √π med relativ korreksjon under 10^-10.
    let period = std::f64::consts::PI + std::f64::consts::PI.sqrt();
    for n in [59, 60, 61, 100] {
        for extra in ["0", "x/1000"] {
            let input = format!("Integral(1+10^5*e^(-10^10*sin(x)^2)+{extra}; x,1,1+{n}π)");
            let end = 1.0 + f64::from(n) * std::f64::consts::PI;
            let expected =
                f64::from(n) * period + if extra == "0" { 0.0 } else { (end * end - 1.0) / 2000.0 };
            let got = run(&input).unwrap();
            let value = eval_f64(&parse(&got).unwrap(), &EmptyEnv).unwrap();
            assert!((value - expected).abs() < 1e-8 * expected, "{input}: {got} != {expected}");
        }
    }
}

#[test]
fn near_edge_search_stays_on_the_defined_side() {
    exact(&[("Løs(ln(x-1)+27+x=0,0<=x<=3; x)", "{x = 1.0000000000006914}")]);
    no_answer(&["Løs(1/(x-1)=0,0<=x<=3; x)", "Løs(ln(x-1)+27+x=0,0<=x<=1; x)"]);
}

#[test]
fn dense_unresolved_peaks_are_refused() {
    refused_with(&["Integral(1+10^5*e^(-10^10*sin(x)^2)+x/1000; x,1,1+2000π)"], "cas.narrowPeak");
}

#[test]
fn close_roots_are_not_printed_as_the_pole() {
    exact(&[
        ("Nullpunkt(ln(x-1)+27+x)", "{x = 1.0000000000006914}"),
        ("Løs(ln(x-1)+27+x=0; x)", "{x = 1.0000000000006914}"),
        ("Løs(1/(x-1)-10^13=0,0<=x<=3; x)", "{x = 10000000000001/10000000000000}"),
    ]);
}

#[test]
fn quadratic_log_boundary_isolated_on_the_defined_side() {
    exact(&[("Løs(ln(x^2-1)+27+x=0,0<=x<=3; x)", "{x = 1.0000000000003457}")]);
    no_answer(&["Løs(ln(x^2-1)+27+x=0,0<=x<=1; x)"]);
}

#[test]
fn cubic_extrema_with_an_interval_keep_only_interior_points() {
    exact(&[
        ("Ekstremalpunkt(x^3-3*x+5,0,20)", "{Bunnpunkt = (1, 3)}"),
        ("Ekstremalpunkt(x^3-3*x+5,-20,0)", "{Toppunkt = (-1, 7)}"),
    ]);
}

#[test]
fn roots_next_to_irrational_domain_edges() {
    let answer = shown("Løs(ln(x^2-2)+27+x=0,0<=x<=3; x)");
    let x = answer
        .trim_start_matches("{x = ")
        .trim_end_matches('}')
        .parse::<f64>()
        .unwrap_or_else(|_| panic!("{answer}"));
    // Roten ligger 1e-12 fra kanten. Svaret er rundet mot innsiden med appens ti siffer (E59 F6),
    // så det ligger i definisjonsmengden og ikke på den andre siden av kanten.
    assert!(x > 2.0_f64.sqrt() && x - 2.0_f64.sqrt() < 1e-9, "{answer}");
    no_answer(&["Løs(ln(x^2-2)+27+x=0,0<=x<=1.4; x)"]);
}

#[test]
fn higher_degree_factors_and_edges() {
    for d in [4, 5, 9, 12] {
        let input = format!("Faktoriser(x^{}+6*x^{d}-x^2+9)", 2 * d);
        let s = shown(&input);
        assert!(
            s.contains(&format!("(x^{d} - x + 3)")) && s.contains(&format!("(x^{d} + x + 3)")),
            "{s}"
        );
    }
    let root = shown("Løs(ln(x^3-1)+27+x=0,0<=x<=3; x)");
    assert!(root.starts_with("{x = 1.00000000000023"), "{root}");
    assert_eq!(shown("Løs((ln(x^3-1)+27+x)^2=0,0<=x<=3; x)"), root);
    no_answer(&["Løs(ln(x^3-1)+27+x=0,0<=x<=1; x)"]);
}

#[test]
fn cubic_factors_without_rational_roots() {
    exact(&[("Faktoriser(x^6+2*x^3-x^2+1)", "(x^3 - x + 1)*(x^3 + x + 1)")]);
}

#[test]
fn primitives_match_the_integrand() {
    struct At(f64);
    impl setika_expr::Env for At {
        fn var(&self, name: &str) -> Option<f64> {
            (name == "x").then_some(self.0)
        }
    }
    for input in [
        "sqrt(x^2+1)",
        "sqrt(1-x^2)",
        "sin(ln(x))",
        "cos(ln(2*x+3))",
        "x*abs(x)",
        "sin(x)^4",
        "cos(2*x+1)^4",
        "sin(x)^2*cos(x)^2",
        "1/(x^2+1)^2",
        "(3*x+1)/(2*x^2+x+1)^2",
        "x/(x^4+1)",
        "(x^3+x)/(x^4+2*x^2+3)",
    ] {
        let f = parse(input).unwrap();
        let primitive = shown(&format!("Integral({input})"));
        let g = parse(&primitive).unwrap_or_else(|_| panic!("{input}: {primitive}"));
        for x in [-0.7, 0.2, 0.85] {
            if x < 0. && input == "sin(ln(x))" {
                continue;
            }
            let value = |t| eval_f64(&g, &At(t)).unwrap();
            let slope = (value(x + 1e-5) - value(x - 1e-5)) / 2e-5;
            assert!(
                (slope - eval_f64(&f, &At(x)).unwrap()).abs() < 1e-7,
                "{input}: {primitive} at {x}"
            );
        }
    }
}

#[test]
fn cubic_irrational_edge() {
    let answer = shown("Løs(ln(x^3-2)+27+x=0,0<=x<=3; x)");
    let x = answer
        .trim_start_matches("{x = ")
        .trim_end_matches('}')
        .parse::<f64>()
        .unwrap_or_else(|_| panic!("{answer}"));
    assert!((x - 2.0_f64.cbrt()).abs() < 1e-10, "{answer}");
    no_answer(&["Løs(ln(x^3-2)+27+x=0,0<=x<=1.25; x)"]);
}

#[test]
fn sparse_composition() {
    let answer = shown("Faktoriser(x^18+5*x^9+6)");
    assert!(answer.contains("x^9 + 2") && answer.contains("x^9 + 3"), "{answer}");
}
