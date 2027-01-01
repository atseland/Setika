//! 3D-visningen: scenen, draing av punkter, klikkverktøyene og verdiene CAS-radene viser.
//!
//! Trekantnett og polylinjer sendes som base64 av tette tabeller (`f32` og `u32`, minste byte
//! først), så svarene holder seg små også for tette flater.

use crate::render::base64;
use crate::wire::{arguments, reply};
use serde::{Deserialize, Serialize};
use serde_json::Value as Json;
use setika_expr::Message;
use setika_expr::msg;
use setika_geo::{GeoValue, ObjectId, SpaceClick, SpaceToolSession, SpaceValue, ToolOutcome};
use setika_space::{AxisOptions, Grid, Item3, Quality, Scene3, Style3, Vec3, ViewBox, axes};

use crate::cas::rows::{Dragged, readable};
use crate::format::{Value, decimal_text, pixel_coordinate, tidy_coordinates};
use crate::render::labels;
use crate::toolbox;
use crate::{Session, ToolResult, ValueDto};

/// Hvor nær et nytt punkt må være det første for å lukke en grunnflate, i piksler.
const CLOSE_PX: f64 = 10.0;

/// Oppløsningen scenen lages med: grov mens noe dras eller animeres, fin når det står stille.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum SceneQuality {
    Coarse,
    #[default]
    Fine,
}

impl SceneQuality {
    fn quality(self) -> (Quality, f64) {
        let (cells, lines, implicit, curve_px) = match self {
            SceneQuality::Coarse => (36, 9, 24, 300.0),
            SceneQuality::Fine => (80, 10, 52, 900.0),
        };
        let quality = Quality {
            surface: Grid { nu: cells, nv: cells, lines },
            implicit_cells: implicit,
            ..Quality::default()
        };
        (quality, curve_px)
    }
}

/// Et klikk i 3D-visningen med et verktøy valgt.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SpaceToolClick {
    pub tool: String,
    /// Objektet under pekeren.
    pub object: Option<u64>,
    /// Der pekerstrålen møter xy-planet.
    pub ground: Option<[f64; 2]>,
    /// Verdensenheter per skjermpiksel der man klikket.
    pub units_per_px: f64,
}

/// Avrunding av dratte og klikkede koordinater til piksloppløsningen.
fn rounding(units_per_px: f64) -> impl Fn(f64) -> f64 {
    move |v| pixel_coordinate(v, units_per_px)
}

/// Luft rundt objektene når 3D-visningen rammer dem inn, som faktor på halve utstrekningen.
const FIT_MARGIN: f64 = 1.3;
/// Minste halve sidekant på boksen, så ett punkt alene ikke gir en boks uten rom.
const FIT_MIN_HALF: f64 = 2.0;

/// Boksen som rammer inn alt i rommet: midten og halve sidekanten (kameraet ser en terning).
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct SpaceFit {
    pub center: Position,
    pub half: f64,
}

impl Session {
    /// Terningen som rommer alle synlige objekter i rommet, med litt luft rundt; `None` uten
    /// objekter å ramme inn, og når rammen ikke kan lagres eller tegnes (ikke endelig, eller større
    /// enn kameraet tillater, `camera::HALF`). Da beholdes kameraet som er.
    pub fn space_fit(&self) -> Option<SpaceFit> {
        let (min, max) = self.surface.construction.space_extent()?;
        let half = ((max.x - min.x).max(max.y - min.y).max(max.z - min.z) / 2.0 * FIT_MARGIN)
            .max(FIT_MIN_HALF);
        let mid = |a: f64, b: f64| f64::midpoint(a, b);
        let center = [mid(min.x, max.x), mid(min.y, max.y), mid(min.z, max.z)];
        let fits = half.is_finite()
            && half <= crate::render::camera::HALF.1
            // Langt ute (`(1e20, 0, 0)`) blir `c - half` og `c + half` samme flyttall: boksen er tom.
            && center.iter().all(|&c| c.is_finite() && c - half < c + half);
        fits.then_some(SpaceFit { center, half })
    }

