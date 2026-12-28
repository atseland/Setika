//! Rammen rundt objekter: utsnittet i besvarelsen og PDF-en (A3) og «Vis alt» i grafikkvinduet
//! (A4) bruker samme regel. Alle punkter, linjestykker og figurer kommer med; for funksjoner de
//! interessante punktene (`Construction::graph_frame_points`), med litt luft rundt.

use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};
use serde_json::Value;
use setika_doc::ViewportBounds;
use setika_expr::{Message, msg};
use setika_geo::{ConicShape, Construction, ObjectId, Shape};

use crate::wire::{arguments, reply};
use crate::{Session, SurfaceKind};

/// Minste bredde og høyde et tilpasset utsnitt får, i enheter; ett punkt alene gir ellers et
/// tomt utsnitt.
const MIN_SPAN: f64 = 4.0;
/// Luft rundt objektene i et tilpasset utsnitt, som andel av bredden og høyden på hver side.
const MARGIN: f64 = 0.15;
/// Der grafer uten definisjonsmengde letes etter særpunkter. Fast, ikke elevens utsnitt, så
/// figuren er den samme uansett hvor eleven har panorert; `sin(x)` får da nullpunktene og toppene
/// mellom −10 og 10, og en graf som fortsetter uendelig blir aldri uendelig stor.
/// Hvor mye større enn resten rammen får bli for å ta med y-skjæringen.
pub(crate) const AXES_FACTOR: f64 = 4.0;
/// Men aldri under dette (enheter).
const AXES_MIN: f64 = 30.0;
/// Hvor mye bredere enn resten (særpunktene og y-skjæringene) rammen får bli for å ta med en
/// skjæring mellom grafer (E57). Romslig, fordi skjæringen ofte er det eleven leter etter; men to
/// nesten parallelle linjer som møtes en million enheter ute, blir bare én strek i en slik ramme.
/// Agentens valg.
const CROSSING_FACTOR: f64 = 50.0;
pub(crate) const SEARCH: (f64, f64) = (-10.0, 10.0);
/// Hvor smalt innholdet må være i vinduet før aksene får ulik målestokk (B25): med 1:1 fyller
/// innholdet under en fjerdedel av bredden (eller høyden) av vinduet, og blir en stripe, som
/// `x^2 - 4` på 0 ≤ x ≤ 30 med y opp til 896. Fire er grensen mellom «litt smalt» (en sinuskurve,
/// en parabel som er litt for høy) og «ikke til å lese av».
pub(crate) const STRIP: f64 = 4.0;

/// Kan objektet tegnes i figuren: vises det, og er det noe som kan tegnes (ikke tall og glidere)?
pub(crate) fn drawable(c: &Construction, id: ObjectId) -> bool {
    c.get(id).is_some_and(|o| c.is_shown(id) && crate::cas::rows::drawable(o))
}

