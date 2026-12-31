//! #274: skjæring med kurver i rommet, og objekter som nesten tangerer hverandre. Hvor kurven treffer,
//! om punktet finnes, og om treffet er innenfor grensene, avgjøres med de eksakte tallene.

use crate::common::{code, put, put_at, session_on};
use setika_api::{CasRowDto, ResultSign, Session, SurfaceKind};

/// Det raden svarer: feilen, det første objektet med tegnet det vises med, eller notatet når det ikke
/// er noe svar.
fn told(row: &CasRowDto) -> String {
    if let Some(code) = code(row) {
        return code.to_owned();
    }
    let Some(line) = row.result.first() else {
        return row.note.as_ref().map(|n| n.code.clone()).unwrap_or_default();
    };
    let text = &line.value.text;
    if let Some((_, value)) = text.split_once(" ≈ ") {
        return format!("≈ {value}");
    }
    let sign = if matches!(line.sign, ResultSign::Approx) { "≈" } else { "=" };
    format!("{sign} {}", text.split_once(" = ").map_or(text.as_str(), |(_, value)| value))
}

fn space(rows: &[&str]) -> Session {
    let mut s = session_on(SurfaceKind::Space);
    for text in rows {
        put(&mut s, text);
    }
    s
}

/// Hver rad under `above`, i samme økt.
fn all(above: &[&str], rows: &[(&str, &str)]) {
    let mut s = space(above);
    for (text, expected) in rows {
        assert_eq!(told(&put(&mut s, text)), *expected, "{above:?} {text}");
    }
}

const NONE: &str = "row.noCrossing";
const CLOSE: &str = "space.crossingTooClose";

/// `t^2 = 1` har roten `t = -1`, men der finnes ikke `sqrt(t)`: punktet er ikke på kurven, og det
/// første treffet er `t = 1`.
#[test]
fn a_hit_needs_all_three_coordinates() {
    all(
        &["r(t) := (t, sqrt(t), t^2)", "s(u) := (u, 1, u^2)", "q(t) := (t, sqrt(-t), 1)"],
        &[
            ("Skjæring(r, z = 1)", "= (1, 1, 1)"),
            ("Skjæring(r, z = 1, 1)", "= (1, 1, 1)"),
            ("Skjæring(r, z = 1, 2)", NONE),
            ("Skjæring(r, z = 0)", "= (0, 0, 0)"),
            ("Skjæring(r, s)", "= (1, 1, 1)"),
            ("Skjæring(r, q)", NONE),
        ],
    );
    all(&["r(t) := (t, 1/(t+1), t^2)"], &[("Skjæring(r, z = 1)", "= (1, 1/2, 1)")]);
}

/// Berøring der flaten har tall uten endelig desimalform. Med desimaltall ligger kurven så vidt
/// utenfor, og svaret ble «skjærer ikke».
#[test]
fn a_curve_that_touches_an_exact_surface_is_found() {
    all(
        &["r(t) := (t, 0, 0)", "K := Kule((0, 1, 1), sqrt(2))"],
        &[
            ("Skjæring(r, Kule((0, 2, 3), sqrt(13)))", "= (0, 0, 0)"),
            ("Skjæring(r, K)", "= (0, 0, 0)"),
            ("Skjæring(K, r)", "= (0, 0, 0)"),
            ("Skjæring(r, Kule((0, 2, 3), sqrt(13) - 1/10^9))", NONE),
        ],
    );
    all(
        &["r(t) := (t, 0, (t - 1)^2 + 1/3)", "p := Plan(z = 1/3)", "A := (0, 0, 1/3)"],
        &[
            ("Skjæring(r, z = 1/3)", "= (1, 0, 1/3)"),
            ("Skjæring(r, p)", "= (1, 0, 1/3)"),
            ("Skjæring(r, Plan(A, Vektor(0, 0, 1)))", "= (1, 0, 1/3)"),
            ("Skjæring(r, Plan((0, 0, 1/3), (1, 0, 1/3), (0, 1, 1/3)))", "= (1, 0, 1/3)"),
            ("Skjæring(r, z = 1/3 - 1/10^9)", NONE),
        ],
    );
}

