//! Det en gjennomgang av radene starter med (`Start`): hva hver rad eier og lager i tillegg
//! ([`Groups`]), og det første raden ser ([`Locals::start_with`]). Det hviler på hvilke objekter
//! som finnes, navnene, slagene, foreldrene og kallene deres og hvilke objekter radene viser, ikke
//! på verdiene. Under draing er det det samme fra bilde til bilde, så [`Starts`] husker det til
//! noe av det endres (E10).

use super::give_rows::owned_with;
use super::groups::{Groups, written_args};
use super::locals::Locals;
use super::reuse::changed_since_with;
use super::row::Row;
use setika_expr::Expr;
use setika_geo::{Construction, Definition as Built, GeoObject, ObjectId};
use std::collections::HashMap;
use std::sync::Arc;

/// Se modulen.
#[derive(Debug, Clone)]
pub(crate) struct Start {
    /// Det første raden ser.
    pub(crate) locals: Locals,
    /// Følgeobjektene hver rad lager ([`Groups::of`] for objektet raden viser).
    pub(crate) companions: Vec<Vec<ObjectId>>,
    /// Det hver rad eier ([`owned_with`]), som id-er.
    pub(crate) owns: Vec<Vec<u64>>,
}

impl Start {
    pub(crate) fn new(rows: &[Row], c: &Construction) -> Start {
        Start::with(rows, c, &Groups::new(c, rows))
    }

    fn with(rows: &[Row], c: &Construction, groups: &Groups) -> Start {
        let locals = Locals::start_with(rows, c, groups);
        let companions =
            rows.iter().map(|r| r.graphics.map(|id| groups.of(id)).unwrap_or_default()).collect();
        let owns = rows
            .iter()
            .map(|r| {
                r.object(c)
                    .map(|o| owned_with(c, groups, o.id))
                    .unwrap_or_default()
                    .into_iter()
                    .map(|id| id.0)
                    .collect()
            })
            .collect();
        Start { locals, companions, owns }
    }
}

/// Den siste [`Start`] og det den hviler på.
#[derive(Default)]
pub(crate) struct Starts {
    last: Option<Arc<Start>>,
    /// Hvert objekt slik det var sist.
    seen: HashMap<ObjectId, GeoObject>,
    /// Det hvert objekt er definert med når det er et kall ([`Groups`]).
    calls: HashMap<ObjectId, Option<Expr>>,
    /// Objektet og teksten til hver rad.
    rows: Vec<(Option<ObjectId>, String)>,
    /// Ganger [`Start`] er bygget; testene ser at den huskes.
    #[cfg(test)]
    pub(crate) built: usize,
}

impl Starts {
    /// Starten for `rows` i `c`: den forrige når ingenting den hviler på er endret.
    pub(crate) fn get(&mut self, rows: &[Row], c: &Construction) -> Arc<Start> {
        let mut same = true;
        let calls = &self.calls;
        let changed = changed_since_with(&mut self.seen, c, |before, now| {
            same &= same_shape(c, calls, before, now);
        });
        let same_rows = self.rows.len() == rows.len()
            && rows.iter().zip(&self.rows).all(|(r, (graphics, input))| {
                r.graphics == *graphics
                    // Teksten leses bare for å se om raden er et deloppgavemerke ([`Row::object`]),
                    // og for antall argumenter i et kall (`Groups`). Et punkt på et objekt som er
                    // dratt, får ny tekst med samme kall (`PunktPå(c, 0.35)`, E111).
                    && (r.input == *input
                        || (r.is_marker() == is_marker(input)
                            && (graphics
                                .is_none_or(|id| self.calls.get(&id).is_none_or(Option::is_none))
                                || written_args(&r.input) == written_args(input))))
            });
        if let Some(last) = self.last.as_ref().filter(|_| same && changed.is_some() && same_rows) {
            #[cfg(debug_assertions)]
            same_as_new(last, rows, c);
            self.rows = rows.iter().map(|r| (r.graphics, r.input.clone())).collect();
            return Arc::clone(last);
        }
        #[cfg(test)]
        {
            self.built += 1;
        }
        let groups = Groups::new(c, rows);
        let start = Arc::new(Start::with(rows, c, &groups));
        self.calls = c.objects().map(|o| (o.id, groups.call(o.id).cloned())).collect();
        self.rows = rows.iter().map(|r| (r.graphics, r.input.clone())).collect();
        self.last = Some(Arc::clone(&start));
        start
    }
}

/// Er objektet det samme for [`Start`] før og etter endringen: samme navn, slag og foreldre, samme
/// slags definisjon, og samme kall ([`same_call`])?
fn same_shape(
    c: &Construction,
    calls: &HashMap<ObjectId, Option<Expr>>,
    before: &GeoObject,
    now: &GeoObject,
) -> bool {
    let sided =
        |o: &GeoObject| matches!(o.definition, Built::Polygon { .. } | Built::Segment { .. });
    before.name == now.name
        && before.kind == now.kind
        && before.parents() == now.parents()
        && std::mem::discriminant(&before.definition) == std::mem::discriminant(&now.definition)
        && (!sided(now) || before.definition == now.definition)
        && calls
            .get(&now.id)
            .is_some_and(|call| same_call(call, &super::groups::call_of(c, now.id)))
}

/// Samme kall for [`Groups`]: den ser om siste argument er et tall, ikke hvilket. Et dratt punkt
/// på et objekt får ny parameter der (`PunktPå(c, 0.3)` blir `PunktPå(c, 0.35)`, E111), også en
/// vinkel med `°` (`PunktPå(c, 20°)`, E114), som aldri er en indeks.
fn same_call(before: &Option<Expr>, now: &Option<Expr>) -> bool {
    match (before, now) {
        (Some(Expr::Call { name: a, args: before }), Some(Expr::Call { name: b, args: now })) => {
            a == b
                && match (before.split_last(), now.split_last()) {
                    (Some((Expr::Number(_), x)), Some((Expr::Number(_), y))) => x == y,
                    (Some((p, x)), Some((q, y))) if is_angle(p) && is_angle(q) => x == y,
                    _ => before == now,
                }
        }
        _ => before == now,
    }
}

/// En vinkel skrevet som tall med `°` (`20°`, `-20°`).
fn is_angle(expr: &Expr) -> bool {
    use setika_expr::UnaryOp::{Degree, Neg};
    match expr {
        Expr::Unary { op: Degree, expr } => matches!(**expr, Expr::Number(_)),
        Expr::Unary { op: Neg, expr } => is_angle(expr),
        _ => false,
    }
}

/// Den huskede starten er den samme som en ny (bare i debug-bygg).
#[cfg(debug_assertions)]
fn same_as_new(last: &Start, rows: &[Row], c: &Construction) {
    let fresh = Start::new(rows, c);
    assert_eq!(last.companions, fresh.companions, "følgeobjektene i den huskede starten");
    assert_eq!(last.owns, fresh.owns, "det radene eier i den huskede starten");
    assert!(last.locals.sees_the_same(&fresh.locals), "det første raden ser i den huskede starten");
}

/// Er en rad med teksten `input` et deloppgavemerke ([`Row::is_marker`])?
fn is_marker(input: &str) -> bool {
    crate::assignments::subtasks::marker(input).is_some()
}
