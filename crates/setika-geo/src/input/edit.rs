//! Redigering av eksisterende objekter fra inntasting, og kopiering.

use super::shape::{is_curve, polygon_sides};
use super::{Intent, Sliders, no_points, several_solutions, undefined_unless_created};
use crate::style::PALETTE;
use crate::{Construction, Definition, Dimension, GeoError, ObjectId, ObjectKind};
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
                Intent::Graph(kind, ids) => Some(c.graph_solutions(kind, &ids)?),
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
                        let sides = polygon_sides(c, points, Some(id));
                        c.redefine_with_corners(id, definition.clone(), woken)?;
                        c.insert_sides(sides).map(drop)
                    }
                    [definition] => c.redefine_with_corners(id, definition.clone(), woken),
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
                Intent::Graph(kind, graph_ids) => c.graph_solutions(kind, &graph_ids)?,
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
        let first = parts.first().cloned();
        let call = first.as_ref().and_then(numbered_call);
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
        // De andre løsningene av det samme kallet står uten verdi, som i en skjæring med en kule, til
        // de finnes igjen. Da har eleven navnet og stilen, og det som bygger på dem, følger med.
        let gone = ids.iter().skip(count).copied().filter(|&id| {
            let now = self.get(id).and_then(|o| o.definition.expr()).and_then(numbered_call);
            now.is_none() || now != call
        });
        self.drop_solutions(&gone.collect::<Vec<_>>())
    }

    /// Løsningene et kall har fått i tillegg til `ids`, som er alle løsningene en rad har
    /// (`Skjæring(f, l)` uten nummer), lages. Objektene endres når et tall eller et punkt dras, uten
    /// at raden leses på nytt. Er løsningene skjult, er de nye det også.
    pub fn add_missing_solutions(&mut self, ids: &[ObjectId]) -> Result<(), GeoError> {
        let Some(&first) = ids.first() else { return Ok(()) };
        let expr = self.definition_expr(first)?;
        let Some((name, args)) = numbered_call(&expr) else { return Ok(()) };
        let number = |id: &ObjectId| {
            let expr = self.definition_expr(*id).ok()?;
            let Expr::Call { args, .. } = expr.assigned_value().unwrap_or(&expr) else {
                return None;
            };
            let number = crate::construction::literal_value(args.last()?)?;
            (number.fract() == 0.0 && number >= 1.0).then_some(number as usize)
        };
        let has: Vec<usize> = ids.iter().filter_map(number).collect();
        let missing = |n: usize| !has.contains(&n);
        let shown = self.any_visible(ids);
        if let Some(count) = crate::space::curve_hits(&self.state, name, args) {
            let calls = (1..=count).filter(|n| missing(*n)).map(|n| {
                let number = Expr::int(i64::try_from(n).unwrap_or(i64::MAX));
                Expr::call(name, args.iter().cloned().chain([number]).collect())
            });
            return self.add_solutions(calls.collect(), shown, |c, call| {
                c.input_with(call, Sliders::Reject)
            });
        }
        if self.state.dimension == Dimension::Space {
            return Ok(());
        }
        // Det siste tallet er bare et nummer når kallet uten det gir objektet på den plassen
        // (`PunktPå(c, 3.2, 2.9)` er et punkt, ikke nr. 2.9 av noe).
        let (Some(at), definition) = (number(&first), &self.state.get(first)?.definition) else {
            return Ok(());
        };
        fn only<T>(found: Vec<T>, missing: impl Fn(usize) -> bool) -> Vec<T> {
            (1..).zip(found).filter(|(n, _)| missing(*n)).map(|(_, one)| one).collect()
        }
        let found = match self.classify(&Expr::call(name, args.to_vec()))? {
            Intent::Commands(found) => found,
            Intent::Graph(kind, graph_ids) => self.graph_solutions(kind, &graph_ids)?,
            Intent::Split(parts) => {
                if parts.get(at - 1) != Some(expr.assigned_value().unwrap_or(&expr)) {
                    return Ok(());
                }
                return self.add_solutions(only(parts, missing), shown, |c, call| {
                    c.input_with(call, Sliders::Reject)
                });
            }
            Intent::Value | Intent::Action => return Ok(()),
        };
        if found.get(at - 1) != Some(definition) {
            return Ok(());
        }
        self.add_solutions(only(found, missing), shown, |c, definition| {
            c.add_with_companions(None, definition)
        })
    }

    fn add_solutions<T>(
        &mut self,
        solutions: Vec<T>,
        shown: bool,
        add: impl Fn(&mut Self, T) -> Result<Vec<ObjectId>, GeoError>,
    ) -> Result<(), GeoError> {
        if solutions.is_empty() {
            return Ok(());
        }
        self.transaction(|c| {
            for solution in solutions {
                let made = add(c, solution)?;
                made.into_iter().try_for_each(|id| c.set_visible(id, shown))?;
            }
            Ok(())
        })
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

/// Kallet i en definisjon som slutter med et løsningsnummer, uten nummeret: navnet og argumentene.
fn numbered_call(expr: &Expr) -> Option<(&str, &[Expr])> {
    let Expr::Call { name, args } = expr.assigned_value().unwrap_or(expr) else { return None };
    match args.split_last()? {
        (Expr::Number(_), rest) => Some((name, rest)),
        _ => None,
    }
}
