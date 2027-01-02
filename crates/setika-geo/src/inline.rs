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
use setika_expr::Expr;

use crate::command;
use crate::compute::{self, analyze};
use crate::construction::{GeoObject, State, literal};
use crate::expression::{self, Checked};
use crate::{Definition, GeoError, GeoValue, ObjectId, ObjectKind, Point2, Style};
use crate::{fit, lists, symbolic};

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

    /// Argumentene slik de er lagret, som en liste.
    pub fn written(&self) -> &Expr {
        &self.args
    }

    pub(crate) fn arguments(&self) -> &[Expr] {
        match &self.args {
            Expr::List(items) => items,
            _ => &[],
        }
    }

    /// Et punkt bundet til en skrevet kurve; det kan dras langs den. Et punkt der parameteren
    /// følger et tall som endres ([`Self::follows_number`]), dras ikke: draingen ville skrevet
    /// over tallet (#185).
    pub(crate) fn is_point_on_object(&self) -> bool {
        self.tag == POINT_ON_OBJECT && !self.follows_number()
    }

    /// Følger et argument et tall som endres, som en glider (`PunktPå(f, a)`, #185)?
    pub fn follows_number(&self) -> bool {
        command::driven(&self.tag, self.arguments())
    }

    /// Er parameteren til et punkt på en skrevet kurve (`PunktPå(y = x + 1, 2)`) et tall?
    pub(crate) fn has_number_parameter(&self) -> bool {
        self.is_point_on_object()
            && self
                .arguments()
                .get(1)
                .is_some_and(|t| setika_expr::eval_f64(t, &setika_expr::EmptyEnv).is_ok())
    }

    /// Et punkt på en skrevet kurve uten parameteren, så to plasser på samme kurve er like.
    pub(crate) fn without_parameter(&self) -> InlineDef {
        self.with_parameter(Expr::int(0))
    }

    /// Punktet på samme skrevne kurve med parameteren `t`.
    pub(crate) fn with_parameter(&self, t: Expr) -> InlineDef {
        self.with_argument(1, t)
    }

    /// Samme kommando med argument nr. `i` byttet med `value`.
    pub(crate) fn with_argument(&self, i: usize, value: Expr) -> InlineDef {
        let mut args = self.arguments().to_vec();
        if let Some(slot) = args.get_mut(i) {
            *slot = value;
        }
        InlineDef::new(&self.tag, args)
    }
}

/// Er objektet en midlertidig del av et skrevet argument?
pub(crate) fn is_temporary(id: ObjectId) -> bool {
    id.0 >= TEMPORARY
}

/// Id-er gjenbrukes aldri, så søk som huskes på tvers av kladder ikke blandes. Telleren er
/// tråd-lokal og deles av dokumentene på tråden; den gir bare nye id-er og påvirker ingen svar.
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
) -> Result<String, GeoError> {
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
        lost: Vec::new(),
        split: None,
        named: false,
        incomplete: false,
        approximate: false,
        auto_named: false,
        side: false,
        hidden_with_sides: false,
    };
    scratch.temporary_names.insert(name.clone(), id);
    scratch.objects.insert(id, Arc::new(object));
    scratch.refresh(id);
    Ok(name)
}

/// Et skrevet uttrykk som definisjon: et punkt, en likning, et tall – eller en funksjon av `x`.
fn expression_definition(state: &State, arg: &Expr) -> Definition {
    let x = ["x".to_owned()];
    let lookup = symbolic::StateLookup(state);
    // `y = Forenkle(x^2/x)`: en likning har ingen definisjonsmengde, så når kommandoen har mistet et
    // krav, er den funksjonen på høyre side. I rommet er likningen et plan.
    let height = symbolic::line_function(Some(&x), arg.clone());
    if state.dimension != crate::Dimension::Space
        && height != *arg
        && !symbolic::lost_by_command(&height, &x, None, &lookup).is_empty()
    {
        return Definition::Expression(Expr::assign(String::new(), Some(x.to_vec()), height));
    }
    let structural = crate::space::is_space_value(state, arg)
        || expression::is_region(arg)
        || expression::curve_parts(arg).is_some()
        || matches!(arg, Expr::List(_) | Expr::Text(_) | Expr::Tuple(_));
    if structural {
        return Definition::Expression(arg.clone());
    }
    // `Deriver(f)` nevner ikke `x`, men svaret er en graf.
    if symbolic::contains(arg, &lookup)
        && !lists::uses_x(arg)
        && let Ok(Some(param)) = symbolic::result_parameter(state, arg, &BTreeSet::new())
    {
        return Definition::Expression(Expr::assign(String::new(), Some(vec![param]), arg.clone()));
    }
    // `f + 1` med `f` gitt ved navn er grafen til `f(x) + 1`, som i kommandoene i CAS.
    let arg = symbolic::named_functions_in("x", arg, &symbolic::StateLookup(state));
    // En regresjon er en funksjon av x.
    if !lists::uses_x(&arg) && fit::model_of(&arg).is_none() {
        return Definition::Expression(arg);
    }
    Definition::Expression(Expr::assign(String::new(), Some(vec!["x".to_owned()]), arg))
}

