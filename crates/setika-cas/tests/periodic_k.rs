//! Periodiske løsninger: generell form, k-begrensning og intervall.
use setika_cas::{Mode, eval_command, simplify};
use setika_expr::{Expr, parse};

#[test]
fn closed_sine_interval_includes_zero() {
    assert_eq!(shown("Løs(sin(x) <= 0)"), "x = k·2π ∨ π + k·2π ≤ x < 2*π + k·2π (k ∈ ℤ)");
}

fn shown(text: &str) -> String {
    let e = match text.split_once('(') {
        Some((head, rest)) if rest.contains(":=") && setika_cas::is_command(head) => {
            let inner = rest.strip_suffix(')').unwrap();
            Expr::call(head, vec![parse(inner).unwrap()])
        }
        _ => parse(text).unwrap(),
    };
    match e {
        Expr::Call { name, args } => eval_command(&name, &args, Mode::Exact),
        other => simplify(&other),
    }
    .map(|e| setika_cas::display_text(&e))
    .unwrap_or_else(|e| format!("FEIL: {e}"))
}

#[test]
fn tangent_with_sine_is_a_polynomial_in_them() {
    assert_eq!(
        shown("Løs(2 sin(x) = tan(x))"),
        "x = -π/3 + k·2π ∨ x = k·π ∨ x = π/3 + k·2π (k ∈ ℤ)"
    );
    assert_eq!(shown("Løs(2 sin(x) = tan(x), 0 <= x <= 6)"), "x = 0 ∨ x = π/3 ∨ x = π ∨ x = 5*π/3");
}

#[test]
fn restrictions_on_k_come_from_bounds_and_excluded_values() {
    assert_eq!(shown("Løs(sin(x)/x = 0)"), "x = k·π (k ∈ ℤ, k ≠ 0)");
    // Nevneren i antideriverten er ikke et unntak: `∫₀⁶ (sin(0·x) + 2) dx = 12`.
    assert_eq!(shown("Løs(Integral(sin(m x) + 2; x, 0, 6) = 12; m)"), "m = k·π/3 (k ∈ ℤ)");
    assert_eq!(shown("Løs(sin(x) = 0, x >= 0)"), "x = k·π (k ∈ ℤ, k ≥ 0)");
    // cos x = 1/2 har to familier; hver får sin egen grense.
    assert_eq!(
        shown("Løs({cos(x) = 1/2, x <= 1}; x)"),
        "x = -π/3 + k·2π når k ≤ 0 ∨ x = π/3 + k·2π når k ≤ -1 (k ∈ ℤ)"
    );
}

#[test]
fn extrema_have_a_general_form_and_terraces_do_not() {
    assert_eq!(
        shown("Ekstremalpunkt(2cos(x) + 1)"),
        "Toppunkt = (k·2π, 3) ∨ Bunnpunkt = (π + k·2π, -1) (k ∈ ℤ)"
    );
    assert_eq!(shown("Toppunkt(sin(x))"), "(π/2 + k·2π, 1) (k ∈ ℤ)");
    assert_eq!(
        shown("Terrassepunkt(sin(x))"),
        "FEIL: Det finnes uendelig mange punkter. Legg definisjonsmengden på funksjonen: f(x) := …, 0 <= x <= 5"
    );
}

/// E102: et system der en likning i én ukjent har uendelig mange løsninger, gir den generelle
/// formen, ikke et utvalg funnet ved søk.
#[test]
fn a_system_with_a_periodic_unknown_gives_the_general_form() {
    setika_cas::set_caveat(setika_cas::Caveat::default());
    assert_eq!(shown("Løs({y = sin(x), y = 0}; x, y)"), "{x = k·π, y = 0} (k ∈ ℤ)");
    assert!(!setika_cas::caveat().searched);
    assert_eq!(shown("Løs({y = cos(x), y = 1}; x, y)"), "{x = k·2π, y = 1} (k ∈ ℤ)");
    assert_eq!(
        shown("Løs({y = sin(x), 2y = 1}; x, y)"),
        "{x = π/6 + k·2π, y = 1/2} ∨ {x = 5*π/6 + k·2π, y = 1/2} (k ∈ ℤ)"
    );
    // Ingen løsning: sin(x) = 2 har ingen.
    assert_eq!(shown("Løs({y = sin(x), y = 2}; x, y)"), "{}");
}

/// Rettingsrunden for E102: familien godtas bare når hvert medlem er bevist. Ellers går systemet
/// den gamle veien (søk eller `cas.cannotSolve`), aldri et galt svar eller `{}`.
#[test]
fn a_periodic_family_in_a_system_is_only_kept_when_every_member_holds() {
    // C1: x = 0 er ikke definert i sin(x)/x, så `x = k·π` for alle k er galt.
    let c1 = shown("Løs({sin(x)/x = 0, y = 0}; x, y)");
    assert!(!c1.contains("k·π, y = 0} (k ∈ ℤ)"), "{c1}");
    // C2: parameteren får aldri navnet på en ukjent i systemet.
    let c2 = shown("Løs({sin(x) = 0, n = 0}; x, n)");
    assert!(!c2.contains("π*n") && !c2.contains("n·π"), "{c2}");
    assert_eq!(c2, "{x = k·π, n = 0} (k ∈ ℤ)");
    // C3: familien fra én likning må også oppfylle de andre; ellers aldri `{}`.
    assert_ne!(shown("Løs({sin(x) = 0, cos(x) = 1, y = 0}; x, y)"), "{}");
}
