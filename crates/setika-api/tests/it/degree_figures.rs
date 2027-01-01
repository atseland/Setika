//! Gradmodus der tallene i figurer og svar selv er vinkelfunksjoner: `sin(20)` i et hjørne er
//! sin 20°, både i figuren, i den eksakte formen raden viser, i desimaltallet under og i radene som
//! regner videre. Hvert svar måles mot tallet regnet ut her.

use crate::common::{put, ten_digits_on};
use setika_api::{CasMode, CasResult, Session, SurfaceKind};
use setika_doc::AngleUnit;

fn degrees(surface: SurfaceKind) -> Session {
    let mut s = ten_digits_on(surface);
    let mut settings = s.settings();
    settings.angle_unit = AngleUnit::Degrees;
    s.set_settings(settings);
    s
}

/// Linjene i svaret på `text`.
fn lines(s: &mut Session, text: &str) -> Vec<String> {
    let row = put(s, text);
    assert!(row.error.is_none(), "{text}: {:?}", row.error);
    row.result.iter().map(|l| l.value.text.clone()).collect()
}

/// Desimaltallet i svaret på `text`: den siste linjen.
fn number(s: &mut Session, text: &str) -> f64 {
    let lines = lines(s, text);
    let last = lines.last().unwrap_or_else(|| panic!("{text}: ikke noe svar"));
    let last = last.rsplit(['=', '≈']).next().unwrap_or(last).trim().trim_end_matches('°');
    last.parse().unwrap_or_else(|_| panic!("{text}: {lines:?}"))
}

fn sin(v: f64) -> f64 {
    v.to_radians().sin()
}

fn cos(v: f64) -> f64 {
    v.to_radians().cos()
}

/// Hver rad og tallet den skal gi, i samme økt.
fn check(surface: SurfaceKind, rows: &[(&str, Option<f64>)]) {
    let mut s = degrees(surface);
    for (text, want) in rows {
        let Some(want) = want else {
            lines(&mut s, text);
            continue;
        };
        let got = number(&mut s, text);
        assert!((got - want).abs() < 1e-7 * (1.0 + want.abs()), "{text}: {got}, ventet {want}");
    }
}

/// En vinkelfunksjon inni `asin`, `acos` eller `atan` er også i grader.
#[test]
fn an_inverse_of_a_trigonometric_number_is_in_degrees() {
    check(
        SurfaceKind::Plane,
        &[
            ("asin(3*sin(40)/5)", Some((3.0 * sin(40.0) / 5.0).asin().to_degrees())),
            ("atan(2*sin(50))", Some((2.0 * sin(50.0)).atan().to_degrees())),
            ("acos(cos(40)/3)", Some((cos(40.0) / 3.0).acos().to_degrees())),
            ("2*asin(sin(25)/3) + 1", Some(2.0 * (sin(25.0) / 3.0).asin().to_degrees() + 1.0)),
        ],
    );
}

#[test]
fn plane_figures_with_trigonometric_corners_have_one_size() {
    let side = (sin(13.0).powi(2) + cos(20.0).powi(2)).sqrt();
    check(
        SurfaceKind::Plane,
        &[
            ("A = (0, 0)", None),
            ("B = (sin(13), 0)", None),
            ("C = (0, cos(20))", None),
            ("s = Linjestykke(B, C)", Some(side)),
            ("s + 1", Some(side + 1.0)),
            ("Lengde($4)", Some(side)),
            ("T = Mangekant(A, B, C)", Some(sin(13.0) * cos(20.0) / 2.0)),
            ("T + 1", Some(sin(13.0) * cos(20.0) / 2.0 + 1.0)),
            ("Areal(T)", Some(sin(13.0) * cos(20.0) / 2.0)),
            ("Areal($7)", Some(sin(13.0) * cos(20.0) / 2.0)),
            ("Omkrets(T)", Some(sin(13.0) + cos(20.0) + side)),
            ("k = Sirkel(A, sin(13))", None),
            ("Areal(k)", Some(std::f64::consts::PI * sin(13.0).powi(2))),
            ("Areal($12)", Some(std::f64::consts::PI * sin(13.0).powi(2))),
            ("w = Vinkel(A, B, C)", Some((cos(20.0) / sin(13.0)).atan().to_degrees())),
            ("w + 1", Some((cos(20.0) / sin(13.0)).atan().to_degrees() + 1.0)),
            ("Avstand(A, Linje(B, C))", Some(sin(13.0) * cos(20.0) / side)),
        ],
    );
}

