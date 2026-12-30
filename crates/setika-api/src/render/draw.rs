//! Tegnelisten for objektene: geometriske former og samplede kurver som primitiver i
//! verdenskoordinater.

use std::f64::consts::{FRAC_PI_2, TAU};

use setika_geo::simplify::{Limits, simplify_polyline};
use setika_geo::{
    Conic, ConicShape, Construction, Dash, GeoObject, GeoPrimitive, GeoValue, LabelContent,
    ObjectId, ObjectKind, Outline, Point2, PointStyle, Shape,
};

use crate::perf::ViewCache;
use crate::render::labels;
use crate::render::svg;
use crate::{DrawItem, Style, Viewport, format};

/// Skriftstørrelsen på etiketter, i piksler.
const LABEL_PX: f32 = 19.0;
/// Skriftstørrelsen på bildeteksten til et histogram, i piksler: liten nok til figuren i PDF-en.
const CAPTION_PX: f32 = 15.0;
/// Radien til vinkelmarkører, i piksler.
const ANGLE_PX: f64 = 26.0;
/// Lengden på pilspissen til vektorer, i piksler.
const ARROW_PX: f64 = 12.0;
/// Strekmønsteret til forhåndsvisning og randen til ulikheter.
pub(crate) const DASH: [f32; 2] = [6.0, 4.0];

/// Diameteren til ringene i endene av en bit og leddene i en følge, i piksler.
const END_RING_PX: f32 = 8.0;

/// Tegnerekkefølgen: flater nederst, punkter øverst.
const FILL: u8 = 0;
const CURVE: u8 = 1;
const STRAIGHT: u8 = 2;
const LABEL: u8 = 3;
const POINT: u8 = 4;
const WIDGET: u8 = 5;
/// Skriftstørrelsen til tekstobjekter, i piksler.
const TEXT_PX: f32 = 16.0;

/// Forskyvningen av kurvenavnet fra ankerpunktet, i piksler.
const LABEL_DX: f64 = 6.0;
const LABEL_DY: f64 = 6.0;
/// Minste luft rundt et kurvenavn (ca. én bokstavhøyde) før det flyttes, og luften som er god nok.
const LABEL_CLEARANCE: f64 = LABEL_PX as f64;
const LABEL_GOOD: f64 = 2.0 * LABEL_PX as f64;
/// Omtrent så mange ankerpunkter prøves per kurvebit.
const LABEL_CANDIDATES: usize = 24;

/// En kurve i pikselrommet.
type PixelLine = Vec<(f64, f64)>;

/// Så mange linjestykker av en kurve deler ett omriss når kurvenavnene plasseres.
const LABEL_CHUNK: usize = 32;

/// En kurve kurvenavnene skal holde seg unna, delt i biter med hvert sitt omriss. Hvert sted som
/// prøves, måles mot alle kurvene, og bitene som er for langt unna til å telle, hoppes over.
struct Obstacle {
    owner: Option<u64>,
    line: PixelLine,
    chunks: Vec<(std::ops::Range<usize>, Rect)>,
}

impl Obstacle {
    fn new(owner: Option<u64>, line: PixelLine) -> Self {
        // Naboene deler endepunktet, så alle linjestykkene er med i én bit.
        let chunks = (0..line.len().saturating_sub(1))
            .step_by(LABEL_CHUNK)
            .map(|start| {
                let range = start..(start + LABEL_CHUNK + 1).min(line.len());
                (range.clone(), Rect::around(&line[range]))
            })
            .collect();
        Self { owner, line, chunks }
    }
}

/// Avstanden fra navnet i `rect` til det nærmeste av `boxes` og kurvene, uten kurven det tilhører.
/// Et sted med høyst `floor` luft blir ikke valgt: da stopper målingen når det er klart.
fn clearance(rect: &Rect, boxes: &[Rect], curves: &[Obstacle], own: u64, floor: f64) -> f64 {
    let mut best = boxes.iter().fold(f64::INFINITY, |best, b| best.min(rect.gap(b)));
    for curve in curves.iter().filter(|c| c.owner != Some(own)) {
        for (range, around) in &curve.chunks {
            if best <= floor {
                return best;
            }
            if rect.gap(around) >= best {
                continue;
            }
            for w in curve.line[range.clone()].windows(2) {
                best = best.min(rect.segment_gap(w[0], w[1]));
            }
        }
    }
    best
}

/// Et rektangel i pikselrommet, y oppover.
#[derive(Clone, Copy)]
struct Rect {
    x0: f64,
    y0: f64,
    x1: f64,
    y1: f64,
}

fn text_rect(x: f64, y: f64, text: &str, size: f32) -> Rect {
    let size = f64::from(size);
    Rect { x0: x, y0: y, x1: x + 0.6 * size * text.chars().count() as f64, y1: y + 0.8 * size }
}

impl Rect {
    /// Omrisset rundt punktene.
    fn around(points: &[(f64, f64)]) -> Rect {
        let empty = Rect {
            x0: f64::INFINITY,
            y0: f64::INFINITY,
            x1: f64::NEG_INFINITY,
            y1: f64::NEG_INFINITY,
        };
        points.iter().fold(empty, |r, &(x, y)| Rect {
            x0: r.x0.min(x),
            y0: r.y0.min(y),
            x1: r.x1.max(x),
            y1: r.y1.max(y),
        })
    }

