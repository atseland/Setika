//! Fra tolket uttrykk til objekter: navn og definisjon, manglende glidere, utseende (farge og strek) og følgeobjekter.

use super::{Parsed, written_number};
use crate::construction::image_source;
use crate::expression;
use crate::lists;
use crate::naming::{auto_name, is_valid_name};
use crate::style::PALETTE;
use crate::symbolic::{self, StateLookup};
use crate::{Construction, Dash, Definition, GeoError, Labeling, ObjectId, ObjectKind, SliderSpec};
use setika_expr::Expr;
use std::collections::BTreeSet;
use std::ops::Range;

impl Construction {
    pub(super) fn taken_names(&self) -> BTreeSet<String> {
        self.objects().map(|o| o.name.clone()).chain(self.reserved_names().cloned()).collect()
    }

    /// Navnet på en funksjon uten navn i uttrykket: det den har ved redigering (`keep`), ellers
    /// neste ledige.
    fn function_name(&self, value: &Expr, keep: Option<&str>) -> String {
        keep.map_or_else(
            || {
                let mut taken = self.taken_names();
                taken.extend(value.free_symbols());
                // `f` er ikke ledig når `f'` er noe annet enn den deriverte av den (D335).
                auto_name(ObjectKind::Function, |n| {
                    taken.contains(n) || self.primed_in_use(n).is_some()
                })
            },
            str::to_owned,
        )
    }

    /// Den deriverte av funksjonen `f` heter `f'` (D335): `f'(x)`, `f'` og `Deriver(f)` gir navnet
    /// `f'` når det er ledig (eller er objektets eget, `keep`), og `f'(x)` skrives om til
    /// `Deriver(f)`, så objektet følger `f` uten å vise til seg selv. `None` når `f` ikke er en
    /// funksjon av variabelen i kallet.
    fn derived(&self, value: &Expr, keep: Option<&str>) -> Option<(String, Expr)> {
        let (name, derivative) = symbolic::derivative_form(value)?;
        let base = self.find(name.trim_end_matches('\'')).and_then(|id| self.get(id))?;
        let Some(Expr::Assign { params: Some(params), .. }) = base.definition.expr() else {
            return None;
        };
        let variable = match value {
            Expr::Call { name, args } if name.ends_with('\'') => match args.as_slice() {
                [Expr::Symbol(x)] => Some(x),
                _ => None,
            },
            _ => None,
        };
        let fits = base.kind == ObjectKind::Function
            && params.len() == 1
            && variable.is_none_or(|x| *x == params[0]);
        let free = keep == Some(name.as_str()) || !self.taken_names().contains(&name);
        (fits && free && is_valid_name(&name)).then_some((name, derivative))
    }

    /// Gi uttrykk uten funksjonshode den formen de lagres i: `x^2` blir `f(x) = x^2`.
    fn shape_input(&self, expr: Expr, keep: Option<&str>) -> Parsed {
        let (name, value) = match expr {
            Expr::Assign { name, params: Some(params), mut pieces } => {
                // `g(x) := y = 2x + 1` er funksjonen `2x + 1`, som når en kommando gir likningen.
                for piece in &mut pieces {
                    let value = std::mem::replace(&mut piece.value, Expr::int(0));
                    piece.value = symbolic::line_function(Some(&params), value);
                }
                let expr = Expr::Assign { name: name.clone(), params: Some(params), pieces };
                return Parsed { name: Some(name), expr };
            }
            Expr::Assign { name, params: None, mut pieces } => (Some(name), pieces.remove(0).value),
            other => (None, other),
        };
        let structural = crate::space::is_space_value(&self.state, &value)
            || expression::is_region(&value)
            || expression::curve_parts(&value).is_some()
            || crate::ode::is_call(&value)
            || expression::text_parts(&value).is_some()
            || matches!(value, Expr::List(_) | Expr::Text(_) | Expr::Tuple(_));
        // `x` i vilkåret til `Filtrer` gjør ikke uttrykket til en funksjon.
        if structural || !lists::uses_x(&value) {
            return Parsed { name, expr: value };
        }
        let (name, value) =
            match name.map(|n| (n, value.clone())).or_else(|| self.derived(&value, keep)) {
                Some(found) => found,
                None => (self.function_name(&value, keep), value),
            };
        let expr = Expr::assign(name.clone(), Some(vec!["x".to_owned()]), value);
        Parsed { name: Some(name), expr }
    }

