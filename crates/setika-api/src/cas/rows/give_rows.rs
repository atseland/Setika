//! «Hvert objekt har en rad»: rader til objekter som mangler (`give_rows`) og radene som følger
//! definisjonene til objektene (`follow_definitions`). Eier ikke fjerning (`removal`).

use super::groups::Groups;
use super::object_rows::{definition_text, free_points_of, object_row_input, value_of};
use super::references::map_marks_outside_text;
use super::row::Row;
use super::source::graphics_source;
use super::sync::drawn_by_cas;
use crate::{CasMode, ErrorDto};
use setika_expr::Expr;
use setika_expr::Message;
use setika_expr::commands::{self, Op};
use setika_expr::msg;
use setika_expr::to_text;
use setika_geo::{Construction, ObjectId};
use std::collections::{BTreeMap, BTreeSet};

/// Det raden som viser `id`, eier: objektet, det teksten lager i tillegg ([`companions`]) og de
/// frie punktene det er laget av («Punkter»). `groups` er oppslaget for radene.
pub(super) fn owned_with(c: &Construction, groups: &Groups, id: ObjectId) -> Vec<ObjectId> {
    let mut owned = vec![id];
    owned.extend(groups.of(id));
    owned.extend(free_points_of(c, id));
    owned
}

/// Objektene radene eier, se [`owned_with`].
pub(super) fn owned(c: &Construction, rows: &[Row], groups: &Groups) -> BTreeSet<ObjectId> {
    let shown: Vec<ObjectId> = rows.iter().filter_map(|r| r.object(c)).map(|o| o.id).collect();
    let sliders = super::row_sliders::owned_sliders(rows);
    shown.into_iter().flat_map(|id| owned_with(c, groups, id)).chain(sliders).collect()
}

/// Objektene i `made` (laget av Python, regnearket, dupliser, forslag, glidere …) som ingen rad
/// eier, får hver sin figurrad som viser dem, i rekkefølgen de ble laget. Ingenting slettes; et
/// objekt som ikke kan skrives som en rad, står uten.
pub(crate) fn give_rows(c: &Construction, rows: &mut Vec<Row>, made: &[ObjectId]) {
    // Ingenting å gi rader: oppslaget trengs ikke (Codex F2).
    if made.is_empty() {
        return;
    }
    // Oppslaget følger med radene som kommer til; konstruksjonen endres ikke her.
    let mut groups = Groups::new(c, rows);
    let mut owned = owned(c, rows, &groups);
    for &id in made {
        if owned.contains(&id) || c.get(id).is_none() {
            continue;
        }
        let Some(input) = all_solutions_input(c, id).or_else(|| object_row_input(c, id).ok())
        else {
            continue;
        };
        rows.push(figure_row(id, input));
        groups.add_row(id, &rows[rows.len() - 1].input);
        owned.extend(owned_with(c, &groups, id));
    }
}

fn figure_row(id: ObjectId, input: String) -> Row {
    Row {
        input,
        mode: CasMode::Exact,
        graphics: Some(id),
        interpretation: None,
        flipped: false,
        long_exact: false,
        kept_from: None,
        included: None,
        hidden_by_engine: false,
        hidden_companions: Vec::new(),
        refused: false,
        sliders: Vec::new(),
    }
}

/// Objektet har sluppet raden `owner` (fra 1), som laget det, og får sin egen rett under den, også
/// når et annet objekt er laget av det ([`owned_with`]). `true` når raden kom til.
pub(crate) fn give_own_row(
    c: &Construction,
    rows: &mut Vec<Row>,
    owner: usize,
    id: ObjectId,
) -> bool {
    let Ok(input) = object_row_input(c, id) else { return false };
    let before = rows.len();
    rows.push(figure_row(id, input));
    place_rows(rows, before, owner + 1, 0) > 0
}

/// Objektene i `made` som ingen rad eier, får figurrader rett over rad `row` (fra 1), så raden og
/// radene under ser dem (Q10, H1, orkestratorens valg 2026-12-09). `$n` i radene fra `row` og
/// nedover følger med. Gir antall rader som kom til.
pub(crate) fn give_rows_above(
    c: &Construction,
    rows: &mut Vec<Row>,
    row: usize,
    made: &[ObjectId],
) -> usize {
    insert_object_rows(c, rows, row, made, 0)
}

pub(crate) fn give_rows_replacing(
    c: &Construction,
    rows: &mut Vec<Row>,
    row: usize,
    made: &[ObjectId],
) -> usize {
    insert_object_rows(c, rows, row, made, 1)
}

fn insert_object_rows(
    c: &Construction,
    rows: &mut Vec<Row>,
    row: usize,
    made: &[ObjectId],
    replaced: usize,
) -> usize {
    let before = rows.len();
    give_rows(c, rows, made);
    place_rows(rows, before, row, replaced)
}