    /// Avstanden mellom to rektangler (0 når de overlapper).
    fn gap(&self, o: &Rect) -> f64 {
        let dx = (o.x0 - self.x1).max(self.x0 - o.x1).max(0.0);
        let dy = (o.y0 - self.y1).max(self.y0 - o.y1).max(0.0);
        dx.hypot(dy)
    }

    /// Avstanden fra rektangelet til et linjestykke (0 når de berører hverandre).
    fn segment_gap(&self, a: (f64, f64), b: (f64, f64)) -> f64 {
        // Rask utelukking: linjestykkets omriss langt unna.
        let far = LABEL_GOOD * 2.0;
        if a.0.min(b.0) > self.x1 + far
            || a.0.max(b.0) < self.x0 - far
            || a.1.min(b.1) > self.y1 + far
            || a.1.max(b.1) < self.y0 - far
        {
            return f64::INFINITY;
        }
        let mut best = f64::INFINITY;
        // Punkter langs stykket mot rektangelet; stykket er kort etter slanking.
        let n = (((b.0 - a.0).hypot(b.1 - a.1) / 4.0).ceil() as usize).clamp(1, 64);
        for i in 0..=n {
            let t = i as f64 / n as f64;
            let (x, y) = (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t);
            let dx = (self.x0 - x).max(x - self.x1).max(0.0);
            let dy = (self.y0 - y).max(y - self.y1).max(0.0);
            best = best.min(dx.hypot(dy));
        }
        best
    }
}

fn dash_pattern(dash: Dash) -> Option<Vec<f32>> {
    match dash {
        Dash::Auto | Dash::Solid => None,
        Dash::Dashed => Some(vec![10.0, 7.0]),
        Dash::Dotted => Some(vec![2.0, 4.0]),
        Dash::DashDot => Some(vec![10.0, 4.0, 2.0, 4.0]),
    }
}

pub(crate) fn numeric(vp: &Viewport) -> setika_geo::Viewport {
    setika_geo::Viewport {
        xmin: vp.xmin,
        xmax: vp.xmax,
        ymin: vp.ymin,
        ymax: vp.ymax,
        px_width: vp.width_px,
        px_height: vp.height_px,
    }
}

struct Painter<'a> {
    vp: &'a Viewport,
    /// Verdensenheter per piksel, vannrett og loddrett.
    ux: f64,
    uy: f64,
    preview: bool,
    items: Vec<(u8, u8, DrawItem)>,
    /// Kurvenavn som får plassen sin når alle kurvene er tegnet.
    pending: Vec<PendingLabel>,
}

/// Et kurvenavn som venter på plassering: mulige ankerpunkter langs kurven, foretrukket først.
struct PendingLabel {
    layer: u8,
    object: u64,
    candidates: Vec<(f64, f64)>,
    text: String,
    color: String,
}

fn xy(p: Point2) -> [f64; 2] {
    [p.x, p.y]
}

impl<'a> Painter<'a> {
    fn new(vp: &'a Viewport, preview: bool) -> Self {
        Painter {
            vp,
            ux: (vp.xmax - vp.xmin) / vp.width_px,
            uy: (vp.ymax - vp.ymin) / vp.height_px,
            preview,
            items: Vec::new(),
            pending: Vec::new(),
        }
    }

    fn style(&self, style: &setika_geo::Style) -> Style {
        Style {
            color: style.color.clone(),
            width: style.line_thickness,
            dash: if self.preview { Some(DASH.to_vec()) } else { dash_pattern(style.look.dash) },
            fill_opacity: if self.preview { style.fill_opacity / 2.0 } else { style.fill_opacity },
            point_size: style.point_size * 2.0,
        }
    }

    fn push(&mut self, depth: u8, layer: u8, item: DrawItem) {
        self.items.push((layer, depth, item));
    }

    fn polyline(
        &mut self,
        depth: u8,
        layer: u8,
        points: Vec<[f64; 2]>,
        style: Style,
        id: Option<u64>,
    ) {
        self.push(depth, layer, DrawItem::Polyline { points, style, object: id });
    }

    /// Delen av `origin + t·dir`, `t` i `[min, max]`, som ligger i utsnittet med litt margin.
    fn clip(&self, origin: Point2, dir: Point2, min: f64, max: f64) -> Option<(Point2, Point2)> {
        let (mx, my) = ((self.vp.xmax - self.vp.xmin) * 0.05, (self.vp.ymax - self.vp.ymin) * 0.05);
        let (mut lo, mut hi) = (min, max);
        for (p, d, low, high) in [
            (origin.x, dir.x, self.vp.xmin - mx, self.vp.xmax + mx),
            (origin.y, dir.y, self.vp.ymin - my, self.vp.ymax + my),
        ] {
            if d == 0.0 {
                if p < low || p > high {
                    return None;
                }
            } else {
                let (a, b) = ((low - p) / d, (high - p) / d);
                lo = lo.max(a.min(b));
                hi = hi.min(a.max(b));
            }
        }
        (lo < hi).then(|| (origin + dir * lo, origin + dir * hi))
    }

