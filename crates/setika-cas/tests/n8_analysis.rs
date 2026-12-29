//! N8: analyse som manglet i NDLA-evalen (liste-regning, rotuttrykk, uegentlige integraler, rekker
//! og funksjonsdrøfting med parameter). Tallene er egne.

use setika_cas::{CasError, Mode, clear_approximation, eval_command, was_approximated};
use setika_expr::commands::ListOp;
use setika_expr::{Expr, parse, to_text};

/// Svaret som tekst (eller feilkoden), og om det er en tilnærming.
fn run(input: &str) -> (String, bool) {
    let expr = parse(input).unwrap_or_else(|e| panic!("{input}: {e}"));
    let Expr::Call { name, args } = expr else { panic!("ikke en kommando: {input}") };
    clear_approximation();
    let out = match eval_command(&name, &args, Mode::Exact) {
        Ok(e) => to_text(&e),
        Err(CasError::NoLimit) => "noLimit".into(),
        Err(e) => e.message().code.to_string(),
    };
    (out, was_approximated())
}

fn shown(input: &str) -> String {
    let (out, approximated) = run(input);
    assert!(!approximated, "{input}: svaret er en tilnærming ({out})");
    out
}

// Gruppe 2: liste-regning.

/// Oppsummeringen av `items`, med tallverdiene slik lista gir dem.
fn reduced(op: ListOp, items: &[&str]) -> String {
    let items: Vec<Expr> = items.iter().map(|e| parse(e).unwrap()).collect();
    let values: Vec<f64> =
        items.iter().map(|e| setika_expr::eval_f64(e, &setika_expr::EmptyEnv).unwrap()).collect();
    match setika_cas::reduce(op, &items, &values) {
        Ok(e) => to_text(&e),
        Err(e) => e.message().code.to_string(),
    }
}

/// #209: like verdier som er skrevet ulikt, er like, også med logaritmer og vinkelfunksjoner.
#[test]
fn equal_values_written_differently_have_an_order() {
    for [a, b] in [
        ["ln(6)", "ln(2)+ln(3)"],
        ["lg(4)", "2*lg(2)"],
        ["lg(50)+lg(2)", "2"],
        ["log(2, 6)", "1+log(2, 3)"],
        ["2*2^sqrt(2)", "2^(1+sqrt(2))"],
        ["sin(pi/9)", "sin(8*pi/9)"],
        ["cos(pi/9)", "sin(7*pi/18)"],
        ["tan(7*pi/36)", "sin(7*pi/36)/cos(7*pi/36)"],
        ["cos(pi/5)", "(1+sqrt(5))/4"],
        ["sin(pi/7)", "cos(5*pi/14)"],
        ["atan(1/2)+atan(1/3)", "pi/4"],
        ["asin(3/10)+acos(3/10)", "pi/2"],
        ["sqrt(3+2*sqrt(2))", "1+sqrt(2)"],
    ] {
        for op in [ListOp::Min, ListOp::Max, ListOp::Median, ListOp::Range] {
            for items in [[a, b], [b, a]] {
                assert_ne!(reduced(op, &items), "list.orderUndecided", "{items:?}");
            }
        }
        assert_eq!(reduced(ListOp::Min, &[a, "-1", b]), "-1");
    }
}

/// #209: verdier som er ulike, men like som flyttall, ordnes riktig, eller gir en feil.
#[test]
fn close_values_are_never_in_the_wrong_order() {
    for [less, more] in [
        ["10^100", "sqrt(10^200+1)"],
        ["9007199254740992", "9007199254740993"],
        ["20*ln(10)", "ln(10^20+1)"],
        ["cos(1/10^50)", "1"],
        ["sin(1/10^20)", "1/10^20"],
        ["0", "e^(-1000)"],
        ["1", "1+e^(-3000)"],
        ["e^(pi*sqrt(163))", "640320^3+744"],
    ] {
        let text = |e: &str| to_text(&setika_cas::simplify(&parse(e).unwrap()).unwrap());
        for items in [[less, more], [more, less]] {
            assert_eq!(reduced(ListOp::Min, &items), text(less), "{items:?}");
            assert_eq!(reduced(ListOp::Max, &items), text(more), "{items:?}");
        }
    }
    let undecided = ["1", "1+e^(-3000)-e^(-3001)"];
    assert_eq!(reduced(ListOp::Max, &undecided), "list.orderUndecided");
}

