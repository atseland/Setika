//! Objekttilstanden: `GeoObject`, `TextRow` og `State` (objekttabellen med utregning av ett objekt), og små hjelpere for standardutseende og tallskriving.

use super::Dimension;
use crate::command;
use crate::compute::{self, analyze};
use crate::defer::{self, Deferral};
use crate::expression;
use crate::graph;
use crate::object_table::Objects;
use crate::sheet::SheetData;
use crate::{Definition, GeoError, GeoValue, ObjectId, ObjectKind, SliderSpec, Style};
use setika_expr::Message;
use setika_expr::msg;
use setika_expr::{Expr, Number, UnaryOp};
use std::collections::BTreeMap;
use std::sync::Arc;

/// Et objekt i konstruksjonen. Endres bare gjennom [`Construction`].
#[derive(Debug, Clone, PartialEq)]
pub struct GeoObject {
    pub id: ObjectId,
    pub name: String,
    pub definition: Definition,
    pub kind: ObjectKind,
    pub value: GeoValue,
    pub style: Style,
    /// Hjelpeobjekt: skjules fra CAS-radene.
    pub auxiliary: bool,
    pub slider: Option<SliderSpec>,
    pub(crate) parents: Vec<ObjectId>,
    /// Svaret fra den symbolske motoren, for definisjoner med CAS-kommandoer.
    pub(crate) derived: Option<Result<Expr, Message>>,
    /// Kravene en derivert i definisjonen har mistet i svaret (`x > 0` for `1/x`, den deriverte av
    /// `ln(x)`). Svaret vises uten dem (D345), men grafen og utregningene holder seg innenfor.
    pub(crate) lost: Vec<Expr>,
    /// Funksjonen `f(x) := Hvis(…)` som delt forskrift ([`crate::symbolic::drawn_pieces`]), når den
    /// er skrevet med `Hvis`.
    pub(crate) split: Option<Expr>,
    /// Brukeren har gitt likningen eller ulikheten navnet; da skrives den `k: …`.
    pub(crate) named: bool,
    /// Et numerisk søk bak verdien kunne ikke se alle løsningene.
    pub(crate) incomplete: bool,
    /// Noen av punktene bak verdien er funnet numerisk, ikke eksakt.
    pub(crate) approximate: bool,
    /// Navnet er valgt av motoren (`A` for `(1, 2)`), ikke skrevet eller gitt av eleven. Et slikt
    /// navn viker for et navn eleven skriver (D363).
    pub(crate) auto_named: bool,
    /// Linjestykket er laget som siden i en mangekant, ikke skrevet eller tegnet av eleven. Da kan en
    /// annen mangekant med den samme siden ta det over ([`super::Sides`]).
    pub(crate) side: bool,
    /// En mangekant er skjult med øyet, som også tar sidene, eller en side er skjult fordi alle
    /// mangekantene som har den, er det ([`super::sides`]). Gjelder bare så lenge objektet er skjult.
    pub(crate) hidden_with_sides: bool,
}

impl GeoObject {
    /// Slaget figuren viser nå. Snittet mellom en kule og et tangentplan er ett punkt, også når
    /// objektet er laget som en sirkel, som igjen blir en sirkel når planet flyttes.
    pub fn shown_kind(&self) -> ObjectKind {
        crate::space::crossing_kind(self.kind, &self.value)
    }

    /// Glideren en CAS-rad eier (`a_r1`, se [`Construction::add_hidden_slider`]): navnet er ikke
    /// eleven sitt å skrive, heller ikke når den flytter et punkt på en kurve. De andre
    /// hjelpeobjektene har ingen glider.
    pub(crate) fn is_row_slider(&self) -> bool {
        self.auxiliary && self.slider.is_some()
    }

    /// Alle uttrykkene objektet har: i definisjonen, i vilkåret og i fargen.
    pub(crate) fn expressions(&self) -> impl Iterator<Item = &Expr> {
        self.definition.expr().into_iter().chain(self.style.look.expressions())
    }

    /// Verdien kommer fra et numerisk søk på en graf som svinger tettere enn søket kan se, så det
    /// kan mangle løsninger (og numrene på løsningene kan være forskjøvet).
    pub fn search_incomplete(&self) -> bool {
        self.incomplete
    }

    /// Verdien er funnet numerisk (et nullpunkt, et toppunkt eller en skjæring uten eksakt form).
    pub fn search_approximate(&self) -> bool {
        self.approximate
    }

    /// Har motoren valgt navnet selv? Da viker det for et navn eleven skriver (D363).
    pub fn auto_named(&self) -> bool {
        self.auto_named
    }

    /// Objektene verdien avhenger av direkte.
    pub fn parents(&self) -> &[ObjectId] {
        &self.parents
    }

