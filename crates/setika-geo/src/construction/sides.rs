//! Hvilken mangekant et linjestykke er siden i. Regelen står bare her: navnet på siden, raden den
//! hører til, og hva som går når en mangekant går, spør alle det samme oppslaget.

use super::{Construction, GeoObject};
use crate::naming::Series;
use crate::{Definition, ObjectId};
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
}
