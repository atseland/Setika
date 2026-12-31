//! Periodiske løsninger: generell form, k-begrensning og intervall.
use setika_cas::{Mode, eval_command, simplify};
use setika_expr::{Expr, parse};

#[test]
fn closed_sine_interval_includes_zero() {
    assert_eq!(shown("Løs(sin(x) <= 0)"), "π + k·2π ≤ x ≤ 2*π + k·2π (k ∈ ℤ)");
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
fn extrema_have_a_general_form() {
    assert_eq!(
        shown("Ekstremalpunkt(2cos(x) + 1)"),
        "Toppunkt = (k·2π, 3) ∨ Bunnpunkt = (π + k·2π, -1) (k ∈ ℤ)"
    );
    assert_eq!(shown("Toppunkt(sin(x))"), "(π/2 + k·2π, 1) (k ∈ ℤ)");
}

/// Svaret, eller feilkoden.
fn coded(text: &str) -> String {
    let Expr::Call { name, args } = parse(text).unwrap() else { panic!("{text}") };
    match eval_command(&name, &args, Mode::Exact) {
        Ok(e) => setika_cas::display_text(&e),
        Err(e) => e.message().code.to_string(),
    }
}

fn table(cases: &[(&str, &str)]) {
    let wrong: Vec<String> = cases
        .iter()
        .map(|(input, want)| (input, want, coded(input)))
        .filter(|(_, want, got)| got != *want)
        .map(|(input, want, got)| format!("{input}\n    ventet: {want}\n    fikk:   {got}"))
        .collect();
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// #227: punktene i en periode avgjør. Finnes ett, er det uendelig mange, og en liste med noen av
/// dem ser komplett ut uten å være det. Finnes ingen, er svaret tomt på hele tallinja.
#[test]
fn points_on_the_whole_line_are_decided_in_one_period() {
    table(&[
        ("Vendepunkt(sin(x)^3 + cos(2x))", "cas.infinitelyManyPoints"),
        ("Vendepunkt(sin(x) + cos(3x))", "cas.infinitelyManyPoints"),
        ("Vendepunkt(sin(x))", "cas.infinitelyManyPoints"),
        ("Ekstremalpunkt(sin(x)*cos(3x))", "cas.infinitelyManyPoints"),
        ("Terrassepunkt(sin(x)^3)", "cas.infinitelyManyPoints"),
        ("Terrassepunkt(sin(x))", "{}"),
        ("Terrassepunkt(cos(x)^4)", "{}"),
        ("Ekstremalpunkt(tan(x))", "{}"),
        ("Vendepunkt(1/sin(x))", "{}"),
        // Ingen felles periode: søket kan ikke avgjøre det.
        ("Vendepunkt(sin(x) + sin(sqrt(2)*x))", "cas.veryManyPoints"),
    ]);
}

/// #227: en tilnærmet rot av den indre likningen beholder familien og den eksakte perioden. Tallene
/// her og i ulikhetene under er regnet ut med et annet program.
#[test]
fn a_family_from_an_approximate_root_is_still_a_family() {
    table(&[
        (
            "Løs(sin(x)^3 + sin(x) = 1)",
            "x = 0.750942130529 + k·6.28318530718 ∨ x = 2.39065052306 + k·6.28318530718 (k ∈ ℤ)",
        ),
        (
            "Løs(sin(x)^3 + sin(x) = 1, 0 <= x <= 10)",
            "x = 0.750942130529 ∨ x = 2.39065052306 ∨ x = 7.03412743771 ∨ x = 8.67383583024",
        ),
        // Ga bare den første biten, som om det var hele svaret.
        ("Løs(sin(x)^3 + sin(x) >= 1, x >= 0)", "cas.trigInequality"),
    ]);
}

/// `sin u = ± sin w` skrives som et produkt, så røttene er eksakte familier.
#[test]
fn two_equal_waves_with_different_angles_are_exact() {
    table(&[
        ("Løs(sin(x) = sin(3x))", "x = k·π ∨ x = π/4 + k·π/2 (k ∈ ℤ)"),
        ("Løs(sin(x) + cos(3x) = 0)", "x = -π/8 + k·π/2 ∨ x = π/4 + k·π (k ∈ ℤ)"),
        // Der `tan` ikke er definert, er det ingen løsning.
        ("Løs(tan(x) = tan(3x))", "x = k·π (k ∈ ℤ)"),
        ("Løs(sin(x) = sin(3x), 0 <= x <= π)", "x = 0 ∨ x = π/4 ∨ x = 3*π/4 ∨ x = π"),
        (
            "Løs(sin(x) + cos(3x) > 0, 0 <= x <= 2π)",
            "{0 <= x < π/4, 3*π/8 < x < 7*π/8, 5*π/4 < x < 11*π/8, 15*π/8 < x <= 2*π}",
        ),
        // Med `a = 1` er alle tall løsninger, og det ville ikke svaret sagt.
        ("Løs(cos(x) = cos(a*x); x)", "cas.cannotSolve"),
    ]);
}

/// Vinduet `[0, periode)` deler ikke en sammenhengende bit, og en likning som gjelder for alle tall,
/// er ikke «ingen løsning».
#[test]
fn a_periodic_answer_is_joined_across_the_period() {
    table(&[
        ("Løs(cos(x) > 0)", "3*π/2 + k·2π < x < 5*π/2 + k·2π (k ∈ ℤ)"),
        ("Løs(sin(x) < 1/2)", "5*π/6 + k·2π < x < 13*π/6 + k·2π (k ∈ ℤ)"),
        ("Løs(sin(x) > -1)", "3*π/2 + k·2π < x < 7*π/2 + k·2π (k ∈ ℤ)"),
        ("Løs(sin(x) >= 0)", "k·2π ≤ x ≤ π + k·2π (k ∈ ℤ)"),
        ("Løs(sin(x) >= -1)", "{x ∈ ℝ}"),
        ("Løs(cos(x) >= 1)", "x = k·2π (k ∈ ℤ)"),
        // `tan` gjentar seg etter en halv runde.
        ("Løs(tan(x) > 1)", "π/4 + k·π < x < π/2 + k·π (k ∈ ℤ)"),
        ("Løs(tan(x) < 1)", "π/2 + k·π < x < 5*π/4 + k·π (k ∈ ℤ)"),
        ("Løs(sin(x + 2π) = sin(x))", "{x ∈ ℝ}"),
        ("Løs(sin(x + 2π) = sin(x), 0 <= x <= 5)", "{0 <= x <= 5}"),
    ]);
}

/// Kan ikke delepunktene finnes eksakt, søkes de i intervallet som alt er oppgitt.
#[test]
fn an_inequality_searches_the_given_interval() {
    table(&[
        (
            "Løs(e^(-0.1x)*sin(x) > 0.2, 0 <= x <= 20)",
            "{0.205600002855 < x < 2.87179877053, 6.68406125992 < x < 8.91524567286, 13.4403641632 < x < 14.6600570285}",
        ),
        // Ingen treff i et søk er ikke et bevis for at det ikke finnes noen.
        ("Løs(x*sin(x) > 100, 0 <= x <= 10)", "cas.noSolutionInInterval"),
        ("Løs(sin(x) + cos(3x) >= 2, 0 <= x <= 2π)", "cas.noSolutionInInterval"),
        ("Løs(x*sin(x) < 100, 0 <= x <= 10)", "{0 <= x <= 10}"),
    ]);
    setika_cas::set_caveat(setika_cas::Caveat::default());
    coded("Løs(x*sin(x) > 1, 0 <= x <= 10)");
    assert!(setika_cas::caveat().searched);
}

/// Familier som ikke er lineære i `k`, telles opp i intervallet, og roten tar bare de `k` den er
/// definert for.
#[test]
fn families_that_are_not_linear_in_k_are_counted() {
    table(&[
        ("Løs(cos(sqrt(x)) = 0, 0 <= x <= 100)", "x = π^2/4 ∨ x = 9*π^2/4 ∨ x = 25*π^2/4"),
        ("Løs(sin(e^x) = 0, 0 <= x <= 2)", "x = ln(π) ∨ x = ln(2*π)"),
        ("Løs(sin(1/x) = 0, 1/10 <= x <= 1)", "x = 1/(3*π) ∨ x = 1/(2*π) ∨ x = 1/π"),
        (
            "Løs(sin(x^2) = 1/2, x >= 0)",
            "x = sqrt(2*π*k + π/6) ∨ x = sqrt(2*π*k + 5*π/6) (k ∈ ℤ, k ≥ 0)",
        ),
    ]);
}

/// Nevneren er null i π: arealet er ikke endelig, selv om de to sidene ser ut til å oppheve
/// hverandre.
#[test]
fn an_integral_over_a_pole_diverges() {
    table(&[
        ("Integral(sin(x)/(1 + cos(x)); x, 0, 2π)", "cas.divergentIntegral"),
        ("Integral(tan(x); x, 0, π)", "cas.divergentIntegral"),
        ("Integral(sin(x)/(1 + cos(x)); x, 0, π/2)", "ln(2)"),
    ]);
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

/// Mønsteret i et utvalg av `k` gjelder bare når det er vist å fortsette: et unntak, en pol eller en
/// kant langt unna `k = 0` ble ikke sett, og svaret tok med eller manglet løsninger.
#[test]
fn a_family_is_checked_beyond_the_sampled_members() {
    // 7π er medlem nummer 70 i `k·π/10`.
    let tenths = |numbers: &[i64]| {
        let list: Vec<Expr> =
            numbers.iter().map(|n| parse(&format!("x = {n}π/10")).unwrap()).collect();
        list.iter()
            .map(|e| setika_cas::display_text(&simplify(e).unwrap()))
            .collect::<Vec<_>>()
            .join(" ∨ ")
    };
    let expected = tenths(&[68, 69, 71, 72]);
    table(&[
        ("Løs(sin(10x)/((x - π)*(x - 7π)) = 0, 27π/4 < x < 29π/4)", &expected),
        ("Løs(sin(10x)/(x - 7π) = 0)", "cas.veryManySolutions"),
        ("Løs(sin(10x)/(x - π) = 0)", "x = k·π/10 (k ∈ ℤ, k ≠ 10)"),
        // Hvert 61. medlem er en pol.
        ("Løs(tan(123x) = tan(x))", "cas.veryManySolutions"),
        ("Løs(tan(3x) = tan(x))", "x = k·π (k ∈ ℤ)"),
        // Løsningene hører til `k` rundt 1000 og 100.
        (
            "Løs(sin(1/x + 1000π) = 0, 1/10 < x < 1)",
            "x = 0.106103295395 ∨ x = 0.159154943092 ∨ x = 0.318309886184",
        ),
        (
            "Løs({sin(1/x + 100π) = 0, x > 1/10}; x)",
            "x = 0.106103295395 ∨ x = 0.159154943092 ∨ x = 0.318309886184",
        ),
        ("Løs(sin(1/x) = 0)", "x = 1/(π*k) (k ∈ ℤ, k ≠ 0)"),
    ]);
}

/// Et punkt i enden av perioden søket går over, var i ingen av endene, og svaret ble `{}`.
#[test]
fn a_point_at_the_end_of_the_searched_period_is_found() {
    let found = shown("Toppunkt(cos(x + 0.2469134π))");
    assert!(found.contains("k·") && found.ends_with("1) (k ∈ ℤ)"), "{found}");
    assert_eq!(shown("Vendepunkt(sqrt(1 + cos(x)))"), "{}");
}

/// Startverdien og perioden står hver for seg også når den ukjente er ganget med `π`, `e`, en rot
/// eller en bokstav, så perioden kan leses.
#[test]
fn a_solution_on_a_common_denominator_is_split_in_offset_and_period() {
    for (input, expected) in [
        (
            "Løs(sin(pi/6*x) = 1/3)",
            "x = 6*asin(1/3)/π + k·12 ∨ x = 6 - 6*asin(1/3)/π + k·12 (k ∈ ℤ)",
        ),
        ("Løs(tan(pi*x) = 3)", "x = atan(3)/π + k (k ∈ ℤ)"),
        ("Løs(sin(pi*x) + cos(pi*x) = 1)", "x = k·2 ∨ x = 1/2 + k·2 (k ∈ ℤ)"),
        (
            "Løs(sin(a*x) = 1/3; x)",
            "x = asin(1/3)/a + k·2*π/a når a ≠ 0 ∨ x = π/a - asin(1/3)/a + k·2*π/a når a ≠ 0 (k ∈ ℤ)",
        ),
        (
            "Løs(cos(sqrt(2)*x) = 1/3)",
            "x = -sqrt(2)*acos(1/3)/2 + k·sqrt(2)*π ∨ x = sqrt(2)*acos(1/3)/2 + k·sqrt(2)*π (k ∈ ℤ)",
        ),
    ] {
        assert_eq!(shown(input), expected, "{input}");
    }
}

/// Startverdien og perioden rundes hver for seg: perioden `π/15` er 0.209, ikke `0.067·π`.
#[test]
fn offset_and_period_are_rounded_as_whole_values() {
    let decimal = |input: &str| {
        let Expr::Call { name, args } = parse(input).unwrap() else { panic!("{input}") };
        let exact = eval_command(&name, &args, Mode::Exact).unwrap();
        setika_cas::display_text(&setika_cas::decimalize(&exact, 3).unwrap())
    };
    assert_eq!(decimal("Løs(sin(pi/6*x) = 0.3)"), "x = 0.582 + k·12 ∨ x = 5.42 + k·12 (k ∈ ℤ)");
    assert_eq!(
        decimal("Løs(sin(30x) = 0.3)"),
        "x = 0.0102 + k·0.209 ∨ x = 0.0946 + k·0.209 (k ∈ ℤ)"
    );
    assert_eq!(
        decimal("Løs(sin(a*x) = 0.5; x)"),
        "x = 0.524/a + k·6.28/a når a ≠ 0 ∨ x = 2.62/a + k·6.28/a når a ≠ 0 (k ∈ ℤ)"
    );
}