    /// Alt 3D-visningen skal tegne i boksen `view`.
    pub fn scene3(&self, view: ViewBox, quality: SceneQuality) -> Scene3 {
        self.build_scene(view, quality, None)
    }

    pub(crate) fn answer_scene(
        &self,
        view: ViewBox,
        ids: &std::collections::BTreeSet<ObjectId>,
    ) -> SceneDto {
        encode(self.build_scene(view, SceneQuality::Fine, Some(ids)))
    }

    fn build_scene(
        &self,
        view: ViewBox,
        quality: SceneQuality,
        ids: Option<&std::collections::BTreeSet<ObjectId>>,
    ) -> Scene3 {
        let mut scene = Scene3::new(view);
        if view.validate().is_err() {
            return scene;
        }
        let (quality, curve_px) = quality.quality();
        scene.items = axes(&view, AxisOptions { axes: true, grid: true, frame: false });
        for item in &mut scene.items {
            if let Item3::Label { text, style, .. } = item
                && style.color == "--axis"
                && let Some(index) = ["x", "y", "z"].iter().position(|axis| *axis == text.as_str())
            {
                let label = &self.frame.views.view3d.axis_names[index];
                if !label.is_empty() {
                    text.clone_from(label);
                }
            }
        }
        let c = if ids.is_some() {
            self.construction_of(crate::SurfaceKind::Space)
        } else {
            &self.surface.construction
        };
        let mut items = c.space_items(&view, &quality, curve_px);
        if let Some(ids) = ids {
            items.retain(|item| match item {
                Item3::Point { object, .. }
                | Item3::Mesh { object, .. }
                | Item3::Polyline { object, .. }
                | Item3::Label { object, .. } => {
                    object.is_some_and(|id| ids.contains(&ObjectId(id)))
                }
            });
        }
        Self::dress_space_items(c, &mut items);
        scene.items.extend(items);
        if ids.is_some() {
            return scene;
        }
        // Punktene et påbegynt verktøy kommer til å lage.
        let pending = self.surface.active.space().into_iter().flat_map(SpaceToolSession::pending);
        for [x, y] in pending {
            let style = Style3 { dashed: true, opacity: 0.6, ..Style3::color("--geo-ink") };
            scene.items.extend(Item3::point(Vec3::new(x, y, 0.0), style, None, None));
        }
        scene
    }

    /// Etikettene etter valget i egenskapene, og ingen kobling til objekter som ikke kan velges.
    fn dress_space_items(c: &setika_geo::Construction, items: &mut [Item3]) {
        for item in items {
            let (object, text) = match item {
                Item3::Point { object, label, .. } => (object, label.as_mut()),
                Item3::Label { object, text, .. } => (object, Some(text)),
                Item3::Mesh { object, .. } | Item3::Polyline { object, .. } => (object, None),
            };
            let Some(found) = object.and_then(|id| c.get(ObjectId(id))) else {
                continue;
            };
            if let Some(text) = text {
                *text = labels::text(c, found);
            }
            if found.style.look.unselectable {
                *object = None;
            }
        }
    }

    /// Dra et punkt i 3D-visningen. Punkter i planet blir liggende i xy-planet. Kall med samme
    /// `gesture` angres samlet.
    pub fn move_point3(
        &mut self,
        id: u64,
        [x, y, z]: [f64; 3],
        units_per_px: f64,
        gesture: Option<u64>,
    ) -> bool {
        if !self.surface.construction.is_movable_point3(ObjectId(id)) {
            return self.move_point(id, x, y, units_per_px, gesture);
        }
        if ![x, y, z].iter().all(|v| v.is_finite()) {
            return false;
        }
        // En koordinat som ikke flyttes, beholder tallet slik det er skrevet.
        let now = match self.surface.construction.get(ObjectId(id)).map(|o| &o.value) {
            Some(GeoValue::Space(SpaceValue::Point(p))) => Some([p.x, p.y, p.z]),
            _ => None,
        };
        let round = rounding(units_per_px);
        let to = [x, y, z];
        let to = std::array::from_fn(|i| match now.map(|now| now[i]) == Some(to[i]) {
            true => to[i],
            false => round(to[i]),
        });
        self.continue_gesture(gesture.map(|g| (id, g)));
        // Raden som viser punktet, får de nye koordinatene.
        self.grouped(|s| {
            let before = Dragged::before(&s.surface.construction, ObjectId(id));
            let moved = s.surface.construction.drag_point3(ObjectId(id), to).is_ok();
            if moved {
                s.follow_points(&before);
                s.settle_refusals();
            }
            moved
        })
    }

