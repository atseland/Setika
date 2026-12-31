//! Linjer, plan og kuler i rommet i CAS-radene (N6, U12): avstand, vinkel, skjæring, sentrum og
//! radius gir eksakte svar, også med navn på objektene, og en linje på parameterform er et
//! objekt. Tallene er laget til testen.

use setika_api::{CasMode, CasResult, RowOfferDto, Session, SurfaceKind};
use setika_doc::AngleUnit;
use setika_geo::ObjectKind as K;

use crate::common::{answer as text_of, code, put, put_at};

/// Radene skrevet i rommet, med svarene i teksten.
fn answers(rows: &[&str]) -> Vec<String> {
    let mut s = crate::common::ten_digits_on(SurfaceKind::Space);
    rows.iter().map(|text| run(&mut s, text)).collect()
}

fn run(s: &mut Session, text: &str) -> String {
    let row = put(s, text);
    code(&row).map_or_else(|| text_of(&row), |c| format!("ERR {c}"))
}

fn last(rows: &[&str]) -> String {
    answers(rows).pop().unwrap()
}

fn kinds(s: &Session) -> Vec<K> {
    s.construction().objects().map(|o| o.kind).collect()
}

#[test]
fn distances_written_out_are_exact() {
    let cases = [
        ("Avstand((2, 1, 3), Plan(x + 2y + 2z = 3))", "7/3"),
        ("Avstand((1, 2, 2), Linje((0, 0, 0), (0, 0, 1)))", "sqrt(5)"),
        ("Avstand(Linje((0, 0, 0), (1, 1, 0)), Linje((0, 0, 3), (1, 0, 3)))", "3"),
        // Parallelle linjer og et parallelt plan.
        ("Avstand(Linje((0, 0, 0), (0, 0, 1)), Linje((3, 4, 0), (3, 4, 1)))", "5"),
        ("Avstand(Linje((0, 0, 1), (1, 0, 1)), Plan(z = 4))", "3"),
        ("Avstand(Plan(z = 1), Plan(z = 5))", "4"),
        ("Avstand((0, 0, 0), Kule((0, 0, 5), 2))", "3"),
    ];
    for (text, expected) in cases {
        assert_eq!(last(&[text]), expected, "{text}");
    }
}

#[test]
fn an_unknown_in_a_distance_is_solved() {
    assert_eq!(
        last(&["Løs(Avstand((0, 0, 0), Linje((1, s, 0), (1, s, 1))) = 5; s)"]),
        "s = -2*sqrt(6) ∨ s = 2*sqrt(6)"
    );
}

#[test]
fn angles_between_lines_and_planes_are_exact() {
    let cases = [
        ("Vinkel(Linje((0, 0, 0), (1, 0, 0)), Linje((0, 0, 0), (1, 1, 0)))", "π/4"),
        ("Vinkel(Plan(z = 0), Plan(x = 0))", "π/2"),
        ("Vinkel(Linje((0, 0, 0), (1, 0, 1)), Plan(z = 0))", "π/4"),
        ("Vinkel(Plan(x + y + z = 1), Plan(z = 0))", "acos(sqrt(3)/3)"),
    ];
    for (text, expected) in cases {
        assert_eq!(last(&[text]), expected, "{text}");
    }
}

#[test]
fn angles_of_lines_are_read_in_degrees() {
    let mut s = crate::common::ten_digits_on(SurfaceKind::Space);
    let mut settings = s.settings();
    settings.angle_unit = AngleUnit::Degrees;
    s.set_settings(settings);
    assert_eq!(
        run(&mut s, "Vinkel(Linje((0, 0, 0), (1, 0, 0)), Linje((0, 0, 0), (1, 1, 0)))"),
        "45°"
    );
    assert_eq!(run(&mut s, "Vinkel(Plan(z = 0), Plan(x = 0))"), "90°");
}

#[test]
fn the_centre_and_radius_of_a_sphere_come_from_its_equation() {
    let cases = [
        ("Sentrum(x^2 + y^2 + z^2 - 2x + 4y = 4)", "A = (1, -2, 0)"),
        ("Radius(x^2 + y^2 + z^2 - 2x + 4y = 4)", "3"),
        ("Sentrum((x - 1)^2 + (y + 2)^2 + (z - 3)^2 = 7)", "A = (1, -2, 3)"),
        ("Radius((x - 1)^2 + (y + 2)^2 + (z - 3)^2 = 7)", "sqrt(7)"),
        ("Sentrum(x^2 + y^2 + z^2 - 6z = 7)", "A = (0, 0, 3)"),
        // Sentrum av en kule gir et nytt punkt (E61 (4)).
        ("Sentrum(Kule((1, -2, 3), 4))", "A = (1, -2, 3)"),
        ("Radius(Kule((1, -2, 3), (1, -2, 6)))", "3"),
        // Faktor foran kvadratene.
        ("Radius(2x^2 + 2y^2 + 2z^2 = 18)", "3"),
    ];
    for (text, expected) in cases {
        assert_eq!(last(&[text]), expected, "{text}");
    }
    assert_eq!(
        answers(&["k := (x - 2)^2 + (y + 1)^2 + (z - 5)^2 = 16", "Sentrum(k)", "Radius(k)"])[1..],
        ["A = (2, -1, 5)", "4"]
    );
}