/// Flytt radene fra og med plass `before` (fra 0) til rett over rad `row`.
fn place_rows(rows: &mut Vec<Row>, before: usize, row: usize, replaced: usize) -> usize {
    let added = rows.len() - before;
    if added == 0 {
        return 0;
    }
    let new: Vec<Row> = rows.split_off(before);
    for later in rows.iter_mut().skip(row - 1) {
        let shifted = map_marks_outside_text::<std::convert::Infallible>(&later.input, '$', |n| {
            Ok(if n >= row + replaced {
                format!("${}", n + added - replaced)
            } else {
                format!("${n}")
            })
        });
        later.input = shifted.unwrap_or_default();
    }
    rows.splice(row - 1..row - 1, new);
    added
}

/// Den første av løsningene fra et analyseforslag (`A = Nullpunkt(f, 1)`, `D = GrafSkjæring(f,
/// g, 1)`) skrevet som raden som lager alle: `Nullpunkt(f)`, `Skjæring(f, g)`. Raden svarer med
/// løsningene og eier punktene ([`companions`]). `None` for alt annet.
fn all_solutions_input(c: &Construction, id: ObjectId) -> Option<String> {
    let object = c.get(id)?;
    let expr = c.definition_expr(id).ok()?;
    let Expr::Call { name, args } = value_of(&expr, &object.name)? else { return None };
    let (first, rest) = args.split_last()?;
    if *first != Expr::int(1) {
        return None;
    }
    let call = if drawn_by_cas(name) {
        Expr::call(name.clone(), rest.to_vec())
    } else {
        Expr::call(typed_intersection(name)?, rest.iter().take(2).cloned().collect())
    };
    Some(to_text(&call))
}

/// Navnet eleven skriver for `GrafSkjæring`, som skjæringer med grafer lagres med: `Skjæring`.
/// `None` for alle andre kommandoer.
pub(super) fn typed_intersection(name: &str) -> Option<&'static str> {
    let tagged = |op: &Op, tag: &str| matches!(op, Op::Construction { tag: t, .. } if *t == tag);
    let stored = commands::named(name).any(|r| tagged(&r.op, "GraphIntersection"));
    let typed = commands::COMMANDS.iter().find(|r| tagged(&r.op, "Intersection"))?;
    stored.then(|| commands::norwegian(typed.op))
}

/// Definisjonene til objektene radene viser, slik de er nå; til [`follow_definitions`].
pub(crate) fn shown_definitions(
    c: &Construction,
    rows: &[Row],
) -> BTreeMap<ObjectId, (Expr, String)> {
    rows.iter()
        .filter_map(|r| Some((r.shown_id()?, r.input.clone())))
        .filter_map(|(id, input)| Some((id, (c.definition_expr(id).ok()?, input))))
        .collect()
}

/// Radene som viser et objekt som har fått en ny definisjon utenfor CAS (Python sender samme
/// serie på nytt, tabellen skriver listen), skrives om, så raden fortsatt er kilden. Bare objekter
/// som er endret siden `before`, og bare når radens tekst er den samme: har eleven skrevet om
/// raden, er det teksten som endret objektet. Er objektet det raden selv sier (en rad over er
/// endret, R-c), står teksten.
pub(crate) fn follow_definitions(
    c: &Construction,
    rows: &mut [Row],
    before: &BTreeMap<ObjectId, (Expr, String)>,
) {
    for index in 0..rows.len() {
        let Some(id) = rows[index].graphics else { continue };
        let Some((old, input)) = before.get(&id) else { continue };
        let Ok(now) = c.definition_expr(id) else { continue };
        // Et nytt navn er ikke en ny definisjon; omdøping skriver radene selv (`rename_rows`).
        let unnamed = |expr: &Expr| match expr {
            Expr::Assign { params, pieces, .. } => {
                Expr::Assign { name: String::new(), params: params.clone(), pieces: pieces.clone() }
            }
            other => other.clone(),
        };
        if *input == rows[index].input
            && unnamed(&now) != unnamed(old)
            && !graphics_source(rows, index + 1, c).is_ok_and(|own| own == now)
            && let Ok(text) = object_row_input(c, id)
        {
            rows[index].input = text;
        }
    }
}

/// «Punkter: A = (0, 0), B = (4, 0)» under raden som viser et objekt laget av frie punkter
/// ingen rad viser. Et punkt står under den første raden som bruker det; `listed` er punktene
/// som alt står under en rad.
pub(super) fn new_points(
    c: &Construction,
    saved: &Row,
    shown_by_rows: &BTreeSet<&str>,
    listed: &mut BTreeSet<ObjectId>,
    added: &mut Vec<ObjectId>,
) -> Option<ErrorDto> {
    let id = saved.object(c)?.id;
    let entries: Vec<Message> = free_points_of(c, id)
        .into_iter()
        .filter(|p| c.get(*p).is_some_and(|o| !shown_by_rows.contains(o.name.as_str())))
        .filter(|p| {
            listed.insert(*p) && {
                added.push(*p);
                true
            }
        })
        .filter_map(|p| definition_text(c, p).ok())
        .map(|(text, latex)| msg!("math.value", text = text).with("latex", latex))
        .collect();
    (!entries.is_empty()).then(|| msg!("cas.newPoints", names = entries).into())
}