    /// Et klikk i 3D-visningen med et verktøy valgt. 3D har CAS-loggen ved siden av, så det
    /// verktøyet lager, blir en rad, som i planet.
    pub fn space_tool_click(&mut self, click: &SpaceToolClick) -> ToolResult {
        self.end_gesture();
        let valid = click.units_per_px.is_finite()
            && click.units_per_px > 0.0
            && click.ground.is_none_or(|g| g.iter().all(|v| v.is_finite()));
        let Some(tool) = toolbox::space_tool(&click.tool).filter(|_| valid) else {
            self.surface.active.clear();
            return self.tool_result(Ok(ToolOutcome::Ignored));
        };
        self.surface.cas_tool = Some(click.units_per_px);
        let round = rounding(click.units_per_px);
        // Punktverktøyet på en kurve fra en punkt- eller vektorfunksjon (B27). 3D-klikket gir ikke
        // noe sted på kurven, så punktet starter der glideren gjør.
        if tool == setika_geo::SpaceTool::Point
            && let Some(curve) = click.object.and_then(|id| self.curve_function(ObjectId(id)))
        {
            return self.curve_point_click(&curve, None);
        }
        self.as_cas_row(click.units_per_px, false, |s| {
            let outcome = s.surface.active.resume_space(tool).click(
                &mut s.surface.construction,
                SpaceClick {
                    target: click.object.map(ObjectId),
                    ground: click.ground.map(|g| g.map(&round)),
                    tolerance: CLOSE_PX * click.units_per_px,
                },
            );
            s.tool_result(outcome)
        })
    }

    /// Tallet et 3D-verktøy venter på. `None` når ingen av dem venter.
    pub(crate) fn space_tool_value(&mut self, text: &str) -> Option<ToolResult> {
        self.surface.active.space().filter(|t| t.awaiting_value())?;
        self.end_gesture();
        Some(self.as_value_row(text, |s, parsed| {
            let outcome = match (s.surface.active.space_mut(), parsed) {
                (Some(session), Ok(expr)) => {
                    session.provide_value(&mut s.surface.construction, expr)
                }
                (None, _) => Err(setika_geo::GeoError::NoPendingValue),
                (_, Err(e)) => Err(setika_geo::GeoError::InvalidExpression(e.message)),
            };
            s.tool_result(outcome)
        }))
    }
}

// Kommandoer.

/// Er kommandoen en av modulens?
/// Kommandoene til 3D-visningen.
pub(crate) fn rpc(session: &mut Session, command: &str, args: Json) -> Result<Json, Message> {
    #[derive(Deserialize)]
    struct SceneArgs {
        view: ViewBox,
        #[serde(default)]
        quality: SceneQuality,
    }
    #[derive(Deserialize)]
    #[serde(rename_all = "camelCase")]
    struct MoveArgs {
        id: u64,
        pos: [f64; 3],
        units_per_px: f64,
        gesture: Option<u64>,
    }
    #[derive(Deserialize)]
    struct ClickArgs {
        click: SpaceToolClick,
    }
    // Et forsinket 3D-kall etter et flatebytte skal ikke lage eller flytte objekter i 2D.
    if matches!(command, "space_move_point" | "space_tool_click")
        && session.selected_surface() != crate::SurfaceKind::Space
    {
        return Err(msg!("rpc.notSpace"));
    }
    match command {
        "scene3" => arguments::<SceneArgs>(args).and_then(|a| {
            // Etikettene følger dokumentets avrunding.
            let _format = session.format_scope();
            reply::<SceneDto>(encode(session.scene3(a.view, a.quality)))
        }),
        "space_fit" => reply::<Option<SpaceFit>>(session.space_fit()),
        "space_move_point" => arguments::<MoveArgs>(args).and_then(|a| {
            reply::<bool>(session.move_point3(a.id, a.pos, a.units_per_px, a.gesture))
        }),
        "space_tool_click" => arguments::<ClickArgs>(args)
            .and_then(|a| reply::<ToolResult>(session.space_tool_click(&a.click))),
        other => Err(msg!("rpc.unknownCommand", name = other)),
    }
}

