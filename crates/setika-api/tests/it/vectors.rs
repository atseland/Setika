//! Punkter og vektorer i CAS-radene: 2D og 3D, eksakt og symbolsk.

use serde_json::to_value;
use setika_api::{CasMode, CasResult, Session, SurfaceKind};

/// Radene kjørt i rekkefølge i én økt på flaten `surface`; svaret på den siste som tekst, eller
/// feilkoden. Romvektorer hører til 3D (to flater), planvektorer til 2D.
fn run_on(surface: SurfaceKind, mode: CasMode, rows: &[&str]) -> String {
    let mut session = crate::common::ten_digits();
    session.set_surface(surface);
    let mut last = String::new();
    for (i, text) in rows.iter().enumerate() {
        let CasResult::Ok { row } = session.cas_eval(i + 1, text, mode) else {
            panic!("{text}: kunne ikke leses")
        };
        let row = to_value(row).unwrap();
        last = match row["error"]["code"].as_str() {
            Some(code) => format!("ERR {code}"),
            None => row["output"]["text"].as_str().unwrap_or("").to_owned(),
        };
    }
    last
}

#[test]
fn arithmetic_extensions() {
    for (expr, expected) in [
        ("Re(3+2i)", "3"),
        ("Im((1+i)^2)", "2"),
        ("Arg(i)", "π/2"),
        ("Element(Polynomdivisjon(x^2+1,x-1);2)", "2"),
        ("Element(Zip(u+v;u,{1,2},v,{3,4,5});2)", "6"),
    ] {
        assert_eq!(run(&[expr]), expected, "{expr}");
    }
}

#[test]
fn complex_domains() {
    for text in ["Im((-1)^(1/4))", "Im(ln(-1))", "Im(ln(-1)+i)"] {
        let answer = run(&[text]);
        assert!(answer.starts_with("ERR"), "{text}: {answer}");
    }
}

#[test]
fn complex_results() {
    for (text, x, y) in [("Konjugert(3+4i)", 3., -4.), ("sqrt(-4)", 0., 2.), ("w^2", -7., 24.)] {
        let mut s = crate::common::ten_digits();
        s.cas_eval(1, "w:=3+4i", CasMode::Exact);
        let CasResult::Ok { row } = s.cas_eval(2, text, CasMode::Exact) else { panic!() };
        let r = to_value(row).unwrap();
        assert_eq!(r["shown"], false, "{text} {r}");
        s.cas_show(2, true);
        assert!(s.construction().objects().any(|o|matches!(&o.value,setika_geo::GeoValue::Point(p) if (p.x-x).abs()<1e-10 && (p.y-y).abs()<1e-10)),"{text} {r}");
    }
}

#[test]
fn complex_eye() {
    let mut s = crate::common::ten_digits();
    let CasResult::Ok { row } = s.cas_eval(1, "w:=3+4*i", CasMode::Exact) else { panic!() };
    assert_eq!(to_value(row).unwrap()["shown"], false);
    let CasResult::Ok { row } = s.cas_show(1, true) else { panic!() };
    let r = to_value(row).unwrap();
    assert_eq!(r["shown"], true, "{r}");
    assert!(s.construction().objects().any(|o|matches!(&o.value,setika_geo::GeoValue::Point(p) if (p.x-3.).abs()<1e-10 && (p.y-4.).abs()<1e-10)));
    let CasResult::Ok { row } = s.cas_eval(2, "Im(w)", CasMode::Exact) else { panic!() };
    let r = to_value(row).unwrap();
    assert_eq!(r["output"]["text"], "4", "{r}");
}

/// Et komplekst svar eleven har vist med øyet, følger raden når den skrives om (F4).
#[test]
fn a_complex_answer_shown_with_the_eye_follows_its_row() {
    let mut s = crate::common::ten_digits();
    s.cas_eval(1, "f(x) := x^2", CasMode::Exact);
    s.cas_eval(2, "3 + 4i", CasMode::Exact);
    s.cas_show(2, true);
    let count = s.construction().objects().count();
    s.cas_eval(2, "Deriver(f)", CasMode::Exact);
    assert_eq!(s.construction().objects().count(), count);
}

/// Radene i 2D.
fn run(rows: &[&str]) -> String {
    run_on(SurfaceKind::Plane, CasMode::Exact, rows)
}

/// Radene i 3D.
fn space(rows: &[&str]) -> String {
    run_on(SurfaceKind::Space, CasMode::Exact, rows)
}