/// Gjør et skrevet argument til et midlertidig objekt. Gir navnet i kladden og den entydige
/// skrivemåten: en nøstet kommando får med løsningsnummeret, så den tolkes likt senere.
pub(crate) fn materialize(scratch: &mut State, arg: &Expr) -> Result<(String, Expr), GeoError> {
    if let Expr::Call { name, args } = arg
        && command::takes(scratch, name, args)
    {
        match command::nested(scratch, name, args) {
            Ok((definition, canonical)) => {
                return Ok((add_temporary(scratch, definition)?, canonical));
            }
            // `Avstand(A, B)` og lignende er også funksjoner i uttrykk. Har kommandoen flere
            // løsninger, er ikke uttrykket (en liste) et av dem (`Tangent((7, 1), c)`).
            Err(e) => {
                if command::has_several(&e) || !command::also_expression(scratch, name, args) {
                    return Err(e);
                }
                let definition = expression_definition(scratch, arg);
                return match add_temporary(scratch, definition) {
                    Ok(temporary) => Ok((temporary, arg.clone())),
                    Err(_) => Err(e),
                };
            }
        }
    }
    let definition = expression_definition(scratch, arg);
    Ok((add_temporary(scratch, definition)?, arg.clone()))
}

/// Kladden med de skrevne argumentene som objekter, og kommandoen uttrykt med id-er der.
fn build(state: &State, def: &InlineDef) -> Result<(State, Definition), GeoError> {
    build_with(state, def, false)
}

/// [`build`]; med `checking` står et tall uten verdi nå som 0 (se [`command::current_values`]).
fn build_with(
    state: &State,
    def: &InlineDef,
    checking: bool,
) -> Result<(State, Definition), GeoError> {
    let mut scratch = state.draft();
    let args = def
        .arguments()
        .iter()
        .enumerate()
        .map(|(i, arg)| {
            if matches!(arg, Expr::Symbol(_)) || !command::object_slot(&def.tag, i) {
                return Ok(arg.clone());
            }
            Ok(Expr::Symbol(materialize(&mut scratch, arg)?.0))
        })
        .collect::<Result<Vec<_>, GeoError>>()?;
    // Et tall som endres, regnes med verdien det har nå (#185).
    let args = command::current_values(&scratch, &def.tag, &args, checking)?;
    let plain = command::decode(&scratch, &def.tag, &args)?;
    Ok((scratch, plain))
}