// Pakking.

fn floats(values: &[[f32; 3]]) -> String {
    base64::encode(&values.iter().flatten().flat_map(|v| v.to_le_bytes()).collect::<Vec<u8>>())
}

fn indices(values: &[u32]) -> String {
    base64::encode(&values.iter().flat_map(|v| v.to_le_bytes()).collect::<Vec<u8>>())
}

/// Et punkt eller en vektor i rommet: `[x, y, z]`.
pub type Position = [f64; 3];

/// Boksen scenen er klippet mot.
#[derive(Debug, Serialize)]
pub struct SceneBox {
    pub min: Position,
    pub max: Position,
}

/// Et element i scenen slik visningen får det ([`Item3`] med tabellene pakket).
/// Tabellene er base64 av `f32` og `u32`, minste byte først.
#[derive(Debug, Serialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum SceneItem {
    Mesh {
        positions: String,
        normals: String,
        indices: String,
        edges: String,
        style: Style3,
        object: Option<u64>,
    },
    Polyline {
        points: String,
        style: Style3,
        object: Option<u64>,
    },
    Point {
        pos: [f32; 3],
        style: Style3,
        label: Option<String>,
        object: Option<u64>,
        draggable: bool,
    },
    Label {
        pos: [f32; 3],
        text: String,
        style: Style3,
        object: Option<u64>,
    },
}

/// Svaret på `scene3`.
#[derive(Debug, Serialize)]
pub struct SceneDto {
    pub view: SceneBox,
    pub items: Vec<SceneItem>,
}

impl From<Item3> for SceneItem {
    fn from(item: Item3) -> Self {
        match item {
            Item3::Mesh { mesh, style, object } => SceneItem::Mesh {
                positions: floats(&mesh.positions),
                normals: floats(&mesh.normals),
                indices: indices(&mesh.indices),
                edges: indices(&mesh.edges),
                style,
                object,
            },
            Item3::Polyline { points, style, object } => {
                SceneItem::Polyline { points: floats(&points), style, object }
            }
            Item3::Point { pos, style, label, object, draggable } => {
                SceneItem::Point { pos, style, label, object, draggable }
            }
            Item3::Label { pos, text, style, object } => {
                SceneItem::Label { pos, text, style, object }
            }
        }
    }
}

/// Scenen slik den sendes til visningen.
fn encode(scene: Scene3) -> SceneDto {
    SceneDto {
        view: SceneBox { min: scene.view.min.into(), max: scene.view.max.into() },
        items: scene.items.into_iter().map(SceneItem::from).collect(),
    }
}

// Verdier i CAS-radene.

fn tuple(v: Vec3) -> Value {
    let [x, y, z] = tidy_coordinates([v.x, v.y, v.z]);
    Value::Tuple(vec![Value::Number(x), Value::Number(y), Value::Number(z)])
}

/// Heltallskoeffisienter forkortes med største felles faktor.
fn reduced(k: [f64; 4]) -> [f64; 4] {
    if !k.iter().all(|v| v.fract() == 0.0 && v.abs() < 1e12) {
        return k;
    }
    let gcd = k.iter().fold(0u64, |mut a, v| {
        let mut b = v.abs() as u64;
        while b != 0 {
            (a, b) = (b, a % b);
        }
        a
    });
    if gcd > 1 { k.map(|v| v / gcd as f64) } else { k }
}

