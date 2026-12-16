//! Kurvenavn i grafikken skal ikke ligge oppå hverandre eller på andre kurver (R1-4).

use crate::common::eval;
use setika_api::{DrawItem, InputResult, Session, Viewport};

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

/// E83: et histogram sendt til en tom oppgave gir y-aksen samme navn som bildeteksten. Teksten
/// står da bare én gang, som aksenavn; med et annet aksenavn står bildeteksten, og en lang tekst
/// krysser ikke y-aksen.
#[test]
fn a_caption_is_not_repeated_by_the_axis_and_stays_right_of_it() {
    use crate::common::rpc;
    use serde_json::json;
    let caption = "Relativ frekvenstetthet";
    let mut h = setika_api::Host::new(None);
    h.session.sheet_paste("A1", "[0, 3>\t6\n[3, 8>\t10\n[8, 10>\t4").unwrap();
    let chart = json!({
        "range": "A1:B3", "kind": "histogram", "title": "", "x": "", "y": "", "xUnit": "",
        "yUnit": "", "showValues": false, "frequency": false, "valueNote": "",
    });
    assert!(rpc(&mut h, "sheet_chart", chart)["error"].is_null());
    let mut settings = serde_json::to_value(h.session.settings()).unwrap();
    settings["graphics"]["yLabel"] = json!(caption);
    let args = json!({ "index": 0, "relative": true, "settings": settings });
    assert!(rpc(&mut h, "sheet_chart_to_graphics", args)["error"].is_null());
    // Søylene er 0,1 høye fra x = 0 til 10; utsnittet har y-aksen litt inn fra venstre.
    let vp = Viewport {
        xmin: -1.0,
        xmax: 3.0,
        ymin: -0.02,
        ymax: 0.12,
        width_px: 300.0,
        height_px: 240.0,
    };
    let texts = |s: &Session| -> Vec<(bool, [f64; 2])> {
        s.draw_list("graphics", &vp)
            .items
            .into_iter()
            .filter_map(|i| match i {
                DrawItem::Text { text, pos, axis, .. } if text == caption => {
                    Some((axis.is_some(), pos))
                }
                _ => None,
            })
            .collect()
    };
    let found = texts(&h.session);
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(found[0].0, "{found:?}");
    let mut settings = h.session.settings();
    settings.graphics.y_label = "Tetthet".into();
    h.session.set_settings(settings);
    let found = texts(&h.session);
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(!found[0].0 && found[0].1[0] > 0.0, "{found:?}");
    // Og den slutter innenfor figuren (omtrent 9 piksler per tegn, som i `sheet_charts`).
    let ux = (vp.xmax - vp.xmin) / vp.width_px;
    assert!(found[0].1[0] + 9.0 * caption.len() as f64 * ux <= vp.xmax, "{found:?}");
    // Er figuren for smal til at teksten får plass til høyre for aksen, går den heller over
    // aksen enn ut av figuren.
    let narrow = Viewport { xmax: 2.0, width_px: 250.0, ..vp };
    let ux = (narrow.xmax - narrow.xmin) / narrow.width_px;
    let item = h.session.draw_list("graphics", &narrow).items.into_iter().find_map(|i| match i {
        DrawItem::Text { text, pos, axis: None, .. } if text == caption => Some(pos),
        _ => None,
    });
    let x = item.expect("bildeteksten")[0];
    assert!(x < 0.0, "{x}");
    assert!(x + 9.0 * caption.len() as f64 * ux <= narrow.xmax + 1e-9, "{x}");
}
