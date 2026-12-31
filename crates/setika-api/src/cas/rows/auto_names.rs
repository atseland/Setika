//! Navnene motoren gir, følger radene slik de står nå, ikke veien dit (#258): når en rad skrives
//! om, får objektene uten navn de navnene de ville fått i et nytt dokument, med to unntak. Et navn
//! eleven har brukt i en rad, står, og et navn som ble ledig da en rad ble slettet, flytter ikke de
//! andre objektene.

use super::groups::{Groups, companion_number};
use super::object_rows::names_in_rows;
use super::row::Row;
use setika_geo::{Construction, GeoError, GeoObject, ObjectId, ObjectKind, first_name};
use std::collections::{BTreeSet, HashMap};

/// Objektene slik de var før raden ble skrevet om, og navnene radene definerte.
pub(crate) struct Before {
    /// Navnet, slaget og om navnet var motorens.
    objects: HashMap<ObjectId, (String, ObjectKind, bool)>,
    defined: BTreeSet<String>,
}

impl Before {
    pub(crate) fn new(c: &Construction, rows: &[Row]) -> Before {
        Before {
            objects: c
                .objects()
                .map(|o| (o.id, (o.name.clone(), o.kind, o.auto_named())))
                .collect(),
            defined: super::defined_names(rows),
        }
    }
}

/// Et objekt med et navn motoren kan bytte, i rekkefølgen radene lager dem.
struct Movable {
    id: ObjectId,
    /// Laget i omskrivingen, blitt et annet slag, eller navnet er gitt videre: objektet skal ha et navn nå. De andre bytter bare til et navn som er blitt ledig.
    unnamed: bool,
}

/// Gir objektene uten navn navnene radene gir dem fra toppen og ned, etter at en rad er skrevet om.
/// Bare navn omskrivingen har frigjort eller delt ut, skifter eier.
pub(crate) fn settle(c: &mut Construction, rows: &[Row], before: &Before) -> Result<(), GeoError> {
    let is_new = |o: &GeoObject| {
        before.objects.get(&o.id).is_none_or(|(name, kind, auto)| {
            !auto || *name != o.name || first_name(*kind) != first_name(o.kind)
        })
    };
    let had =
        |n: &str| before.defined.contains(n) || before.objects.values().any(|(name, ..)| name == n);
    let defined = super::defined_names(rows);
    let in_use = |c: &Construction, n: &str| c.find(n).is_some() || defined.contains(n);
    let used = names_in_rows(rows);
    // Et navn eleven har brukt, skal ikke vise til et annet objekt enn det gjorde.
    let mut freed: BTreeSet<String> = before
        .objects
        .values()
        .map(|(name, ..)| name)
        .chain(&before.defined)
        .filter(|n| !in_use(c, n) && !used.contains(*n))
        .cloned()
        .collect();
    if freed.is_empty() && !c.objects().any(|o| o.auto_named() && is_new(o)) {
        return Ok(());
    }
    let mut movable: Vec<Movable> = {
        let groups = Groups::new(c, rows);
        let main = rows.iter().filter_map(|r| r.graphics);
        main.flat_map(|id| {
            let mut others = groups.of(id);
            others.sort_by_key(|&o| (companion_number(c, id, o), o));
            std::iter::once(id).chain(others)
        })
        .filter_map(|id| c.get(id))
        .filter(|o| o.auto_named() && !used.contains(&o.name))
        .map(|o| Movable { id: o.id, unnamed: is_new(o) })
        .collect()
    };
    let mut renamed: BTreeSet<ObjectId> = BTreeSet::new();
    for at in 0..movable.len() {
        let Movable { id, unnamed } = movable[at];
        let Some(object) = c.get(id) else { continue };
        let own = object.name.clone();
        // Bildet av et objekt som fikk nytt navn, følger det (`A'` til `B'`).
        let unnamed = unnamed || object.parents().iter().any(|p| renamed.contains(p));
        // Navnene objektene i radene under har: raden over velger først. Et objekt som har navnet
        // sitt, tar bare et navn omskrivingen ga videre til et nytt objekt.
        let below: HashMap<String, usize> = movable
            .iter()
            .enumerate()
            .skip(at + 1)
            .filter_map(|(i, m)| Some((c.get(m.id)?.name.clone(), i, m.unnamed)))
            .filter(|(name, _, new)| unnamed || (*new && had(name)))
            .map(|(name, i, _)| (name, i))
            .collect();
        let new = c.automatic_name(id, |n| {
            let free = n == own
                || freed.contains(n)
                || below.contains_key(n)
                || (unnamed && !in_use(c, n) && !used.contains(n));
            !free
        })?;
        if new == own {
            continue;
        }
        if let Some(&other) = below.get(&new) {
            let spare = (1..).map(|n| format!("ledig{n}")).find(|n| !in_use(c, n));
            let Some(spare) = spare else { continue };
            c.rename_automatic(movable[other].id, &spare)?;
            movable[other].unnamed = true;
        }
        c.rename_automatic(id, &new)?;
        renamed.insert(id);
        freed.remove(&new);
        if !defined.contains(&own) && !used.contains(&own) && !own.starts_with("ledig") {
            freed.insert(own);
        }
    }
    Ok(())
}
