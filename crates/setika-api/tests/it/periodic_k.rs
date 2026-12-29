//! Periodiske løsninger med grenser på `k`, og trigonometriske likninger og ulikheter på intervall.
//! Svarene slik brukeren ser dem i en CAS-rad.

use setika_api::{CasMode, CasResult};

use crate::common::{run_rows, ten_digits};

#[test]
fn trigonometric_equations_on_an_interval_are_exact() {
    assert_eq!(run_rows(&["Løs(tan(x) = 0, 0 <= x <= 7)"]), "x = 0 ∨ x = π ∨ x = 2*π");
    // `tan` er ikke definert der `cos x = 0`; løsningene settes inn i intervallet.
    assert_eq!(
        run_rows(&["Løs(2 sin(x) = tan(x), 0 <= x <= 6)"]),
        "x = 0 ∨ x = π/3 ∨ x = π ∨ x = 5*π/3"
    );
    assert_eq!(run_rows(&["Løs(sin(x) = 1/2, 0 <= x <= 2π)"]), "x = π/6 ∨ x = 5*π/6");
}

#[test]
fn a_system_with_bounds_on_t_is_solved_on_the_interval_with_decimals_from_decimal_data() {
    assert_eq!(
        run_rows(&["Løs({63000 + 37000 sin(0.24t - 3) > 90000, t >= 0, t <= 24}; t)"]),
        "15.90802743 < t < 22.18194196"
    );
    // Uten desimaltall i oppgaven er svaret eksakt.
    assert_eq!(run_rows(&["Løs({sin(x) > 1/2, x >= 0, x <= 2π}; x)"]), "π/6 < x < 5*π/6");
}

#[test]
fn decimal_bounds_of_a_search_interval_make_the_answer_decimal() {
    // Brukerens valg 2026-12-07: grensene teller som desimaldata.
    assert_eq!(
        run_rows(&[
            "v(t) := -6 sin(360t - pi/2) + 54",
            "Løs(Integral(v(s); s, 0, t)/t = 54, 0.001 <= t <= 0.01; t)"
        ]),
        "t ≈ 0.00872664626"
    );
    assert_eq!(
        run_rows(&["Løs(sin(t) = 0, 3.1 <= t <= 6.6; t)"]),
        "t ≈ 3.141592654 ∨ t ≈ 6.283185307"
    );
    assert_eq!(run_rows(&["Løs(sin(t) = 0, 0 <= t <= 0.01; t)"]), "t = 0");
    // Heltallsgrenser gir eksakt svar.
    assert_eq!(run_rows(&["Løs(sin(t) = 0, 1 <= t <= 7; t)"]), "t = π ∨ t = 2*π");
}

#[test]
fn a_family_excludes_the_value_the_equation_is_undefined_in() {
    // `m = 0` gir en nevner null i den antideriverte, men er en løsning: integralet av
    // `sin(0·x) + 2` er 12.
    assert_eq!(run_rows(&["Løs(Integral(sin(m x) + 2; x, 0, 6) = 12; m)"]), "m = k·π/3 (k ∈ ℤ)");
    assert_eq!(run_rows(&["Integral(sin(0 x); x, 0, 1)"]), "0");
    assert_eq!(run_rows(&["Løs(sin(x)/x = 0)"]), "x = k·π (k ∈ ℤ, k ≠ 0)");
}

#[test]
fn a_one_sided_bound_limits_k_in_the_general_solution() {
    assert_eq!(run_rows(&["Løs(sin(x) = 0, x >= 0)"]), "x = k·π (k ∈ ℤ, k ≥ 0)");
    assert_eq!(run_rows(&["Løs({sin(x) = 0, x > 0}; x)"]), "x = k·π (k ∈ ℤ, k ≥ 1)");
    // Grensen langt fra null: `kπ ≥ 1000` gir `k ≥ 319`.
    assert_eq!(run_rows(&["Løs({sin(x) = 0, x >= 1000}; x)"]), "x = k·π (k ∈ ℤ, k ≥ 319)");
    assert_eq!(run_rows(&["f(x) := sin(x), x >= 0", "Løs(f(x) = 0)"]), "x = k·π (k ∈ ℤ, k ≥ 0)");
}

