//! Samme situasjon gir samme svar i alle geometrikommandoene: skrevet rett inn, med navn og med
//! `$n`, i planet og i rommet.

use serde_json::{Value, to_value};
use setika_api::{CasMode, CasResult, SurfaceKind};

/// Svaret på den siste av radene (skilt med `;;`): linjene som `tegn verdi`, feilkoden med `!`
/// foran, og merknaden i klammer.
fn answer(kind: SurfaceKind, rows: &str) -> String {
    let mut session = crate::common::ten_digits_on(kind);
    let mut settings = session.settings();
    settings.angle_unit = setika_doc::AngleUnit::Degrees;
    session.set_settings(settings);
    let mut last = Value::Null;
    for (i, text) in rows.split(";;").map(str::trim).enumerate() {
        last = match session.cas_eval(i + 1, text, CasMode::Exact) {
            CasResult::Ok { row } => to_value(row).unwrap(),
            CasResult::Error { error, .. } => return format!("!{}", error.code),
        };
    }
    if let Some(code) = last["error"]["code"].as_str() {
        return format!("!{code}");
    }
    let mut shown: Vec<String> = last["result"]
        .as_array()
        .unwrap()
        .iter()
        .map(|l| {
            let sign = match l["sign"].as_str().unwrap() {
                "equals" => "=",
                "approx" => "≈",
                "gives" => "→",
                other => other,
            };
            format!("{sign} {}", l["value"]["text"].as_str().unwrap())
        })
        .collect();
    if let Some(code) = last["note"]["code"].as_str() {
        shown.push(format!("[{code}]"));
    }
    shown.join(" | ")
}