    /// Uttrykket verdien regnes ut fra: svaret fra den symbolske motoren når definisjonen har
    /// CAS-kommandoer, ellers uttrykket i definisjonen. `None` når kommandoen ikke ga noe svar.
    pub fn effective_expr(&self) -> Option<&Expr> {
        self.split.as_ref().or_else(|| self.unsplit_expr())
    }

    fn unsplit_expr(&self) -> Option<&Expr> {
        match &self.derived {
            Some(result) => result.as_ref().ok(),
            None => self.definition.expr(),
        }
    }

    /// `Hvis` og kall av delte funksjoner i forskriften skrevet som biter, så grafen, punktene og
    /// kommandoene leser den likt.
    fn split_pieces(&self, state: &State) -> Option<Expr> {
        let whole = self.unsplit_expr()?;
        if !self.lost.is_empty() {
            return crate::symbolic::within_lost(
                whole,
                &self.lost,
                &crate::symbolic::StateLookup(state),
            );
        }
        let Expr::Assign { name, params: Some(params), pieces } = whole else { return None };
        let split =
            crate::symbolic::drawn_pieces(params, pieces, &crate::symbolic::AsWritten(state));
        (split.len() > 1 || split != *pieces).then(|| Expr::Assign {
            name: name.clone(),
            params: Some(params.clone()),
            pieces: split,
        })
    }

    /// Svaret fra den symbolske motoren, eller meldingen om hvorfor det mangler.
    pub fn symbolic_result(&self) -> Option<Result<&Expr, &Message>> {
        self.derived.as_ref().map(Result::as_ref)
    }

    /// Kan flyttes med [`Construction::drag_point`].
    pub fn is_draggable_point(&self) -> bool {
        !self.style.look.fixed
            && (matches!(
                self.definition,
                Definition::PointAtDistance { .. } | Definition::PointOnImplicit { .. }
            )
                || self.definition.free_point().is_some()
                // Også et punkt på en skrevet kurve dras langs den.
                || self.definition.is_point_on_object())
    }
}

/// En tekstrad som hører til dokumentet uten å være et objekt (en CAS-rad). Den følger med i
/// angreloggen, men konstruksjonen tolker den ikke.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TextRow {
    pub input: String,
    /// Fritt merke fra eieren av raden, f.eks. operasjonen.
    pub tag: String,
}

#[derive(Debug, Clone, Default)]
pub(crate) struct State {
    /// Delt mellom tilstandene i angreloggen; et objekt kopieres først når det endres.
    pub objects: Objects,
    pub(crate) names: Arc<BTreeMap<String, ObjectId>>,
    /// Navnene på de midlertidige objektene i en kladd (se [`crate::inline`]), holdt utenfor
    /// `names` så kladden deler navnetabellen. Tom ellers.
    pub(crate) temporary_names: BTreeMap<String, ObjectId>,
    /// Objektene en CAS-rad venter med ([`Construction::rest`](super::Construction::rest)), etter
    /// id-en til det første: de er ikke i figuren og holder ingen navn.
    pub(crate) resting: BTreeMap<ObjectId, Arc<[GeoObject]>>,
    // Glider- og cellesteg beholder normalt samme CAS-logg.
    pub(crate) rows: Arc<[TextRow]>,
    /// Vinkelenheten verdiene er regnet ut med.
    pub(crate) degrees: bool,
    /// Utsnittet av grafen (`x` fra og til) punkter på grafer uten definisjonsmengde er søkt i;
    /// se [`Construction::set_search_view`]. Ikke en del av innholdet.
    pub(crate) view: Option<(f64, f64)>,
    /// Regnearket; se [`crate::sheet`].
    pub(crate) sheet: SheetData,
    pub(crate) panels: BTreeMap<String, String>,
    /// Utsatte symbolske utregninger; ikke en del av innholdet.
    pub(crate) deferred: Deferral,
    /// Hva hvert geometrisk sted sist ble regnet ut av; ikke en del av innholdet.
    pub(crate) loci: BTreeMap<ObjectId, Arc<crate::locus::Memo>>,
    /// Planet eller rommet; se [`Dimension`]. Fast for konstruksjonen og ikke en del av innholdet.
    /// Står i tilstanden fordi tolkningen av uttrykk bare får denne; angring bytter tilstand med
    /// kopier av samme konstruksjon, så verdien endres aldri.
    pub(crate) dimension: Dimension,
    /// Tellerne for grafsøkene; delt med kladdene og kopiene, og ikke en del av innholdet.
    pub(crate) notes: graph::Notes,
}

