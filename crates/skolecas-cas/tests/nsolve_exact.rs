//! `NLøs` løser eksakt først og avrunder svaret, og går bare numerisk når det ikke lar seg gjøre.
//! Et falskt nullpunkt eller to røtter slått sammen til én er et galt svar som ser riktig ut.

use skolecas_cas::{CasError, Mode, eval_command};
use skolecas_expr::{Expr, parse, to_text};

fn run(input: &str) -> Result<String, CasError> {
    let expr = parse(input).unwrap_or_else(|e| panic!("{input}: {e}"));
    let Expr::Call { name, args } = expr else { panic!("ikke en kommando: {input}") };
    eval_command(&name, &args, Mode::Exact).map(|e| to_text(&e))
}

fn shown(input: &str) -> String {
    run(input).unwrap_or_else(|e| format!("FEIL: {e}"))
}

/// Alle desimaltall i svaret, i rekkefølge.
fn numbers(text: &str) -> Vec<f64> {
    text.split(|c: char| !(c.is_ascii_digit() || matches!(c, '.' | '-' | 'e')))
        .filter(|s| s.chars().any(|c| c.is_ascii_digit()))
        .filter_map(|s| s.parse().ok())
        .collect()
}

#[track_caller]
fn close(got: &[f64], want: &[f64], tol: f64) {
    assert_eq!(got.len(), want.len(), "{got:?} != {want:?}");
    for (g, w) in got.iter().zip(want) {
        assert!((g - w).abs() <= tol * w.abs().max(1.0), "{got:?} != {want:?}");
    }
}

/// Svaret skal være en feil eller den tomme mengden, aldri et punkt.
#[track_caller]
fn nothing(input: &str) {
    if let Ok(got) = run(input) {
        assert_eq!(got, "{}", "{input}");
    }
}

// De fire feilene fra rettingsrunden.

#[test]
fn a_function_that_stays_above_zero_has_no_solution() {
    assert_eq!(shown("NLøs((x-1)^2+10^(-12)=0)"), "{}");
    assert_eq!(shown("NLøs((x-1)^2+10^(-12)=0, 0 <= x <= 2; x)"), "{}");
    assert_eq!(shown("Løs((x-1)^2+10^(-12)=0)"), "{}");
}

#[test]
fn two_roots_closer_than_a_millionth_are_both_given() {
    assert_eq!(shown("NLøs(x*(x-0.0000005)=0)"), "{x = 0, x = 0.0000005}");
    assert_eq!(shown("NLøs(x*(x-0.0000005)=0, -1 <= x <= 1; x)"), "{x = 0, x = 0.0000005}");
    // Og når ingen eksakt vei finnes.
    let got = shown("NLøs(sin(x)*(x-0.0000005)*(2+cos(x))=0, -1 <= x <= 1; x)");
    assert_eq!(numbers(&got).len(), 2, "{got}");
}

#[test]
fn a_fourfold_root_in_a_system_is_one_point() {
    assert_eq!(shown("NLøs((x-1)^4=0,y=1;x,y)"), "{{x = 1, y = 1}}");
}

#[test]
fn a_line_outside_the_circle_has_no_points() {
    nothing("NLøs(x^2+y^2=1, y=1.000000001; x,y)");
    assert_eq!(shown("NLøs(x^2+y^2=1, y=1.000000001; x,y)"), "{}");
}

// Polynomer og systemer som ikke lar seg løse eksakt.

#[test]
fn a_cubic_gives_three_real_roots_without_an_imaginary_rest() {
    let got = shown("NLøs(x^3-3x+1=0)");
    assert!(!got.contains('i'), "{got}");
    close(
        &numbers(&got),
        &[-1.879_385_241_571_816_8, 0.347_296_355_333_860_7, 1.532_088_886_237_956_2],
        1e-14,
    );
    let in_range = shown("NLøs(x^3-3x+1=0, 0 <= x <= 2; x)");
    close(&numbers(&in_range), &[0.347_296_355_333_860_7, 1.532_088_886_237_956_2], 1e-14);
}

#[test]
fn a_system_without_an_exact_solution_has_both_points() {
    let got = shown("NLøs(y=x^2, y=cos(x); x,y)");
    let n = numbers(&got);
    assert_eq!(n.len(), 4, "{got}");
    assert!((n[0] + 0.824_132_312_302_522_4).abs() < 1e-12, "{got}");
    assert!((n[2] - 0.824_132_312_302_522_4).abs() < 1e-12, "{got}");
}

// Periodiske løsninger.

#[test]
fn an_endless_solution_set_keeps_its_error_without_an_interval() {
    let message = format!("{:?}", run("NLøs(sin(x)=0.5)").unwrap_err());
    assert!(message.contains("cas.verySolutions"), "{message}");
    assert!(run("NLøs(sin(x)=0)").is_err());
}

