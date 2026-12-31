//! Draing: hva som kan flyttes, og hvilke frie punkter som må med.

use setika_expr::Expr;
use std::collections::BTreeSet;

use setika_expr::{eval_f64, msg};

use super::{Construction, State, moved};
use crate::compute;
use crate::curve_point;
use crate::expression::GeoEnv;
use crate::{Definition, GeoError, ObjectId, ObjectKind, Point2, modes};

impl Construction {
    /// Punktet på den implisitte kurven `id` (en likning som ikke er en graf) som ankeret `near`
    /// fører til, slik `PunktPå(k, x, y)` gir det. `None` for andre objekter, eller når kurven ikke
    /// finnes fra ankeret. `Punkt(k)` bruker det til et anker på kurven (F4).
    pub fn point_on_implicit(&self, id: ObjectId, near: Point2) -> Option<Point2> {
        self.is_implicit_curve(id).then(|| crate::graph::implicit_point(&self.state, id, near))?
    }

    /// Ankeret `PunktPå(k, x)` gir på den implisitte kurven `id`: punktet på kurven med denne `x`
    /// og `y` nærmest 0.
    pub fn implicit_anchor_at_x(&self, id: ObjectId, x: f64) -> Option<Point2> {
        self.is_implicit_curve(id).then(|| crate::graph::implicit_point_at_x(&self.state, id, x))?
    }

    /// Parameteren `Punkt(carrier)` starter med, slik den skrives. Punktet kan dras, og skal ikke ligge
    /// oppå et punkt kurven er laget av eller et annet punkt i figuren: linja gjennom de to ville ikke
    /// ha noen retning, og bare det ene kunne gripes (#280). `own` er navnet på punktet selv.
    pub fn free_place(&self, carrier: ObjectId, own: Option<&str>) -> Expr {
        let taken = self.points_near(carrier, own);
        let angle = crate::command::angle_parameter(&self.state, carrier);
        let graph = self.get(carrier).is_some_and(|o| o.kind.may_be_graph());
        let linear = self.value(carrier).is_some_and(|v| v.as_linear().is_some());
        let parabola = matches!(self.value(carrier), Some(crate::GeoValue::Conic(_)));
        let places: &[f64] = match () {
            () if angle => &[0.0, 40.0, 100.0, 160.0, 220.0, 280.0, 340.0, 70.0, 130.0, 190.0],
            () if graph || parabola => &[0.0, 1.0, 2.0, -1.0, -2.0, 3.0, -3.0, 0.5, 4.0, 5.0],
            // På `Linje(A, B)` er 0 og 1 punktene selv, og 0.5 ville sett ut som et midtpunkt.
            () if linear => &[0.0, 1.0, 0.25, 0.75, 2.0, -1.0, 0.4, 0.6, 3.0, -2.0],
            () => &[0.0, 0.25, 0.75, 0.4, 0.6, 0.1, 0.9, 0.15, 0.85, 0.55],
        };
        let param = |t: f64| if angle { t.to_radians() } else { t };
        let free = |t: f64| {
            let at = compute::point_on(&self.state, carrier, param(t));
            at.is_some_and(|p| taken.iter().all(|q| p.distance(*q) > 1e-6 * (1.0 + p.norm())))
        };
        let start = places.iter().copied().find(|t| free(*t)).unwrap_or(0.0);
        let written = match angle && start != 0.0 {
            true => crate::command::angle_literal(param(start)),
            false => super::literal(start),
        };
        written.unwrap_or_else(|_| Expr::int(0))
    }

    /// Punktene i figuren, dem `carrier` er laget av, og midt mellom to av dem (`Midtnormal`).
    fn points_near(&self, carrier: ObjectId, own: Option<&str>) -> Vec<Point2> {
        let points = |state: &State, ids: &[ObjectId]| -> Vec<Point2> {
            let at = |id| state.objects.get(id)?.value.as_point();
            ids.iter().filter_map(at).collect()
        };
        let made_of = match self.get(carrier) {
            Some(object) => match &object.definition {
                Definition::Inline(def) => crate::inline::plain(&self.state, def)
                    .map(|(scratch, plain)| points(&scratch, &plain.object_parents())),
                _ => Some(points(&self.state, object.parents())),
            },
            None => None,
        }
        .unwrap_or_default();
        let between = match made_of.as_slice() {
            [a, b] => vec![(*a + *b) * 0.5],
            _ => Vec::new(),
        };
        self.objects()
            .filter(|o| own.is_none_or(|name| o.name != name))
            .filter_map(|o| o.value.as_point())
            .chain(made_of)
            .chain(between)
            .collect()
    }

