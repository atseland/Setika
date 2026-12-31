//! Validering av et uttrykk mot konstruksjonen: foreldre, frie navn og omdøping av henvisninger.

use super::hooks::{Hook, Measurement};
use super::hooks::{hook, is_hook};
use super::parts::{
    coordinate_names, curve_parts, domain_range, is_linear_equation, is_region, text_parts,
    uses_coordinates,
};
use super::{COORDINATES, is_curve, text_command};
use crate::construction::State;
use crate::distributions;
use crate::engines::engines;
use crate::symbolic::{self, StateLookup};
use crate::{GeoError, ObjectId, ObjectKind};
use setika_expr::Message;
use setika_expr::msg;
use setika_expr::{BinaryOp, Expr, UnaryOp, is_builtin_function};
use std::collections::BTreeSet;

/// Resultatet av å validere et uttrykk mot konstruksjonen.
pub(crate) struct Checked {
    pub kind: ObjectKind,
    pub parents: Vec<ObjectId>,
}

pub(crate) fn invalid(message: Message) -> GeoError {
    GeoError::InvalidExpression(message)
}

/// Valider et frittstående uttrykk (et objekts definisjon).
pub(crate) fn check(state: &State, expr: &Expr) -> Result<Checked, GeoError> {
    // Først: hører uttrykket til rommet konstruksjonen tolker i?
    crate::space::gate(state, expr)?;
    if symbolic::contains(expr, &StateLookup(state)) {
        return symbolic::check(state, expr);
    }
    if let Some(checked) = engines().find_map(|engine| engine.check(state, expr)) {
        return checked;
    }
    let mut parents = BTreeSet::new();
    let p = &mut parents;
    let kind = match expr {
        Expr::Assign { params: Some(params), pieces, .. } => {
            let distinct = params.iter().enumerate().all(|(i, p)| !params[..i].contains(p));
            if params.is_empty() || !distinct {
                return Err(invalid(msg!("geo.functionVariables")));
            }
            // `r(t) := [x(t), y(t)]` og punktformen er en kurve, ikke en tallfunksjon (B27).
            let curve = expr.curve_function().filter(|f| f.coordinates.len() == 2);
            for piece in pieces {
                if let Some(curve) = &curve {
                    for coordinate in curve.coordinates {
                        walk(state, coordinate, params, p)?;
                    }
                } else {
                    walk(state, &piece.value, params, p)?;
                }
                // Grensene i definisjonsmengden (`0 <= x <= a`) er også avhengigheter.
                if let Some(condition) = &piece.condition {
                    walk(state, condition, params, p)?;
                }
            }
            match curve {
                Some(curve) => {
                    domain_range(curve.domain, curve.param)
                        .map_err(|()| invalid(msg!("geo.invalidCurve")))?;
                    ObjectKind::Curve
                }
                None => ObjectKind::Function,
            }
        }
        Expr::Tuple(items) if items.len() == 2 => {
            for item in items {
                walk(state, item, &[], p)?;
            }
            ObjectKind::Point
        }
        Expr::Text(text) => {
            // Verdiene teksten viser, er foreldre.
            crate::text::parents(state, text, p);
            ObjectKind::Text
        }
        e if text_parts(e).is_some() => {
            let parts = text_parts(e).ok_or_else(|| invalid(msg!("geo.invalidText")))?;
            crate::text::parents(state, parts.text, p);
            match parts.at {
                Expr::Tuple(items) if items.len() == 2 => {
                    for item in items {
                        walk(state, item, &[], p)?;
                    }
                }
                Expr::Symbol(name) if state.by_name(name)?.kind == ObjectKind::Point => {
                    p.insert(state.by_name(name)?.id);
                }
                _ => return Err(invalid(msg!("geo.textPosition"))),
            }
            ObjectKind::Text
        }
        Expr::Call { name, .. } if text_command(name).is_some() => {
            return Err(invalid(msg!("geo.textForm")));
        }
        Expr::Equation { lhs, rhs } => {
            if !uses_coordinates(expr) {
                return Err(invalid(msg!("geo.equationVariables")));
            }
            let bound = coordinate_names();
            walk(state, lhs, &bound, p)?;
            walk(state, rhs, &bound, p)?;
            if is_linear_equation(expr) {
                ObjectKind::Line
            } else if crate::conic::is_conic_equation(expr) {
                ObjectKind::Conic
            } else {
                ObjectKind::Equation
            }
        }
        e if is_region(e) => {
            walk(state, e, &coordinate_names(), p)?;
            ObjectKind::Inequality
        }
        e if crate::ode::is_call(e) => return crate::ode::check(state, e),
        e if curve_parts(e).is_some() => {
            let curve = curve_parts(e).ok_or_else(|| invalid(msg!("geo.invalidCurve")))?;
            let bound = [curve.param.to_owned()];
            walk(state, curve.x, &bound, p)?;
            walk(state, curve.y, &bound, p)?;
            walk(state, curve.from, &[], p)?;
            walk(state, curve.to, &[], p)?;
            ObjectKind::Curve
        }
        Expr::Call { name, .. } if is_curve(name) => {
            return Err(invalid(msg!("geo.curveForm")));
        }
        other => {
            walk(state, other, &[], p)?;
            match other {
                Expr::Unary { op: UnaryOp::Degree, .. } => ObjectKind::Angle,
                // Vinkelen mellom to vektorer.
                Expr::Call { name, args } if hook(name) == Some(Hook::Angle) && args.len() == 2 => {
                    ObjectKind::Angle
                }
                _ => ObjectKind::Number,
            }
        }
    };
    Ok(Checked { kind, parents: parents.into_iter().collect() })
}

