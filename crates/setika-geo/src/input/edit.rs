//! Redigering av eksisterende objekter fra inntasting, og kopiering.

use super::shape::{is_curve, polygon_sides};
use super::{Intent, Sliders, no_points, several_solutions, undefined_unless_created};
use crate::graph;
use crate::search::WHOLE_LINE;
use crate::style::PALETTE;
use crate::{Construction, Definition, GeoError, ObjectId, ObjectKind};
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
            let chosen = matches!(&expr, Expr::Assign { params: None, .. });
            if chosen {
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
            // Var objektet ikke en likning før, var det ikke noe å merke over.
            if chosen {
                c.mark_named(id)?;
            }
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
                Intent::Split(parts) => return c.edit_solutions(ids, parts),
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
            for (at, (id, definition)) in ids.iter().zip(&found).enumerate() {
                let was = c.state.get(*id)?.kind;
                c.redefine(*id, definition.clone())?;
                c.name_for_kind(*id, was, at == 0)?;
            }
            let shown = c.any_visible(ids);
            for definition in found.iter().skip(ids.len()) {
                let made = c.add_with_companions(None, definition.clone())?;
                made.into_iter().try_for_each(|id| c.set_visible(id, shown))?;
            }
            c.drop_solutions(ids.get(found.len()..).unwrap_or_default())
        })
    }

    /// [`Self::edit_input_all`] for løsninger som er hvert sitt uttrykk (`Tangent(P, f, n)`,
    /// `Skjæring(kule, linje, n)`).
    fn edit_solutions(&mut self, ids: &[ObjectId], parts: Vec<Expr>) -> Result<(), GeoError> {
        let shown = self.any_visible(ids);
        let count = parts.len();
        for (at, part) in parts.into_iter().enumerate() {
            if let Some(&id) = ids.get(at) {
                let was = self.state.get(id)?.kind;
                self.edit_input(id, part)?;
                self.name_for_kind(id, was, at == 0)?;
                continue;
            }
            let made = self.input_with(part, Sliders::Reject)?;
            made.into_iter().try_for_each(|id| self.set_visible(id, shown))?;
        }
        self.drop_solutions(ids.get(count..).unwrap_or_default())
    }

    /// En løsning med navn fra appen som er blitt et annet slag (et punkt som er blitt en linje),
    /// får navnet en ny løsning ville fått (E104). Den første (`own`) er radens eget objekt, og
    /// bytter bare mellom punkt og ikke-punkt, som når raden gir én løsning. Navnet settes før
    /// neste løsning lages, så de får navnene i rekkefølge.
    fn name_for_kind(&mut self, id: ObjectId, was: ObjectKind, own: bool) -> Result<(), GeoError> {
        let object = self.state.get(id)?;
        let point = |kind| matches!(kind, ObjectKind::Point | ObjectKind::Point3);
        if object.kind == was || !object.auto_named || (own && point(object.kind) == point(was)) {
            return Ok(());
        }
        let name = self.free_name(object.kind, &Default::default());
        self.rename_automatic(id, &name)
    }

    /// Er en av løsningene synlig? Har eleven skjult dem alle, står en ny løsning også skjult.
    fn any_visible(&self, ids: &[ObjectId]) -> bool {
        ids.iter().any(|id| self.get(*id).is_some_and(|o| o.style.visible))
    }

    /// Løsninger kallet ikke gir lenger: de går, eller skjules når noe bygger på dem.
    fn drop_solutions(&mut self, ids: &[ObjectId]) -> Result<(), GeoError> {
        for &id in ids {
            if self.deletion_set(&[id]).len() == 1 {
                self.delete(id)?;
            } else {
                self.set_visible(id, false)?;
            }
        }
        Ok(())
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