    /// Som [`Self::shape_input`], men et uttrykk med CAS-kommandoer får form etter svaret.
    pub(super) fn shape(&self, expr: Expr, keep: Option<&str>) -> Result<Parsed, GeoError> {
        if !symbolic::contains(&expr, &StateLookup(&self.state)) {
            return Ok(self.shape_input(expr, keep));
        }
        let (name, value) = match expr {
            Expr::Assign { name, params: Some(params), pieces } => {
                let expr = Expr::Assign { name: name.clone(), params: Some(params), pieces };
                return Ok(Parsed { name: Some(name), expr });
            }
            Expr::Assign { name, params: None, mut pieces } => (Some(name), pieces.remove(0).value),
            other => (None, other),
        };
        // Den deriverte av `f` heter `f'` og er `Deriver(f)` også når den er konstant.
        let (name, value) = match name {
            Some(name) => (Some(name), value),
            None => match self.derived(&value, keep) {
                Some((name, derivative)) => (Some(name), derivative),
                None => (None, value),
            },
        };
        let found = symbolic::scan(&self.state, &value);
        if let Some(e) = found.unknown {
            return Err(e);
        }
        let Some(param) = symbolic::result_parameter(&self.state, &value, &found.missing)? else {
            return Ok(Parsed { name, expr: value });
        };
        let name = name.unwrap_or_else(|| self.function_name(&value, keep));
        let expr = Expr::assign(name.clone(), Some(vec![param]), value);
        Ok(Parsed { name: Some(name), expr })
    }

    /// En kommando som ikke ga noe svar, avvises når den skrives inn.
    pub(super) fn require_result(&self, id: ObjectId) -> Result<(), GeoError> {
        match self.get(id).and_then(crate::GeoObject::symbolic_result) {
            Some(Err(message)) => Err(GeoError::Symbolic(message.clone())),
            // `Verdi(sted, x)` som ikke har noen verdi, sier hvorfor.
            _ => match self.get(id).and_then(|o| o.definition.expr()) {
                Some(expr) => match crate::paths::undefined_reason(&self.state, expr) {
                    Some(message) => Err(GeoError::InvalidExpression(message)),
                    None => Ok(()),
                },
                None => Ok(()),
            },
        }
    }

    /// Lag en glider med verdien 1 for hvert navn i uttrykket som ikke er definert.
    pub(super) fn add_missing_sliders(
        &mut self,
        expr: &Expr,
        own: Option<&str>,
    ) -> Result<Vec<ObjectId>, GeoError> {
        // Kommandoargumenter og målefunksjoner viser til objekter som må finnes.
        if matches!(expr, Expr::Call { name, args } if expression::is_hook(name)
            // Kommandoene viser til objekter som må finnes.
            || crate::space::claims(&self.state, name, args))
        {
            return Ok(Vec::new());
        }
        let mut called = BTreeSet::new();
        let names = if symbolic::contains(expr, &StateLookup(&self.state)) {
            symbolic::scan(&self.state, expr).missing
        } else {
            expression::called_names(expr, &mut called);
            expression::free_names(expr)
        };
        let mut reserved = BTreeSet::new();
        lists::never_sliders(expr, &mut reserved);
        crate::paths::never_sliders(expr, &mut reserved);
        if own.is_some_and(|n| names.contains(n) || called.contains(n)) {
            return Err(GeoError::Cycle);
        }
        let missing: Vec<String> = names
            .into_iter()
            .filter(|n| self.find(n).is_none() && is_valid_name(n))
            .filter(|n| !reserved.contains(n))
            // Cellereferanser leser fra regnearket og blir aldri glidere.
            .filter(|n| crate::sheet::cell_name(n).is_none())
            .collect();
        missing
            .into_iter()
            .map(|name| {
                let id = self.insert(Some(name), Definition::Expression(Expr::int(1)))?;
                self.dress(id, true)?;
                Ok(id)
            })
            .collect()
    }

