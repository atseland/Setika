//! Radene og objektene i grafikken holdt i takt: vis, skjul og synkroniser (`set_shown`, `sync`,
//! `show_on_enter`), og hva som kan tegnes. Eier ikke hva objektet defineres med (`source`).

use super::above::{Above, locals_for};
use super::groups::{Groups, companion_number, companions, going, going_sides, side_of, sides};
use super::locals::{Locals, defines};
use super::object_rows::value_of;
use super::parse::parse_row;
use super::reading::{name_taken, statement_of};
use super::row::Row;
use super::source::{Known, Walk, collect_sources, graphics_source_over, graphics_source_with};
use crate::cas::engine::{self};
use crate::cas::point_answer::point_command;
use crate::cas::sequences;
use setika_expr::Expr;
use setika_expr::commands::{self, Op};
use setika_expr::msg;
use setika_geo::Sliders;
use setika_geo::{
    Construction, Definition as Built, Dimension, GeoError, GeoObject, GeoValue, ObjectId,
    ObjectKind, share_names,
};
use std::collections::BTreeSet;

/// Fjern objektet en rad viste, med det teksten laget i tillegg ([`companions`]). Bygger andre
/// objekter på dem, blir de stående skjult.
pub(crate) fn withdraw(c: &mut Construction, rows: &[Row], id: ObjectId) -> Result<(), GeoError> {
    if c.get(id).is_none() {
        return Ok(());
    }
    let group = going(c, rows, id);
    if c.deletion_set(&group).len() == group.len() {
        return c.delete_many(&group).map(drop);
    }
    hide(c, id, group)
}

fn is_polygon(c: &Construction, id: ObjectId) -> bool {
    c.get(id).is_some_and(|o| matches!(o.definition, Built::Polygon { .. }))
}

/// Skjul `id` med det raden laget i tillegg (`group`, også `id` selv). Sidene i en mangekant følger
/// mangekantene som har dem ([`Construction::hide_with_sides`]).
fn hide(c: &mut Construction, id: ObjectId, group: Vec<ObjectId>) -> Result<(), GeoError> {
    if is_polygon(c, id) {
        return c.hide_with_sides(id);
    }
    group.into_iter().try_for_each(|id| c.set_visible(id, false))
}

/// Vis `id` med alt raden laget i tillegg; sidene i en mangekant følger den selv ([`hide`]).
pub(crate) fn show_all(c: &mut Construction, rows: &[Row], id: ObjectId) -> Result<(), GeoError> {
    c.set_visible(id, true)?;
    if is_polygon(c, id) {
        return Ok(());
    }
    companions(c, rows, id).into_iter().try_for_each(|o| c.set_visible(o, true))
}

/// Objektet `id` står igjen skjult uten rad fordi noe bygger på det, og holder navnet (#11).
/// Definerer en rad uten objekt navnet slik raden tolkes, og står den over radene som bygger på
/// objektet (R-b), tar den over objektet: det som bygger på det, følger raden som nå definerer
/// navnet. Raden vises når den er `shown` (raden eleven skrev) eller ventet på navnet. Ellers står
/// objektet skjult som før. Fargen og resten av stilen hører til raden som mistet navnet: den nye
/// raden får stilen den venter med, ellers stilen til et nytt objekt (#275).
pub(super) fn rehome(c: &mut Construction, rows: &mut [Row], id: ObjectId, shown: Option<usize>) {
    let Some(name) = c.get(id).map(|o| o.name.clone()) else { return };
    if rows.iter().any(|r| r.graphics == Some(id)) {
        return;
    }
    let built_on = c.deletion_set(&[id]);
    let first_user = rows
        .iter()
        .position(|r| r.graphics.is_some_and(|own| own != id && built_on.contains(&own)))
        .map_or(rows.len() + 1, |i| i + 1);
    let Some(heir) = (1..first_user).find(|&k| {
        let r = &rows[k - 1];
        r.graphics.is_none_or(|own| c.is_resting(own))
            && !r.is_marker()
            && super::object_rows::defined_name(&r.input).as_ref() == Some(&name)
            && super::object_rows::row_defines(c, rows, k, None).as_ref() == Some(&name)
    }) else {
        return;
    };
    let taken = c.transaction(|c| {
        let expr = graphics_source_over(None, rows, heir, c)?;
        c.edit_input(id, expr)?;
        c.restyle(id, rows[heir - 1].graphics)
    });
    if taken.is_ok() {
        let show = shown == Some(heir) || rows[heir - 1].hidden_by_engine;
        rows[heir - 1].graphics = Some(id);
        rows[heir - 1].hidden_by_engine = false;
        if show {
            let _ = show_all(c, rows, id);
        }
    }
}

/// Objektet uten rad som har navnet rad `row` (fra 1) definerer: det står igjen skjult fordi noe
/// bygger på det ([`withdraw`]).
fn held_name(c: &Construction, rows: &[Row], row: usize) -> Option<ObjectId> {
    let name = super::object_rows::defined_name(&rows[row - 1].input)?;
    let id = c.find(&name)?;
    rows.iter().all(|r| r.graphics != Some(id)).then_some(id)
}

/// `group` og det som må gå med når den slettes: radene som mister objektet sitt, tar med det
/// teksten deres laget i tillegg, også det som ikke bygger på `group` (siden `BC` i
/// `Mangekant(A, B, C)` når `A` går). En side en mangekant som står, også har, går ikke; `gone` er
/// det som alt er borte for den som spør. Gir det som slettes, og alt som går med det.
fn with_companions(
    c: &Construction,
    rows: &[Row],
    group: Vec<ObjectId>,
    gone: &[ObjectId],
) -> (Vec<ObjectId>, Vec<ObjectId>) {
    let groups = Groups::new(c, rows);
    let stays = |o: ObjectId, doomed: &[ObjectId]| groups.stays(o, &[doomed, gone].concat());
    let (mut shared, mut group): (Vec<_>, Vec<_>) = group.iter().partition(|&&o| stays(o, &group));
    let mut doomed = c.deletion_set(&group);
    loop {
        let more: BTreeSet<ObjectId> = rows
            .iter()
            .filter_map(Row::shown_id)
            .filter(|own| doomed.contains(own))
            .flat_map(|own| groups.of(own))
            .chain(shared.iter().copied())
            .filter(|&o| !doomed.contains(&o) && !stays(o, &doomed))
            .collect();
        if more.is_empty() {
            return (group, doomed);
        }
        shared.retain(|o| !more.contains(o));
        group.extend(more);
        doomed = c.deletion_set(&group);
    }
}

/// D366: ingen rad gir lenger objektet `id`, og ingen rad tok det over ([`rehome`]). Bygger noe på
/// det, går objektet med det raden laget i tillegg og alt som bygger på det, slik det ville vært i
/// et nytt dokument; angre gir dem tilbake. Radene som viste dem, står igjen ([`drop_rows_of`]).
/// Bygger ingenting på objektet, står det skjult som før (for angre og stilen). `true` når noe gikk.
fn drop_built_on(c: &mut Construction, rows: &mut [Row], id: ObjectId) -> bool {
    if c.get(id).is_none() || rows.iter().any(|r| r.graphics == Some(id)) {
        return false;
    }
    let group = going(c, rows, id);
    let doomed = c.deletion_set(&group);
    if doomed.len() == group.len() {
        return false;
    }
    let (group, doomed) = with_companions(c, rows, group, &[]);
    drop_rows_of(c, rows, &doomed);
    c.delete_many(&group).is_ok()
}

/// Den omskrevne teksten i rad `row` gir ikke objektet `id` (R2, E40 (7)). Det som bygger på det,
/// går (D366); raden lager det på nytt når den virker igjen. Venter raden bare på navn eller en
/// retting (`keep`), eller bygger ingenting på objektet, tas det ut av figuren til raden er rettet
/// ([`Construction::rest`]): ingen andre rader ser den gamle verdien, og det kommer tilbake med
/// stilen, skjult om eleven hadde skjult det (E131). Ellers gir teksten et annet objekt
/// (`A := x^2` der `A` var et punkt): raden slipper det, og vises med det nye, som en ny rad.
///
/// `sides` er det den gamle teksten laget i tillegg.
fn let_go(
    c: &mut Construction,
    rows: &mut [Row],
    row: usize,
    id: ObjectId,
    sides: &[ObjectId],
    keep: bool,
) {
    if c.is_resting(id) {
        return;
    }
    hide_for_engine(c, rows, row, id);
    // En side en annen mangekant også har, står.
    let sides = going_sides(c, rows, id, sides);
    let group: Vec<ObjectId> = std::iter::once(id).chain(sides.iter().copied()).collect();
    let doomed = c.deletion_set(&group);
    if keep || doomed.len() == group.len() {
        let built_on: Vec<ObjectId> = doomed.into_iter().filter(|o| !group.contains(o)).collect();
        if !built_on.is_empty() {
            let (built_on, doomed) = with_companions(c, rows, built_on, &[id]);
            drop_rows_of(c, rows, &doomed);
            let _ = c.delete_many(&built_on);
        }
        let solutions: Vec<ObjectId> =
            std::iter::once(id).chain(other_solutions(c, id, &sides)).collect();
        let _ = c.rest(&solutions);
        // Det andre teksten laget (sidene i en mangekant), lages på nytt med objektet.
        let left: Vec<ObjectId> = sides.into_iter().filter(|&o| c.get(o).is_some()).collect();
        let _ = c.delete_many(&left);
        return;
    }
    // Merket fra `hide_for_engine` står: en rad eleven hadde skjult, vises ikke igjen (E131).
    rows[row - 1].graphics = None;
    drop_built_on(c, rows, id);
    if rows[row - 1].hidden_by_engine && !show_drawable(c, rows, row, None) {
        rows[row - 1].hidden_by_engine = true;
    }
}