    /// Et punkt på kurven godt inne i utsnittet.
    fn visible_point(&self, conic: &Conic) -> Option<Point2> {
        let vp = *self.vp;
        let inside = |p: &(f64, f64)| {
            p.0 > vp.xmin
                && p.0 < vp.xmin + 0.85 * (vp.xmax - vp.xmin)
                && p.1 > vp.ymin
                && p.1 < vp.ymin + 0.9 * (vp.ymax - vp.ymin)
        };
        let lines = conic.polylines(&numeric(&vp));
        let found = lines
            .iter()
            .flatten()
            .filter(|p| inside(p))
            .max_by(|a, b| (a.0 + a.1).total_cmp(&(b.0 + b.1)));
        found.map(|&(x, y)| Point2::new(x, y))
    }

    /// Plasserer kurvenavnene. Det foretrukne stedet (siste synlige punkt) beholdes når navnet
    /// ikke støter mot andre navn eller kurver; ellers velges stedet langs kurven med størst
    /// avstand til dem. Resultatet avhenger bare av tegningen, så det hopper ikke ved små
    /// panoreringer med mindre navnene faktisk kolliderer.
    fn place_curve_labels(&mut self) {
        let pending = std::mem::take(&mut self.pending);
        if pending.is_empty() {
            return;
        }
        let vp = *self.vp;
        let (ux, uy) = (self.ux, self.uy);
        let to_px = move |(x, y): (f64, f64)| ((x - vp.xmin) / ux, (y - vp.ymin) / uy);
        // Alle kurver i pikselrommet (y oppover), med eier.
        let mut curves: Vec<Obstacle> = Vec::new();
        let mut boxes: Vec<Rect> = Vec::new();
        for (_, _, item) in &self.items {
            match item {
                DrawItem::Polyline { points, object, .. } => {
                    let line = points.iter().map(|p| to_px((p[0], p[1]))).collect();
                    curves.push(Obstacle::new(*object, line));
                }
                DrawItem::Text { pos, text, style, .. } => {
                    let (x, y) = to_px((pos[0], pos[1]));
                    boxes.push(text_rect(x, y, text, style.point_size));
                }
                _ => {}
            }
        }
        for label in pending {
            let rect_at = |p: &(f64, f64)| {
                let (x, y) = to_px(*p);
                text_rect(x + LABEL_DX, y + LABEL_DY, &label.text, LABEL_PX)
            };
            let room = |p: &(f64, f64), floor: f64| {
                clearance(&rect_at(p), &boxes, &curves, label.object, floor)
            };
            let first = label.candidates[0];
            let mut chosen = first;
            let mut best = room(&first, f64::NEG_INFINITY);
            if best < LABEL_CLEARANCE {
                for p in &label.candidates[1..] {
                    let gap = room(p, best);
                    if gap > best {
                        (best, chosen) = (gap, *p);
                    }
                    if best >= LABEL_GOOD {
                        break;
                    }
                }
            }
            boxes.push(rect_at(&chosen));
            self.label(
                label.layer,
                Point2::new(chosen.0, chosen.1),
                (LABEL_DX, LABEL_DY),
                &label.text,
                &label.color,
            );
        }
    }

    /// Etikett med venstre ende av grunnlinjen `(dx, dy)` piksler fra `at`.
    fn label(&mut self, layer: u8, at: Point2, (dx, dy): (f64, f64), text: &str, color: &str) {
        let pos = [at.x + dx * self.ux, at.y + dy * self.uy];
        self.text(layer, pos, LABEL_PX, text, color);
    }

    fn text(&mut self, layer: u8, pos: [f64; 2], size: f32, text: &str, color: &str) {
        let style = Style {
            color: color.to_owned(),
            width: 1.0,
            dash: None,
            fill_opacity: 0.0,
            point_size: size,
        };
        self.push(LABEL, layer, DrawItem::Text { pos, text: text.to_owned(), style, axis: None });
    }

    /// Bildeteksten til et histogram eller en annen strekfigur: ved det høyeste synlige punktet,
    /// under toppen når figuren er høy nok (over står navnet på y-aksen), og aldri ut til høyre.
    fn caption(&mut self, layer: u8, lines: &[Vec<Point2>], text: &str, color: &str) {
        let vp = *self.vp;
        let points = || lines.iter().flatten();
        let visible = points()
            .filter(|p| p.x >= vp.xmin && p.x <= vp.xmax && p.y >= vp.ymin && p.y <= vp.ymax);
        let Some(top) = visible.max_by(|a, b| a.y.total_cmp(&b.y).then(b.x.total_cmp(&a.x))) else {
            return;
        };
        let bottom = points().map(|p| p.y).fold(top.y, f64::min).max(vp.ymin);
        let size = f64::from(CAPTION_PX);
        let fits_inside = (top.y - bottom) / self.uy >= size + 8.0;
        let dy = if fits_inside { -(size + 2.0) } else { 4.0 };
        let width = text_rect(0.0, 0.0, text, CAPTION_PX).x1;
        let right = vp.xmax - (width + 4.0) * self.ux;
        // En figur til høyre for y-aksen får teksten sin til høyre for den også, så en lang tekst
        // ikke krysser aksen (E83), men bare når teksten får plass der: avkuttet tekst er verre.
        let axis = 4.0 * self.ux;
        let left = if vp.xmin < 0.0 && top.x >= 0.0 && axis <= right { axis } else { vp.xmin };
        let x = (top.x + 4.0 * self.ux).min(right).max(left);
        self.text(layer, [x, top.y + dy * self.uy], CAPTION_PX, text, color);
    }