#[test]
fn arithmetic_on_vectors_in_the_plane() {
    for (rows, expected) in [
        (&["abs([3, 4] - [1, 1])"][..], "sqrt(13)"),
        (&["abs([2a, 1 - a])"], "sqrt(4*a^2 + (1 - a)^2)"),
        // Et punkt eller en liste av punkter er ikke regning; listen har navnet grafikken gir den.
        (&["{(1, 2), (3, 4)}"], "liste1 = {(1, 2), (3, 4)}"),
    ] {
        assert_eq!(run(rows), expected, "{rows:?}");
    }
}

#[test]
fn arithmetic_on_vectors_in_space() {
    for (rows, expected) in [
        // Regnede vektorer får navn og tegnes, som i planet (E88).
        (&["[1, 2, 3] + 2 [0, 1, 1]"][..], "u = [1, 4, 5]"),
        (&["2 [1, 2, 3] - [1, 1, 1]"], "u = [1, 3, 5]"),
        (&["[2, 4, 6] / 2"], "u = [1, 2, 3]"),
        (&["-[1, 2, 3]"], "u = [-1, -2, -3]"),
        // Punktet får navnet «A» i 3D-grafikken, og raden sier det.
        (&["(1, 2, 3)"], "A = (1, 2, 3)"),
    ] {
        assert_eq!(space(rows), expected, "{rows:?}");
    }
}

/// Hvert rom nekter det som hører til det andre, før motoren regner (to flater): to og tre
/// koordinater blandes ikke lenger, så `cas.vectorDimension` kommer ikke an på.
#[test]
fn mixed_dimensions_are_refused_by_the_room() {
    assert_eq!(run(&["(1, 2, 3) + (1, 2)"]), "ERR plane.spaceVector");
    assert_eq!(space(&["(1, 2, 3) + (1, 2)"]), "ERR space.planePoint");
    assert_eq!(run(&["(1, 2, 3) × (1, 2)"]), "ERR plane.spaceVector");
    assert_eq!(space(&["(1, 2, 3) × (1, 2)"]), "ERR space.planePoint");
}

#[test]
fn lengths_and_products_in_space() {
    for (rows, expected) in [
        // Lengden er 7, ikke antall komponenter (3).
        (&["abs([2, 3, 6])"][..], "7"),
        (&["u := [2, 3, 6]", "Lengde(u)"], "7"),
        (&["Skalarprodukt([1, 2, 3], [2, -1, 1])"], "3"),
        (&["u := [1, 2, 3]", "v := [4, 5, 6]", "u · v"], "32"),
        (&["[1, 2, 3] × [4, 0, -1]"], "u = [-2, 13, -8]"),
        (&["u := [2, 3, 6]", "v := [1, 0, 0]", "u × v"], "w = [0, 6, -3]"),
        (&["u := [2, 3, 6]", "v := [1, 0, 0]", "Kryssprodukt(u, v)"], "w = [0, 6, -3]"),
        (&["Avstand((1, 2, 3), (4, 6, 3))"], "5"),
        (&["Enhetsvektor([2, 3, 6])"], "u = [2/7, 3/7, 6/7]"),
        (&["Projeksjon([1, 2, 3], [1, 0, 0])"], "u = [1, 0, 0]"),
        // Vektoren får navnet grafikken gir den, og raden sier det (V1).
        (&["Vektor((1, 2, 3), (4, 6, 8))"], "u = [3, 4, 5]"),
        (&["Vinkel([1, 0, 0], [0, 1, 0])"], "π/2"),
        (&["Vinkel([1, 1, 0], [1, 0, 0])"], "π/4"),
    ] {
        assert_eq!(space(rows), expected, "{rows:?}");
    }
}

#[test]
fn lengths_and_products_in_the_plane() {
    for (rows, expected) in [
        // × er bare vektorproduktet av to romvektorer; · er gange og skalarprodukt.
        (&["[1, 2] · [3, 4]"][..], "11"),
        (&["[1, 2] × [3, 4]"], "ERR cas.crossProduct"),
        (&["2 × 3"], "ERR cas.crossProduct"),
        (&["2 × x"], "ERR cas.crossProduct"),
        (&["a × b"], "ERR cas.crossProduct"),
        (&["Avstand((1, 1), (4, t))"], "sqrt((1 - t)^2 + 9)"),
        // En romvektor hører til 3D, også som ledd i regning (Q7).
        (&["[1, 2, 3] × [4, 0, -1]"], "ERR plane.spaceVector"),
        (&["Skalarprodukt([1, 2, 3], [2, -1, 1])"], "ERR plane.spaceVector"),
    ] {
        assert_eq!(run(rows), expected, "{rows:?}");
    }
}