/// D366 for det en rad laget i tillegg (`companions`) når raden ikke lenger gir det: objektene går,
/// med alt som bygger på dem, og radene som viste det, står igjen ([`drop_rows_of`]), som for
/// objektet selv ([`drop_built_on`]). Angre gir dem tilbake. `gone` er objektet raden slipper, når
/// det ikke er borte ennå.
pub(crate) fn drop_companions(
    c: &mut Construction,
    rows: &mut [Row],
    companions: &[ObjectId],
    gone: &[ObjectId],
) {
    let alive: Vec<ObjectId> = companions.iter().copied().filter(|&o| c.get(o).is_some()).collect();
    if alive.is_empty() {
        return;
    }
    let (alive, doomed) = with_companions(c, rows, alive, gone);
    drop_rows_of(c, rows, &doomed);
    let _ = c.delete_many(&alive);
}

/// Radene som viser et av objektene `doomed`, slipper det og venter på å vises igjen når de virker
/// ([`Row::hidden_by_engine`]); en rad eleven selv hadde skjult, står skjult (E131).
pub(super) fn drop_rows_of(c: &Construction, rows: &mut [Row], doomed: &[ObjectId]) {
    for r in rows.iter_mut() {
        if let Some(own) = r.graphics
            && doomed.contains(&own)
        {
            if c.get(own).is_some_and(|o| o.style.visible) {
                r.hidden_by_engine = true;
            }
            r.graphics = None;
        }
    }
}

/// Et kall til en handling i registeret, som virker på objekter som finnes, i stedet for å lage
/// et.
pub(super) fn is_action(expr: &Expr) -> bool {
    let value = match expr {
        Expr::Assign { params: None, .. } => expr.assigned_value().unwrap_or(expr),
        other => other,
    };
    let Expr::Call { name, .. } = value else { return false };
    let mut rows = commands::named(name).peekable();
    rows.peek().is_some() && rows.all(|r| r.owner() == commands::Owner::Action)
}

/// Vis rad `row` (fra 1) i grafikken som et nytt objekt, eller fjern det igjen.
pub(crate) fn set_shown(
    c: &mut Construction,
    rows: &mut [Row],
    row: usize,
    on: bool,
    above: Option<&Above>,
) -> Result<(), GeoError> {
    let known = Known::of(above, rows, row, c);
    set_shown_with(c, rows, row, on, known)
}

/// [`set_shown`] med det radene over gir (se [`graphics_source_with`]).
pub(crate) fn set_shown_with(
    c: &mut Construction,
    rows: &mut [Row],
    row: usize,
    on: bool,
    known: Option<Known<'_>>,
) -> Result<(), GeoError> {
    let Some(saved) = rows.get(row.wrapping_sub(1)).cloned() else {
        return Err(GeoError::Symbolic(msg!("row.missing")));
    };
    let current = saved.object(c).map(|o| o.id);
    // Eleven har valgt selv: objektet er ikke lenger skjult av motoren (E131).
    rows[row - 1].hidden_by_engine = false;
    match (on, current) {
        // Objektene som ble skjult sammen med raden (`withdraw`), vises igjen alle sammen: begge
        // skjæringspunktene, ikke bare det første (review S30 F3). Et eleven selv hadde skjult før
        // det, står skjult (#182).
        (true, Some(id)) => {
            c.set_visible(id, true)?;
            show_companions(c, rows, row, id)
        }
        (false, None) => {
            rows[row - 1].graphics = None;
            Ok(())
        }
        (false, Some(id)) => {
            let visible = |id| c.get(id).is_some_and(|o| o.style.visible);
            if visible(id) && !is_polygon(c, id) {
                let hidden = companions(c, rows, id).into_iter().filter(|o| !visible(*o));
                rows[row - 1].hidden_companions =
                    hidden.filter_map(|o| companion_number(c, id, o)).collect();
            }
            // En figur står skjult og hører fortsatt til raden: svaret (likningen, lengden,
            // volumet) er det figuren har, og å skjule og vise endrer det aldri (#126, #258).
            if c.get(id).is_some_and(|o| answers_by_figure(c, o)) {
                let mut group = vec![id];
                group.extend(companions(c, rows, id));
                return hide(c, id, group);
            }
            withdraw(c, rows, id)?;
            // Et objekt andre bygger på, står også skjult. Er det borte, er koblingen det også.
            if c.get(id).is_none() {
                rows[row - 1].graphics = None;
            }
            Ok(())
        }
        (true, None) => {
            let expr = graphics_source_with(known, rows, row, c)?;
            // En handling (`Farge(A, "red")`, `Skjul(A)`) gjøres, men raden eier ikke objektet den
            // virker på: å skjule eller slette raden skal ikke ta med seg punktet.
            if is_action(&expr) {
                c.input_with(expr, SLIDERS_ON_ENTER)?;
                return Ok(());
            }
            // Raden venter med objektet sitt: det kommer tilbake med stilen.
            if let Some(id) = saved.graphics.filter(|&id| c.is_resting(id))
                && (c.edit_input_with(id, expr.clone(), SLIDERS_ON_ENTER).is_ok()
                    || c.edit_input_all(&[id], expr.clone()).is_ok())
            {
                c.set_visible(id, true)?;
                return show_companions(c, rows, row, id);
            }
            // En definisjon skal ikke ta over et objekt som finnes fra før: ett navn har én
            // definisjon (R-a, brukerens valg 2026-12-09, Q10).
            if let Expr::Assign { name, .. } = &expr
                && c.find(name).is_some()
            {
                return Err(GeoError::NameInUse(name.clone()));
            }
            let id: ObjectId = *c
                .input_with(expr, SLIDERS_ON_ENTER)?
                .first()
                .ok_or_else(|| GeoError::Symbolic(msg!("row.noObject")))?;
            rows[row - 1].graphics = Some(id);
            if rows[row - 1].hidden_companions.is_empty() {
                return Ok(());
            }
            show_companions(c, rows, row, id)
        }
    }
}

/// Er figuren selv svaret til raden? Et skrevet punkt, en vektor, en funksjon, en kurve, nullpunktene
/// og ekstremalpunktene på en graf regner motoren ut uten den.
pub(crate) fn answers_by_figure(c: &Construction, o: &GeoObject) -> bool {
    use ObjectKind as K;
    match o.kind {
        K::Point => {
            !matches!(o.definition, Built::FreePoint { .. } | Built::Expression(_))
                && (matches!(o.definition, Built::GraphIntersection { .. })
                    || c.graph_point_siblings(o.id).is_empty())
        }
        K::Point3 => o
            .definition
            .expr()
            .is_some_and(|e| matches!(e.assigned_value().unwrap_or(e), Expr::Call { .. })),
        K::Vector3 | K::Curve3 => false,
        K::Angle | K::Circle | K::Polygon | K::Conic | K::Arc | K::Sector | K::Locus => true,
        kind => kind.is_straight() || kind.is_space(),
    }
}

/// Vis det rad `row` laget i tillegg til `id`, uten dem eleven hadde skjult da raden ble skjult med
/// øyet ([`Row::hidden_companions`]). Sidene i en mangekant følger den selv ([`hide`]).
fn show_companions(
    c: &mut Construction,
    rows: &mut [Row],
    row: usize,
    id: ObjectId,
) -> Result<(), GeoError> {
    let hidden = std::mem::take(&mut rows[row - 1].hidden_companions);
    if is_polygon(c, id) {
        return Ok(());
    }
    companions(c, rows, id).into_iter().try_for_each(|o| {
        let chosen = companion_number(c, id, o).is_some_and(|n| hidden.contains(&n));
        c.set_visible(o, !chosen)
    })
}

