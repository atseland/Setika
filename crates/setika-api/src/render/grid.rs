//! Rutenett, akser og tallmerking.

use setika_doc::{GraphicsView, GridType};
use setika_expr::format::{nice_step, tick_text};

use crate::dto::AxisId;
use crate::render::svg::Margin;
use crate::{DrawItem, DrawList, Style, Viewport};

/// Delinger av hovedruten når finrutenettet vises.
const MINOR_PER_MAJOR: i64 = 5;
/// Flest sirkler i et polarnett.
const MAX_RINGS: i64 = 200;

/// Ønsket avstand mellom rutelinjene i piksler.
const TARGET_SPACING_PX: f64 = 80.0;
/// Større flater enn dette får ikke flere linjer.
const MAX_SIZE_PX: f64 = 16_384.0;
/// Utover dette har ikke `f64` presisjon nok til å skille merkene.
const MAX_INDEX: f64 = 1e12;

const FONT_PX: f32 = 12.0;
/// Avrundingsstøy over et pent steg som ikke gir det neste.
const STEP_TOLERANCE: f64 = 1e-9;
/// Flest runder med mindre steg på en smal flate.
const MAX_STEP_DOWN: usize = 16;

struct Ticks {
    step: f64,
    first: i64,
    last: i64,
}

impl Ticks {
    /// `None` når utsnittet er tomt, ugyldig eller for ekstremt til å merkes.
    fn new(min: f64, max: f64, size_px: f64) -> Option<Ticks> {
        let span = max - min;
        if !(span.is_finite() && span > 0.0 && size_px.is_finite() && size_px >= 1.0) {
            return None;
        }
        let mut step =
            nice_step(span * (TARGET_SPACING_PX / size_px.min(MAX_SIZE_PX)), STEP_TOLERANCE);
        // På en smal flate kan steget bli så stort at bare ett merke (ofte 0) ligger i utsnittet.
        // Da tas neste pene tall nedover (5, 2, 1, 0,5 …) til det er minst to (#191). Er steget
        // høyst halve utsnittet, er det alltid to. Et steg som har overflytt, merkes ikke, og
        // løkka har et tak (fra 80 ganger utsnittet til halvparten er under ti runder).
        if !step.is_finite() {
            return None;
        }
        let count = |step: f64| (max / step).floor() - (min / step).ceil() + 1.0;
        for _ in 0..MAX_STEP_DOWN {
            if step <= span / 2.0 || count(step) >= 2.0 {
                break;
            }
            step = nice_step(step / 2.5, STEP_TOLERANCE);
        }
        if !step.is_normal() || min.abs().max(max.abs()) / step > MAX_INDEX {
            return None;
        }
        Some(Ticks { step, first: (min / step).ceil() as i64, last: (max / step).floor() as i64 })
    }

    /// Indeks og verdi. Verdien regnes ut fra indeksen, så avrundingsfeil hoper seg ikke opp.
    fn values(&self) -> impl Iterator<Item = (i64, f64)> + '_ {
        (self.first..=self.last).map(|i| (i, i as f64 * self.step))
    }
}

/// Avstanden mellom hovedrutelinjene, vannrett og loddrett.
pub(crate) fn spacing(vp: &Viewport) -> [f64; 2] {
    [(vp.xmin, vp.xmax, vp.width_px), (vp.ymin, vp.ymax, vp.height_px)]
        .map(|(min, max, px)| Ticks::new(min, max, px).map_or(1.0, |t| t.step))
}

fn style(color: &str, width: f32) -> Style {
    Style { color: color.to_owned(), width, dash: None, fill_opacity: 0.0, point_size: FONT_PX }
}

fn line(from: [f64; 2], to: [f64; 2], style: Style) -> DrawItem {
    DrawItem::Polyline { points: vec![from, to], style, object: None }
}

/// Plassering som holder seg innenfor `[min + low, max - high]` når det er plass.
fn keep_inside(value: f64, min: f64, max: f64, low: f64, high: f64) -> f64 {
    value.min(max - high).max(min + low)
}

/// Kan utsnittet tegnes?
pub(crate) fn drawable(vp: &Viewport) -> bool {
    Ticks::new(vp.xmin, vp.xmax, vp.width_px).is_some()
        && Ticks::new(vp.ymin, vp.ymax, vp.height_px).is_some()
}

/// Rutenett, akser og tallmerker med standardvalgene.
#[cfg(test)]
pub(crate) fn grid(vp: &Viewport) -> DrawList {
    grid_with(vp, &GraphicsView::default())
}

