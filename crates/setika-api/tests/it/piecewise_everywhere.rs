//! En delt forskrift er en funksjon som alle andre: kommandoene, figuren og regningen gir de samme
//! svarene som når bitene regnes hver for seg, også for `f'`, for uttrykk med `f` i, for
//! forskrifter skrevet med `Hvis`, og når en bit er ett punkt.

use setika_api::Session;
use setika_doc::AngleUnit;

use crate::common::{code, put, ten_digits};

const F: &str = "f(x) := x + 2, x < 1; x^2, x >= 1";

/// Alle linjene i svaret på den siste raden, eller feilkoden.
fn last(s: &mut Session, rows: &[&str]) -> String {
    let row = rows.iter().map(|text| put(s, text)).last().expect("en rad");
    match code(&row) {
        Some(code) => format!("ERR {code}"),
        None => {
            let lines: Vec<_> = row.result.iter().map(|l| l.value.text.as_str()).collect();
            lines.join(" | ")
        }
    }
}

fn degrees() -> Session {
    let mut s = ten_digits();
    let mut settings = s.settings();
    settings.angle_unit = AngleUnit::Degrees;
    s.set_settings(settings);
    s
}

fn check(session: fn() -> Session, cases: &[(&[&str], &str)]) {
    let failures: Vec<String> = cases
        .iter()
        .map(|(rows, expected)| (rows, expected, last(&mut session(), rows)))
        .filter(|(_, expected, got)| *expected != got)
        .map(|(rows, expected, got)| format!("{rows:?}\n  ventet: {expected}\n  fikk:   {got}"))
        .collect();
    assert!(failures.is_empty(), "\n{}", failures.join("\n"));
}

/// Punktene i figuren har eksakte koordinater når biten de ligger på, gir dem.
#[test]
fn points_on_a_piecewise_graph_are_exact() {
    let g = "g(x) := f(x) - 3";
    check(
        ten_digits,
        &[
            (&[F, "Skjæring(f, 3x)"], "A = (3, 9)"),
            (&[F, g, "Skjæring(g, 4)"], "A = (sqrt(7), 4)"),
            (&[F, g, "SkjæringYAkse(g)"], "A = (0, -1)"),
            (&[F, g, "Skjæring(g, y = x)"], "A = (1/2 + sqrt(13)/2, 1/2 + sqrt(13)/2)"),
            (&[F, "g(x) := 5 - x", "Skjæring(f, g)"], "A = (sqrt(21)/2 - 1/2, 11/2 - sqrt(21)/2)"),
        ],
    );
}

/// `f'` av en delt funksjon er kjent i alle kommandoene, uten at den har en egen rad.
#[test]
fn the_derivative_of_a_piecewise_function_is_known_by_name() {
    check(
        ten_digits,
        &[
            (&[F, "Skjæring(f', 4)"], "A = (2, 4)"),
            (&[F, "Skjæring(f'(x), y = 4)"], "A = (2, 4)"),
            (&[F, "Skjæring(f', f)"], "A = (-1, 1) | B = (2, 4)"),
            (&[F, "g(x) := f'(x) + 1", "Skjæring(g, y = 4)"], "A = (3/2, 4)"),
            (&[F, "Integral(f'; 0, 2)"], "4"),
            (&[F, "IntegralMellom(f, f'; 1, 2)"], "-2/3"),
            (&[F, "Løs(f' = 4)"], "x = 2"),
            (&[F, "Tangent(2, f')"], "l: y = 2*x"),
            (&[F, "Tangent(2, f'(x))"], "l: y = 2*x"),
            // Samme regel for en vanlig funksjon.
            (&["f(x) := x^2", "Tangent(2, f')"], "l: y = 2*x"),
            (&["f(x) := x^2", "Tangent((2, f'(2)), f')"], "l: y = 2*x"),
        ],
    );
}

