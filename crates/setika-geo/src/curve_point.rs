//! Punktet på en kurvefunksjon (B27, G3): `Punkt((x(a), y(a)))` der `a` er en skjult glider en rad
//! eier. Eier regelen for når et slikt punkt kan dras, og hvilken verdi glideren får: den som
//! legger punktet nærmest pekeren innenfor gliderens grenser.

use setika_expr::commands::{self, Op, SpaceOp, VectorOp};
use setika_expr::{BindVar, Expr, eval_f64};

use crate::construction::{State, assign_number, free_number};
use crate::expression::{GeoEnv, domain_range};
use crate::{Construction, Definition, GeoError, GeoObject, ObjectId, SliderSpec};

/// Steget til glideren over parameteren i en kurve.
const STEP: f64 = 0.01;

/// Så mange steg søkes glideren gjennom før det beste stedet finpusses.
const SAMPLES: u32 = 600;

/// Koordinatene i `Punkt((…))`.
fn coordinates(definition: &Definition) -> Option<&[Expr]> {
    let Definition::Expression(Expr::Call { name, args }) = definition else { return None };
    let is_point = commands::named(name)
        .any(|c| matches!(c.op, Op::Vector(VectorOp::Point) | Op::Space(SpaceOp::Point)));
    let [point] = args.as_slice() else { return None };
    is_point.then(|| point.coordinates()).flatten()
}

/// Glideren punktet flyttes med: koordinatene henger på nøyaktig én glider, enten en skjult laget
/// for et kurvepunkt ([`SliderSpec::curve`]) eller en vist glider eleven har laget selv
/// (`A := Punkt(r(a))` med en felles `a`, E88). Andre radglidere og objekter de bruker, står i ro.
pub(crate) fn slider_of(state: &State, object: &GeoObject) -> Option<ObjectId> {
    if object.style.look.fixed {
        return None;
    }
    let point = coordinates(&object.definition)?;
    let only = |pick: &dyn Fn(&GeoObject) -> bool| {
        let mut found = object
            .parents()
            .iter()
            .copied()
            .filter(|&p| free_number(state, p).is_ok_and(|o| pick(o) && !o.style.look.fixed));
        let first = found.next()?;
        found.next().is_none().then_some(first)
    };
    // En kurveglider går foran; en vist glider må stå i koordinatene, ikke bare i kurvens grenser.
    let curve = |o: &GeoObject| o.auxiliary && o.slider.is_some_and(|s| s.curve);
    let shared = |o: &GeoObject| {
        !o.auxiliary && o.slider.is_some() && point.iter().any(|e| e.mentions(&o.name))
    };
    if object.parents().iter().any(|&p| free_number(state, p).is_ok_and(curve)) {
        only(&curve)
    } else {
        only(&shared)
    }
}

/// Sett glideren til verdien som legger punktet `id` nærmest `target` (to eller tre koordinater).
pub(crate) fn drag(
    state: &mut State,
    id: ObjectId,
    slider: ObjectId,
    target: &[f64],
) -> Result<(), GeoError> {
    let value = nearest(state, id, slider, target).ok_or(GeoError::NotDraggable)?;
    assign_number(state, slider, value)
}

fn nearest(state: &State, id: ObjectId, slider: ObjectId, target: &[f64]) -> Option<f64> {
    let point = coordinates(&state.get(id).ok()?.definition)?;
    if point.len() > target.len() {
        return None;
    }
    let owned = state.get(slider).ok()?;
    let spec = owned.slider?;
    let env = GeoEnv::new(state);
    let distance = |t: f64| -> Option<f64> {
        let at = BindVar { name: &owned.name, value: t, parent: &env };
        let mut sum = 0.0;
        for (coordinate, wanted) in point.iter().zip(target) {
            sum += (eval_f64(coordinate, &at).ok()? - wanted).powi(2);
        }
        sum.is_finite().then_some(sum)
    };
    let width = (spec.max - spec.min) / f64::from(SAMPLES);
    let (mut best, mut least) = (0..=SAMPLES)
        .map(|i| if i == SAMPLES { spec.max } else { spec.min + width * f64::from(i) })
        .filter_map(|t| Some((t, distance(t)?)))
        .min_by(|a, b| a.1.total_cmp(&b.1))?;
    // Halver steget rundt det beste stedet til det ikke lenger gir noe.
    let mut step = width / 2.0;
    for _ in 0..40 {
        for t in [(best - step).max(spec.min), (best + step).min(spec.max)] {
            if let Some(d) = distance(t)
                && d < least
            {
                (best, least) = (t, d);
            }
        }
        step /= 2.0;
    }
    // Steget til glideren brukes når punktet fortsatt finnes der.
    let snapped = spec.snap(best);
    Some(if distance(snapped).is_some() { snapped } else { best })
}

impl Construction {
    /// Glideren over parameteren i en kurve: innenfor definisjonsmengden, eller utsnittet kurven
    /// tegnes i når den ikke har noen. En åpen ende (`0 < t`) trekkes ett steg inn, så punktet
    /// finnes for alle verdiene glideren kan få.
    pub fn curve_parameter_slider(&self, domain: Option<&Expr>, param: &str) -> SliderSpec {
        let env = GeoEnv::new(&self.state);
        let written = domain_range(domain, param)
            .ok()
            .flatten()
            .and_then(|[from, to]| Some([eval_f64(&from, &env).ok()?, eval_f64(&to, &env).ok()?]))
            .filter(|[a, b]| a.is_finite() && b.is_finite() && a <= b);
        let open = written
            .and(domain)
            .and_then(|d| setika_expr::domain::bounds(d, param).ok())
            .map_or([false; 2], |b| [b.lower, b.upper].map(|end| end.is_some_and(|e| !e.closed)));
        let (from, to) = setika_space::Quality::default().curve_range;
        let [from, to] = written.unwrap_or([from, to]);
        // Finere steg når intervallet er så smalt at en åpen ende ellers tar det opp.
        let step = if to > from { STEP.min((to - from) / 100.0) } else { STEP };
        let min = if open[0] { from + step } else { from };
        let max = if open[1] { to - step } else { to };
        SliderSpec { min, max: max.max(min), step, position: None, curve: true }
    }

    /// Kan punktet dras med [`Construction::drag_point`]: et fritt punkt, et punkt på et objekt
    /// eller punktet på en kurvefunksjon?
    pub fn is_draggable_point(&self, id: ObjectId) -> bool {
        self.get(id).is_some_and(|o| o.is_draggable_point() || slider_of(&self.state, o).is_some())
    }

    /// Kan punktet dras i rommet med [`Construction::drag_point3`]?
    pub fn is_movable_point3(&self, id: ObjectId) -> bool {
        self.is_free_point3(id)
            || self.get(id).is_some_and(|o| {
                coordinates(&o.definition).is_some_and(|c| c.len() == 3)
                    && slider_of(&self.state, o).is_some()
            })
    }
}