#[test]
fn zeros_and_extrema_of_a_periodic_function_have_a_general_form() {
    assert_eq!(run_rows(&["Nullpunkt(sin(x))"]), "x = k·π (k ∈ ℤ)");
    assert_eq!(
        run_rows(&["Ekstremalpunkt(sin(x))"]),
        "Toppunkt = (π/2 + k·2π, 1) ∨ Bunnpunkt = (3*π/2 + k·2π, -1) (k ∈ ℤ)"
    );
    assert_eq!(run_rows(&["Toppunkt(sin(x))"]), "(π/2 + k·2π, 1) (k ∈ ℤ)");
    assert_eq!(run_rows(&["Bunnpunkt(sin(x))"]), "(3*π/2 + k·2π, -1) (k ∈ ℤ)");
    // Med en halvåpen definisjonsmengde: grense på `k`.
    assert_eq!(run_rows(&["f(x) := sin(x), x >= 0", "Nullpunkt(f)"]), "x = k·π (k ∈ ℤ, k ≥ 0)");
    assert_eq!(
        run_rows(&["f(x) := sin(x), x >= 0", "Toppunkt(f)"]),
        "(π/2 + k·2π, 1) (k ∈ ℤ, k ≥ 0)"
    );
}

/// Linjene og merknaden til den siste raden, eller feilkoden.
fn answer(rows: &[&str], degrees: bool) -> (Vec<String>, Option<String>) {
    let mut s = ten_digits();
    let mut settings = s.settings();
    if degrees {
        settings.angle_unit = setika_doc::AngleUnit::Degrees;
    }
    s.set_settings(settings);
    let mut last = None;
    for (i, text) in rows.iter().enumerate() {
        let CasResult::Ok { row } = s.cas_eval(i + 1, text, CasMode::Exact) else {
            panic!("{text}: kunne ikke leses")
        };
        last = Some(row);
    }
    let row = last.unwrap();
    if let Some(e) = row.error {
        return (vec![format!("ERR {}", e.code)], None);
    }
    (row.result.iter().map(|l| l.value.text.clone()).collect(), row.note.map(|n| n.code))
}

/// #234: punktene søkes i definisjonsmengden, og er eksakte når motoren kjenner dem.
#[test]
fn points_in_a_domain_are_exact() {
    for (f, call, expected) in [
        (
            "f(x) := sin(x) + cos(3x), 0 <= x <= 2π",
            "Nullpunkt(f)",
            "A = (π/4, 0), B = (3*π/8, 0), C = (7*π/8, 0), D = (5*π/4, 0), E = (11*π/8, 0), F = (15*π/8, 0)",
        ),
        ("f(x) := sin(x)/x, -5 <= x <= 5", "Nullpunkt(f)", "A = (-π, 0), B = (π, 0)"),
        // Spissene.
        (
            "f(x) := abs(sin(x)), 0 <= x <= 2π",
            "Ekstremalpunkt(f)",
            "A = (π/2, 1), B = (π, 0), C = (3*π/2, 1)",
        ),
        (
            "f(x) := sqrt(1 + cos(x)), 0 <= x <= 10",
            "Ekstremalpunkt(f)",
            "A = (π, 0), B = (2*π, sqrt(2)), C = (3*π, 0)",
        ),
    ] {
        let (lines, note) = answer(&[f, call], false);
        let points: Vec<&String> = lines.iter().filter(|l| !l.starts_with('{')).collect();
        let points = points.iter().map(|p| p.as_str()).collect::<Vec<_>>().join(", ");
        assert_eq!((points.as_str(), note), (expected, None), "{f}, {call}");
    }
    // Ingen felles periode og ingen definisjonsmengde: raden sier hvor den legges.
    assert_eq!(run_rows(&["f(x) := x*sin(x)", "Ekstremalpunkt(f)"]), "ERR cas.veryManyPoints");
}

