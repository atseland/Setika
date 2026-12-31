//! 3D-objektene i konstruksjonen.
//!
//! Et 3D-objekt er et vanlig uttrykksobjekt ([`crate::Definition::Expression`]): et punkt
//! `(1, 2, 3)`, en flate `z = x^2 + y^2`, en kurve `Kurve(cos(t), sin(t), t, t, 0, 10)` eller en
//! kommando som `Kule(M, 2)`. Lagring, omdøping, glidere og angring virker dermed som for alt
//! annet. Her avgjøres hvilke uttrykk som hører til rommet, hvilken type de har og hva de blir.
//! Regningen gjøres av `setika-space`.

mod command;
mod corners;
mod crossing;
pub mod exact;
mod extent;
mod forms;
mod gate;
mod measure;
mod nested;
mod scene;
mod tools;
mod value;

use setika_expr::Message;
use setika_expr::msg;
use std::borrow::Cow;
use std::collections::BTreeSet;

use setika_expr::commands::{self, Owner};
use setika_expr::{BindVar, Env, Expr, eval_f64};
use setika_space::{Input3, Kind3, classify_with};

use crate::construction::{State, literal, literal_value, moved};
use crate::curve_point;
use crate::expression::{self, Checked, GeoEnv};
use crate::polynomial;
use crate::symbolic;
use crate::{Construction, Definition, Dimension, GeoError, GeoValue, ObjectId, ObjectKind};

pub(crate) use command::too_close;
pub use corners::{corner_fault, space_polygon_area};
pub(crate) use gate::{check as gate, check_row as gate_row, room};
pub(crate) use measure::{accepts, apply, involves_space};
pub(crate) use nested::{check as check_nested, value as nested_value};
pub use tools::{SpaceClick, SpaceTool, SpaceToolSession};
pub use value::{Solid, SpaceValue};

/// Navnet og typen til alle 3D-typene.
impl ObjectKind {
    /// Hører typen til rommet?
    pub fn is_space(self) -> bool {
        use ObjectKind as K;
        matches!(
            self,
            K::Point3
                | K::Vector3
                | K::Line3
                | K::Segment3
                | K::Plane
                | K::Sphere
                | K::Circle3
                | K::Polygon3
                | K::Solid
                | K::Surface
                | K::Curve3
        )
    }
}