    fn shape(&mut self, primitive: &GeoPrimitive, draggable: bool) {
        let style = self.style(&primitive.style);
        let layer = primitive.style.layer;
        let id = primitive.id.map(|i| i.0);
        let label = primitive.label.clone();
        let color = style.color.clone();
        let mut anchor = label.as_ref().map(|l| l.anchor);
        match &primitive.shape {
            Shape::Point { position } => {
                let (pos, label) = (xy(*position), label.map(|l| l.text));
                let item = match primitive.style.look.point_style {
                    PointStyle::Dot => DrawItem::Point { pos, style, label, object: id, draggable },
                    shape => DrawItem::Marker { pos, shape, style, label, object: id, draggable },
                };
                return self.push(POINT, layer, item);
            }
            Shape::Line { point, direction } | Shape::Ray { origin: point, direction } => {
                let min = if matches!(primitive.shape, Shape::Ray { .. }) {
                    0.0
                } else {
                    f64::NEG_INFINITY
                };
                let Some((a, b)) = self.clip(*point, *direction, min, f64::INFINITY) else {
                    return;
                };
                anchor = anchor.map(|_| a + (b - a) * 0.8);
                self.polyline(STRAIGHT, layer, vec![xy(a), xy(b)], style, id);
            }
            Shape::Segment { from, to } => {
                self.polyline(STRAIGHT, layer, vec![xy(*from), xy(*to)], style, id);
            }
            Shape::Vector { from, to } => {
                self.polyline(STRAIGHT, layer, vec![xy(*from), xy(*to)], style.clone(), id);
                // Pilspissen får samme form uansett zoom.
                let pixels = Point2::new((to.x - from.x) / self.ux, (to.y - from.y) / self.uy);
                if let Some(d) = pixels.unit() {
                    let corner = |side: f64| {
                        let back = d * -ARROW_PX + d.perp() * (side * ARROW_PX * 0.4);
                        [to.x + back.x * self.ux, to.y + back.y * self.uy]
                    };
                    let head = vec![xy(*to), corner(1.0), corner(-1.0)];
                    let style = Style { fill_opacity: 1.0, dash: None, ..style };
                    self.push(
                        STRAIGHT,
                        layer,
                        DrawItem::Polygon { points: head, style, object: id },
                    );
                }
            }
            Shape::Circle { center, radius } => {
                let item =
                    DrawItem::Circle { center: xy(*center), radius: *radius, style, object: id };
                self.push(CURVE, layer, item);
            }
            Shape::Polygon { points } => {
                // Sidene tegnes som egne linjestykker når de finnes.
                let points = points.iter().map(|p| xy(*p)).collect();
                self.push(FILL, layer, DrawItem::Polygon { points, style, object: id });
            }
            Shape::Angle { vertex, start, sweep } => {
                let radius = ANGLE_PX * self.ux;
                let at = |angle: f64, r: f64| *vertex + Point2::polar(angle) * r;
                let mut points = vec![xy(*vertex)];
                if (sweep - FRAC_PI_2).abs() < 1e-9 {
                    let side = radius * 0.7;
                    let (a, b) = (at(*start, side), at(start + sweep, side));
                    points.extend([xy(a), xy(a + (b - *vertex)), xy(b)]);
                } else {
                    let steps = ((sweep / TAU * 72.0).ceil() as u32).max(2);
                    points.extend(
                        (0..=steps).map(|i| {
                            xy(at(start + sweep * f64::from(i) / f64::from(steps), radius))
                        }),
                    );
                }
                self.push(FILL, layer, DrawItem::Polygon { points, style, object: id });
                anchor = anchor.map(|_| at(start + sweep / 2.0, radius * 1.5));
            }
            Shape::Arc { arc } => {
                let radius = arc.radius / self.ux.min(self.uy);
                // Omtrent en strek per fire piksler langs buen.
                let steps = (arc.sweep * radius / 4.0).clamp(8.0, 720.0) as u32;
                let along = (0..=steps).map(|i| xy(arc.at(f64::from(i) / f64::from(steps))));
                if arc.sector {
                    let points: Vec<_> = std::iter::once(xy(arc.center)).chain(along).collect();
                    self.push(FILL, layer, DrawItem::Polygon { points, style, object: id });
                } else {
                    self.polyline(CURVE, layer, along.collect(), style, id);
                }
            }
            Shape::Path { lines } => {
                for line in lines {
                    let points = line.iter().map(|p| xy(*p)).collect();
                    self.polyline(CURVE, layer, points, style.clone(), id);
                }
            }
            Shape::Conic { conic } => {
                if let ConicShape::Point(p) = conic.shape {
                    let item =
                        DrawItem::Point { pos: xy(p), style, label: None, object: id, draggable };
                    self.push(POINT, layer, item);
                } else {
                    for line in conic.polylines(&numeric(self.vp)) {
                        let points = line.into_iter().map(|(x, y)| [x, y]).collect();
                        self.polyline(CURVE, layer, points, style.clone(), id);
                    }
                }
            }
        }
        if let Shape::Path { lines } = &primitive.shape
            && primitive.style.look.label_content == LabelContent::Caption
            && let Some(l) = &label
        {
            return self.caption(layer, lines, &l.text, &color);
        }
        if let (Some(l), Some(at)) = (label, anchor) {
            // Etiketten står der kurven synes.
            let at = match &primitive.shape {
                Shape::Conic { conic } => self.visible_point(conic).unwrap_or(at),
                _ => at,
            };
            self.label(layer, at, (4.0, 4.0), &l.text, &color);
        }
    }