    /// Avrunder [`Self::drag_point_within`] parameteren til punktet (et punkt på et objekt, også
    /// på en kurve skrevet rett inn)? Da skal stedet det dras til, ikke rundes av først (S2).
    pub fn rounds_parameter(&self, id: ObjectId) -> bool {
        let Ok(object) = self.state.get(id) else { return false };
        curve_point::slider_of(&self.state, object).is_none()
            && match &object.definition {
                Definition::PointOnObject { .. }
                | Definition::PointOnImplicit { .. }
                | Definition::PointAtDistance { .. } => true,
                Definition::Inline(def) => def.has_number_parameter(),
                _ => false,
            }
    }

    /// Er `id` en implisitt kurve: en likning i `x` og `y` som ikke er en graf?
    pub fn is_implicit_curve(&self, id: ObjectId) -> bool {
        self.state
            .get(id)
            .is_ok_and(|o| o.kind == ObjectKind::Equation && !crate::graph::carries(o))
    }

    /// Kan objektet flyttes, enten som punkt eller ved å flytte punktene det hviler på?
    pub fn is_movable(&self, id: ObjectId) -> bool {
        let Some(object) = self.get(id) else { return false };
        if object.kind == ObjectKind::Point || curve_point::slider_of(&self.state, object).is_some()
        {
            return self.is_draggable_point(id);
        }
        if object.kind == ObjectKind::Text {
            return modes::movable_text(object);
        }
        if object.style.look.fixed {
            return false;
        }
        let mut movers = BTreeSet::new();
        collect_movers(&self.state, id, &mut movers) && !movers.is_empty()
    }

    /// Punktene som får nye tall når `id` dras ([`Self::drag_object`]): punktet selv, eller de frie
    /// punktene objektet hviler på.
    pub fn moved_with(&self, id: ObjectId) -> BTreeSet<ObjectId> {
        let point = |o: &crate::GeoObject| matches!(o.kind, ObjectKind::Point | ObjectKind::Point3);
        if self.get(id).is_some_and(point) {
            return BTreeSet::from([id]);
        }
        let mut movers = BTreeSet::new();
        match collect_movers(&self.state, id, &mut movers) {
            true => movers,
            false => BTreeSet::new(),
        }
    }

    /// Dra et fritt punkt, et punkt på et objekt (projiseres på bæreren) eller endepunktet til et
    /// linjestykke med fast lengde (dreies). Legg hele bevegelsen i en gruppe for ett angresteg.
    pub fn drag_point(&mut self, id: ObjectId, x: f64, y: f64) -> Result<(), GeoError> {
        self.drag_point_within(id, x, y, 0.0)
    }

    /// Som [`Self::drag_point`], men parameteren til et punkt på et objekt (`PunktPå(c, t)`, og
    /// ankeret på en implisitt kurve) får så få desimaler at punktet står mindre enn `tolerance`
    /// fra der draingen førte det, så raden som viser punktet kan skrive den (E111). Med
    /// `tolerance` 0 rundes ingenting av.
    pub fn drag_point_within(
        &mut self,
        id: ObjectId,
        x: f64,
        y: f64,
        tolerance: f64,
    ) -> Result<(), GeoError> {
        let target = Point2::new(x, y);
        if !target.is_finite() {
            return Err(GeoError::InvalidDefinition(msg!("geo.finite")));
        }
        if self.state.get(id)?.style.look.fixed {
            return Err(GeoError::NotDraggable);
        }
        self.edit(|state| {
            let before = state.get(id)?.definition.clone();
            move_point(state, id, target)?;
            // Står punktet der det sto (ingen projeksjon ved en pol), rundes ingenting av.
            if tolerance > 0.0 && state.get(id)?.definition != before {
                round_parameter(state, id, tolerance);
            }
            state.recompute(&[id]);
            Ok(())
        })
    }

