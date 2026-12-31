//! Tegnelisten i rommet: 3D-objektene, og planobjektene lagt i xy-planet.

use setika_expr::Expr;
use setika_num::Viewport;
use setika_space::{
    Circle3, Cone, Item3, Kind3, Line3, Mesh3, Point3, Polygon3, Quality, Segment3, Style3, Vec3,
    ViewBox, cone_mesh, cylinder_mesh, implicit_surface, plane_mesh, polygon_mesh, polyhedron_mesh,
    sphere_mesh, tessellate,
};

use super::value::{Solid, SpaceValue, lift};
use crate::expression::GeoEnv;
use crate::graph;
use crate::{Construction, Dash, GeoObject, GeoPrimitive, GeoValue, ObjectKind, Shape, Style};

const PLANE_OPACITY: f32 = 0.45;
const SOLID_OPACITY: f32 = 0.6;
const SURFACE_OPACITY: f32 = 0.85;

/// Pilspissens lengde som andel av boksens diagonal.
const ARROW: f64 = 0.025;

fn style3(style: &Style, opacity: f32) -> Style3 {
    Style3 {
        color: style.color.clone(),
        opacity,
        wireframe: false,
        width: style.line_thickness,
        dashed: !matches!(style.look.dash, Dash::Auto | Dash::Solid),
        point_size: style.point_size * 2.0,
    }
}

/// Kurven med parameterområdet som tegnes, når eleven ikke har gitt begge endene: langt nok til at
/// den forlater boksen (#251). `None` for alt annet.
fn reaching(
    expr: &Expr,
    kind: &Kind3,
    env: &GeoEnv<'_>,
    view: &ViewBox,
) -> Option<(Kind3, (f64, f64))> {
    let (components, param, given) = super::curve3(expr, kind, env)?;
    if given.free == [false; 2] {
        return None;
    }
    let bounds = graph::reach::Bounds {
        lo: [view.min.x, view.min.y, view.min.z],
        hi: [view.max.x, view.max.y, view.max.z],
    };
    let range =
        graph::reach::visible(&|t| super::curve_at(components, param, env, t), bounds, given);
    let kind = Kind3::ParametricCurve {
        components: components.clone(),
        param: param.to_owned(),
        range: None,
    };
    Some((kind, range))
}

struct Painter<'a> {
    view: &'a ViewBox,
    quality: &'a Quality,
    items: Vec<Item3>,
}