#[test]
fn solids_with_trigonometric_measures_have_one_size() {
    let volume = 2.0 * std::f64::consts::PI * sin(13.0).powi(2);
    check(
        SurfaceKind::Space,
        &[
            ("S = Sylinder((0, 0, 0), (0, 0, 2), sin(13))", Some(volume)),
            ("S + 1", Some(volume + 1.0)),
            ("Volum(S)", Some(volume)),
            ("Volum($1)", Some(volume)),
            ("K = Kule((0, 0, 0), sin(13))", None),
            ("Volum(K)", Some(4.0 * std::f64::consts::PI * sin(13.0).powi(3) / 3.0)),
        ],
    );
}

/// Linjer uten vektorer i kallet: vinkelen er i grader, også når den er et helt tall.
#[test]
fn the_angle_between_lines_is_in_degrees() {
    let between = sin(20.0).atan().to_degrees();
    check(
        SurfaceKind::Plane,
        &[
            ("l: y = x", None),
            ("m: y = 0", None),
            ("n: y = sin(20)*x", None),
            ("w = Vinkel(l, m)", Some(45.0)),
            ("w + 1", Some(46.0)),
            ("u = Vinkel(m, n)", Some(between)),
            ("u + 1", Some(between + 1.0)),
        ],
    );
}

/// Den eksakte formen leses i grader som resten av dokumentet: `sin(20)`, ikke `sin(π/9)`.
#[test]
fn exact_points_lines_and_surfaces_are_written_in_degrees() {
    let mut s = degrees(SurfaceKind::Plane);
    assert_eq!(lines(&mut s, "Skjæring(y = sin(20)*x, x = 2)")[0], "A = (2, 2*sin(20))");
    assert_eq!(lines(&mut s, "P = (sin(20), 0)")[0], "P = (sin(20), 0)");
    assert_eq!(lines(&mut s, "k = Sirkel((0, 0), sin(20))")[0], "x^2 + y^2 = sin(20)^2");
    assert!(lines(&mut s, "Tangent(P, k)")[0].ends_with(": x = sin(20)"));
    assert_eq!(lines(&mut s, "y(A) + 1")[0], "1 + 2*sin(20)");

    let mut s = degrees(SurfaceKind::Space);
    let sphere = &lines(&mut s, "K = Kule((0, 0, sin(20)), 2)")[0];
    assert_eq!(sphere, "x^2 + y^2 + (z - sin(20))^2 = 4");
    let plane = &lines(&mut s, "Plan((0, 0, sin(13)), (1, 0, 0), (0, 1, 0))")[0];
    assert!(plane.ends_with("sin(13)x + sin(13)y + z = sin(13)"), "{plane}");
    let line = &lines(&mut s, "l = Linje((sin(20), 0, 1), (0, cos(20), 0))")[0];
    assert_eq!(line, "l = (sin(20), 0, 1) + t·[-sin(20), cos(20), -1]");
}

/// En familie av løsninger har en vinkel som tall foran `k·360`, ikke en felles brøk med π i.
#[test]
fn a_family_with_a_trigonometric_number_has_a_readable_decimal_form() {
    let mut s = degrees(SurfaceKind::Plane);
    let first = (sin(20.0) / 2.0).asin().to_degrees();
    let CasResult::Ok { row, .. } = s.cas_eval(1, "Løs(sin(x) = sin(20)/2)", CasMode::Numeric)
    else {
        panic!("kunne ikke leses")
    };
    let decimal = &row.result[0].value.text;
    assert!(decimal.starts_with(&format!("x = {first:.6}")[..10]), "{decimal}");
    assert!(decimal.contains("° + k·360°"), "{decimal}");
}