    /// Lag en glider med verdien 1 og navnet `name`, som et hjelpeobjekt (`auxiliary`): en rad
    /// eier den, og navnet er ikke et navn eleven skriver (G1, brukerens valg 2026-12-14). Navnet
    /// må være ledig og gyldig.
    pub fn add_hidden_slider(&mut self, name: &str) -> Result<ObjectId, GeoError> {
        self.transaction(|c| {
            if c.name_taken(name) {
                return Err(GeoError::NameInUse(name.to_owned()));
            }
            let id = c.insert(Some(name.to_owned()), Definition::Expression(Expr::int(1)))?;
            c.dress(id, true)?;
            c.edit(|state| {
                state.get_mut(id)?.auxiliary = true;
                Ok(())
            })?;
            Ok(id)
        })
    }

    /// Utseendet et inntastet objekt får: glider på frie tall og, for nye objekter, farge etter
    /// tur.
    pub(super) fn dress(&mut self, id: ObjectId, new: bool) -> Result<(), GeoError> {
        let own = self.get(id).is_some_and(is_curve);
        let (colored, dash) = if own {
            self.next_curve_style(id)
        } else {
            let used =
                self.objects().filter(|o| o.id < id && takes_palette(o) && !is_curve(o)).count();
            (PALETTE[used % PALETTE.len()], Dash::Auto)
        };
        self.edit(|state| {
            let object = state.get_mut(id)?;
            if new && takes_palette(object) {
                object.style.color = colored.to_owned();
                if own {
                    object.style.look.dash = dash;
                }
            }
            // Navnet ville stått midt i retningsfeltet.
            if new && object.definition.expr().is_some_and(crate::ode::is_field) {
                object.style.label_visible = false;
            }
            let free = object.parents().is_empty()
                && matches!(object.kind, ObjectKind::Number | ObjectKind::Angle);
            let written = object.definition.expr().and_then(written_number);
            match (free, written) {
                (true, Some(value)) => {
                    let angle = object.kind == ObjectKind::Angle;
                    let mut spec = object.slider.unwrap_or(if angle {
                        SliderSpec {
                            min: 0.0,
                            max: std::f64::consts::TAU,
                            step: std::f64::consts::PI / 180.0,
                            position: None,
                            curve: false,
                        }
                    } else {
                        SliderSpec::default()
                    });
                    spec.include(value);
                    object.slider = Some(spec);
                }
                _ => object.slider = None,
            }
            Ok(())
        })
    }

    /// Legg til en definisjon med det den lager i tillegg, likt for skrevet og verktøy: en
    /// mangekant får sidene som ikke er tegnet fra før, en regulær mangekant hjørnene utover de to
    /// første punktene, og bildet av en mangekant hjørnene sine. Det første id-et er objektet selv.
    pub(crate) fn add_with_companions(
        &mut self,
        name: Option<String>,
        definition: Definition,
    ) -> Result<Vec<ObjectId>, GeoError> {
        self.transaction(|c| {
            let corners = c.own_corners(&definition);
            let sides = match &definition {
                Definition::Polygon { points } => polygon_sides(c, points),
                _ => Vec::new(),
            };
            let id = c.insert(name, definition)?;
            let mut created = vec![id];
            for index in corners {
                created.push(c.insert(None, Definition::PolygonVertex { polygon: id, index })?);
            }
            created.extend(c.insert_sides(sides)?);
            Ok(created)
        })
    }

    /// Hjørnene som lages med figuren `definition`: de nye i en regulær mangekant, og alle i bildet
    /// av en mangekant.
    fn own_corners(&self, definition: &Definition) -> Range<usize> {
        if let Definition::RegularPolygon { n, .. } = definition {
            return 2..*n as usize;
        }
        image_source(&self.state, definition)
            .and_then(|source| self.get(source))
            .filter(|o| o.kind == ObjectKind::Polygon)
            .and_then(|o| match (&o.definition, o.value.as_polygon()) {
                (Definition::Polygon { points }, _) => Some(points.len()),
                (Definition::RegularPolygon { n, .. }, _) => Some(*n as usize),
                (_, points) => points.map(<[_]>::len),
            })
            .map_or(0..0, |n| 0..n)
    }

