//! Svar med flere tilfeller: visning som klamme (F1), «alle verdier» (F3) og casedrøfting av én
//! likning med parameter (F4).

use setika_cas::{Mode, display_latex, display_text, eval_command};
use setika_expr::{Expr, parse};

fn answer(input: &str) -> Expr {
    let expr = parse(input).unwrap_or_else(|e| panic!("{input}: {e}"));
    let Expr::Call { name, args } = expr else { panic!("ikke en kommando: {input}") };
    eval_command(&name, &args, Mode::Exact)
        .unwrap_or_else(|e| panic!("{input}: {}", e.message().code))
}

fn text(input: &str) -> String {
    display_text(&answer(input))
}

fn latex(input: &str) -> String {
    display_latex(&answer(input))
}

#[test]
fn several_cases_are_shown_as_a_brace_with_one_row_each() {
    assert_eq!(
        latex("Løs(a x + y = 2, x - y = 0; x, y)"),
        r"\begin{cases} \left\{x = \frac{2}{a + 1}, y = \frac{2}{a + 1}\right\} & \text{når } a \neq -1 \\ \{\} & \text{når } a = -1 \end{cases}"
    );
    // Teksten har fortsatt én linje.
    assert_eq!(
        text("Løs(a x + y = 2, x - y = 0; x, y)"),
        "{{x = 2/(a + 1), y = 2/(a + 1)} når a ≠ -1, {} når a = -1}"
    );
}

#[test]
fn one_case_alone_and_same_conditions_are_not_a_brace() {
    assert_eq!(latex("Løs(x/a = 1; x)"), r"\{x = a \text{ når } a \neq 0\}");
    // To løsninger under samme betingelse er ikke to tilfeller.
    assert!(!latex("Løs(x^2 = a; x)").contains("cases"));
    // En løsning uten betingelse blant tilfeller er en union, ikke en klamme.
    assert!(!latex("Løs(x*(x^2 - a) = 0; x)").contains("cases"));
}

#[test]
fn every_unknown_free_is_shown_as_all_values() {
    assert_eq!(
        text("Løs(a x + a y = 0, a x = 0; x, y)"),
        "{{x = 0, y = 0} når a ≠ 0, x, y ∈ ℝ når a = 0}"
    );
    assert!(
        latex("Løs(a x + a y = 0, a x = 0; x, y)")
            .contains(r"x, y \in \mathbb{R} & \text{når } a = 0")
    );
    // Uten betingelse.
    assert_eq!(text("Løs(x + y = x + y; x, y)"), "{x, y ∈ ℝ}");
    // Én ukjent vises på samme måte.
    assert_eq!(text("Løs(x = x)"), "{x ∈ ℝ}");
    assert_eq!(text("Løs(x^2 + 1 > 0)"), "{x ∈ ℝ}");
}

#[test]
fn one_equation_with_a_parameter_gets_the_cases_of_a_system() {
    assert_eq!(text("Løs(a x = 1; x)"), "{x = 1/a når a ≠ 0, {} når a = 0}");
    assert_eq!(text("Løs(a x = a; x)"), "{x = 1 når a ≠ 0, x ∈ ℝ når a = 0}");
    // Uten nullpunkt i koeffisienten er det ingen tilfeller.
    assert_eq!(text("Løs(x + a = 3; x)"), "x = 3 - a");
}

#[test]
fn equations_with_conditions_on_the_unknown_keep_the_old_answer() {
    assert_eq!(text("Løs(a/x = a; x)"), "{x = 1 når a ≠ 0}");
    assert_eq!(text("Løs(1/x = a; x)"), "{x = 1/a når a ≠ 0}");
}

#[test]
fn a_union_is_not_mixed_with_cases() {
    assert_eq!(text("Løs(a x = 1 ∨ x = 3; x)"), "{x = 1/a når a ≠ 0, x = 3}");
}

#[test]
fn full_cases_for_one_equation_need_exactly_one_parameter() {
    // Med to eller flere parametre gis det generelle svaret med betingelser, som før.
    assert_eq!(text("Løs(a x + b = 0; x)"), "{x = -b/a når a ≠ 0}");
    assert_eq!(text("Løs(p*V = n*R*T; T)"), "{T = V*p/(R*n) når R ≠ 0 og n ≠ 0}");
    assert_eq!(text("Løs(y = a x + b; x)"), "{x = (y - b)/a når a ≠ 0}");
    // Et likningssett drøftes fullt, også med flere parametre.
    assert_eq!(
        text("Løs(a x + b y = 1, x + y = 2; x, y)"),
        "{{x = (1 - 2*b)/(a - b), y = (2*a - 1)/(a - b)} når a ≠ b, x = 2 - y når a = 1/2 og b = 1/2, {} når a = b og b ≠ 1/2}"
    );
}