impl PartialEq for State {
    fn eq(&self, other: &Self) -> bool {
        self.degrees == other.degrees
            && self.objects.len() == other.objects.len()
            && self
                .objects
                .iter()
                .zip(other.objects.iter())
                .all(|((a, x), (b, y))| a == b && (Arc::ptr_eq(x, y) || x == y))
            && (Arc::ptr_eq(&self.names, &other.names) || self.names == other.names)
            && self.resting == other.resting
            && (Arc::ptr_eq(&self.rows, &other.rows) || self.rows == other.rows)
            && self.sheet == other.sheet
            && self.panels == other.panels
    }
}

impl State {
    /// En kladd til å regne i: objektene, navnene og arket deles, og det en utregning ikke leser
    /// (tekstrader, paneler og det som huskes om de andre objektene), tas ikke med. Å lage den
    /// koster ikke mer jo flere objekter det er.
    pub(crate) fn draft(&self) -> State {
        State {
            objects: self.objects.clone(),
            names: Arc::clone(&self.names),
            temporary_names: self.temporary_names.clone(),
            degrees: self.degrees,
            view: self.view,
            sheet: self.sheet.clone(),
            deferred: self.deferred.draft(),
            dimension: self.dimension,
            notes: self.notes.clone(),
            ..State::default()
        }
    }

    pub fn get(&self, id: ObjectId) -> Result<&GeoObject, GeoError> {
        self.objects.get(&id).map(|o| &**o).ok_or(GeoError::UnknownObject(id))
    }

    pub(crate) fn get_mut(&mut self, id: ObjectId) -> Result<&mut GeoObject, GeoError> {
        self.objects.get_mut(&id).map(Arc::make_mut).ok_or(GeoError::UnknownObject(id))
    }

    pub(crate) fn id_of(&self, name: &str) -> Option<ObjectId> {
        self.names.get(name).or_else(|| self.temporary_names.get(name)).copied()
    }

    pub fn by_name(&self, name: &str) -> Result<&GeoObject, GeoError> {
        self.id_of(name)
            .and_then(|id| self.objects.get(&id))
            .map(|o| &**o)
            .ok_or_else(|| GeoError::UnknownName(name.to_owned()))
    }

    /// Er `name` navnet på en radglider ([`GeoObject::is_row_slider`])?
    pub(crate) fn names_row_slider(&self, name: &str) -> bool {
        self.by_name(name).is_ok_and(GeoObject::is_row_slider)
    }

    pub(crate) fn refresh(&mut self, id: ObjectId) {
        let Some(object) = self.objects.get(&id).cloned() else { return };
        // Samples med egne regler for bildebudsjettet.
        if let Definition::Locus { point, driver } = object.definition {
            drop(object);
            crate::locus::refresh(self, id, point, driver);
            return;
        }
        // Objektet skrives bare når noe er nytt, så uendrede objekter forblir delt.
        let derived = defer::derive(self, &object);
        drop(object);
        if let Some(derived) = derived
            && self.objects.get(&id).is_some_and(|o| o.derived != derived)
            && let Ok(object) = self.get_mut(id)
        {
            object.derived = derived;
        }
        if let Some(lost) = self.objects.get(&id).map(|o| crate::symbolic::lost_in(self, o))
            && self.objects.get(&id).is_some_and(|o| o.lost != lost)
            && let Ok(object) = self.get_mut(id)
        {
            object.lost = lost;
        }
        if let Some(split) = self.objects.get(&id).map(|o| o.split_pieces(self))
            && self.objects.get(&id).is_some_and(|o| o.split != split)
            && let Ok(object) = self.get_mut(id)
        {
            object.split = split;
        }
        let Some((value, flags)) =
            self.objects.get(&id).map(|o| self.notes.watching(|| compute::evaluate(self, o)))
        else {
            return;
        };
        if self.objects.get(&id).is_some_and(|o| {
            o.value != value
                || o.incomplete != flags.incomplete
                || o.approximate != flags.approximate
        }) && let Ok(object) = self.get_mut(id)
        {
            object.value = value;
            object.incomplete = flags.incomplete;
            object.approximate = flags.approximate;
        }
        crate::paths::mark_pending(self, id);
        // Et skjæringssøk som bare er gjort numerisk under bevegelsen, gjøres eksakt ved slipp.
        if flags.coarse {
            self.deferred.pending.insert(id);
        }
    }

    /// Regn ut `changed` og alt som avhenger av dem på nytt.
    pub(crate) fn recompute(&mut self, changed: &[ObjectId]) {
        let _searches = graph::SharedSearches::begin();
        for id in self.affected(changed) {
            self.refresh(id);
        }
    }

