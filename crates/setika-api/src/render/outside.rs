//! Objekter eleven nettopp har laget, men som ikke har noen synlig del i utsnittet (#53, D385).
//! Grensesnittet sier hvilke objekter det følger med på; svaret regnes av det som faktisk er
//! tegnet, så beskjeden og bildet aldri er uenige.

use std::collections::BTreeSet;

use setika_geo::ObjectId;

use super::view_fit::{drawable, has_frame};
use crate::{DrawItem, DrawList, Session, Style, Viewport};

/// Et tegn i et tekstobjekt er aldri bredere enn dette (px). Tekstbredden er ikke kjent her, og en
/// tekst som kan være så vidt inne, regnes som synlig.
const WIDEST_CHAR_PX: f64 = 24.0;
/// Høyden et tekstobjekt kan ha over og under grunnlinjen (px), også med brøker.
const TEXT_HEIGHT_PX: f64 = 60.0;

impl Session {
    /// De av `watch` som `list` viser noe av innenfor utsnittet, og de som skulle vært synlige,
    /// men ikke er det. Skjulte, slettede og tomme objekter er i ingen av dem, og heller ikke de
    /// «Vis alt» ikke finner noe å ramme inn for: en knapp som ikke hjelper, er verre enn ingen.
    pub(crate) fn in_view(
        &self,
        list: &DrawList,
        vp: &Viewport,
        watch: &[u64],
    ) -> (Vec<u64>, Vec<u64>) {
        let Some(screen) = Screen::of(vp) else { return Default::default() };
        let c = &self.surface.construction;
        let hidden = self.step_hidden();
        let expected = |id: ObjectId| {
            !hidden.contains(&id)
                && !c.is_pending(id)
                && drawable(c, id)
                && c.get(id).is_some_and(|o| crate::flow::no_graph(c, o).is_none())
                && has_frame(c, &BTreeSet::from([id]))
        };
        let (inside, rest): (Vec<u64>, Vec<u64>) = watch.iter().partition(|&&id| {
            list.items.iter().any(|i| object_of(i) == Some(id) && screen.shows(i))
        });
        (inside, rest.into_iter().filter(|&id| expected(ObjectId(id))).collect())
    }
}

/// Objektet elementet viser. Sporet (`Dots`, `Ghost`) er der objektet har vært, ikke der det er.
fn object_of(item: &DrawItem) -> Option<u64> {
    match item {
        DrawItem::Polyline { object, .. }
        | DrawItem::Point { object, .. }
        | DrawItem::Polygon { object, .. }
        | DrawItem::Circle { object, .. }
        | DrawItem::Marker { object, .. }
        | DrawItem::Region { object, .. } => *object,
        DrawItem::TextBox { object, .. } | DrawItem::Slider { object, .. } => Some(*object),
        DrawItem::Text { .. }
        | DrawItem::Background { .. }
        | DrawItem::Dots { .. }
        | DrawItem::Ghost { .. } => None,
    }
}

/// Utsnittet i piksler, med verdenspunktet (`x`, `y`) i (`(x − xmin)·kx`, `(ymax − y)·ky`).
struct Screen {
    xmin: f64,
    ymax: f64,
    kx: f64,
    ky: f64,
    width: f64,
    height: f64,
}

impl Screen {
    fn of(vp: &Viewport) -> Option<Self> {
        let (kx, ky) = (vp.width_px / (vp.xmax - vp.xmin), vp.height_px / (vp.ymax - vp.ymin));
        (kx.is_finite() && ky.is_finite() && kx > 0.0 && ky > 0.0).then_some(Screen {
            xmin: vp.xmin,
            ymax: vp.ymax,
            kx,
            ky,
            width: vp.width_px,
            height: vp.height_px,
        })
    }

    fn px(&self, [x, y]: [f64; 2]) -> [f64; 2] {
        [(x - self.xmin) * self.kx, (self.ymax - y) * self.ky]
    }

    /// Er noe av elementet innenfor utsnittet? Så vidt inne er inne.
    fn shows(&self, item: &DrawItem) -> bool {
        match item {
            DrawItem::Polyline { points, style, .. } => self.stroke(points, style, false),
            DrawItem::Polygon { points, style, .. } => self.area(points, style),
            DrawItem::Region { rings, style, .. } => rings.iter().any(|r| self.area(r, style)),
            DrawItem::Circle { center, radius, style, .. } => self.circle(*center, *radius, style),
            DrawItem::Point { pos, style, .. } | DrawItem::Marker { pos, style, .. } => {
                let [x, y] = self.px(*pos);
                self.near(x, y, f64::from(style.point_size) / 2.0)
            }
            DrawItem::TextBox { pos, text, .. } => {
                let [x, y] = self.px(*pos);
                let width = text.chars().count() as f64 * WIDEST_CHAR_PX;
                (-width..=self.width).contains(&x)
                    && (-TEXT_HEIGHT_PX..=self.height + TEXT_HEIGHT_PX).contains(&y)
            }
            // Glideren står fast i feltet, og resten hører ikke til et objekt.
            _ => true,
        }
    }