/// E35 (2): det generelle svaret med betingelser har også tilfellet der likningen gjelder for
/// alle verdier av den ukjente, ellers ser `x = 0` ut som hele svaret når `a = b = 0`.
#[test]
fn the_case_where_every_value_solves_the_equation_is_kept() {
    assert_eq!(
        text("Løs(a x^2 + b x = 0; x)"),
        "{x = 0, x = -b/a når a ≠ 0, x ∈ ℝ når a = 0 og b = 0}"
    );
    // To tilfeller der alle verdier løser likningen, hver for seg.
    assert_eq!(
        text("Løs(a b x^2 + c x = 0; x)"),
        "{x = 0, x = -c/(a*b) når a ≠ 0 og b ≠ 0, x ∈ ℝ når a = 0 og c = 0, x ∈ ℝ når b = 0 og c = 0}"
    );
    assert_eq!(
        text("Løs((a - 1) x^2 + (b - 2) x = 0; x)"),
        "{x = 0, x = (2 - b)/(a - 1) når a ≠ 1, x ∈ ℝ når a = 1 og b = 2}"
    );
    // Uendret: gjelder ingen rot der, sier betingelsene alt (formelen står uten flere tilfeller),
    // et konstantledd utelukker tilfellet, og lineær med én parameter drøftes som før.
    assert_eq!(text("Løs(a x = b; x)"), "{x = b/a når a ≠ 0}");
    assert_eq!(text("Løs(a x^2 = 0; x)"), "{x = 0 når a ≠ 0}");
    assert_eq!(text("Løs(x^2 + a x = 0; x)"), "x = 0 ∨ x = -a");
    assert_eq!(text("Løs(a x = 0; x)"), "{x = 0 når a ≠ 0, x ∈ ℝ når a = 0}");
}

/// E35 (2): `Bytt` i et svar der én gren sier at alle verdier løser likningen, gir den grenen.
#[test]
fn substituting_into_the_identity_case_gives_all_values() {
    let solved = answer("Løs(a x^2 + b x = 0; x)");
    let replaced = eval_command(
        "Bytt",
        &[solved, parse("a = 0").unwrap(), parse("b = 0").unwrap()],
        Mode::Exact,
    )
    .unwrap();
    assert_eq!(display_text(&replaced), "{x ∈ ℝ}");
}

/// `KLøs` med parametre: vilkårene `… ≠ 0` står som i `Løs`, så en verdi satt inn senere ikke gir
/// en rot som ikke gjelder. Fortegnsvilkår gjelder ikke for komplekse røtter.
#[test]
fn complex_solutions_keep_their_nonzero_conditions() {
    for (input, wanted) in [
        ("KLøs(x/(x-a) = 0; x)", "{x = 0 når a ≠ 0}"),
        ("KLøs(x^2/(x-a) = 0; x)", "{x = 0 når a ≠ 0}"),
        ("KLøs((x-1)/(x-a) = 0; x)", "{x = 1 når a ≠ 1}"),
        ("KLøs(a x = b; x)", "{x = b/a når a ≠ 0}"),
        ("KLøs(x^2 = a; x)", "x = -sqrt(a) ∨ x = sqrt(a)"),
    ] {
        assert_eq!(text(input), wanted, "{input}");
    }
}

/// Tilfellet der alle tall er løsninger, beholder kravene likningen stiller til parametrene: med
/// `c = 0` er venstresiden ikke definert.
#[test]
fn the_identity_case_keeps_the_parameter_requirements() {
    assert_eq!(
        text("Løs((a x^2 + b x)/c = 0; x)"),
        "{x = 0 når c ≠ 0, x = -b/a når c ≠ 0 og a ≠ 0, x ∈ ℝ når a = 0 og b = 0 og c ≠ 0}"
    );
}