#[test]
fn named_objects_give_the_same_exact_answers() {
    let rows = [
        "l := Linje((0, 0, 0), (1, 2, 2))",
        "m := Linje((0, 0, 3), (2, 1, 3))",
        "A := (1, 0, 0)",
        "p := Plan(z = 1)",
        "Avstand(l, m)",
        "Avstand(A, l)",
        "Avstand(A, p)",
        "Vinkel(l, m)",
        "Vinkel(l, p)",
    ];
    let out = answers(&rows);
    assert_eq!(out[4], "9*sqrt(29)/29");
    assert_eq!(out[5], "2*sqrt(2)/3");
    assert_eq!(out[6], "1");
    // Standard viser målte vinkler i grader (E138 (e)); eksakt bare når de er en brøkdel av π.
    assert_eq!(out[7], "α ≈ 53.39572356°");
    assert_eq!(out[8], "β ≈ 41.8103149°");
}

#[test]
fn a_plane_can_be_written_as_a_command_of_its_equation() {
    let mut s = crate::common::ten_digits_on(SurfaceKind::Space);
    let row = put(&mut s, "p := Plan(3x - 2y + 6z = 5)");
    assert_eq!(code(&row), None);
    assert_eq!(kinds(&s), [K::Plane]);
    assert_eq!(run(&mut s, "Avstand((1, 2, 3), p)"), "12/7");
    // Slettes raden, er planet borte, og navnet kan brukes på nytt.
    assert!(s.cas_delete(1));
    assert!(kinds(&s).is_empty());
}

#[test]
fn a_line_meets_a_plane_written_in_the_row() {
    let mut s = crate::common::ten_digits_on(SurfaceKind::Space);
    put(&mut s, "l := Linje((1, 1, 2), (3, 2, 1))");
    let row = put(&mut s, "Skjæring(l, Plan(z = 0))");
    assert_eq!(code(&row), None);
    assert_eq!(text_of(&row), "A = (5, 3, 0)");
    assert_eq!(kinds(&s), [K::Line3, K::Point3]);
}

// U12: linjen på parameterform.

#[test]
fn a_line_on_parameter_form_is_an_object_that_measures_like_any_line() {
    let mut s = crate::common::ten_digits_on(SurfaceKind::Space);
    let row = put(&mut s, "l: (1, -2, 3) + t*[2, 0, 1]");
    assert_eq!(code(&row), None);
    assert!(row.shown, "tegnes");
    assert_eq!(kinds(&s), [K::Line3]);
    assert_eq!(run(&mut s, "Avstand((0, 0, 0), l)"), "3");
    // E61 (7): navngitt vises linjen som den automatisk navngitte, ikke som kallet, med
    // parameteren eleven skrev.
    assert_eq!(run(&mut s, "m := (0, 0, 0) + s*[0, 0, 1]"), "m = (0, 0, 0) + s·[0, 0, 1]");
    assert_eq!(run(&mut s, "Skjæring(l, Plan(x + y + z = 5))"), "A = (3, -2, 4)");
    assert_eq!(run(&mut s, "Vinkel(l, m)"), "α ≈ 63.43494882°");
}

/// E98: med en ukjent i punktet eller retningen blir det ingen figur, men raden står i formen
/// eleven skrev, både inndata og svar, ikke som `Linje(…)`.
#[test]
fn a_line_on_parameter_form_with_an_unknown_is_shown_as_written() {
    let mut s = crate::common::ten_digits_on(SurfaceKind::Space);
    for (text, view, answer) in [
        (
            "l: (1, 0, 0) + t*[1, a, 0]",
            "l = (1, 0, 0) + t [1, a, 0]",
            "l = (1, 0, 0) + t·[1, a, 0]",
        ),
        ("(1, b, 0) + s*[1, 2, 0]", "(1, b, 0) + s [1, 2, 0]", "(1, b, 0) + s·[1, 2, 0]"),
    ] {
        let row = put(&mut s, text);
        assert_eq!(code(&row), None, "{text}");
        assert_eq!(text_of(&row), answer, "{text}");
        assert_eq!(row.input_view_latex, view, "{text}");
    }
}

#[test]
fn a_line_on_parameter_form_follows_its_row() {
    let mut s = crate::common::ten_digits_on(SurfaceKind::Space);
    put(&mut s, "l: (1, 0, 0) + t*[0, 1, 0]");
    put(&mut s, "Avstand((0, 0, 0), l)");
    assert_eq!(run(&mut s, "Avstand((0, 0, 3), l)"), "sqrt(10)");
    // Raden skrives på nytt: linjen er en annen.
    match s.cas_eval(1, "l: (5, 0, 0) + t*[0, 1, 0]", CasMode::Exact) {
        CasResult::Ok { .. } => {}
        CasResult::Error { error, .. } => panic!("{error:?}"),
    }
    assert_eq!(kinds(&s)[0], K::Line3);
    let rows = s.cas_rows();
    assert_eq!(rows[1].output.as_ref().unwrap().text, "5");
    // Slettes raden, er linjen borte.
    assert!(s.cas_delete(1));
    assert!(!kinds(&s).contains(&K::Line3));
}

#[test]
fn a_point_times_a_number_is_an_error_with_the_vector_as_the_fix() {
    let mut s = crate::common::ten_digits_on(SurfaceKind::Space);
    let row = put(&mut s, "l: (1, -2, 3) + t*(2, 0, 1)");
    assert_eq!(code(&row), Some("space.pointTimesNumber"));
    assert_eq!(
        row.offer,
        Some(RowOfferDto::Rewrite { text: "l := (1, -2, 3) + t*[2, 0, 1]".into() })
    );
    assert!(kinds(&s).is_empty());
    let row = put(&mut s, "Plan((1, 2, 3), (2, 0, 1))");
    assert_eq!(code(&row), Some("space.pointAsNormal"));
    assert_eq!(row.offer, Some(RowOfferDto::Rewrite { text: "Plan((1, 2, 3), [2, 0, 1])".into() }));
    // Vektoren og tallet virker, og gir objekter som i planet (E88).
    assert_eq!(run(&mut s, "2*[1, 2, 3]"), "u = [2, 4, 6]");
    assert_eq!(run(&mut s, "(1, 2, 3) + [1, 1, 1]"), "A = (2, 3, 4)");
}