#[test]
fn an_interval_gives_the_periodic_solutions_in_it() {
    let got = shown("NLøs(sin(x)=0.5, 0 <= x <= 7; x)");
    close(
        &numbers(&got),
        &[std::f64::consts::FRAC_PI_6, 2.617_993_877_991_494, 6.806_784_082_777_885],
        1e-14,
    );
    nothing("NLøs(sin(x)=2, 0 <= x <= 7; x)");
}

// Tangentrøtter.

#[test]
fn real_tangent_roots_are_found() {
    assert_eq!(shown("NLøs(cos(x)-1=0, -1 <= x <= 1; x)"), "{x = 0}");
    assert_eq!(shown("NLøs((x-1)^2*e^x=0, 0 <= x <= 3; x)"), "{x = 1}");
    assert_eq!(shown("NLøs((x-1)^2*e^x=0)"), "{x = 1}");
}

#[test]
fn multiplying_the_equation_does_not_change_the_solution_set() {
    for body in [
        "(x-1)^2*e^x",
        "cos(x)-1",
        "cos(x)-1-10^(-12)",
        "cos(x)-1+10^(-12)",
        "(x-1)^2*e^x+10^(-12)",
        "sin(x)*(x-0.0000005)",
        "e^x-2x",
    ] {
        let base = shown(&format!("NLøs({body}=0, -1 <= x <= 3; x)"));
        for factor in ["10^6", "10^(-6)"] {
            let scaled = shown(&format!("NLøs({factor}*({body})=0, -1 <= x <= 3; x)"));
            assert_eq!(
                (scaled.starts_with("FEIL"), numbers(&scaled).len()),
                (base.starts_with("FEIL"), numbers(&base).len()),
                "{body} ganget med {factor}: {scaled} mot {base}"
            );
        }
    }
}

#[test]
fn a_near_miss_without_an_exact_solution_gives_nothing() {
    nothing("NLøs(cos(x)-1-10^(-12)=0, -1 <= x <= 1; x)");
    nothing("NLøs((x-1)^2*e^x+10^(-12)=0, 0 <= x <= 3; x)");
}

#[test]
fn roots_one_apart_far_out_stay_two() {
    let got = shown("NLøs((x-2000000)(x-2000001)(2+sin(x/1000))=0, 1999999 <= x <= 2000002; x)");
    assert_eq!(got, "{x = 2000000, x = 2000001}");
    // Uten noen eksakt vei: faktoren er ikke et polynom.
    let got =
        shown("NLøs((x-2000000)(x-2000001)(2+sin(x/1000))+0*e^x=0, 1999999 <= x <= 2000002; x)");
    assert_eq!(numbers(&got).len(), 2, "{got}");
}

/// Roten på kanten av definisjonsmengden (`sqrt(x)` i 0) og en rot like ved den er to røtter.
#[test]
fn an_edge_root_and_its_close_neighbour_are_both_given() {
    let got = shown("NLøs(sqrt(x)*(x-0.0000005)*(x+e^x)=0, -1 <= x <= 1; x)");
    assert_eq!(got, "{x = 0, x = 0.0000005}");
    let got = shown("NLøs(sqrt(x)*(x-0.0000005)*(x+e^x)=0)");
    assert_eq!(got, "{x = 0, x = 0.0000005}");
}

#[test]
fn a_slowly_repeating_equation_is_still_endless_without_an_interval() {
    let got = shown("NLøs(sin(x/200000)=0.5; x)");
    assert!(got.starts_with("FEIL"), "{got}");
}

#[test]
fn a_one_item_list_solves_like_the_equation() {
    close(&numbers(&shown("NLøs({x^2 = 4}; x)")), &[-2.0, 2.0], 1e-14);
}

#[test]
fn a_heavy_system_falls_back_to_the_numeric_search() {
    let got = shown("NLøs({y=(x+1)^10-(x-2)^10+x, x^2+y^2=4}; x, y)");
    assert_eq!(numbers(&got).len(), 4, "{got}");
}

#[test]
fn an_identity_is_endless_without_an_interval() {
    for input in ["NLøs(x=x; x)", "NLøs(2(x+1)=2x+2; x)", "NLøs(x=x)"] {
        let got = format!("{:?}", run(input));
        assert!(got.contains("cas.verySolutions"), "{input}: {got}");
    }
}

#[test]
fn a_system_with_endless_solutions_is_not_searched() {
    let got = format!("{:?}", run("NLøs({x+y=1, 2x+2y=2}; x, y)"));
    assert!(got.contains("cas.verySolutions"), "{got}");
}

#[test]
fn a_system_keeps_full_precision_in_the_small_coordinate() {
    let got = numbers(&shown("NLøs({x+y=10^6, x*y=1}; x, y)"));
    let small = got.iter().cloned().fold(f64::INFINITY, f64::min);
    assert!((small - 1.000000000001e-6).abs() < 1e-17, "{got:?}");
}