/// Valider et uttrykk som må gi et tall.
pub(crate) fn check_numeric(state: &State, expr: &Expr) -> Result<Checked, GeoError> {
    let mut parents = BTreeSet::new();
    walk(state, expr, &[], &mut parents)?;
    Ok(Checked { kind: ObjectKind::Number, parents: parents.into_iter().collect() })
}

pub(crate) fn walk(
    state: &State,
    expr: &Expr,
    bound: &[String],
    parents: &mut BTreeSet<ObjectId>,
) -> Result<(), GeoError> {
    // Vektorregning og listekommandoer.
    for engine in engines() {
        if engine.walk(state, expr, bound, parents)? {
            return Ok(());
        }
    }
    // En likhet kan stå som vilkår i `If` og i logiske uttrykk.
    let conditions: Vec<(&Expr, bool)> = match expr {
        Expr::Call { name, args } if name == "If" => {
            args.iter().enumerate().map(|(i, a)| (a, i % 2 == 0 && i + 1 < args.len())).collect()
        }
        Expr::Binary { op: BinaryOp::And | BinaryOp::Or, lhs, rhs } => {
            vec![(&**lhs, true), (&**rhs, true)]
        }
        Expr::Unary { op: UnaryOp::Not, expr } => vec![(&**expr, true)],
        _ => Vec::new(),
    };
    if !conditions.is_empty() {
        for (part, is_test) in conditions {
            match part {
                Expr::Equation { lhs, rhs } if is_test => {
                    walk(state, lhs, bound, parents)?;
                    walk(state, rhs, bound, parents)?;
                }
                other => walk(state, other, bound, parents)?,
            }
        }
        return Ok(());
    }
    match expr {
        Expr::Number(_) | Expr::Constant(_) => {}
        Expr::Unary { expr, .. } => walk(state, expr, bound, parents)?,
        Expr::Binary { lhs, rhs, .. } | Expr::Relation { lhs, rhs, .. } => {
            walk(state, lhs, bound, parents)?;
            walk(state, rhs, bound, parents)?;
        }
        Expr::Symbol(name) => {
            // En celle i regnearket er ingen forelder; se [`crate::sheet`].
            if !bound.contains(name) && !crate::sheet::refers_to_cell(state, name) {
                let object = state.by_name(name)?;
                if !object.kind.is_numeric() {
                    return Err(GeoError::WrongType { name: name.clone(), found: object.kind });
                }
                parents.insert(object.id);
            }
        }
        Expr::Call { name, args } => {
            if let Some(h) = hook(name) {
                let mut kinds = Vec::new();
                for arg in args {
                    // `Volum(Kube(A, B))`.
                    if let Some(nested) = crate::space::check_nested(state, arg) {
                        let nested = nested?;
                        parents.extend(nested.parents);
                        kinds.push(nested.kind);
                        continue;
                    }
                    // `Avstand((0, 0), A)`; ikke inne i funksjoner, der
                    // argumentet ville blitt laget på nytt for hver `x`.
                    if bound.is_empty() && !matches!(arg, Expr::Symbol(_)) {
                        let written = crate::inline::check_argument(state, arg)?;
                        parents.extend(written.parents);
                        kinds.push(match written.kind {
                            ObjectKind::Surface => crate::inline::argument_value(state, arg)
                                .map_or(written.kind, |(k, v)| crate::space::kind_of(k, &v)),
                            kind => kind,
                        });
                        continue;
                    }
                    let Expr::Symbol(s) = arg else {
                        return Err(GeoError::InvalidExpression(msg!(
                            "geo.objectNames",
                            name = name
                        )));
                    };
                    if bound.contains(s) {
                        return Err(GeoError::InvalidExpression(msg!(
                            "geo.boundVariable",
                            name = name,
                            variable = s
                        )));
                    }
                    let object = state.by_name(s)?;
                    parents.insert(object.id);
                    kinds.push(crate::space::kind_of(object.kind, &object.value));
                }
                if !h.accepts(&kinds) && super::is_angle_of_pieces(state, name, args) {
                    return Err(GeoError::InvalidExpression(msg!(
                        "geo.angleOfPieces",
                        name = name
                    )));
                }
                if !h.accepts(&kinds) {
                    return Err(GeoError::InvalidExpression(msg!(
                        "geo.notTheseObjects",
                        name = name
                    )));
                }
                return Ok(());
            }
            if state.by_name(name).is_err() && distributions::is_call(name, args.len()) {
                // Et tall der `kumulativ` står, gir samme melding som i CAS (E24).
                let command = setika_num::distribution_command(name);
                if let Some(message) = command.and_then(|c| c.flag_error(name, args)) {
                    return Err(invalid(message));
                }
                for (position, arg) in args.iter().enumerate() {
                    // `sann` på plassen til `kumulativ` er ikke et objektnavn.
                    let flag = distributions::flag_argument(name, position, arg)
                        .is_some_and(|word| state.by_name(word).is_err());
                    if !flag {
                        walk(state, arg, bound, parents)?;
                    }
                }
                return Ok(());
            }
            if state.by_name(name).is_err() && setika_num::distribution_command(name).is_some() {
                return Err(GeoError::Arity(name.clone()));
            }
            if !is_builtin_function(name) {
                let object =
                    state.by_name(name).map_err(|_| GeoError::UnknownFunction(name.clone()))?;
                let arity = match object.definition.expr() {
                    Some(Expr::Assign { params: Some(p), .. }) => p.len(),
                    _ => {
                        return Err(GeoError::WrongType { name: name.clone(), found: object.kind });
                    }
                };
                if arity != args.len() {
                    return Err(GeoError::Arity(name.clone()));
                }
                parents.insert(object.id);
            }
            for a in args {
                walk(state, a, bound, parents)?;
            }
        }
        _ => return Err(invalid(msg!("geo.notNumberExpression"))),
    }
    Ok(())
}