/// `ax + by + cz = d`, uten ledd med koeffisient null.
fn linear([a, b, c, d]: [f64; 4]) -> String {
    let coefficients = [a, b, c];
    let mut out = String::new();
    for (k, name) in coefficients.into_iter().zip(["x", "y", "z"]) {
        if k.abs() < 1e-12 {
            continue;
        }
        let size = match decimal_text(k.abs()).as_str() {
            "1" => String::new(),
            other => other.to_owned(),
        };
        let sign = match (out.is_empty(), k < 0.0) {
            (true, false) => "",
            (true, true) => "-",
            (false, false) => " + ",
            (false, true) => " - ",
        };
        out.push_str(&format!("{sign}{size}{name}"));
    }
    format!("{out} = {}", decimal_text(d + 0.0))
}

/// `(x - 1)^2` i tekst og LaTeX.
fn square(name: char, center: f64) -> (String, String) {
    if center.abs() < 1e-12 {
        return (format!("{name}^2"), format!("{name}^{{2}}"));
    }
    let sign = if center < 0.0 { '+' } else { '-' };
    let inner = format!("{name} {sign} {}", decimal_text(center.abs()));
    (format!("({inner})^2"), format!("{}^{{2}}", setika_expr::fenced("(", ")", &inner)))
}

fn plain(text: String) -> ValueDto {
    ValueDto { latex: text.clone(), text }
}

/// Likningen til et plan eller en kule, og om tallene i den står uten avrunding. Svaret til en
/// CAS-rad som viser objektet (R3), slik en sirkel svarer med likningen sin. Den er eksakt når
/// figuren har en eksakt form uten desimaltall ([`crate::cas::rows::exact_equation`]).
/// `decimal`: raden viser desimaltall.
pub(crate) fn equation(
    c: &setika_geo::Construction,
    o: &setika_geo::GeoObject,
    decimal: bool,
) -> Option<(ValueDto, bool)> {
    if !decimal && let Some((exact, false)) = crate::cas::rows::exact_equation(c, o) {
        let exact = readable(&exact, c);
        let text = setika_expr::to_text(&exact).replace('*', "");
        return Some((ValueDto { text, latex: setika_expr::to_latex(&exact) }, true));
    }
    let value = &o.value;
    let GeoValue::Space(space) = value else { return None };
    let numbers: Vec<f64> = match space {
        SpaceValue::Plane(p) => reduced([p.normal.x, p.normal.y, p.normal.z, p.d]).to_vec(),
        SpaceValue::Sphere(s) => vec![s.center.x, s.center.y, s.center.z, s.radius * s.radius],
        _ => return None,
    };
    let exact = numbers.iter().all(|&v| {
        let shown = setika_expr::parse(&decimal_text(v.abs()))
            .ok()
            .and_then(|e| setika_expr::eval_f64(&e, &setika_expr::EmptyEnv).ok());
        shown.is_some_and(|s| (s - v.abs()).abs() <= 1e-12 * v.abs().max(1.0))
    });
    Some((value_text(value, false)?, exact))
}

/// Sirkelen der et skrevet plan skjærer en skrevet kule, eksakt: `M = (0, 0, 1), r = sqrt(3)`
/// (E61 (2)). `None` når den ikke kan regnes eksakt; da står desimalene fra [`value_text`].
pub(crate) fn exact_circle_text(
    c: &setika_geo::Construction,
    o: &setika_geo::GeoObject,
) -> Option<ValueDto> {
    let (center, radius) = crate::cas::rows::exact_space_circle(c, o)?;
    let (center, radius) = (readable(&center, c), readable(&radius, c));
    let (text, latex) = (setika_expr::to_text, setika_expr::to_latex);
    Some(ValueDto {
        text: format!("M = {}, r = {}", text(&center), text(&radius)),
        latex: format!("M = {},\\ r = {}", latex(&center), latex(&radius)),
    })
}

/// Linjen i rommet med det eksakte punktet og den eksakte retningen
/// ([`crate::cas::rows::exact_space_line`]).
fn exact_line_text(c: &setika_geo::Construction, o: &setika_geo::GeoObject) -> Option<ValueDto> {
    let (point, direction) = crate::cas::rows::exact_space_line(c, o)?;
    let (point, direction) = (readable(&point, c), readable(&direction, c));
    let (text, latex) = (setika_expr::to_text, setika_expr::to_latex);
    Some(ValueDto {
        text: format!("{} + t·{}", text(&point), text(&direction)),
        latex: format!(r"{} + t \cdot {}", latex(&point), latex(&direction)),
    })
}

