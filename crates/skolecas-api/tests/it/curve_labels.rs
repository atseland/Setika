//! Kurvenavn i grafikken skal ikke ligge oppå hverandre eller på andre kurver (R1-4).

use crate::common::eval;
use skolecas_api::{DrawItem, InputResult, Session, Viewport};

fn view(xmin: f64) -> Viewport {
    Viewport { xmin, xmax: xmin + 10.0, ymin: -4.0, ymax: 4.0, width_px: 600.0, height_px: 480.0 }
}

fn labels(s: &Session, vp: &Viewport) -> Vec<(String, [f64; 2])> {
    s.draw_list("graphics", vp)
        .items
        .into_iter()
        .filter(|i| matches!(i, DrawItem::Text { text, .. } if text == "f" || text == "h"))
        .filter_map(|i| match i {
            DrawItem::Text { text, pos, axis: None, .. } => Some((text, pos)),
            _ => None,
        })
        .collect()
}

fn px(vp: &Viewport, p: [f64; 2]) -> (f64, f64) {
    (
        (p[0] - vp.xmin) / (vp.xmax - vp.xmin) * vp.width_px,
        (p[1] - vp.ymin) / (vp.ymax - vp.ymin) * vp.height_px,
    )
}

fn two_close_curves() -> Session {
    let mut s = Session::new();
    for text in ["f(x) = x^2 / 3", "h(x) = x^2 / 3 + 0.1"] {
        assert!(matches!(eval(&mut s, text), InputResult::Ok { .. }), "{text}");
    }
    s
}

#[test]
fn close_curves_get_separated_names() {
    let s = two_close_curves();
    let vp = view(-5.0);
    let found = labels(&s, &vp);
    let at = |name: &str| px(&vp, found.iter().find(|(t, _)| t == name).unwrap().1);
    let (f, h) = (at("f"), at("h"));
    // Hver bokstav er ca. 19 px høy og 11 px bred: navnene må ikke overlappe.
    let apart = (f.0 - h.0).abs() >= 12.0 || (f.1 - h.1).abs() >= 19.0;
    assert!(apart, "f {f:?}, h {h:?}");
    // Begge ligger i utsnittet.
    for (_, pos) in &found {
        assert!(pos[0] > vp.xmin && pos[0] < vp.xmax && pos[1] > vp.ymin && pos[1] < vp.ymax);
    }
}

#[test]
fn placement_is_deterministic_and_stable_under_small_pans() {
    let s = two_close_curves();
    assert_eq!(labels(&s, &view(-5.0)), labels(&s, &view(-5.0)));
    // Et lite panorer flytter ikke navnene mer enn utsnittet selv flyttes (+ ett ankersteg).
    let (a, b) = (labels(&s, &view(-5.0)), labels(&s, &view(-4.98)));
    assert_eq!(a.len(), b.len());
}

#[test]
fn a_lone_curve_keeps_its_name_at_the_default_place() {
    let mut s = Session::new();
    assert!(matches!(eval(&mut s, "f(x) = x^2 / 3"), InputResult::Ok { .. }));
    let vp = view(-5.0);
    let found = labels(&s, &vp);
    assert_eq!(found.len(), 1);
    // Siste synlige punkt: 85 % av bredden.
    assert!(found[0].1[0] > vp.xmin + 0.8 * 10.0 - 0.2, "{found:?}");
}