#[test]
fn lists_work_elementwise_with_a_number() {
    assert_eq!(shown("Forenkle({4, 5, 6} * 10)"), "{40, 50, 60}");
    assert_eq!(shown("Forenkle({1, 2, 3} + 1)"), "{2, 3, 4}");
    assert_eq!(shown("Forenkle(10 - {1, 2, 3})"), "{9, 8, 7}");
    assert_eq!(shown("Forenkle({2, 5} ^ 2)"), "{4, 25}");
    assert_eq!(shown("Forenkle(-{1, 2})"), "{-1, -2}");
}

#[test]
fn lists_work_elementwise_with_lists() {
    assert_eq!(shown("Forenkle({1, 2, 3, 4} * {2, 5, 8, 1} / 10)"), "{1/5, 1, 12/5, 2/5}");
}

#[test]
fn lists_of_different_length_give_a_code() {
    assert_eq!(run("Forenkle({1, 2} + {1, 2, 3})").0, "cas.listLength");
}

// Gruppe 3: rotuttrykk.

#[test]
fn integrals_of_roots_of_powers() {
    assert_eq!(shown("Integral(sqrt(x^5); x)"), "2*x^(7/2)/7");
    assert_eq!(shown("Integral(nroot(x^3, 4); x)"), "4*x^(7/4)/7");
    assert_eq!(shown("Integral(1/sqrt(x^3); x)"), "-2/sqrt(x)");
    assert_eq!(shown("Integral(sqrt(x^3); x, 0, 4)"), "64/5");
}

#[test]
fn integrals_of_roots_with_a_square_factor() {
    assert_eq!(shown("Integral(sqrt(x^2 - 5 x^4); x, 0, 1/sqrt(5))"), "1/15");
}

#[test]
fn an_antiderivative_undefined_where_the_integrand_is_continuous_is_not_given() {
    // `abs(x)·(…)/x` er 0/0 i x = 0, og integranden er kontinuerlig der.
    assert_eq!(run("Integral(sqrt(x^2 - 5 x^4); x)").0, "cas.cannotIntegrate");
    // Et bestemt integral over punktet regnes likevel riktig: 2·(1 − (4/9)^(3/2))/15 = 38/405.
    assert_eq!(shown("Integral(sqrt(x^2 - 5 x^4); x, -1/3, 1/3)"), "38/405");
    assert_eq!(shown("Integral(sqrt(x^2 - 5 x^4); x, 0, 1/3)"), "19/405");
    assert_eq!(shown("Integral(sqrt(x^2 - 5 x^4); x, -1/4, 1/3)"), "46/405 - 11*sqrt(11)/960");
}

#[test]
fn a_complex_antiderivative_of_a_real_integrand_is_refused() {
    assert_eq!(run("Integral(sqrt(x^3 - x^2); x)").0, "cas.cannotIntegrate");
}

// Gruppe 4: uegentlige integraler.

#[test]
fn gaussian_integrals_over_infinite_intervals() {
    assert_eq!(shown("Integral(e^(-x^2); x, -inf, inf)"), "sqrt(π)");
    assert_eq!(shown("Integral(e^(-x^2); x, 0, inf)"), "sqrt(π)/2");
    assert_eq!(shown("Integral(x^2 e^(-x^2); x, -inf, inf)"), "sqrt(π)/2");
    assert_eq!(shown("Integral(x^3 e^(-x^2); x, -inf, 0)"), "-1/2");
    assert_eq!(shown("Integral(1/sqrt(2 π) e^(-x^2 / 2); x, -inf, inf)"), "1");
}