/// Oppdater objektene til radene fra og med rad `from` (fra 1) etter at radene er endret. Gir en
/// rad ikke lenger noe gyldig objekt, beholdes objektet slik det var.
pub(crate) fn sync(c: &mut Construction, rows: &mut [Row], from: usize) {
    sync_where(c, rows, from..=rows.len(), Change::None, |_| true);
}

/// Som [`sync`] etter at radene fra `from` (fra 1) har fått nye numre fordi rader over er
/// slettet. En rad som ikke lenger gir objektet sitt (`g(x) := x + $1` når rad 1 er slettet), mister
/// det, med det som bygger på det, som en rad under en omskrevet rad (D366, #148).
///
/// `waiting` er radene ([`waiting`], nye numre) som alt feilet før slettingen: feilen deres er
/// ikke slettingens, og objektet står med stilen sitt (#161).
pub(crate) fn sync_removed(c: &mut Construction, rows: &mut [Row], from: usize, waiting: &[usize]) {
    sync_where(c, rows, from..=rows.len(), Change::Removed(from, waiting), |_| true);
}

/// Radene under de som slettes (`removed`, fra 1, stigende) som alt ikke gir objektet sitt: raden
/// gir ikke noe uttrykk, eller objektet er ikke definert slik raden sier (`f(x) := a*x` uten a
/// over en skjult `x^2`). Med numrene de får etter slettingen. Til [`sync_removed`].
pub(crate) fn waiting(c: &Construction, rows: &[Row], removed: &[usize]) -> Vec<usize> {
    let Some(&first) = removed.first() else { return Vec::new() };
    let owns = |r: &Row| r.object(c).is_some() && !r.hidden_by_engine && !r.is_marker();
    if !rows.iter().skip(first).any(owns) {
        return Vec::new();
    }
    let sources = collect_sources(rows, first + 1..=rows.len(), c, Locals::start(rows, c), |_| {});
    let behind =
        |row: usize, source: &Result<Expr, GeoError>| match (source, rows[row - 1].object(c)) {
            // `defined_as` er en snarvei; sier den nei (flere løsninger av samme kall), prøves
            // redigeringen på en kopi.
            (Ok(expr), Some(o)) => !c.defined_as(o.id, expr) && !builds(c, rows, row, o.id),
            (Err(_), _) => true,
            (Ok(_), None) => false,
        };
    (first + 1..=rows.len())
        .zip(sources)
        .filter(|(row, source)| {
            !removed.contains(row) && owns(&rows[row - 1]) && behind(*row, source)
        })
        .map(|(row, _)| row - removed.iter().filter(|&&r| r < row).count())
        .collect()
}

/// Hva som er endret før [`sync_where`] går gjennom radene.
#[derive(Clone, Copy)]
enum Change<'a> {
    None,
    /// Rad n er skrevet om; raden slik den var, og det den gamle teksten laget i tillegg.
    Rewritten(usize, Option<&'a Row>, &'a [ObjectId]),
    /// Rader over rad n er slettet; radene som alt feilet før ([`waiting`]).
    Removed(usize, &'a [usize]),
}

/// Som [`sync`] etter at eleven har skrevet om rad `row`; `before` er raden slik den var. Gir den
/// nye teksten et svar objektet ikke kan holde, går objektet. Tegnet den gamle raden seg selv, og
/// tegner en ny rad med den nye teksten ikke, går objektet også (#144). Blir en linje uten eget navn et punkt (`(1, 1) + [1, 1]`, E61 (9)), eller
/// tilbake, får den navnet en ny rad med samme tekst får (E104).
///
/// Skjulte motoren objektet fordi raden manglet navn (E40 (7)) eller ikke ga noe objekt (R2)
/// ([`Row::hidden_by_engine`]), og gir den nye teksten objektet med alle navnene, vises det igjen,
/// som en ny rad ved Enter. Et objekt eleven selv har skjult, står skjult (E131).
pub(crate) fn sync_rewritten(
    c: &mut Construction,
    rows: &mut [Row],
    row: usize,
    before: Option<&Row>,
) {
    let hidden = |c: &Construction, rows: &[Row]| {
        rows[row - 1].object(c).filter(|o| !o.style.visible).map(|o| o.id)
    };
    // Funnet med den gamle teksten: den nye sier ikke hvilke løsninger den gamle laget.
    let sides = match (rows[row - 1].graphics.filter(|&id| c.get(id).is_some()), before) {
        (Some(id), Some(old)) => {
            let new = std::mem::replace(&mut rows[row - 1].input, old.input.clone());
            let sides = companions(c, rows, id);
            rows[row - 1].input = new;
            sides
        }
        _ => Vec::new(),
    };
    let change = Change::Rewritten(row, before, &sides);
    sync_where(c, rows, row..=row, change, |_| true);
    drop_lost(c, rows, row, &sides);
    sync_where(c, rows, row + 1..=rows.len(), change, |_| true);
    // Vises igjen bare når den nye teksten gir objektet, ikke ved en ny feil (`Nullpunkt(g)`, så
    // `Nullpunkt(h)`).
    if rows[row - 1].hidden_by_engine
        && let Some(id) = hidden(c, rows)
        && super::row_sliders::undefined_in(&mut c.clone(), rows, row, None).is_empty()
        && builds(c, rows, row, id)
    {
        let sides = companions(c, rows, id);
        for id in std::iter::once(id).chain(other_solutions(c, id, &sides)) {
            let _ = c.set_visible(id, true);
        }
        rows[row - 1].hidden_by_engine = false;
    }
}

/// Gir rad `row` objektet `id` (med de andre løsningene av samme kall)? Prøves på en kopi.
pub(super) fn builds(c: &Construction, rows: &[Row], row: usize, id: ObjectId) -> bool {
    let sides = companions(c, rows, id);
    let group: Vec<ObjectId> = std::iter::once(id).chain(other_solutions(c, id, &sides)).collect();
    graphics_source_over(None, rows, row, c).is_ok_and(|expr| {
        let mut trial = c.clone();
        trial.edit_input(id, expr.clone()).is_ok() || trial.edit_input_all(&group, expr).is_ok()
    })
}

/// Venter raden på å tegnes?
fn waits(row: &Row) -> bool {
    row.graphics.is_none() && row.hidden_by_engine
}

/// Som [`sync`] for radene som venter på å tegnes, når den omskrevne raden over dem har fått
/// objektet sitt.
pub(crate) fn sync_waiting(c: &mut Construction, rows: &mut [Row], from: usize) {
    sync_where(c, rows, from..=rows.len(), Change::None, waits);
}

/// Venter raden på løsningene til et kall som ikke hadde noen (`Skjæring(f, y = a)` der de ikke
/// møtes, `Nullpunkt(f)`)?
pub(crate) fn waits_for_solutions(row: &Row) -> bool {
    waits(row)
        && setika_expr::parse(&row.input).is_ok_and(|full| {
            let value = full.assigned_value().unwrap_or(&full);
            super::figure_notes::intersection_call(&full)
                || matches!(value, Expr::Call { name, .. } if point_command(name).is_some())
        })
}

/// Tegn radene som ventet på løsningene sine ([`waits_for_solutions`]) og har fått dem, og det som bygger
/// på dem.
pub(crate) fn sync_solutions(c: &mut Construction, rows: &mut [Row]) {
    let waiting: Vec<usize> =
        (0..rows.len()).filter(|&at| waits_for_solutions(&rows[at])).collect();
    sync_where(c, rows, 1..=rows.len(), Change::None, waits_for_solutions);
    if let Some(at) = waiting.into_iter().find(|&at| rows[at].graphics.is_some()) {
        sync_waiting(c, rows, at + 2);
    }
}

/// Som [`sync`], men bare for radene som viser til svaret på en annen rad (`$n`): de andre binder
/// seg til objektene og følger dem selv. Til glider- og punktdrag, som skjer mange ganger i
/// sekundet (M2).
pub(crate) fn sync_references(c: &mut Construction, rows: &mut [Row], from: usize) {
    sync_where(c, rows, from..=rows.len(), Change::None, |r| r.input.contains('$'));
}

