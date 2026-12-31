//! `ErParallell` og `ErVinkelrett`: retningene avgjøres med tallene slik de er skrevet. Flyttallene
//! kan bare si nei; er to retninger så like at de ikke skilles, avgjør de eksakte tallene, og finnes
//! de ikke, er svaret ukjent (#278).

use super::hooks::{Hook, hook};
use crate::construction::State;
use crate::space::exact::{
    InFigure, Reader, Thing, Triple, all_zero, bin, cross, dot, is_zero, worked_out, written,
};
use crate::{Construction, Definition, GeoValue, ObjectId, ObjectKind, SpaceValue, Vec2};
use setika_expr::BinaryOp::{Add, Div, Mul, Sub};
use setika_expr::{EmptyEnv, Expr, eval_f64};
use std::collections::BTreeSet;

/// Svaret på om to retninger er parallelle eller vinkelrette.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Related {
    Yes,
    No,
    /// Bare flyttallene er kjent, og de skiller ikke retningene.
    Unknown,
}

impl From<bool> for Related {
    fn from(yes: bool) -> Self {
        if yes { Related::Yes } else { Related::No }
    }
}

/// En retning i rommet, og om den er normalen til et plan.
pub type Direction = (Triple, bool);

/// Er retningene parallelle, eller vinkelrette når `parallel` er usann? Et plan regnes med normalen: et
/// plan og en linje er parallelle når normalen står vinkelrett på linjen. `None` for en nullvektor og
/// når motoren ikke kan avgjøre det.
pub fn related(parallel: bool, (u, first): &Direction, (v, second): &Direction) -> Option<bool> {
    if all_zero(u)? || all_zero(v)? {
        return None;
    }
    match parallel == (first == second) {
        true => all_zero(&cross(u, v)),
        false => is_zero(&dot(u, v)),
    }
}

/// Retningen til figuren `thing`.
pub fn direction_of(thing: Thing) -> Option<Direction> {
    Some(match thing {
        Thing::Vector(v) | Thing::Line(_, v) => (v, false),
        Thing::Segment(p, q) => (crate::space::exact::from_to(&p, &q), false),
        Thing::Plane(n, _) => (n, true),
        _ => return None,
    })
}

/// Det en retning er laget av. To retninger laget av det samme er parallelle eller vinkelrette samme
/// hvilke tall det har.
enum Base {
    Object(ObjectId),
    /// Retningen mellom to punkter.
    Between(ObjectId, ObjectId),
}

impl Base {
    fn same(&self, state: &State, other: &Base) -> bool {
        let made = |id: &ObjectId| state.objects.get(id).map(|o| &o.definition);
        match (self, other) {
            // To figurer laget på samme måte av det samme er like.
            (Base::Object(a), Base::Object(b)) => a == b || made(a) == made(b),
            (Base::Between(a, b), Base::Between(c, d)) => (a, b) == (c, d),
            _ => false,
        }
    }
}

/// Grensen for hvor mange figurer på rad det letes gjennom.
const DEPTH: usize = 32;

