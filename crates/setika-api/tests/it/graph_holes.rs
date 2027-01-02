//! D345: grafen har et hull (åpen ring) der uttrykket ikke er definert, men grensen finnes, også når
//! uttrykket når grafen gjennom et navn, en annen funksjon, `Hvis` eller en delt forskrift.
//! `(x - 1)/(x^2 - 1)` har hullet (1, 1/2) og en pol i -1.

use setika_api::{CasMode, DrawItem, Session, Viewport};

/// De åpne ringene i grafikkfeltet når radene er skrevet i CAS.
fn rings(rows: &[&str]) -> Vec<[f64; 2]> {
    let mut s = crate::common::ten_digits();
    for (i, text) in rows.iter().enumerate() {
        s.cas_eval(i + 1, text, CasMode::Exact);
    }
    drawn(&s)
}

fn drawn(s: &Session) -> Vec<[f64; 2]> {
    let view = Viewport {
        xmin: -4.0,
        xmax: 4.0,
        ymin: -4.0,
        ymax: 4.0,
        width_px: 800.0,
        height_px: 800.0,
    };
    let items = s.draw_list("graphics", &view).items;
    items
        .iter()
        .filter_map(|i| match i {
            DrawItem::Marker { pos, shape: setika_geo::PointStyle::Ring, .. } => Some(*pos),
            _ => None,
        })
        .collect()
}

fn same(found: &[[f64; 2]], want: &[[f64; 2]], what: &str) {
    let hit = |w: &[f64; 2]| {
        found.iter().any(|f| (f[0] - w[0]).abs() < 1e-9 && (f[1] - w[1]).abs() < 1e-9)
    };
    assert!(found.len() == want.len() && want.iter().all(hit), "{what}: {found:?} != {want:?}");
}

#[test]
fn a_hole_is_drawn_however_the_expression_reaches_the_graph() {
    let hole = [1.0, 0.5];
    for (rows, want) in [
        (vec!["f(x) := (x-1)/(x^2-1)"], vec![hole]),
        (vec!["f(x) = (x-1)/(x^2-1)"], vec![hole]),
        (vec!["y = (x-1)/(x^2-1)"], vec![hole]),
        (vec!["a := 1", "f(x) := (x-a)/(x^2-a)"], vec![hole]),
        (vec!["t(x) := x-1", "n(x) := x^2-1", "f(x) := t(x)/n(x)"], vec![hole]),
        (vec!["f(x) := Hvis(x < 2, (x-1)/(x^2-1), 9)"], vec![hole, [2.0, 1.0 / 3.0]]),
        (vec!["f(x) := (x-1)/(x^2-1), x < 2; 9, x >= 2"], vec![hole, [2.0, 1.0 / 3.0]]),
        (vec!["f(x) := (x-1)/(x^2-1), x < 2"], vec![hole, [2.0, 1.0 / 3.0]]),
    ] {
        same(&rings(&rows), &want, &format!("{rows:?}"));
    }
}

#[test]
fn a_function_of_a_function_with_a_hole_has_the_hole() {
    let f = "f(x) := (x-1)/(x^2-1)";
    for (g, want) in [
        ("g(x) := f(x)", [1.0, 0.5]),
        ("g(x) := 2f(x) + 1", [1.0, 2.0]),
        ("g(x) := f(x - 1)", [2.0, 0.5]),
        ("g(x) := f(x)^2", [1.0, 0.25]),
        ("y = 2f(x)", [1.0, 1.0]),
        ("g(x) := f'(x)", [1.0, -0.25]),
    ] {
        same(&rings(&[f, g]), &[[1.0, 0.5], want], g);
    }
    // Gjennom en delt forskrift følger endene av bitene med.
    for f in ["f(x) := Hvis(x < 2, (x-1)/(x^2-1), 9)", "f(x) := (x-1)/(x^2-1), x < 2; 9, x >= 2"] {
        let third = 1.0 / 3.0;
        let want = [[1.0, 0.5], [2.0, third], [1.0, 1.5], [2.0, third + 1.0]];
        same(&rings(&[f, "g(x) := f(x) + 1"]), &want, f);
    }
}

/// I grader nærmer `sin(x)/x` seg π/180 i 0, ikke 1.
#[test]
fn the_hole_lies_on_the_graph_in_degrees() {
    let mut s = crate::common::ten_digits();
    let mut settings = s.settings();
    settings.angle_unit = setika_doc::AngleUnit::Degrees;
    s.set_settings(settings);
    s.cas_eval(1, "f(x) := sin(x)/x", CasMode::Exact);
    same(&drawn(&s), &[[0.0, std::f64::consts::PI / 180.0]], "sin(x)/x");
}