    /// Gi `id` definisjonen `definition`. Får mangekanten, eller bildene av den, flere hjørner enn
    /// før, lages de som når figuren skrives inn, og får de færre, går de overflødige med det som bygger
    /// på dem. Hjørner eleven har slettet, kommer ikke tilbake, bortsett fra når figuren har vært
    /// borte og kommer igjen (`woken`).
    pub(super) fn redefine_with_corners(
        &mut self,
        id: ObjectId,
        definition: Definition,
        woken: bool,
    ) -> Result<(), GeoError> {
        let own = |c: &Self, id: ObjectId| {
            c.get(id).map_or(0..0, |object| c.own_corners(&object.definition))
        };
        let figures: Vec<(ObjectId, Range<usize>)> = self
            .deletion_set(&[id])
            .into_iter()
            .map(|figure| (figure, own(self, figure)))
            .filter(|(figure, corners)| *figure == id || !corners.is_empty())
            .collect();
        self.redefine(id, definition)?;
        for (figure, before) in figures {
            let now = own(self, figure);
            let corners: Vec<(usize, ObjectId)> = self
                .objects()
                .filter_map(|o| match o.definition {
                    Definition::PolygonVertex { polygon, index } if polygon == figure => {
                        Some((index, o.id))
                    }
                    _ => None,
                })
                .collect();
            let gone = |(index, id): &(usize, ObjectId)| (*index >= now.end).then_some(*id);
            let gone: Vec<ObjectId> = corners.iter().filter_map(gone).collect();
            if !now.is_empty() && !gone.is_empty() {
                self.delete_many(&gone)?;
            }
            let visible = self.get(figure).is_some_and(|o| o.style.visible);
            let missing = |index: &usize| {
                (woken || *index >= before.end) && !corners.iter().any(|(i, _)| i == index)
            };
            for index in now.filter(missing) {
                let vertex = Definition::PolygonVertex { polygon: figure, index };
                let corner = self.insert(None, vertex)?;
                self.set_visible(corner, visible)?;
            }
        }
        Ok(())
    }
}

/// En side som skal lages for en mangekant.
pub(super) struct Side {
    pub(super) definition: Definition,
    /// Hjørnet overfor siden når mangekanten er en trekant (skolens navn: siden overfor A heter
    /// `a`). `None` for andre mangekanter, som beholder tegnerekkefølgen.
    opposite: Option<ObjectId>,
}

/// Sidene i mangekanten gjennom `points` som ikke er tegnet fra før.
pub(super) fn polygon_sides(c: &Construction, points: &[ObjectId]) -> Vec<Side> {
    let triangle = points.len() == 3
        && points[0] != points[1]
        && points[1] != points[2]
        && points[0] != points[2];
    let mut sides = Vec::new();
    for (i, &a) in points.iter().enumerate() {
        let b = points[(i + 1) % points.len()];
        let drawn = c.objects().any(|o| {
            matches!(o.definition, Definition::Segment { a: p, b: q }
                if (p, q) == (a, b) || (p, q) == (b, a))
        });
        if a != b && !drawn {
            let opposite = triangle.then(|| points[(i + 2) % 3]);
            sides.push(Side { definition: Definition::Segment { a, b }, opposite });
        }
    }
    sides
}

impl Construction {
    /// Navnet siden overfor hjørnet `opposite` får: den lille bokstaven til hjørnet når det heter
    /// én stor bokstav (`A` gir `a`). Er navnet tatt, får siden neste ledige med indeks (`a_1`),
    /// uten at noe som finnes endres. Hjørner med andre navn gir `None`, og siden får da det
    /// neste ledige automatiske navnet.
    fn side_name(&self, opposite: ObjectId) -> Option<String> {
        let corner = &self.get(opposite)?.name;
        let mut letters = corner.chars();
        let letter = letters.next().filter(|c| c.is_uppercase() && letters.next().is_none())?;
        let small: String = letter.to_lowercase().collect();
        // `e`, `i`, `x`, `y` og `z` har fast betydning og kan ikke være navn.
        is_valid_name(&small).then_some(())?;
        std::iter::once(small.clone())
            .chain((1..).map(|n| format!("{small}_{n}")))
            .find(|name| !self.name_taken(name))
    }