fn sync_where(
    c: &mut Construction,
    rows: &mut [Row],
    span: std::ops::RangeInclusive<usize>,
    change: Change<'_>,
    only: impl Fn(&Row) -> bool,
) {
    let (rewritten, before) = match change {
        Change::Rewritten(row, before, _) => (Some(row), before),
        _ => (None, None),
    };
    // Rad `row` står under det som er endret: en omskrevet rad over, eller slettede rader. Ventet
    // raden alt på et navn eller en retting (objektet skjult av motoren, E40 (7), R2, eller av
    // eleven, #161), er feilen ikke slettingens, og objektet står med stilen sin (review S24 F2).
    let below = |row: usize, saved: &Row| match change {
        Change::Rewritten(r, ..) => r < row,
        Change::Removed(from, waiting) => {
            from <= row && !saved.hidden_by_engine && !waiting.contains(&row)
        }
        Change::None => false,
    };
    // Gjennomgangen av radene over gjenbrukes til radene eller konstruksjonen endres. De fleste
    // radene endrer ingenting, og uten dette tolkes radene over en gang for hver rad.
    let mut walked: Option<(u64, Walk)> = None;
    let sides_of = |c: &Construction, rows: &[Row], row: usize, id: ObjectId| match change {
        Change::Rewritten(r, _, sides) if r == row => sides.to_vec(),
        _ => companions(c, rows, id),
    };
    for row in (*span.start()).max(1)..=*span.end() {
        if !only(&rows[row - 1]) {
            continue;
        }
        let Some(id) = rows[row - 1].graphics else {
            // Den omskrevne raden tegnes først ([`sync_waiting`]).
            if matches!(change, Change::Rewritten(r, ..) if r < row) {
                continue;
            }
            // Motoren tok objektet fordi en rad over definerte navnet (#11). Definerer ingen rad over
            // det lenger, vises raden igjen, som en ny rad.
            if rows[row - 1].hidden_by_engine {
                let walk = match walked.take().filter(|(revision, _)| *revision == c.revision()) {
                    Some(found) => found,
                    None => (c.revision(), Walk::new(Locals::start(rows, c), 0)),
                };
                let walk = &mut walked.insert(walk).1;
                let (source, redefines) = walk.source(rows, row, c);
                // Står objektet raden hadde, igjen skjult uten rad fordi noe bygger på det, og
                // holder navnet raden definerer, tar raden det tilbake, og det som bygger på det,
                // følger raden (#44).
                if !redefines
                    && matches!(source, Some(Ok(_)))
                    && let Some(id) = held_name(c, rows, row)
                {
                    rehome(c, rows, id, Some(row));
                    walked = None;
                    if rows[row - 1].graphics == Some(id) {
                        continue;
                    }
                }
                if !redefines && matches!(source, Some(Ok(_))) && show_drawable(c, rows, row, None)
                {
                    walked = None;
                } else {
                    // `set_shown` tar bort merket; raden venter fortsatt på navnet.
                    rows[row - 1].hidden_by_engine = true;
                }
            }
            continue;
        };
        let resting = c.is_resting(id);
        if c.get(id).is_none() && !resting {
            // Objektet er slettet utenfor raden.
            rows[row - 1].graphics = None;
            walked = None;
            continue;
        }
        // Et deloppgavemerke viser ingenting; objektet det holder skjult, ble tatt bort da raden
        // ble skrevet om (`write_row`), mens den gamle teksten fortsatt fantes.
        if rows[row - 1].is_marker() {
            continue;
        }
        let walk = match walked.take().filter(|(revision, _)| *revision == c.revision()) {
            Some(found) => found,
            None => (c.revision(), Walk::new(Locals::start(rows, c), 0)),
        };
        let walk = &mut walked.insert(walk).1;
        let (source, redefines) = walk.source(rows, row, c);
        // Sammenligningen med en ny gjennomgang går gjennom radene over for hver rad; i store
        // dokumenter ville debug-bygget brukt minutter.
        debug_assert!(
            rows.len() > SMALL || {
                let mut fresh = false;
                let mut sources =
                    collect_sources(rows, row..=row, c, Locals::start(rows, c), |at| {
                        fresh |= at == row;
                    });
                sources.pop() == source && fresh == redefines
            },
            "den gjenbrukte gjennomgangen avviker i rad {row}"
        );
        if redefines {
            // Var objektet vist, får raden det igjen når navnet er ledig (#11).
            // Bygger noe på objektet, følger det raden som nå definerer navnet ([`rehome`]). Ellers
            // venter raden med objektet, som får tilbake fargen og id-en (#257).
            if resting {
                continue;
            }
            hide_for_engine(c, rows, row, id);
            let sides = sides_of(c, rows, row, id);
            if c.deletion_set(&[id]).iter().all(|o| *o == id || sides.contains(o)) {
                let_go(c, rows, row, id, &sides, true);
            } else {
                let solutions: Vec<ObjectId> =
                    std::iter::once(id).chain(other_solutions(c, id, &sides)).collect();
                let waiting = c.rest_copy(&solutions).ok().flatten();
                let _ = withdraw(c, rows, id);
                rows[row - 1].graphics = waiting;
                rehome(c, rows, id, rewritten);
                drop_built_on(c, rows, id);
            }
            walked = None;
            continue;
        }
        // Holder objektet en annen rad hadde, navnet, med det som bygger på det, tar raden det i
        // stedet for det den venter med (#275).
        if resting
            && matches!(source, Some(Ok(_)))
            && let Some(held) = held_name(c, rows, row)
        {
            rehome(c, rows, held, None);
            walked = None;
            if rows[row - 1].graphics == Some(held) {
                continue;
            }
        }
        let expr = match source {
            Some(Ok(expr)) => expr,
            // Raden venter alt på et navn eller en retting.
            Some(Err(_)) if resting => continue,
            // Den omskrevne raden gir ikke noe uttrykk: skjult til den er rettet, som under (R2).
            // Er den skrevet om til noe som aldri tegnes (`$2`), venter den ikke på noe.
            Some(Err(_)) if rewritten == Some(row) && !no_longer_drawn(c, rows, row, before) => {
                let_go(c, rows, row, id, &sides_of(c, rows, row, id), true);
                walked = None;
                continue;
            }
            Some(Err(_)) if rewritten == Some(row) => {
                drop_object(c, rows, row, id);
                walked = None;
                continue;
            }
            // En rad under den omskrevne gir ikke lenger objektet sitt (`Linje(A, B)` når `A`
            // ikke er et punkt lenger): det går, med det som bygger på det (D366).
            Some(Err(_)) if below(row, &rows[row - 1]) => {
                release(c, rows, row, id);
                walked = None;
                continue;
            }
            _ => continue,
        };
        // Tegnet den gamle raden seg selv ved Enter, og gjør en ny rad med den nye teksten ikke det
        // (`y = 2x` skrevet om til `2x + 3`, `A := (1, 2)` til `Deriver(f)` eller `$1`): objektet
        // går, med navnet og det som bygger på det (D344 K1, D366, #144). Et objekt eleven har vist
        // med øyet, står og følger raden (F4).
        if rewritten == Some(row)
            && !c.get(id).is_some_and(is_complex_answer)
            && no_longer_drawn(c, rows, row, before)
        {
            drop_object(c, rows, row, id);
            walked = None;
            continue;
        }
        // Står objektet alt definert slik raden sier, endrer ikke en ny redefinering noe
        // (`unchanged`). Da slipper raden å redefinere, som går gjennom hele konstruksjonen, og
        // gjennomgangen av radene over gjelder fortsatt. Omskriving midt i en stor fil (E10).
        if rewritten != Some(row) && unchanged(c, id, &expr) {
            // Objektet raden bygger på, er blitt et annet slag (`Skjæring(A, y = 1)` når `A` er
            // blitt et tall): raden gir en feil i et nytt dokument, og figuren går (D366).
            if below(row, &rows[row - 1]) && wrong_kind(c, id, &expr) {
                release(c, rows, row, id);
                walked = None;
            }
            continue;
        }
        #[cfg(test)]
        REDEFINED.set(REDEFINED.get() + 1);
        let sides = sides_of(c, rows, row, id);
        let was = c.get(id).or_else(|| c.resting(id).and_then(<[_]>::first));
        let kind = was.map(|o| o.kind);
        let drawn_kind = was.filter(|o| drawable(o) && !is_complex_answer(o)).map(|o| o.kind);
        let old_name = was.map(|o| o.name.clone());
        let old_definition = was.map(|o| o.definition.clone());
        if c.edit_input(id, expr.clone()).is_ok()
            || (rewritten == Some(row) && edit_alone(c, rows, id, &sides, &expr))
        {
            drop_old_sides(c, rows, &sides);
            swap_solution(c, id, &sides, old_definition);
            if resting {
                rows[row - 1].hidden_by_engine = false;
                walked = None;
            }
            if rewritten == Some(row)
                && kind.is_some_and(|kind| rename_for_kind(c, rows, row, id, &expr, kind))
            {
                walked = None;
            }
        } else {
            // Raden lager flere løsninger av samme kall (`Skjæring(c, l)` med to punkter): alle
            // oppdateres, ikke bare det første (M5).
            let group: Vec<ObjectId> =
                std::iter::once(id).chain(other_solutions(c, id, &sides)).collect();
            let dropped = lost_slider(c, rows, row, id, &expr);
            // Den omskrevne raden gir et svar som ikke er et objekt. Mangler det bare navn, står
            // det gamle til eleven ber om glidere.
            let no_object = |e: &GeoError| {
                rewritten == Some(row) && matches!(e, GeoError::InvalidExpression(_))
            };
            match c.edit_input_all(&group, expr.clone()) {
                Ok(()) => {
                    if resting {
                        rows[row - 1].hidden_by_engine = false;
                        walked = None;
                    }
                    // Den første løsningen kan ha fått nytt navn (E104).
                    if let Some(old) = old_name
                        && rewritten == Some(row)
                        && !matches!(expr, Expr::Assign { .. })
                        && c.get(id).is_some_and(|o| o.name != old)
                    {
                        rows_follow(c, rows, row, id, &old);
                        walked = None;
                    }
                }
                Err(e) if dropped || no_object(&e) => {
                    // Raden tegnes med det nye om det gamle var vist ([`show_on_enter`]).
                    if rewritten == Some(row) {
                        hide_for_engine(c, rows, row, id);
                    }
                    let _ = withdraw(c, rows, id);
                    rows[row - 1].graphics = None;
                    rehome(c, rows, id, None);
                    drop_built_on(c, rows, id);
                    walked = None;
                }
                // Den omskrevne raden mangler navn (`f(x) = a x^2` over en vist `f`, E40 (7)) eller
                // gir en annen feil (`N := Nullpunkt(g)` med `g` ukjent, R2, eller en rad som hører
                // til den andre flaten, #258): figuren viser ikke den gamle definisjonen som om den
                // var radens. Raden venter med objektet ([`let_go`]) til eleven trykker «Lag
                // glidere» eller retter den.
                Err(e) if rewritten == Some(row) => {
                    let_go(c, rows, row, id, &sides, matches!(e, GeoError::UndefinedNames(_)));
                    walked = None;
                }
                Err(_) if resting => {}
                // En rad under den omskrevne kan ikke lenger gi objektet sitt (D366).
                // Et kall uten løsning (`Skjæring(f, g)` uten skjæringspunkter) står som i et nytt
                // dokument, med notisen.
                Err(e) if below(row, &rows[row - 1]) && !no_solution(&e) => {
                    release(c, rows, row, id);
                    walked = None;
                }
                _ => {}
            }
        }
        // Et punkt eller en graf er blitt et tall (`A := (1, 2)` skrevet om til `a := 3` eller
        // `sqrt(-4)`), også når raden ventet på et navn imens: en ny rad tegner ikke tallet. Bygger
        // noe på det, står det.
        if (rewritten == Some(row) || resting)
            && let Some(kind) = drawn_kind
            && rows[row - 1]
                .object(c)
                .is_some_and(|o| o.kind != kind && !drawable(o) || is_complex_answer(o))
            && c.deletion_set(&[id]).len() == 1
        {
            drop_object(c, rows, row, id);
            walked = None;
        }
    }
}

