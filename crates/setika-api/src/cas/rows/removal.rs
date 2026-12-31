//! Å fjerne en rad og det den eier: hva som går med (`removal`), og selve fjerningen (`remove_rows`).
//! Radene under et slettet tall står (D384); radene under et slettet punkt eller en funksjon går (C5).

use super::give_rows::owned_with;
use super::groups::Groups;
use super::object_rows::free_points_of;
use super::references::renumber;
use super::row::Row;
use super::sync::drop_rows_of;
use setika_geo::{Construction, GeoError, ObjectId, ObjectKind};
use std::collections::BTreeSet;

/// Det som går når en rad slettes (C5): objektet raden viser med det teksten
/// lager i tillegg, alt som bygger på dem, og radene som viser noe av det. Er objektet et tall
/// (`a := 2`, vist som glider eller ikke), står radene (D384): de mister bare objektet.
pub(crate) struct Removal {
    /// Radene som slettes (fra 1, stigende); raden det ble bedt om, er alltid med.
    pub rows: Vec<usize>,
    /// Radene som står uten objektet sitt fordi det bygde på tallet som slettes (D384), fra 1.
    pub emptied: Vec<usize>,
    /// Objektet raden viser og det teksten lager i tillegg ([`companions`]); tom uten objekt.
    group: Vec<ObjectId>,
    /// Frie punkter radene som slettes, er laget av; de går også når ingenting annet bruker dem.
    points: Vec<ObjectId>,
    /// Gliderne radene som slettes, eier (G1); de går med raden.
    sliders: Vec<ObjectId>,
    /// Navnet på objektet raden viser; uten objekt er det inntastingen.
    pub name: String,
    /// Navnene på objektene som bygde på det og går med, utenom det raden selv eier.
    pub dependents: Vec<String>,
}

/// Hva som går når rad `row` (fra 1) slettes, se [`Removal`].
pub(crate) fn removal(c: &Construction, rows: &[Row], row: usize) -> Removal {
    let saved = &rows[row - 1];
    let Some(id) = saved.object(c).map(|o| o.id) else {
        let name = super::references::written(&saved.input);
        return Removal {
            rows: vec![row],
            emptied: Vec::new(),
            group: Vec::new(),
            points: Vec::new(),
            sliders: saved.sliders.iter().map(|s| s.id).collect(),
            name,
            dependents: Vec::new(),
        };
    };
    let number =
        c.get(id).is_some_and(|o| matches!(o.kind, ObjectKind::Number | ObjectKind::Angle));
    let groups = Groups::new(c, rows);
    let mut group: Vec<ObjectId> = std::iter::once(id).chain(groups.going_with(id)).collect();
    // Radens glidere går med den, og da også det andre rader har bygget på dem
    // (`Tangentvektor(r, A)` på glideren til `A`, B27).
    let deleted = |group: &[ObjectId]| {
        let sliders = saved.sliders.iter().map(|s| s.id).filter(|&id| c.get(id).is_some());
        c.deletion_set(&group.iter().copied().chain(sliders).collect::<Vec<_>>())
    };
    let mut gone = deleted(&group);
    // Radene som går med, tar det de selv eier (sidene i en mangekant) med seg, også det som ikke
    // bygger på det som slettes (M4). Det kan igjen få flere rader til å gå, så det gjentas.
    loop {
        let doomed_objects: Vec<ObjectId> = (1..=rows.len())
            .filter(|&r| r == row || rows[r - 1].shown_id().is_some_and(|g| gone.contains(&g)))
            .filter_map(|r| rows[r - 1].shown_id())
            .collect();
        let more: Vec<ObjectId> = doomed_objects
            .iter()
            .flat_map(|g| groups.of(*g))
            .filter(|o| !group.contains(o) && !groups.stays(*o, &gone))
            .collect();
        if more.is_empty() {
            break;
        }
        group.extend(more);
        gone = deleted(&group);
    }
    // Radene som mister objektet sitt, med raden selv.
    let hit: Vec<usize> = (1..=rows.len())
        .filter(|&r| r == row || rows[r - 1].shown_id().is_some_and(|g| gone.contains(&g)))
        .collect();
    // Meldingen nevner objektene som gikk fordi de bygde på det som ble slettet, ikke det raden
    // selv eier (sider, hjørner, nye punkter). Objektet til en rad som går med, nevnes;
    // står raden (D384), er ikke objektet hennes slettet for eleven, og det nevnes ikke.
    let owned: BTreeSet<ObjectId> = owned_with(c, &groups, id)
        .into_iter()
        .chain(
            hit.iter()
                .filter_map(|&r| rows[r - 1].shown_id())
                .filter(|g| *g != id)
                .flat_map(|g| owned_with(c, &groups, g).into_iter().skip(usize::from(!number))),
        )
        .collect();
    let dependents = gone
        .iter()
        .filter(|o| !owned.contains(o))
        .filter_map(|o| c.get(*o))
        .filter(|o| !o.auxiliary)
        .map(|o| o.name.clone())
        .collect();
    let mut points: Vec<ObjectId> = Vec::new();
    for p in hit.iter().filter_map(|&r| rows[r - 1].shown_id()).flat_map(|g| free_points_of(c, g)) {
        if !points.contains(&p) {
            points.push(p);
        }
    }
    let (doomed, emptied) = if number {
        (vec![row], hit.into_iter().filter(|&r| r != row).collect())
    } else {
        (hit, Vec::new())
    };
    let sliders = doomed.iter().flat_map(|&r| rows[r - 1].sliders.iter().map(|s| s.id)).collect();
    let name = c.get(id).map(|o| o.name.clone()).unwrap_or_default();
    Removal { rows: doomed, emptied, group, points, sliders, name, dependents }
}