#[test]
fn the_slope_of_a_line_in_the_plane_written_out() {
    let mut s = crate::common::ten_digits_on(SurfaceKind::Plane);
    let cases = [
        ("Stigning(Linje((1, 2), (3, 8)))", "3"),
        ("Stigning(y = 3x - 1)", "3"),
        ("Stigning(2x + 4y = 8)", "-1/2"),
        ("Stigning(Linje((1, 2), [2, 6]))", "3"),
    ];
    for (text, expected) in cases {
        assert_eq!(run(&mut s, text), expected, "{text}");
    }
    put_at(&mut s, 1, "Stigning(y = 5x)");
    assert_eq!(text_of(&s.cas_rows()[0]), "5");
}

/// E61 (3): en loddrett linje og en linje i rommet har ingen stigning, og det sies med en kode i
/// stedet for at kallet blir stående uregnet.
#[test]
fn vertical_and_space_lines_have_no_slope() {
    let mut plane = crate::common::ten_digits_on(SurfaceKind::Plane);
    for text in ["Stigning(x = 3)", "Stigning(Linje((1, 1), (1, 4)))"] {
        assert_eq!(run(&mut plane, text), "ERR cas.slopeVertical", "{text}");
    }
    assert_eq!(run(&mut plane, "Stigning(2x - 3y = 1)"), "2/3");
    let rows = ["A := (1, 1)", "B := (1, 4)", "l := Linje(A, B)", "Stigning(l)"];
    let mut s = crate::common::ten_digits_on(SurfaceKind::Plane);
    let got: Vec<String> = rows.iter().map(|r| run(&mut s, r)).collect();
    assert_eq!(got[3], "ERR cas.slopeVertical");
    assert_eq!(last(&["m := Linje((0, 0, 0), (1, 2, 3))", "Stigning(m)"]), "ERR cas.slopeSpace");
}

/// E61 (8): en parameterlinje i planet er en linje, med stigning og skjæring.
#[test]
fn a_parameter_line_in_the_plane_is_a_line() {
    let mut s = crate::common::ten_digits_on(SurfaceKind::Plane);
    // E61 (8): navnet står foran likningen, som for den automatisk navngitte.
    assert_eq!(run(&mut s, "l := (1, 2) + t*[1, 1]"), "l: y = x + 1");
    assert_eq!(run(&mut s, "Stigning(l)"), "1");
    assert_eq!(run(&mut s, "Skjæring(l, y = 0)"), "A = (-1, 0)");
    assert_eq!(run(&mut s, "(1/2, 2) + t*[1/3, 1]"), "m: y = 3*x + 1/2");
    assert_eq!(run(&mut s, "(1, 2) + t*[0, 1]"), "n: x = 1");
    put(&mut s, "B := (1, 2)");
    put(&mut s, "u := [1, 1]");
    assert_eq!(run(&mut s, "k := B + r*u"), "k: y = x + 1");
    // `Linje(B, …)` skrevet av eleven går veien den gikk før.
    assert_eq!(run(&mut s, "h := Linje(B, (2, 4))"), "y = 2*x");
}

/// E61 (7): i rommet vises en navngitt parameterlinje med punkt og retning, som den uten navn,
/// også når punktet og retningen har navn.
#[test]
fn a_named_parameter_line_in_space_shows_as_written() {
    let mut s = crate::common::ten_digits_on(SurfaceKind::Space);
    put(&mut s, "P := (1, 2, 3)");
    put(&mut s, "v := [1, 1, 1]");
    assert_eq!(run(&mut s, "l := P + t*v"), "l = (1, 2, 3) + t·[1, 1, 1]");
    assert_eq!(run(&mut s, "k: (1, 2, 3) + t*[1, 0, 0]"), "k = (1, 2, 3) + t·[1, 0, 0]");
}

/// N3: en vektor fra en funksjon eller et navn gir vinkelen i grader (24,1°), ikke i radianer.
#[test]
fn an_angle_of_vectors_from_names_and_functions_is_in_degrees() {
    let mut s = crate::common::ten_digits_on(SurfaceKind::Space);
    let mut settings = s.settings();
    settings.angle_unit = AngleUnit::Degrees;
    s.set_settings(settings);
    for text in ["r(t) := (t, 2t, 5t)", "w := [3, 6, 15]"] {
        put(&mut s, text);
    }
    for text in ["Vinkel(r(3), (0, 0, 1))", "Vinkel([3, 6, 15], (0, 0, 1))", "Vinkel(w, [0, 0, 1])"]
    {
        let shown = run(&mut s, text);
        assert!(shown.ends_with("acos(sqrt(30)/6)"), "{text}: {shown}");
    }
    assert_eq!(run(&mut s, "Numerisk(Vinkel(w, [0, 0, 1]))"), "24.09484255°");
    // Og i planet, med vektorer skrevet med klammer.
    let mut plane = crate::common::ten_digits_on(SurfaceKind::Plane);
    let mut settings = plane.settings();
    settings.angle_unit = AngleUnit::Degrees;
    plane.set_settings(settings);
    assert_eq!(run(&mut plane, "Vinkel([1, 0], [1, 1])"), "45°");
}

#[test]
fn degenerate_distances_are_zero_never_negative() {
    let cases = [
        ("Avstand(Linje((0, 0, 0), (1, 0, 1)), Plan(z = 3))", "0"),
        ("Avstand(Plan(z = 3), Linje((0, 0, 0), (1, 0, 1)))", "0"),
        ("Avstand(Plan(z = 3), Plan(x = 1))", "0"),
        ("Avstand(Linje((0, 0, 0), (1, 0, 0)), Linje((0, 0, 0), (1, 1, 1)))", "0"),
        ("Avstand((1, 0, 0), Kule((0, 0, 0), 3))", "2"),
        ("Avstand(Kule((0, 0, 0), 3), (1, 0, 0))", "2"),
    ];
    for (text, expected) in cases {
        assert_eq!(last(&[text]), expected, "{text}");
    }
}