/// Et uttrykk med en delt funksjon i deles likt i alle kommandoene.
#[test]
fn an_expression_with_a_piecewise_function_is_split() {
    let f = "f(x) := x^2, 0 <= x <= 1; 2 - x, 1 < x <= 3";
    check(
        ten_digits,
        &[
            (&[F, "Tangent(2, f(x) + 1)"], "l: y = 4*x - 3"),
            (&[F, "Tangent(2, f + 1)"], "l: y = 4*x - 3"),
            (&[f, "Maks(2f(x))"], "2"),
            (&[f, "Maks(f(x) + 1)"], "2"),
            (&[f, "Min(2f'(x) - 1)"], "-3"),
            (&[F, "Min(f')"], "1"),
            // Største verdi av 2x på [0, 1⟩ nås ikke.
            (&[f, "Maks(f')"], "ERR fn.notAttained"),
            (&[f, "h(x) := x, 0 <= x <= 2", "Min(f(x) + h(x))"], "0"),
            (&[F, "Maks(f', 0, 2)"], "ERR list.summaryInterval"),
            (&[F, "Maks(f(x) + 1, 0, 2)"], "ERR list.summaryInterval"),
            (&[F, "Snitt(f'(x))"], "ERR list.summaryFunction"),
        ],
    );
}

/// En liste som argument gir verdien for hvert tall, også når funksjonen har en mengde.
#[test]
fn a_list_of_arguments_gives_a_list_of_values() {
    let f = "f(x) := x^2, 0 <= x <= 1; 2 - x, 1 < x <= 3";
    let half = "f(x) := x^2, x > 0";
    check(
        ten_digits,
        &[
            (&["f(x) := x^2", "f({1, 2, 3})"], "{1, 4, 9}"),
            (&["f(x) := 3", "f({1, 2, 3})"], "{3, 3, 3}"),
            (&[half, "f({1, 2, 3})"], "{1, 4, 9}"),
            (&[half, "f'({1, 2, 3})"], "{2, 4, 6}"),
            (&[half, "Sum(f({1, 2, 3}))"], "14"),
            (&[half, "L := {1, 2, 3}", "f(L)"], "{1, 4, 9}"),
            (&[half, "f({-1, 2})"], "ERR cas.undefinedAt"),
            (&[f, "f({1, 2, 3})"], "{1, 0, -1}"),
            (&[f, "2*f({1, 2, 3})"], "{2, 0, -2}"),
            (&[f, "f({1, 2, 5})"], "ERR cas.undefinedAt"),
        ],
    );
}

/// Figuren leser bitene i den vinkelenheten arket har.
#[test]
fn a_piecewise_graph_follows_the_angle_unit() {
    let f = "f(x) := asin(x), x < 0; x*60, x >= 0";
    let g = "f(x) := sin(x), x < 90; 1, x >= 90";
    check(
        degrees,
        &[
            (&[f, "Skjæring(f(x) + 30, y = 0)"], "A = (-1/2, 0)"),
            (&[f, "h(x) := f(x) + 30", "SkjæringYAkse(h)"], "A = (0, 30)"),
            (&[g, "g(x) := f'(x) + 1", "SkjæringYAkse(g)"], "A = (0, 1 + π/180)"),
        ],
    );
}