    /// Forskyv et helt objekt ved å flytte de frie punktene det er bygget på. Virker bare når alle
    /// punktene objektet hviler på er frie; ellers [`GeoError::NotDraggable`].
    pub fn drag_object(&mut self, id: ObjectId, dx: f64, dy: f64) -> Result<(), GeoError> {
        let delta = Point2::new(dx, dy);
        if !delta.is_finite() {
            return Err(GeoError::InvalidDefinition(msg!("geo.finite")));
        }
        let object = self.state.get(id)?;
        if object.kind == ObjectKind::Point {
            let Some(p) = object.value.as_point().filter(|_| self.is_draggable_point(id)) else {
                return Err(GeoError::NotDraggable);
            };
            return self.drag_point(id, p.x + dx, p.y + dy);
        }
        if object.kind == ObjectKind::Text {
            return self.edit(|state| modes::move_text(state, id, dx, dy));
        }
        if object.style.look.fixed {
            return Err(GeoError::NotDraggable);
        }
        let mut movers = BTreeSet::new();
        if !collect_movers(&self.state, id, &mut movers) || movers.is_empty() {
            return Err(GeoError::NotDraggable);
        }
        self.edit(|state| {
            let movers: Vec<ObjectId> = movers.into_iter().collect();
            for m in &movers {
                let object = state.get_mut(*m)?;
                if let Some([x, y]) = object.definition.free_point() {
                    object.definition = moved(&object.definition, &[x + dx, y + dy])?;
                }
            }
            state.recompute(&movers);
            Ok(())
        })
    }
}

/// Samle de frie punktene som må flyttes for å forskyve `id`. `false` hvis noe holder objektet fast.
fn collect_movers(state: &State, id: ObjectId, movers: &mut BTreeSet<ObjectId>) -> bool {
    let Ok(object) = state.get(id) else { return false };
    if matches!(object.definition, Definition::Expression(_) | Definition::Inline(_)) {
        return false;
    }
    object.definition.object_parents().iter().all(|p| match state.get(*p) {
        Ok(parent) if parent.kind == ObjectKind::Point => collect_point(state, *p, movers),
        Ok(_) => collect_movers(state, *p, movers),
        Err(_) => false,
    })
}

fn collect_point(state: &State, id: ObjectId, movers: &mut BTreeSet<ObjectId>) -> bool {
    if state.get(id).is_ok_and(|o| o.style.look.fixed) {
        return false;
    }
    match state.get(id).map(|o| &o.definition) {
        Ok(d) if d.free_point().is_some() => {
            movers.insert(id);
            true
        }
        // Endepunktet med fast avstand følger med startpunktet.
        Ok(Definition::PointAtDistance { from, .. }) => collect_point(state, *from, movers),
        _ => false,
    }
}

/// Stedet punktet står med parameterne.
type Place<'a> = Box<dyn Fn(&[f64]) -> Option<Point2> + 'a>;

/// Rund av parameteren til punktet `id` på et objekt (også på en kurve skrevet rett inn) til
/// færrest mulig desimaler (opptil 12) som holder punktet innenfor `tolerance` av der det står.
/// En vinkel i gradmodus rundes av i grader, slik raden skriver den (E114). Andre punkter står
/// som de er.
fn round_parameter(state: &mut State, id: ObjectId, tolerance: f64) {
    let Ok(object) = state.get(id) else { return };
    let carrier = object.definition.object_parents().first().copied();
    let state_ref: &State = state;
    // Radianer per skrevet enhet: π/180 for en vinkel, som skrives med `°` i begge modusene.
    let per_unit = |angle: bool| if angle { 1f64.to_radians() } else { 1.0 };
    let (exact, unit, place): (Vec<f64>, f64, Place<'_>) = match (&object.definition, carrier) {
        (Definition::PointOnObject { param, .. }, Some(o)) => {
            let unit = per_unit(crate::command::angle_parameter(state_ref, o));
            (
                vec![*param / unit],
                unit,
                Box::new(move |v| compute::point_on(state_ref, o, v[0] * unit)),
            )
        }
        // Retningen i `PunktIAvstand` skrives i grader, som en vinkel på en sirkel (E117).
        (Definition::PointAtDistance { from, angle, .. }, _) => {
            let anchor = state_ref.get(*from).ok().and_then(|o| o.value.as_point());
            let length =
                object.definition.expr().and_then(|e| eval_f64(e, &GeoEnv::new(state_ref)).ok());
            let (Some(anchor), Some(length)) = (anchor, length) else { return };
            let unit = per_unit(true);
            (
                vec![*angle / unit],
                unit,
                Box::new(move |v| Some(anchor + Point2::polar(v[0] * unit) * length)),
            )
        }
        (Definition::PointOnImplicit { x, y, .. }, Some(o)) => (
            vec![*x, *y],
            1.0,
            Box::new(move |v| crate::graph::implicit_point(state_ref, o, Point2::new(v[0], v[1]))),
        ),
        (Definition::Inline(def), _) => {
            let Some(t) = crate::inline::parameter(state_ref, def) else { return };
            let unit = per_unit(crate::inline::angle_parameter(state_ref, def));
            let def = def.clone();
            (
                vec![t / unit],
                unit,
                Box::new(move |v| crate::inline::place(state_ref, &def, v[0] * unit)),
            )
        }
        _ => return,
    };
    let Some(at) = place(&exact) else { return };
    let rounded = (0..=12).find_map(|digits| {
        let scale = 10f64.powi(digits);
        let rounded: Vec<f64> = exact.iter().map(|v| (v * scale).round() / scale + 0.0).collect();
        place(&rounded)
            .filter(|p| (p.x - at.x).hypot(p.y - at.y) < tolerance && !clamped(&place, &rounded))
            .map(|_| rounded)
    });
    drop(place);
    let Some(rounded) = rounded else { return };
    let written = match &state.get(id).map(|o| &o.definition) {
        Ok(Definition::Inline(def)) => crate::inline::with_value(state, def, rounded[0] * unit),
        _ => None,
    };
    if let Ok(object) = state.get_mut(id) {
        match &mut object.definition {
            Definition::PointOnObject { param, .. } => *param = rounded[0] * unit,
            Definition::PointAtDistance { angle, .. } => *angle = rounded[0] * unit,
            Definition::PointOnImplicit { x, y, .. } => (*x, *y) = (rounded[0], rounded[1]),
            Definition::Inline(def) => {
                if let Some(moved) = written {
                    *def = moved;
                }
            }
            _ => {}
        }
    }
}