#[test]
fn degrees_apply_to_named_objects_and_mixed_arguments() {
    let mut s = crate::common::ten_digits_on(SurfaceKind::Space);
    let mut settings = s.settings();
    settings.angle_unit = AngleUnit::Degrees;
    s.set_settings(settings);
    for text in [
        "l := Linje((0, 0, 0), (1, 0, 0))",
        "m := Linje((0, 0, 0), (1, 1, 0))",
        "p := Plan(z = 1)",
        "r(t) := (t, 2t, 5t)",
        "w := [0, 0, 1]",
    ] {
        put(&mut s, text);
    }
    assert_eq!(run(&mut s, "Vinkel(l, m)"), "α = 45°");
    assert_eq!(run(&mut s, "2*Vinkel(l, m)"), "90°");
    assert_eq!(run(&mut s, "Vinkel(r(3), w)"), "acos(sqrt(30)/6)");
}

#[test]
fn only_a_row_without_a_parameter_list_becomes_a_line() {
    let mut s = crate::common::ten_digits_on(SurfaceKind::Space);
    // En funksjon av parameteren er en funksjon, ikke en linje: den tegnes som andre
    // kurvefunksjoner (B27), og `r(2)` er punktet på den.
    put(&mut s, "r(t) := (1, 2, 3) + t*[2, 0, 1]");
    assert_eq!(kinds(&s), [K::Curve3]);
    assert_eq!(run(&mut s, "r(2)"), "A = (5, 2, 5)");
    // Et navn som er definert fra før, er ikke parameteren.
    put(&mut s, "t := 2");
    assert_eq!(run(&mut s, "n: (1, 2, 3) + t*[2, 0, 1]"), "n = (5, 2, 5)");
    // Punkt og vektor kan være navn.
    put(&mut s, "P := (1, 2, 3)");
    put(&mut s, "v := [1, 0, 0]");
    // E61 (7): som skrevet, med `k` og ikke `t`, som er et tall her.
    assert_eq!(run(&mut s, "q: P + k*v"), "q = (1, 2, 3) + k·[1, 0, 0]");
    // `n` er et punkt, som i planet (E88).
    assert_eq!(kinds(&s), [K::Curve3, K::Point3, K::Point3, K::Point3, K::Vector3, K::Line3]);
}

#[test]
fn a_one_argument_centre_is_an_error_for_lines_and_circles_in_space() {
    let mut s = crate::common::ten_digits_on(SurfaceKind::Space);
    put(&mut s, "l := Linje((0, 0, 0), (1, 1, 1))");
    assert_eq!(run(&mut s, "Sentrum(l)"), "ERR geo.arguments");
    assert_eq!(run(&mut s, "Sentrum(Sirkel((0, 0, 0), 2))"), "ERR space.planeOnly");
}

#[test]
fn angles_of_lines_in_the_plane_are_left_alone_in_degrees() {
    let mut s = crate::common::ten_digits_on(SurfaceKind::Plane);
    let mut settings = s.settings();
    settings.angle_unit = AngleUnit::Degrees;
    s.set_settings(settings);
    let shown = run(&mut s, "Vinkel(Linje((0, 0), (1, 0)), Linje((0, 0), (1, 1)))");
    assert!(!shown.starts_with("ERR"), "{shown}");
}

#[test]
fn the_offered_rewrite_of_a_book_line_becomes_a_drawn_line() {
    let mut s = crate::common::ten_digits_on(SurfaceKind::Space);
    let inputs =
        ["l: (1, -2, 3) + t*(2, 0, 1)", "(1, -2, 3) + t*(2, 0, 1)", "k := (0, 0, 1) + t*(1, 1, 0)"];
    for (i, text) in inputs.into_iter().enumerate() {
        let row = put(&mut s, text);
        assert_eq!(code(&row), Some("space.pointTimesNumber"), "{text}");
        let Some(RowOfferDto::Rewrite { text: fixed }) = row.offer else {
            panic!("ingen forslag for {text}");
        };
        // Forslaget bytter ut den feilede raden, slik knappen i raden gjør.
        let accepted = put_at(&mut s, i + 1, &fixed);
        assert_eq!(code(&accepted), None, "{fixed}");
    }
    // Alle tre er tegnede linjer, også den uten navn (rad 1).
    assert_eq!(kinds(&s), [K::Line3, K::Line3, K::Line3]);
}

#[test]
fn parallelism_that_cannot_be_decided_is_an_error_not_a_number() {
    // F1: med en ukjent i retningen kan linjen være parallell med planet (s = 0), så svaret
    // 0 ville vært galt for den verdien.
    let cases = [
        "Avstand(Linje((0, 0, 1), [1, 0, s]), Plan(z = 0))",
        "Avstand(Plan(z = 0), Plan(s*z = 1))",
        "Avstand(Linje((0, 0, 0), (1, 0, 0)), Linje((0, 1, 0), [s, 0, 0]))",
    ];
    // Planene har ukjent normal bare i det andre tilfellet. I det tredje er linjene parallelle
    // for alle s, men med s = 0 er den andre ingen linje (R3).
    assert_eq!(last(&[cases[0]]), "ERR cas.parallelUndecided");
    assert_eq!(last(&[cases[1]]), "1/abs(s)");
    assert_eq!(last(&[cases[2]]), "1 når s ≠ 0");
    assert_eq!(last(&["Avstand(Linje((0, 0, 1), [1, 0, 0]), Plan(z = 0))"]), "1");
}