impl Painter<'_> {
    fn mesh(&mut self, mesh: Mesh3, style: &Style, opacity: f32, id: u64) {
        if !mesh.is_empty() {
            self.items.push(Item3::mesh(mesh, style3(style, opacity), Some(id)));
        }
    }

    /// Den delen av en polylinje som ligger i boksen, som sammenhengende biter.
    fn polyline(&mut self, points: impl IntoIterator<Item = Point3>, style: &Style, id: u64) {
        let style = style3(style, 1.0);
        let mut run: Vec<Point3> = Vec::new();
        let mut previous: Option<Point3> = None;
        let flush = |run: &mut Vec<Point3>, items: &mut Vec<Item3>| {
            if run.len() > 1 {
                items.push(Item3::polyline(run.drain(..), style.clone(), Some(id)));
            }
            run.clear();
        };
        for point in points {
            let clipped = previous.and_then(|a| self.view.clip_segment(&Segment3 { a, b: point }));
            match clipped {
                Some(s) => {
                    if run.last() != Some(&s.a) {
                        flush(&mut run, &mut self.items);
                        run.push(s.a);
                    }
                    run.push(s.b);
                }
                None => flush(&mut run, &mut self.items),
            }
            previous = point.is_finite().then_some(point);
        }
        flush(&mut run, &mut self.items);
    }

    fn line(&mut self, line: &Line3, style: &Style, id: u64) {
        self.items.extend(Item3::line(line, self.view, style3(style, 1.0), Some(id)));
    }

    fn arrow(&mut self, start: Point3, end: Point3, style: &Style, id: u64) {
        self.polyline([start, end], style, id);
        let along = end - start;
        let Some(direction) = along.normalized() else { return };
        let length = (self.view.diagonal() * ARROW).min(along.length() * 0.4);
        if self.view.contains(end)
            && let Ok(head) = Cone::new(end - direction * length, direction * length, length * 0.35)
        {
            self.mesh(cone_mesh(&head, 12), style, 1.0, id);
        }
    }

    fn point(
        &mut self,
        pos: Point3,
        style: &Style,
        label: Option<String>,
        id: u64,
        draggable: bool,
    ) {
        if pos.is_finite() && self.view.contains(pos) {
            self.items.push(Item3::Point {
                pos: pos.to_f32(),
                style: style3(style, 1.0),
                label,
                object: Some(id),
                draggable: draggable && !style.look.unselectable,
            });
        }
    }

    fn label(&mut self, at: Point3, object: &GeoObject) {
        if object.style.label_visible && self.view.contains(at) {
            self.items.push(Item3::Label {
                pos: at.to_f32(),
                text: object.name.clone(),
                style: Style3 { point_size: 13.0, ..style3(&object.style, 1.0) },
                object: Some(object.id.0),
            });
        }
    }

    /// Navnet på en flate eller et legeme står ved det høyeste hjørnet av nettet.
    fn name_mesh(&mut self, from: usize, object: &GeoObject) {
        if !object.style.label_visible {
            return;
        }
        let top = self.items[from..].iter().find_map(|item| match item {
            Item3::Mesh { mesh, .. } => {
                mesh.positions.iter().copied().max_by(|a, b| a[2].total_cmp(&b[2]))
            }
            _ => None,
        });
        if let Some(pos) = top {
            self.items.push(Item3::Label {
                pos,
                text: object.name.clone(),
                style: Style3 { point_size: 13.0, ..style3(&object.style, 1.0) },
                object: Some(object.id.0),
            });
        }
    }

    fn polygon(&mut self, points: &[Point3], style: &Style, id: u64) {
        if let Ok(polygon) = Polygon3::new(points.to_vec()) {
            self.mesh(polygon_mesh(&polygon), style, PLANE_OPACITY, id);
        }
        self.polyline(points.iter().chain(points.first()).copied(), style, id);
    }

    fn circle(&mut self, circle: &Circle3, style: &Style, id: u64) {
        self.polyline(circle.points(96), style, id);
    }

    /// En form fra plangeometrien, i xy-planet.
    fn flat(&mut self, c: &Construction, primitive: &GeoPrimitive) {
        let Some(id) = primitive.id else { return };
        let (style, n) = (&primitive.style, id.0);
        match &primitive.shape {
            Shape::Point { position } => {
                let draggable = c.is_draggable_point(id);
                let label = primitive.label.as_ref().map(|l| l.text.clone());
                self.point(lift(*position), style, label, n, draggable);
            }
            Shape::Line { point, direction } => {
                if let Ok(line) = Line3::new(lift(*point), lift(*direction)) {
                    self.line(&line, style, n);
                }
            }
            Shape::Ray { origin, direction } => {
                let (a, d) = (lift(*origin), lift(*direction));
                let far = self.view.diagonal() + a.distance(self.view.center());
                self.polyline([a, a + d * far], style, n);
            }
            Shape::Segment { from, to } => self.polyline([lift(*from), lift(*to)], style, n),
            Shape::Vector { from, to } => self.arrow(lift(*from), lift(*to), style, n),
            Shape::Circle { center, radius } => {
                if let Ok(circle) = Circle3::new(lift(*center), Vec3::Z, *radius) {
                    self.circle(&circle, style, n);
                }
            }
            Shape::Polygon { points } => {
                let points: Vec<Point3> = points.iter().map(|p| lift(*p)).collect();
                self.polygon(&points, style, n);
            }
            Shape::Angle { .. } => {}
            Shape::Arc { arc } => {
                let points = (0..=48).map(|i| lift(arc.at(f64::from(i) / 48.0)));
                let center = arc.sector.then(|| lift(arc.center));
                self.polyline(center.into_iter().chain(points).chain(center), style, n);
            }
            Shape::Path { lines } => {
                for line in lines {
                    self.polyline(line.iter().map(|p| lift(*p)), style, n);
                }
            }
            // Kurven i xy-planet, så langt boksen rekker.
            Shape::Conic { conic } => {
                let (min, max) = (self.view.min, self.view.max);
                if min.z > 0.0 || max.z < 0.0 {
                    return;
                }
                let plane = Viewport {
                    xmin: min.x,
                    xmax: max.x,
                    ymin: min.y,
                    ymax: max.y,
                    px_width: 600.0,
                    px_height: 600.0,
                };
                for line in conic.polylines(&plane) {
                    let points = line.into_iter().map(|(x, y)| Vec3::new(x, y, 0.0));
                    self.polyline(points, style, n);
                }
            }
        }
    }

    /// En flate eller kurve gitt ved et uttrykk.
    fn sampled(&mut self, c: &Construction, object: &GeoObject) {
        // Svaret fra den symbolske motoren: `f'` finnes ikke i tallregningen.
        let Some(expr) = object.effective_expr() else { return };
        let env = GeoEnv::new(&c.state);
        let Some(kind) = super::kind3(&c.state, expr, &env) else { return };
        let mut quality = *self.quality;
        let kind = match reaching(expr, &kind, &env, self.view) {
            Some((curve, range)) => {
                quality.curve_range = range;
                curve
            }
            None => kind,
        };
        let style = style3(&object.style, SURFACE_OPACITY);
        let id = Some(object.id.0);
        let parts = matches!(kind, Kind3::ImplicitSurface(_))
            .then(|| graph::parts(&c.state, &graph::difference_of(expr)?, graph::SPACE))
            .flatten();
        let Some(parts) = parts else {
            if let Ok(items) = tessellate(&kind, &env, self.view, &quality, &style, id) {
                self.items.extend(items);
            }
            return;
        };
        for part in &parts {
            let items = if part.is_bounded() {
                // Bare der resten av likningen har en verdi. Et plan er for få trekanter til det.
                let cells = self.quality.implicit_cells;
                implicit_surface(&part.expr, ["x", "y", "z"], &env, self.view, cells).map(
                    |mut m| {
                        m.retain_triangles(|p| part.admits(&env, [p.x, p.y, p.z], graph::SPACE));
                        if m.is_empty() {
                            Vec::new()
                        } else {
                            vec![Item3::mesh(m, style.clone(), id)]
                        }
                    },
                )
            } else {
                let equation = Expr::equation(part.expr.clone(), Expr::int(0));
                let Some(kind) = super::kind3(&c.state, &equation, &env) else { continue };
                tessellate(&kind, &env, self.view, self.quality, &style, id)
            };
            self.items.extend(items.unwrap_or_default());
        }
    }

    fn space(&mut self, c: &Construction, object: &GeoObject, value: &SpaceValue) {
        let (style, id) = (&object.style, object.id.0);
        let fine = self.quality.surface.nu >= 64;
        let (slices, stacks) = if fine { (48, 24) } else { (24, 12) };
        match value {
            SpaceValue::Point(p) => {
                let label = style.label_visible.then(|| object.name.clone());
                self.point(*p, style, label, id, c.is_movable_point3(object.id));
            }
            SpaceValue::Vector { start, end } => {
                self.arrow(*start, *end, style, id);
                self.label(start.midpoint(*end), object);
            }
            SpaceValue::Line(line) => {
                self.line(line, style, id);
                self.label(line.point, object);
            }
            SpaceValue::Segment { a, b } => {
                self.polyline([*a, *b], style, id);
                self.label(a.midpoint(*b), object);
            }
            SpaceValue::Plane(plane) => {
                self.mesh(plane_mesh(plane, self.view), style, PLANE_OPACITY, id);
            }
            SpaceValue::Sphere(s) => {
                self.mesh(sphere_mesh(s, slices, stacks), style, SOLID_OPACITY, id);
            }
            SpaceValue::Circle(circle) if circle.radius > 0.0 => {
                self.circle(circle, style, id);
                self.label(circle.at(0.0), object);
            }
            SpaceValue::Circle(circle) => {
                self.point(circle.center, style, None, id, false);
            }
            SpaceValue::Polygon(points) => self.polygon(points, style, id),
            SpaceValue::Solid(solid) => {
                let mesh = match solid {
                    Solid::Polyhedron(p) => polyhedron_mesh(p),
                    Solid::Cylinder(cylinder) => cylinder_mesh(cylinder, slices),
                    Solid::Cone(cone) => cone_mesh(cone, slices),
                };
                self.mesh(mesh, style, SOLID_OPACITY, id);
            }
            SpaceValue::Surface | SpaceValue::Curve => self.sampled(c, object),
        }
    }
}