#[test]
fn points_and_polygons_defined_in_rows() {
    let points = ["A := (0, 0, 0)", "B := (2, 3, 0)", "C := (1, 4, 1)"];
    let with = |last: &str| space(&[points[0], points[1], points[2], last]);
    assert_eq!(with("Skalarprodukt(Vektor(B, A), Vektor(B, C))"), "-1");
    assert_eq!(with("Areal(Mangekant(A, B, C))"), "sqrt(38)/2");
    assert_eq!(run(&["Areal(Mangekant((0, 0), (4, 0), (4, 3)))"]), "6");
    assert_eq!(space(&["Areal(Mangekant((0, 0, 0), (2, 0, 0), (2, 3, 0), (0, 3, 0)))"]), "6");
}

#[test]
fn calculus_on_vector_valued_functions() {
    for (rows, expected) in [
        // Den deriverte er alltid en vektor, også av punktformen (B27).
        (&["Deriver((t^2, sin(t), 3t); t)"][..], "[2*t, cos(t), 3]"),
        (&["Integral((t, t^2, 3); t, 0, 1)"], "(1/2, 1/3, 3)"),
        (&["Integral((t, t^2, 3); t)"], "(t^2/2, t^3/3, 3*t)"),
        (&["r(t) := (t, t^2, 3t)", "r'(2)"], "[1, 4, 3]"),
        (&["r(t) := (t, t^2, 3t)", "Lengde(r'(t))"], "sqrt(4*t^2 + 10)"),
        // Fartsvektoren og farten til en parameterkurve.
        (&["r(t) := (6t, 7t, 0.1t^2)", "v(t) := Deriver(r(t); t)", "Lengde(v(2))"], "9.228217596"),
        (&["f(t) := abs((t, 2t, 2))", "f(1)"], "3"),
    ] {
        assert_eq!(space(rows), expected, "{rows:?}");
    }
    // Plankurver (to koordinater) regnes i 2D.
    assert_eq!(run(&["Grense((t, sin(t)/t); t, 0)"]), "(0, 1)");
}

#[test]
fn solving_with_vectors() {
    for (rows, expected) in [
        (&["Løs(Avstand((1, 1), (4, t)) = 5; t)"][..], "t = -3 ∨ t = 5"),
        (&["Løs(a [1, 2] + b [3, 1] = [5, 5]; a, b)"], "a = 2, b = 1"),
        (&["Løs([a, 2b] = [3, 8]; a, b)"], "a = 3, b = 4"),
        (
            &["Ekstremalpunkt(abs([2a, 3 - a] - [2 - a, a]))"],
            "{Bunnpunkt = (12/13, 5*sqrt(13)/13)}",
        ),
    ] {
        assert_eq!(run(rows), expected, "{rows:?}");
    }
    for (rows, expected) in [
        (&["Løs(Skalarprodukt([5, 3 + t, -7], [2t, -3, 5]) = 0; t)"][..], "t = 44/7"),
        (&["Løs(abs([1, t, 2]) = 3; t)"], "t = -2 ∨ t = 2"),
    ] {
        assert_eq!(space(rows), expected, "{rows:?}");
    }
    // |[t, 2t - 1]| = 5 gir 5t² - 4t - 24 = 0; begge røttene stemmer når de settes inn.
    assert_eq!(
        run(&["Løs(abs([t, 2t - 1]) = 5; t)"]),
        "t = 2/5 - 2*sqrt(31)/5 ∨ t = 2/5 + 2*sqrt(31)/5"
    );
    assert_eq!(run(&["Simplify(5 ((2 + 2 sqrt(31))/5)^2 - 4 (2 + 2 sqrt(31))/5 - 24)"]), "0");
}

#[test]
fn a_vector_answer_has_decimals_in_numeric_mode() {
    let rows = ["[1, 2, 3] / 3"];
    assert_eq!(
        run_on(SurfaceKind::Space, CasMode::Numeric, &rows),
        "u ≈ [0.3333333333, 0.6666666667, 1]"
    );
}

#[test]
fn complex_parts_wait_for_function_arguments() {
    assert_eq!(run(&["f(x):=Im(x)", "f(2+i)"]), "1");
    assert_eq!(run(&["f(x):=Re(x)", "f(2+i)"]), "2");
    assert_eq!(run(&["f(x):=Im(x)+1", "f(2+i)"]), "2");
    assert_eq!(run(&["f(x):=Im(x^2)", "f(2+i)"]), "4");
}

