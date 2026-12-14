//! Argumenter skrevet rett inn: `Linje((0, 2), (1, 2))`, `Parabel(F, y = 2)`,
//! `Skjæring(Linje(A, B), Sirkel(C, 2))`.
//!
//! Kommandoene viser til objekter med id. Et skrevet argument blir derfor et midlertidig objekt i en
//! **kladd** av tilstanden, og den vanlige typesjekken, utregningen og lagringsformen brukes der.
//! Definisjonen som beholdes ([`InlineDef`]) er kommandoen med argumentene slik de er skrevet; det
//! lages ingen skjulte objekter. Se docs/ARCHITECTURE.md.

use std::cell::Cell;
use std::collections::BTreeSet;
use std::sync::Arc;

use serde::{Deserialize, Serialize};
use skolecas_expr::Expr;

use crate::command;
use crate::compute::{self, analyze};
use crate::construction::{GeoObject, State, literal};
use crate::expression::{self, Checked};
use crate::graph::Flags;
use crate::{Definition, GeoError, GeoValue, ObjectId, ObjectKind, Point2, Style};
use crate::{fit, lists};

/// Id-er herfra og opp er midlertidige og finnes bare i kladder.
const TEMPORARY: u64 = 1 << 62;
/// Verktøydefinisjonen som kan dras langs bæreren sin.
const POINT_ON_OBJECT: &str = "PointOnObject";

/// En kommando der noen av objektargumentene er skrevet rett inn.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct InlineDef {
    /// Variantnavnet kommandoen lagres med, f.eks. `LineThrough`.
    pub(crate) tag: String,
    /// Argumentene i lagringsrekkefølge, som en liste. Objekter står med navn, skrevne argumenter
    /// som uttrykk.
    pub(crate) args: Expr,
}

impl InlineDef {
    pub(crate) fn new(tag: &str, args: Vec<Expr>) -> Self {
        InlineDef { tag: tag.to_owned(), args: Expr::List(args) }
    }

    /// Variantnavnet i verktøydefinisjonen.
    pub fn tool(&self) -> &str {
        &self.tag
    }

    /// Slutter argumentene med intervallet et grafpunkt søkes i?
    pub fn searches_interval(&self) -> bool {
        command::is_graph_search(&self.tag)
    }

    /// Se [`Definition::interval_arguments`].
    pub(crate) fn interval_arguments(&self) -> usize {
        if command::ranged_length(&self.tag) == Some(self.arguments().len()) { 2 } else { 0 }
    }

    pub(crate) fn arguments(&self) -> &[Expr] {
        match &self.args {
            Expr::List(items) => items,
            _ => &[],
        }
    }

    /// Et punkt bundet til en skrevet kurve; det kan dras langs den.
    pub(crate) fn is_point_on_object(&self) -> bool {
        self.tag == POINT_ON_OBJECT
    }

    /// Et punkt på en skrevet kurve uten parameteren, så to plasser på samme kurve er like.
    pub(crate) fn without_parameter(&self) -> InlineDef {
        self.with_parameter(Expr::int(0))
    }

    /// Punktet på samme skrevne kurve med parameteren `t`.
    pub(crate) fn with_parameter(&self, t: Expr) -> InlineDef {
        let mut args = self.arguments().to_vec();
        if let Some(slot) = args.get_mut(1) {
            *slot = t;
        }
        InlineDef::new(&self.tag, args)
    }
}

/// Er objektet en midlertidig del av et skrevet argument?
pub(crate) fn is_temporary(id: ObjectId) -> bool {
    id.0 >= TEMPORARY
}

/// Id-er gjenbrukes aldri, så søk som huskes på tvers av kladder ikke blandes.
fn next_id() -> ObjectId {
    thread_local! {
        static NEXT: Cell<u64> = const { Cell::new(TEMPORARY) };
    }
    NEXT.with(|next| {
        let id = next.get();
        next.set(id + 1);
        ObjectId(id)
    })
}