    fn finish(mut self) -> Vec<DrawItem> {
        self.place_curve_labels();
        // Stabil sortering: innen samme lag og dybde beholdes opprettelsesrekkefølgen.
        self.items.sort_by_key(|(layer, depth, _)| (*layer, *depth));
        self.items.into_iter().map(|(.., item)| item).collect()
    }
}

/// Tar bort bildetekster med samme tekst som navnet på y-aksen i `list` (E83): et histogram som
/// sendes til en tom oppgave, gir y-aksen navnet «Relativ frekvenstetthet», og da står teksten
/// ellers to ganger. Aksenavnet blir stående, fordi eleven kan endre det.
pub(crate) fn drop_captions_repeating_the_axis(list: &mut crate::DrawList) {
    let axis = list.items.iter().find_map(|item| match item {
        DrawItem::Text { text, axis: Some(crate::dto::AxisId::Y), .. } => Some(text.clone()),
        _ => None,
    });
    let Some(axis) = axis else { return };
    list.items.retain(|item| {
        !matches!(item, DrawItem::Text { text, style, axis: None, .. }
            if style.point_size == CAPTION_PX && text.trim() == axis.trim())
    });
}

/// Alle synlige objekter i utsnittet. `wanted` utelater steg som ikke spilles av ennå.
pub(crate) fn objects(
    c: &Construction,
    vp: &Viewport,
    cache: &mut ViewCache<'_>,
    wanted: impl Fn(ObjectId) -> bool,
) -> Vec<DrawItem> {
    let mut painter = Painter::new(vp, false);
    for mut primitive in c.primitives_where(&wanted) {
        let object = primitive.id.and_then(|id| c.get(id));
        let draggable =
            object.is_some_and(|o| c.is_draggable_point(o.id) && !o.style.look.unselectable);
        if let (Some(label), Some(object)) = (&mut primitive.label, object) {
            label.text = labels::text(c, object);
        }
        painter.shape(&primitive, draggable);
    }
    for object in c.objects().filter(|o| c.is_shown(o.id) && wanted(o.id)) {
        if object.kind.is_sampled() {
            painter.sampled(c, object, cache);
        } else if object.kind == ObjectKind::Text {
            painter.text_box(c, object);
        }
        painter.slider(c, object);
    }
    painter.finish()
}