#[test]
fn a_line_without_direction_or_a_plane_without_normal_is_an_error() {
    // F2
    for text in [
        "Avstand(Linje((0, 0, 3), (0, 0, 3)), Plan(z = 0))",
        "Avstand((1, 2, 3), Plan((0, 0, 0), (1, 1, 1), (2, 2, 2)))",
        "Vinkel(Linje((0, 0, 3), [0, 0, 0]), Plan(z = 0))",
    ] {
        assert_eq!(last(&[text]), "ERR cas.degenerateShape", "{text}");
    }
    let mut s = crate::common::ten_digits_on(SurfaceKind::Space);
    put(&mut s, "l := Linje((0, 0, 3), (0, 0, 3))");
    let shown = run(&mut s, "Avstand(l, Plan(z = 0))");
    assert!(shown.starts_with("ERR"), "{shown}");
}

#[test]
fn a_sphere_needs_a_positive_radius() {
    // F3
    for text in [
        "Radius(Kule((0, 0, 0), -3))",
        "Sentrum(Kule((0, 0, 0), 0))",
        "Radius(Kule((1, 2, 3), (1, 2, 3)))",
    ] {
        assert_eq!(last(&[text]), "ERR cas.sphereRadius", "{text}");
    }
    assert_eq!(last(&["Radius(Kule((0, 0, 0), 3))"]), "3");
}

#[test]
fn a_named_point_as_the_first_plane_argument_gets_the_vector_offer() {
    // F5
    let mut s = crate::common::ten_digits_on(SurfaceKind::Space);
    put(&mut s, "P := (1, 2, 3)");
    let row = put(&mut s, "Plan(P, (2, 0, 1))");
    assert_eq!(code(&row), Some("space.pointAsNormal"));
    assert_eq!(row.offer, Some(RowOfferDto::Rewrite { text: "Plan(P, [2, 0, 1])".into() }));
}

#[test]
fn a_parameter_line_without_a_name_gets_an_automatic_name() {
    // Brukerens valg 2026-12-15: samme regel som for andre rader uten navn som viser noe.
    let mut s = crate::common::ten_digits_on(SurfaceKind::Space);
    let row = put(&mut s, "(1, -2, 3) + t*[2, 0, 1]");
    assert_eq!(code(&row), None);
    assert_eq!(kinds(&s), [K::Line3]);
    assert_eq!(text_of(&row), "l = (1, -2, 3) + t·[2, 0, 1]");
    // Linjen kan brukes med navnet, også sammen med et punkt skrevet som tall.
    assert_eq!(run(&mut s, "Avstand((0, 0, 0), l)"), "3");
    assert_eq!(run(&mut s, "Skjæring(l, Plan(z = 0))"), "A = (-5, -2, 0)");
    // Redigert til noe annet er linjen borte, og slettet også (uten rader som bruker navnet).
    let mut s = crate::common::ten_digits_on(SurfaceKind::Space);
    put(&mut s, "(1, -2, 3) + t*[2, 0, 1]");
    assert_eq!(kinds(&s), [K::Line3]);
    let first = put_at(&mut s, 1, "1 + 1");
    assert_eq!(code(&first), None);
    assert!(!kinds(&s).contains(&K::Line3), "{:?}", kinds(&s));
    put_at(&mut s, 1, "[1, 1, 1]*s + (0, 0, 0)");
    assert_eq!(kinds(&s), [K::Line3]);
    assert!(s.cas_delete(1));
    assert!(!kinds(&s).contains(&K::Line3));
    // Parameteren er definert fra før: da er det et punkt, ikke en linje.
    put(&mut s, "t := 2");
    assert_eq!(run(&mut s, "(1, -2, 3) + t*[2, 0, 1]"), "A = (5, -2, 5)");
}

#[test]
fn a_matrix_times_a_point_is_not_a_number_times_a_point() {
    // F7: bare et tall (eller en skalar) ganger et punkt er feil; en matrise ganger et punkt er
    // regning, med matrisen gitt ved navn eller skrevet rett inn.
    let mut s = crate::common::ten_digits_on(SurfaceKind::Space);
    put(&mut s, "A := [[0, -1, 0], [1, 0, 0], [0, 0, 1]]");
    assert_eq!(run(&mut s, "Q := A*(2, 3, 4)"), "Q = (-3, 2, 4)");
    // Uten navn får punktet et automatisk navn.
    assert!(run(&mut s, "A*(2, 3, 4)").ends_with(" = (-3, 2, 4)"));
    assert!(run(&mut s, "[[0, -1, 0], [1, 0, 0], [0, 0, 1]]*(2, 3, 4)").ends_with(" = (-3, 2, 4)"));
    // Tall ganger punkt er fortsatt en feil med forslaget.
    assert_eq!(run(&mut s, "2*(1, 2, 3)"), "ERR space.pointTimesNumber");
    assert_eq!(run(&mut s, "t*(1, 2, 3)"), "ERR space.pointTimesNumber");
}

/// «Vis alt» i 3D (E47 U6): terningen rommer punktene, linja og kulen, uten linjer og plan som
/// ikke har noen ende, og uten noe i rommet gis ingen ramme.
#[test]
fn space_fit_frames_the_objects() {
    let mut s = crate::common::ten_digits_on(SurfaceKind::Space);
    assert_eq!(s.space_fit(), None);
    for text in ["A = (30, 40, 50)", "B = (34, 44, 54)", "l = Linje(A, B)", "p = Plan(z = 900)"] {
        run(&mut s, text);
    }
    let fit = s.space_fit().expect("en ramme");
    for (got, want) in fit.center.iter().zip([32.0, 42.0, 52.0]) {
        assert!((got - want).abs() < 1e-9, "{:?}", fit.center);
    }
    // Utstrekningen er 4 på hver akse, med luft rundt, men aldri under minstemålet.
    assert!((fit.half - 2.6).abs() < 1e-9, "{}", fit.half);
    run(&mut s, "k = Kule((0, 0, 0), 3)");
    let wide = s.space_fit().expect("en ramme");
    assert!(wide.half > 20.0 && wide.center[2] > 20.0, "{wide:?}");
}

