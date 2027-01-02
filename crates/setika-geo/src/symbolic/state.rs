//! Konstruksjonens objekter sett fra den symbolske motoren.

use super::*;

/// Bare funksjonene settes inn: parameteren i en kurve og tallene den følger, står som navn, så
/// en synlig `t` eller glider ikke fryser kurven (B27).
pub(crate) struct FunctionsOnly<'a> {
    pub state: &'a State,
    pub param: &'a str,
}

impl Lookup for FunctionsOnly<'_> {
    fn binding(&self, name: &str) -> Option<Binding> {
        let function = name != self.param
            && self.state.by_name(name).is_ok_and(|o| o.kind == ObjectKind::Function);
        function.then(|| StateLookup(self.state).binding(name)).flatten()
    }
}

/// Konstruksjonens objekter sett fra den symbolske motoren.
pub(crate) struct StateLookup<'a>(pub &'a State);

/// Som [`StateLookup`], men med forskriftene slik de er skrevet: i gradmodus står `sin(x)`, ikke
/// `sin(x°)`. Figuren regner selv i grader, så en forskrift den skal lese, settes sammen herfra.
pub(crate) struct AsWritten<'a>(pub &'a State);

impl Lookup for AsWritten<'_> {
    fn binding(&self, name: &str) -> Option<Binding> {
        StateLookup(self.0).written(name)
    }

    fn hook(&self, name: &str, args: &[Expr]) -> Option<Expr> {
        StateLookup(self.0).hook(name, args)
    }

    fn defines(&self, name: &str) -> bool {
        StateLookup(self.0).defines(name)
    }

    fn is_list(&self, name: &str) -> bool {
        StateLookup(self.0).is_list(name)
    }

    fn is_matrix(&self, name: &str) -> bool {
        StateLookup(self.0).is_matrix(name)
    }

    fn definition(&self, name: &str) -> Option<Expr> {
        StateLookup(self.0).definition(name)
    }
}

impl StateLookup<'_> {
    /// Det navnet står for, slik det er skrevet.
    fn written(&self, name: &str) -> Option<Binding> {
        let Ok(object) = self.0.by_name(name) else {
            // En celle i regnearket står for tallet i den.
            if !crate::sheet::refers_to_cell(self.0, name) {
                return None;
            }
            let value = crate::sheet::cell_value(self.0, name).and_then(|v| number(v).ok());
            return Some(value.map_or(Binding::Unusable, Binding::Value));
        };
        let derived = object.derived.is_some();
        let binding = match (object.kind, object.effective_expr()) {
            // En kommando (`Deriver`, `Forenkle`) har mistet et krav i svaret: definisjonen regnes ut
            // der den brukes, så `f'(-1)` med `f(x) := ln(x)` ikke er `1/x` i -1.
            (
                ObjectKind::Function | ObjectKind::Curve | ObjectKind::Curve3,
                Some(Expr::Assign { params: Some(p), .. }),
            ) if !object.lost.is_empty() && object.value.is_defined() => {
                let pieces = match object.definition.expr()? {
                    Expr::Assign { pieces, .. } => pieces.clone(),
                    value => vec![Piece::plain(value.clone())],
                };
                Binding::Function { params: p.clone(), pieces }
            }
            // Kurvefunksjonene (`r(t) := [x(t), y(t)]`) er funksjoner, selv om de tegnes som kurver.
            (kind, Some(e @ Expr::Assign { params: Some(p), pieces, .. }))
                if (kind == ObjectKind::Function || e.curve_function().is_some())
                    && object.value.is_defined() =>
            {
                Binding::Function { params: p.clone(), pieces: if_pieces(p, pieces) }
            }
            (ObjectKind::Function, _) => Binding::Unusable,
            (ObjectKind::Matrix, Some(e @ Expr::Matrix(_))) => Binding::Value(e.clone()),
            (ObjectKind::Matrix, _) => Binding::Unusable,
            // `Punkter(sted)`: punktene som liste.
            (ObjectKind::Locus, _) => {
                crate::paths::point_list(&object.value).map_or(Binding::Unusable, Binding::Value)
            }
            // Uttrykk settes inn slik de er skrevet, så `1/3` og `√2` forblir eksakte.
            (ObjectKind::Number | ObjectKind::Angle | ObjectKind::List, Some(e))
                if !derived || object.value.is_defined() =>
            {
                // Vektorregningen skrevet ut, så motoren ikke møter vektorene.
                Binding::Value(vectors::scalar(self.0, e).into_owned())
            }
            (
                ObjectKind::Line | ObjectKind::Equation | ObjectKind::Conic,
                Some(e @ Expr::Equation { .. }),
            ) => Binding::Value(e.clone()),
            _ => match value_expr(&object.value) {
                // Målte vinkler står for det tallet brukeren ser.
                Some(_) if self.0.degrees && object.kind == ObjectKind::Angle => object
                    .value
                    .as_number()
                    .and_then(|v| number(v.to_degrees()).ok())
                    .map_or(Binding::Unusable, Binding::Value),
                Some(e) => Binding::Value(e),
                None => Binding::Unusable,
            },
        };
        Some(binding)
    }
}