#[test]
fn a_shifted_and_scaled_gaussian_has_its_exact_value() {
    // ∫ e^(-2x² + 3x) dx = sqrt(π/2)·e^(9/8)
    assert_eq!(shown("Integral(e^(-2 x^2 + 3 x); x, -inf, inf)"), "sqrt(2)*sqrt(π)*e^(9/8)/2");
    // Forventningsverdien i en normalfordeling med midtpunkt 3 og spredning 2.
    assert_eq!(shown("Integral(x e^(-(x - 3)^2/8); x, -inf, inf)"), "6*sqrt(2)*sqrt(π)");
    // Med `b ≠ 0` gir en halv linje ikke en lukket form.
    assert_eq!(run("Integral(e^(-x^2 + x); x, 0, inf)").0, "cas.improperUnknown");
}

#[test]
fn a_gaussian_with_unknown_sign_is_not_guessed() {
    assert_eq!(run("Integral(e^(-a x^2); x, -inf, inf)").0, "cas.improperUnknown");
}

#[test]
fn a_divergent_tail_is_reported() {
    assert_eq!(run("Integral((x + 2)/sqrt(x^4 + x); x, 1, inf)").0, "cas.divergentIntegral");
    assert_eq!(run("Integral(sqrt(x)/(x + 1); x, 1, inf)").0, "cas.divergentIntegral");
}

// Gruppe 5: rekker.

#[test]
fn zeta_values_and_telescoping_series() {
    assert_eq!(shown("Sum(1/n^2; n, 1, inf)"), "π^2/6");
    assert_eq!(shown("Sum(1/n^4; n, 1, inf)"), "π^4/90");
    assert_eq!(shown("Sum(1/(n+1)^2; n, 1, inf)"), "π^2/6 - 1");
    assert_eq!(shown("Sum(1/(n*(n+1)); n, 1, inf)"), "1");
    assert_eq!(shown("Sum(1/(4 n^2 - 1); n, 1, inf)"), "1/2");
    assert_eq!(shown("Sum(1/(n^2 - 1); n, 2, inf)"), "3/4");
    assert_eq!(shown("Sum(1/(n*(n+1)); n, 1, N)"), "N/(N + 1)");
}

#[test]
fn a_far_lower_bound_gives_no_closed_form_instead_of_a_long_sum() {
    for input in [
        "Sum(1/n^2; n, 1000000000, inf)",
        "Sum((-1)^n / n^2; n, 1000000000, inf)",
        "Sum(1/(2 n - 1)^2; n, 1000000000, inf)",
    ] {
        assert_eq!(run(input).0, "cas.noClosedForm", "{input}");
    }
    // Under grensen gis svaret som før.
    assert!(shown("Sum(1/n^2; n, 100, inf)").starts_with("π^2/6 - "));
}

#[test]
fn a_term_that_is_undefined_in_the_range_before_cancelling_is_undefined() {
    // Første ledd (n = 1) er 0/0, så rekken har ingen verdi, selv om faktoren forkortes bort.
    for input in [
        "Sum((n - 1)/(n^3 - n^2); n, 1, inf)",
        "Sum((n - 1)/((n - 1) n^2); n, 1, inf)",
        "Sum((n - 1)/(n^3 - n^2); n, 1, N)",
    ] {
        assert_eq!(run(input).0, "cas.undefined", "{input}");
    }
    // Fra 2 er alle ledd definerte, og svaret er ζ(2) minus første ledd.
    assert_eq!(shown("Sum((n - 1)/(n^3 - n^2); n, 2, inf)"), "π^2/6 - 1");
}

#[test]
fn alternating_and_half_integer_series() {
    assert_eq!(shown("Sum((-1)^n / n^2; n, 1, inf)"), "-π^2/12");
    assert_eq!(shown("Sum(1/(2 n - 1)^2; n, 1, inf)"), "π^2/8");
    assert_eq!(shown("Sum((-1)^n / (n*(n+1)); n, 1, inf)"), "1 - 2*ln(2)");
}

#[test]
fn arithmetic_geometric_series() {
    assert_eq!(shown("Sum(n / 2^n; n, 1, inf)"), "2");
    assert_eq!(shown("Sum(n^2 / 2^n; n, 0, inf)"), "6");
    assert_eq!(shown("Sum(n^2 / 3^n; n, 2, inf)"), "7/6");
}

