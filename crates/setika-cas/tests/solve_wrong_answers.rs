//! Bølge 6, W16: svar fra `Løs` som så riktige ut, men var gale eller manglet (E33, E35).

use setika_cas::{Mode, clear_approximation, eval_command, was_approximated};
use setika_expr::{Expr, parse, to_text};

fn answer(input: &str) -> String {
    let expr = parse(input).unwrap_or_else(|e| panic!("{input}: {e}"));
    let Expr::Call { name, args } = expr else { panic!("ikke en kommando: {input}") };
    match eval_command(&name, &args, Mode::Exact) {
        Ok(e) => to_text(&e),
        Err(e) => e.message().code.to_string(),
    }
}

fn table(cases: &[(&str, &str)]) {
    let failures: Vec<String> = cases
        .iter()
        .filter(|(input, expected)| answer(input) != *expected)
        .map(|(input, expected)| {
            format!("{input}\n    ventet: {expected}\n    fikk:   {}", answer(input))
        })
        .collect();
    assert!(failures.is_empty(), "{} avvik:\n{}", failures.len(), failures.join("\n"));
}

/// E35 (4): et negativt forhold gir ledd med vekslende fortegn, og antallet er et helt tall.
#[test]
fn negative_ratio_term_count() {
    table(&[
        ("Løs(GeometriskLedd(2, -3, n) = -54)", "{n = 4}"),
        ("Løs(GeometriskLedd(2, -3, n) = 18)", "{n = 3}"),
        ("Løs(GeometriskLedd(2, -3, n) = 2)", "{n = 1}"),
        ("Løs(GeometriskLedd(1/2, -2, n) = 8)", "{n = 5}"),
        ("Løs(GeometriskLedd(2, -3, 2n) = 18)", "{n = 3/2}"),
        // 54 = 2·27 trenger (−3)^(n−1) = 27, som ingen hel eksponent gir; 100 er ingen potens av 3.
        ("Løs(GeometriskLedd(2, -3, n) = 54)", "cas.countNotWhole"),
        ("Løs(GeometriskLedd(2, -3, n) = 100)", "cas.countNotWhole"),
        ("Løs(GeometriskLedd(2, 3, n) = 54)", "{n = 4}"),
    ]);
}

/// E33: en sum av absoluttverdier som er konstant på et intervall, gir intervallet som svar.
#[test]
fn absolute_values_constant_on_an_interval() {
    table(&[
        ("Løs(abs(x - 3) + abs(x + 1) = 4)", "{-1 <= x <= 3}"),
        ("Løs(abs(x) + abs(x - 1) = 1)", "{0 <= x <= 1}"),
        ("Løs(abs(x - 2) - abs(x + 2) = 4)", "{x <= -2}"),
        ("Løs(abs(x - 3) + abs(x + 1) = 4, x > 0)", "{0 < x <= 3}"),
        // Med søkeområde gir ulikhetene stykket innenfor grensene (E33, rettet 2026-12-17).
        ("Løs(abs(x) = x, -5 <= x <= 5; x)", "{0 <= x <= 5}"),
    ]);
}

/// E33: en startverdi `x = 2` er ikke en likning til i et system når `x` er den eneste ukjente.
#[test]
fn start_value_is_not_a_second_equation() {
    table(&[
        ("NLøs(x^3 - 2 = 0, x = 2)", "cas.solveStart"),
        ("Løs(x^3 - 2 = 0, x = 2)", "cas.solveStart"),
        ("NLøs(cos(x) = x, x = 1)", "cas.solveStart"),
        // Et ekte system, og en bevisst likning med ukjente etter semikolon, løses som før.
        ("Løs(x + y = 3, x = 2)", "{{x = 2, y = 1}}"),
        ("Løs(x^2 = 4, x = 2; x)", "{x = 2}"),
        // Tre likninger er et system, også når en av dem ser ut som en startverdi.
        ("Løs(x^2 = 4, y = x, x = 2)", "{{x = 2, y = 2}}"),
        ("NLøs(x^3 - 2 = 0, 1 <= x <= 3)", "{x = cbrt(2)}"),
    ]);
}

