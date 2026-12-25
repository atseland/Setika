//! N9: punkter, linjer og sirkler i planet gir eksakte svar når alt er skrevet inn (brøker i
//! stedet for desimaltall): linjens likning, stigning, avstand punkt–linje, midtpunkt og sentrum.
//! Tallene er laget til testen.

use crate::common::{answer, put};

/// Radene skrevet etter hverandre; svaret på den siste.
fn last(rows: &[&str]) -> String {
    let mut s = crate::common::ten_digits();
    let mut out = String::new();
    for text in rows {
        out = answer(&put(&mut s, text));
    }
    out
}

#[test]
fn a_line_through_two_written_points_is_given_by_its_exact_equation() {
    assert_eq!(last(&["Linje((-2, 1), (4, -3))"]), "l: y = -2*x/3 - 1/3");
    assert_eq!(last(&["Linje((2, 1), (2, 5))"]), "l: x = 2");
    assert_eq!(last(&["Linje((0, 3), (4, 3))"]), "l: y = 3");
    assert_eq!(last(&["A = (1, 2)", "B = (4, 6)", "Linje(A, B)"]), "l: y = 4*x/3 + 2/3");
    // Desimaltall i spørsmålet gir desimaler.
    assert_eq!(last(&["Linje((0, 0.5), (2, 3))"]), "l: y = 1.25x + 0.5");
}

#[test]
fn the_slope_of_a_named_line_is_a_fraction() {
    assert_eq!(last(&["l := Linje((0, 1), (5, 7))", "Stigning(l)"]), "6/5");
    assert_eq!(last(&["A = (1, 2)", "B = (4, 6)", "g = Linje(A, B)", "Stigning(g)"]), "4/3");
}

#[test]
fn the_distance_from_a_point_to_a_line_is_exact() {
    let line = ["A = (1, 2)", "B = (4, 6)", "g = Linje(A, B)"];
    for (text, expected) in [("Avstand((5, 3), g)", "13/5"), ("Avstand(g, (0, 0))", "2/5")] {
        let mut rows = line.to_vec();
        rows.push(text);
        assert_eq!(last(&rows), expected, "{text}");
    }
    assert_eq!(last(&["Avstand((5, 3), Linje((6, 0), (11, 5)))"]), "2*sqrt(2)");
    assert_eq!(last(&["Avstand((1, 1), y = 2x + 1)"]), "2*sqrt(5)/5");
    assert_eq!(last(&["P = (5, 3)", "g = Linje((6, 0), (11, 5))", "Avstand(P, g)"]), "2*sqrt(2)");
}

#[test]
fn the_center_and_radius_of_a_written_circle_are_exact() {
    assert_eq!(last(&["Radius(x^2 + y^2 - 4x + 6y = 3)"]), "4");
    assert_eq!(last(&["Sentrum(x^2 + y^2 - 4x + 6y = 3)"]), "A = (2, -3)");
    assert_eq!(last(&["c: 4x^2 + 4y^2 - 4x + 12y + 6 = 0", "Sentrum(c)"]), "A = (1/2, -3/2)");
    assert_eq!(last(&["c: 4x^2 + 4y^2 - 4x + 12y + 6 = 0", "Radius(c)"]), "1");
}

#[test]
fn a_midpoint_of_written_points_is_exact() {
    assert_eq!(last(&["Midtpunkt((1, 2), (4, 7))"]), "A = (5/2, 9/2)");
    assert_eq!(last(&["A = (1, 2)", "B = (4, 6)", "Midtpunkt(A, B)"]), "C = (5/2, 4)");
    // Et desimaltall blant punktene gir desimaler.
    assert_eq!(last(&["A = (1.5, 2)", "B = (4, 6)", "Midtpunkt(A, B)"]), "C = (2.75, 4)");
}