/// E63 (4): en endelig sum av polynom ganger `rⁿ` med symbolsk øvre grense har lukket form, og den
/// stemmer med summen av leddene for hver grense.
#[test]
fn finite_arithmetic_geometric_sums_have_a_closed_form() {
    assert_eq!(shown("Sum(n/2^n; n, 1, N)"), "-(N*(1/2)^N + 2*(1/2)^N - 2)");
    assert_eq!(shown("Sum(n*2^n; n, 3, N)"), "2*(N*2^N - 2^N - 4)");
    // Grensen og kvotienten kan hete hva som helst, også det motoren kunne brukt internt (R1).
    let cases = [
        ("n/2^n", "N", "r"),
        ("n^2*3^n", "N", "r"),
        ("(n + 1)*2^(-n)", "N", "r"),
        ("n^3*(-2)^n", "N", "r"),
        ("n*r^n", "N", "r"),
        ("n*2^n", "ρ", "r"),
        ("n*2^n", "τ", "r"),
        ("n*ρ^n", "N", "ρ"),
        ("n*ρ^n", "τ", "ρ"),
    ];
    for (term, bound, ratio) in cases {
        let general = parse(&format!("Sum({term}; n, 1, {bound})")).unwrap();
        let Expr::Call { name, args } = &general else { unreachable!() };
        let closed =
            eval_command(name, args, Mode::Exact).unwrap_or_else(|e| panic!("{term}: {e:?}"));
        for top in 0..=6 {
            let at = setika_cas::substitute(&closed, bound, &Expr::int(top)).unwrap();
            let at = setika_cas::substitute(&at, ratio, &Expr::int(5)).unwrap();
            let summed = format!("Sum({}; n, 1, {top})", term.replace(ratio, "5"));
            let summed = parse(&summed).unwrap();
            let Expr::Call { name, args } = &summed else { unreachable!() };
            let summed = eval_command(name, args, Mode::Exact).unwrap();
            assert!(
                setika_cas::same_value(&at, &summed),
                "{term} til {bound}, {bound} = {top}: {} ≠ {}",
                to_text(&at),
                to_text(&summed)
            );
        }
    }
}

#[test]
fn series_without_a_closed_form_or_that_diverge_give_codes() {
    assert_eq!(run("Sum(1/n; n, 1, inf)").0, "cas.seriesDiverges");
    assert_eq!(run("Sum(1/n^3; n, 1, inf)").0, "cas.noClosedForm");
    assert_eq!(run("Sum(1/(n^2 + 1); n, 1, inf)").0, "cas.noClosedForm");
}

#[test]
fn closed_forms_agree_with_partial_sums() {
    // Kontroll mot en sum av mange ledd, for rekker der svaret ikke er et enkelt tall.
    let sum = |f: &dyn Fn(f64) -> f64| (1..=200_000).map(|n| f(f64::from(n))).sum::<f64>();
    let close = |a: f64, b: f64| (a - b).abs() < 1e-4;
    assert!(close(sum(&|n| 1.0 / (n * n)), std::f64::consts::PI.powi(2) / 6.0));
    assert!(close(sum(&|n| (-1f64).powf(n) / (n * (n + 1.0))), 1.0 - 2.0 * 2f64.ln()));
    let (text, _) = run("Numerisk(Sum((-1)^n / (n*(n+1)); n, 1, inf))");
    assert!(text.starts_with("-0.386"), "{text}");
}

// Gruppe 1: funksjonsdrøfting med parameter.

#[test]
fn stationary_points_with_a_parameter_whose_sign_is_known() {
    assert_eq!(shown("Bunnpunkt(a^2 x^2 - 4 a^2 x)"), "{(2, -4*a^2)}");
    assert_eq!(shown("Bunnpunkt(x^2 - 2 b x)"), "{(b, -b^2)}");
    assert_eq!(shown("Vendepunkt(a x^3 - 3 a x)"), "{(0, 0)}");
    assert_eq!(shown("Vendepunkt(a x^3 + b x^2)"), "{(-b/(3*a), 2*b^3/(27*a^2))}");
}

