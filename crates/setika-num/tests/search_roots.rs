//! Rotsøket skal ikke godta falske tangentrøtter, ikke slå sammen ulike røtter og ikke godta
//! punkter i et system uten at Newton har konvergert. Funksjonene her er med vilje slike at søket
//! må gå den numeriske veien.

use setika_expr::{BindVar, EmptyEnv, eval_f64, parse};
use setika_num::search::{all_roots_in, newton_system, polynomial_roots, roots_global};

fn fun(text: &str) -> impl Fn(f64) -> f64 {
    let expr = parse(text).unwrap_or_else(|e| panic!("{text}: {e}"));
    move |x| {
        eval_f64(&expr, &BindVar { name: "x", value: x, parent: &EmptyEnv }).unwrap_or(f64::NAN)
    }
}

#[track_caller]
fn roots(text: &str, a: f64, b: f64) -> Vec<f64> {
    let f = fun(text);
    all_roots_in(&f, a, b, &|_| false).unwrap_or_else(|| panic!("{text}: ufullstendig"))
}

#[track_caller]
fn near(got: &[f64], want: &[f64], tol: f64) {
    assert_eq!(got.len(), want.len(), "{got:?} != {want:?}");
    for (g, w) in got.iter().zip(want) {
        assert!((g - w).abs() <= tol * w.abs().max(1.0), "{got:?} != {want:?}");
    }
}

// F2: et minimum i |f| er ikke en rot fordi verdien er liten i absolutt forstand.

#[test]
fn a_near_miss_is_not_a_tangent_root() {
    assert!(roots("cos(x) - 1 - 1e-12", -1., 1.).is_empty());
    assert!(roots("(x - 1)^2 * e^x + 1e-12", 0., 2.).is_empty());
    assert!(roots("cos(x) - 1 - 1e-9", -1., 1.).is_empty());
}

#[test]
fn a_miss_just_below_zero_gives_two_roots() {
    let found = roots("cos(x) - 1 + 1e-12", -1., 1.);
    near(&found, &[-(2e-12f64).sqrt(), (2e-12f64).sqrt()], 1e-6);
}

#[test]
fn real_tangent_roots_are_still_found() {
    near(&roots("(x - 1)^2 * e^x", 0., 3.), &[1.], 1e-7);
    near(&roots("cos(x) - 1", -1., 1.), &[0.], 1e-7);
    near(&roots("(x - 1)^4 * e^x", 0., 3.), &[1.], 1e-3);
    near(&roots("1e12 * (x - 0.123456789)^2", 0., 1.), &[0.123456789], 1e-7);
}

#[test]
fn scaling_the_function_does_not_change_the_roots() {
    for body in [
        "cos(x) - 1 - 1e-12",
        "cos(x) - 1 + 1e-12",
        "cos(x) - 1",
        "(x - 1)^2 * e^x",
        "(x - 1)^2 * e^x + 1e-12",
        "sin(x) * (x - 5e-7)",
    ] {
        let base = roots(body, -1.5, 1.5);
        for scale in ["1e6", "1e-6"] {
            let scaled = roots(&format!("{scale} * ({body})"), -1.5, 1.5);
            assert_eq!(
                scaled.len(),
                base.len(),
                "{body} ganget med {scale}: {scaled:?} mot {base:?}"
            );
        }
    }
}

// F3: røtter slås sammen etter usikkerhet, ikke etter en relativ toleranse.

#[test]
fn roots_closer_than_the_old_tolerance_are_kept_apart() {
    near(&roots("sin(x) * (x - 5e-7)", -1., 1.), &[0., 5e-7], 1e-6);
    near(&roots("x * (x - 0.0000005)", -1., 1.), &[0., 5e-7], 1e-6);
}

#[test]
fn a_root_on_the_edge_of_the_domain_is_kept_apart_from_its_neighbour() {
    // `sqrt` er ikke definert til venstre for 0, så roten i 0 har bare fortegnet på høyre side.
    near(&roots("sqrt(x) * (x - 5e-7) * (x + e^x)", 0., 1.), &[0., 5e-7], 1e-6);
}

#[test]
fn roots_one_apart_far_out_are_kept_apart() {
    let f = "(x - 2000000) * (x - 2000001) * (2 + sin(x / 1000))";
    near(&roots(f, 1_999_999., 2_000_002.), &[2_000_000., 2_000_001.], 1e-12);
}

#[test]
fn noise_around_a_double_root_is_still_one_root() {
    // Utgangen er grunnet i avrundingsstøy: 1 - 2x + x^2 har en dobbeltrot i 1.
    near(&roots("x^2 - 2*x + 1", 0., 2.), &[1.], 1e-6);
    near(&roots("x^3 - 3*x^2 + 3*x - 1", 0.5, 1.7), &[1.], 1e-3);
}

#[test]
fn global_search_keeps_close_roots_apart_too() {
    let f = fun("sin(x) * (x - 5e-7) * (x - 5)");
    let found = roots_global(&f, &|_| false);
    assert!(found.len() >= 3, "{found:?}");
    assert!(found.iter().any(|x| x.abs() < 1e-9) && found.iter().any(|x| (x - 5e-7).abs() < 1e-9));
}

// F1: Newton for systemer.

fn system(n: usize, equations: &[&str]) -> Vec<Vec<f64>> {
    let parsed: Vec<_> = equations.iter().map(|t| parse(t).unwrap()).collect();
    let names = ["x", "y", "z"];
    newton_system(n, |p: &[f64]| -> Result<Vec<f64>, ()> {
        parsed
            .iter()
            .map(|e| {
                let env = BindVar {
                    name: names[1],
                    value: p[1.min(n - 1)],
                    parent: &BindVar { name: names[0], value: p[0], parent: &EmptyEnv },
                };
                Ok(eval_f64(e, &env).unwrap_or(f64::NAN))
            })
            .collect()
    })
    .unwrap()
}