    fn near(&self, x: f64, y: f64, reach: f64) -> bool {
        (-reach..=self.width + reach).contains(&x) && (-reach..=self.height + reach).contains(&y)
    }

    fn stroke(&self, points: &[[f64; 2]], style: &Style, closed: bool) -> bool {
        let reach = f64::from(style.width) / 2.0;
        let ends = if closed { points.first() } else { None };
        let mut path = points.iter().chain(ends).map(|p| self.px(*p));
        let Some(mut from) = path.next() else { return false };
        path.any(|to| {
            let hit = self.crosses(from, to, reach);
            from = to;
            hit
        })
    }

    /// Kanten krysser utsnittet, eller fyllet dekker det.
    fn area(&self, ring: &[[f64; 2]], style: &Style) -> bool {
        self.stroke(ring, style, true) || (style.fill_opacity > 0.0 && self.middle_is_inside(ring))
    }

    fn middle_is_inside(&self, ring: &[[f64; 2]]) -> bool {
        let (x, y) = (self.width / 2.0, self.height / 2.0);
        let mut inside = false;
        for (i, a) in ring.iter().enumerate() {
            let [ax, ay] = self.px(*a);
            let [bx, by] = self.px(ring[(i + 1) % ring.len()]);
            if (ay > y) != (by > y) && x < (bx - ax) * (y - ay) / (by - ay) + ax {
                inside = !inside;
            }
        }
        inside
    }

    /// Avstanden regnes i sirkelens egne enheter, så den også stemmer med ulik målestokk på aksene.
    fn circle(&self, [cx, cy]: [f64; 2], radius: f64, style: &Style) -> bool {
        // Utsnittet utvidet med halve streken, som er like bred i piksler langs begge aksene.
        let half = f64::from(style.width) / 2.0;
        let (rx, ry) = (half / self.kx, half / self.ky);
        let (x0, x1) = (self.xmin - rx, self.xmin + self.width / self.kx + rx);
        let (y0, y1) = (self.ymax - self.height / self.ky - ry, self.ymax + ry);
        let nearest = (cx.clamp(x0, x1) - cx).hypot(cy.clamp(y0, y1) - cy);
        let farthest =
            (x0 - cx).abs().max((x1 - cx).abs()).hypot((y0 - cy).abs().max((y1 - cy).abs()));
        nearest <= radius && (style.fill_opacity > 0.0 || farthest >= radius)
    }