/// Legg et midlertidig objekt i kladden og regn det ut. Gir navnet.
pub(crate) fn add_temporary(
    scratch: &mut State,
    mut definition: Definition,
) -> Result<(String, Flags), GeoError> {
    let analysis = analyze(scratch, &definition)?;
    let id = next_id();
    // Navnet kan ikke skrives inn, så det kolliderer aldri med brukerens navn.
    let name = format!("\u{2}{}", id.0 - TEMPORARY);
    if let Some(Expr::Assign { name: own, .. }) = definition.expr_mut() {
        own.clone_from(&name);
    }
    let object = GeoObject {
        id,
        name: name.clone(),
        style: Style::for_kind(analysis.kind, false),
        definition,
        kind: analysis.kind,
        value: GeoValue::Undefined,
        auxiliary: true,
        slider: None,
        parents: analysis.parents,
        derived: None,
        named: false,
        incomplete: false,
        approximate: false,
    };
    scratch.temporary_names.insert(name.clone(), id);
    scratch.objects.insert(id, Arc::new(object));
    let flags = scratch.refresh(id);
    Ok((name, flags))
}

/// Et skrevet uttrykk som definisjon: et punkt, en likning, et tall – eller en funksjon av `x`.
fn expression_definition(state: &State, arg: &Expr) -> Definition {
    let structural = crate::space::is_space_value(state, arg)
        || expression::is_region(arg)
        || expression::curve_parts(arg).is_some()
        || matches!(arg, Expr::List(_) | Expr::Text(_) | Expr::Tuple(_));
    // En regresjon er en funksjon av x.
    if structural || !lists::uses_x(arg) && fit::model_of(arg).is_none() {
        return Definition::Expression(arg.clone());
    }
    Definition::Expression(Expr::assign(String::new(), Some(vec!["x".to_owned()]), arg.clone()))
}

/// Gjør et skrevet argument til et midlertidig objekt. Gir navnet i kladden og den entydige
/// skrivemåten: en nøstet kommando får med løsningsnummeret, så den tolkes likt senere.
pub(crate) fn materialize(scratch: &mut State, arg: &Expr) -> Result<(String, Expr), GeoError> {
    materialize_flagged(scratch, arg).map(|(name, written, _)| (name, written))
}

/// [`materialize`] og hva grafsøkene i det midlertidige objektet meldte.
fn materialize_flagged(scratch: &mut State, arg: &Expr) -> Result<(String, Expr, Flags), GeoError> {
    if let Expr::Call { name, args } = arg
        && command::takes(scratch, name, args)
    {
        match command::nested(scratch, name, args) {
            Ok((definition, canonical)) => {
                let (name, flags) = add_temporary(scratch, definition)?;
                return Ok((name, canonical, flags));
            }
            // `Avstand(A, B)` og lignende er også funksjoner i uttrykk.
            Err(e) => {
                if !command::also_expression(scratch, name, args) {
                    return Err(e);
                }
                let definition = expression_definition(scratch, arg);
                return match add_temporary(scratch, definition) {
                    Ok((temporary, flags)) => Ok((temporary, arg.clone(), flags)),
                    Err(_) => Err(e),
                };
            }
        }
    }
    let definition = expression_definition(scratch, arg);
    let (name, flags) = add_temporary(scratch, definition)?;
    Ok((name, arg.clone(), flags))
}

/// Kladden med de skrevne argumentene som objekter, og kommandoen uttrykt med id-er der. Gir også
/// hva grafsøkene i argumentene meldte.
fn build(state: &State, def: &InlineDef) -> Result<(State, Definition, Flags), GeoError> {
    let mut scratch = state.draft();
    let mut flags = Flags::default();
    let args = def
        .arguments()
        .iter()
        .enumerate()
        .map(|(i, arg)| {
            if matches!(arg, Expr::Symbol(_)) || !command::object_slot(&def.tag, i) {
                return Ok(arg.clone());
            }
            let (name, _, found) = materialize_flagged(&mut scratch, arg)?;
            flags = flags.or(found);
            Ok(Expr::Symbol(name))
        })
        .collect::<Result<Vec<_>, GeoError>>()?;
    let plain = command::decode(&scratch, &def.tag, &args)?;
    Ok((scratch, plain, flags))
}

/// Objektene i `state` (ikke de midlertidige) som de nye objektene i kladden bygger på.
fn real_parents(state: &State, scratch: &State, direct: &[ObjectId]) -> Vec<ObjectId> {
    let temporaries: Vec<&GeoObject> = scratch
        .objects
        .temporaries()
        .filter(|(id, _)| !state.objects.contains_key(id))
        .map(|(_, o)| &**o)
        .collect();
    let found: BTreeSet<ObjectId> = temporaries
        .iter()
        .flat_map(|o| o.parents.iter())
        .chain(direct)
        .copied()
        .filter(|id| state.objects.contains_key(id))
        .collect();
    found.into_iter().collect()
}