/// En bit som er ett punkt, er med overalt: verdien der avgjør, ikke forskriften ved siden av.
#[test]
fn a_piece_that_is_one_point_counts() {
    let zero = "f(x) := x + 2, x ≠ 2; 0, x = 2";
    let three = "f(x) := x + 2, x ≠ 2; 3, x = 2";
    let hole = "f(x) := x + 2, x ≠ 2";
    let filled = "f(x) := (x^2 - 4)/(x - 2), x ≠ 2; 3, x = 2";
    check(
        ten_digits,
        &[
            (&[zero, "Nullpunkt(f)"], "A = (-2, 0) | B = (2, 0)"),
            (&[zero, "Skjæring(f, y = 0)"], "A = (-2, 0) | B = (2, 0)"),
            (&[zero, "Løs(f(x) = 0)"], "x = -2 ∨ x = 2"),
            (&[three, "Skjæring(f, y = 3)"], "A = (1, 3) | B = (2, 3)"),
            (&[three, "Nullpunkt(f)"], "A = (-2, 0)"),
            // Med én formel er punktet utenfor definisjonsmengden.
            (&[hole], "f(x) = x + 2, x != 2"),
            (&[hole, "f(2)"], "ERR cas.undefinedAt"),
            (&[hole, "Løs(f(x) = 4)"], "{}"),
            (&[hole, "Grense(f(x); x, 2)"], "4"),
            (&[hole, "Deriver(f)"], "f'(x) = 1, x != 2"),
            (&[hole, "Integral(f; 0, 4)"], "16"),
            (&[filled, "f(2)"], "3"),
            (&[filled, "Grense(f(x); x, 2)"], "4"),
            (&[filled, "Løs(f(x) = 3)"], "x = 1 ∨ x = 2"),
            (&[filled, "Løs(f(x) = 4)"], "{}"),
            (&[filled, "Bunnpunkt(f)"], "A = (2, 3)"),
            (&["f(x) := x + 1, x ≠ 2; a, x = 2", "Nullpunkt(f)"], "{x = -1, x = 2 når a = 0}"),
            (&["f(x) := 0, 2 <= x <= 2", "Nullpunkt(f)"], "A = (2, 0)"),
            (&["f(x) := 0, x >= 2", "Nullpunkt(f)"], "ERR cas.zeroEverywhere"),
            // Kontinuitet i 2 med en ukjent verdi.
            (
                &["f(x) := (x^2 - 4)/(x - 2), x ≠ 2; a, x = 2", "Løs(Grense(f; x, 2) = f(2); a)"],
                "a = 4",
            ),
        ],
    );
}

/// Vilkåret i `Hvis` kan være enhver ulikhet i variabelen som løses eksakt, ikke bare `x < 1`.
#[test]
fn the_condition_of_an_if_is_solved_for_the_variable() {
    let with = |condition: &str| format!("f(x) := Hvis({condition}, x^2 - 1, 2 - x)");
    for (condition, pieces) in [
        ("2x < 3", "x^2 - 1, x < 3/2; 2 - x, x >= 3/2"),
        ("x - 1 < 0", "x^2 - 1, x < 1; 2 - x, x >= 1"),
        ("-x < 1", "x^2 - 1, x > -1; 2 - x, x <= -1"),
        ("abs(x) < 2", "x^2 - 1, -2 < x < 2; 2 - x, x <= -2; 2 - x, x >= 2"),
        ("x^2 < 4", "x^2 - 1, -2 < x < 2; 2 - x, x <= -2; 2 - x, x >= 2"),
        ("x < 0 ∨ x > 3", "x^2 - 1, x < 0; x^2 - 1, x > 3; 2 - x, 0 <= x <= 3"),
        ("e^x < 2", "x^2 - 1, x < ln(2); 2 - x, x >= ln(2)"),
        ("x ≠ 1", "x^2 - 1, x ≠ 1; 2 - x, x = 1"),
        ("x = 1", "x^2 - 1, x = 1; 2 - x, x ≠ 1"),
    ] {
        let pieces = format!("f(x) := {pieces}");
        for ask in ["Nullpunkt(f)", "Løs(f(x) = 0)", "Integral(f; -3, 4)", "f(1)", "f'(5)"] {
            let answer = |definition: &str| last(&mut ten_digits(), &[definition, ask]);
            let expected = answer(&pieces);
            assert!(!expected.starts_with("ERR"), "{pieces}: {ask}: {expected}");
            assert_eq!(answer(&with(condition)), expected, "{condition}: {ask}");
        }
    }
    check(
        ten_digits,
        &[
            // Vilkåret gjelder alltid, eller aldri.
            (&["f(x) := Hvis(x^2 >= 0, x - 1, 7)", "Nullpunkt(f)"], "A = (1, 0)"),
            (&["f(x) := Hvis(x^2 < -1, 7, x - 1)", "Nullpunkt(f)"], "A = (1, 0)"),
            (&["f(x) := Hvis(x < 1, x^2 - 1, 2 - x)", "Løs(f(x) > 0)"], "x < -1 ∨ 1 <= x < 2"),
            // Et vilkår med en ukjent, og ett uten eksakt løsning, sies fra om.
            (&["f(x) := Hvis(a*x < 3, x, 1)", "Nullpunkt(f)"], "ERR cas.ifUndecided"),
            (&["f(x) := Hvis(sin(x) > 0, x, 1)", "Nullpunkt(f)"], "ERR cas.ifUndecided"),
        ],
    );
}