    /// Valider definisjonen til `id` på nytt (etter at navn eller typer er endret).
    pub(crate) fn reanalyze(&mut self, id: ObjectId) -> Result<(), GeoError> {
        let analysis = analyze(self, &self.get(id)?.definition)?;
        let object = self.get_mut(id)?;
        object.kind = analysis.kind;
        object.parents = analysis.parents;
        Ok(())
    }

    /// Definisjonen slik den skrives: `f(x) = x^2`, `M = Midtpunkt(A, B)`, `y = 2x + 1`.
    pub(crate) fn definition_expr(&self, id: ObjectId) -> Result<Expr, GeoError> {
        let object = self.get(id)?;
        let named = |value: Expr| Expr::assign(object.name.clone(), None, value);
        Ok(match &object.definition {
            Definition::FreePoint { x, y } => named(Expr::Tuple(vec![literal(*x)?, literal(*y)?])),
            Definition::Expression(expr) => match expr {
                Expr::Assign { .. } => expr.clone(),
                // Likninger og ulikheter uten eget navn står for seg selv.
                other if !object.named && expression::is_region(other) => other.clone(),
                other => named(other.clone()),
            },
            other => named(
                command::describe(self, other)
                    .ok_or(GeoError::InvalidDefinition(msg!("geo.unwritableDefinition")))?,
            ),
        })
    }
}

/// Standardutseendet for et nytt eller omdefinert objekt. Et sted fra et uttrykk (`Polylinje`,
/// `NLøsODE` med sluttverdi) er en kurve eleven har skrevet og får kurvefargen; Geometrisk sted
/// beholder blekkfargen.
pub(super) fn default_style(kind: ObjectKind, definition: &Definition) -> Style {
    let mut style = Style::for_kind(kind, is_free(definition));
    if kind == ObjectKind::Locus && !matches!(definition, Definition::Locus { .. }) {
        style.color = crate::PALETTE[0].to_owned();
    }
    style
}

fn is_free(def: &Definition) -> bool {
    matches!(def, Definition::PointOnImplicit { .. })
        || def.free_point().is_some()
        || def.is_point_on_object()
        || crate::space::is_free_point(def)
}

/// Fjern tilordningshodet fra `navn = verdi`, og gjør et tallpar (`(1, -2)`) til et fritt punkt.
/// Et tall med flere sifre enn et flyttall har (`1.00000000000000001`), står som det er skrevet,
/// så det som bygges på punktet, regnes med det tallet (#225). Punktet er like fritt
/// ([`Definition::free_point`]).
pub(crate) fn normalize(definition: Definition) -> Definition {
    let Definition::Expression(mut expr) = definition else { return definition };
    if let Expr::Assign { params: None, mut pieces, .. } = expr {
        expr = pieces.remove(0).value;
    }
    if let Expr::Tuple(items) = &expr
        && let [x, y] = items.as_slice()
        && let (Some(a), Some(b)) = (literal_value(x), literal_value(y))
        && same_number(x, a)
        && same_number(y, b)
    {
        return Definition::FreePoint { x: a, y: b };
    }
    Definition::Expression(expr)
}

/// Om tallet `written` er nøyaktig det [`literal`] skriver for `value`.
pub(crate) fn same_number(written: &Expr, value: f64) -> bool {
    literal(value).is_ok_and(|v| v == *written || setika_cas::same_value(written, &v))
}

pub(crate) fn literal_value(expr: &Expr) -> Option<f64> {
    match expr {
        Expr::Number(n) => Some(n.to_f64()),
        Expr::Unary { op: UnaryOp::Neg, expr } => literal_value(expr).map(|v| -v),
        _ => None,
    }
}

/// Det frie punktet `written` flyttet til `to`. En koordinat som ikke er flyttet, beholder tallet slik
/// det er skrevet, også når det har flere sifre enn et flyttall.
pub(crate) fn moved(written: &Definition, to: &[f64]) -> Result<Definition, GeoError> {
    let old = match written {
        Definition::Expression(Expr::Tuple(items)) => items.as_slice(),
        _ => &[],
    };
    let coordinate = |(i, v): (usize, &f64)| match old.get(i) {
        Some(e) if literal_value(e) == Some(*v) => Ok(e.clone()),
        _ => literal(*v),
    };
    let items = to.iter().enumerate().map(coordinate).collect::<Result<_, _>>()?;
    Ok(normalize(Definition::Expression(Expr::Tuple(items))))
}

/// Tallet skrevet slik parseren ville laget det.
pub(crate) fn literal(value: f64) -> Result<Expr, GeoError> {
    if value < 0.0 {
        return Ok(Expr::negate(literal(-value)?));
    }
    if value.fract() == 0.0 && value < 1e15 {
        return Ok(Expr::int(value as i64));
    }
    Number::decimal(value).map(Expr::Number).ok_or(GeoError::InvalidDefinition(msg!("geo.finite")))
}