    /// Lag sidene. Sidene med navn etter hjørnet overfor lages først, så en side uten (hjørnet
    /// heter ikke én stor bokstav) aldri tar et navn en annen skulle hatt. Rekkefølgen i svaret er
    /// den sidene ble gitt i. I en trekant vises navnene i figuren (også reservenavn), om ikke
    /// eleven har slått navnelapper av.
    pub(super) fn insert_sides(&mut self, sides: Vec<Side>) -> Result<Vec<ObjectId>, GeoError> {
        let names: Vec<Option<String>> = sides
            .iter()
            .map(|side| side.opposite.and_then(|corner| self.side_name(corner)))
            .collect();
        let order = (0..sides.len())
            .filter(|i| names[*i].is_some())
            .chain((0..sides.len()).filter(|i| names[*i].is_none()));
        let mut created: Vec<Option<ObjectId>> = vec![None; sides.len()];
        for i in order {
            // Alle sidene i en trekant viser navnet, også de som fikk et reservenavn.
            let labelled = sides[i].opposite.is_some();
            let id = self.insert(names[i].clone(), sides[i].definition.clone())?;
            if labelled && self.labeling == Labeling::Automatic {
                self.edit(|state| {
                    state.get_mut(id)?.style.label_visible = true;
                    Ok(())
                })?;
            }
            created[i] = Some(id);
        }
        Ok(created.into_iter().flatten().collect())
    }
}

/// Kurver som deler rotasjonen av farge og strek: funksjoner, innskrevne likninger og kjeglesnitt
/// og parameterkurver. Konstruerte kjeglesnitt beholder sin stil.
pub(super) fn is_curve(object: &crate::GeoObject) -> bool {
    matches!(object.kind, ObjectKind::Function | ObjectKind::Equation | ObjectKind::Curve)
        || (object.kind == ObjectKind::Conic
            && matches!(object.definition, Definition::Expression(_)))
}

const CURVE_DASHES: [Dash; 4] = [Dash::Auto, Dash::Dashed, Dash::Dotted, Dash::DashDot];
/// Antall ulike par av farge og strek før rotasjonen gjentar seg.
const CURVE_SLOTS: usize = 12;

impl Construction {
    /// Antall koordinater kurvefunksjonen `expr` (`a(t) := …`) gir når den regnes ut mot
    /// objektene: `a(t) := v'(t)` for en romkurve `v` gir 3. `None` når den ikke er en
    /// kurvefunksjon (E88).
    pub fn curve_function_size(&self, expr: &Expr) -> Option<usize> {
        let written = expr.curve_function().map(|f| f.coordinates.len());
        written.or_else(|| symbolic::computed_curve(&self.state, expr))
    }

    /// Neste stilplass (farge og strek) for en kurve: den første som ingen andre kurver bruker.
    /// Er alle brukt, går det etter tur på antall kurver. Utfallet avhenger bare av de andre
    /// kurvene, så det er det samme etter lagring og gjenåpning.
    pub(crate) fn next_curve_style(&self, except: ObjectId) -> (&'static str, Dash) {
        let others: Vec<&crate::GeoObject> =
            self.objects().filter(|o| o.id != except && is_curve(o)).collect();
        let slot = |i: usize| (PALETTE[i % PALETTE.len()], CURVE_DASHES[i % CURVE_DASHES.len()]);
        (0..CURVE_SLOTS)
            .map(slot)
            .find(|(color, dash)| {
                !others.iter().any(|o| o.style.color == *color && o.style.look.dash == *dash)
            })
            .unwrap_or_else(|| slot(others.len() % CURVE_SLOTS))
    }
}

/// Objekter som får farge etter tur (og strektype, for kurver) når de skrives inn.
fn takes_palette(object: &crate::GeoObject) -> bool {
    object.kind.is_sampled()
        || matches!(object.kind, ObjectKind::Surface | ObjectKind::Curve3)
        // Innskrevne likninger får farge etter tur, konstruerte ikke.
        || (object.kind == ObjectKind::Conic
            && matches!(object.definition, Definition::Expression(_)))
        || matches!(object.kind, ObjectKind::Number | ObjectKind::List)
}