impl Lookup for StateLookup<'_> {
    fn binding(&self, name: &str) -> Option<Binding> {
        // Motoren regner i radianer, også når definisjonene er skrevet i grader. (En celle i
        // regnearket er et tall, og blir den samme.)
        Some(match self.written(name)? {
            Binding::Function { params, pieces } if self.0.degrees => Binding::Function {
                params,
                pieces: pieces
                    .iter()
                    .map(|p| {
                        Piece::new(
                            angles::radian_form(&p.value),
                            p.condition.as_ref().map(angles::radian_form),
                        )
                    })
                    .collect(),
            },
            Binding::Value(e) if self.0.degrees => Binding::Value(angles::radian_form(&e)),
            other => other,
        })
    }

    fn hook(&self, name: &str, args: &[Expr]) -> Option<Expr> {
        // `|u|` og vinkelen mellom skrevne tallpar regnes eksakt av motoren, ikke hentet som
        // flyttall.
        if !expression::is_hook(name) || vectors::is_literal_angle(name, args) {
            return None;
        }
        let value = GeoEnv::new(self.0).call_expr(name, args)?;
        number(value.ok()?).ok()
    }

    fn defines(&self, name: &str) -> bool {
        self.0.by_name(name).is_ok()
    }

    fn is_list(&self, name: &str) -> bool {
        self.0.by_name(name).is_ok_and(|o| o.kind == ObjectKind::List)
    }

    fn is_matrix(&self, name: &str) -> bool {
        self.0.by_name(name).is_ok_and(|o| o.kind == ObjectKind::Matrix)
    }

    fn exact_point(&self, name: &str) -> Option<Expr> {
        let object = self.0.by_name(name).ok().filter(|o| o.kind == ObjectKind::Point)?;
        let known = !expression::measured(self.0, object.id, &mut Default::default());
        let point = known.then(|| crate::graph::given_point(self.0, object.id))??;
        Some(Expr::Tuple(point.to_vec()))
    }

    fn definition(&self, name: &str) -> Option<Expr> {
        self.0.by_name(name).ok()?.definition.expr().cloned()
    }
}

/// Kravene en kommando i den utregnede funksjonen `object` har mistet ([`lost_by_command`]).
pub(crate) fn lost_in(state: &State, object: &crate::GeoObject) -> Vec<Expr> {
    let Some(Ok(Expr::Assign { params: Some(params), pieces, .. })) = &object.derived else {
        return Vec::new();
    };
    let [computed] = pieces.as_slice() else { return Vec::new() };
    let Some(written) = object.definition.expr() else { return Vec::new() };
    let body = written.assigned_value().unwrap_or(written);
    let body = if state.degrees { angles::radian_form(body) } else { body.clone() };
    lost_by_command(&body, params, computed.condition.as_ref(), &StateLookup(state))
}

/// Definisjonene i konstruksjonen, slik den symbolske motoren ser dem.
pub fn lookup(construction: &Construction) -> impl Lookup + '_ {
    StateLookup(&construction.state)
}

/// Verdien av et konstruert objekt som uttrykk.
pub(crate) fn value_expr(value: &crate::GeoValue) -> Option<Expr> {
    use crate::GeoValue as V;
    let pair = |x: f64, y: f64| Some(Expr::Tuple(vec![number(x).ok()?, number(y).ok()?]));
    match value {
        V::Space(crate::SpaceValue::Point(p)) => {
            Some(Expr::Tuple(vec![number(p.x).ok()?, number(p.y).ok()?, number(p.z).ok()?]))
        }
        V::Space(crate::SpaceValue::Vector { start, end }) => Some(Expr::vector(vec![
            number(end.x - start.x).ok()?,
            number(end.y - start.y).ok()?,
            number(end.z - start.z).ok()?,
        ])),
        V::Point(p) => pair(p.x, p.y),
        V::Vector { start, end } => {
            Some(Expr::vector(vec![number(end.x - start.x).ok()?, number(end.y - start.y).ok()?]))
        }
        V::List(items) => items.iter().map(value_expr).collect::<Option<_>>().map(Expr::List),
        other => number(other.as_number()?).ok(),
    }
}