/// Navnene uttrykket må finne blant objektene: symboler som ikke er bundet av en funksjon, en
/// kurve eller en likning.
pub(crate) fn free_names(expr: &Expr) -> BTreeSet<String> {
    // Ordet i `Histogram(a; b, rådata)` er ikke et navn.
    if let Some(call) = crate::paths::without_reading_word(expr) {
        return free_names(&call);
    }
    // Variablene i `f(x, y)` blir aldri glidere.
    if let Some(mut names) = crate::ode::free_names(expr) {
        distributions::flag_names().for_each(|flag| {
            names.remove(flag);
        });
        return names;
    }
    if let Some(names) = crate::space::free_names(expr) {
        return names;
    }
    let mut names = match curve_parts(expr) {
        Some(c) => {
            let mut inner = c.x.free_symbols();
            inner.append(&mut c.y.free_symbols());
            inner.remove(c.param);
            inner.append(&mut c.from.free_symbols());
            inner.append(&mut c.to.free_symbols());
            inner
        }
        None => expr.free_symbols(),
    };
    for coordinate in COORDINATES {
        names.remove(coordinate);
    }
    // `sann` og `usann` skal aldri bli glidere.
    distributions::flag_names().for_each(|flag| {
        names.remove(flag);
    });
    names
}

/// Alle navn på brukerfunksjoner som kalles i uttrykket.
pub(crate) fn called_names(expr: &Expr, out: &mut BTreeSet<String>) {
    if let Expr::Call { name, .. } = expr
        && !is_builtin_function(name)
        && !is_hook(name)
        && setika_num::distribution_command(name).is_none()
    {
        out.insert(name.clone());
    }
    for child in expr.children() {
        called_names(child, out);
    }
}

/// Gi nytt navn til alle henvisninger til et objekt. Bundne variabler røres ikke.
pub(crate) fn rename_references(
    expr: &mut Expr,
    old: &str,
    new: &str,
    bound: &[String],
) -> Result<(), GeoError> {
    let is_bound = |s: &str| bound.iter().any(|b| b == s);
    if let Some(done) = crate::space::rename(expr, old, new, bound) {
        return done;
    }
    match expr {
        // `f'` følger funksjonen `f`.
        Expr::Symbol(s) if s.trim_end_matches('\'') == old && s != old && !is_bound(old) => {
            *s = format!("{new}{}", &s[old.len()..]);
        }
        Expr::Symbol(s) if s == old && !is_bound(old) => {
            if is_bound(new) {
                return Err(GeoError::NameCaptured(new.to_owned()));
            }
            *s = new.to_owned();
        }
        Expr::Call { name, args } if is_curve(name) && args.len() == 5 => {
            let mut inner = bound.to_vec();
            if let Expr::Symbol(param) = &args[2] {
                inner.push(param.clone());
            }
            let (curve, range) = args.split_at_mut(3);
            for a in &mut curve[..2] {
                rename_references(a, old, new, &inner)?;
            }
            for a in range {
                rename_references(a, old, new, bound)?;
            }
        }
        Expr::Call { name, args } => {
            if name.trim_end_matches('\'') == old {
                *name = format!("{new}{}", &name[old.len()..]);
            }
            for a in args {
                rename_references(a, old, new, bound)?;
            }
        }
        // Verdiene en tekst viser.
        Expr::Text(text) => *text = crate::text::rename(text, old, new),
        Expr::Assign { params, pieces, .. } => {
            let params = params.clone().unwrap_or_default();
            for piece in pieces {
                rename_references(&mut piece.value, old, new, &params)?;
                if let Some(condition) = &mut piece.condition {
                    rename_references(condition, old, new, &params)?;
                }
            }
        }
        other => {
            for child in other.children_mut() {
                rename_references(child, old, new, bound)?;
            }
        }
    }
    Ok(())
}