/// Det retningen til `id` er laget av, og hvor mange halve omdreininger den er dreid fra det.
fn base(state: &State, id: ObjectId, depth: usize) -> Option<(Base, Expr)> {
    use Definition as D;
    let object = state.objects.get(&id)?;
    let depth = depth.checked_sub(1)?;
    let named = |e: &Expr| match e {
        Expr::Symbol(name) => state.by_name(name).ok().map(|o| o.id),
        _ => None,
    };
    let half = || bin(Div, &Expr::int(1), &Expr::int(2));
    let by = |of: ObjectId, turn: Expr| {
        base(state, of, depth).map(|(base, turned)| (base, bin(Add, &turned, &turn)))
    };
    let rotated = |of: ObjectId, angle: &Expr| {
        let half_turn = match state.degrees {
            true => Expr::int(180),
            false => Expr::Constant(setika_expr::Constant::Pi),
        };
        by(of, bin(Div, &written(state, angle)?, &half_turn))
    };
    let between = |a: ObjectId, b: ObjectId| Base::Between(a.min(b), a.max(b));
    let found = match &object.definition {
        D::Parallel { line, .. } => by(*line, Expr::int(0)),
        D::Perpendicular { line, .. } => by(*line, half()),
        D::SegmentBisector { segment } => by(*segment, half()),
        D::Translate { object, .. } => by(*object, Expr::int(0)),
        D::Rotate { object, angle, .. } => rotated(*object, angle),
        D::LineThrough { a, b }
        | D::Segment { a, b }
        | D::Ray { start: a, through: b }
        | D::Vector { from: a, to: b } => Some((between(*a, *b), Expr::int(0))),
        D::PerpendicularBisector { a, b } => Some((between(*a, *b), half())),
        D::Inline(def) => match (def.tool(), def.arguments()) {
            ("Parallel", [line, ..]) => named(line).and_then(|id| by(id, Expr::int(0))),
            ("Perpendicular", [line, ..]) => named(line).and_then(|id| by(id, half())),
            ("Rotate", [line, _, angle]) => named(line).and_then(|id| rotated(id, angle)),
            _ => None,
        },
        _ => None,
    };
    found.or(Some((Base::Object(id), Expr::int(0))))
}

/// Følger svaret av hvordan figurene er laget (en parallell til linjen, normalen på den, linjen dreid
/// 90°)?
fn by_construction(state: &State, parallel: bool, args: &[Expr]) -> Option<bool> {
    let [Expr::Symbol(a), Expr::Symbol(b)] = args else { return None };
    let (a, b) = (state.by_name(a).ok()?, state.by_name(b).ok()?);
    if a.id == b.id {
        return Some(parallel);
    }
    if a.kind.is_space() || b.kind.is_space() {
        return None;
    }
    let count = quarters_between(state, a.id, b.id)?;
    Some(count.is_some_and(|count| parallel == (count % 2 == 0)))
}

/// Er linjene parallelle fordi de er laget slik?
pub(crate) fn parallel_by_construction(state: &State, a: ObjectId, b: ObjectId) -> bool {
    quarters_between(state, a, b).flatten().is_some_and(|count| count % 2 == 0)
}

/// Hvor mange ganger 90° `a` er dreid fra `b`, når de er laget av samme retning. `Some(None)` når
/// dreiingen ikke er et helt antall.
fn quarters_between(state: &State, a: ObjectId, b: ObjectId) -> Option<Option<i64>> {
    let ((a, first), (b, second)) = (base(state, a, DEPTH)?, base(state, b, DEPTH)?);
    if !a.same(state, &b) {
        return None;
    }
    let turn = worked_out(&bin(Sub, &first, &second))?;
    let quarters = worked_out(&bin(Mul, &turn, &Expr::int(2)))?;
    let count = eval_f64(&quarters, &EmptyEnv).ok()?.round();
    if count.abs() > 1e9 || !is_zero(&bin(Sub, &quarters, &Expr::int(count as i64)))? {
        return Some(None);
    }
    Some(Some(count as i64))
}

/// Bygger `id` på et mål eller et annet tall som bare er et flyttall i figuren?
pub(crate) fn measured(state: &State, id: ObjectId, seen: &mut BTreeSet<ObjectId>) -> bool {
    if !seen.insert(id) {
        return false;
    }
    let Some(object) = state.objects.get(&id) else { return true };
    let number = matches!(object.kind, ObjectKind::Number | ObjectKind::Angle);
    let own = match object.effective_expr() {
        Some(e) => (number || !object.kind.is_space()) && written(state, e).is_none(),
        None => number,
    };
    own || object.parents().iter().any(|p| measured(state, *p, seen))
}

