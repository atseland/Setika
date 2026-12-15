//! Rammen rundt objekter: utsnittet i besvarelsen og PDF-en (A3) og «Vis alt» i grafikkvinduet
//! (A4) bruker samme regel. Alle punkter, linjestykker og figurer kommer med; for funksjoner de
//! interessante punktene (`Construction::graph_frame_points`), med litt luft rundt.

use std::collections::BTreeSet;

use serde::Deserialize;
use serde_json::Value;
use skolecas_doc::ViewportBounds;
use skolecas_expr::{Message, msg};
use skolecas_geo::{ConicShape, Construction, ObjectId, Shape};

use crate::Session;
use crate::wire::{arguments, reply};

/// Minste bredde og høyde et tilpasset utsnitt får, i enheter; ett punkt alene gir ellers et
/// tomt utsnitt.
const MIN_SPAN: f64 = 4.0;
/// Luft rundt objektene i et tilpasset utsnitt, som andel av bredden og høyden på hver side.
const MARGIN: f64 = 0.15;
/// Der grafer uten definisjonsmengde letes etter særpunkter. Fast, ikke elevens utsnitt, så
/// figuren er den samme uansett hvor eleven har panorert; `sin(x)` får da nullpunktene og toppene
/// mellom −10 og 10, og en graf som fortsetter uendelig blir aldri uendelig stor.
/// Hvor mye større enn resten rammen får bli for å ta med nullpunkter og y-skjæring.
const AXES_FACTOR: f64 = 4.0;
/// Men aldri under dette (enheter), så en parabel med toppunkt 25 under aksen får nullpunktene.
const AXES_MIN: f64 = 30.0;
const SEARCH: (f64, f64) = (-10.0, 10.0);

/// Kan objektet tegnes i figuren: vises det, og er det noe som kan tegnes (ikke tall og glidere)?
pub(crate) fn drawable(c: &Construction, id: ObjectId) -> bool {
    c.get(id).is_some_and(|o| c.is_shown(id) && crate::cas::rows::drawable(o))
}

/// Punktene som avgrenser en form. Linjer og stråler har ingen ende, og kurver regnes ut av
/// utsnittet; de gir bare punktet de går gjennom. Ellipser og buer gir ytterpunktene sine,
/// hyperbler og parabler toppunktene.
fn anchors(shape: &Shape, out: &mut Vec<(f64, f64)>) {
    let mut add = |p: skolecas_geo::Point2| out.push((p.x, p.y));
    match shape {
        Shape::Point { position } => add(*position),
        Shape::Line { .. } => {}
        Shape::Ray { origin, .. } => add(*origin),
        Shape::Segment { from, to } | Shape::Vector { from, to } => {
            add(*from);
            add(*to);
        }
        Shape::Circle { center, radius } => {
            add(skolecas_geo::Point2 { x: center.x - radius, y: center.y - radius });
            add(skolecas_geo::Point2 { x: center.x + radius, y: center.y + radius });
        }
        Shape::Polygon { points } => points.iter().copied().for_each(add),
        Shape::Angle { vertex, .. } => add(*vertex),
        Shape::Conic { conic } => match &conic.shape {
            ConicShape::Ellipse { center, axis, a, b } => {
                // Rammen om en dreid ellipse: halvbredden er √((a·uₓ)² + (b·u_y)²), og omvendt.
                let length = axis.x.hypot(axis.y);
                let (ux, uy) = (axis.x / length, axis.y / length);
                let half_x = (a * ux).hypot(b * uy);
                let half_y = (a * uy).hypot(b * ux);
                out.push((center.x - half_x, center.y - half_y));
                out.push((center.x + half_x, center.y + half_y));
            }
            ConicShape::Hyperbola { center, axis, a, .. } => {
                let length = axis.x.hypot(axis.y);
                let (dx, dy) = (axis.x / length * a, axis.y / length * a);
                out.push((center.x - dx, center.y - dy));
                out.push((center.x + dx, center.y + dy));
            }
            ConicShape::Parabola { vertex, .. } | ConicShape::Point(vertex) => add(*vertex),
            ConicShape::Lines(_) | ConicShape::Empty => {}
        },
        Shape::Path { lines } => lines.iter().flatten().copied().for_each(add),
        Shape::Arc { arc } => {
            // Nok punkter langs buen til at rammen bommer med under en promille av radien.
            const STEPS: u32 = 64;
            (0..=STEPS).for_each(|i| add(arc.at(f64::from(i) / f64::from(STEPS))));
            if arc.sector {
                add(arc.center);
            }
        }
    }
}

/// Største utstrekning, men aldri under `MIN_SPAN`.
fn largest_span(points: &[(f64, f64)]) -> f64 {
    extent(points).map_or(MIN_SPAN, |(x0, x1, y0, y1)| (x1 - x0).max(y1 - y0).max(MIN_SPAN))
}