/// Et uttrykk som av formen alene hører til rommet.
pub(crate) enum Shaped<'a> {
    /// `(1, 2, 3)`.
    Point(&'a [Expr]),
    /// Likning der `z` inngår.
    Equation,
    Curve {
        components: [&'a Expr; 3],
        param: &'a str,
        /// Eid når grensene er lest av en definisjonsmengde.
        range: Option<[Cow<'a, Expr>; 2]>,
    },
    Surface {
        components: [&'a Expr; 3],
        params: [&'a str; 2],
        ranges: Option<[[&'a Expr; 2]; 2]>,
    },
}

fn triple(expr: &Expr) -> Option<[&Expr; 3]> {
    match expr {
        Expr::Tuple(items) => match items.as_slice() {
            [a, b, c] => Some([a, b, c]),
            _ => None,
        },
        _ => None,
    }
}

fn symbol(expr: &Expr) -> Option<&str> {
    match expr {
        Expr::Symbol(s) => Some(s),
        _ => None,
    }
}

/// Formen uttrykket har av oppbygningen alene, uten hensyn til rommet konstruksjonen tolker i.
pub(crate) fn shaped_syntax(expr: &Expr) -> Option<Shaped<'_>> {
    match expr {
        Expr::Tuple(items) if items.len() == 3 => Some(Shaped::Point(items)),
        Expr::Equation { .. } if expr.free_symbols().contains("z") => Some(Shaped::Equation),
        Expr::Assign { params: Some(params), pieces, .. } => {
            if let Some(curve) = expr.curve_function() {
                let [x, y, z] = curve.coordinates else { return None };
                let range = expression::domain_range(curve.domain, curve.param).ok()?;
                let range = range.map(|r| r.map(Cow::Owned));
                return Some(Shaped::Curve { components: [x, y, z], param: curve.param, range });
            }
            let [piece] = pieces.as_slice() else { return None };
            let components = triple(&piece.value)?;
            match params.as_slice() {
                [u, v] if u != v => {
                    Some(Shaped::Surface { components, params: [u, v], ranges: None })
                }
                _ => None,
            }
        }
        Expr::Call { name, args } if expression::is_curve(name) => match args.as_slice() {
            [value, t, a, b] => Some(Shaped::Curve {
                components: triple(value)?,
                param: symbol(t)?,
                range: Some([Cow::Borrowed(a), Cow::Borrowed(b)]),
            }),
            [x, y, z, t, a, b] => Some(Shaped::Curve {
                components: [x, y, z],
                param: symbol(t)?,
                range: Some([Cow::Borrowed(a), Cow::Borrowed(b)]),
            }),
            _ => None,
        },
        Expr::Call { name, args } if commands::find(Owner::Surface, name).is_some() => {
            let (components, rest) = match args.as_slice() {
                [value, rest @ ..] if rest.len() == 6 => (triple(value)?, rest),
                [x, y, z, rest @ ..] if rest.len() == 6 => ([x, y, z], rest),
                _ => return None,
            };
            let [u, a, b, v, c, d] = rest else { return None };
            let (u, v) = (symbol(u)?, symbol(v)?);
            (u != v).then_some(Shaped::Surface {
                components,
                params: [u, v],
                ranges: Some([[a, b], [c, d]]),
            })
        }
        _ => None,
    }
}

/// Formen uttrykket har i rommet konstruksjonen tolker i. I rommet er også en likning i `x` og `y`
/// uten `z` en form: `y = 2x` og `x + y = 4` er plan, `x^2 + y^2 = 4` en sylinder.
pub(crate) fn shaped<'a>(state: &State, expr: &'a Expr) -> Option<Shaped<'a>> {
    shaped_syntax(expr).or_else(|| match expr {
        Expr::Equation { .. }
            if state.dimension == Dimension::Space && expression::mentions_coordinate(expr) =>
        {
            Some(Shaped::Equation)
        }
        _ => None,
    })
}

/// Skal uttrykket beholdes som det er, uten å bli til en funksjon av `x`?
pub(crate) fn is_space_value(state: &State, expr: &Expr) -> bool {
    shaped(state, expr).is_some()
        || matches!(expr, Expr::Call { name, args } if claims(state, name, args))
}

/// Er kallet en 3D-kommando: en egen 3D-kommando, eller en felles kommando brukt på 3D-objekter?
pub(crate) fn claims(state: &State, name: &str, args: &[Expr]) -> bool {
    command::find(state, name, args).is_some()
}

/// Skjæringer med flere treff deles i ett uttrykk per løsning.
pub(crate) fn split(state: &State, expr: &Expr) -> Option<Vec<Expr>> {
    let (name, value) = match expr {
        Expr::Assign { name, params: None, pieces } => (Some(name), &pieces[0].value),
        other => (None, other),
    };
    let Expr::Call { name: call, args } = value else { return None };
    command::solution_count(state, call, args).map(|count| {
        let dynamic = command::curve_intersection(state, args);
        (1..=count)
            .map(|index| {
                // Behold kallet uten nummer på første treff. Da kan vi skille
                // alle treff fra en eksplisitt bestilling av bare treff 1.
                if dynamic && index == 1 {
                    return expr.clone();
                }
                let value = Expr::call(
                    call.clone(),
                    args.iter().cloned().chain([Expr::int(index)]).collect(),
                );
                match name.filter(|_| index == 1) {
                    Some(name) => Expr::assign(name.clone(), None, value),
                    None => value,
                }
            })
            .collect()
    })
}

/// Bare når en eksisterende kurve får flere treff. Nummererte punkter som
/// midlertidig er udefinert, brukes igjen med samme navn og stil.
pub(crate) fn new_intersections(before: &State, state: &State) -> Vec<Expr> {
    if state.dimension != Dimension::Space {
        return vec![];
    }
    let mut missing = Vec::new();
    for obj in state.objects.values().filter(|o| o.kind == ObjectKind::Point3) {
        let Some(Expr::Call { name, args }) = obj.definition.expr() else { continue };
        if args.len() != 2 {
            continue;
        }
        let Ok(old) = before.get(obj.id) else { continue };
        if std::ptr::eq(old, obj.as_ref())
            || old.definition != obj.definition
            || !command::curve_intersection(state, args)
        {
            continue;
        }
        let Some(count) = command::solution_count(state, name, args) else { continue };
        if count <= 1 {
            continue;
        }
        let previous = command::solution_count(before, name, args).unwrap_or(1);
        for index in previous + 1..=count {
            let expr =
                Expr::call(name.clone(), args.iter().cloned().chain([Expr::int(index)]).collect());
            if !state.objects.values().any(|o| o.definition.expr() == Some(&expr))
                && !missing.contains(&expr)
            {
                missing.push(expr);
            }
        }
    }
    missing
}

fn invalid(message: Message) -> GeoError {
    GeoError::InvalidExpression(message)
}

/// Typesjekk et 3D-uttrykk. `None` når uttrykket ikke hører til rommet.
pub(crate) fn check(state: &State, expr: &Expr) -> Option<Result<Checked, GeoError>> {
    if let Some(shape) = shaped(state, expr) {
        return Some(check_shaped(state, expr, shape));
    }
    let Expr::Call { name, args } = expr else { return None };
    if measure::is_angle(state, name, args) {
        let mut parents = BTreeSet::new();
        return Some(expression::walk(state, expr, &[], &mut parents).map(|()| Checked {
            kind: ObjectKind::Angle,
            parents: parents.into_iter().collect(),
        }));
    }
    command::find(state, name, args).map(|cmd| command::check(state, cmd, args))
}

/// Typen en form i rommet får. Den følger av oppbygningen, også når uttrykket regnes av den
/// symbolske motoren.
pub(crate) fn shaped_kind(state: &State, expr: &Expr) -> Option<ObjectKind> {
    shaped(state, expr).map(|shape| kind_of_shape(expr, &shape))
}

fn kind_of_shape(expr: &Expr, shape: &Shaped<'_>) -> ObjectKind {
    match shape {
        Shaped::Point(_) => ObjectKind::Point3,
        Shaped::Equation => match expr {
            Expr::Equation { lhs, rhs } if polynomial::is_linear(lhs, rhs, &polynomial::PLANE) => {
                ObjectKind::Plane
            }
            _ => ObjectKind::Surface,
        },
        Shaped::Curve { .. } => ObjectKind::Curve3,
        Shaped::Surface { .. } => ObjectKind::Surface,
    }
}

fn check_shaped(state: &State, expr: &Expr, shape: Shaped<'_>) -> Result<Checked, GeoError> {
    let mut parents = BTreeSet::new();
    let p = &mut parents;
    let kind = kind_of_shape(expr, &shape);
    match shape {
        Shaped::Point(items) => {
            for item in items {
                expression::walk(state, item, &[], p)?;
            }
        }
        Shaped::Equation => {
            let Expr::Equation { lhs, rhs } = expr else {
                return Err(invalid(msg!("geo.invalidEquation")));
            };
            let bound: Vec<String> = expression::COORDINATES.map(str::to_owned).to_vec();
            expression::walk(state, lhs, &bound, p)?;
            expression::walk(state, rhs, &bound, p)?;
        }
        Shaped::Curve { components, param, range } => {
            let bound = [param.to_owned()];
            for c in components {
                expression::walk(state, c, &bound, p)?;
            }
            for r in range.into_iter().flatten() {
                expression::walk(state, &r, &[], p)?;
            }
        }
        Shaped::Surface { components, params, ranges } => {
            let bound = params.map(str::to_owned);
            for c in components {
                expression::walk(state, c, &bound, p)?;
            }
            for r in ranges.into_iter().flatten().flatten() {
                expression::walk(state, r, &[], p)?;
            }
        }
    }
    Ok(Checked { kind, parents: parents.into_iter().collect() })
}

/// Verdien til et 3D-objekt med et uttrykk.
pub(crate) fn evaluate(state: &State, kind: ObjectKind, expr: &Expr) -> Option<SpaceValue> {
    let env = GeoEnv::new(state);
    if let Some(shape) = shaped(state, expr) {
        return Some(match shape {
            Shaped::Point(items) => SpaceValue::Point(value::eval_triple(items, &env)?),
            Shaped::Equation => match recognize(state, expr, &env)?.kind {
                Kind3::Plane(plane) if kind == ObjectKind::Plane => SpaceValue::Plane(plane),
                Kind3::ImplicitSurface(f) if kind == ObjectKind::Surface => {
                    polynomial::sphere(&written_out(state, &f), &env)
                        .map_or(SpaceValue::Surface, SpaceValue::Sphere)
                }
                _ if kind == ObjectKind::Surface => SpaceValue::Surface,
                _ => return None,
            },
            Shaped::Curve { range, .. } => {
                if let Some([a, b]) = range {
                    let (a, b) = (eval_f64(&a, &env).ok()?, eval_f64(&b, &env).ok()?);
                    (a.is_finite() && b.is_finite() && a < b).then_some(())?;
                }
                SpaceValue::Curve
            }
            Shaped::Surface { ranges, .. } => {
                for [a, b] in ranges.into_iter().flatten() {
                    let (a, b) = (eval_f64(a, &env).ok()?, eval_f64(b, &env).ok()?);
                    (a.is_finite() && b.is_finite() && a < b).then_some(())?;
                }
                SpaceValue::Surface
            }
        });
    }
    if let Expr::Call { name, args } = expr
        && let Some(cmd) = command::find(state, name, args)
    {
        return command::evaluate(state, cmd, args);
    }
    // Regnestykker med punkter og vektorer (`A + 2*[1, 1, 1]`, E88).
    match crate::vectors::value(state, expr)? {
        GeoValue::Space(value) => Some(value),
        _ => None,
    }
}

/// Kjernens gjenkjenning, med de definerte funksjonene satt inn der den ser på oppbygningen.
fn recognize(state: &State, expr: &Expr, env: &dyn Env) -> Option<Input3> {
    classify_with(expr, env, &|e| written_out(state, e))
}

fn written_out(state: &State, expr: &Expr) -> Expr {
    symbolic::written_out(expr, &symbolic::StateLookup(state))
}

/// Slaget en skjæring i rommet har nå: snittet mellom en kule og tangentplanet er et punkt, og tre
/// plan kan ha en linje felles, så lenge tallene gir det.
pub(crate) fn crossing_kind(kind: ObjectKind, value: &GeoValue) -> ObjectKind {
    match (kind, value) {
        (ObjectKind::Circle3, GeoValue::Space(SpaceValue::Point(_))) => ObjectKind::Point3,
        (ObjectKind::Point3, GeoValue::Space(SpaceValue::Line(_))) => ObjectKind::Line3,
        _ => kind,
    }
}

/// Slaget kommandoene regner med: slaget figuren har nå ([`crossing_kind`]), og en flate gitt ved
/// likningen til en kule er en kule.
pub(crate) fn kind_of(kind: ObjectKind, value: &GeoValue) -> ObjectKind {
    match value {
        GeoValue::Space(SpaceValue::Sphere(_)) => ObjectKind::Sphere,
        _ => crossing_kind(kind, value),
    }
}

/// Det kjernen skal tesselere for en flate eller kurve gitt ved et uttrykk.
pub(crate) fn kind3(state: &State, expr: &Expr, env: &dyn Env) -> Option<Kind3> {
    let owned = |c: [&Expr; 3]| c.map(Expr::clone);
    Some(match shaped(state, expr) {
        Some(Shaped::Curve { components, param, range }) => Kind3::ParametricCurve {
            components: owned(components),
            param: param.to_owned(),
            range: range.map(|r| r.map(Cow::into_owned)),
        },
        Some(Shaped::Surface { components, params, ranges }) => Kind3::ParametricSurface {
            components: owned(components),
            params: params.map(str::to_owned),
            ranges: ranges.map(|r| r.map(|r| r.map(Expr::clone))),
        },
        Some(Shaped::Point(_)) => return None,
        // Likninger og funksjoner av to variabler gjenkjennes av kjernen.
        Some(Shaped::Equation) | None => {
            recognize(state, expr, env).map(|Input3 { kind, .. }| kind)?
        }
    })
}

/// Punktet på en kurve i rommet for `t`; `NaN` der den ikke er definert.
pub(crate) fn curve_at(components: &[Expr; 3], param: &str, env: &dyn Env, t: f64) -> [f64; 3] {
    let at = BindVar { name: param, value: t, parent: env };
    components.each_ref().map(|c| eval_f64(c, &at).unwrap_or(f64::NAN))
}

/// Koordinatene, parameteren og parameterområdet til en kurve i rommet; `None` for andre former, og
/// når grensene ikke er tall nå.
pub(crate) fn curve3<'a>(
    expr: &Expr,
    kind: &'a Kind3,
    env: &dyn Env,
) -> Option<(&'a [Expr; 3], &'a str, crate::graph::reach::Range)> {
    let Kind3::ParametricCurve { components, param, range } = kind else { return None };
    let number = |e: &Expr| eval_f64(e, env).ok().filter(|v| v.is_finite());
    let ends = match range {
        Some([from, to]) => (number(from)?, number(to)?),
        None => crate::graph::reach::standard(),
    };
    Some((
        components,
        param,
        crate::graph::reach::Range { ends, free: expression::free_ends(expr) },
    ))
}

/// Navnene uttrykket må finne blant objektene, når formen binder egne variabler. `None` ellers.
pub(crate) fn free_names(expr: &Expr) -> Option<BTreeSet<String>> {
    let (components, bound, ranges): (_, Vec<&str>, Vec<Cow<'_, Expr>>) =
        match (expr, shaped_syntax(expr)?) {
            (Expr::Call { .. }, Shaped::Curve { components, param, range }) => {
                (components, vec![param], range.into_iter().flatten().collect())
            }
            (Expr::Call { .. }, Shaped::Surface { components, params, ranges }) => {
                let ranges = ranges.into_iter().flatten().flatten().map(Cow::Borrowed).collect();
                (components, params.to_vec(), ranges)
            }
            _ => return None,
        };
    let mut names: BTreeSet<String> = components.iter().flat_map(|c| c.free_symbols()).collect();
    for b in bound {
        names.remove(b);
    }
    names.extend(ranges.iter().flat_map(|r| r.free_symbols()));
    for coordinate in expression::COORDINATES {
        names.remove(coordinate);
    }
    Some(names)
}

/// Gi nytt navn i en parameterform uten å røre parameterne. `None` for andre uttrykk.
pub(crate) fn rename(
    expr: &mut Expr,
    old: &str,
    new: &str,
    bound: &[String],
) -> Option<Result<(), GeoError>> {
    let params: Vec<String> = match (&*expr, shaped_syntax(expr)?) {
        (Expr::Call { .. }, Shaped::Curve { param, .. }) => vec![param.to_owned()],
        (Expr::Call { .. }, Shaped::Surface { params, .. }) => params.map(str::to_owned).to_vec(),
        _ => return None,
    };
    let Expr::Call { args, .. } = expr else { return None };
    let mut inner = bound.to_vec();
    inner.extend(params.iter().cloned());
    // Intervallgrensene er de to argumentene etter hver parameter.
    let mut in_range = 0;
    for arg in args {
        if matches!(arg, Expr::Symbol(s) if params.contains(s)) && in_range == 0 {
            in_range = 2;
            continue;
        }
        let scope = if in_range > 0 { bound } else { &inner };
        in_range = i32::max(in_range - 1, 0);
        if let Err(e) = expression::rename_references(arg, old, new, scope) {
            return Some(Err(e));
        }
    }
    Some(Ok(()))
}

/// Koordinatene i et punkt skrevet rett ut: `(1, -2, 0.5)`.
fn literal_point(expr: &Expr) -> Option<[f64; 3]> {
    let [x, y, z] = triple(expr)?;
    Some([literal_value(x)?, literal_value(y)?, literal_value(z)?])
}

/// Et fritt punkt i rommet, som kan dras.
pub(crate) fn is_free_point(definition: &Definition) -> bool {
    matches!(definition, Definition::Expression(e) if literal_point(e).is_some())
}

/// Uttrykket for et fritt punkt.
pub(crate) fn point_expr([x, y, z]: [f64; 3]) -> Result<Expr, GeoError> {
    Ok(Expr::Tuple(vec![literal(x)?, literal(y)?, literal(z)?]))
}

impl Construction {
    /// Kan objektet dras i rommet?
    pub fn is_free_point3(&self, id: ObjectId) -> bool {
        self.get(id).is_some_and(|o| !o.style.look.fixed && is_free_point(&o.definition))
    }

    /// Parameteren og området punktene i en skjæring med en kurve i rommet er fra, når det kan finnes
    /// flere utenfor. `None` når alle er funnet, og for andre objekter.
    pub fn curve_search(&self, id: ObjectId) -> Option<(String, f64, f64)> {
        self.curve_crossing(id)?.searched
    }

    pub(crate) fn curve_crossing(&self, id: ObjectId) -> Option<crossing::Hits> {
        crossing::of_object(&self.state, self.get(id)?.definition.expr()?)
    }

    /// Er det en skjæring i `expr` der tallene ligger for tett til at figuren kan avgjøre den, så den
    /// ikke har verdi?
    pub fn crossing_too_close(&self, expr: &Expr) -> bool {
        too_close(&self.state, expr)
    }

    /// Flytt et fritt punkt, eller punktet på en kurve, i rommet. Legg hele bevegelsen i en gruppe for ett angresteg.
    pub fn drag_point3(&mut self, id: ObjectId, to: [f64; 3]) -> Result<(), GeoError> {
        if !to.iter().all(|v| v.is_finite()) {
            return Err(GeoError::InvalidDefinition(msg!("geo.finite")));
        }
        if !self.is_movable_point3(id) {
            return Err(GeoError::NotDraggable);
        }
        if let Some(slider) = curve_point::slider_of(&self.state, self.state.get(id)?) {
            return self.edit(|state| {
                curve_point::drag(state, id, slider, &to)?;
                state.recompute(&[id]);
                Ok(())
            });
        }
        self.edit(|state| {
            let object = state.get_mut(id)?;
            object.definition = moved(&object.definition, &to)?;
            state.recompute(&[id]);
            Ok(())
        })
    }
}