#[test]
fn zip_runs_commands_after_binding() {
    assert_eq!(run(&["Zip(Zip(u;u,{3,4});u,{1,2})"]), "{{3, 4}, {3, 4}}");
    assert_eq!(run(&["Zip(Derivert(u; x);u,{x,x^2})"]), "{1, 2*x}");
}

#[test]
fn zip_shadows_local_definitions_in_graphics() {
    let mut s = crate::common::ten_digits();
    s.cas_eval(1, "u:=5", CasMode::Exact);
    let CasResult::Ok { row } =
        s.cas_eval(2, "Histogram(Zip(u+v;u,{1,2},v,{10,20}))", CasMode::Exact)
    else {
        panic!()
    };
    assert!(row.error.is_none() && row.shown, "{row:?}");
}

/// L4-C-4 og L4-C-5: ugyldige parametre og `R2` uten modell gir en feilmelding, ikke en rad som
/// står uregnet.
#[test]
fn invalid_distribution_parameters_and_bare_r2_are_errors() {
    let mut s = crate::common::ten_digits();
    for (i, input, code) in [
        // Meldingen sier hvilken parameter som er feil (R2-STAT, L4-C-6).
        (1, "Binomisk(10,1.3,3,false)", "prob.p"),
        (2, "Normal(0,-1,1)", "prob.sigmaPositive"),
        (3, "InversT(5,1.5)", "prob.commandParameters"),
        (4, "Binomisk(10,0.3)", "prob.commandArity"),
        (5, "R2({(1,2),(2,3.9),(3,6.1),(4,8)})", "fit.input"),
    ] {
        let CasResult::Ok { row } = s.cas_eval(i, input, CasMode::Exact) else { panic!() };
        assert_eq!(row.error.map(|e| e.code), Some(code.to_owned()), "{input}");
    }
    let CasResult::Ok { row } = s.cas_eval(6, "Binomisk(10,0.3,3,false)", CasMode::Exact) else {
        panic!()
    };
    assert!(row.error.is_none());
}

/// L4-C-2: ≈ på en definisjon og en regresjon viser desimaltall, ikke brøker med store heltall.
#[test]
fn approximate_rows_show_decimals_not_fractions() {
    let mut s = crate::common::ten_digits();
    for (i, input, want) in [
        (1, "f(x):=2.02x-0.05", "f(x) = 2.02*x - 0.05"),
        (2, "RegEkspE({(0,3),(1,5.5),(2,13),(3,22),(4,52)})", "e^"),
    ] {
        let CasResult::Ok { row } = s.cas_eval(i, input, CasMode::Numeric) else { panic!() };
        let text = row.output.map(|o| o.text).unwrap_or_default();
        assert!(text.contains(want) && !text.contains("/50"), "{input}: {text}");
        assert!(!text.contains("2.718"), "{text}");
    }
}

#[test]
fn point_distance_is_scoped_to_the_row() {
    let mut s = crate::common::ten_digits();
    for (i, text) in
        ["A := (1,2)", "B := (4,6)", "d := AB", "AB := Vektor(A,B)", "2d", "AB"].iter().enumerate()
    {
        s.cas_eval(i + 1, text, CasMode::Exact);
    }
    let result = |s: &Session, i: usize| s.cas_rows()[i].output.as_ref().unwrap().text.clone();
    assert_eq!(result(&s, 4), "10");
    assert_eq!(result(&s, 5), "[3, 4]");
    s.cas_eval(4, "AB := 7", CasMode::Exact);
    assert_eq!(result(&s, 4), "10");
    assert_eq!(result(&s, 5), "7");
    assert!(s.cas_delete(4));
    assert_eq!(result(&s, 3), "10");
    assert_eq!(result(&s, 4), "5");
}

#[test]
fn point_and_vector_results() {
    for (input, expected) in [
        ("2u", "v = [6, 8]"),
        ("A+B", "ERR cas.pointSum"),
        ("B-A", "ERR cas.pointDifference"),
        ("2A", "ERR cas.pointProduct"),
        ("A*B", "ERR cas.pointProduct"),
        ("u", "[3, 4]"),
        ("A", "(1, 2)"),
    ] {
        assert_eq!(run(&["A := (1,2)", "B := (4,6)", "u := [3,4]", input]), expected, "{input}");
    }
}