/// Punktene som avgrenser en form. Linjer og stråler har ingen ende, og kurver regnes ut av
/// utsnittet; de gir bare punktet de går gjennom. Ellipser og buer gir ytterpunktene sine,
/// hyperbler og parabler toppunktene.
pub(crate) fn anchors(shape: &Shape, out: &mut Vec<(f64, f64)>) {
    let mut add = |p: setika_geo::Point2| out.push((p.x, p.y));
    match shape {
        Shape::Point { position } => add(*position),
        Shape::Line { .. } => {}
        Shape::Ray { origin, .. } => add(*origin),
        Shape::Segment { from, to } | Shape::Vector { from, to } => {
            add(*from);
            add(*to);
        }
        Shape::Circle { center, radius } => {
            add(setika_geo::Point2 { x: center.x - radius, y: center.y - radius });
            add(setika_geo::Point2 { x: center.x + radius, y: center.y + radius });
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

/// Rammen rundt objektene `ids` før den tilpasses et vindu: midten og bredden og høyden i
/// enheter, med luft rundt. `None` uten noe å ramme inn.
struct Frame {
    cx: f64,
    cy: f64,
    w: f64,
    h: f64,
}

impl Frame {
    /// Utvidet til sideforholdet `aspect` (bredde per høyde i enheter) om midten.
    fn expanded(&self, aspect: f64) -> ViewportBounds {
        let (w, h) = if self.w / self.h < aspect {
            (self.h * aspect, self.h)
        } else {
            (self.w, self.w / aspect)
        };
        bounds_around(self.cx, self.cy, w, h)
    }
}

fn bounds_around(cx: f64, cy: f64, w: f64, h: f64) -> ViewportBounds {
    ViewportBounds {
        xmin: cx - w / 2.0,
        xmax: cx + w / 2.0,
        ymin: cy - h / 2.0,
        ymax: cy + h / 2.0,
    }
}

/// Punktene som rammen skal romme: `extra`, punktene, hjørnene og endene til objektene `ids`, og for grafer
/// nullpunkt, topp og bunn, skjæringen med y-aksen (når den ikke drar rammen langt ut),
/// skjæringer mellom grafene og endene av definisjonsmengden.
fn frame_of(
    c: &Construction,
    ids: &BTreeSet<ObjectId>,
    extra: &[(f64, f64)],
    free: bool,
) -> Option<Frame> {
    let (points, _) = frame_points(c, ids, extra);
    frame_around(&points, free)
}

/// Finner «Vis alt» noe å ramme inn for objektene?
pub(crate) fn has_frame(c: &Construction, ids: &BTreeSet<ObjectId>) -> bool {
    !frame_points(c, ids, &[]).0.is_empty()
}

/// Punktene rammen legges rundt, og hvor mange av dem først som er særpunkter (resten er
/// formprøver langs grafen).
fn frame_points(
    c: &Construction,
    ids: &BTreeSet<ObjectId>,
    extra: &[(f64, f64)],
) -> (Vec<(f64, f64)>, usize) {
    let mut points = extra.to_vec();
    for id in ids {
        for primitive in c.primitives_of(*id) {
            anchors(&primitive.shape, &mut points);
        }
    }
    let graphs: Vec<ObjectId> = ids.iter().copied().collect();
    let frame = c.graph_frame(&graphs, SEARCH);
    points.extend(frame.key.iter().map(|p| (p.x, p.y)));
    points.retain(|(x, y)| x.is_finite() && y.is_finite());
    // Skjæringer mellom grafene tas med så lenge de ikke ligger langt ute til siden. Bare bredden
    // teller: en bratt graf blir høy, og det tar ulik målestokk på aksene seg av (B25).
    let wide = |points: &[(f64, f64)]| {
        let xs = points.iter().map(|p| p.0);
        xs.clone().fold(f64::NEG_INFINITY, f64::max) - xs.fold(f64::INFINITY, f64::min)
    };
    let mut known = points.clone();
    known.extend(frame.y_axis.iter().map(|p| (p.x, p.y)));
    let limit = (CROSSING_FACTOR * wide(&known).max(MIN_SPAN)).max(AXES_MIN);
    let crossings =
        frame.crossings.iter().map(|p| (p.x, p.y)).filter(|p| p.0.is_finite() && p.1.is_finite());
    for point in crossings {
        known.push(point);
        if known.len() == 1 || wide(&known) <= limit {
            points.push(point);
        } else {
            known.pop();
        }
    }
    // Skjæringen med y-aksen tas med så lenge den ikke drar rammen langt ut over resten.
    near_enough(&mut points, &frame.y_axis, AXES_FACTOR);
    let key = points.len();
    // Utvalget på en graf der y-skjæringen er eneste særpunkt (`200·1,05^x`) viser formen. Det
    // kommer med etter at y-skjæringene er valgt, så det ikke drar med seg andre grafers.
    points.extend(frame.shape.iter().map(|p| (p.x, p.y)));
    (points, key)
}

/// Rammen rundt `points`, med luft. Med ulåste akser (`free`) har hver akse sin enhet.
fn frame_around(points: &[(f64, f64)], free: bool) -> Option<Frame> {
    let (xmin, xmax, ymin, ymax) = extent(points)?;
    // Med ulåste akser (`free`) har hver akse sin enhet, så `MIN_SPAN` gjelder bare en
    // utstrekning som er null: et histogram med høyder rundt 0,1 skal fylle figuren.
    let span = |low: f64, high: f64| {
        let span = high - low;
        let flat = span <= 1e-9 * low.abs().max(high.abs()).max(1.0);
        let span = if free && !flat { span } else { span.max(MIN_SPAN) };
        span * (1.0 + 2.0 * MARGIN)
    };
    Some(Frame {
        cx: f64::midpoint(xmin, xmax),
        cy: f64::midpoint(ymin, ymax),
        w: span(xmin, xmax),
        h: span(ymin, ymax),
    })
}

/// Legger til de av `extra` som ikke gjør rammen rundt `points` mer enn `factor` ganger så stor
/// (og aldri mindre enn `AXES_MIN`). Uten `points` er `extra` alt rammen har, og alt tas med.
pub(crate) fn near_enough(points: &mut Vec<(f64, f64)>, extra: &[setika_geo::Point2], factor: f64) {
    let extra = extra.iter().map(|p| (p.x, p.y)).filter(|(x, y)| x.is_finite() && y.is_finite());
    if points.is_empty() {
        points.extend(extra);
        return;
    }
    let limit = (factor * largest_span(points)).max(AXES_MIN);
    for point in extra {
        points.push(point);
        if largest_span(points) > limit {
            points.pop();
        }
    }
}

/// Rammen rundt objektene `ids` for ulåste akser, utvidet til sideforholdet `aspect` (bredde per
/// høyde i enheter). `None` uten noe å ramme inn (da beholdes utsnittet som er).
pub(crate) fn fitted(
    c: &Construction,
    ids: &BTreeSet<ObjectId>,
    aspect: f64,
) -> Option<ViewportBounds> {
    let fit = frame_of(c, ids, &[], true)?.expanded(aspect);
    fit.is_area().then_some(fit)
}

/// Et utsnitt og målestokken loddrett per vannrett det gjelder for.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Fitted {
    pub bounds: ViewportBounds,
    /// 1 når en enhet er like lang begge veier.
    pub ratio: f64,
}

/// Som [`fitted`] for et vindu med sideforholdet `window` (bredde per høyde i piksler), men med
/// lov til å velge ulik målestokk på aksene (B25) når `stretch` er satt: ligger innholdet bare
/// i en stripe i et vindu med lik målestokk (se `STRIP`), fyller rammen vinduet og
/// `ratio` sier hvor mye loddrett målestokk avviker fra vannrett. Former der strekk endrer det
/// eleven ser (sirkler, kjeglesnitt, buer, mangekanter og vinkler) holder alltid 1:1.
pub(crate) fn fitted_stretching(
    c: &Construction,
    ids: &BTreeSet<ObjectId>,
    window: f64,
    stretch: bool,
) -> Option<Fitted> {
    stretched(c, ids, frame_of(c, ids, &[], false)?, window, stretch)
}

fn stretched(
    c: &Construction,
    ids: &BTreeSet<ObjectId>,
    frame: Frame,
    window: f64,
    stretch: bool,
) -> Option<Fitted> {
    let content = frame.w / frame.h;
    let strip = content / window > STRIP || window / content > STRIP;
    if stretch && strip && !has_form(c, ids) {
        let bounds = bounds_around(frame.cx, frame.cy, frame.w, frame.h);
        return bounds.is_area().then_some(Fitted { bounds, ratio: content / window });
    }
    let bounds = frame.expanded(window);
    bounds.is_area().then_some(Fitted { bounds, ratio: 1.0 })
}

/// Hva [`fitted_with`] fant.
pub(crate) enum Utsnitt {
    /// Utsnittet «Vis alt» gir.
    Frame(ViewportBounds),
    /// Særpunktene har ikke utstrekning både vannrett og loddrett (`x²` har ett, `0,01x³ + 300`
    /// mister y-skjæringen som ligger for langt unna nullpunktet). En ramme rundt dem viser ikke
    /// formen; figuren legger i stedet midten av elevens utsnitt her.
    Around((f64, f64)),
    /// Ingen kurver: en rett linje har ingen særpunkter å velge etter, og en ramme rundt punktet
    /// på linja gjør en bratt linje til en loddrett strek.
    Nothing,
}

/// Utsnittet «Vis alt» gir for objektene `ids` (D119), med punktene `extra` i tillegg: figuren i
/// besvarelsen når radene finner ett punkt eller ingen (#59, eierens valg 2026-12-23). `ratio` er
/// målestokken eleven har valgt; `None` når forholdet er låst, så motoren kan strekke en stripe
/// (B25).
pub(crate) fn fitted_with(
    c: &Construction,
    ids: &BTreeSet<ObjectId>,
    extra: &[(f64, f64)],
    window: f64,
    ratio: Option<f64>,
) -> Utsnitt {
    if !c.has_curved_graph(&ids.iter().copied().collect::<Vec<_>>()) {
        return Utsnitt::Nothing;
    }
    let (points, key) = frame_points(c, ids, extra);
    let Some((xmin, xmax, ymin, ymax)) = extent(&points[..key]) else { return Utsnitt::Nothing };
    let spread = |low: f64, high: f64| high - low > 1e-9 * low.abs().max(high.abs()).max(1.0);
    if !spread(xmin, xmax) || !spread(ymin, ymax) {
        return Utsnitt::Around((f64::midpoint(xmin, xmax), f64::midpoint(ymin, ymax)));
    }
    let fit = match ratio {
        None => frame_around(&points, false)
            .and_then(|f| stretched(c, ids, f, window, true))
            .map(|f| f.bounds),
        Some(ratio) => frame_around(&points, true)
            .map(|f| f.expanded(window * ratio))
            .filter(ViewportBounds::is_area),
    };
    fit.map_or(Utsnitt::Nothing, Utsnitt::Frame)
}

/// Som [`fitted`], men rundt gitte punkter i stedet for objektene: figuren i besvarelsen (D341)
/// rammer inn punktene radene i deloppgaven finner, ikke alle særpunktene til grafene.
pub(crate) fn fitted_points(points: &[(f64, f64)], aspect: f64) -> Option<ViewportBounds> {
    let fit = frame_around(points, true)?.expanded(aspect);
    fit.is_area().then_some(fit)
}

/// Som [`fitted_stretching`], men rundt gitte punkter. `ids` avgjør bare om figuren har former
/// som må holde 1:1.
pub(crate) fn fitted_points_stretching(
    c: &Construction,
    ids: &BTreeSet<ObjectId>,
    points: &[(f64, f64)],
    window: f64,
) -> Option<Fitted> {
    stretched(c, ids, frame_around(points, false)?, window, true)
}

/// Er det former blant objektene som strekk ville forvrengt: sirkler, kjeglesnitt, buer,
/// mangekanter og vinkler?
pub(crate) fn has_form(c: &Construction, ids: &BTreeSet<ObjectId>) -> bool {
    ids.iter().flat_map(|id| c.primitives_of(*id)).any(|p| {
        matches!(
            p.shape,
            Shape::Circle { .. }
                | Shape::Conic { .. }
                | Shape::Arc { .. }
                | Shape::Polygon { .. }
                | Shape::Angle { .. }
        )
    })
}

impl Session {
    /// Har oppgaven objekter som kan tegnes i 2D-grafikken? Skjulte teller med, for de kan
    /// vises igjen. Deloppgavene deler grafikken og aksene, så en kopi til grafikken endrer
    /// aksenavn og målestokk bare når den kommer alene.
    pub(crate) fn has_plane_figures(&self) -> bool {
        self.construction_of(SurfaceKind::Plane).objects().any(crate::cas::rows::drawable)
    }

    /// Utsnittet som viser alt i grafikkvinduet («Vis alt», A4): samme regel som figuren i
    /// besvarelsen. `ratio` er målestokken loddrett per vannrett (1 når forholdet er låst), så
    /// utsnittet fyller et vindu på `width_px` × `height_px` uten å gjøre sirkler til ovaler.
    /// Er `ratio` 1, kan motoren velge en annen målestokk når innholdet ellers ville blitt en
    /// stripe ([`fitted_stretching`]); en målestokk eleven har valgt (annet enn 1) beholdes.
    /// `None` når ingenting vises; da beholdes utsnittet.
    pub fn view_fit(&self, width_px: f64, height_px: f64, ratio: f64) -> Option<Fitted> {
        let c = &self.surface.construction;
        let hidden = self.step_hidden();
        let ids: BTreeSet<ObjectId> = c
            .objects()
            .map(|o| o.id)
            .filter(|id| !hidden.contains(id) && drawable(c, *id))
            .collect();
        if (ratio - 1.0).abs() < 1e-9 {
            return fitted_stretching(c, &ids, width_px / height_px, true);
        }
        fitted(c, &ids, width_px / height_px * ratio).map(|bounds| Fitted { bounds, ratio })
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
            reply::<Option<Fitted>>(session.view_fit(a.width_px, a.height_px, a.ratio))
        }
        other => Err(msg!("rpc.unknownCommand", name = other)),
    }
}
