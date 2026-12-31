//! Hvilken mangekant et linjestykke er siden i. Regelen står bare her: navnet på siden, raden den
//! hører til, og hva som går når en mangekant går, spør alle det samme oppslaget. Her står også når
//! siden er synlig ([`follow_polygons`]).

use super::{Construction, GeoObject, State};
use crate::naming::Series;
use crate::{Definition, GeoError, ObjectId};
use std::collections::HashMap;

/// Mangekantene og linjestykkene mellom hvert par av punkter, i den rekkefølgen eleven ser dem. Bygges
/// én gang for alle sidene, og gjelder til en definisjon endres (nye navn endrer det ikke).
#[derive(Debug, Default)]
pub struct Sides {
    between: HashMap<(ObjectId, ObjectId), Between>,
}

/// Hvor et objekt står: raden, og id-en for dem uten rad, etter alle radene.
type Place = (usize, ObjectId);

#[derive(Debug, Default)]
struct Between {
    /// Mangekantene som har punktene som nabohjørner; det er alltid minst én.
    polygons: Vec<Place>,
    segments: Vec<Place>,
}

fn pair(p: ObjectId, q: ObjectId) -> (ObjectId, ObjectId) {
    (p.min(q), p.max(q))
}

impl Sides {
    fn new(c: &Construction, rows: impl Iterator<Item = ObjectId>) -> Sides {
        let mut sides = Sides::default();
        let corners = |o: &GeoObject| match &o.definition {
            Definition::Polygon { points } => Some((o.id, points.clone())),
            _ => None,
        };
        let polygons: Vec<_> = c.objects().filter_map(corners).collect();
        // De fleste dokumentene har ingen mangekant; da er det ingenting å slå opp.
        if polygons.is_empty() {
            return sides;
        }
        let mut row: HashMap<ObjectId, usize> = HashMap::new();
        for (at, id) in rows.enumerate() {
            row.entry(id).or_insert(at);
        }
        let place = |id: ObjectId| (row.get(&id).copied().unwrap_or(usize::MAX), id);
        for (id, points) in polygons {
            for (i, &p) in points.iter().enumerate() {
                let between = pair(p, points[(i + 1) % points.len()]);
                sides.between.entry(between).or_default().polygons.push(place(id));
            }
        }
        for o in c.objects() {
            if let Definition::Segment { a, b } = o.definition
                && let Some(between) = sides.between.get_mut(&pair(a, b))
            {
                between.segments.push(place(o.id));
            }
        }
        for between in sides.between.values_mut() {
            between.polygons.sort_unstable();
        }
        sides
    }

    fn between(&self, c: &Construction, id: ObjectId) -> Option<&Between> {
        if self.between.is_empty() {
            return None;
        }
        match c.get(id)?.definition {
            Definition::Segment { a, b } => self.between.get(&pair(a, b)),
            _ => None,
        }
    }

    /// Mangekanten linjestykket `id` er siden i: den første som har endepunktene som nabohjørner. En
    /// side flere mangekanter deler, lages bare med den første. Den kan være laget etter siden, når
    /// den som laget siden, er skrevet om eller borte (#276).
    pub fn of(&self, c: &Construction, id: ObjectId) -> Option<ObjectId> {
        self.without(c, id, &[])
    }

    /// Som [`Self::of`] når mangekantene i `gone` er borte.
    pub fn without(&self, c: &Construction, id: ObjectId, gone: &[ObjectId]) -> Option<ObjectId> {
        let between = self.between(c, id)?;
        let first = *between.polygons.iter().find(|(_, p)| !gone.contains(p))?;
        // Et linjestykke eleven har laget før mangekanten, er ikke mangekantens. Er et annet
        // tegnet før den, hadde ikke mangekanten laget siden.
        let its_own = match c.get(id)?.side {
            true => between.segments.iter().all(|s| s.1 == id || *s > first),
            false => first.1 < id,
        };
        its_own.then_some(first.1)
    }