/// En omskrevet rad uten eget navn som gir et slag med andre automatiske navn (et punkt heter `A`,
/// en funksjon `f`, en linje `l`, en sirkel `c`), får navnet en ny rad med samme tekst får (E104).
/// Objektet er det samme, så det som bygger på det, følger med. `true` når navnet er endret.
fn rename_for_kind(
    c: &mut Construction,
    rows: &mut [Row],
    row: usize,
    id: ObjectId,
    expr: &Expr,
    before: ObjectKind,
) -> bool {
    let Some(object) = c.get(id).filter(|_| !matches!(expr, Expr::Assign { .. })) else {
        return false;
    };
    let unnamed = [ObjectKind::Number, ObjectKind::Angle, ObjectKind::Text, ObjectKind::List];
    if share_names(object.kind, before) || unnamed.contains(&object.kind) {
        return false;
    }
    let old = object.name.clone();
    let Ok(name) = c.next_name(id, &sides(c, rows), &super::object_rows::names_beside(rows, &old))
    else {
        return false;
    };
    if c.mark_automatic(id).is_err() || c.rename_automatic(id, &name).is_err() {
        return false;
    }
    // `f(2)` under en funksjon som er blitt en linje, er ikke blitt `l(2)`: funksjonen er borte.
    if before != ObjectKind::Function {
        rows_follow(c, rows, row, id, &old);
    }
    true
}

/// Radene som bruker navnet `old`, følger objektet `id` til rad `row`, som når eleven gir nytt navn;
/// raden selv står uten navn.
fn rows_follow(c: &Construction, rows: &mut [Row], row: usize, id: ObjectId, old: &str) {
    let own = rows[row - 1].input.clone();
    super::object_rows::rename_rows(c, rows, id, old);
    rows[row - 1].input = own;
}

/// Den omskrevne raden `row` gir ikke lenger alt den gamle teksten laget i tillegg (`before`): to
/// tangenter er blitt én, eller en annen figur. Det som er igjen, går, med det som bygger på det
/// (D366).
fn drop_lost(c: &mut Construction, rows: &mut [Row], row: usize, before: &[ObjectId]) {
    if before.is_empty() || rows[row - 1].is_marker() {
        return;
    }
    let left = rows[row - 1].object(c).map(|o| o.id).map(|id| companions(c, rows, id));
    let left = left.unwrap_or_default();
    // En side en annen mangekant også har, er den mangekantens nå ([`drop_old_sides`]).
    let lost = |o: &ObjectId| !left.contains(o) && side_of(c, rows, *o).is_none();
    let lost: Vec<ObjectId> = before.iter().copied().filter(lost).collect();
    drop_companions(c, rows, &lost, &[]);
}

/// Gi objektet `id` definisjonen `expr` når det bare er det som bygger på det, som hindrer det (en
/// linje gjennom et punkt som blir en linje): det går da (D366), og objektet står med id og stil.
fn edit_alone(
    c: &mut Construction,
    rows: &mut [Row],
    id: ObjectId,
    sides: &[ObjectId],
    expr: &Expr,
) -> bool {
    let group: Vec<ObjectId> = std::iter::once(id).chain(sides.iter().copied()).collect();
    let built_on: Vec<ObjectId> =
        c.deletion_set(&group).into_iter().filter(|o| !group.contains(o)).collect();
    if built_on.is_empty() {
        return false;
    }
    let (built_on, doomed) = with_companions(c, rows, built_on, &[id]);
    let edit = |c: &mut Construction| {
        c.delete_many(&built_on)?;
        c.edit_input(id, expr.clone())
    };
    if edit(&mut c.clone()).is_err() {
        return false;
    }
    drop_rows_of(c, rows, &doomed);
    edit(c).is_ok()
}

/// Slaget til objektene radene fra og med `from` tegner, til [`drop_undrawn`].
pub(crate) fn drawn_kinds(
    c: &Construction,
    rows: &[Row],
    from: usize,
) -> Vec<(ObjectId, ObjectKind)> {
    let own = rows.iter().skip(from.saturating_sub(1)).filter_map(|r| r.object(c));
    own.filter(|o| drawable(o)).map(|o| (o.id, o.kind)).collect()
}

/// Objekter radene tegnet (`drawn`) som er blitt noe en ny rad ikke tegner (`A := (1, 2)` skrevet
/// om til `A := 5`), går, som i et nytt dokument (D366). Radene under som bruker tallet, får verdien
/// i definisjonen (`y = k*x` blir `y = 2x`), som når raden er skrevet slik fra starten (#258).
pub(crate) fn drop_undrawn(
    c: &mut Construction,
    rows: &mut [Row],
    drawn: &[(ObjectId, ObjectKind)],
) {
    for &(id, kind) in drawn.iter().rev() {
        let gone = c.get(id).is_some_and(|o| o.kind != kind && !drawable(o));
        let Some(at) = rows.iter().position(|r| r.graphics == Some(id)).filter(|_| gone) else {
            continue;
        };
        rows[at].graphics = None;
        if c.deletion_set(&[id]).len() > 1 {
            sync(c, rows, at + 2);
        }
        if c.deletion_set(&[id]).len() > 1 || c.delete(id).is_err() {
            rows[at].graphics = Some(id);
        }
    }
}

/// Er rad `row` skrevet om fra en rad som tegnes, til en som ikke gjør det? En rad som ikke kan
/// leses, er under arbeid.
fn no_longer_drawn(c: &Construction, rows: &[Row], row: usize, before: Option<&Row>) -> bool {
    let saved = &rows[row - 1];
    let locals = locals_for(None, rows, row, c, &saved.input);
    before.is_some_and(|old| may_draw(old, row, rows, c, None))
        && parse_row(saved, row, c, &locals).is_ok()
        && !may_draw(saved, row, rows, c, None)
}