impl Painter<'_> {
    /// Grafer, kurver og områder.
    fn sampled(&mut self, c: &Construction, object: &GeoObject, cache: &mut ViewCache<'_>) {
        let vp = *self.vp;
        let layer = object.style.layer;
        let mut style = self.style(&object.style);
        dynamic(c, object, &mut style);
        let ObjectId(id) = object.id;
        // Definisjonen selv er ulikheten; skrivemåten med navn foran brukes ikke her.
        if object.kind == ObjectKind::Inequality
            && let Some(expr) = object.definition.expr()
            && object.style.fill_opacity > 0.0
            && object.value.is_defined()
        {
            let rings = cache.rings(c, object.id, expr, &vp).clone();
            if !rings.is_empty() {
                let fill = Style { width: 0.0, dash: None, ..style.clone() };
                let item = DrawItem::Region { rings, style: fill, object: Some(id) };
                self.push(FILL, layer, item);
            }
        }
        let mut anchor = None;
        let mut candidates: Vec<(f64, f64)> = Vec::new();
        for Outline { points: line, open } in cache.outlines(c, object.id, &vp) {
            let inside = |p: &&(f64, f64)| {
                p.0 > vp.xmin
                    && p.0 < vp.xmin + 0.85 * (vp.xmax - vp.xmin)
                    && p.1 > vp.ymin
                    && p.1 < vp.ymin + 0.9 * (vp.ymax - vp.ymin)
            };
            anchor = line.iter().rfind(inside).copied().or(anchor);
            let seen: Vec<(f64, f64)> = line.iter().filter(inside).copied().collect();
            let step = (seen.len() / LABEL_CANDIDATES).max(1);
            candidates.extend(seen.iter().step_by(step).copied());
            // Et ledd i en følge er ett punkt, tegnet som endene av en graf.
            if let (ObjectKind::Function, [a, b]) = (object.kind, line.as_slice())
                && a == b
            {
                let style = Style { point_size: END_RING_PX, dash: None, ..style.clone() };
                let (pos, label, object) = ([a.0, a.1], None, Some(id));
                let item = DrawItem::Point { pos, style, label, object, draggable: false };
                self.push(POINT, layer, item);
                continue;
            }
            let points = line.iter().map(|&(x, y)| [x, y]).collect();
            let mut style = style.clone();
            if *open && object.style.look.dash == Dash::Auto {
                style.dash = Some(DASH.to_vec());
            }
            self.polyline(CURVE, layer, points, style, Some(id));
        }
        // Endene av definisjonsmengden eller bitene: fylt ring der funksjonen har verdien, åpen
        // der grafen bare nærmer seg.
        if matches!(object.kind, ObjectKind::Function | ObjectKind::Equation) {
            let ring = Style { point_size: END_RING_PX, dash: None, ..style.clone() };
            for end in c.graph_ends(object.id, &numeric(&vp)) {
                let pos = [end.x, end.y];
                let (style, object) = (ring.clone(), None);
                let item = if end.closed {
                    DrawItem::Point { pos, style, label: None, object, draggable: false }
                } else {
                    let shape = PointStyle::Ring;
                    DrawItem::Marker { pos, shape, style, label: None, object, draggable: false }
                };
                self.push(POINT, layer, item);
            }
        }
        if let Some(first) = anchor.filter(|_| object.style.label_visible) {
            candidates.retain(|p| *p != first);
            candidates.insert(0, first);
            let (text, color) = (labels::text(c, object), style.color.clone());
            self.pending.push(PendingLabel { layer, object: id, candidates, text, color });
        }
    }

    fn text_box(&mut self, c: &Construction, object: &GeoObject) {
        let Some(mut placed) = c.text_placement(object.id) else { return };
        // Verdiene i teksten.
        placed.text = crate::templates::render(c, &placed.text);
        let mut style = Style { point_size: TEXT_PX, ..self.style(&object.style) };
        dynamic(c, object, &mut style);
        let plain = if placed.latex { svg::latex_plain(&placed.text) } else { placed.text.clone() };
        let item = DrawItem::TextBox {
            pos: xy(placed.position),
            text: placed.text,
            latex: placed.latex,
            plain,
            style,
            object: object.id.0,
            draggable: c.is_movable(object.id) && !object.style.look.unselectable,
        };
        self.push(LABEL, object.style.layer, item);
    }

    /// Glideren i grafikkfeltet, for tall som er lagt der.
    fn slider(&mut self, c: &Construction, object: &GeoObject) {
        let Some(spec) = object.slider else { return };
        let (Some(position), Some(value)) = (spec.position, object.value.as_number()) else {
            return;
        };
        let text = match &object.value {
            GeoValue::Angle(a) if !format::radians() => {
                format!("{} = {}°", object.name, format::decimal_text(a.radians.to_degrees()))
            }
            GeoValue::Angle(a) => {
                format!("{} = {} rad", object.name, format::decimal_text(a.radians))
            }
            _ => labels::with_value(c, object),
        };
        let mut style = self.style(&object.style);
        dynamic(c, object, &mut style);
        let item = DrawItem::Slider {
            pos: xy(position),
            value,
            min: spec.min,
            max: spec.max,
            step: spec.step,
            text,
            style,
            object: object.id.0,
            fixed: object.style.look.fixed,
        };
        self.push(WIDGET, object.style.layer, item);
    }
}

fn dynamic(c: &Construction, object: &GeoObject, style: &mut Style) {
    if object.style.look.color_rule.is_some()
        && let Some(color) = c.color_of(object.id)
    {
        style.color = color;
    }
}

/// Én form i et spor.
pub(crate) fn ghost(primitive: &GeoPrimitive, vp: &Viewport) -> Vec<DrawItem> {
    let mut painter = Painter::new(vp, false);
    painter.shape(primitive, false);
    painter.finish()
}

/// En tynn strek uten fyll i fargen `color`, til spor.
pub(crate) fn thin(style: &setika_geo::Style, color: &str) -> Style {
    Style {
        color: color.to_owned(),
        width: 1.0,
        dash: dash_pattern(style.look.dash),
        fill_opacity: 0.0,
        point_size: style.point_size * 2.0,
    }
}

/// En ring rundt punktet `pos` i fargen til objektet: punktet som er valgt i en tabell.
pub(crate) fn selected_ring(pos: [f64; 2], style: &setika_geo::Style) -> DrawItem {
    let style = Style {
        color: style.color.clone(),
        width: 2.0,
        dash: None,
        fill_opacity: 0.0,
        point_size: style.point_size * 2.0 + 10.0,
    };
    let shape = PointStyle::Ring;
    DrawItem::Marker { pos, shape, style, label: None, object: None, draggable: false }
}

/// Største avstand (piksler) fra et punkt som tas ut av en polylinje, til linjen som blir igjen.
/// Samplingen deler til kurven er flat innenfor 0,25 px, men også til hvert stykke er under 8 px
/// (`setika-num`, `sample.rs`), så en bratt eller rett graf får hundrevis av punkter på rette
/// stykker.
const SLIM: Limits = Limits { tolerance_px: 0.05, window: 256, max_shorter_px: 0.25 };