/// Ligger parameteren `v` utenfor definisjonsmengden, så stedet er klemt til en ende? Da gir
/// små endringer til begge sider samme sted (`PunktPå(f, 2)` med `x <= 1.6` står ved 1,6).
fn clamped(place: &Place<'_>, v: &[f64]) -> bool {
    let [t] = v else { return false };
    let d = 1e-9 * t.abs().max(1.0);
    let same = |a: Option<Point2>, b: Option<Point2>| match (a, b) {
        (Some(a), Some(b)) => a.x.to_bits() == b.x.to_bits() && a.y.to_bits() == b.y.to_bits(),
        _ => false,
    };
    let here = place(v);
    same(place(&[t - d]), here) && same(place(&[t + d]), here)
}

fn move_point(state: &mut State, id: ObjectId, target: Point2) -> Result<(), GeoError> {
    if let Some(slider) = curve_point::slider_of(state, state.get(id)?) {
        return curve_point::drag(state, id, slider, &[target.x, target.y]);
    }
    if let Definition::Inline(def) = &state.get(id)?.definition {
        let moved = crate::inline::dragged(state, def, target).ok_or(GeoError::NotDraggable)?;
        state.get_mut(id)?.definition = Definition::Inline(moved);
        return Ok(());
    }
    let new_param = match &state.get(id)?.definition {
        d if d.free_point().is_some() => None,
        Definition::PointOnObject { object, .. } => compute::project_on(state, *object, target),
        // Ankeret blir punktet pekeren fører til på kurven; finnes det ikke, står punktet.
        Definition::PointOnImplicit { object, .. } => {
            let on = crate::graph::implicit_point(state, *object, target);
            if let (Some(p), Definition::PointOnImplicit { x, y, .. }) =
                (on, &mut state.get_mut(id)?.definition)
            {
                (*x, *y) = (p.x, p.y);
            }
            return Ok(());
        }
        Definition::PointAtDistance { from, angle, .. } => {
            let object = state.get(id)?;
            let anchor = state.get(*from)?.value.as_point();
            let length =
                object.definition.expr().and_then(|e| eval_f64(e, &GeoEnv::new(state)).ok());
            Some(match (anchor, length) {
                (Some(a), Some(len)) if !a.coincides(target) => {
                    let towards = if len < 0.0 { a - target } else { target - a };
                    towards.angle()
                }
                _ => *angle,
            })
        }
        _ => return Err(GeoError::NotDraggable),
    };
    match &mut state.get_mut(id)?.definition {
        d if d.free_point().is_some() => {
            *d = moved(d, &[target.x, target.y])?;
        }
        Definition::PointOnObject { param, .. } => *param = new_param.unwrap_or(*param),
        Definition::PointAtDistance { angle, .. } => *angle = new_param.unwrap_or(*angle),
        _ => {}
    }
    Ok(())
}
