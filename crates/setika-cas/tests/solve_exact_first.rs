//! `Løs` (og `NLøs`, som er samme kommando) løser eksakt først, og går bare numerisk når det ikke
//! lar seg gjøre.
//! Et falskt nullpunkt eller to røtter slått sammen til én er et galt svar som ser riktig ut.

use setika_cas::{CasError, Mode, eval_command};
use setika_expr::{Expr, parse, to_text};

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
    assert_eq!(shown("Løs((x-1)^2+10^(-12)=0)"), "{}");
    assert_eq!(shown("Løs((x-1)^2+10^(-12)=0, 0 <= x <= 2; x)"), "{}");
    assert_eq!(shown("Løs((x-1)^2+10^(-12)=0)"), "{}");
}

#[test]
fn two_roots_closer_than_a_millionth_are_both_given() {
    assert_eq!(shown("Løs(x*(x-0.0000005)=0)"), "{x = 0, x = 1/2000000}");
    assert_eq!(shown("Løs(x*(x-0.0000005)=0, -1 <= x <= 1; x)"), "{x = 0, x = 1/2000000}");
    // Et ledd uten eksakt vei endrer ikke svaret.
    let got = shown("Løs(sin(x)*(x-0.0000005)*(2+cos(x))=0, -1 <= x <= 1; x)");
    assert_eq!(got, "{x = 0, x = 1/2000000}");
}

#[test]
fn a_fourfold_root_in_a_system_is_one_point() {
    assert_eq!(shown("Løs((x-1)^4=0,y=1;x,y)"), "{{x = 1, y = 1}}");
}

#[test]
fn a_line_outside_the_circle_has_no_points() {
    nothing("Løs(x^2+y^2=1, y=1.000000001; x,y)");
    assert_eq!(shown("Løs(x^2+y^2=1, y=1.000000001; x,y)"), "{}");
}

// Polynomer og systemer som ikke lar seg løse eksakt.

#[test]
fn a_cubic_gives_three_real_roots_without_an_imaginary_rest() {
    // Tre irrasjonale reelle røtter står eksakt på cosinusform (E64 (1)), uten imaginær rest.
    let got = shown("Løs(x^3-3x+1=0)");
    assert_eq!(got, "{x = 2*cos(10*π/9), x = 2*cos(4*π/9), x = 2*cos(2*π/9)}");
    let in_range = shown("Løs(x^3-3x+1=0, 0 <= x <= 2; x)");
    assert_eq!(in_range, "{x = 2*cos(4*π/9), x = 2*cos(2*π/9)}");
    // Femtegradslikningen har ingen slik form og gir søkte tall uten imaginær rest.
    let searched = shown("Løs(x^5 - 3x + 1 = 0)");
    assert!(!searched.contains('i'), "{searched}");
    assert_eq!(numbers(&searched).len(), 3, "{searched}");
}

#[test]
fn a_system_without_an_exact_solution_has_both_points() {
    let got = shown("Løs(y=x^2, y=cos(x); x,y)");
    let n = numbers(&got);
    assert_eq!(n.len(), 4, "{got}");
    assert!((n[0] + 0.824_132_312_302_522_4).abs() < 1e-12, "{got}");
    assert!((n[2] - 0.824_132_312_302_522_4).abs() < 1e-12, "{got}");
}

// Periodiske løsninger.

#[test]
fn an_endless_solution_set_is_given_as_exact_families() {
    assert_eq!(
        shown("Løs(sin(x)=0.5)"),
        "{Når(x = 2*π*k + π/6, Heltall(k)), Når(x = 2*π*k + 5*π/6, Heltall(k))}"
    );
    assert_eq!(shown("Løs(sin(x)=0)"), "{Når(x = π*k, Heltall(k))}");
}

#[test]
fn an_interval_gives_the_periodic_solutions_in_it() {
    assert_eq!(shown("Løs(sin(x)=0.5, 0 <= x <= 7; x)"), "{x = π/6, x = 5*π/6, x = 13*π/6}");
    nothing("Løs(sin(x)=2, 0 <= x <= 7; x)");
}

// Tangentrøtter.