#[test]
fn a_midpoint_in_space_is_exact_and_can_be_measured() {
    use crate::common::session_on;
    use setika_api::SurfaceKind;
    let mut s = session_on(SurfaceKind::Space);
    let mut run = |text: &str| answer(&put(&mut s, text));
    for text in ["D = (1, 2, 3)", "F = (0, 0, 0)", "G = (1, 1, 1)"] {
        run(text);
    }
    assert_eq!(run("Midtpunkt(D, G)"), "A = (1, 3/2, 2)");
    assert_eq!(run("M = Midtpunkt(F, G)"), "(1/2, 1/2, 1/2)");
    assert_eq!(run("Avstand(D, M)"), "sqrt(35)/2");
    assert_eq!(run("Avstand(D, G)"), "sqrt(5)");
}

#[test]
fn a_function_of_a_number_is_not_sent_to_the_engine_in_degrees() {
    use setika_api::{CasMode, CasResult};
    use setika_doc::AngleUnit;
    let mut s = crate::common::ten_digits();
    let mut settings = s.settings();
    settings.angle_unit = AngleUnit::Degrees;
    s.set_settings(settings);
    let mut text = |n: usize, row: &str| {
        let CasResult::Ok { row } = s.cas_eval(n, row, CasMode::Exact) else { panic!("{row}") };
        serde_json::to_value(row).unwrap()["output"]["text"].as_str().unwrap().to_string()
    };
    assert_eq!(text(1, "Linje((0, 0), (cos(90), 1))"), "l: x = 0");
    assert_eq!(text(2, "Midtpunkt((0, 0), (cos(90), 2))"), "A = (0, 1)");
}

#[test]
fn numeric_mode_keeps_the_decimals_of_the_figure() {
    use setika_api::{CasMode, CasResult};
    let text = |row: &str, mode: CasMode| {
        let CasResult::Ok { row } = crate::common::ten_digits().cas_eval(1, row, mode) else {
            panic!("{row}")
        };
        serde_json::to_value(row).unwrap()["output"]["text"].as_str().unwrap().to_string()
    };
    assert_eq!(text("Midtpunkt((1, 2), (4, 7))", CasMode::Numeric), "A = (2.5, 4.5)");
    assert_eq!(text("Linje((0, 0), (3, 1))", CasMode::Numeric), "l: y = 0.3333333333x");
    assert_eq!(text("Midtpunkt((1, 2), (4, 7))", CasMode::Exact), "A = (5/2, 9/2)");
    assert_eq!(text("Linje((0, 0), (3, 1))", CasMode::Exact), "l: y = x/3");
}

/// E121: en parallell eller normal gjennom et punkt til en linje med hele tall og brøker står
/// eksakt, også når linjen er en likning og når den er loddrett.
#[test]
fn a_parallel_or_perpendicular_line_is_exact() {
    let l = "l: y = 2/3 x + 1";
    assert_eq!(last(&[l, "Parallell(l, (1, 1))"]), "m: y = 2*x/3 + 1/3");
    assert_eq!(last(&[l, "Vinkelrett(l, (1, 1))"]), "m: y = 5/2 - 3*x/2");
    assert_eq!(last(&[l, "A = (1, 1)", "h := Vinkelrett(l, A)"]), "y = 5/2 - 3*x/2");
    assert_eq!(last(&["m := Linje((0, 2), (3, 0))", "Parallell(m, (0, 0))"]), "l: y = -2*x/3");
    assert_eq!(last(&["n: x = 2", "Vinkelrett(n, (1, 1))"]), "l: y = 1");
    assert_eq!(last(&["n: x = 2", "Parallell(n, (1, 1))"]), "l: x = 1");
    // Desimaltall i linjen gir desimaler.
    assert_eq!(last(&["u: y = 0.5x", "Parallell(u, (1, 1))"]), "l: y = 0.5x + 0.5");
}