/// #290: en kommando i definisjonen forkorter ikke bort kravet resten av den stiller.
#[test]
fn a_command_in_the_definition_does_not_hide_the_hole() {
    let (f, origin) = ("f(x) := x^2", [0.0, 0.0]);
    for (rows, want) in [
        (vec!["g(x) := x^2/x + Deriver(x^2)"], vec![origin]),
        (vec!["y = x^2/x + Deriver(x^2)"], vec![origin]),
        (vec!["g(x) := x^2/x + Deriver(x^2)", "h(x) := g(x) + 1"], vec![origin, [0.0, 1.0]]),
        (vec!["g(x) := Deriver(x^2)/x"], vec![[0.0, 2.0]]),
        (vec![f, "g(x) := f'(x)/x"], vec![[0.0, 2.0]]),
        (vec!["g(x) := Hvis(x < 2, x^2/x + Deriver(x^2), 1)"], vec![origin, [2.0, 6.0]]),
        (vec!["g(x) := x^2/x + Deriver(x^2), x < 2; 1, x >= 2"], vec![origin, [2.0, 6.0]]),
        // D345: kravet følger definisjonen også når kommandoen skriver om hele uttrykket.
        (vec!["g(x) := Forenkle(x^2/x)"], vec![origin]),
        (vec!["y = Forenkle(x^2/x)"], vec![origin]),
        (vec!["g(x) := Faktoriser(x^2/x)", "h(x) := g(x) + 1"], vec![origin, [0.0, 1.0]]),
        (vec!["g(x) := Numerisk(x^2/x)"], vec![origin]),
        (vec![f, "g(x) := Utvid(f(x)/x)"], vec![origin]),
        // Kravet til en derivert følger med i neste funksjon (#293).
        (vec!["g(x) := Deriver(x^3/x)", "h(x) := g(x) + 1"], vec![origin, [0.0, 1.0]]),
        // Delte forskrifter, bit for bit.
        (vec!["g(x) := Hvis(x > -3, Forenkle(x^2/x), 1)"], vec![origin, [-3.0, -3.0]]),
        (vec!["g(x) := Forenkle(Hvis(x > -3, x^2/x, 1))"], vec![origin, [-3.0, -3.0]]),
        (
            vec!["g(x) := Forenkle(x^2/x), x > -3; 1, x <= -3", "h(x) := g(x) + 1"],
            vec![origin, [-3.0, -3.0], [0.0, 1.0], [-3.0, -2.0]],
        ),
        // `$n` er svaret raden viser, uten skjulte krav, i grafen som i regning.
        (vec!["Forenkle(x^2/x)", "g(x) := $1"], vec![]),
        (vec!["x^2/x", "g(x) := $1"], vec![]),
    ] {
        same(&rings(&rows), &want, &format!("{rows:?}"));
    }
    let mut s = crate::common::ten_digits();
    let mut settings = s.settings();
    settings.angle_unit = setika_doc::AngleUnit::Degrees;
    s.set_settings(settings);
    s.cas_eval(1, "g(x) := x*sin(x)/x + Deriver(x^2)", CasMode::Exact);
    same(&drawn(&s), &[origin], "grader");
}

/// #290: `sqrt(x)^2` er bare definert for x ≥ 0, også ved siden av en kommando.
#[test]
fn a_command_in_the_definition_does_not_widen_the_graph() {
    let mut s = crate::common::ten_digits();
    s.cas_eval(1, "g(x) := sqrt(x)^2 + Deriver(x^2)", CasMode::Exact);
    let view = Viewport {
        xmin: -4.0,
        xmax: 4.0,
        ymin: -4.0,
        ymax: 4.0,
        width_px: 800.0,
        height_px: 800.0,
    };
    let drawn: Vec<[f64; 2]> = s
        .draw_list("graphics", &view)
        .items
        .into_iter()
        .filter_map(|i| match i {
            DrawItem::Polyline { points, object: Some(_), .. } => Some(points),
            _ => None,
        })
        .flatten()
        .collect();
    assert!(drawn.iter().any(|p| p[0] > 1.0), "{drawn:?}");
    assert!(drawn.iter().all(|p| p[0] >= 0.0), "{drawn:?}");
}