/// Minste og største `x` og `y`; `None` uten punkter.
fn extent(points: &[(f64, f64)]) -> Option<(f64, f64, f64, f64)> {
    let &(x, y) = points.first()?;
    Some(points.iter().fold((x, x, y, y), |(x0, x1, y0, y1), &(x, y)| {
        (x0.min(x), x1.max(x), y0.min(y), y1.max(y))
    }))
}

/// Rammen rundt objektene `ids`: punktene, hjørnene og endene deres, og for grafer nullpunkt,
/// topp og bunn, skjæringen med y-aksen, skjæringer mellom grafene og endene av
/// definisjonsmengden, med luft rundt. Utvidet til sideforholdet `aspect` (bredde per høyde i
/// enheter). `None` uten noe å ramme inn (da beholdes utsnittet som er).
pub(crate) fn fitted(
    c: &Construction,
    ids: &BTreeSet<ObjectId>,
    aspect: f64,
) -> Option<ViewportBounds> {
    let mut points = Vec::new();
    for id in ids {
        for primitive in c.primitives_of(*id) {
            anchors(&primitive.shape, &mut points);
        }
    }
    let graphs: Vec<ObjectId> = ids.iter().copied().collect();
    let frame = c.graph_frame(&graphs, SEARCH);
    points.extend(frame.key.iter().map(|p| (p.x, p.y)));
    points.retain(|(x, y)| x.is_finite() && y.is_finite());
    // Nullpunkter og y-skjæring tas med, de nærmeste først, så lenge de ikke drar rammen langt
    // ut over resten.
    let mut axes: Vec<(f64, f64)> = frame.axes.iter().map(|p| (p.x, p.y)).collect();
    axes.retain(|(x, y)| x.is_finite() && y.is_finite());
    if points.is_empty() {
        points = axes;
    } else {
        let limit = (AXES_FACTOR * largest_span(&points)).max(AXES_MIN);
        let middle = extent(&points)
            .map_or((0.0, 0.0), |(x0, x1, y0, y1)| (f64::midpoint(x0, x1), f64::midpoint(y0, y1)));
        axes.sort_by(|a, b| {
            (a.0 - middle.0)
                .hypot(a.1 - middle.1)
                .total_cmp(&(b.0 - middle.0).hypot(b.1 - middle.1))
        });
        for point in axes {
            points.push(point);
            if largest_span(&points) > limit {
                points.pop();
            }
        }
    }
    let (xmin, xmax, ymin, ymax) = extent(&points)?;
    let (cx, cy) = (f64::midpoint(xmin, xmax), f64::midpoint(ymin, ymax));
    let w = (xmax - xmin).max(MIN_SPAN) * (1.0 + 2.0 * MARGIN);
    let h = (ymax - ymin).max(MIN_SPAN) * (1.0 + 2.0 * MARGIN);
    let (w, h) = if w / h < aspect { (h * aspect, h) } else { (w, w / aspect) };
    let fit = ViewportBounds {
        xmin: cx - w / 2.0,
        xmax: cx + w / 2.0,
        ymin: cy - h / 2.0,
        ymax: cy + h / 2.0,
    };
    fit.is_area().then_some(fit)
}

impl Session {
    /// Utsnittet som viser alt i grafikkvinduet («Vis alt», A4): samme regel som figuren i
    /// besvarelsen. `ratio` er målestokken loddrett per vannrett (1 når forholdet er låst), så
    /// utsnittet fyller et vindu på `width_px` × `height_px` uten å gjøre sirkler til ovaler.
    /// `None` når ingenting vises; da beholdes utsnittet.
    pub fn view_fit(&self, width_px: f64, height_px: f64, ratio: f64) -> Option<ViewportBounds> {
        let c = &self.surface.construction;
        let hidden = self.step_hidden();
        let ids: BTreeSet<ObjectId> = c
            .objects()
            .map(|o| o.id)
            .filter(|id| !hidden.contains(id) && drawable(c, *id))
            .collect();
        fitted(c, &ids, width_px / height_px * ratio)
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Fit {
    width_px: f64,
    height_px: f64,
    #[serde(default = "one")]
    ratio: f64,
}

const fn one() -> f64 {
    1.0
}

/// Er kommandoen en av modulens?
pub(crate) fn rpc(session: &Session, command: &str, args: Value) -> Result<Value, Message> {
    match command {
        "view_fit" => {
            let a: Fit = arguments(args)?;
            let sizes = [a.width_px, a.height_px, a.ratio];
            if !sizes.iter().all(|v| v.is_finite() && *v > 0.0) {
                return Err(msg!("export.badSize"));
            }
            reply(session.view_fit(a.width_px, a.height_px, a.ratio))
        }
        other => Err(msg!("rpc.unknownCommand", name = other)),
    }
}