/// E90: når en parameterverdi gjør likningen til en identitet på definisjonsmengden, står
/// tilfellet også når det ikke finnes andre røtter (ellers ser `{}` ut som hele svaret), og det
/// gjelder bare der likningen er definert.
#[test]
fn identities_on_the_domain_are_kept_without_other_roots() {
    assert_eq!(text("Løs(x^2/x = a x; x)"), "{x < 0 når a = 1, x > 0 når a = 1}");
    assert_eq!(text("Løs(x^2/x = a x)"), "{x < 0 når a = 1, x > 0 når a = 1}");
    assert_eq!(text("Løs(x/x = a; x)"), "{x < 0 når a = 1, x > 0 når a = 1}");
    assert_eq!(text("Løs((x^2 - 1)/(x - 1) = x + a; x)"), "{x < 1 når a = 1, x > 1 når a = 1}");
    assert_eq!(
        text("Løs(x/x = a^2; x)"),
        "{x < 0 når a = -1, x > 0 når a = -1, x < 0 når a = 1, x > 0 når a = 1}"
    );
    // Over ℂ unntas punktene der likningen ikke er definert.
    assert_eq!(text("KLøs(x^2/x = a x; x)"), "{x ∈ ℂ når a = 1 og x ≠ 0}");
}

/// Identitetstilfellene følger forutsetningene og grensene for den ukjente (E90, nærliggende
/// former): `a = 1` gjelder bare innenfor kravene, og en parameterforutsetning som utelukker
/// verdien, fjerner tilfellet.
#[test]
fn identities_respect_assumptions_and_bounds() {
    assert_eq!(text("Løs(x^2/x = a x, x > 0; x)"), "{x > 0 når a = 1}");
    assert_eq!(text("Løs(x^2/x = a x, a > 0; x)"), "{x < 0 når a = 1, x > 0 når a = 1}");
    assert_eq!(text("Løs(x^2/x = a x, a < 0; x)"), "{}");
    assert_eq!(text("Løs(x/x = 1, x > 0; x)"), "{x > 0}");
    assert_eq!(
        text("Løs(x^2/x = a x, -5 <= x <= 5; x)"),
        "{-5 <= x and x < 0 når a = 1, 0 < x and x <= 5 når a = 1}"
    );
    assert_eq!(text("Løs(x^2/x = a x, 0 <= x <= 5; x)"), "{0 < x and x <= 5 når a = 1}");
}

/// `KLøs` løser over ℂ: «alle verdier» er alle komplekse tall, med unntakene der likningen ikke
/// er definert, og identitetstilfellene med parametre står som i `Løs`.
#[test]
fn complex_solve_says_all_complex_numbers() {
    assert_eq!(text("KLøs(0x = 0)"), "{x ∈ ℂ}");
    assert_eq!(text("KLøs(x + 1 = x + 1; x)"), "{x ∈ ℂ}");
    assert_eq!(text("KLøs(x/x = 1; x)"), "{x ∈ ℂ når x ≠ 0}");
    assert_eq!(text("KLøs((x^2 - 1)/(x - 1) = x + 1; x)"), "{x ∈ ℂ når x ≠ 1}");
    assert_eq!(
        text("KLøs(a x^2 + b x = 0; x)"),
        "{x = 0, x = -b/a når a ≠ 0, x ∈ ℂ når a = 0 og b = 0}"
    );
    assert_eq!(text("Løs(0x = 0)"), "{x ∈ ℝ}");
}

/// F2: unntak som ikke kan listes (uendelig mange, bare numeriske, eller med en parameter) står
/// som kravet selv; svaret sier aldri «alle tall» der likningen ikke er definert.
#[test]
fn identities_keep_exceptions_that_cannot_be_listed() {
    assert_eq!(text("KLøs(1/sin(x) = 1/sin(x); x)"), "{x ∈ ℂ når sin(x) ≠ 0}");
    assert_eq!(text("KLøs(1/(x^5 + x + 1) = 1/(x^5 + x + 1); x)"), "{x ∈ ℂ når x^5 + x + 1 ≠ 0}");
    assert_eq!(text("KLøs(1/(x - a) = 1/(x - a); x)"), "{x ∈ ℂ når x ≠ a}");
    assert_eq!(text("Løs(1/(x - a) = 1/(x - a); x)"), "{x ∈ ℝ når x ≠ a}");
    assert_eq!(text("Løs((x^2 - a^2)/(x - a) = x + a; x)"), "{x ∈ ℝ når x ≠ a}");
    assert_eq!(text("Løs(a x = a x; x)"), "{x ∈ ℝ}");
}

/// E59 F6: en rot like ved en kant av definisjonsmengden avrundes mot innsiden, så tallet som
/// vises ligger i mengden (`x² − 2 > 0`).
#[test]
fn a_root_next_to_the_domain_edge_is_rounded_inwards() {
    assert_eq!(text("Løs(ln(x^2 - 2) + 27 + x = 0, 0 <= x <= 3; x)"), "x = 1.414213563");
    let all = text("Løs(ln(x^2 - 2) + 27 + x = 0; x)");
    assert!(all.contains("x = -1.414213563") && all.contains("x = 1.414213563"), "{all}");
}