/// En ramme som ikke kan lagres i kameraet (for stor, eller ikke endelig) gis ikke: kameraet som
/// er, beholdes, og `null` havner aldri i en fil.
#[test]
fn space_fit_refuses_frames_the_camera_cannot_hold() {
    let mut s = crate::common::ten_digits_on(SurfaceKind::Space);
    for text in ["A = (-2000000, 0, 0)", "B = (2000000, 0, 0)"] {
        run(&mut s, text);
    }
    assert_eq!(s.space_fit(), None, "{:?}", s.space_fit());
    let mut s = crate::common::ten_digits_on(SurfaceKind::Space);
    for text in ["A = (-1e308, 0, 0)", "B = (1e308, 0, 0)"] {
        run(&mut s, text);
    }
    assert_eq!(s.space_fit(), None);
    // Et punkt så langt ute at boksen rundt det blir tom i flyttall (kontroll W29).
    let mut s = crate::common::ten_digits_on(SurfaceKind::Space);
    run(&mut s, "A = (1e20, 0, 0)");
    assert_eq!(s.space_fit(), None, "{:?}", s.space_fit());
}

/// E61 (9b): en likning som ikke er av første grad, gir ikke et plan, verken som objekt eller i
/// en måling.
#[test]
fn a_plane_needs_a_first_degree_equation() {
    for text in ["p := Plan(x^2 + y^2 + z^2 = 4)", "Plan(x^2 + y^2 = 1)", "Plan(x*y + z = 4)"] {
        let mut s = crate::common::ten_digits_on(SurfaceKind::Space);
        assert_eq!(run(&mut s, text), "ERR space.planeEquation", "{text}");
        assert!(kinds(&s).is_empty(), "{text}");
    }
    let mut s = crate::common::ten_digits_on(SurfaceKind::Space);
    put(&mut s, "p := Plan(x^2 + y^2 + z^2 = 4)");
    assert!(run(&mut s, "Avstand((0, 0, 5), p)").starts_with("ERR"));
}

/// E61 (9b): også skrevet rett inn i en måling.
#[test]
fn a_sphere_equation_is_not_a_plane_in_a_measure() {
    let mut s = crate::common::ten_digits_on(SurfaceKind::Space);
    let inline = run(&mut s, "Avstand((0, 0, 5), Plan(x^2 + y^2 + z^2 = 4))");
    assert!(inline.starts_with("ERR"), "{inline}");
}

/// E22, L3-C-7: definisjoner i rommet vises med de norske kommandonavnene, ikke `Sphere`/`Plane`.
#[test]
fn space_definitions_keep_the_written_command_names() {
    let mut s = crate::common::ten_digits_on(SurfaceKind::Space);
    for t in [
        "k := Kule((0, 0, 0), 2)",
        "p := Plan((0, 0, 0), (1, 0, 0), (0, 1, 0))",
        "q := Plan(z = 2)",
    ] {
        put(&mut s, t);
    }
    let texts: Vec<String> = s.objects().iter().map(|o| o.text.clone()).collect();
    assert_eq!(
        texts,
        ["k = Kule((0, 0, 0), 2)", "p = Plan((0, 0, 0), (1, 0, 0), (0, 1, 0))", "q = Plan(z = 2)"]
    );
}

/// E38 (18): to linjestykker i rommet uten en hel linje gir ikke den spisse vinkelen, som i
/// planet; vinkelen i hjørnet er `Vinkel(B, A, C)`.
#[test]
fn segments_in_space_alone_do_not_give_the_smaller_angle() {
    let mut s = crate::common::ten_digits_on(SurfaceKind::Space);
    for t in ["A := (0, 0, 0)", "B := (1, 0, 0)", "C := (-1, 1, 0)"] {
        put(&mut s, t);
    }
    put(&mut s, "s := Linjestykke(A, B)");
    put(&mut s, "t := Linjestykke(A, C)");
    let r = put(&mut s, "Vinkel(s, t)");
    assert_eq!(r.error.map(|e| e.code), Some("geo.angleOfPieces".to_owned()));
    assert_eq!(run(&mut s, "Vinkel(B, A, C)"), "α = 135°");
    // Med en hel linje er vinkelen den minste mellom retningene.
    put(&mut s, "l := Linje(A, C)");
    assert_eq!(run(&mut s, "Vinkel(s, l)"), "β = 45°");
    // Vinkelen er målt i figuren som et flyttall: radene under regner aldri med den som eksakt.
    let below = put(&mut s, "4*β - pi");
    assert_eq!(below.result[0].sign, setika_api::ResultSign::Approx, "{below:?}");
}