/// Tegnelisten slik den sendes til grensesnittet: punkter i polylinjene som ligger innenfor
/// [`SLIM`] (0,05 px) fra linjen mellom naboene, tas ut, så det som tegnes, ser likt ut. Punktene som
/// står igjen, er uendret. En polylinje med flere enn to punkter beholder minst tre, fordi
/// grensesnittet legger vannrette og loddrette linjer med to punkter på pikselgitteret
/// (`crisp` i `ui/src/canvas/render.ts`), og ingen blir mer enn 0,25 px kortere, så et
/// strekmønster ikke forskyves. Bare svaret på `draw_list` forenkles; eksporten, sporet og
/// skjermleseren bruker de fulle kurvene.
pub(crate) fn slim(list: &mut crate::DrawList, vp: &Viewport) {
    let (kx, ky) = (vp.width_px / (vp.xmax - vp.xmin), vp.height_px / (vp.ymax - vp.ymin));
    if !(kx.is_finite() && ky.is_finite() && kx > 0.0 && ky > 0.0) {
        return;
    }
    for item in &mut list.items {
        // Lukkede kurver (sirkler, ellipser) forenkles ikke: en liten en kunne falle sammen til ett
        // linjestykke fram og tilbake, med en annen strek (Codex F2). Det er funksjonsgrafene som
        // har mange punkter.
        if let DrawItem::Polyline { points, .. } = item
            && points.len() > 2
            && points.first() != points.last()
        {
            *points = simplify_polyline(points, kx, ky, &SLIM);
        }
    }
}

/// Gummistrikken til et verktøy.
pub(crate) fn preview(primitives: &[GeoPrimitive], vp: &Viewport) -> Vec<DrawItem> {
    let mut painter = Painter::new(vp, true);
    for primitive in primitives {
        painter.shape(primitive, false);
    }
    painter.finish()
}

#[cfg(test)]
mod label_tests {
    use super::*;

    /// Bitene og avbruddet endrer ikke avstanden: den er den samme som når alle linjestykkene måles.
    #[test]
    fn chunks_give_the_distance_to_the_nearest_segment() {
        let wave = |phase: f64, count: usize| -> PixelLine {
            (0..count)
                .map(|i| {
                    let x = i as f64 * 3.0;
                    (x, 200.0 + 150.0 * (x / 40.0 + phase).sin())
                })
                .collect()
        };
        // Lengder rundt bitgrensene, også en kurve med ett punkt og en tom.
        let lines: Vec<PixelLine> =
            [0, 1, 2, 32, 33, 34, 65, 200].iter().map(|&n| wave(n as f64, n)).collect();
        let curves: Vec<Obstacle> = lines
            .iter()
            .enumerate()
            .map(|(i, line)| Obstacle::new(Some(i as u64), line.clone()))
            .collect();
        let boxes = [text_rect(300.0, 40.0, "g", LABEL_PX)];
        for own in [2, 7, 99] {
            for k in 0..400 {
                let (x, y) = (f64::from(k % 20) * 31.0, f64::from(k / 20) * 21.0);
                let rect = text_rect(x, y, "f", LABEL_PX);
                let near = lines
                    .iter()
                    .enumerate()
                    .filter(|(i, _)| *i as u64 != own)
                    .flat_map(|(_, line)| line.windows(2))
                    .map(|w| rect.segment_gap(w[0], w[1]))
                    .fold(rect.gap(&boxes[0]), f64::min);
                assert_eq!(clearance(&rect, &boxes, &curves, own, f64::NEG_INFINITY), near);
                // Med et gulv er svaret riktig når stedet er bedre, og ellers høyst gulvet.
                let floored = clearance(&rect, &boxes, &curves, own, 25.0);
                if near > 25.0 {
                    assert_eq!(floored, near);
                } else {
                    assert!(floored <= 25.0, "{floored}");
                }
            }
        }
    }
}

#[cfg(test)]
mod slim_tests {
    use crate::test_support::eval;
    use serde_json::json;

    use setika_geo::simplify::segment_distance;

    use super::*;
    use crate::{GraphicsFrame, Host, InputResult};

    const VIEW: Viewport = Viewport {
        xmin: -12.0,
        xmax: 12.0,
        ymin: -8.0,
        ymax: 8.0,
        width_px: 1200.0,
        height_px: 800.0,
    };

    fn polylines(items: &[DrawItem]) -> Vec<(Option<u64>, Vec<[f64; 2]>)> {
        items
            .iter()
            .filter_map(|i| match i {
                DrawItem::Polyline { points, object, .. } => Some((*object, points.clone())),
                _ => None,
            })
            .collect()
    }