/// `Skjæring` med en definisjonsmengde på en av grafene: raden viste kallet med mengden bak, punktene
/// med ≈ og «uendelig mange», og et navn foran ble avvist.
#[test]
fn intersections_in_a_domain_are_exact_and_can_be_named() {
    let f = "f(x) := sin(x), 0 <= x <= 2π";
    let lines = |rows: &[&str]| answer(rows, false);
    let two = ["A = (π/4, sqrt(2)/2)", "B = (5*π/4, -sqrt(2)/2)"].map(str::to_owned).to_vec();
    assert_eq!(lines(&[f, "g(x) := cos(x)", "Skjæring(f, g)"]), (two, None));
    let named = ["S = (π/4, sqrt(2)/2)", "A = (5*π/4, -sqrt(2)/2)"].map(str::to_owned).to_vec();
    assert_eq!(lines(&[f, "g(x) := cos(x)", "S = Skjæring(f, g)"]), (named, None));
    // Begge mengdene gjelder.
    let one = vec!["A = (π/4, sqrt(2)/2)".to_owned()];
    assert_eq!(lines(&[f, "g(x) := cos(x), 0 <= x <= 2", "Skjæring(f, g)"]), (one, None));
    assert_eq!(run_rows(&[f, "g(x) := 3", "Skjæring(f, g)"]), "ERR row.noCrossing");
    // En mengde uten ende har fortsatt uendelig mange punkter.
    let (_, note) = lines(&["f(x) := sin(x), x >= 0", "g(x) := 1/2", "Skjæring(f, g)"]);
    assert_eq!(note.as_deref(), Some("cas.periodicPoints"));
    let degrees = ["f(x) := sin(x), 0 <= x <= 360", "g(x) := 1/2", "Skjæring(f, g)"];
    let two = ["A = (30, 1/2)", "B = (150, 1/2)"].map(str::to_owned).to_vec();
    assert_eq!(answer(&degrees, true), (two, None));
}

/// Med en definisjonsmengde på begge grafene ble differansen lest uten ender: `13π/4` manglet, og
/// raden sa det ikke.
#[test]
fn both_functions_may_have_a_domain() {
    let f = "f(x) := sin(x), 0 <= x <= 4π";
    let four = ["A = (π/4, sqrt(2)/2)", "B = (5*π/4, -sqrt(2)/2)"]
        .into_iter()
        .chain(["C = (9*π/4, sqrt(2)/2)", "D = (13*π/4, -sqrt(2)/2)"])
        .map(str::to_owned)
        .collect::<Vec<_>>();
    let g = "g(x) := cos(x), 0 <= x <= 4π";
    assert_eq!(answer(&[f, g, "Skjæring(f, g)"], false), (four, None));
    // Den strengeste enden gjelder.
    let rows = [f, "g(x) := cos(x), π <= x <= 6π", "h(x) := f(x) - g(x)", "Nullpunkt(h)"];
    let three = ["A = (5*π/4, 0)", "B = (9*π/4, 0)", "C = (13*π/4, 0)"];
    assert_eq!(answer(&rows, false), (three.map(str::to_owned).to_vec(), None));
}

/// Høyden i en tilnærmet rot er 0 bare når den ikke er større enn avrundingsfeilen. En liten høyde
/// ved siden av store verdier ble skrevet som 0.
#[test]
fn a_small_height_beside_large_values_is_kept() {
    for (f, height) in [("10^9*(sin(x) + sin(3x)) + 1", "1"), ("10^9*(sin(x) + sin(3x))", "0")] {
        let f = format!("f(x) := {f}, 1000 < x < 1002");
        let (lines, _) = answer(&[&f, "Bunnpunkt(f)"], false);
        assert!(lines.iter().any(|l| l.ends_with(&format!(", {height})"))), "{f}: {lines:?}");
    }
}

/// Grafikken lager høyst 50 punkter, og raden sier at lista ikke er hele svaret.
#[test]
fn a_list_of_points_that_is_cut_says_so() {
    let (lines, note) =
        answer(&["f(x) := sin(x), 0 <= x <= 400π", "g(x) := cos(x)", "Skjæring(f, g)"], false);
    assert_eq!((lines.len(), note.as_deref()), (50, Some("cas.searchedPoints")));
}