fn point_row(input: &str) -> serde_json::Value {
    let mut s = crate::common::ten_digits();
    s.cas_eval(1, "P := (1,2)", CasMode::Exact);
    s.cas_eval(2, "Q := (4,6)", CasMode::Exact);
    let CasResult::Ok { row } = s.cas_eval(3, input, CasMode::Exact) else { panic!("{input}") };
    to_value(row).unwrap()
}

#[test]
fn point_hints_use_the_written_names() {
    for (input, hint) in [
        ("P-Q", "Vektor(Q, P)"),
        ("Q-P", "Vektor(P, Q)"),
        ("2P", "Vektor(P)"),
        ("Q*P", "Vektor(Q)"),
    ] {
        assert!(point_row(input)["error"]["message"].as_str().unwrap().contains(hint), "{input}");
    }
    assert_eq!(point_row("(3,4)-(1,2)")["error"]["code"], "cas.pointDifferenceGeneral");
}

#[test]
fn invalid_point_arithmetic_draws_nothing() {
    for input in ["P/2", "-P", "P^2"] {
        let row = point_row(input);
        assert_eq!(row["error"]["code"], "cas.pointProduct", "{input}");
        assert!(row["object"].is_null());
    }
}

#[test]
fn midpoint_hint_only_for_the_average() {
    assert_eq!(point_row("M := (P + Q)/2")["error"]["message"], "Skriv Midtpunkt(P, Q).");
    assert_eq!(point_row("(P + Q)/3")["error"]["code"], "cas.pointSum");
}

#[test]
fn exact_vectors_have_one_exact_line() {
    for (surface, definition) in
        [(SurfaceKind::Space, "u := [3,4,5]"), (SurfaceKind::Plane, "u := [3,4]")]
    {
        let mut s = crate::common::ten_digits();
        s.set_surface(surface);
        for (i, input) in [definition, "v := 2u"].iter().enumerate() {
            let CasResult::Ok { row } = s.cas_eval(i + 1, input, CasMode::Exact) else {
                panic!("{input}")
            };
            let row = to_value(row).unwrap();
            assert_eq!(row["result"].as_array().unwrap().len(), 1, "{row}");
            assert_eq!(row["result"][0]["sign"], "gives");
        }
    }
    assert_eq!(point_row("Vektor(P,Q)")["result"][0]["sign"], "gives");
}

#[test]
fn later_named_vectors_do_not_replace_a_distance_on_recalculation() {
    let mut s = crate::common::ten_digits();
    for (i, text) in ["P := (0,0)", "Q := (3,4)", "d := PQ", "PQ := [8,9]", "2d"].iter().enumerate()
    {
        s.cas_eval(i + 1, text, CasMode::Exact);
    }
    s.cas_eval(2, "Q := (6,8)", CasMode::Exact);
    assert_eq!(s.cas_rows()[4].output.as_ref().unwrap().text, "20");
}