/// Kladden og definisjonen med id-er for en kommando med skrevne argumenter.
pub(crate) fn plain(state: &State, def: &InlineDef) -> Option<(State, Definition)> {
    build(state, def).ok()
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
/// Tallene som endres, er også foreldre, så punktet regnes på nytt når de endres (#185).
pub(crate) fn check(state: &State, def: &InlineDef) -> Result<Checked, GeoError> {
    // Definisjonen og foreldrene avhenger ikke av verdien tallet har nå (R1).
    let (scratch, plain) = build_with(state, def, true)?;
    let analysis = analyze(&scratch, &plain)?;
    let mut direct = analysis.parents;
    for (i, arg) in def.arguments().iter().enumerate() {
        if command::follows(&def.tag, i) {
            direct.extend(expression::check_numeric(&scratch, arg)?.parents);
        }
    }
    Ok(Checked { kind: analysis.kind, parents: real_parents(state, &scratch, &direct) })
}

/// [`crate::graph::limited_search`] for en kommando med skrevne argumenter.
pub(crate) fn limited_search(state: &State, def: &InlineDef) -> Option<(f64, f64)> {
    // Bare søk på grafer har et intervall å si noe om.
    if !def.searches_interval() {
        return None;
    }
    let (scratch, plain) = build(state, def).ok()?;
    crate::graph::limited_search(&scratch, &plain)
}

pub(crate) fn evaluate(state: &State, def: &InlineDef) -> Option<GeoValue> {
    let (mut scratch, plain) = build(state, def).ok()?;
    let name = add_temporary(&mut scratch, plain).ok()?;
    scratch.by_name(&name).ok().map(|o| o.value.clone())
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

/// Verdien av den skrevne kurven et punkt ligger på, og [`crate::graph::span`] når den er en graf.
pub(crate) fn carrier(state: &State, def: &InlineDef) -> Option<(GeoValue, Option<(f64, f64)>)> {
    let (scratch, plain) = build(state, def).ok()?;
    let Definition::PointOnObject { object, .. } = plain else { return None };
    let value = scratch.get(object).ok()?.value.clone();
    Some((value, crate::graph::span(&scratch, object)))
}

/// Nytt argumentsett etter at et punkt på en skrevet kurve er dratt mot `target`.
/// Stedet punktet på den skrevne kurven i `def` står med parameteren `t`.
pub(crate) fn place(state: &State, def: &InlineDef, t: f64) -> Option<Point2> {
    let (scratch, plain) = build(state, def).ok()?;
    let Definition::PointOnObject { object, .. } = plain else { return None };
    compute::point_on(&scratch, object, t)
}

pub(crate) fn dragged(state: &State, def: &InlineDef, target: Point2) -> Option<InlineDef> {
    if !def.is_point_on_object() {
        return None;
    }
    let (scratch, plain) = build(state, def).ok()?;
    let Definition::PointOnObject { object, .. } = plain else { return None };
    let param = compute::project_on(&scratch, object, target)?;
    let t = parameter_expr(&scratch, object, param).ok()?;
    Some(def.with_parameter(t))
}

/// Parameteren til et punkt på en skrevet kurve slik den regnes: en vinkel i radianer på en bærer
/// med vinkelparameter, uansett hvordan den er skrevet (E114).
pub(crate) fn parameter(state: &State, def: &InlineDef) -> Option<f64> {
    if def.tag != POINT_ON_OBJECT {
        return None;
    }
    match build(state, def).ok()?.1 {
        Definition::PointOnObject { param, .. } => Some(param),
        _ => None,
    }
}

/// Punktet på samme skrevne kurve med parameteren `t` slik den regnes (radianer for en vinkel),
/// skrevet så den leses likt igjen: i gradmodus med `°` (E114).
pub(crate) fn with_value(state: &State, def: &InlineDef, t: f64) -> Option<InlineDef> {
    // Tallet parameteren følger, skrives ikke over (#185).
    if def.follows_number() {
        return None;
    }
    let (scratch, plain) = build(state, def).ok()?;
    let Definition::PointOnObject { object, .. } = plain else { return None };
    Some(def.with_parameter(parameter_expr(&scratch, object, t).ok()?))
}

/// Går parameteren til punktet på den skrevne kurven rundt som en vinkel? Se
/// [`command::angle_parameter`].
pub(crate) fn angle_parameter(state: &State, def: &InlineDef) -> bool {
    let Ok((scratch, Definition::PointOnObject { object, .. })) = build(state, def) else {
        return false;
    };
    command::angle_parameter(&scratch, object)
}

/// Parameteren `t` til et punkt på `carrier`, skrevet slik tolkningen leser den igjen.
fn parameter_expr(state: &State, carrier: ObjectId, t: f64) -> Result<Expr, GeoError> {
    if command::angle_parameter(state, carrier) { command::angle_literal(t) } else { literal(t) }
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
        let written = c.parse("(A + [1, 2])").unwrap();
        let (name, _) = materialize(&mut scratch, &written).unwrap();
        assert!(Arc::ptr_eq(&scratch.names, &c.state.names));
        assert!(scratch.objects.shares_stored(&c.state.objects));
        assert!(scratch.by_name(&name).unwrap().value.as_point().is_some());
        assert_eq!(scratch.objects.len(), c.state.objects.len() + 1);
    }
}