fn check(kind: SurfaceKind, cases: &[(&str, &str)]) {
    let wrong: Vec<String> = cases
        .iter()
        .filter_map(|(rows, expected)| {
            let got = answer(kind, rows);
            (got != *expected).then(|| format!("{rows}\n    ventet: {expected}\n    fikk:   {got}"))
        })
        .collect();
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

fn plane(cases: &[(&str, &str)]) {
    check(SurfaceKind::Plane, cases);
}

fn space(cases: &[(&str, &str)]) {
    check(SurfaceKind::Space, cases);
}

/// Vinkelen av linjer, punkter og vektorer er i grader også når de kommer fra `$n` eller navn, og
/// når vinkelen står inne i et uttrykk.
#[test]
fn angles_of_references_and_names_are_in_degrees() {
    plane(&[
        ("y = x ;; y = 0 ;; Vinkel($1, $2)", "= 45°"),
        ("y = x ;; y = 0 ;; 2*Vinkel($1, $2)", "= 90°"),
        ("y = x ;; y = 0 ;; sin(Vinkel($1, $2))", "= sqrt(2)/2"),
        ("y = x ;; y = 0 ;; g = Vinkel($1, $2) ;; g + 10°", "= 55°"),
        ("[1, 1] ;; [1, 0] ;; sin(Vinkel($1, $2))", "= sqrt(2)/2"),
        ("(5, 0) ;; (0, 0) ;; (0, 2) ;; 3*sin(Vinkel($1, $2, $3))", "= 3"),
        ("l: y = x ;; m: y = 0 ;; Vinkel(l, m)", "→ α = 45°"),
    ]);
    space(&[
        ("u = (1, 0, 0) ;; v = (1, 1, 0) ;; Vinkel(u, v)", "= 45°"),
        ("u = (1, 0, 0) ;; v = (1, 1, 0) ;; cos(Vinkel(u, v))", "= sqrt(2)/2"),
        ("(1, 0, 0) ;; (1, 1, 0) ;; Vinkel($1, $2)", "= 45°"),
        ("p: x + y = 1 ;; q: x = 0 ;; Vinkel(p, q)", "→ α = 45°"),
        ("x + y = 1 ;; x = 0 ;; Vinkel($1, $2)", "= 45°"),
    ]);
}

/// Et mål av objekter eller `$n` foran `=` er en likning, ikke en funksjon med parametrene `$1` og
/// `A`; plassholderen for `$n` vises aldri.
#[test]
fn a_measure_before_the_equals_sign_is_an_equation() {
    plane(&[
        ("y = x ;; y = 0 ;; Vinkel($1, $2) = 45°", "!cas.equalsIsNotACheck"),
        ("y = x ;; y = 0 ;; Vinkel($1, $2) == 45°", "→ true"),
        ("(1, 1) ;; (4, 5) ;; Avstand($1, $2) = x", "→ 5 = x"),
        ("A = (1, 1) ;; B = (4, 5) ;; Avstand(A, B) = x", "→ l: 5 = x"),
        ("(1, 1) ;; f($1) := 3", "!parse.walrusLeft"),
        ("Areal(r) = r^2", "→ Areal(r) = r^2"),
    ]);
}

/// Rekkefølgen på argumentene har ingenting å si, heller ikke når linjen er loddrett.
#[test]
fn a_vertical_line_meets_a_graph_in_either_order() {
    plane(&[
        ("Skjæring(x = 2, x^2)", "→ A = (2, 4)"),
        ("Skjæring(x^2, x = 2)", "→ A = (2, 4)"),
        ("f(x) = 1/x ;; Skjæring(x = 2, f)", "→ A = (2, 1/2)"),
        ("x = 2 ;; x^2 ;; Skjæring($1, $2)", "→ A = (2, 4)"),
        ("Skjæring(Linje((2, 0), (2, 1)), x^2)", "→ A = (2, 4)"),
        ("Skjæring(x = -1, sqrt(x))", "!row.noCrossing"),
    ]);
}

/// En tangent og en sirkel som så vidt berører hverandre, har ett felles punkt, også når tallene
/// er avrundet; to nære punkter er fortsatt to.
#[test]
fn a_tangent_touches_once() {
    plane(&[
        ("Skjæring(x^2 + y^2 = 9, y = 3)", "→ A = (0, 3)"),
        ("Skjæring(Sirkel((1, 0), 3), y = 3)", "→ A = (1, 3)"),
        (
            "Skjæring(Sirkel((0, 0), 2), Sirkel((5, 0), 3), 1)",
            "→ A = (2, 0) | [cas.searchedPoints]",
        ),
        ("c = Sirkel((1, 0), 3) ;; l: x = 4 ;; Skjæring(c, l)", "→ A = (4, 0)"),
        (
            "Skjæring(Sirkel((0, 0), 2), y = 1.99999)",
            "→ A ≈ (-0.006324547415, 1.99999) | → B ≈ (0.006324547415, 1.99999)",
        ),
    ]);
}

/// Objekter som faller sammen, har felles punkter overalt. Det sier raden enten objektene har navn,
/// er skrevet rett inn eller kommer fra `$n`; objekter som ikke møtes, skjærer ikke hverandre.
#[test]
fn coinciding_objects_are_told_apart_from_objects_that_never_meet() {
    plane(&[
        ("Skjæring(Sirkel((0, 0), 3), Sirkel((0, 0), 3))", "[row.coincide]"),
        ("Skjæring(Sirkel((0, 0), 3), x^2 + y^2 = 9)", "[row.coincide]"),
        ("A = (1, 0) ;; Skjæring(Sirkel(A, 3), Sirkel(A, 3))", "[row.coincide]"),
        ("A = (1, 0) ;; Skjæring(Sirkel(A, 3), Sirkel(A, 1))", "[row.noCrossing]"),
        ("A = (1, 0) ;; Skjæring(Linje(A, (2, 0)), y = 1)", "[row.noCrossing]"),
        ("x^2 + y^2 = 9 ;; x^2 + y^2 = 9 ;; Skjæring($1, $2)", "[row.coincide]"),
    ]);
    space(&[
        ("Skjæring(Linje((0, 0, 0), (1, 2, 1)), Linje((2, 4, 2), (3, 6, 3)))", "[row.coincide]"),
        ("Skjæring(Plan(z = 0), z = 0)", "[row.coincide]"),
        ("Skjæring(z = 0, Linje((0, 0, 0), (1, 2, 0)))", "[row.coincide]"),
        ("x + y = 1 ;; 2x + 2y = 2 ;; Skjæring($1, $2)", "[row.coincide]"),
        ("Skjæring(z = 0, z = 1)", "[row.noCrossing]"),
    ]);
}