/// Retningen til argumentet med tallene slik de er skrevet.
fn exact_direction(state: &State, arg: &Expr) -> Option<Direction> {
    let planar = |state: &State, id| {
        if measured(state, id, &mut BTreeSet::new()) {
            return None;
        }
        let [x, y] = crate::graph::exact_direction(state, id)?;
        Some(([x, y, Expr::int(0)], false))
    };
    let named = match arg {
        Expr::Symbol(name) => state.by_name(name).ok(),
        _ => None,
    };
    let found = match named {
        Some(object) if object.kind.is_space() => None,
        Some(object) => planar(state, object.id),
        None if state.dimension == crate::Dimension::Plane => {
            let mut scratch = state.draft();
            let id = crate::graph::argument_id(&mut scratch, arg)?;
            return planar(&scratch, id);
        }
        None => None,
    };
    found.or_else(|| direction_of(Reader::new(InFigure(state)).read(arg)?))
}

/// Er `direction` retningen `value` har i figuren? Da er de eksakte tallene lest i riktig vinkelmål.
fn fits(direction: &Direction, value: &GeoValue) -> bool {
    let [x, y, z] = direction.0.each_ref().map(|e| eval_f64(e, &EmptyEnv).unwrap_or(f64::NAN));
    if !matches!(value, GeoValue::Space(_)) {
        let exact = GeoValue::Vector { start: Vec2::new(0.0, 0.0), end: Vec2::new(x, y) };
        return z == 0.0
            && !direction.1
            && super::hooks::directed(Hook::IsParallel, &exact, value) == Some(true);
    }
    let end = setika_space::Vec3::new(x, y, z);
    let start = setika_space::Vec3::new(0.0, 0.0, 0.0);
    let exact = GeoValue::Space(SpaceValue::Vector { start, end });
    let normal = matches!(value, GeoValue::Space(SpaceValue::Plane(_)));
    let hook = if normal { Hook::IsPerpendicular } else { Hook::IsParallel };
    direction.1 == normal && crate::space::directed(hook, &exact, value) == Some(true)
}

/// Flyttallene i figuren: skiller de retningene? `None` for en nullvektor.
fn near(hook: Hook, values: &[&GeoValue]) -> Option<bool> {
    let [a, b] = values else { return None };
    match values.iter().any(|v| matches!(v, GeoValue::Space(_))) {
        true => crate::space::directed(hook, a, b),
        false => super::hooks::directed(hook, a, b),
    }
}

/// Svaret på `ErParallell` eller `ErVinkelrett`. `None` når et av argumentene ikke har noen retning.
pub(super) fn decide(
    state: &State,
    hook: Hook,
    args: &[Expr],
    values: &[&GeoValue],
) -> Option<Related> {
    if !near(hook, values)? {
        return Some(Related::No);
    }
    let parallel = hook == Hook::IsParallel;
    let exact = || {
        let ([a, b], [u, v]) = (args, values) else { return None };
        let known =
            |arg: &Expr, value: &GeoValue| exact_direction(state, arg).filter(|d| fits(d, value));
        related(parallel, &known(a, u)?, &known(b, v)?)
    };
    Some(by_construction(state, parallel, args).or_else(exact).map_or(Related::Unknown, Into::into))
}

impl Construction {
    /// Er `direction` retningen til figuren `arg`? Et argument uten navn i figuren kan ikke sjekkes.
    pub fn has_direction(&self, arg: &Expr, direction: &Direction) -> bool {
        let Expr::Symbol(name) = arg else { return true };
        self.state.by_name(name).is_ok_and(|o| fits(direction, &o.value))
    }

    /// Kan verken figuren eller tallene slik de er skrevet, avgjøre `ErParallell(…)` eller
    /// `ErVinkelrett(…)`?
    pub fn direction_unknown(&self, call: &Expr) -> bool {
        let Expr::Call { name, args } = call else { return false };
        let Some(hook @ (Hook::IsParallel | Hook::IsPerpendicular)) = hook(name) else {
            return false;
        };
        super::GeoEnv::new(&self.state).related(hook, args) == Some(Related::Unknown)
    }
}