fn is_surface_function(object: &GeoObject) -> bool {
    matches!(
        object.definition.expr(),
        Some(Expr::Assign { params: Some(p), .. }) if p.len() == 2
    )
}

impl Construction {
    /// Alle synlige objekter som tegnes i rommet, innenfor boksen. `curve_px` styrer hvor tett
    /// plane grafer samples.
    pub fn space_items(&self, view: &ViewBox, quality: &Quality, curve_px: f64) -> Vec<Item3> {
        let mut painter = Painter { view, quality, items: Vec::new() };
        if view.validate().is_err() {
            return painter.items;
        }
        for primitive in self.primitives() {
            painter.flat(self, &primitive);
        }
        // Plane grafer tegnes bare når boksen skjærer xy-planet.
        let ground = view.min.z <= 0.0 && view.max.z >= 0.0;
        let plane = Viewport {
            xmin: view.min.x,
            xmax: view.max.x,
            ymin: view.min.y,
            ymax: view.max.y,
            px_width: curve_px,
            px_height: curve_px,
        };
        for object in self.objects().filter(|o| self.is_shown(o.id) && o.value.is_defined()) {
            let before = painter.items.len();
            match (&object.value, object.kind) {
                (GeoValue::Space(value), _) => painter.space(self, object, value),
                (_, ObjectKind::Function) if is_surface_function(object) => {
                    painter.sampled(self, object);
                }
                (_, ObjectKind::Function | ObjectKind::Equation | ObjectKind::Curve) if ground => {
                    for line in self.curves(object.id, &plane) {
                        let points = line.into_iter().map(|(x, y)| Vec3::new(x, y, 0.0));
                        painter.polyline(points, &object.style, object.id.0);
                    }
                }
                _ => {}
            }
            painter.name_mesh(before, object);
        }
        painter.items
    }
}