    /// Hvert punkt som er tatt ut, ligger innenfor `SLIM.tolerance_px` fra linjestykket mellom punktene som
    /// står igjen på hver side, og de som står igjen, er de samme punktene i samme rekkefølge.
    fn assert_same_drawing(full: &[[f64; 2]], slim: &[[f64; 2]]) {
        let (kx, ky) = (VIEW.width_px / 24.0, VIEW.height_px / 16.0);
        let px = |p: [f64; 2]| (p[0] * kx, p[1] * ky);
        assert_eq!(slim.first(), full.first());
        assert_eq!(slim.last(), full.last());
        if full.len() > 2 {
            assert!(slim.len() >= 3, "{} punkter", slim.len());
        }
        let mut next = 0;
        for (i, p) in full.iter().enumerate() {
            if slim.get(next) == Some(p) {
                next += 1;
                continue;
            }
            let (a, b) = (slim[next - 1], slim[next]);
            let d = segment_distance(px(*p), px(a), px(b));
            assert!(d <= SLIM.tolerance_px, "punkt {i} ligger {d} px fra linjen");
        }
        assert_eq!(next, slim.len(), "punkter som ikke finnes i den fulle linjen");
    }

    #[test]
    fn draw_list_sends_fewer_points_that_draw_the_same() {
        let mut host = Host::new(None);
        let mut ids = Vec::new();
        for text in [
            "f(x) = 300x^2 + 2x - 300",
            "h(x) = 3",
            "g(x) = sin(x)",
            "k(x) = sin(1/x)",
            "m(x) = sin(50x)",
            "x^2 + y^2 = 9",
        ] {
            match eval(&mut host.session, text) {
                InputResult::Ok { object } => ids.push(Some(object.id)),
                result => panic!("{text}: {result:?}"),
            }
        }
        let full = polylines(&host.session.draw_list("graphics", &VIEW).items);
        let reply = crate::rpc::call(
            &mut host,
            "draw_list",
            json!({ "view": "graphics", "viewport": VIEW }),
        )
        .expect("draw_list");
        let frame: GraphicsFrame = serde_json::from_value(reply).expect("svar");
        let slim = polylines(&frame.list.items);
        assert_eq!(full.len(), slim.len());
        for ((object, full), (same, slim)) in full.iter().zip(&slim) {
            assert_eq!(object, same);
            assert_same_drawing(full, slim);
        }
        // Den bratte parabelen og den konstante funksjonen er nesten bare rette stykker.
        let count = |lines: &[(Option<u64>, Vec<[f64; 2]>)]| {
            lines.iter().filter(|l| ids[..2].contains(&l.0)).map(|l| l.1.len()).sum::<usize>()
        };
        assert!(count(&slim) * 20 < count(&full), "{} av {}", count(&slim), count(&full));
    }

    /// Antall fargekanaler som er ulike i de to bildene, og den største forskjellen.
    fn difference(a: &crate::DrawList, b: &crate::DrawList, b_view: &Viewport) -> (usize, u8) {
        let rasterizer = crate::render::raster::Rasterizer::new();
        let a = rasterizer.render(a, &VIEW, 1.0).expect("bilde");
        let b = rasterizer.render(b, b_view, 1.0).expect("bilde");
        let diffs = a.data().iter().zip(b.data()).map(|(x, y)| x.abs_diff(*y)).filter(|d| *d > 0);
        diffs.fold((0, 0), |(n, worst), d| (n + 1, worst.max(d)))
    }

    /// Bildet av de forenklede kurvene skiller seg mye mindre fra det fulle enn det samme bildet
    /// flyttet 0,05 px til siden gjør, og ingen piksel mer enn omtrent ett trinn i
    /// kantutjevningen. Motoren gir selv kurve nr. 2, 3 og 4 hvert sitt strekmønster; i tillegg
    /// prøves alle med samme mønster. `sin(1/x)` svinger tettere enn toleransen nær 0, så der
    /// holder lengdegrensen (`SLIM.max_shorter_px`) strekmønsteret på plass.
    #[test]
    fn slimmed_curves_paint_the_same_picture() {
        let shift = 0.05 * (VIEW.xmax - VIEW.xmin) / VIEW.width_px;
        let moved = Viewport { xmin: VIEW.xmin + shift, xmax: VIEW.xmax + shift, ..VIEW };
        let mut host = Host::new(None);
        for text in
            ["f(x) = 300x^2 + 2x - 300", "g(x) = sin(x)", "k(x) = sin(1/x)", "m(x) = x^3/20"]
        {
            assert!(matches!(eval(&mut host.session, text), InputResult::Ok { .. }), "{text}");
        }
        let engine = host.session.draw_list("graphics", &VIEW);
        let mut same = engine.clone();
        for item in &mut same.items {
            if let DrawItem::Polyline { style, .. } = item {
                style.dash = Some(vec![10.0, 7.0]);
            }
        }
        for full in [engine, same] {
            let mut slimmed = full.clone();
            slim(&mut slimmed, &VIEW);
            let (changed, worst) = difference(&full, &slimmed, &VIEW);
            let (shifted, shifted_worst) = difference(&full, &full, &moved);
            assert!(changed * 5 < shifted, "{changed} mot {shifted} kanaler");
            assert!(worst <= shifted_worst + 30, "største forskjell {worst} mot {shifted_worst}");
        }
    }

    #[test]
    fn a_straight_line_keeps_three_points() {
        let line: Vec<[f64; 2]> = (0..=100).map(|i| [f64::from(i) * 0.1 - 5.0, 3.0]).collect();
        let slim = simplify_polyline(&line, 50.0, 50.0, &SLIM);
        assert_eq!(slim, vec![line[0], line[50], line[100]]);
    }
}