/// Skjøtene avgjøres eksakt, uansett hvor små verdiene er og hvor tett endene ligger.
#[test]
fn seams_are_decided_in_every_scale() {
    for c in ["1", "10^(-8)", "10^(-14)", "10^(-30)", "10^14"] {
        let ask = |pieces: [&str; 2], command: &str| {
            let definition = format!("f(x) := {c}*{}, x < 0; {c}*{}, x >= 0", pieces[0], pieces[1]);
            last(&mut ten_digits(), &[&definition, command])
        };
        assert_eq!(ask(["x^3", "x^2"], "Vendepunkt(f)"), "A = (0, 0)", "{c}");
        assert_eq!(ask(["x^3", "x^2"], "Terrassepunkt(f)"), "A = (0, 0)", "{c}");
        assert_eq!(ask(["(-x)", "x^2"], "Bunnpunkt(f)"), "A = (0, 0)", "{c}");
        assert_eq!(ask(["x", "x^2"], "Bunnpunkt(f)"), "{}", "{c}");
    }
    check(
        ten_digits,
        &[
            // Punktet skrives ferdig regnet, også når grensen ikke er det.
            (&["f(x) := x, x < 6/2; 6 - x, x >= 6/2", "Toppunkt(f)"], "A = (3, 3)"),
            // En bit som er smalere enn 10⁻⁹.
            (
                &[
                    "f(x) := -x, x < 0; x, 0 <= x < 10^(-10); 10^(-10), x >= 10^(-10)",
                    "Bunnpunkt(f)",
                ],
                "A = (0, 0)",
            ),
        ],
    );
}

/// `f` kalt med et uttrykk er delt på samme måte: vilkårene løses for variabelen.
#[test]
fn a_piecewise_function_of_an_expression_is_piecewise() {
    let two = "f(x) := x^2, 0 <= x <= 2; 6 - x, 2 < x <= 5";
    check(
        ten_digits,
        &[
            (&[F, "f(x - 1)"], "x + 1, x < 2; (x - 1)^2, x >= 2"),
            (&[F, "g(x) := f(-x)"], "g(x) := x^2, x <= -1; 2 - x, x > -1"),
            (&[F, "Løs(f(x - 1) = 4)"], "x = 3"),
            (&[F, "g(x) := f(2x)", "g'(x)"], "g'(x) := 2, x < 1/2; 8*x, x > 1/2"),
            (
                &[F, "g(x) := f(1/x)"],
                "g(x) := (2*x + 1)/x, x < 0; 1/x^2, 0 < x <= 1; (2*x + 1)/x, x > 1",
            ),
            (
                &[two, "g(x) := f(x^2)"],
                "g(x) := 6 - x^2, -sqrt(5) <= x < -sqrt(2); x^4, -sqrt(2) <= x <= sqrt(2); \
                 6 - x^2, sqrt(2) < x <= sqrt(5)",
            ),
            (&[two, "Toppunkt(f(x - 1))"], "{(3, 4)}"),
            (&[F, "Bytt(f(x); x = 4)"], "16"),
            (&[F, "Bytt(f(x); x = t - 1)"], "t + 1, t < 2; (t - 1)^2, t >= 2"),
            (&[two, "Bytt(f(x); x = 7)"], "ERR cas.undefinedAt"),
            // Uttrykket treffer aldri mengden, eller vilkårene gir ikke et endelig antall stykker.
            (&[two, "f(x^2 + 100)"], "ERR fn.domainNotCarried"),
            (&[F, "f(sin(x))"], "ERR fn.piecewiseUnsupported"),
            (&[F, "f(x - a)"], "ERR fn.piecewiseUnsupported"),
        ],
    );
}