/// E33: et system med antall og en annen ukjent forkaster løsningen der antallet ikke er helt.
#[test]
fn counts_in_a_system() {
    table(&[("Løs({Sum(2k; k, 1, n) = a, a = 110}; n, a)", "{{n = 10, a = 110}}")]);
}

/// E43: en listeoppsummering er regnet ut og forenklet før `Løs` får den (`Sum(x/x, x)` blir
/// `x + 1`); kravene i leddene slik de ble skrevet, gjelder likevel.
#[test]
fn requirements_in_list_summaries_are_kept() {
    let solve = |computed: &str, written: &str| {
        let Expr::Call { args, .. } = parse(&format!("Løs({computed}; x)")).unwrap() else {
            panic!()
        };
        let written = parse(written).unwrap();
        to_text(&setika_cas::eval_command_written("Løs", &args, Mode::Exact, &written).unwrap())
    };
    assert_eq!(solve("x + 1 = 1", "Sum(x/x, x) = 1"), "{}");
    assert_eq!(solve("x = 0", "Produkt(x/x, x) = 0"), "{}");
    assert_eq!(solve("(x + 1)/2 = 1/2", "Snitt(x/x, x) = 1/2"), "{}");
    // Kravet stryker bare det som bryter det.
    assert_eq!(solve("x + 1 = 3", "Sum(x/x, x) = 3"), "{x = 2}");
    // En rekke har ikke ledd skrevet av eleven som liste; antallet leses som før.
    let Expr::Call { args, .. } = parse("Løs(n^3/3 + n^2/2 + n/6 = 14; n)").unwrap() else {
        panic!()
    };
    let written = parse("Sum(k^2; k, 1, n) = 14").unwrap();
    assert_eq!(
        to_text(&setika_cas::eval_command_written("Løs", &args, Mode::Exact, &written).unwrap()),
        "{n = 3}"
    );
}

/// E58 (2): en ulikhet med grenser funnet ved søk er en tilnærming og merkes slik (vises med «≈»),
/// mens eksakte grenser ikke merkes.
#[test]
fn searched_inequality_bounds_are_approximations() {
    let approximated = |input: &str| {
        clear_approximation();
        let out = answer(input);
        (out, was_approximated())
    };
    for input in ["Løs(e^x > x^2)", "Løs(e^x >= x + 2)", "Løs(x^3 + x + 1 > 0)"] {
        let (out, flag) = approximated(input);
        assert!(flag, "{input} gir {out} uten merket for tilnærming");
    }
    for input in ["Løs(x^2 < 2)", "Løs(x > 3/2)"] {
        let (out, flag) = approximated(input);
        assert!(!flag, "{input} gir {out} med merket for tilnærming");
    }
}

/// E58 (5): lineære ulikheter med parameter. Fortegnet fra antakelsen avgjør retningen; uten
/// antakelse og med én parameter drøftes tilfellene.
#[test]
fn linear_inequalities_with_a_parameter() {
    table(&[
        ("Løs(a x > 1, a > 0; x)", "{x > 1/a}"),
        ("Løs(a x > 1, a < 0; x)", "{x < 1/a}"),
        ("Løs(1 < a x, a > 0; x)", "{x > 1/a}"),
        ("Løs(a x + b > 0, a > 0; x)", "{x > -b/a}"),
        ("Løs(x/a > 1, a > 0; x)", "{x > a}"),
        ("Løs(2x + k >= 3; x)", "{x >= 3/2 - k/2}"),
        ("Løs(a x > 1; x)", "{Når(x > 1/a, a > 0), Når(x < 1/a, a < 0)}"),
        ("Løs(a x <= a; x)", "{Når(x <= 1, a > 0), Når(x >= 1, a < 0), Når(Alle(x), a = 0)}"),
        ("Løs((a - 1) x > 2; x)", "{Når(x > 2/(a - 1), a > 1), Når(x < 2/(a - 1), a < 1)}"),
        ("Løs(a x + b > 0; x)", "cas.inequalityParameterSign"),
    ]);
}