/// E61 (1): avstanden fra en kuleflate til et plan eller en annen kuleflate, eksakt, og 0 når de
/// møtes. Den ene kulen kan ligge inni den andre.
#[test]
fn distances_to_spheres() {
    let cases = [
        ("Avstand(Plan(z = 5), Kule((0, 0, 0), 2))", "3"),
        ("Avstand(Kule((1, 1, 1), sqrt(2)), Plan(x + y + z = 6))", "sqrt(3) - sqrt(2)"),
        ("Avstand(Kule((0, 0, 0), 1), Kule((5, 0, 0), 2))", "2"),
        ("Avstand(Kule((0, 0, 0), 5), Kule((1, 0, 0), 1))", "3"),
        ("Avstand(Kule((0, 0, 0), 2), Kule((1, 0, 0), 2))", "0"),
        ("Avstand(Plan(z = 1), Kule((0, 0, 0), 2))", "0"),
        ("Avstand(Plan(z = 0), Kule((0, 0, 5), 2))", "3"),
        ("Avstand(Linje((0, 0, 0), (1, 0, 0)), Kule((0, 0, 5), 2))", "3"),
        ("Avstand(Linje((0, 0, 0), (1, 1, 0)), Kule((0, 0, 3), sqrt(2)))", "3 - sqrt(2)"),
        ("Avstand(Linje((0, 0, 0), (1, 0, 0)), Kule((0, 0, 0), 2))", "0"),
        // G3: en avstand under flyttallsstøyen er ikke kontakt.
        ("Avstand(Plan(z = 1 + 1/10^13), Kule((0, 0, 0), 1))", "1/10000000000000"),
        ("Avstand(Kule((0, 0, 0), 1), Kule((2 + 1/10^13, 0, 0), 1))", "1/10000000000000"),
        ("Avstand(Plan(z = 1), Kule((0, 0, 0), 1))", "0"),
        ("Avstand(Plan(z = 1 - 1/10^13), Kule((0, 0, 0), 1))", "0"),
    ];
    for (text, expected) in cases {
        assert_eq!(last(&[text]), expected, "{text}");
    }
    assert_eq!(last(&["k := Kule((0, 0, 0), 2)", "p := Plan(z = 5)", "Avstand(p, k)"]), "3");
    assert_eq!(last(&["k := Kule((0, 0, 0), 2)", "Avstand(k, Kule((0, 0, 9), 1))"]), "6");
    // Et linjestykke inni kulen når ikke flaten.
    let inside = ["A := (0, 0, 0)", "B := (1, 0, 0)", "s := Linjestykke(A, B)", "k := Kule(A, 3)"];
    assert_eq!(last(&[&inside[..], &["Avstand(s, k)"]].concat()), "2");
}

/// E61 (2): skjæringspunktene mellom en skrevet linje og kule er eksakte, også med navn på
/// objektene, og hvert punkt får sin egen rot.
#[test]
fn a_line_meets_a_sphere_in_exact_points() {
    let lines = |rows: &[&str]| {
        let mut s = crate::common::ten_digits_on(SurfaceKind::Space);
        let mut last = None;
        for t in rows {
            last = Some(put(&mut s, t));
        }
        last.unwrap().result.iter().map(|l| l.value.text.clone()).collect::<Vec<_>>()
    };
    assert_eq!(
        lines(&["Skjæring(Linje((0, 0, 0), (1, 1, 1)), Kule((0, 0, 0), 1))"]),
        ["A = (-sqrt(3)/3, -sqrt(3)/3, -sqrt(3)/3)", "B = (sqrt(3)/3, sqrt(3)/3, sqrt(3)/3)"]
    );
    assert_eq!(
        lines(&["l := Linje((1, 0, 0), (1, 1, 0))", "k := Kule((0, 0, 0), 2)", "Skjæring(k, l)"]),
        ["A = (1, -sqrt(3), 0)", "B = (1, sqrt(3), 0)"]
    );
    assert_eq!(
        lines(&["Skjæring(Linje((0, 0, 1), (1, 1, 1)), Kule((0, 0, 0), sqrt(2)))"]),
        ["A = (-sqrt(2)/2, -sqrt(2)/2, 1)", "B = (sqrt(2)/2, sqrt(2)/2, 1)"]
    );
    // Planet skjærer kulen i en sirkel med eksakt sentrum og radius.
    assert_eq!(
        lines(&["Skjæring(Plan(z = 1), Kule((0, 0, 0), 2))"]),
        ["c = M = (0, 0, 1), r = sqrt(3)"]
    );
    assert_eq!(
        lines(&["p := Plan(z = 1)", "k := Kule((0, 0, 0), 2)", "Skjæring(p, k)"]),
        ["c = M = (0, 0, 1), r = sqrt(3)"]
    );
    assert_eq!(
        lines(&["Skjæring(Plan(x + y + z = 1), Kule((0, 0, 0), 2))"]),
        ["c = M = (1/3, 1/3, 1/3), r = sqrt(33)/3"]
    );
}

/// E61 (9): en rad med en automatisk navngitt linje skrevet om til en punktsum tar linjen bort,
/// og raden viser det samme som en ny rad med samme tekst, også navnet: et punkt får et
/// punktnavn (E104), i planet og i rommet.
#[test]
fn a_line_row_rewritten_to_a_point_sum_drops_the_line() {
    let kinds = |s: &Session| {
        s.objects().iter().map(|o| format!("{:?} {}", o.kind, o.text)).collect::<Vec<_>>()
    };
    for (kind, line, sum, drawn) in [
        (SurfaceKind::Space, "(1, 1, 1) + t*[1, 1, 1]", "(1, 1, 1) + [1, 1, 1]", "Line3"),
        (SurfaceKind::Plane, "(1, 1) + t*[1, 1]", "(1, 1) + [1, 1]", "Line"),
    ] {
        let mut s = crate::common::ten_digits_on(kind);
        put_at(&mut s, 1, line);
        assert!(kinds(&s)[0].starts_with(&format!("{drawn} ")), "{:?}", kinds(&s));
        let row = put_at(&mut s, 1, sum);
        // Summen er et punkt, i rommet som i planet (E88).
        assert!(text_of(&row).starts_with("A = "), "{}", text_of(&row));
        let mut fresh = crate::common::ten_digits_on(kind);
        put_at(&mut fresh, 1, sum);
        assert_eq!(kinds(&s), kinds(&fresh));
        // Skrevet tilbake blir det en linje med linjenavn igjen.
        put_at(&mut s, 1, line);
        let mut fresh = crate::common::ten_digits_on(kind);
        put_at(&mut fresh, 1, line);
        assert_eq!(kinds(&s), kinds(&fresh));
    }
    // En omskriving som gir en feil, tar linjen ut av figuren til raden er rettet (#258).
    let mut s = crate::common::ten_digits_on(SurfaceKind::Space);
    put_at(&mut s, 1, "(1, 1, 1) + t*[1, 1, 1]");
    let CasResult::Ok { row } = s.cas_eval(1, "(1, 1, 1) + [1, 1]", CasMode::Exact) else {
        panic!()
    };
    assert_eq!(code(&row), Some("space.planePoint"));
    assert_eq!(kinds(&s), [""; 0]);
    put_at(&mut s, 1, "(1, 1, 1) + t*[1, 1, 1]");
    assert_eq!(kinds(&s), ["Line3 l = Linje((1, 1, 1), [1, 1, 1])"]);
}