/// #12 (c): linjen kan stå rett i kallet (`Vinkelrett(Linje(…), P)`), og midtnormalen til to
/// punkter er eksakt, også med navn og som linjen i `Vinkelrett`. Desimaltall gir desimaler.
#[test]
fn a_line_written_in_the_call_and_a_bisector_are_exact() {
    assert_eq!(last(&["Vinkelrett(Linje((0, 0), (1, 2)), (0, 1))"]), "l: y = 1 - x/2");
    assert_eq!(last(&["Parallell(Linje((0, 0), (3, 1)), (0, 1))"]), "l: y = x/3 + 1");
    assert_eq!(last(&["g := Vinkelrett(Linje((0, 0), (3, 1)), (0, 1))"]), "y = 1 - 3*x");
    assert_eq!(last(&["A = (1, 1)", "Parallell(Linje(A, (4, 2)), (0, 1))"]), "l: y = x/3 + 1");
    assert_eq!(last(&["Vinkelrett(y = 2x + 1, (0, 1))"]), "l: y = 1 - x/2");
    assert_eq!(last(&["Vinkelrett(Linje((0, 0), (0.5, 1)), (0, 1))"]), "l: y = -0.5x + 1");
    assert_eq!(last(&["h := Midtnormal((0, 0), (3, 1))"]), "y = 5 - 3*x");
    assert_eq!(last(&["A = (1, 1)", "B = (2, 5)", "Midtnormal(A, B)"]), "l: y = 27/8 - x/4");
    assert_eq!(last(&["k := Midtnormal((1, 1), (2, 5))", "Vinkelrett(k, (0, 0))"]), "l: y = 4*x");
    assert_eq!(last(&["Midtnormal((0, 0), (2, 0))"]), "l: x = 1");
}

/// E132: et punkt på en side i en mangekant svarer med punktet, ikke med kallet der motoren har
/// satt inn sidelengden for navnet (`PunktPå(4, 1)`).
#[test]
fn a_point_on_a_side_of_a_polygon_answers_with_the_point() {
    let rows = ["A = (0, 0)", "B = (4, 0)", "C = (0, 3)", "Mangekant(A, B, C)"];
    let with = |last: &str| {
        let mut all = rows.to_vec();
        all.push(last);
        crate::plane_exact::last(&all)
    };
    assert_eq!(with("D = PunktPå(c, 1)"), "(4, 0)");
    assert_eq!(with("E := PunktPå(c, 0.5)"), "(2, 0)");
    assert_eq!(with("PunktPå(a, 0.5)"), "D = (2, 1.5)");
}

/// E138 (g): radene **Tangent**-verktøyet i **Graf** skriver, svarer med punktet og tangenten, og
/// tangenten følger punktet når det dras. Også et punkt fra en kommando motoren ikke regner ut
/// (`Midtpunkt` av skrevne punkter), kan brukes i `Tangent`.
#[test]
fn the_rows_of_the_tangent_tool_answer_and_follow_the_point() {
    let mut s = crate::common::ten_digits();
    for text in ["f(x) := x^2", "A := PunktPå(f, 1)", "g := Tangent(A, f)"] {
        put(&mut s, text);
    }
    let answers = |s: &setika_api::Session| -> Vec<String> {
        s.cas_rows()
            .iter()
            .map(|r| r.output.as_ref().map(|o| o.text.clone()).unwrap_or_default())
            .collect()
    };
    assert_eq!(answers(&s)[1..], ["(1, 1)", "g: y = 2*x - 1"]);
    let id = s.construction().find("A").unwrap().0;
    assert!(s.move_point(id, 2.0, 4.0, 0.01, None));
    assert_eq!(s.cas_rows()[1].input, "A := PunktPå(f, 2)");
    assert_eq!(answers(&s)[1..], ["(2, 4)", "g: y = 4*x - 4"]);
    assert_eq!(
        last(&["f(x) := x^2", "M := Midtpunkt((0, 0), (2, 2))", "Tangent(M, f)"]),
        "l: y = 2*x - 1"
    );
}