/// E33: en likning som holder på et helt stykke, gir stykket også med grenser på den ukjente.
#[test]
fn a_stretch_with_bounds_is_the_answer() {
    table(&[
        ("Løs(abs(x - 3) + abs(x + 1) = 4, -5 <= x <= 5)", "{-1 <= x <= 3}"),
        ("Løs(abs(x - 3) + abs(x + 1) = 4, 0 <= x <= 5)", "{0 <= x <= 3}"),
    ]);
}

/// E33: en periodisk familie der bare annenhvert medlem er i definisjonsmengden, gir de som er det.
#[test]
fn families_with_excluded_members_keep_the_rest() {
    table(&[
        ("Løs(cos(x)/(1 + sin(x)) = 0)", "{Når(x = 2*π*k + π/2, Heltall(k))}"),
        ("Løs(sin(x)/(1 - cos(x)) = 0)", "{Når(x = 2*π*k + π, Heltall(k))}"),
        ("Løs(sin(x)/(1 + cos(x)) = 0)", "{Når(x = 2*π*k, Heltall(k))}"),
    ]);
}

/// E64 (2): en rot søket finner, som er en enkel brøk og stemmer eksakt, vises eksakt uten ≈.
#[test]
fn searched_roots_that_are_simple_fractions_are_exact() {
    for (input, expected) in
        [("Løs(acos(x) - 2 asin(x) = π; x)", "{x = -1/2}"), ("Løs(ln(x) = x - 1)", "{x = 1}")]
    {
        clear_approximation();
        assert_eq!(answer(input), expected, "{input}");
        assert!(!was_approximated(), "{input}");
    }
    clear_approximation();
    assert_eq!(answer("Løs(sin(x) = x/2)").matches('.').count(), 2);
    assert!(was_approximated());
}

/// E64 (1): tre irrasjonale reelle røtter i en tredjegradslikning gis eksakt på cosinusform.
#[test]
fn cubics_with_three_irrational_roots_are_exact() {
    clear_approximation();
    assert_eq!(
        answer("Løs(x^3 - 3x + 1 = 0)"),
        "{x = 2*cos(10*π/9), x = 2*cos(4*π/9), x = 2*cos(2*π/9)}"
    );
    assert!(!was_approximated());
    assert_eq!(
        answer("Løs(2x^3 - 6x^2 + 3 = 0)"),
        "{x = 1 + 2*cos(acos(1/4)/3 - 4*π/3), x = 1 + 2*cos(acos(1/4)/3 - 2*π/3), x = 1 + 2*cos(acos(1/4)/3)}"
    );
}

/// E58 (8): én rot med én parameter og grenser på den ukjente gir roten med vilkåret på parameteren.
#[test]
fn bounds_on_the_unknown_become_a_condition_on_the_parameter() {
    table(&[
        ("Løs(5/2 x + 1 = y, 0 <= x <= 4; x)", "{Når(x = 2*y/5 - 2/5, 1 <= y <= 11)}"),
        ("Løs(a x = 1, 0 <= x <= 3; x)", "{Når(x = 1/a, a >= 1/3)}"),
        ("Løs(x - a = 0, x > 2; x)", "{Når(x = a, a > 2)}"),
    ]);
}

/// #97: en antakelse om fortegnet til en parameter brukes i svaret, så `|k|` blir `k` når `k > 0`
/// og `−k` når `k < 0`. Uten antakelse står `|k|`.
#[test]
fn an_assumption_on_a_parameter_is_used_in_the_answer() {
    table(&[
        ("Løs(2x^2 = 9k^2, k > 0; x)", "{x = -3*sqrt(2)*k/2, x = 3*sqrt(2)*k/2}"),
        ("Løs(2x^2 = 9k^2, k < 0; x)", "{x = 3*sqrt(2)*k/2, x = -3*sqrt(2)*k/2}"),
        ("Løs(2x^2 = 9k^2; x)", "{x = -3*sqrt(2)*abs(k)/2, x = 3*sqrt(2)*abs(k)/2}"),
        ("Løs(x^2 = 5k^2, k > 0; x)", "{x = -sqrt(5)*k, x = sqrt(5)*k}"),
        ("Løs(sqrt(x^2 + k^2) = 2k, k > 0; x)", "{x = -sqrt(3)*k, x = sqrt(3)*k}"),
        ("Løs(x^2 = 9k^2, k >= 0; x)", "{x = -3*k, x = 3*k}"),
    ]);
}