/// E104: får objektet et nytt navn når raden skrives om fra linje til punkt, følger radene som
/// bruker navnet med, som når eleven gir nytt navn. Angre og gjør om tar begge med.
#[test]
fn rows_using_a_renamed_line_follow_the_new_name() {
    let inputs = |s: &Session| s.cas_rows().iter().map(|r| r.input.clone()).collect::<Vec<_>>();
    let names = |s: &Session| s.objects().iter().map(|o| o.text.clone()).collect::<Vec<_>>();
    let mut s = crate::common::ten_digits_on(SurfaceKind::Plane);
    put_at(&mut s, 1, "(1, 1) + t*[1, 1]");
    put_at(&mut s, 2, "B := l");
    let line = (inputs(&s), names(&s));
    assert_eq!(line.0, ["(1, 1) + t*[1, 1]", "B := l"]);
    put_at(&mut s, 1, "(1, 1) + [1, 1]");
    // Raden selv får ikke navn foran; raden under følger punktet.
    let point = (inputs(&s), names(&s));
    assert_eq!(point.0, ["(1, 1) + [1, 1]", "B := A"], "{:?}", point.1);
    assert!(point.1.iter().any(|t| t.starts_with("A = ")), "{:?}", point.1);
    assert!(s.undo());
    assert_eq!((inputs(&s), names(&s)), line);
    assert!(s.redo());
    assert_eq!((inputs(&s), names(&s)), point);
    // Tilbake til linja: navnet blir et linjenavn igjen, og raden under følger.
    put_at(&mut s, 1, "(1, 1) + t*[1, 1]");
    assert_eq!(inputs(&s), ["(1, 1) + t*[1, 1]", "B := l"], "{:?}", names(&s));
}

/// E21 (3): tangentene fra et punkt utenfor grafen tegnes som hver sin linje, nummerert som
/// tangentene fra et punkt til en sirkel.
#[test]
fn tangents_through_a_point_are_one_line_each() {
    let mut s = crate::common::ten_digits_on(SurfaceKind::Plane);
    for text in ["f(x) := x^2", "B := (0, -1)", "Tangent(B, f)"] {
        put(&mut s, text);
    }
    s.cas_show(3, true);
    let lines: Vec<String> =
        s.objects().iter().filter(|o| o.text.contains("Tangent")).map(|o| o.text.clone()).collect();
    assert_eq!(lines, ["l = Tangent(B, f, 1)", "m = Tangent(B, f, 2)"]);
    let drawn =
        s.construction().objects().filter(|o| matches!(o.value, setika_geo::GeoValue::Line(_)));
    assert_eq!(drawn.count(), 2);
}

/// E61 (10): en parameterlinje med et ukjent tall i retningen kan ikke tegnes, men er et svar
/// radene under regner med: avstanden står i det ukjente tallet. I planet er linjen en likning,
/// også når den kan være loddrett.
#[test]
fn a_parameter_line_with_an_unknown_is_used_below() {
    assert_eq!(
        answers(&["l: (1, 0, 0) + t*[1, a, 0]", "Avstand((0, 0, 0), l)"]),
        ["l = (1, 0, 0) + t·[1, a, 0]", "abs(a)/sqrt(a^2 + 1)"]
    );
    let mut s = crate::common::ten_digits();
    assert_eq!(run(&mut s, "l: (1, 0) + t*[1, a]"), "l: y = a*x - a");
    assert_eq!(run(&mut s, "Avstand((0, 0), l)"), "abs(a)/sqrt(a^2 + 1)");
    assert_eq!(run(&mut s, "Linje((0, 0), (b, a))"), "b*y = a*x når b^2 + a^2 ≠ 0");
}

/// R3: med `a = 0` er retningen nullvektoren og ingen linje, så svaret gjelder bare når `a ≠ 0`,
/// også i målene under.
#[test]
fn a_line_whose_direction_can_vanish_keeps_the_condition() {
    let mut s = crate::common::ten_digits();
    assert_eq!(run(&mut s, "l: (1, 2) + t*[0, a]"), "l: x = 1 når a ≠ 0");
    assert_eq!(run(&mut s, "Avstand((0, 0), l)"), "1 når a ≠ 0");
    assert_eq!(
        answers(&["l: (1, 0, 0) + t*[a, 0, 0]", "Avstand((0, 0, 0), l)"]),
        ["l = Linje((1, 0, 0), [a, 0, 0]) når a ≠ 0", "0 når a ≠ 0"]
    );
    assert_eq!(
        answers(&["Avstand((0, 0, 0), Linje((1, 0, 0), [a, b, 0]))"]),
        ["abs(b)/sqrt(a^2 + b^2) når a^2 + b^2 ≠ 0"]
    );
}