    /// Rekken for `id` når det er siden en trekant laget. `None` for andre objekter, og når hjørnet
    /// overfor ikke gir en bokstav.
    pub(crate) fn series(&self, c: &Construction, id: ObjectId) -> Option<Series> {
        // Et linjestykke til mellom de samme hjørnene har eleven laget selv.
        let polygon = self.of(c, id).filter(|_| c.get(id).is_some_and(|o| o.side))?;
        let Definition::Segment { a, b } = &c.get(id)?.definition else { return None };
        let Definition::Polygon { points } = &c.get(polygon)?.definition else { return None };
        let [p, q, r] = points[..] else { return None };
        let opposite = [p, q, r].into_iter().find(|c| c != a && c != b)?;
        Series::of_side(&c.get(opposite)?.name)
    }
}

impl Construction {
    /// Se [`Sides`]. `rows` er objektene radene viser, ovenfra og ned.
    pub fn sides(&self, rows: impl Iterator<Item = ObjectId>) -> Sides {
        Sides::new(self, rows)
    }
    /// Skjul mangekanten `id` med sidene, som øyet gjør. En side står når en annen mangekant som
    /// ikke er skjult slik, har den.
    pub fn hide_with_sides(&mut self, id: ObjectId) -> Result<(), GeoError> {
        self.edit(|state| {
            let polygon = state.get_mut(id)?;
            polygon.style.visible = false;
            polygon.hidden_with_sides = true;
            Ok(())
        })
    }
}

/// Parene av nabohjørner i mangekantene, og om minst én av mangekantene viser sidene sine: alle
/// gjør det utenom dem øyet har skjult ([`Construction::hide_with_sides`]). En mangekant skjult
/// alene i Egenskaper viser dem fortsatt.
fn shown_pairs(state: &State) -> HashMap<(ObjectId, ObjectId), bool> {
    let mut pairs = HashMap::new();
    for o in state.objects.values() {
        if let Definition::Polygon { points } = &o.definition {
            let shows = o.style.visible || !o.hidden_with_sides;
            for (i, &p) in points.iter().enumerate() {
                *pairs.entry(pair(p, points[(i + 1) % points.len()])).or_default() |= shows;
            }
        }
    }
    pairs
}

pub(super) fn has_polygon(state: &State) -> bool {
    state.objects.values().any(|o| matches!(o.definition, Definition::Polygon { .. }))
}

/// Sidene følger mangekantene etter en endring fra `before` (#279): en side er synlig når minst én
/// av mangekantene som har den, viser sidene sine. Den skjules når den siste som gjorde det, blir
/// skjult eller går, og vises igjen når en gjør det. En side eleven selv har skjult eller vist, står
/// slik til da, og en side ingen mangekant har lenger, står som den er. Kalles til slutt i hvert angresteg, så alle veiene til endringen følger regelen.
pub(super) fn follow_polygons(before: &State, state: &mut State) {
    if !has_polygon(state) {
        return;
    }
    let mut had = None;
    let shown = shown_pairs(state);
    let mut change = Vec::new();
    for o in state.objects.values() {
        // Vist på nytt: merket gjelder ikke lenger.
        if o.style.visible && o.hidden_with_sides {
            change.push((o.id, true));
        }
        let Definition::Segment { a, b } = o.definition else { continue };
        if !o.side {
            continue;
        }
        let ends = pair(a, b);
        match shown.get(&ends) {
            Some(true) if !o.style.visible && o.hidden_with_sides => change.push((o.id, true)),
            // Alle mangekantene som har den, er skjult. Den er ny, eller en viste den før.
            Some(false) if o.style.visible => {
                let new = !before.objects.contains_key(&o.id);
                let had = had.get_or_insert_with(|| shown_pairs(before));
                if new || had.get(&ends) == Some(&true) {
                    change.push((o.id, false));
                }
            }
            _ => {}
        }
    }
    for (id, visible) in change {
        if let Ok(o) = state.get_mut(id) {
            o.style.visible = visible;
            o.hidden_with_sides = !visible;
        }
    }
}