/// S56 F3: fakultet av en ukjent er definert for argument `≥ 0`. Gammafunksjonen mellom de negative
/// hele tallene ga `n! = 120` tolv svar til.
#[test]
fn factorial_of_an_unknown_needs_a_nonnegative_argument() {
    table(&[
        ("Løs(n! = 120; n)", "{n = 5}"),
        ("Løs(n!/(n-2)! = 56; n)", "{n = 8}"),
        ("Løs(n! = 1; n)", "{n = 0, n = 1}"),
        ("Løs((n+1)! = 24; n)", "{n = 3}"),
        ("Løs((3-n)! = 24; n)", "{n = -1}"),
        ("Løs(factorial(n) = 120; n)", "{n = 5}"),
        ("Løs(sqrt(n!) = 12; n)", "{n = 5.10626713675}"),
        ("Løs(n! = 120, -5 < n < 6)", "{n = 5}"),
        ("Løs(n! <= 24; n)", "{0 <= n <= 4}"),
        // Systemer går gjennom Newtons metode, som har egen kontroll.
        ("Løs({n! = 6, m = n + 1}; n, m)", "{{n = 3, m = 4}}"),
    ]);
}

/// Et tall satt rett inn regnes fortsatt ut med gammafunksjonen.
#[test]
fn factorial_of_a_negative_decimal_is_still_a_number() {
    let value = setika_cas::simplify(&parse("(-0.5)!").unwrap()).unwrap();
    assert!(
        (setika_expr::eval_f64(&value, &setika_expr::EmptyEnv).unwrap() - 1.772_453_850_9).abs()
            < 1e-9
    );
}

/// S56 F2: en rot fra søket er avrundet til tolv sifre og falt ut av `x <= 2π`, eller ble med i
/// `x < π/2`. Endepunktet hører med bare når intervallet er lukket der.
#[test]
fn a_searched_root_at_the_end_follows_the_interval() {
    let roots = |input: &str| -> Vec<f64> {
        let shown = answer(input);
        let inner = shown.trim_matches(['{', '}']);
        inner
            .split(", ")
            .map(|r| r.strip_prefix("x = ").and_then(|v| v.parse().ok()))
            .collect::<Option<_>>()
            .unwrap_or_else(|| panic!("{input}: {shown}"))
    };
    // Røttene er heltallsganger av π/2.
    for (interval, want) in [
        ("0 <= x <= 2pi", 0..=4),
        ("0 < x < 2pi", 1..=3),
        ("0 <= x < 2pi", 0..=3),
        ("0 < x <= 2pi", 1..=4),
        ("0 <= x <= pi", 0..=2),
        ("0 <= x <= 3pi", 0..=6),
        ("-pi <= x < pi", -2..=1),
        ("pi/2 < x < 3pi/2", 2..=2),
        ("pi/2 <= x <= 3pi/2", 1..=3),
        // En desimal grense like ved roten er ikke roten.
        ("0 <= x <= 6.28", 0..=3),
        ("0 < x < 6.2832", 1..=4),
    ] {
        // En dobbel rot finnes med færre sifre; to intervaller holder for den.
        let double = matches!(interval, "0 <= x <= 2pi" | "0 < x < 2pi");
        let equations = ["sin(6x) + 4sin(2x) = 0", "(sin(6x) + 4sin(2x))^2 = 0"];
        for equation in &equations[..if double { 2 } else { 1 }] {
            let input = format!("Løs({equation}, {interval})");
            let found = roots(&input);
            let want: Vec<f64> =
                want.clone().map(|k| f64::from(k) * std::f64::consts::FRAC_PI_2).collect();
            assert!(
                found.len() == want.len()
                    && found.iter().zip(&want).all(|(a, b)| (a - b).abs() < 1e-7),
                "{input}: {found:?}"
            );
        }
    }
    // Ligger alle røttene i de åpne endene, er det ingen igjen.
    table(&[("Løs(sin(6x) + 4sin(2x) = 0, 0 < x < pi/2)", "cas.noSolutionInInterval")]);
}