/// Linjen eller sirkelen `o` i rommet skrevet eksakt. `None` når den bare er kjent som flyttall.
pub(crate) fn exact_text(
    c: &setika_geo::Construction,
    o: &setika_geo::GeoObject,
) -> Option<ValueDto> {
    exact_circle_text(c, o).or_else(|| exact_line_text(c, o))
}

/// Står tallene i linjen eller sirkelen `value` uten avrunding i `text`? Ellers er det som vises,
/// ikke lik objektet (D374).
pub(crate) fn shows_all_digits(value: &GeoValue, text: &str) -> bool {
    let of = |v: Vec3| tidy_coordinates([v.x, v.y, v.z]).to_vec();
    let numbers = match value {
        GeoValue::Space(SpaceValue::Line(l)) => [of(l.point), of(l.dir)].concat(),
        GeoValue::Space(SpaceValue::Circle(k)) => [of(k.center), vec![k.radius]].concat(),
        _ => return true,
    };
    let shown: Vec<f64> = text
        .split(|ch: char| !(ch.is_ascii_digit() || matches!(ch, '.' | '-')))
        .filter_map(|n| n.parse().ok())
        .collect();
    shown == numbers
}

/// Det som vises under definisjonen til et 3D-objekt. `typed` er sant når definisjonen selv er
/// en likning.
pub(crate) fn value_text(value: &GeoValue, typed: bool) -> Option<ValueDto> {
    let GeoValue::Space(value) = value else { return None };
    Some(match value {
        SpaceValue::Segment { a, b } => Value::Number(a.distance(*b)).dto(),
        SpaceValue::Line(l) => {
            // Retningen er en vektor og skrives med klammer, slik raden selv skrives.
            let direction = tidy_coordinates([l.dir.x, l.dir.y, l.dir.z]);
            let d = Value::Vector(direction.into_iter().map(Value::Number).collect()).dto();
            let p = tuple(l.point).dto();
            ValueDto {
                text: format!("{} + t·{}", p.text, d.text),
                latex: format!(r"{} + t \cdot {}", p.latex, d.latex),
            }
        }
        SpaceValue::Plane(_) | SpaceValue::Sphere(_) | SpaceValue::Surface | SpaceValue::Curve
            if typed =>
        {
            return None;
        }
        SpaceValue::Plane(p) => {
            let n = p.normal;
            plain(linear(reduced([n.x, n.y, n.z, p.d])))
        }
        SpaceValue::Sphere(s) => {
            let c = s.center;
            let parts = [square('x', c.x), square('y', c.y), square('z', c.z)];
            let r = decimal_text(s.radius * s.radius);
            ValueDto {
                text: format!("{} + {} + {} = {r}", parts[0].0, parts[1].0, parts[2].0),
                latex: format!("{} + {} + {} = {r}", parts[0].1, parts[1].1, parts[2].1),
            }
        }
        SpaceValue::Circle(c) => {
            let m = tuple(c.center).dto();
            let r = decimal_text(c.radius);
            ValueDto {
                text: format!("M = {}, r = {r}", m.text),
                latex: format!("M = {},\\ r = {r}", m.latex),
            }
        }
        SpaceValue::Polygon(points) => Value::Number(setika_geo::space_polygon_area(points)?).dto(),
        SpaceValue::Solid(s) => Value::Number(s.volume()).dto(),
        // Punkt og vektor viser objektet selv (`object::value_dto`).
        SpaceValue::Point(_)
        | SpaceValue::Vector { .. }
        | SpaceValue::Surface
        | SpaceValue::Curve => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plane_equations_read_naturally() {
        assert_eq!(linear([1.0, -2.0, 0.0, 3.0]), "x - 2y = 3");
        assert_eq!(linear([-1.0, 0.0, 1.0, -0.0]), "-x + z = 0");
        assert_eq!(linear(reduced([4.0, 4.0, 4.0, 8.0])), "x + y + z = 2");
        assert_eq!(reduced([0.5, 1.0, 0.0, 2.0]), [0.5, 1.0, 0.0, 2.0]);
    }
}