#[test]
fn real_tangent_roots_are_found() {
    assert_eq!(shown("Løs(cos(x)-1=0, -1 <= x <= 1; x)"), "{x = 0}");
    assert_eq!(shown("Løs((x-1)^2*e^x=0, 0 <= x <= 3; x)"), "{x = 1}");
    assert_eq!(shown("Løs((x-1)^2*e^x=0)"), "{x = 1}");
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
        let base = shown(&format!("Løs({body}=0, -1 <= x <= 3; x)"));
        for factor in ["10^6", "10^(-6)"] {
            let scaled = shown(&format!("Løs({factor}*({body})=0, -1 <= x <= 3; x)"));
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
    nothing("Løs(cos(x)-1-10^(-12)=0, -1 <= x <= 1; x)");
    nothing("Løs((x-1)^2*e^x+10^(-12)=0, 0 <= x <= 3; x)");
}

#[test]
fn roots_one_apart_far_out_stay_two() {
    let got = shown("Løs((x-2000000)(x-2000001)(2+sin(x/1000))=0, 1999999 <= x <= 2000002; x)");
    assert_eq!(got, "{x = 2000000, x = 2000001}");
    // Uten noen eksakt vei: faktoren er ikke et polynom.
    let got =
        shown("Løs((x-2000000)(x-2000001)(2+sin(x/1000))+0*e^x=0, 1999999 <= x <= 2000002; x)");
    assert_eq!(numbers(&got).len(), 2, "{got}");
}

/// Roten på kanten av definisjonsmengden (`sqrt(x)` i 0) og en rot like ved den er to røtter.
#[test]
fn an_edge_root_and_its_close_neighbour_are_both_given() {
    let got = shown("Løs(sqrt(x)*(x-0.0000005)*(x+e^x)=0, -1 <= x <= 1; x)");
    assert_eq!(got, "{x = 0, x = 0.0000005}");
    let got = shown("Løs(sqrt(x)*(x-0.0000005)*(x+e^x)=0)");
    assert_eq!(got, "{x = 0, x = 0.0000005}");
}

/// Løsningen ligger så nær grensen for definisjonsmengden at søket ikke skiller dem. Fortegnet inntil
/// grensen viser at den finnes, så svaret er aldri tomt (#282).
#[test]
fn a_root_close_to_the_edge_of_the_domain_is_found() {
    close(&numbers(&shown("Løs(-ln(x-2)-3*(2x-1)*(x^2-1)+1=-1)")), &[2.0 + 1.39e-11], 1e-11);
    for input in [
        "Løs(-ln(x-2)-3*(2x-1)*(x^2-1)+1=-1, 2 < x < 5; x)",
        "Løs({-ln(x-2)-3*(2x-1)*(x^2-1)+1=-1, x > 2}; x)",
        "Nullpunkt(-ln(x-2)-3*(2x-1)*(x^2-1)+2)",
    ] {
        assert_eq!(numbers(&shown(input)).len(), 1, "{input}: {}", shown(input));
    }
    let tiny = |input: &str, want: f64| {
        let got = numbers(&shown(input));
        assert!(matches!(got.as_slice(), [x] if (x / want - 1.0).abs() < 1e-9), "{input}: {got:?}");
    };
    // Relativt til avstanden fra grensen.
    tiny("Løs(ln(x)+100+e^x=1+x)", (-100.0f64).exp());
    tiny("Løs(ln(x)+e^x+90=0)", (-91.0f64).exp());
}

/// Et søk uten treff er ikke et bevis for at det ikke finnes løsninger.
#[test]
fn a_search_that_finds_nothing_is_never_an_empty_set() {
    for input in [
        // Roten finnes, men er nærmere 2 enn det neste flyttallet.
        "Løs(ln(x-2)+100*x=0)",
        "Løs(ln(x-2)*e^x+50000=0)",
        "Løs(ln(x)+e^x=-20, 1<x<3; x)",
        "Løs(ln(x)+20+x+e^x=0, 1 <= x <= 5; x)",
    ] {
        assert!(run(input).is_err(), "{input}: {}", shown(input));
    }
    // Bevist tomt er fortsatt tomt.
    assert_eq!(shown("Løs(sqrt(x)+e^x=0)"), "{}");
    assert_eq!(shown("Løs(x^2+1=0, 0<x<2; x)"), "{}");
}

#[test]
fn a_slowly_repeating_equation_keeps_its_exact_families() {
    let got = shown("Løs(sin(x/200000)=0.5; x)");
    assert!(got.contains("Heltall(k)"), "{got}");
}

#[test]
fn a_one_item_list_solves_like_the_equation() {
    close(&numbers(&shown("Løs({x^2 = 4}; x)")), &[-2.0, 2.0], 1e-14);
}

#[test]
fn a_heavy_system_falls_back_to_the_numeric_search() {
    let got = shown("Løs({y=(x+1)^10-(x-2)^10+x, x^2+y^2=4}; x, y)");
    assert_eq!(numbers(&got).len(), 4, "{got}");
}

#[test]
fn an_identity_holds_for_all_x() {
    for input in ["Løs(x=x; x)", "Løs(2(x+1)=2x+2; x)", "Løs(x=x)"] {
        assert_eq!(shown(input), "{Alle(x)}", "{input}");
    }
}

#[test]
fn a_system_with_endless_solutions_is_given_as_a_family() {
    assert_eq!(shown("Løs({x+y=1, 2x+2y=2}; x, y)"), "{x = 1 - y}");
}

#[test]
fn a_system_gives_the_small_coordinate_exactly() {
    // Eksakt svar, så den lille koordinaten (1,000000000001e-6) taper ikke presisjon i differansen.
    let got = shown("Løs({x+y=10^6, x*y=1}; x, y)");
    assert!(got.contains("500000 - 127*sqrt(15500031)"), "{got}");
}

/// To sirkler, og ellipser med samme akser: kvadratleddene går bort når den ene likningen trekkes
/// fra den andre, så systemet løses eksakt.
#[test]
fn two_circles_and_two_ellipses_are_solved_exactly() {
    let system = |equations: &str| shown(&format!("Løs({{{equations}}})"));
    assert_eq!(system("(x-1)^2+(y-1)^2=2, (x-2)^2+y^2=4"), "{{x = 0, y = 0}, {x = 2, y = 2}}");
    assert_eq!(system("x^2+y^2=1, (x-2)^2+y^2=1"), "{{x = 1, y = 0}}");
    assert_eq!(system("x^2+y^2=1, (x-5)^2+y^2=1"), "{}");
    let four = system("x^2+4y^2=4, 4x^2+y^2=4");
    assert_eq!(four.matches("2*sqrt(5)/5").count(), 8, "{four}");
    // Sirkler om samme punkt og samme sirkel to ganger har ingen differanse å bygge på.
    assert!(run("Løs({x^2+y^2=1, 2x^2+2y^2=2})").is_err());
}