#[test]
fn a_piecewise_function_has_the_asymptotes_of_its_pieces() {
    check(
        ten_digits,
        &[
            (&["f(x) := 1/(x - 2), x ≠ 2", "Asymptote(f)"], "{x = 2, y = 0}"),
            (&["f(x) := 1/(x - 2), x < 1; x + 1/x, x >= 1", "Asymptote(f)"], "y = 0 ∨ y = x"),
            (&["f(x) := 1/(x - 2), x < 2; 3, x >= 2", "Asymptote(f)"], "{x = 2, y = 0, y = 3}"),
            (&["f(x) := x^2, x < 1; x^3, x >= 1", "Asymptote(f)"], "{}"),
            (&["f(x) := 1/(x - 2), x ≠ 2", "f'(x)"], "f'(x) = -1/(x - 2)^2, x != 2"),
        ],
    );
}

/// `Hvis` er en delt funksjon også uten navn, inne i et uttrykk og i en kommando.
#[test]
fn if_without_a_name_is_piecewise() {
    let h = "Hvis(x < 1, x^2 - 1, x - 3)";
    for command in [
        "Nullpunkt(@)",
        "Løs(@ = 0)",
        "Løs(@ > 0)",
        "Integral(@; x, 0, 4)",
        "Min(@)",
        "Asymptote(@)",
        "Tangent(2, @)",
        "Skjæring(@, 1)",
        "SkjæringYAkse(@)",
        "Bytt(@; x = 4)",
        "Faktoriser(@)",
    ] {
        let ask = |inside: &str| command.replace('@', inside);
        let named = if command == "Nullpunkt(@)" {
            "x = -1 ∨ x = 3".to_owned()
        } else {
            last(&mut ten_digits(), &[&format!("f(x) := {h}"), &ask("f(x)")])
        };
        assert!(!named.starts_with("ERR"), "{command}: {named}");
        assert_eq!(last(&mut ten_digits(), &[&ask(h)]), named, "{command}");
    }
    check(
        ten_digits,
        &[
            (&[h], "f(x) := x^2 - 1, x < 1; x - 3, x >= 1"),
            (&["g(x) := 2*Hvis(x < 0, x, x^2) + x", "Skjæring(g, 3)"], "A = (1, 3)"),
            (&["g(x) := abs(Hvis(x < 0, x, x^2))", "Løs(g(x) = 2)"], "x = -2 ∨ x = sqrt(2)"),
            (
                &["Hvis(x < 0, Hvis(x < -1, 1, 2), 3) + 1"],
                "f(x) := 2, x < -1; 3, -1 <= x < 0; 4, x >= 0",
            ),
            (
                &[F, "Hvis(x < 3, f(x), 3) + 1"],
                "g(x) := x + 3, x < 1; x^2 + 1, 1 <= x < 3; 4, x >= 3",
            ),
            (&["a := 2", "g(x) := Hvis(x < a, x, 3)"], "g(x) := x, x < 2; 3, x >= 2"),
            (
                &["g(x) := Hvis(x < 0 ∧ x > -2, x, 3)"],
                "g(x) := x, -2 < x < 0; 3, x <= -2; 3, x >= 0",
            ),
        ],
    );
}

/// Skjøten i en derivert hører til biten verdien kommer fra, også når indre skjøter faller bort:
/// `f(x²)` med skjøt i 0 er deriverbar overalt unntatt i 0.
#[test]
fn a_joint_that_disappears_keeps_the_values_beside_it() {
    let rows = ["f(x) := Hvis(x <= 0, 5, x)", "g(x) := f(x^2)", "h(x) := Derivert(g)"];
    let with = |more: &'static str| {
        let mut all = rows.to_vec();
        all.push(more);
        last(&mut ten_digits(), &all)
    };
    assert_eq!(with("h(2)"), "4");
    assert_eq!(with("g'(2)"), "4");
    assert_eq!(with("h(x)"), "h(x) = 2*x, x != 0");
}

/// Mengden til en funksjon i én gren av `Hvis` gjelder bare den grenen.
#[test]
fn a_domain_in_one_branch_does_not_restrict_the_others() {
    let f = "f(x) := x, x < 0";
    check(
        ten_digits,
        &[
            (&[f, "Løs(Hvis(x < 0, f(x), x) = 2)"], "x = 2"),
            (&[f, "g(x) := Hvis(x > -1, f(x), x)"], "g(x) := x, -1 < x < 0; x, x <= -1"),
            // En gren uten noe sted å gjelde faller bort, i raden og i en definisjon.
            (&[f, "Hvis(x > 1, f(x), x)"], "g(x) = x, x <= 1"),
            (&[f, "g(x) := Hvis(x > 1, f(x), x)"], "g(x) = x, x <= 1"),
            // Uten andre grener er det ingen funksjon igjen.
            (&[f, "g(x) := f(x), x > 1"], "ERR fn.domainNotCarried"),
        ],
    );
}