/// Slett radene og objektene i `removal`. Radene etter får nye numre. Radene i `emptied` står og
/// venter på å vises igjen når de virker (`sync_removed`, eller når tallet lages på nytt).
pub(crate) fn remove_rows(
    c: &mut Construction,
    rows: &mut Vec<Row>,
    removal: &Removal,
) -> Result<(), GeoError> {
    let lost: Vec<ObjectId> =
        removal.emptied.iter().filter_map(|&row| rows[row - 1].shown_id()).collect();
    drop_rows_of(c, rows, &lost);
    for &row in removal.rows.iter().rev() {
        rows.remove(row - 1);
        renumber(rows, row);
    }
    if !removal.group.is_empty() {
        c.delete_many(&removal.group)?;
    }
    // Gliderne går med raden, etter objektet som bygde på dem.
    let sliders: Vec<ObjectId> =
        removal.sliders.iter().copied().filter(|id| c.get(*id).is_some()).collect();
    if !sliders.is_empty() {
        c.delete_many(&sliders)?;
    }
    drop_unused_points(c, rows, &removal.points)
}

/// Slett de frie punktene i `points` som ingenting annet bruker og ingen av `rows` (radene som
/// er igjen) viser eller regner med.
fn drop_unused_points(
    c: &mut Construction,
    rows: &[Row],
    points: &[ObjectId],
) -> Result<(), GeoError> {
    // En rad som ikke kan leses, kan bruke punktet; da står det igjen.
    let uses = |r: &Row, p: ObjectId, point: &str| {
        r.graphics == Some(p)
            || (!r.is_marker() && setika_expr::parse(&r.input).map_or(true, |e| e.mentions(point)))
    };
    for &p in points {
        let Some(point) = c.get(p).map(|o| o.name.clone()) else { continue };
        let used = rows.iter().any(|r| uses(r, p, &point));
        if !used && c.deletion_set(&[p]).len() == 1 {
            c.delete(p)?;
        }
    }
    Ok(())
}

// Hvert objekt har en rad.