/// Sirkler og stråler rundt origo.
fn polar(vp: &Viewport, step: f64, style: &Style, items: &mut Vec<DrawItem>) {
    let nearest =
        f64::hypot(vp.xmin.max(0.0) + (-vp.xmax).max(0.0), vp.ymin.max(0.0) + (-vp.ymax).max(0.0));
    let farthest = f64::hypot(vp.xmin.abs().max(vp.xmax.abs()), vp.ymin.abs().max(vp.ymax.abs()));
    let first = ((nearest / step).floor() as i64).max(1);
    let last = ((farthest / step).ceil() as i64).min(first.saturating_add(MAX_RINGS));
    for k in first..=last {
        let radius = k as f64 * step;
        items.push(DrawItem::Circle {
            center: [0.0, 0.0],
            radius,
            style: style.clone(),
            object: None,
        });
    }
    let reach = farthest + step;
    for k in 0..12 {
        let angle = f64::from(k) * std::f64::consts::PI / 6.0;
        items.push(line([0.0, 0.0], [reach * angle.cos(), reach * angle.sin()], style.clone()));
    }
}

/// Rutenett, akser og tallmerker for et utsnitt, etter visningens valg.
pub(crate) fn grid_with(vp: &Viewport, view: &GraphicsView) -> DrawList {
    let Viewport { xmin, xmax, ymin, ymax, width_px, height_px } = *vp;
    let (Some(xs), Some(ys)) =
        (Ticks::new(xmin, xmax, width_px), Ticks::new(ymin, ymax, height_px))
    else {
        return DrawList::default();
    };
    let mut items = Vec::new();
    if !view.background.is_empty() {
        items.push(DrawItem::Background { color: view.background.clone() });
    }

    let faint = style("--grid", 1.0);
    if view.grid_visible {
        if view.grid_type == GridType::Polar {
            polar(vp, xs.step.max(ys.step), &faint, &mut items);
        } else {
            if view.grid_type == GridType::MajorAndMinor {
                let fine = style("--grid-minor", 0.5);
                let between = |t: &Ticks| {
                    let step = t.step / MINOR_PER_MAJOR as f64;
                    let range = (t.first - 1) * MINOR_PER_MAJOR..=(t.last + 1) * MINOR_PER_MAJOR;
                    range.filter(|i| i % MINOR_PER_MAJOR != 0).map(move |i| i as f64 * step)
                };
                for x in between(&xs).filter(|x| (xmin..=xmax).contains(x)) {
                    items.push(line([x, ymin], [x, ymax], fine.clone()));
                }
                for y in between(&ys).filter(|y| (ymin..=ymax).contains(y)) {
                    items.push(line([xmin, y], [xmax, y], fine.clone()));
                }
            }
            for (_, x) in xs.values() {
                items.push(line([x, ymin], [x, ymax], faint.clone()));
            }
            for (_, y) in ys.values() {
                items.push(line([xmin, y], [xmax, y], faint.clone()));
            }
        }
    }
    if !view.axes_visible {
        return DrawList { items };
    }

    let axis = style("--axis", 1.5);
    let x_axis_visible = ymin <= 0.0 && 0.0 <= ymax;
    let y_axis_visible = xmin <= 0.0 && 0.0 <= xmax;
    if x_axis_visible {
        items.push(line([xmin, 0.0], [xmax, 0.0], axis.clone()));
    }
    if y_axis_visible {
        items.push(line([0.0, ymin], [0.0, ymax], axis));
    }

    // Verdensenheter per piksel.
    let ux = (xmax - xmin) / width_px;
    let uy = (ymax - ymin) / height_px;
    let ink = style("--axis-label", 1.0);
    let origin_visible = x_axis_visible && y_axis_visible;
    let mut text = |pos: [f64; 2], text: String| {
        items.push(DrawItem::Text { pos, text, style: ink.clone(), axis: None });
    };

    // Merkene følger aksen, men blir stående ved kanten når aksen er utenfor utsnittet.
    let row = keep_inside(-15.0 * uy, ymin, ymax, 4.0 * uy, 28.0 * uy);
    if view.numbers_visible {
        for (i, x) in xs.values() {
            if i != 0 || !origin_visible {
                text([x + 3.0 * ux, row], tick_text(x, xs.step));
            }
        }
        for (i, y) in ys.values() {
            if i != 0 || !origin_visible {
                let content = tick_text(y, ys.step);
                // Omtrentlig tekstbredde, så merket ikke havner utenfor høyre kant.
                let width = 8.0 * content.len() as f64 * ux;
                let column = keep_inside(5.0 * ux, xmin, xmax, 4.0 * ux, width);
                text([column, y + 3.0 * uy], content);
            }
        }
        if origin_visible {
            text([5.0 * ux, -15.0 * uy], "0".to_owned());
        }
    }
    // Aksenavnene står ytterst på aksene. Tomt navn betyr standardnavnet, så en akse har alltid
    // en boks eleven kan skrive i.
    let width = |t: &str| 8.0 * t.chars().count() as f64 * ux;
    let name = |chosen: &str, standard: &str| {
        Some(chosen.trim()).filter(|n| !n.is_empty()).unwrap_or(standard).to_owned()
    };
    let (x_name, y_name) = (name(&view.x_label, "x"), name(&view.y_label, "y"));
    let y = keep_inside(8.0 * uy, ymin, ymax, 4.0 * uy, 28.0 * uy);
    let x = keep_inside(8.0 * ux, xmin, xmax, 4.0 * ux, width(&y_name));
    let at = [xmax - width(&x_name) - 8.0 * ux, y];
    items.push(DrawItem::Text { pos: at, text: x_name, style: ink.clone(), axis: Some(AxisId::X) });
    let at = [x, ymax - 18.0 * uy];
    items.push(DrawItem::Text { pos: at, text: y_name, style: ink.clone(), axis: Some(AxisId::Y) });

    DrawList { items }
}