/// Typen og foreldrene til en kommando med skrevne argumenter.
pub(crate) fn check(state: &State, def: &InlineDef) -> Result<Checked, GeoError> {
    let (scratch, plain, _) = build(state, def)?;
    let analysis = analyze(&scratch, &plain)?;
    Ok(Checked { kind: analysis.kind, parents: real_parents(state, &scratch, &analysis.parents) })
}

/// [`crate::graph::limited_search`] for en kommando med skrevne argumenter.
pub(crate) fn limited_search(state: &State, def: &InlineDef) -> Option<(f64, f64)> {
    // Bare søk på grafer har et intervall å si noe om.
    if !def.searches_interval() {
        return None;
    }
    let (scratch, plain, _) = build(state, def).ok()?;
    crate::graph::limited_search(&scratch, &plain)
}

/// Verdien, og hva grafsøkene i argumentene og i selve kommandoen meldte.
pub(crate) fn evaluate(state: &State, def: &InlineDef) -> (Option<GeoValue>, Flags) {
    let Ok((mut scratch, plain, args)) = build(state, def) else { return (None, Flags::default()) };
    let Ok((name, own)) = add_temporary(&mut scratch, plain) else {
        return (None, args);
    };
    (scratch.by_name(&name).ok().map(|o| o.value.clone()), args.or(own))
}

/// Et skrevet argument til en målefunksjon, `Avstand((0, 0), A)`: typen og foreldrene.
pub(crate) fn check_argument(state: &State, arg: &Expr) -> Result<Checked, GeoError> {
    let mut scratch = state.draft();
    let (name, _) = materialize(&mut scratch, arg)?;
    let kind = scratch.by_name(&name)?.kind;
    Ok(Checked { kind, parents: real_parents(state, &scratch, &[]) })
}

/// Verdien av et skrevet argument til en målefunksjon.
pub(crate) fn argument_value(state: &State, arg: &Expr) -> Option<(ObjectKind, GeoValue)> {
    let mut scratch = state.draft();
    let (name, _) = materialize(&mut scratch, arg).ok()?;
    let object = scratch.by_name(&name).ok()?;
    Some((object.kind, object.value.clone()))
}

/// Verdien av den skrevne kurven et punkt ligger på.
pub(crate) fn carrier(state: &State, def: &InlineDef) -> Option<GeoValue> {
    let (scratch, plain, _) = build(state, def).ok()?;
    let Definition::PointOnObject { object, .. } = plain else { return None };
    scratch.get(object).ok().map(|o| o.value.clone())
}

/// Nytt argumentsett etter at et punkt på en skrevet kurve er dratt mot `target`.
pub(crate) fn dragged(state: &State, def: &InlineDef, target: Point2) -> Option<InlineDef> {
    if !def.is_point_on_object() {
        return None;
    }
    let (scratch, plain, _) = build(state, def).ok()?;
    let Definition::PointOnObject { object, .. } = plain else { return None };
    let param = compute::project(&scratch.get(object).ok()?.value, target)?;
    let mut args = def.arguments().to_vec();
    *args.get_mut(1)? = literal(param).ok()?;
    Some(InlineDef::new(&def.tag, args))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Construction;

    /// En kladd for skrevne argumenter kopierer verken objekt- eller navnetabellen (de vokser med
    /// konstruksjonen, og hvert skrevet argument lager en kladd ved hver omregning).
    #[test]
    fn a_scratch_shares_the_tables() {
        let mut c = Construction::new();
        let a = c.parse("A = (0, 0)").unwrap();
        c.input(a).unwrap();
        let mut scratch = c.state.draft();
        let written = c.parse("(A + (1, 2))").unwrap();
        let (name, _) = materialize(&mut scratch, &written).unwrap();
        assert!(Arc::ptr_eq(&scratch.names, &c.state.names));
        assert!(scratch.objects.shares_stored(&c.state.objects));
        assert!(scratch.by_name(&name).unwrap().value.as_point().is_some());
        assert_eq!(scratch.objects.len(), c.state.objects.len() + 1);
    }
}