/// Eleven har skjult raden, og den er skrevet om til noe av et annet slag enn før (`drawn`) som
/// figuren ikke svarer for (`y = 2x` til `(1, 2)`): objektet går, som når en slik rad skjules med
/// øyet ([`set_shown_with`]). Er det av samme slag, står det skjult med stilen (E131).
pub(crate) fn drop_hidden(
    c: &mut Construction,
    rows: &mut [Row],
    row: usize,
    drawn: &[(ObjectId, ObjectKind)],
) -> Result<(), GeoError> {
    let saved = &rows[row - 1];
    let hidden = !saved.hidden_by_engine && !saved.is_marker();
    let object = saved.object(c).filter(|o| {
        hidden
            && !o.style.visible
            && drawn.iter().any(|(id, kind)| *id == o.id && *kind != o.kind)
            && !answers_by_figure(c, o)
    });
    let Some(id) = object.map(|o| o.id) else { return Ok(()) };
    withdraw(c, rows, id)?;
    if c.get(id).is_none() {
        rows[row - 1].graphics = None;
    }
    Ok(())
}

/// Rad `row` tegner ikke lenger `id`: det går, med det som bygger på det og gliderne grafen hadde
/// (G1), som en ny rad med teksten ikke har.
fn drop_object(c: &mut Construction, rows: &mut [Row], row: usize, id: ObjectId) {
    rows[row - 1].graphics = None;
    if !drop_built_on(c, rows, id) {
        let _ = withdraw(c, rows, id);
    }
    let sliders = std::mem::take(&mut rows[row - 1].sliders);
    for slider in sliders {
        if c.get(slider.id).is_some() && c.deletion_set(&[slider.id]).len() == 1 {
            let _ = c.delete(slider.id);
        } else if c.get(slider.id).is_some() {
            rows[row - 1].sliders.push(slider);
        }
    }
}

/// Rad `row` gir ikke lenger objektet `id`: det går, med det som bygger på det (D366), og raden
/// tegnes igjen når den gir et objekt.
fn release(c: &mut Construction, rows: &mut [Row], row: usize, id: ObjectId) {
    hide_for_engine(c, rows, row, id);
    rows[row - 1].graphics = None;
    if !drop_built_on(c, rows, id) {
        let _ = withdraw(c, rows, id);
    }
}

/// Kallet er riktig skrevet, men har ingen løsning nå (`Skjæring(f, g)` uten skjæringspunkter).
fn no_solution(e: &GeoError) -> bool {
    matches!(e, GeoError::InvalidDefinition(m) if !m.is("space.commandMismatch"))
}

/// Er objektet `id` uten verdi fordi `expr` ikke lenger passer til det kallet bygger på?
fn wrong_kind(c: &Construction, id: ObjectId, expr: &Expr) -> bool {
    if !c.get(id).is_some_and(|o| matches!(o.value, GeoValue::Undefined)) {
        return false;
    }
    let mut trial = c.clone();
    let made = trial.delete(id).and_then(|_| trial.input_with(expr.clone(), SLIDERS_ON_ENTER));
    made.is_err_and(|e| !no_solution(&e))
}

/// Merk at motoren skjuler objektet til rad `row`, før det skjules. Var det alt skjult (av eleven,
/// eller av motoren før), endres ikke merket: et objekt eleven har skjult, skal ikke vises igjen
/// når raden er rettet (E131).
fn hide_for_engine(c: &Construction, rows: &mut [Row], row: usize, id: ObjectId) {
    if c.get(id).is_some_and(|o| o.style.visible) {
        rows[row - 1].hidden_by_engine = true;
    }
}

// Radene `sync` redefinerte objektet til, så en test kan se at de uendrede hoppes over.
#[cfg(test)]
thread_local!(pub(crate) static REDEFINED: std::cell::Cell<usize> = const { std::cell::Cell::new(0) });

/// Dokumenter med flere rader enn dette sjekkes ikke mot en ny gjennomgang i debug-bygg.
const SMALL: usize = 200;

/// [`Construction::defined_as`]. Debug-bygg prøver redigeringen på en kopi og krever at den ikke
/// endrer noe.
fn unchanged(c: &Construction, id: ObjectId, expr: &Expr) -> bool {
    let same = c.defined_as(id, expr);
    debug_assert!(
        !same || c.len() > SMALL || {
            let mut copy = c.clone();
            let before = copy.revision();
            copy.edit_input(id, expr.clone()).is_err() || copy.revision() == before
        },
        "objektet {id:?} er definert med {expr:?}, men en ny redefinering endrer det"
    );
    same
}

/// Følger objektet til rad `row` (fra 1) en glider en annen rad eier, som teksten ikke lenger
/// viser til? Det skjer når punktet til `Tangentvektor(r, A)` skrives om (B27): da skal pilen ikke
/// bli stående og følge den gamle glideren.
fn lost_slider(c: &Construction, rows: &[Row], row: usize, id: ObjectId, expr: &Expr) -> bool {
    let Some(object) = c.get(id) else { return false };
    let used = expr.free_symbols();
    object.parents().iter().any(|&parent| {
        rows.iter()
            .enumerate()
            .any(|(index, r)| index + 1 != row && r.sliders.iter().any(|s| s.id == parent))
            && c.get(parent).is_some_and(|slider| !used.contains(&slider.name))
    })
}

/// Kallet gir bare én løsning nå (sirkelen berører linjen), og `main` tok den fra en av de andre
/// løsningene raden eier: den får løsningen `main` hadde (`old`), så to objekter ikke er samme punkt.
fn swap_solution(
    c: &mut Construction,
    main: ObjectId,
    companions: &[ObjectId],
    old: Option<Built>,
) {
    let (Some(old), Some(now)) = (old, c.get(main).map(|o| o.definition.clone())) else { return };
    if old == now {
        return;
    }
    let twin = |id: &ObjectId| c.get(*id).is_some_and(|o| o.definition == now);
    if let Some(id) = companions.iter().copied().find(twin) {
        let _ = c.redefine(id, old);
    }
}

/// De av `companions` som er andre løsninger av samme kall som `main` (`Skjæring(c, f, 2)` ved
/// siden av `Skjæring(c, f, 1)`), i rekkefølgen av løsningsnummeret.
fn other_solutions(c: &Construction, main: ObjectId, companions: &[ObjectId]) -> Vec<ObjectId> {
    let call = |id: ObjectId| {
        let name = c.get(id)?.name.clone();
        let expr = c.definition_expr(id).ok()?;
        match value_of(&expr, &name).unwrap_or(&expr) {
            Expr::Call { name, args } => Some((name.clone(), args.clone())),
            _ => None,
        }
    };
    let Some((command, _)) = call(main) else { return Vec::new() };
    let index = |args: &[Expr]| match args.last() {
        Some(Expr::Number(n)) => {
            setika_expr::eval_f64(&Expr::Number(n.clone()), &setika_expr::EmptyEnv).unwrap_or(0.0)
        }
        _ => 0.0,
    };
    let mut found: Vec<(f64, ObjectId)> = companions
        .iter()
        .filter_map(|id| call(*id).filter(|(n, _)| *n == command).map(|(_, a)| (index(&a), *id)))
        .collect();
    found.sort_by(|a, b| a.0.total_cmp(&b.0));
    found.into_iter().map(|(_, id)| id).collect()
}

/// Sidene til en mangekant som har fått andre hjørner, og som ingen mangekant har lenger, går
/// med raden. Bygger noe på en av dem, blir den stående skjult.
pub(super) fn drop_old_sides(c: &mut Construction, rows: &[Row], before: &[ObjectId]) {
    let stale: Vec<ObjectId> = before
        .iter()
        .copied()
        .filter(|&id| matches!(c.get(id).map(|o| &o.definition), Some(Built::Segment { .. })))
        .filter(|&id| side_of(c, rows, id).is_none())
        .collect();
    for id in stale {
        let _ = if c.deletion_set(&[id]).len() == 1 {
            c.delete(id).map(drop)
        } else {
            c.set_visible(id, false)
        };
    }
}

pub(super) fn complex_point(expr: &Expr) -> Option<Expr> {
    fn contains_i(e: &Expr) -> bool {
        matches!(e, Expr::Constant(setika_expr::Constant::I))
            || e.children().into_iter().any(contains_i)
    }
    let value = match expr {
        Expr::Assign { params: None, .. } => expr.assigned_value()?,
        other => other,
    };
    let resolved;
    let value = match value {
        Expr::Call { name, args }
            if commands::named(name).any(|r| r.op == Op::Cas(commands::CasOp::Conjugate)) =>
        {
            resolved = setika_cas::eval_command(name, args, setika_cas::Mode::Exact).ok()?;
            &resolved
        }
        Expr::Call { name, .. } if name == "sqrt" => {
            resolved = setika_cas::simplify(value).ok()?;
            &resolved
        }
        Expr::Binary { .. } | Expr::Unary { .. } | Expr::Constant(_) => value,
        _ => return None,
    };
    if !contains_i(value) {
        return None;
    }
    Some(Expr::Tuple(
        [commands::CasOp::RealPart, commands::CasOp::ImaginaryPart]
            .map(|op| Expr::call(commands::norwegian(Op::Cas(op)), vec![value.clone()]))
            .to_vec(),
    ))
}