/// Der vilkåret eller argumentet ikke er definert, har funksjonen ingen verdi.
#[test]
fn an_undefined_condition_or_argument_gives_no_value() {
    let f = "f(x) := Hvis(1/x > 0, 1, 2)";
    let h = ["f(x) := Hvis(x < 0, 1, 2)", "g(x) := f((x^2 - 1)/(x - 1))"];
    check(
        ten_digits,
        &[
            (&[f, "f(0)"], "ERR cas.undefinedAt"),
            (&[f, "Løs(f = 2)"], "x < 0"),
            (&[h[0], h[1], "g(1)"], "ERR cas.undefinedAt"),
            (&[h[0], h[1], "Løs(g(x) = 2)"], "-1 <= x < 1 ∨ x > 1"),
        ],
    );
}

/// Et vilkår i `Filtrer` uten verdi i et element er en feil også når sidene er skrevet likt.
#[test]
fn an_element_where_the_condition_is_undefined_is_not_kept() {
    check(
        ten_digits,
        &[
            (&["Filtrer({0, 1}; 1/x = 1/x)"], "ERR cas.undefinedAt"),
            (&["Filtrer({-1, 1}; ln(x) = ln(x))"], "ERR cas.undefinedAt"),
            (&["Filtrer({1, 2}; 1/x = 1/x)"], "{1, 2}"),
        ],
    );
}

/// Grafer som faller sammen på en strekning, har flere felles punkter enn dem raden viser.
#[test]
fn a_crossing_says_when_the_graphs_also_coincide() {
    let note = |rows: &[&str]| {
        let mut s = ten_digits();
        let row = rows.iter().map(|text| put(&mut s, text)).last().expect("en rad");
        assert_eq!(code(&row), None, "{rows:?}");
        row.note.map(|n| n.code)
    };
    let f = "f(x) := Hvis(x < 0, x, 2x)";
    assert_eq!(note(&[f, "Skjæring(f, x)"]).as_deref(), Some("row.overlap"));
    assert_eq!(note(&[f, "g(x) := x", "Skjæring(f, g)"]).as_deref(), Some("row.overlap"));
    assert_eq!(note(&["Skjæring(x^2, x)"]), None);
    assert_eq!(note(&[f, "Skjæring(f, x + 1)"]), None);
}

/// `g = Hvis(…)` uten `(x)` er en funksjon av variabelen i forskriften, med alle bitene.
#[test]
fn a_name_for_a_split_expression_is_a_function() {
    let g = "g = Hvis(x < 1, x^2, 2x)";
    let shifted = "g := f(x) + 1";
    let half = "g = Hvis(x < 1, x^2)";
    check(
        ten_digits,
        &[
            (&[g], "g(x) := x^2, x < 1; 2*x, x >= 1"),
            (&[g, "g(2)"], "4"),
            (&[g, "Integral(g; 0, 2)"], "10/3"),
            (&[g, "2*g"], "2*x^2, x < 1; 4*x, x >= 1"),
            (&[g, "Løs(g = 4)"], "x = -2 ∨ x = 2"),
            (&["g = 2*Hvis(t < 1, t^2, 2t)", "g(5)"], "20"),
            (&["g: y = Hvis(x < 1, x^2, 2x)", "Integral(g; 0, 2)"], "10/3"),
            (&["g := Deriver(Hvis(x < 1, x^2, 2x))", "g(5)"], "2"),
            (&[F, shifted, "g(3)"], "10"),
            (&[F, shifted, "Integral(g; 0, 2)"], "41/6"),
            (&[half, "g(5)"], "ERR cas.undefinedAt"),
            (&[half, "Integral(g; 0, 2)"], "ERR cas.integralOutsideDomain"),
        ],
    );
}
