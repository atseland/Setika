//! G1: `Løs` med likning og grenser på den ukjente (mengdeform og dobbel ulikhet) gir riktig svar,
//! en betingelse eller en feilkode, aldri en falsk tom mengde.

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

#[test]
fn periodic_members_in_the_interval() {
    let table = [
        ("Løs({cos(x) = 1/2, x > 0, x < 2pi}; x)", "{x = π/3, x = 5*π/3}"),
        ("Løs({2 sin(x) = 1, x > 0, x < pi}; x)", "{x = π/6, x = 5*π/6}"),
        ("Løs({cos(x) = 1/2, 0 < x < 2pi}; x)", "{x = π/3, x = 5*π/3}"),
        ("Løs(cos(x) = 1/2, 0 < x < pi; x)", "{x = π/3}"),
        ("Løs(cos(x) = 1/2, 0 <= x <= 2pi)", "{x = π/3, x = 5*π/3}"),
    ];
    for (input, expected) in table {
        assert_eq!(shown(input), expected, "{input}");
    }
}

#[test]
fn strict_and_closed_bounds() {
    assert_eq!(shown("Løs({cos(x) = 1, x >= 0, x < 2pi}; x)"), "{x = 0}");
    assert_eq!(shown("Løs({cos(x) = 1, x > 0, x <= 2pi}; x)"), "{x = 2*π}");
    assert_eq!(shown("Løs({cos(x) = 1, x > 0, x < 2pi}; x)"), "{}");
    assert_eq!(shown("Løs({sin(x) = 0, x > 0, x < pi}; x)"), "{}");
    assert_eq!(shown("Løs({cos(x) = 1/2, x > 7, x < 6}; x)"), "{}");
}

#[test]
fn polynomials_still_work() {
    assert_eq!(shown("Løs({x^2=4, x>0}; x)"), "{x = 2}");
    assert_eq!(shown("Løs({x^2=4, x>=2}; x)"), "{x = 2}");
    assert_eq!(shown("Løs({x^2=4, x>2}; x)"), "{}");
    assert_eq!(shown("Løs(x^2=4, x>0; x)"), "{x = 2}");
    assert_eq!(shown("Løs(x^2=4, -3 < x < 1; x)"), "{x = -2}");
}

#[test]
fn symbolic_roots_are_filtered_by_the_bound() {
    for (input, answer) in [
        (
            "Løs({ln(x)^2 - ln(x) = y, x >= sqrt(e)}; x)",
            "{Når(x = e^(sqrt(4*y + 1)/2 + 1/2), y >= -1/4)}",
        ),
        // Den ene roten har den andre på seg i endepunktet, og bare den positive står.
        ("Løs({x^2 = a, x >= 0}; x)", "{Når(x = sqrt(a), a >= 0)}"),
        ("Løs({x^2 = a, x > 0}; x)", "{Når(x = sqrt(a), a > 0)}"),
        ("Løs({x^2 = a, x < 5}; x)", "{Når(x = -sqrt(a), a >= 0), Når(x = sqrt(a), 0 <= a < 25)}"),
        ("Løs({x^2 - 4x + a = 0, x > 3}; x)", "{Når(x = sqrt(16 - 4*a)/2 + 2, a < 3)}"),
        ("Løs({x^2 + b x = 0, x > 0}; x)", "{Når(x = -b, b < 0)}"),
        ("Løs({x^2 = a + b, x > 0}; x)", "{Når(x = sqrt(a + b), a + b > 0)}"),
        // Vilkåret roten har uten grensen, gjelder fortsatt.
        ("Løs({a/x = 1, x > -1}; x)", "{Når(x = a, a != 0, a > -1)}"),
        ("Løs({sqrt(x) = a, x >= 4}; x)", "{Når(x = a^2, a >= 2)}"),
        (
            "Løs({x = a^2, 1 <= x <= 4}; x)",
            "{Når(x = a^2, -2 <= a <= -1), Når(x = a^2, 1 <= a <= 2)}",
        ),
        // Likningen er oppfylt for alle x når a = 0.
        ("Løs({a x = 0, x > 0}; x)", "{Når(x > 0, a = 0)}"),
        ("Løs({a x^2 = 0, x >= 0}; x)", "{Når(x = 0, a != 0)}"),
    ] {
        assert_eq!(shown(input), answer, "{input}");
    }
}

#[test]
fn never_a_false_empty_set() {
    for input in [
        "Løs({cos(x) = 1/2, x > 0}; x)",
        "Løs({cos(x) = a, x > 0, x < pi}; x)",
        "Løs({x^2 = a, x > 0}; x)",
        "Løs({x^2 = a, x > 1}; x)",
    ] {
        let got = shown(input);
        assert!(got.starts_with("FEIL") || got != "{}", "{input} => {got}");
    }
}
