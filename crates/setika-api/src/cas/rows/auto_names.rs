//! Navnene motoren gir, følger radene slik de står nå, ikke veien dit (#258): når en rad skrives
//! om, får objektene uten navn de navnene de ville fått i et nytt dokument, med to unntak. Et navn
//! eleven har brukt i en rad, står, og et navn som ble ledig da en rad ble slettet, flytter ikke de
//! andre objektene.

use super::groups::{Groups, companion_number, sides};
use super::object_rows::names_in_rows;
use super::row::Row;
use setika_geo::{Construction, GeoError, GeoObject, NameSeries, ObjectId, ObjectKind, Sides};
use std::collections::{BTreeSet, HashMap, HashSet};

/// Objektene slik de var før raden ble skrevet om, og navnene radene definerte.
pub(crate) struct Before {
    /// Navnet, og rekken det er fra når navnet var motorens.
    objects: HashMap<ObjectId, (String, Option<NameSeries>)>,
    /// Navnene som var i bruk, på et objekt eller i en rad.
    names: HashSet<String>,
}

impl Before {
    pub(crate) fn new(c: &Construction, rows: &[Row]) -> Before {
        let sides = &sides(c, rows);
        let objects: HashMap<_, _> =
            c.objects().map(|o| (o.id, (o.name.clone(), series_of(c, o, sides)))).collect();
        let mut names: HashSet<String> = super::defined_names(rows).into_iter().collect();
        names.extend(objects.values().map(|(name, _)| name.clone()));
        Before { objects, names }
    }
}

/// Rekken navnet er fra når det er motorens. Er den en annen enn før, er objektet blitt noe som heter
/// noe annet (en trekant er blitt en firkant), også når slaget er det samme.
fn series_of(c: &Construction, object: &GeoObject, sides: &Sides) -> Option<NameSeries> {
    object.auto_named().then(|| c.name_series(object.id, sides).ok()).flatten()
}

/// Et objekt med et navn motoren kan bytte, i rekkefølgen radene lager dem.
struct Movable {
    id: ObjectId,
    /// Navnet det har nå.
    name: String,
    /// Laget i omskrivingen, blitt et annet slag, eller navnet er gitt videre: objektet skal ha et navn nå. De andre bytter bare til et navn som er blitt ledig.
    unnamed: bool,
}

/// Gir objektene uten navn navnene radene gir dem fra toppen og ned, etter at en rad er skrevet om.
/// Bare navn omskrivingen har frigjort eller delt ut, skifter eier.
pub(crate) fn settle(c: &mut Construction, rows: &[Row], before: &Before) -> Result<(), GeoError> {
    // Bare navn endres under, så oppslaget gjelder hele veien.
    let sides = &sides(c, rows);
    let is_new = |o: &GeoObject| {
        before.objects.get(&o.id).is_none_or(|(name, series)| {
            *name != o.name || series.is_none() || *series != series_of(c, o, sides)
        })
    };
    let defined = super::defined_names(rows);
    let in_use = |c: &Construction, n: &str| c.find(n).is_some() || defined.contains(n);
    let used = names_in_rows(rows);
    // Et navn eleven har brukt, skal ikke vise til et annet objekt enn det gjorde.
    let mut freed: BTreeSet<String> =
        before.names.iter().filter(|n| !in_use(c, n) && !used.contains(*n)).cloned().collect();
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
        .map(|o| Movable { id: o.id, name: o.name.clone(), unnamed: is_new(o) })
        .collect()
    };
    // Hvem som har navnene, og hvem av dem som skal ha et navn nå. Holdes ved like underveis, så
    // hvert objekt slår opp i stedet for å gå gjennom alle de andre (#275).
    let mut owner: HashMap<String, usize> =
        movable.iter().enumerate().map(|(i, m)| (m.name.clone(), i)).collect();
    let mut waiting: BTreeSet<usize> =
        movable.iter().enumerate().filter(|(_, m)| m.unnamed).map(|(i, _)| i).collect();
    let mut renamed: BTreeSet<ObjectId> = BTreeSet::new();
    for at in 0..movable.len() {
        waiting.remove(&at);
        let Movable { id, ref name, unnamed } = movable[at];
        let Some(object) = c.get(id) else { continue };
        let own = name.clone();
        // Bildet av et objekt som fikk nytt navn, følger det (`A'` til `B'`).
        let unnamed = unnamed || object.parents().iter().any(|p| renamed.contains(p));
        // Navnene objektene i radene under har, er ledige: raden over velger først.
        let below = |n: &str| owner.get(n).copied().filter(|&i| i > at);
        let new = if unnamed {
            c.automatic_name(id, sides, |n| {
                let free = n == own
                    || freed.contains(n)
                    || below(n).is_some()
                    || (!in_use(c, n) && !used.contains(n));
                !free
            })?
        } else {
            // Et objekt som har navnet sitt, tar bare et navn omskrivingen frigjorde eller ga
            // videre til et nytt objekt, og bare et som kommer før det i rekken. Det er endelig
            // mange, også når ingen av dem er i rekken.
            let given = waiting.iter().map(|&i| movable[i].name.as_str());
            let mut given = given.filter(|n| before.names.contains(*n)).peekable();
            if freed.is_empty() && given.peek().is_none()
                || c.earliest_name(id, sides, [own.as_str()])?.is_none()
            {
                continue;
            }
            let names =
                std::iter::once(own.as_str()).chain(freed.iter().map(String::as_str)).chain(given);
            c.earliest_name(id, sides, names)?.unwrap_or(&own).to_owned()
        };
        if new == own {
            continue;
        }
        if let Some(other) = below(&new) {
            let spare = (1..).map(|n| format!("ledig{n}")).find(|n| !in_use(c, n));
            let Some(spare) = spare else { continue };
            c.rename_automatic(movable[other].id, &spare)?;
            owner.remove(&new);
            owner.insert(spare.clone(), other);
            movable[other].name = spare;
            movable[other].unnamed = true;
            waiting.insert(other);
        }
        c.rename_automatic(id, &new)?;
        owner.remove(&own);
        owner.insert(new.clone(), at);
        renamed.insert(id);
        freed.remove(&new);
        if !defined.contains(&own) && !used.contains(&own) && !own.starts_with("ledig") {
            freed.insert(own);
        }
        movable[at].name = new;
        // Den deriverte `f'` følger navnet til `f` (D335).
        if c.get(id).is_some_and(|o| o.kind == ObjectKind::Function) {
            for m in &mut movable {
                m.name = c.get(m.id).map(|o| o.name.clone()).unwrap_or_default();
            }
            owner = movable.iter().enumerate().map(|(i, m)| (m.name.clone(), i)).collect();
        }
    }
    Ok(())
}