/// Kan rad `row` (fra 1) tegnes, slik den er skrevet? En funksjon av én variabel kan det. Ellers
/// ikke en knapp for en kommando, en følge, en utregning med en CAS-kommando (`Løs`, `Nullpunkt`)
/// eller en likning uten `y` og `z`: den løses, den tegnes ikke. Om det som lages faktisk kan
/// tegnes, avgjør [`drawable`].
pub(super) fn may_draw(
    saved: &Row,
    row: usize,
    rows: &[Row],
    c: &Construction,
    above: Option<&Above>,
) -> bool {
    let space = c.dimension() == Dimension::Space;
    let locals = locals_for(above, rows, row, c, &saved.input);
    let Ok((expr, _)) = parse_row(saved, row, c, &locals) else { return false };
    // Et rent oppslag skal ikke opprette en kopi av det som allerede er tegnet. `$n` alene er
    // også et oppslag: raden viser svaret på rad n, ikke en kopi tegnet av kommandoen der (T5).
    match &expr {
        Expr::Symbol(name)
            if locals.defined_at(name).is_some()
                || c.find(name).is_some()
                || super::references::placeholder(name).is_some() =>
        {
            return false;
        }
        Expr::Call { name, args }
            if let Some(at) = locals.defined_at(name)
                && let Some(source) = rows.get(at - 1)
                && let Ok(Expr::Assign { params: Some(params), .. }) = c.parse(&source.input)
                && params.len() == args.len()
                && params
                    .iter()
                    .zip(args)
                    .all(|(p, arg)| matches!(arg,Expr::Symbol(s) if p==s)) =>
        {
            return false;
        }
        _ => {}
    }
    if let Expr::Assign { params: Some(p), pieces, .. } = &expr
        && p.len() == 1
        && defines(&saved.input, saved.mode, &expr).is_some()
        && sequences::classify(&saved.input, saved.mode, &expr).is_none()
    {
        // En funksjon av én variabel er en kurve i planet. I 3D tegnes den bare når den gir et
        // punkt i rommet (`r(t) := (t, t^2, 3t)`, en romkurve); en tallfunksjon regnes ut, men
        // tegnes ikke (to flater, `docs/to-flater.md`). `a(t) := v'(t)` for en romkurve `v` er en
        // romkurve når den regnes ut (E88).
        return !space
            || (!pieces.is_empty()
                && pieces.iter().all(|p| p.value.coordinates().is_some_and(|v| v.len() == 3)))
            || graphics_source_over(above, rows, row, c)
                .is_ok_and(|e| c.curve_function_size(&e) == Some(3));
    }
    if engine::command_of(saved.mode).is_some() {
        return false;
    }
    if sequences::classify(&saved.input, saved.mode, &expr).is_some() {
        return false;
    }
    // Er navnet i `A: (2, 2)` eller `A = (2, 2)` definert over, venter raden på det som `A := (2, 2)`.
    let taken = name_taken(saved, &expr, &statement_of(saved, &expr, &locals)).is_some();
    let value = match &expr {
        Expr::Equation { rhs, .. } if taken => rhs,
        Expr::Assign { params: None, .. } => expr.assigned_value().unwrap_or(&expr),
        // I 3D er `f(x, y) := …` en flate `z = f(x, y)`; om kjernen kjenner den igjen, avgjør
        // `show_drawable`. I 2D tegnes den ikke.
        Expr::Assign { params: Some(p), .. } if space && p.len() == 2 => return true,
        Expr::Assign { .. } => return false,
        other => other,
    };
    // D344 K1: et uttrykk i en variabel som ikke er definert som funksjon (`(x+2)^2`, `2x+3`,
    // `sin(x)`), er et uttrykk eleven regner med: ingen funksjon, ikke noe navn og ingen graf.
    // Punkter, linjer, figurer og glidere tegnes som før. En rad med navn (`a := x + 1`) tegnes
    // som før (agentens forslag: eksemplene i K1 har ikke navn).
    let named = taken || matches!(expr, Expr::Assign { .. });
    if !named && is_expression_in_a_variable(value, &locals, c) {
        return false;
    }
    match value {
        Expr::Equation { .. } | Expr::Relation { .. } => {
            let free = value.free_symbols();
            // I 3D er `x = 3` et plan. I 2D er `x = c` en loddrett linje, som `y = c` er en
            // vannrett (#77, eierens valg 2026-12-24); en annen likning i x (`2x + 1 = 7`) løses.
            // Sjekken `==` (Q13) definerer aldri og tegnes ikke, med eller uten y (#143).
            !super::reading::is_check(saved)
                && (free.contains("y")
                    || free.contains("z")
                    || (space && free.contains("x"))
                    || is_vertical_line(value)
                    || super::parameter_line::waits(&expr))
        }
        // Punktene på en graf tegnes i planet; i 3D tegnes ikke grafen av en tallfunksjon heller.
        Expr::Call { name, .. } if space && graph_points(name) => false,
        Expr::Call { name, args } => {
            drawn_by_cas(name)
                || !commands::named(name).any(|r| r.op.owner() == commands::Owner::Cas)
                || match args.first() {
                    // `Asymptote($1)`: raden det vises til, sier hva det er.
                    Some(Expr::Symbol(n)) if super::references::placeholder(n).is_some() => {
                        graphics_source_over(above, rows, row, c).is_ok_and(|e| of_a_conic(&e, c))
                    }
                    _ => of_a_conic(value, c),
                }
        }
        _ => true,
    }
}

/// `x = c` (også `c = x`) der `c` ikke nevner x eller y: et tall, et uttrykk eller en glider.
fn is_vertical_line(value: &Expr) -> bool {
    let Expr::Equation { lhs, rhs } = value else { return false };
    match (&**lhs, &**rhs) {
        (Expr::Symbol(x), other) | (other, Expr::Symbol(x)) if x == "x" => {
            !other.mentions("x") && !other.mentions("y")
        }
        _ => false,
    }
}

/// Konstruksjonene som lager et kjeglesnitt.
const CONICS: [&str; 9] = [
    "CircleCenterPoint",
    "CircleCenterRadius",
    "CircleThreePoints",
    "EllipsePoint",
    "EllipseRadius",
    "HyperbolaPoint",
    "HyperbolaRadius",
    "ParabolaFocus",
    "ConicFivePoints",
];

/// Et kall til en konstruksjon på et kjeglesnitt i figuren, med et navn motoren også bruker om
/// en funksjon: `Asymptote(h)` for en hyperbel tegnes som `Akse(h)` (E138 (a)), og likeså når
/// kjeglesnittet er skrevet i kallet (`Asymptote(x^2/4 - y^2/5 = 1)`). `Asymptote(f)` og
/// `Asymptote(y = 1/x)` for en funksjon er motorens.
pub(super) fn of_a_conic(call: &Expr, c: &Construction) -> bool {
    let Expr::Call { name, args } = call.assigned_value().unwrap_or(call) else { return false };
    let conic = match args.first() {
        Some(Expr::Symbol(s)) => {
            c.find(s).and_then(|id| c.get(id)).is_some_and(|o| o.kind == ObjectKind::Conic)
        }
        Some(Expr::Equation { lhs, rhs }) => {
            let solved =
                |y: &Expr, f: &Expr| matches!(y, Expr::Symbol(s) if s == "y") && !f.mentions("y");
            let has = |n| lhs.mentions(n) || rhs.mentions(n);
            has("x") && has("y") && !solved(lhs, rhs) && !solved(rhs, lhs)
        }
        Some(Expr::Call { name, .. }) => commands::named(name)
            .any(|r| matches!(r.op, Op::Construction { tag, .. } if CONICS.contains(&tag))),
        _ => false,
    };
    conic
        && commands::named(name)
            .any(|r| matches!(r.op, Op::Construction { .. }) && r.arity.accepts(args.len()))
}

/// Er `value` et regneuttrykk (ikke et punkt, en vektor, en liste, en likning eller en
/// konstruksjonskommando) med en variabel som ikke er definert?
/// D344 K1: raden er et uttrykk i en variabel uten navn (`(x+2)^2`, `x + 1`), som eleven regner
/// med og som ingen graf hører til. Grensesnittet viser da ikke øyet (S2).
/// `locals` er navnene raden ser.
pub(super) fn is_plain_expression(
    saved: &Row,
    row: usize,
    c: &Construction,
    locals: &Locals,
) -> bool {
    parse_row(saved, row, c, locals).is_ok_and(|(expr, _)| {
        !matches!(expr, Expr::Assign { .. }) && is_expression_in_a_variable(&expr, locals, c)
    })
}