    /// Går linjestykket gjennom utsnittet utvidet med `reach` (Liang–Barsky)?
    fn crosses(&self, a: [f64; 2], b: [f64; 2], reach: f64) -> bool {
        let (mut enter, mut leave) = (0.0_f64, 1.0_f64);
        for (from, to, size) in [(a[0], b[0], self.width), (a[1], b[1], self.height)] {
            let (low, high, step) = (-reach - from, size + reach - from, to - from);
            if !step.is_finite() {
                return false;
            }
            if step == 0.0 {
                if low > 0.0 || high < 0.0 {
                    return false;
                }
                continue;
            }
            let (t0, t1) = (low / step, high / step);
            enter = enter.max(t0.min(t1));
            leave = leave.min(t0.max(t1));
        }
        enter <= leave
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::test_support::eval;
    use crate::{GraphicsFrame, Host, InputResult};

    const VIEW: Viewport = Viewport {
        xmin: -10.0,
        xmax: 10.0,
        ymin: -8.0,
        ymax: 8.0,
        width_px: 1000.0,
        height_px: 800.0,
    };

    fn frame(host: &mut Host, view: &Viewport, ids: &[u64]) -> GraphicsFrame {
        let args = json!({ "view": "graphics", "viewport": view, "watch": ids });
        let answer = crate::rpc::call(host, "draw_list", args).unwrap();
        serde_json::from_value(answer).unwrap()
    }

    fn outside_in(host: &mut Host, view: &Viewport, ids: &[u64]) -> Vec<u64> {
        frame(host, view, ids).outside
    }

    /// Objektet `text` lager, sett i et tomt dokument, og dokumentet.
    fn made(text: &str) -> (Host, u64) {
        let mut host = Host::new(None);
        assert!(matches!(eval(&mut host.session, text), InputResult::Ok { .. }), "{text}");
        let id = host.session.surface.construction.objects().last().unwrap().id.0;
        (host, id)
    }

    /// Utsnittet «Vis alt» gir.
    fn fitted(host: &Host) -> Viewport {
        let b = host.session.view_fit(1000.0, 800.0, 1.0).expect("en ramme").bounds;
        Viewport { xmin: b.xmin, xmax: b.xmax, ymin: b.ymin, ymax: b.ymax, ..VIEW }
    }

    /// Er objektet `text` lager, utenfor (`Some(true)`), inne eller ingen av delene?
    fn is_outside(text: &str) -> Option<bool> {
        let (mut host, id) = made(text);
        let frame = frame(&mut host, &VIEW, &[id]);
        assert!(frame.inside.len() + frame.outside.len() <= 1, "{text}");
        frame.inside.first().or(frame.outside.first()).map(|_| frame.inside.is_empty())
    }

    #[test]
    fn objects_without_a_visible_part_are_outside() {
        for text in [
            "g(x) = 40x + 500",
            "y = 500",
            "x = 100",
            "f(x) = x^2 + 9",
            "A = (100, 0)",
            "(x-100)^2 + y^2 = 4",
            "x^2 + y^2 = 10000",
            "f(x) = x^2 + 300",
            "f(x) := x, 60 <= x <= 70",
            "f(x) := x, x > 60",
        ] {
            assert_eq!(is_outside(text), Some(true), "{text}");
        }
    }

    #[test]
    fn objects_that_just_reach_in_are_not_outside() {
        for text in [
            "f(x) = x^2 + 8",
            "f(x) = x^2 + 7.99",
            "y = 8",
            "x = -10",
            "A = (10, 8)",
            "(x-11)^2 + y^2 = 1",
            "f(x) = 1/x",
            "f(x) = 1/(x-9.9)",
            "x^2 + y^2 = 150",
            "y > x - 100",
        ] {
            assert_eq!(is_outside(text), Some(false), "{text}");
        }
    }

    /// Strekens bredde er i piksler: der en enhet er ti tusen ganger bredere enn høy, er
    /// streken ikke hundrevis av enheter bred.
    #[test]
    fn a_circle_far_away_is_outside_also_with_unequal_scales() {
        let (mut host, id) = made("Sirkel((100, 0), 2)");
        let view = Viewport { ymin: -80000.0, ymax: 80000.0, ..VIEW };
        assert_eq!(outside_in(&mut host, &view, &[id]), [id]);
    }

    #[test]
    fn objects_without_a_graph_are_neither() {
        assert_eq!(is_outside("f(x) = sqrt(-1-x^2)"), None);
        assert_eq!(is_outside("a = 500"), None);
    }

    #[test]
    fn hidden_deleted_and_unwatched_objects_are_not_outside() {
        let (mut host, id) = made("g(x) = 40x + 500");
        assert_eq!(outside_in(&mut host, &VIEW, &[]), Vec::<u64>::new());
        assert_eq!(outside_in(&mut host, &VIEW, &[id + 100]), Vec::<u64>::new());
        let patch = json!({ "ids": [id], "patch": { "visible": false } });
        crate::rpc::call(&mut host, "update_object", patch).unwrap();
        assert_eq!(outside_in(&mut host, &VIEW, &[id]), Vec::<u64>::new());
    }

    /// En ulikhet eller en kurve gitt ved en likning uten kjent form har ingen punkter å ramme inn,
    /// og kan like gjerne være tom som langt unna.
    #[test]
    fn what_show_all_cannot_frame_is_neither() {
        for text in ["y > 500", "x^3 + y^3 = 90000", "x^4 + y^4 = -1"] {
            assert_eq!(is_outside(text), None, "{text}");
        }
    }

    #[test]
    fn show_all_brings_it_in_next_to_other_objects() {
        for (near, far) in [
            ("f(x) = x^2", "g(x) = 40x + 5000"),
            ("f(x) = sin(x)", "g(x) = 500"),
            ("A = (1, 1)", "g(x) = sqrt(x - 100)"),
        ] {
            let (mut host, _) = made(near);
            assert!(matches!(eval(&mut host.session, far), InputResult::Ok { .. }), "{far}");
            let id = host.session.surface.construction.objects().last().unwrap().id.0;
            assert_eq!(outside_in(&mut host, &VIEW, &[id]), [id], "{far}");
            let view = fitted(&host);
            assert_eq!(frame(&mut host, &view, &[id]).inside, [id], "{far}");
        }
    }

    /// Knappen i beskjeden er «Vis alt»: den skal alltid få objektet inn.
    #[test]
    fn show_all_brings_the_object_in() {
        for text in
            ["g(x) = 40x + 500", "y = 500", "x = 100", "(x-100)^2 + y^2 = 4", "f(x) = x^2 + 300"]
        {
            let (mut host, id) = made(text);
            let view = fitted(&host);
            assert_eq!(frame(&mut host, &view, &[id]).inside, [id], "{text}");
        }
    }
}