/// Grensene i mengden til kurven avgjøres eksakt, også når treffet ligger 10^-9 fra dem.
#[test]
fn a_hit_at_the_bound_is_decided_exactly() {
    all(
        &["r(t) := (t, 0, 0), t >= 0", "s(u) := (-1/10^9, u, 0)"],
        &[
            ("Skjæring(r, x = -1/10^9)", NONE),
            ("Skjæring(r, x = 0)", "= (0, 0, 0)"),
            ("Skjæring(r, x = 1/10^9)", "= (1/1000000000, 0, 0)"),
            ("Skjæring(r, s)", NONE),
        ],
    );
    all(
        &["r(t) := (t, 0, 0), t > 0"],
        &[("Skjæring(r, x = 0)", NONE), ("Skjæring(r, x = 1/10^9)", "= (1/1000000000, 0, 0)")],
    );
    all(
        &["r(t) := (t, 0, 0), 0 < t < 1"],
        &[
            ("Skjæring(r, x = 1)", NONE),
            ("Skjæring(r, x = 1 - 1/10^9)", "= (999999999/1000000000, 0, 0)"),
        ],
    );
    all(
        &["r(t) := (t, 0, 0), 0 <= t <= 1"],
        &[("Skjæring(r, x = 1)", "= (1, 0, 0)"), ("Skjæring(r, x = 1 + 1/10^9)", NONE)],
    );
}

/// Kula og planet ligger 10^-17 fra hverandre. Kontrollen gjaldt bare skjæringen skrevet for seg,
/// ikke inne i et annet kall.
#[test]
fn a_near_touch_is_refused_wherever_it_is_written() {
    let near = "Skjæring(Kule((0, 0, 0), 1), z = 1 + 1/10^17)";
    all(&[], &[(near, CLOSE), (&format!("Linje({near}, (0, 0, 0))"), CLOSE)]);
    all(&[], &[(&format!("Midtpunkt({near}, (0, 0, 0))"), CLOSE)]);
    all(
        &["K := Kule((0, 0, 0), 1)", "p := Plan(z = 1 + 1/10^17)"],
        &[("P := Skjæring(K, p)", CLOSE), ("Linje(Skjæring(K, p), (0, 0, 0))", CLOSE)],
    );
    // Den eksakte berøringen er et punkt, også inne i et annet kall.
    let touch = "Skjæring(Kule((0, 0, 0), 1), z = 1)";
    all(&[], &[(&format!("Avstand({touch}, (0, 0, 0))"), "= 1")]);
}

/// Svaret følger flaten når raden over endres, slettes og kommer tilbake.
#[test]
fn the_hit_follows_the_row_above() {
    let mut s = space(&["r(t) := (t, 0, 0)", "K := Kule((0, 1, 1), sqrt(2))", "Skjæring(r, K)"]);
    let mut at = |row: usize, text: &str| {
        put_at(&mut s, row, text);
        told(&put_at(&mut s, 3, "Skjæring(r, K)"))
    };
    assert_eq!(at(2, "K := Kule((0, 1, 1), 1)"), NONE);
    assert_eq!(at(2, "K := Kule((0, 0, 0), 1)"), "= (-1, 0, 0)");
    assert_eq!(at(1, "r(t) := (t, 0, 0), t > 0"), "= (1, 0, 0)");
    assert_eq!(at(2, "K := Kule((0, 1, 1), sqrt(2))"), NONE);
    assert_eq!(at(1, "r(t) := (t, 0, 0), t >= 0"), "= (0, 0, 0)");
}

/// En koordinat av kurven finnes bare der punktet finnes. I planet er `Løs(x(r(t)) = …)` veien til
/// skjæringen med en linje.
#[test]
fn a_coordinate_keeps_what_the_others_require() {
    let last = |rows: &[&str]| {
        let mut s = session_on(SurfaceKind::Plane);
        rows.iter().map(|text| told(&put(&mut s, text))).last().unwrap()
    };
    for curve in ["r(t) := [t^2, sqrt(t)]", "r(t) := (t^2, sqrt(t))"] {
        assert_eq!(last(&[curve, "Løs(x(r(t)) = 1)"]), "= 1", "{curve}");
        assert_eq!(last(&[curve, "Nullpunkt(x(r(t)) - 1)"]), "= 1", "{curve}");
        assert_eq!(last(&[curve, "x(r(t))"]), "= t^2, t >= 0", "{curve}");
        assert_eq!(last(&[curve, "x(r(2))"]), "= 4", "{curve}");
        assert_eq!(last(&[curve, "y(r(t))"]), "= sqrt(t)", "{curve}");
        assert_eq!(last(&[curve, "x(r(-1))"]), "cas.undefinedAt", "{curve}");
    }
    let free = "r(t) := [t^2, 2t]";
    assert_eq!(last(&[free, "x(r(t))"]), "= t^2");
}