/// E61 (6): vinkler mellom punkter som er funksjoner av to parametere, og mellom vektorer som
/// regnes ut (`P(1, 2) - P(0, 0)`, `2u`). I gradmodus ble en regnet romvinkel stående i radianer
/// (1,237 for 70,89°), og i planet ga regnestykkene ingen verdi.
#[test]
fn angles_between_points_of_two_parameters() {
    let run_in = |surface, mode, degrees: bool, rows: &[&str]| {
        let mut session = crate::common::ten_digits();
        session.set_surface(surface);
        let mut settings = session.settings();
        settings.angle_unit = match degrees {
            true => setika_doc::AngleUnit::Degrees,
            false => setika_doc::AngleUnit::Radians,
        };
        session.set_settings(settings);
        let mut last = String::new();
        for (i, text) in rows.iter().enumerate() {
            let CasResult::Ok { row } = session.cas_eval(i + 1, text, mode) else {
                panic!("{text}")
            };
            let row = to_value(row).unwrap();
            last = match row["error"]["code"].as_str() {
                Some(code) => format!("ERR {code}"),
                None => row["output"]["text"].as_str().unwrap_or("").to_owned(),
            };
        }
        last
    };
    let space = "P(s, t) := (s, t, s + t)";
    let plane = "P(s, t) := (s + t, s - t)";
    let cases: &[(SurfaceKind, CasMode, bool, &[&str], &str)] = &[
        (
            SurfaceKind::Space,
            CasMode::Numeric,
            true,
            &[space, "Vinkel(P(1, 2), P(0, 0), P(2, -1))"],
            "70.89339465°",
        ),
        (
            SurfaceKind::Space,
            CasMode::Numeric,
            true,
            &[space, "Vinkel(P(1, 2) - P(0, 0), P(2, -1) - P(0, 0))"],
            "70.89339465°",
        ),
        (
            SurfaceKind::Space,
            CasMode::Exact,
            true,
            &[space, "Vinkel([1, 2, 3] - [0, 0, 0], [2, -1, 1])"],
            "acos(sqrt(21)/14)",
        ),
        (
            SurfaceKind::Space,
            CasMode::Numeric,
            false,
            &[space, "Vinkel(P(1, 2) - P(0, 0), P(2, -1) - P(0, 0))"],
            "1.237323155",
        ),
        (
            SurfaceKind::Plane,
            CasMode::Exact,
            true,
            &[plane, "Vinkel(P(1, 2) - P(0, 0), P(2, -1) - P(0, 0))"],
            "90°",
        ),
        (
            SurfaceKind::Plane,
            CasMode::Exact,
            false,
            &[plane, "Vinkel(P(1, 2) - P(0, 0), P(2, -1) - P(0, 0))"],
            "π/2",
        ),
        (
            SurfaceKind::Plane,
            CasMode::Exact,
            true,
            &["Vinkel((3, 1) - (0, 0), (1, 3) - (0, 0))"],
            "atan(4/3)",
        ),
        (
            SurfaceKind::Plane,
            CasMode::Exact,
            true,
            &[plane, "Vinkel(P(1, 2) - P(0, 0), [1, 0])"],
            "atan(1/3)",
        ),
        (
            SurfaceKind::Plane,
            CasMode::Exact,
            true,
            &["u := [1, 2]", "Vinkel(2u, [2, -1])"],
            "α = 90°",
        ),
        (
            SurfaceKind::Plane,
            CasMode::Exact,
            true,
            &["u := [1, 2]", "Vinkel(u + [1, 0], [2, -1])"],
            "α = atan(3)",
        ),
        // I radianmodus settes navngitte vektorer også inn, så motoren regner eksakt i stedet for
        // å vise kallet (E113).
        (
            SurfaceKind::Plane,
            CasMode::Exact,
            false,
            &["u := [1, 2]", "Vinkel(u, [2, -1])"],
            "α = π/2",
        ),
        (
            SurfaceKind::Plane,
            CasMode::Exact,
            false,
            &["u := [1, 2]", "Vinkel(u, [3, 1])"],
            "α = π/4",
        ),
        (
            SurfaceKind::Plane,
            CasMode::Exact,
            false,
            &["u := [1, 2]", "Vinkel(2u, [2, -1])"],
            "α = π/2",
        ),
        (
            SurfaceKind::Plane,
            CasMode::Exact,
            false,
            &["u := [1, 2]", "v := [2, -1]", "Vinkel(u, v)"],
            "α = π/2",
        ),
        (
            SurfaceKind::Plane,
            CasMode::Numeric,
            false,
            &["u := [1, 2]", "Vinkel(u, [3, 1])"],
            "α ≈ 0.7853981634",
        ),
    ];
    for (surface, mode, degrees, rows, expected) in cases {
        assert_eq!(run_in(*surface, *mode, *degrees, rows), *expected, "{rows:?} {degrees}");
    }
}

/// Vinkelen med en navngitt vektor i radianmodus regnes på nytt når vektoren skrives om (E113).
#[test]
fn an_angle_with_a_named_vector_follows_a_rewritten_vector_in_radians() {
    let mut session = crate::common::ten_digits();
    let mut settings = session.settings();
    settings.angle_unit = setika_doc::AngleUnit::Radians;
    session.set_settings(settings);
    let answer = |s: &Session, row: usize| {
        to_value(&s.cas_rows()[row - 1]).unwrap()["output"]["text"].as_str().unwrap().to_owned()
    };
    for (i, text) in ["u := [1, 2]", "Vinkel(u, [2, -1])"].iter().enumerate() {
        assert!(matches!(session.cas_eval(i + 1, text, CasMode::Exact), CasResult::Ok { .. }));
    }
    assert_eq!(answer(&session, 2), "α = π/2");
    assert!(matches!(session.cas_eval(1, "u := [1, 0]", CasMode::Exact), CasResult::Ok { .. }));
    assert_eq!(answer(&session, 2), "α = atan(1/2)");
}