#[test]
fn a_multiple_root_in_a_system_is_one_point() {
    let found = system(2, &["(x - 1)^4", "y - 1"]);
    assert_eq!(found.len(), 1, "{found:?}");
    assert!((found[0][0] - 1.).abs() < 1e-2 && (found[0][1] - 1.).abs() < 1e-9);
}

#[test]
fn a_line_outside_the_circle_gives_no_points() {
    assert!(system(2, &["x^2 + y^2 - 1", "y - 1.000000001"]).is_empty());
    // Og tangenten selv er et punkt.
    let found = system(2, &["x^2 + y^2 - 1", "y - 1"]);
    assert_eq!(found.len(), 1, "{found:?}");
}

#[test]
fn a_parabola_and_a_cosine_meet_twice() {
    let found = system(2, &["y - x^2", "y - cos(x)"]);
    assert_eq!(found.len(), 2, "{found:?}");
    assert!((found[0][0] + 0.8241323123).abs() < 1e-8, "{found:?}");
    assert!((found[1][0] - 0.8241323123).abs() < 1e-8, "{found:?}");
}

#[test]
fn a_simple_system_still_has_all_its_solutions() {
    let found = system(2, &["x^2 + y^2 - 25", "x - y - 1"]);
    assert_eq!(found.len(), 2, "{found:?}");
}

#[test]
fn a_wide_interval_gives_no_false_tangent_roots() {
    assert!(roots("cos(x) - 1 - 1e-12", -300., 300.).is_empty());
    assert!(roots("(x - 500)^2 * (2 + sin(x)) + 1e-12", 400., 600.).is_empty());
    assert!(roots_global(&fun("cos(x) - 1 - 1e-9"), &|_| false).is_empty());
}

#[test]
fn a_wide_interval_still_finds_real_tangent_roots() {
    assert_eq!(roots("cos(x) - 1", -300., 300.).len(), 95);
    near(&roots("(x - 500)^2 * (2 + sin(x))", 400., 600.), &[500.], 1e-6);
}

#[test]
fn growth_outside_the_interval_does_not_accept_a_positive_remainder() {
    assert!(roots("x^2 * exp(40*x) + 0.01", -0.1, 0.1).is_empty());
}

#[test]
fn growth_to_both_sides_does_not_accept_a_positive_remainder() {
    assert!(roots("x^2 * cosh(40*x) + 0.01", -0.1, 0.1).is_empty());
}

// G1: et ensidig intervall som [a, 1e6] skal ikke miste røtter som ligger tett nær a eller origo.

#[test]
fn a_one_sided_bound_keeps_close_roots() {
    near(&roots("e^x - 3x", 0., 1e6), &[0.619_061_286_7, 1.512_134_551_7], 1e-6);
    near(&roots("(x - 0.3) * (x - 0.5) * (x + 1)", -2., 1e6), &[-1., 0.3, 0.5], 1e-9);
    near(&roots("(x + 0.3) * (x + 0.5)", -1e6, 1.), &[-0.5, -0.3], 1e-9);
}

// G1: to røtter tett i hverandre langt fra origo, der bunnen mellom dem er dyp i forhold til
// stegene, men `|f|` i prøvepunktet nærmest er stor.
#[test]
fn a_wide_interval_keeps_close_roots_far_out() {
    near(
        &roots("e^(x - 150) - 3(x - 150)", 0., 1e6),
        &[150.619_061_286_7, 151.512_134_551_7],
        1e-9,
    );
    near(
        &roots("e^(x - 4000) - 3(x - 4000)", 0., 1e6),
        &[4_000.619_061_286_7, 4_001.512_134_551_7],
        1e-9,
    );
    near(
        &roots("e^(-x - 700) + 3(x + 700)", -1e6, 0.),
        &[-701.512_134_551_7, -700.619_061_286_7],
        1e-9,
    );
}

/// #178: en ørliten rot av en bratt funksjon er ikke 0, men støy rundt 0 er det.
#[test]
fn a_tiny_root_of_a_steep_function_is_not_zero() {
    let got = roots("e^x - 2 - 10^14*x", -1.0, 1.0);
    assert!(got.len() == 1 && (got[0] * 1e14 + 1.0).abs() < 0.01, "{got:?}");
    for text in ["(x + 0.1) - 0.1", "cos(x + 1.5707963267948966)", "sin(x) + 10^-16"] {
        assert_eq!(roots(text, -1.0, 1.0), [0.0], "{text}");
    }
}

/// #219: to røtter i et polynom nærmere hverandre enn `10⁻⁶` er to når polynomet er klart
/// forskjellig fra null mellom dem. En dobbeltrot er fortsatt én.
#[test]
fn two_roots_of_a_polynomial_close_together() {
    let got = polynomial_roots(&[0.7, -40000001.0, 400000000000005.0, 4e7, 1.0], &|_| false);
    let got: Vec<f64> = got.into_iter().filter(|x| x.abs() < 1.0).collect();
    assert!(got.len() == 2 && (got[0] - 2.26e-8).abs() < 1e-10, "{got:?}");
    assert!((got[1] - 7.74e-8).abs() < 1e-10, "{got:?}");
    // (x − 0.1)²·(x² + 1) ganget ut i flyttall.
    let double = polynomial_roots(&[0.01, -0.2, 1.01, -0.2, 1.0], &|_| false);
    assert!(double.len() == 1 && (double[0] - 0.1).abs() < 1e-6, "{double:?}");
}