/// Høyden på et tall over grunnlinjen (hele skriftboksen, som nettleseren måler den, litt over
/// sifrenes topp) og under den (nedstreken i «y»), i piksler, med `FONT_PX`.
const ASCENT_PX: f64 = 12.0;
const DESCENT_PX: f64 = 3.0;
/// Bredden grid_with regner med per tegn i et aksenavn.
const CHAR_PX: f64 = 8.0;

/// Anslått bredde av et aksetall i `FONT_PX`, per tegn: sifrene i `system-ui` er rundt 7 px,
/// punktum og bindestrek mye smalere. Anslaget er litt romslig, så et tall aldri får for lite plass.
fn number_px(text: &str) -> f64 {
    text.chars()
        .map(|c| match c {
            '0'..='9' => 7.5,
            '.' | ',' | '·' => 3.5,
            '-' => 5.0,
            _ => CHAR_PX,
        })
        .sum()
}

/// Figuren i besvarelsen og PDF-en er et stillbilde (#108). Et aksetall skal vises helt og står
/// ved streken sin: stikker det ut over kanten, får figuren en marg som gir det plass
/// ([`Margin`]). Et tall som ville stått oppå et aksenavn, tas bort, men bare når aksen har et
/// annet tall igjen (0 i origo teller ikke). Er det eneste tallet på y-aksen, flyttes navnet til
/// venstre side av aksen i stedet (D386). `list` er det `grid_with` ga for `vp`, før objektene.
pub(crate) fn fit_numbers(list: &mut DrawList, vp: &Viewport) -> Margin {
    let (ux, uy) = ((vp.xmax - vp.xmin) / vp.width_px, (vp.ymax - vp.ymin) / vp.height_px);
    // [venstre, høyre, bunn, topp] i verdenskoordinater.
    let bounds = |pos: [f64; 2], width_px: f64, descent: f64| {
        [pos[0], pos[0] + width_px * ux, pos[1] - descent * uy, pos[1] + ASCENT_PX * uy]
    };
    let apart =
        |a: &[f64; 4], b: &[f64; 4]| a[1] <= b[0] || b[1] <= a[0] || a[3] <= b[2] || b[3] <= a[2];
    // Tallene på x-aksen står på samme rad som grid_with regner ut; 0 i origo står for seg.
    let row = keep_inside(-15.0 * uy, vp.ymin, vp.ymax, 4.0 * uy, 28.0 * uy);
    let origin = [5.0 * ux, -15.0 * uy];
    let near = |a: f64, b: f64| (a - b).abs() < uy * 1e-6;
    let axis_of = |pos: [f64; 2], text: &str| match () {
        () if text == "0"
            && near(pos[0] / ux * uy, origin[0] / ux * uy)
            && near(pos[1], origin[1]) =>
        {
            None
        }
        () if near(pos[1], row) => Some(AxisId::X),
        () => Some(AxisId::Y),
    };
    // Et tall på en strek innenfor utsnittet står, med marg om det trengs. Står streken i selve
    // kanten eller utenfor, står tallet bare om noe av det syntes i bildet uten marg (som ved
    // venstre og nedre kant, der tallet står innenfor); et tall helt utenfor syntes aldri og tas
    // bort, så en figur uten klipping blir som før. Streken står 3 px til venstre for tallet på
    // x-aksen og 3 px under det på y.
    list.items.retain(|item| {
        let DrawItem::Text { pos, text, axis: None, .. } = item else { return true };
        let on_line = match axis_of(*pos, text) {
            None => true,
            Some(AxisId::X) => {
                let x = pos[0] - 3.0 * ux;
                vp.xmin + ux * 1e-6 < x && x < vp.xmax - ux * 1e-6
            }
            Some(AxisId::Y) => {
                let y = pos[1] - 3.0 * uy;
                vp.ymin + uy * 1e-6 < y && y < vp.ymax - uy * 1e-6
            }
        };
        // I piksler fra øverste venstre hjørne.
        let (x, baseline) = ((pos[0] - vp.xmin) / ux, (vp.ymax - pos[1]) / uy);
        let seen = x < vp.width_px
            && x + number_px(text) > 0.0
            && baseline > 0.0
            && baseline - ASCENT_PX < vp.height_px;
        on_line || seen
    });
    let left = |wanted: AxisId| {
        list.items
            .iter()
            .filter(|item| {
                matches!(item, DrawItem::Text { pos, text, axis: None, .. }
                    if axis_of(*pos, text) == Some(wanted))
            })
            .count()
    };
    let mut count = [left(AxisId::X), left(AxisId::Y)];
    let name_box =
        |pos: [f64; 2], text: &str| bounds(pos, CHAR_PX * text.chars().count() as f64, DESCENT_PX);
    // Det eneste tallet på y-aksen skal stå: navnet går til den andre siden av aksen, med samme
    // avstand til den som på høyre side.
    let name_of = |wanted: AxisId| {
        list.items.iter().position(
            |item| matches!(item, DrawItem::Text { axis: Some(axis), .. } if *axis == wanted),
        )
    };
    let boxed = |i: usize| match &list.items[i] {
        DrawItem::Text { pos, text, .. } => name_box(*pos, text),
        _ => unreachable!("navnet er en tekst"),
    };
    let moved = name_of(AxisId::Y).filter(|_| count[1] == 1 && vp.xmin <= 0.0 && 0.0 <= vp.xmax);
    let moved = moved.and_then(|i| {
        let name = boxed(i);
        let number = list.items.iter().find_map(|item| match item {
            DrawItem::Text { pos, text, axis: None, .. }
                if axis_of(*pos, text) == Some(AxisId::Y) =>
            {
                Some(bounds(*pos, number_px(text), 0.0))
            }
            _ => None,
        })?;
        // Ved høyre kant står tallet alt til venstre for aksen; navnet går da forbi det.
        let x = number[0].min(0.0) - 8.0 * ux - (name[1] - name[0]);
        let there = [x, x + name[1] - name[0], name[2], name[3]];
        let free = name_of(AxisId::X).is_none_or(|x_name| apart(&boxed(x_name), &there));
        (!apart(&name, &number) && free).then_some((i, x))
    });
    if let Some((i, x)) = moved
        && let DrawItem::Text { pos, .. } = &mut list.items[i]
    {
        pos[0] = x;
    }
    let names: Vec<[f64; 4]> = list
        .items
        .iter()
        .filter_map(|item| match item {
            DrawItem::Text { pos, text, axis: Some(_), .. } => Some(name_box(*pos, text)),
            _ => None,
        })
        .collect();
    list.items.retain(|item| {
        let DrawItem::Text { pos, text, axis: None, .. } = item else { return true };
        let b = bounds(*pos, number_px(text), 0.0);
        if names.iter().all(|name| apart(name, &b)) {
            return true;
        }
        let Some(axis) = axis_of(*pos, text) else { return true };
        let n = &mut count[usize::from(axis == AxisId::Y)];
        if *n > 1 {
            *n -= 1;
            false
        } else {
            true
        }
    });
    let mut margin = Margin::default();
    for item in &list.items {
        let DrawItem::Text { pos, text, axis: None, .. } = item else { continue };
        // I piksler fra øverste venstre hjørne.
        let (x, baseline) = ((pos[0] - vp.xmin) / ux, (vp.ymax - pos[1]) / uy);
        margin.left = margin.left.max(-x);
        margin.right = margin.right.max(x + number_px(text) - vp.width_px);
        margin.top = margin.top.max(ASCENT_PX - baseline);
        margin.bottom = margin.bottom.max(baseline - vp.height_px);
    }
    // Står y-aksen nær venstre kant, får navnet som ble flyttet, plass i margen.
    if let Some((_, x)) = moved {
        margin.left = margin.left.max((vp.xmin - x) / ux + 4.0);
    }
    margin.ceiled()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn viewport(xmin: f64, xmax: f64, ymin: f64, ymax: f64) -> Viewport {
        Viewport { xmin, xmax, ymin, ymax, width_px: 800.0, height_px: 600.0 }
    }

    fn texts(list: &DrawList) -> Vec<&str> {
        list.items
            .iter()
            .filter_map(|i| match i {
                DrawItem::Text { text, .. } => Some(text.as_str()),
                _ => None,
            })
            .collect()
    }

    /// Et smalt utsnitt der det pene steget bare treffer 0, får neste pene tall nedover, så aksene
    /// har tall og rutenettet linjer: figuren i besvarelsen (340 px) over −4,8 til 4,8 (#191).
    #[test]
    fn a_narrow_view_gets_a_smaller_step_instead_of_only_zero() {
        let values = |min: f64, max: f64, px: f64| -> Vec<f64> {
            Ticks::new(min, max, px).unwrap().values().map(|(_, v)| v).collect()
        };
        assert_eq!(values(-4.8, 4.8, 340.0), [-4.0, -2.0, 0.0, 2.0, 4.0]);
        // Uten 0 i utsnittet, og med begge fortegn.
        assert_eq!(values(0.1, 9.7, 340.0), [2.0, 4.0, 6.0, 8.0]);
        assert_eq!(values(-9.7, -0.1, 340.0), [-8.0, -6.0, -4.0, -2.0]);
        // Gir steget alt minst to merker, beholdes det.
        assert_eq!(values(-5.2, 5.2, 340.0), [-5.0, 0.0, 5.0]);
        assert_eq!(values(-0.1, 5.1, 120.0), [0.0, 5.0]);
        // Svært smale flater og utsnitt får også minst to merker.
        for (min, max, px) in [(-4.8, 4.8, 20.0), (-0.48, 0.48, 1.0), (1e-9, 3e-9, 50.0)] {
            assert!(values(min, max, px).len() >= 2, "{min}..{max} på {px} px");
        }
        // Tomme og ugyldige utsnitt gir ingen merker, uten å henge.
        assert!(Ticks::new(1.0, 1.0, 340.0).is_none());
        assert!(Ticks::new(f64::NAN, 1.0, 340.0).is_none());
        assert!(Ticks::new(0.0, 1.0, f64::NAN).is_none());
    }

    #[test]
    fn extreme_views_give_no_marks_or_at_least_two_without_hanging() {
        // Steget før løkka kan overflyte til uendelig; da må `new` gi `None`, ikke henge.
        let cases = [
            (0.0, 1e308, 20.0),
            (-1e308, 0.0, 1.0),
            (1e307, 1e308, 1.0),
            (-1e308, 1e308, 340.0),
            (1e-300, 2e-300, 1.0),
            (-1e-300, 0.0, 20.0),
            (0.0, 5e-324, 1.0),
            (f64::NEG_INFINITY, 0.0, 340.0),
            (0.0, f64::INFINITY, 340.0),
            (-4.8, 4.8, f64::INFINITY),
        ];
        for (min, max, px) in cases {
            if let Some(t) = Ticks::new(min, max, px) {
                assert!(t.step.is_normal(), "{min}..{max} på {px} px");
                assert!(t.last - t.first >= 1, "{min}..{max} på {px} px");
            }
        }
    }

    #[test]
    fn steps_are_one_two_five() {
        let cases = [
            (1.0, 1.0),
            (1.1, 2.0),
            (2.0, 2.0),
            (3.0, 5.0),
            (7.0, 10.0),
            (0.03, 0.05),
            (0.1, 0.1),
            (1234.0, 2000.0),
        ];
        for (raw, expected) in cases {
            assert!((nice_step(raw, STEP_TOLERANCE) / expected - 1.0).abs() < 1e-12, "{raw}");
        }
    }

    #[test]
    fn labels_have_no_rounding_noise() {
        assert_eq!(tick_text(3.0 * 0.1, 0.1), "0.3");
        assert_eq!(tick_text(-1.5, 0.5), "-1.5");
        assert_eq!(tick_text(20.0, 10.0), "20");
        assert_eq!(tick_text(3.0 * 1e-7, 1e-7), "3·10^-7");
        assert_eq!(tick_text(2_500_000.0, 500_000.0), "2.5·10^6");
        assert_eq!(tick_text(1_000_000.0, 1.0), "1·10^6");
        assert_eq!(tick_text(1_000_001.0, 1.0), "1.000001·10^6");
    }

    #[test]
    fn standard_view() {
        let list = grid(&viewport(-4.0, 4.0, -3.0, 3.0));
        // 9 loddrette og 7 vannrette rutelinjer pluss to akser.
        let lines = list.items.iter().filter(|i| matches!(i, DrawItem::Polyline { .. })).count();
        assert_eq!(lines, 18);
        let texts = texts(&list);
        // Tallmerkene og «0», pluss aksenavnene x og y.
        assert_eq!(texts.len(), 8 + 6 + 1 + 2);
        assert_eq!(texts.iter().filter(|t| **t == "0").count(), 1);
        assert!(texts.contains(&"-4") && texts.contains(&"3"));
    }

    /// Tallene `grid_with` gir uten aksenavnene.
    fn numbers(list: &DrawList) -> Vec<&str> {
        list.items
            .iter()
            .filter_map(|i| match i {
                DrawItem::Text { text, axis: None, .. } => Some(text.as_str()),
                _ => None,
            })
            .collect()
    }

    fn figure(xmin: f64, xmax: f64, ymin: f64, ymax: f64) -> Viewport {
        Viewport { xmin, xmax, ymin, ymax, width_px: 340.0, height_px: 255.0 }
    }

    /// #108: figuren 340 × 255 med y fra −5.5 til 5.03; tallet 5 står 1 px under kanten og ville
    /// blitt klippet. Det står ved streken sin, og figuren får marg over så det vises helt.
    #[test]
    fn a_number_at_the_top_edge_gets_a_margin_and_stays() {
        let vp = figure(-3.5, 3.5, -5.5, 5.03);
        let mut list = grid(&vp);
        let before = list.clone();
        let margin = fit_numbers(&mut list, &vp);
        assert_eq!(list, before, "ingenting tas bort eller flyttes");
        assert!(margin.top >= 9.0, "{margin:?}");
        assert_eq!((margin.left, margin.right, margin.bottom), (0.0, 0.0, 0.0), "{margin:?}");
        assert_eq!(axis_names(&list).len(), 2, "aksenavnene står");
    }

    /// Fra reviewen (F1): y fra −1.6 til 5.05 har bare tallet 5 på y-aksen. Det står.
    #[test]
    fn the_only_number_on_an_axis_stays_at_the_edge() {
        let vp = figure(-3.5, 3.5, -1.6, 5.05);
        let mut list = grid(&vp);
        assert_eq!(numbers(&list).iter().filter(|t| **t == "5").count(), 1, "{:?}", numbers(&list));
        let margin = fit_numbers(&mut list, &vp);
        assert!(numbers(&list).contains(&"5"), "{:?}", numbers(&list));
        assert!(margin.top > 0.0, "{margin:?}");
    }

    /// Et tall som ville stått oppå «y», tas bort når aksen har et annet tall igjen; ellers står
    /// det. Et tall lenger ned står uansett.
    #[test]
    fn a_number_under_the_axis_name_goes_only_when_the_axis_keeps_another() {
        // y fra −5.5 til 5.9: streken for 5 står 20 px under kanten, så tallet står ved «y»; −5
        // er igjen.
        let vp = figure(-3.5, 3.5, -5.5, 5.9);
        let mut list = grid(&vp);
        assert!(numbers(&list).contains(&"5"));
        fit_numbers(&mut list, &vp);
        let shown = numbers(&list);
        assert!(!shown.contains(&"5") && shown.contains(&"-5"), "{shown:?}");
        // Med y fra −1.6 til 5.56 er 5 eneste tall på aksen (0 i origo teller ikke), og det står.
        let vp = figure(-3.5, 3.5, -1.6, 5.56);
        let mut list = grid(&vp);
        assert_eq!(numbers(&list), ["-2", "2", "5", "0"], "y-aksen har bare 5");
        let margin = fit_numbers(&mut list, &vp);
        assert!(numbers(&list).contains(&"5"), "{:?}", numbers(&list));
        // «y» går til venstre side av aksen (D386), uten marg: der er det plass.
        assert!(y_name(&list) < -8.0 * 7.0 / 340.0, "{}", y_name(&list));
        assert_eq!(margin, Margin::default());
        // y fra −5.5 til 7: 5 står 41 px under kanten, under «y».
        let vp = figure(-3.5, 3.5, -5.5, 7.0);
        let mut list = grid(&vp);
        let before = y_name(&list);
        fit_numbers(&mut list, &vp);
        assert!(numbers(&list).contains(&"5"), "{:?}", numbers(&list));
        assert_eq!(y_name(&list), before, "uten kollisjon står navnet");
    }

    /// Venstre kant av navnet på y-aksen.
    fn y_name(list: &DrawList) -> f64 {
        list.items
            .iter()
            .find_map(|i| match i {
                DrawItem::Text { pos, axis: Some(AxisId::Y), .. } => Some(pos[0]),
                _ => None,
            })
            .unwrap()
    }

    /// D386: navnet som flyttes, står helt i figuren og ikke oppå noe tall, uansett hvor y-aksen
    /// står, hvor langt navnet er og hvor tallet står under kanten.
    #[test]
    fn a_moved_axis_name_never_covers_a_number_or_leaves_the_figure() {
        for name in ["", "Høyde (m)"] {
            let view = GraphicsView { y_label: name.into(), ..GraphicsView::default() };
            for step in 0..=60 {
                let xmin = -7.0 + 0.1166 * f64::from(step);
                for top in 1..40 {
                    // Streken for 5 står `top` px under kanten.
                    let vp = figure(xmin, xmin + 7.0, -1.6, 5.0 + f64::from(top) * 6.6 / 255.0);
                    let mut list = grid_with(&vp, &view);
                    let fives = |list: &DrawList| {
                        list.items
                            .iter()
                            .filter(|item| matches!(item, DrawItem::Text { pos, text, axis: None, .. } if text == "5" && pos[1] > 4.9))
                            .count()
                    };
                    let margin = fit_numbers(&mut list, &vp);
                    let ux = 7.0 / 340.0;
                    let uy = (vp.ymax - vp.ymin) / 255.0;
                    let left = y_name(&list);
                    let width = if name.is_empty() { 8.0 } else { 72.0 } * ux;
                    assert!(left >= vp.xmin - margin.left * ux, "{xmin} {top}: {margin:?}");
                    let y = vp.ymax - 18.0 * uy;
                    let covered = list.items.iter().any(|item| match item {
                        DrawItem::Text { pos, text, axis: None, .. } => {
                            pos[0] < left + width
                                && left < pos[0] + number_px(text) * ux
                                && pos[1] < y + 12.0 * uy
                                && y - 3.0 * uy < pos[1] + 12.0 * uy
                        }
                        _ => false,
                    });
                    assert!(!covered, "«{name}» {xmin} {top}: {:?}", numbers(&list));
                    assert_eq!(fives(&list), 1, "{xmin} {top}");
                }
            }
        }
    }

    /// Ved høyre kant gjelder det samme for tallene på x-aksen.
    #[test]
    fn a_number_at_the_right_edge_gets_a_margin_and_stays() {
        let vp = figure(-7.0, 5.1, -2.2, 2.6);
        let mut list = grid(&vp);
        assert!(numbers(&list).contains(&"5"));
        let margin = fit_numbers(&mut list, &vp);
        assert!(numbers(&list).contains(&"5"), "{:?}", numbers(&list));
        assert!(margin.right > 0.0, "{margin:?}");
    }

    /// Fra reviewen (F2): `-0.02` har 34 px til høyre kant og får plass; det står, uten marg.
    #[test]
    fn a_negative_decimal_that_fits_stays_without_a_margin() {
        let vp = figure(-0.0645, -0.0145, -1.0, 1.0);
        let mut list = grid(&vp);
        assert!(numbers(&list).contains(&"-0.02"), "{:?}", numbers(&list));
        let margin = fit_numbers(&mut list, &vp);
        assert!(numbers(&list).contains(&"-0.02"), "{:?}", numbers(&list));
        assert_eq!(margin.right, 0.0, "{margin:?}");
    }

    /// Fra kontrollen (F1): et tall på en strek i kanten står når det syntes i bildet. Ved
    /// venstre og nedre kant står det innenfor; ved øvre og høyre kant står det helt utenfor og
    /// syntes ikke, som før.
    #[test]
    fn a_number_on_a_line_at_the_edge_stays_when_it_shows() {
        // Nedre kant: y fra −5 til 1.6, −5 er eneste y-tall utenom 0.
        let vp = figure(-3.5, 3.5, -5.0, 1.6);
        let mut list = grid(&vp);
        assert!(numbers(&list).contains(&"-5"), "{:?}", numbers(&list));
        let margin = fit_numbers(&mut list, &vp);
        assert!(numbers(&list).contains(&"-5"), "{:?}", numbers(&list));
        assert_eq!(margin, Margin::default());
        // Venstre kant: x fra −10 til 4.
        let vp = figure(-10.0, 4.0, -3.0, 3.0);
        let mut list = grid(&vp);
        assert!(numbers(&list).contains(&"-10"), "{:?}", numbers(&list));
        fit_numbers(&mut list, &vp);
        assert!(numbers(&list).contains(&"-10"), "{:?}", numbers(&list));
        // Øvre og høyre kant: tallet står helt utenfor bildet og tas bort, uten marg.
        for (vp, edge) in
            [(figure(-3.5, 3.5, -1.6, 5.0), "5"), (figure(-4.0, 10.0, -3.0, 3.0), "10")]
        {
            let mut list = grid(&vp);
            assert!(numbers(&list).contains(&edge), "{:?}", numbers(&list));
            let margin = fit_numbers(&mut list, &vp);
            assert!(!numbers(&list).contains(&edge), "{:?}", numbers(&list));
            assert_eq!(margin, Margin::default(), "{edge}");
        }
    }

    /// En figur der alle tall har plass, blir som før: ingen marg og samme SVG.
    #[test]
    fn a_figure_where_every_number_fits_is_unchanged() {
        let vp = figure(-9.0, 9.0, -7.0, 7.0);
        let mut list = grid(&vp);
        let before = list.clone();
        let margin = fit_numbers(&mut list, &vp);
        assert_eq!(margin, Margin::default());
        assert_eq!(list, before);
        let plain = crate::render::svg::render(&list, &vp, 1.0, false);
        assert_eq!(
            crate::render::svg::render_framed(&list, &vp, 1.0, false, margin, list.items.len()),
            plain
        );
        assert!(plain.contains(r#"viewBox="0 0 340 255""#), "{plain}");
    }

    /// Margen utvider viewBoxen og holder bildet på 340 × 255 med lik målestokk i begge retninger.
    #[test]
    fn a_margin_widens_the_view_box_and_keeps_the_size() {
        let vp = figure(-3.5, 3.5, -5.5, 5.03);
        let mut list = grid(&vp);
        let margin = fit_numbers(&mut list, &vp);
        let svg =
            crate::render::svg::render_framed(&list, &vp, 1.0, false, margin, list.items.len());
        assert!(svg.contains(r#"width="340" height="255""#), "{svg}");
        let view_box: Vec<f64> = svg
            .split(r#"viewBox=""#)
            .nth(1)
            .unwrap()
            .split('"')
            .next()
            .unwrap()
            .split(' ')
            .map(|v| v.parse().unwrap())
            .collect();
        assert!(view_box[1] <= -margin.top / 2.0 && view_box[0] < 0.0, "{view_box:?}");
        assert!((view_box[2] / view_box[3] - 340.0 / 255.0).abs() < 1e-3, "{view_box:?}");
        assert!(svg.contains(r#"<rect x="-"#), "bakgrunnen dekker margen: {svg}");
    }

    /// D386: står y-aksen 7 px fra venstre kant, står det flyttede navnet i margen, utenfor det
    /// indre bildet som klippes.
    #[test]
    fn a_moved_axis_name_shows_in_the_margin() {
        let vp = figure(-0.15, 6.85, -1.6, 5.56);
        let mut list = grid(&vp);
        let margin = fit_numbers(&mut list, &vp);
        assert!(margin.left > 0.0, "{margin:?}");
        let svg =
            crate::render::svg::render_framed(&list, &vp, 1.0, false, margin, list.items.len());
        let before = &svg[..svg.find(">y</text>").expect("navnet er med")];
        let open = before.matches("<svg").count() - before.matches("</svg>").count();
        assert_eq!(open, 1, "navnet klippes ikke: {svg}");
    }

    fn axis_names(list: &DrawList) -> Vec<(AxisId, &str)> {
        list.items
            .iter()
            .filter_map(|i| match i {
                DrawItem::Text { axis: Some(axis), text, .. } => Some((*axis, text.as_str())),
                _ => None,
            })
            .collect()
    }

    #[test]
    fn axes_are_named_x_and_y_until_the_pupil_chooses() {
        let vp = viewport(-4.0, 4.0, -3.0, 3.0);
        assert_eq!(axis_names(&grid(&vp)), [(AxisId::X, "x"), (AxisId::Y, "y")]);
        let named = GraphicsView {
            x_label: "t".into(),
            y_label: "Høyde (m)".into(),
            ..GraphicsView::default()
        };
        assert_eq!(
            axis_names(&grid_with(&vp, &named)),
            [(AxisId::X, "t"), (AxisId::Y, "Høyde (m)")]
        );
        // Bare mellomrom er ikke et navn.
        let blank = GraphicsView { x_label: "  ".into(), ..GraphicsView::default() };
        assert_eq!(axis_names(&grid_with(&vp, &blank))[0], (AxisId::X, "x"));
        // Uten akser er det ingenting å navngi.
        let hidden = GraphicsView { axes_visible: false, ..GraphicsView::default() };
        assert!(axis_names(&grid_with(&vp, &hidden)).is_empty());
    }

    #[test]
    fn axis_names_stay_inside_the_view() {
        let vp = viewport(10.0, 18.0, 20.0, 26.0);
        for item in &grid(&vp).items {
            if let DrawItem::Text { pos, axis: Some(_), .. } = item {
                assert!(pos[0] >= vp.xmin && pos[0] <= vp.xmax && pos[1] >= vp.ymin);
                assert!(pos[1] <= vp.ymax);
            }
        }
    }

    #[test]
    fn labels_stay_visible_without_axes() {
        let vp = viewport(10.0, 18.0, 20.0, 26.0);
        let list = grid(&vp);
        for item in &list.items {
            if let DrawItem::Text { pos, .. } = item {
                assert!(pos[1] >= vp.ymin && pos[0] >= vp.xmin && pos[0] <= vp.xmax + 0.1);
            }
        }
        assert!(texts(&list).contains(&"12"));
    }

    #[test]
    fn bad_viewports_give_empty_lists() {
        let bad = [
            viewport(1.0, 1.0, 0.0, 1.0),
            viewport(2.0, 1.0, 0.0, 1.0),
            viewport(f64::NAN, 1.0, 0.0, 1.0),
            viewport(0.0, f64::INFINITY, 0.0, 1.0),
            viewport(-1e308, 1e308, 0.0, 1.0),
            viewport(1e15, 1e15 + 1.0, 0.0, 1.0),
            Viewport { width_px: 0.0, ..viewport(0.0, 1.0, 0.0, 1.0) },
        ];
        for vp in bad {
            assert!(grid(&vp).items.is_empty(), "{vp:?}");
        }
    }

    #[test]
    fn line_count_is_bounded() {
        let vp = Viewport { width_px: 1e12, height_px: 1e12, ..viewport(0.0, 1.0, 0.0, 1.0) };
        assert!(grid(&vp).items.len() < 2000);
    }

    #[test]
    fn extreme_zoom_is_fine() {
        assert!(!grid(&viewport(-1e-9, 1e-9, -1e-9, 1e-9)).items.is_empty());
        assert!(!grid(&viewport(-1e12, 1e12, -1e12, 1e12)).items.is_empty());
    }
}