/// Perioden til en modell med mange desimaler er ett tall. Den sto som `1.7*10^-11*10^12`, og de
/// konstante leddene sto hver for seg.
#[test]
fn a_model_with_many_decimals_has_one_number_for_the_period() {
    assert_eq!(
        run_rows(&["Løs(sin(0.368982736451x + 0.03) = 0.2)"]),
        "x = 0.4644063363 + k·17.02839913 ∨ x = 7.887183993 + k·17.02839913 (k ∈ ℤ)"
    );
    assert_eq!(run_rows(&["2.5*10^(-7)*x/4"]), "6.25*10^-8*x");
}

/// Startverdien og perioden kan leses i begge vinkelenhetene, og av en rad som bruker svaret.
#[test]
fn an_offset_and_a_period_are_apart_in_both_angle_units() {
    let ask = |degrees: bool, rows: &[&str]| {
        let mut s = ten_digits();
        let mut settings = s.settings();
        if degrees {
            settings.angle_unit = setika_doc::AngleUnit::Degrees;
        }
        s.set_settings(settings);
        let mut shown = String::new();
        for (i, text) in rows.iter().enumerate() {
            match s.cas_eval(i + 1, text, CasMode::Exact) {
                CasResult::Ok { row } => shown = row.result[0].value.text.clone(),
                CasResult::Error { error, .. } => panic!("{text}: {}", error.code),
            }
        }
        shown
    };
    let split = "x = 6*asin(2/3)/π + k·12 ∨ x = 6 - 6*asin(2/3)/π + k·12 (k ∈ ℤ)";
    assert_eq!(ask(false, &["Løs(3*sin(pi/6*x) + 2 = 4)"]), split);
    assert_eq!(ask(false, &["Løs(3*sin(pi/6*x) + 2 = 4)", "$1"]), split);
    assert_eq!(
        ask(true, &["Løs(3*sin(pi/6*x) + 2 = 4)"]),
        "x = 6*asin(2/3)/π + k·2160/π ∨ x = 1080/π - 6*asin(2/3)/π + k·2160/π (k ∈ ℤ)"
    );
    // Perioden er ett desimaltall, ikke en lang brøk eller `67π/1000`.
    assert_eq!(
        ask(true, &["Løs(2*sin(0.52*x) + 3 = 4)"]),
        "x = 57.69230769° + k·692.3076923° ∨ x = 288.4615385° + k·692.3076923° (k ∈ ℤ)"
    );
    assert_eq!(
        ask(false, &["Løs(sin(30*x) = 0.3)"]),
        "x = 0.0101564218 + k·0.2094395102 ∨ x = 0.09456333332 + k·0.2094395102 (k ∈ ℤ)"
    );
}

/// Modellen i `RegSin` er regnet i radianer; i grader regnes tallene foran `x` om hver for seg, så
/// årstallene i forskyvningen ikke rundes bort.
#[test]
fn a_fitted_sine_in_degrees_keeps_its_shift() {
    let mut s = ten_digits();
    let mut settings = s.settings();
    settings.angle_unit = setika_doc::AngleUnit::Degrees;
    s.set_settings(settings);
    let mut ask = |row: usize, text: &str| match s.cas_eval(row, text, CasMode::Exact) {
        CasResult::Ok { row } => row.result[0].value.text.clone(),
        CasResult::Error { error, .. } => panic!("{text}: {}", error.code),
    };
    assert_eq!(
        ask(1, "RegSin({(2000,1),(2001,2),(2002,1),(2003,0),(2004,1)})"),
        "f(x) = sin(90*(x - 2000)) + 1"
    );
    assert_eq!(ask(2, "RegSin({(1,1),(2,2),(3,1),(4,0),(5,1)})"), "g(x) = sin(90*x - 90) + 1");
    // En vinkel eleven skriver selv, står som den er.
    assert_eq!(ask(3, "h(x) = sin(0.5*(x - 3))"), "h(x) = sin(0.5*(x - 3))");
}
