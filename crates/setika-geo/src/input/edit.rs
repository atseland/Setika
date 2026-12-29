//! Redigering av eksisterende objekter fra inntasting, og kopiering.

use super::shape::{is_curve, polygon_sides};
use super::{Intent, Sliders, no_points, several_solutions, undefined_unless_created};
use crate::graph;
use crate::search::WHOLE_LINE;
use crate::style::PALETTE;
use crate::{Construction, Definition, GeoError, ObjectId};
use setika_expr::Expr;
use setika_expr::msg;

impl Construction {
    /// Endre definisjonen av et objekt til det uttrykket sier; navn som ikke er definert, avvises
    /// ([`Sliders::Reject`]).
    pub fn edit_input(&mut self, id: ObjectId, expr: Expr) -> Result<(), GeoError> {
        self.edit_input_with(id, expr, Sliders::Reject)
    }

    /// Endre definisjonen av et objekt til det uttrykket sier. Et nytt navn i uttrykket gir
    /// objektet det navnet. Navn som ikke er definert, blir glidere eller avvises, som ved
    /// [`Self::input_with`]. Et objekt raden venter med ([`Self::rest`]), kommer tilbake i figuren.
    pub fn edit_input_with(
        &mut self,
        id: ObjectId,
        expr: Expr,
        sliders: Sliders,
    ) -> Result<(), GeoError> {
        let expr = crate::paths::histogram_input(&self.state, expr)?;
        self.transaction(|c| {
            let mut made = Vec::new();
            let woken = !c.wake(id, &expr, false)?.is_empty();
            let old = c.state.get(id)?.name.clone();
            let given = match &expr {
                Expr::Assign { name, .. } => Some(name.clone()),
                _ => None,
            };
            if let Some(new) = given.as_deref().filter(|n| *n != old) {
                c.rename(id, new)?;
            }
            if matches!(&expr, Expr::Assign { params: None, .. }) {
                c.mark_named(id)?;
            }
            let name = given.unwrap_or(old);
            // Samme tolkning som ved inntasting.
            let found = match c.classify(&expr)? {
                Intent::Value => None,
                Intent::Commands(definitions) => Some(definitions),
                Intent::Graph(kind, ids) => {
                    let (from, to) = WHOLE_LINE;
                    let found = graph::definitions(&c.state, kind, &ids, from, to);
                    if found.is_empty() {
                        return Err(c.nothing_in_range(kind, &ids).unwrap_or_else(no_points));
                    }
                    Some(found)
                }
                Intent::Split(parts) => return Err(several_solutions(&expr, parts.len())),
                Intent::Action => {
                    return Err(GeoError::InvalidDefinition(msg!("geo.actionDefinition")));
                }
            };
            if let Some(definitions) = found {
                return match definitions.as_slice() {
                    // En mangekant med nye hjørner får sidene den ikke har fra før, som når den
                    // skrives inn. Er hjørnene de samme, lages ingen side eleven har slettet.
                    [definition @ Definition::Polygon { points }]
                        if woken || c.state.get(id)?.definition != *definition =>
                    {
                        let sides = polygon_sides(c, points);
                        c.redefine(id, definition.clone())?;
                        c.insert_sides(sides).map(drop)
                    }
                    [definition] => c.redefine(id, definition.clone()),
                    [] => Err(no_points()),
                    several => Err(several_solutions(&expr, several.len())),
                };
            }
            let parsed = c.shape(expr, Some(&name))?;
            // `f'(x)` redigert til noe annet gir slipp på navnet `f'`, og en rad redigert til
            // `f''(x)` heter `f''` (D335).
            let renamed = parsed.name.clone().filter(|n| *n != name);
            c.replace(id, parsed.expr, &mut made)?;
            let object = c.state.get(id)?;
            let renamed = renamed.or_else(|| {
                crate::construction::claims_derivative(&c.state, &name, &object.definition)
                    .then(|| c.free_name(object.kind, &Default::default()))
            });
            if let Some(new) = renamed {
                c.rename(id, &new)?;
            }
            c.require_result(id)?;
            undefined_unless_created(sliders, made)
        })
    }

    /// Som [`Self::edit_input`] for en rad som eier alle løsningene av en kommando (`E :=
    /// Skjæring(c, l)` med to punkter): `ids` er objektene, løsning for løsning (det første får
    /// navnet i uttrykket). Hver av dem får sin løsning i den nye kommandoen. Gir kommandoen flere
    /// løsninger enn det er objekter, lages de som mangler; færre, går de overflødige (eller
    /// skjules når noe bygger på dem). Venter raden med objektene ([`Self::rest`]), er `ids` bare
    /// det første. Alt eller ingenting.
    pub fn edit_input_all(&mut self, ids: &[ObjectId], expr: Expr) -> Result<(), GeoError> {
        let Some((&first, _)) = ids.split_first() else { return Ok(()) };
        self.transaction(|c| {
            let woken = c.wake(first, &expr, true)?;
            let ids = if woken.is_empty() { ids } else { &woken };
            let found = match c.classify(&expr)? {
                Intent::Commands(found) => found,
                Intent::Graph(kind, graph_ids) => {
                    let (from, to) = WHOLE_LINE;
                    let found = graph::definitions(&c.state, kind, &graph_ids, from, to);
                    // Som i `edit_input`: et søk som bare så utsnittet, beviser ikke «ingen».
                    if found.is_empty() {
                        return Err(c.nothing_in_range(kind, &graph_ids).unwrap_or_else(no_points));
                    }
                    found
                }
                _ => return c.edit_input(first, expr),
            };
            if found.is_empty() {
                return Err(no_points());
            }
            let old = c.state.get(first)?.name.clone();
            if let Expr::Assign { name, .. } = &expr
                && *name != old
            {
                c.rename(first, name)?;
            }
            for (id, definition) in ids.iter().zip(&found) {
                c.redefine(*id, definition.clone())?;
            }
            for definition in found.iter().skip(ids.len()) {
                c.add_with_companions(None, definition.clone())?;
            }
            for &id in ids.iter().skip(found.len()) {
                if c.deletion_set(&[id]).len() == 1 {
                    c.delete(id)?;
                } else {
                    c.set_visible(id, false)?;
                }
            }
            Ok(())
        })
    }

    /// Kopi av et objekt, med nytt navn.
    pub fn duplicate(&mut self, id: ObjectId) -> Result<ObjectId, GeoError> {
        let object = self.state.get(id)?;
        let (definition, style, slider) =
            (object.definition.clone(), object.style.clone(), object.slider);
        self.transaction(|c| {
            let copy = c.insert(None, definition)?;
            let curve = c.get(copy).is_some_and(is_curve);
            let (color, dash) = if curve {
                let (color, dash) = c.next_curve_style(copy);
                (color.to_owned(), Some(dash))
            } else {
                (PALETTE[(c.len() - 1) % PALETTE.len()].to_owned(), None)
            };
            c.edit(|state| {
                let object = state.get_mut(copy)?;
                object.style = crate::Style { color, ..style };
                if let Some(dash) = dash {
                    object.style.look.dash = dash;
                }
                object.slider = slider;
                Ok(())
            })?;
            Ok(copy)
        })
    }
}