fn is_expression_in_a_variable(value: &Expr, locals: &Locals, c: &Construction) -> bool {
    let known = |n: &str| locals.defined_at(n).is_some() || c.find(n).is_some();
    // Et kall er regning når det er en innebygd funksjon eller et navn som er definert
    // (`f(x) + 1`, `a(x + 1)` med `a := 3`), ikke en kommando.
    let arithmetic = |e: &Expr| -> bool {
        fn walk(e: &Expr, known: &dyn Fn(&str) -> bool) -> bool {
            let own = match e {
                Expr::Number(_) | Expr::Symbol(_) | Expr::Binary { .. } | Expr::Unary { .. } => {
                    true
                }
                // `Maks(x, 1)` er funksjonen max (D52).
                Expr::Call { name, .. } => {
                    setika_expr::is_builtin_function(name)
                        || known(name)
                        || commands::named(name).any(|r| {
                            matches!(r.op, Op::List(commands::ListOp::Min | commands::ListOp::Max))
                        })
                }
                _ => false,
            };
            own && e.children().into_iter().all(|c| walk(c, known))
        }
        walk(e, &known)
    };
    arithmetic(value)
        && !matches!(value, Expr::Symbol(_))
        && value
            .free_symbols()
            .iter()
            .any(|n| locals.defined_at(n).is_none() && c.find(n).is_none())
}

/// CAS-kommandoene som svarer med løsningene og også tegnes: punktene på en graf
/// ([`graph_points`]) og `Tangent(1, f)` (`Skjæring(f, g)` er en konstruksjon og tegnes alltid).
/// Svaret er motorens; punktene eller linjen i grafikken eies av raden.
pub(super) fn drawn_by_cas(name: &str) -> bool {
    graph_points(name)
        || commands::named(name).any(|r| matches!(r.op, Op::Cas(commands::CasOp::Tangent)))
}

/// CAS-kommandoene som finner punkter på grafen til en funksjon: `Nullpunkt`, `Ekstremalpunkt`,
/// `Toppunkt`, `Bunnpunkt`, `Vendepunkt` og `Terrassepunkt`. Punktene vises i grafikken med en
/// gang (T3).
pub(crate) fn graph_points(name: &str) -> bool {
    use setika_expr::commands::CasOp as C;
    commands::named(name).any(|r| {
        matches!(
            r.op,
            Op::Cas(
                C::Roots
                    | C::Extremum
                    | C::LocalMaximum
                    | C::LocalMinimum
                    | C::Inflection
                    | C::StationaryInflection
            )
        )
    })
}

/// Kan objektet tegnes? Tall, matriser, tekst uten plass og lister uten punkter kan ikke; en
/// vinkel bare når den er målt mellom objekter. Punktene en kommando finner på en graf, tegnes som
/// punkter med navn (D382); er de en liste (et uttrykk eller en variabel som argument,
/// `Toppunkt(x^2 - 1)`), tegnes de ikke, som `Ekstremalpunkt(x^2 - 1)`.
pub(crate) fn drawable(o: &GeoObject) -> bool {
    use setika_geo::GeoValue;
    let value = o.definition.expr().map(|e| e.assigned_value().unwrap_or(e));
    match o.kind {
        ObjectKind::List if matches!(value, Some(Expr::Call { name, .. }) if graph_points(name)) => {
            false
        }
        ObjectKind::Number | ObjectKind::Matrix => false,
        ObjectKind::Angle => !o.parents().is_empty(),
        ObjectKind::Text => {
            !matches!(o.definition.expr(), Some(Expr::Text(_)) | None)
                && !matches!(
                    o.definition.expr().and_then(Expr::assigned_value),
                    Some(Expr::Text(_))
                )
        }
        ObjectKind::List => match &o.value {
            GeoValue::List(items) => items.iter().any(|v| {
                !matches!(v, GeoValue::Number(_) | GeoValue::Text(_) | GeoValue::Undefined)
            }),
            _ => false,
        },
        _ => true,
    }
}

/// Er objektet et komplekst svar satt som punkt (`b := sqrt(-4)` i (0, 2))? Øyet viser det, men raden
/// tegner det ikke selv.
fn is_complex_answer(o: &GeoObject) -> bool {
    let part = |op| commands::norwegian(Op::Cas(op));
    matches!(&o.definition, Built::Expression(Expr::Tuple(parts))
        if matches!(parts.as_slice(), [Expr::Call { name: re, args }, Expr::Call { name: im, .. }]
            if re == part(commands::CasOp::RealPart)
                && im == part(commands::CasOp::ImaginaryPart)
                && args.first().is_some_and(|e| complex_point(e).is_some())))
}

/// Glidere lages ikke ved Enter (Å4): en rad med navn som ikke er definert, står uvist, og
/// øyeknappen spør før den lager glidere. «Lag glidere» gir raden egne glidere (G1, brukerens valg
/// 2026-12-14, `row_sliders`), så ingen andre rader ser dem, og `Løs(…; a, b)` med
/// `f(x) := a x^2 + b` virker fortsatt.
pub(super) const SLIDERS_ON_ENTER: Sliders = Sliders::Reject;

/// Vis rad `row` (fra 1) hvis den lager noe som kan tegnes. Ellers rulles alt tilbake, og raden
/// står uvist. `true` når raden ble vist.
fn show_drawable(
    c: &mut Construction,
    rows: &mut [Row],
    row: usize,
    above: Option<&Above>,
) -> bool {
    if !may_draw(&rows[row - 1], row, rows, c, above) {
        return false;
    }
    let resting = rows[row - 1].graphics.filter(|&id| c.is_resting(id));
    let shown = c.transaction(|c| {
        set_shown(c, rows, row, true, above)?;
        match rows[row - 1].object(c) {
            Some(o) if drawable(o) && !is_complex_answer(o) => Ok(()),
            // En handling er gjort og står; raden viser ikke noe eget objekt.
            None if graphics_source_over(above, rows, row, c).is_ok_and(|e| is_action(&e)) => {
                Ok(())
            }
            _ => Err(GeoError::Symbolic(msg!("row.noObject"))),
        }
    });
    if let Err(e) = &shown {
        rows[row - 1].graphics = resting;
        // Raden mangler noe den bygger på (et navn, et skjæringspunkt): den tegnes når en rad over
        // gir det, som i et nytt dokument (D366).
        if !matches!(e, GeoError::Symbolic(m) if m.is("row.noObject")) {
            rows[row - 1].hidden_by_engine = true;
        }
    }
    shown.is_ok()
}

/// Etter at rad `row` (fra 1) er skrevet eller endret: alt som kan tegnes, vises i grafikken med
/// en gang, som om eleven trykket vis, i samme angresteg. Objekter uten navn får navn da. `before` er raden slik den var: ble den ikke vist selv om den
/// kunne, har eleven skjult den, og den blir skjult. Mislykkes visningen, står raden uvist.
pub(crate) fn show_on_enter(
    c: &mut Construction,
    rows: &mut [Row],
    row: usize,
    before: Option<&Row>,
    above: Option<&Above>,
) {
    let Some(saved) = rows.get(row.wrapping_sub(1)).cloned() else { return };
    if saved.object(c).is_some() {
        return;
    }
    // En handling (`SettVerdi(α, 4)`) har ikke noe objekt å skjule: den gjøres hver gang raden
    // skrives om (E138 (b)).
    let action = || graphics_source_over(above, rows, row, c).is_ok_and(|e| is_action(&e));
    if let Some(old) = before
        && old.object(c).is_none()
        && !saved.hidden_by_engine
        && !action()
    {
        // Prøv den gamle raden og rull tilbake: kunne den vises, har eleven skjult den.
        let mut trial = rows.to_vec();
        trial[row - 1] = Row { graphics: None, ..old.clone() };
        let mut could = false;
        let _ = c.transaction(|c| {
            could = show_drawable(c, &mut trial, row, above);
            Err::<(), _>(GeoError::Symbolic(msg!("row.noObject")))
        });
        if could {
            // En figur raden gir, finnes skjult, som når raden skjules etterpå.
            if show_drawable(c, rows, row, above) {
                let _ = set_shown(c, rows, row, false, above);
            }
            return;
        }
    }
    if !show_drawable(c, rows, row, above)
        && rows[row - 1].graphics.is_none()
        && !may_draw(&rows[row - 1], row, rows, c, above)
    {
        rows[row - 1].hidden_by_engine = false;
    }
}

// Objekter laget med verktøy i CAS. Raden eier objektet: teksten er definisjonen, og punktene
// objektet ble laget med, regnes ut av figuren hver gang i stedet for å lagres.