#[test]
fn the_type_of_a_point_that_depends_on_the_sign_of_a_parameter_gives_a_code() {
    assert_eq!(run("Toppunkt(a x^2 - 4 a x)").0, "cas.parameterSign");
    assert_eq!(run("Ekstremalpunkt(a x^2 e^(-k x))").0, "cas.parameterSign");
    // x = ±sqrt(b) finnes bare for b > 0.
    assert_eq!(run("Toppunkt(x^3 - 3 b x)").0, "cas.parameterSign");
    assert_eq!(run("Bunnpunkt(c x^4)").0, "cas.parameterSign");
}

#[test]
fn a_flat_point_that_does_not_depend_on_the_parameter_is_classified_by_higher_derivatives() {
    // `f'' = 0` i x = 0, men `(0, c)` er bunnpunkt for alle `c`.
    assert_eq!(shown("Bunnpunkt(x^4 + c)"), "{(0, c)}");
    assert_eq!(shown("Toppunkt(x^4 + c)"), "{}");
    assert_eq!(shown("Toppunkt(-c^2 x^4)"), "{(0, 0)}");
    assert_eq!(shown("Terrassepunkt(x^3 + c)"), "{(0, c)}");
    assert_eq!(shown("Terrassepunkt((x - a)^3)"), "{(a, 0)}");
}

#[test]
fn a_cusp_or_a_fractional_power_with_a_parameter_gives_a_code_not_an_empty_list() {
    // `c² x^(2/3)` har en spiss i (0, 0), som ikke er en rot i den deriverte.
    assert_eq!(run("Bunnpunkt(c^2 x^(2/3))").0, "cas.parameterDomain");
    assert_eq!(run("Vendepunkt(c^2 nroot(x, 3))").0, "cas.parameterDomain");
    assert_eq!(run("Bunnpunkt(c abs(x))").0, "cas.parameterDomain");
}

/// E45: ekstremalpunkter tettere enn 10⁻⁶ ble slått sammen og forsvant. Eksakte punkter er bare
/// like når verdiene er like.
#[test]
fn close_extrema_are_kept_apart() {
    assert_eq!(shown("Toppunkt(x^3/3 - x^2/4000000)"), "{(0, 0)}");
    assert_eq!(shown("Bunnpunkt(x^3/3 - x^2/4000000)"), "{(1/2000000, -1/48000000000000000000)}");
    assert_eq!(shown("Vendepunkt(x^3 - x^2/1000000)"), "{(1/3000000, -1/13500000000000000000)}");
}

/// #209: ekstremalpunkter tettere enn flyttallene ser, står hver for seg.
#[test]
fn stationary_points_that_lie_close_are_all_found() {
    let count = |text: &str, range| {
        let f = parse(text).unwrap();
        setika_cas::extrema(&f, "x", range).unwrap().len()
    };
    for (text, expected) in [
        ("x^3/3 - x^2/(2*10^9)", 2),
        ("x^3/3 - x^2/(2*10^13)", 2),
        ("x^3/3 - (2+1/10^14)*x^2/2 + (1+1/10^14)*x", 2),
        ("x^3/3", 0),
        ("x^3/3 - x^2 + x", 0),
    ] {
        assert_eq!(count(text, None), expected, "{text}");
        assert_eq!(count(text, Some((-1.0, 5.0))), expected, "{text} med grenser");
    }
}

/// `(x + 1)^(5/3)` og `x + 1` er samme størrelse i en sum: leddene går opp i hverandre, og
/// vendepunktet i en loddrett tangent finnes.
#[test]
fn root_powers_of_a_sum_cancel() {
    assert_eq!(shown("Forenkle((x+1)^(3/2) - x*sqrt(x+1) - sqrt(x+1))"), "0");
    assert_eq!(shown("Deriver(1 - 1/(x+1)^(2/3))"), "2/(3*(x + 1)^(5/3))");
    assert_eq!(shown("Vendepunkt(x - 3*cbrt(x+1))"), "{(-1, -1)}");
    assert_eq!(shown("Deriver((x^2+3)/sqrt(x^2-1))"), "(x^3 - 5*x)/(x^2 - 1)^(3/2)");
    // Det korteste står: potensen skrives ikke ut når den ikke går opp i noe.
    assert_eq!(shown("Deriver((x+1)^(5/2))"), "5*(x + 1)^(3/2)/2");
}
