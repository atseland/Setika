//! Regnearket som del av konstruksjonen.
//!
//! Arket ligger i tilstanden sammen med objektene, så det har samme angrelogg og
//! innholdsnummer. Referanser går begge veier: en formel kan bruke objekter (`=a*2`), og et
//! objekt kan bruke celler (`P = (A1, B1)`). Sirkler som går gjennom begge avvises; sirkler
//! innad i arket vises av arket selv. Et navn som `A1` leses som et objekt hvis det finnes et
//! med det navnet, og ellers som cellen.

use setika_expr::msg;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::sync::Arc;

use setika_expr::{Env, EvalError, Expr, ParseContext};
use setika_sheet::{
    CellRange, CellRef, Clip, GraphNode, Relocation, Sheet, SheetError, SheetPatch, Shift,
    strongly_connected,
};

use crate::construction::{State, parse_context};
use crate::expression::{self, GeoEnv};
use crate::text::Renamed;
use crate::{Construction, GeoError, GeoObject, ObjectId, ObjectKind};

/// Flest vekslinger mellom celler og objekter i én omregning.
const MAX_ROUNDS: usize = 64;
/// Smaleste og bredeste kolonne, i piksler.
const WIDTHS: std::ops::RangeInclusive<u16> = 32..=800;

#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct SheetExtras {
    pub markers: BTreeMap<u16, String>,
    pub charts: Vec<SheetChart>,
}
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SheetChart {
    pub kind: String,
    pub first: CellRef,
    pub last: CellRef,
    pub anchor: CellRef,
    pub title: String,
    pub x: String,
    /// Aksenavnene; enheten står i navnet, som «Høyde (cm)» (D339).
    pub y: String,
    /// «Vis verdier»: tallene står på søylene, punktene og i sektorene.
    pub show_values: bool,
    /// Histogram: tallet er frekvensen, ellers frekvenstettheten.
    pub frequency: bool,
    /// Histogram: teksten som sier hvilket tall søylene viser, på språket diagrammet ble laget på.
    pub value_note: String,
}

/// Regnearket og det grensesnittet har valgt for det. Delt til det endres, så angreloggen
/// ikke kopierer arket ved hver endring av et objekt.
#[derive(Debug, Clone, Default)]
pub(crate) struct SheetData {
    sheet: Arc<Sheet>,
    extras: Arc<SheetExtras>,
    /// Kolonne → bredde i piksler, for kolonner brukeren har endret.
    widths: Arc<BTreeMap<u16, u16>>,
    /// Navnene og typene formlene sist ble tolket med; `None` før arket har fått noen.
    names: Option<Arc<Vec<(String, ObjectKind)>>>,
    /// Utklippet som sist ble flyttet ([`Construction::move_cells`]). Følger angreloggen, og
    /// lagres ikke.
    moved: Option<u64>,
}

impl SheetData {
    pub(crate) fn shared(&self) -> Arc<Sheet> {
        Arc::clone(&self.sheet)
    }

    /// Gjør `self` (tilstanden før et steg) klar for angreloggen: arket byttes mot lappen som
    /// gjør arket i `after` tilbake til det.
    pub(crate) fn detach(&mut self, after: &SheetData) -> Option<SheetPatch> {
        let patch =
            (!Arc::ptr_eq(&self.sheet, &after.sheet)).then(|| after.sheet.patch_to(&self.sheet));
        self.sheet = Arc::default();
        patch
    }

    /// Det motsatte: hent arket fra `current`, bruk lappen og gi lappen tilbake.
    pub(crate) fn attach(
        &mut self,
        current: &mut SheetData,
        patch: Option<SheetPatch>,
    ) -> Option<SheetPatch> {
        let mut sheet = std::mem::take(&mut current.sheet);
        let back = patch.map(|p| Arc::make_mut(&mut sheet).apply_patch(p));
        self.sheet = sheet;
        back
    }
}

impl PartialEq for SheetData {
    fn eq(&self, other: &Self) -> bool {
        self.extras == other.extras
            && self.widths == other.widths
            && (Arc::ptr_eq(&self.sheet, &other.sheet) || self.sheet.same_content(&other.sheet))
    }
}

/// Innholdet i en celle slik det lagres.
#[derive(Debug, Clone, PartialEq)]
pub struct SheetCell {
    pub cell: CellRef,
    pub input: String,
    pub format: setika_sheet::CellFormat,
}

impl State {
    /// Har regnearket innhold?
    pub(crate) fn has_cells(&self) -> bool {
        self.sheet.sheet.cells().next().is_some()
    }
}

/// Cellen et navn viser til når ingen objekter heter det.
pub(crate) fn cell_name(name: &str) -> Option<CellRef> {
    CellRef::from_symbol(name)
}

pub(crate) fn refers_to_cell(state: &State, name: &str) -> bool {
    cell_name(name).is_some() && !state.names.contains_key(name)
}

/// Cellen som tall: tomme celler og feil er udefinerte, tekst er ikke et tall.
pub(crate) fn cell_value(state: &State, name: &str) -> Option<f64> {
    state.sheet.sheet.reference_value(cell_name(name)?)
}

/// Gjør cellenavnene i teksten kjent for parseren, så `B12` leses som ett navn.
pub(crate) fn define_cells(ctx: &mut ParseContext, text: &str) {
    let bytes = text.as_bytes();
    let mut previous = ' ';
    for (at, c) in text.char_indices() {
        let starts = c.is_ascii_uppercase() && !(previous.is_alphabetic() || previous == '_');
        previous = c;
        if !starts {
            continue;
        }
        let letters = bytes[at..].iter().take_while(|b| b.is_ascii_uppercase()).count();
        let digits = bytes[at + letters..].iter().take_while(|b| b.is_ascii_digit()).count();
        let end = at + letters + digits;
        let rest = &text[end..];
        let whole = !rest.starts_with(|c: char| c.is_alphanumeric() || matches!(c, '_' | '\''));
        let name = &text[at..end];
        if digits > 0 && whole && !rest.trim_start().starts_with('(') && cell_name(name).is_some() {
            ctx.define_variable(name);
        }
    }
}

/// Kan teksten ha cellereferanser? En stor bokstav fulgt av et siffer, uten annet imellom enn
/// flere store bokstaver.
pub(crate) fn may_use_cells(text: &str) -> bool {
    let mut upper = false;
    text.bytes().any(|b| {
        let found = upper && b.is_ascii_digit();
        upper = b.is_ascii_uppercase();
        found
    })
}

/// Cellene et objekt leser direkte.
fn cells_of(state: &State, id: ObjectId) -> Vec<CellRef> {
    let Some(expr) = state.objects.get(&id).and_then(|o| o.definition.expr()) else {
        return Vec::new();
    };
    expression::free_names(expr)
        .iter()
        .filter(|n| !state.names.contains_key(*n))
        .filter_map(|n| cell_name(n))
        .collect()
}

/// Cellene et objekt viser til noe sted: i definisjonen, i en tekst, i vilkåret eller i fargen.
/// Til forskjell fra [`cells_of`] er ikke alle disse avhengigheter, men alle må flyttes med arket.
fn mentioned_cells(state: &State, object: &GeoObject) -> BTreeSet<CellRef> {
    object.expressions().flat_map(|expr| cells_in(state, expr)).collect()
}

/// Cellene et uttrykk viser til, også i tekstene i det.
fn cells_in(state: &State, expr: &Expr) -> BTreeSet<CellRef> {
    fn collect(expr: &Expr, out: &mut BTreeSet<String>) {
        if let Expr::Text(template) = expr {
            out.extend(crate::text::names(template));
        }
        expr.children().into_iter().for_each(|e| collect(e, out));
    }
    let mut names = expression::free_names(expr);
    collect(expr, &mut names);
    names.iter().filter(|n| !state.names.contains_key(*n)).filter_map(|n| cell_name(n)).collect()
}

/// Flytt referansene til cellene i alt et objekt viser til. Et vilkår eller en farge som viser
/// til en slettet celle, faller bort, slik objektet ellers vises når noe vilkåret bruker slettes.
fn shift_object(object: &mut GeoObject, map: &impl Fn(&str) -> Option<Option<CellRef>>) {
    if let Some(expr) = object.definition.expr_mut() {
        shift_references(expr, map);
    }
    let lost =
        |expr: &Expr| expression::free_names(expr).iter().any(|n| matches!(map(n), Some(None)));
    let look = &mut object.style.look;
    if look.condition.as_ref().is_some_and(lost) {
        look.condition = None;
    }
    if look.color_rule.as_ref().is_some_and(|r| r.channels().iter().any(lost)) {
        look.color_rule = None;
    }
    if let Some(condition) = &mut look.condition {
        shift_references(condition, map);
    }
    for channel in look.color_rule.iter_mut().flat_map(crate::actions::ColorRule::channels_mut) {
        shift_references(channel, map);
    }
}

fn readers(state: &State) -> HashMap<ObjectId, Vec<CellRef>> {
    state
        .objects
        .keys()
        .filter_map(|&id| {
            let cells = cells_of(state, id);
            (!cells.is_empty()).then_some((id, cells))
        })
        .collect()
}

/// Et objekt med et cellenavn kan ikke overta navnet mens andre objekter leser cellen.
pub(crate) fn check_names(state: &State) -> Result<(), GeoError> {
    let named: Vec<(&String, ObjectId)> = state
        .names
        .iter()
        .filter(|(n, _)| cell_name(n).is_some())
        .map(|(n, id)| (n, *id))
        .collect();
    for (name, id) in named {
        let stale = state.objects.values().any(|o| {
            !o.parents.contains(&id)
                && o.definition.expr().is_some_and(|e| expression::free_names(e).contains(name))
        });
        if stale {
            return Err(GeoError::NameInUse(name.clone()));
        }
    }
    Ok(())
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Node {
    Object(ObjectId),
    Sheet(GraphNode),
}

/// Går det en sirkel gjennom både objekter og celler? Grafen følger det som bygger på hverandre,
/// med regnearkets egen graf, så et område ikke gir en kant for hver celle i det. En slik sirkel
/// går gjennom et objekt som leser en celle, så det holder å begynne i dem.
fn mixed_cycle(state: &State, reading: &HashMap<ObjectId, Vec<CellRef>>) -> bool {
    let sheet = &state.sheet.sheet;
    let children = state.children();
    let mut readers_of: HashMap<CellRef, Vec<ObjectId>> = HashMap::new();
    for (id, cells) in reading {
        for cell in cells {
            readers_of.entry(*cell).or_default().push(*id);
        }
    }
    let successors = |node: Node, found: &mut dyn FnMut(Node)| match node {
        Node::Object(id) => {
            children.get(&id).into_iter().flatten().for_each(|c| found(Node::Object(*c)));
            if let Some(object) = state.objects.get(&id) {
                sheet.users_of(&object.name).for_each(|c| found(Node::Sheet(GraphNode::Cell(c))));
            }
        }
        Node::Sheet(from) => {
            sheet.for_each_dependent(from, |to| found(Node::Sheet(to)));
            if let GraphNode::Cell(c) = from {
                readers_of.get(&c).into_iter().flatten().for_each(|id| found(Node::Object(*id)));
            }
        }
    };
    let mut nodes: Vec<Node> = reading.keys().map(|id| Node::Object(*id)).collect();
    let mut index: HashMap<Node, usize> = nodes.iter().enumerate().map(|(i, n)| (*n, i)).collect();
    let mut edges: Vec<Vec<usize>> = Vec::new();
    while edges.len() < nodes.len() {
        let mut out = Vec::new();
        successors(nodes[edges.len()], &mut |to| {
            out.push(*index.entry(to).or_insert_with(|| {
                nodes.push(to);
                nodes.len() - 1
            }));
        });
        edges.push(out);
    }
    strongly_connected(&edges).iter().any(|component| {
        let object = component.iter().any(|&n| matches!(nodes[n], Node::Object(_)));
        object && component.iter().any(|&n| matches!(nodes[n], Node::Sheet(_)))
    })
}

/// Kan endringen ha laget en ny sirkel? Nye verdier alene kan ikke det, så draing av glidere
/// slipper å gå gjennom grafen.
fn references_changed(before: &State, after: &State) -> bool {
    before.sheet != after.sheet
        || before.objects.len() != after.objects.len()
        || after.objects.values().any(|o| {
            before.objects.get(&o.id).is_none_or(|old| {
                if Arc::ptr_eq(old, o) {
                    return false;
                }
                old.name != o.name
                    || old.kind != o.kind
                    || old.parents != o.parents
                    || old.definition != o.definition
                        && cells_of(before, o.id) != cells_of(after, o.id)
            })
        })
}

/// Objektene formlene kan vise til: alle utenom radgliderne, som eleven ikke skriver navnet på.
fn referable(state: &State) -> impl Iterator<Item = &GeoObject> {
    state.objects.values().map(|o| &**o).filter(|o| !o.is_row_slider())
}

fn names_and_kinds(state: &State) -> Vec<(String, ObjectKind)> {
    referable(state).map(|o| (o.name.clone(), o.kind)).collect()
}

/// Har arket allerede navnene og typene i `state`?
fn names_current(state: &State) -> bool {
    state.sheet.names.as_deref().is_some_and(|known| {
        known.iter().map(|(n, k)| (n, *k)).eq(referable(state).map(|o| (&o.name, o.kind)))
    })
}

/// Det formlene i cellene slår opp i: figuren uten radgliderne. Funksjonene regnes med `env`, så en
/// graf som følger en glider, gjør det også fra en celle.
struct CellEnv<'a> {
    env: GeoEnv<'a>,
    state: &'a State,
}

impl Env for CellEnv<'_> {
    fn var(&self, name: &str) -> Option<f64> {
        if self.state.names_row_slider(name) { None } else { self.env.var(name) }
    }

    fn call(&self, name: &str, args: &[f64]) -> Option<f64> {
        self.env.call(name, args)
    }

    fn call_expr(&self, name: &str, args: &[Expr]) -> Option<Result<f64, EvalError>> {
        // Bare kommandoene `env` regner selv trenger sjekken; ellers går argumentene gjennom `var`.
        let value = self.env.call_expr(name, args)?;
        let hidden =
            args.iter().flat_map(Expr::free_symbols).find(|n| self.state.names_row_slider(n));
        Some(match hidden {
            Some(name) => Err(EvalError::UnknownSymbol(name)),
            None => value,
        })
    }

    fn degrees(&self) -> bool {
        self.env.degrees()
    }

    fn strict(&self) -> bool {
        self.env.strict()
    }
}

/// Regn om arket med objektene i `state` som eksterne navn.
fn with_sheet<T>(state: &mut State, f: impl FnOnce(&mut Sheet, &dyn Env) -> T) -> T {
    // Funksjoner kan lese celler under utregningen; de ser arket slik det var.
    let mut next = Arc::clone(&state.sheet.sheet);
    let out = f(Arc::make_mut(&mut next), &CellEnv { env: GeoEnv::strict(state), state });
    state.sheet.sheet = next;
    out
}

/// Tolk formlene på nytt hvis objektnavnene eller typene er endret. Også et tomt ark må få
/// navnene, så den første formelen som skrives, tolkes med dem.
fn sync_names(state: &mut State) {
    if names_current(state) {
        return;
    }
    let names = names_and_kinds(state);
    let context = parse_context(names.iter().map(|(n, k)| (n.as_str(), *k)));
    with_sheet(state, |sheet, env| {
        sheet.set_parse_context(context, env);
    });
    state.sheet.names = Some(Arc::new(names));
}

/// Formlene i arket følger når objektet `old` får navnet `new`, som definisjonene gjør.
pub(crate) fn rename_in_formulas(state: &mut State, old: &str, new: &str) {
    let formulas = state.sheet.sheet.with_new_name(old, new);
    sync_names(state);
    if !formulas.is_empty() {
        with_sheet(state, |sheet, env| sheet.restore(formulas, env));
    }
}

fn changed_cells(before: &Sheet, after: &Sheet) -> BTreeSet<CellRef> {
    before.cells().chain(after.cells()).filter(|c| before.value(*c) != after.value(*c)).collect()
}

/// Navnene på objekter som er laget, endret eller fjernet, og alt som bygger på dem.
fn changed_names(before: &State, after: &State) -> BTreeSet<String> {
    let mut changed = Vec::new();
    let mut names = BTreeSet::new();
    for o in after.objects.values() {
        match before.objects.get(&o.id) {
            Some(old) if Arc::ptr_eq(old, o) => {}
            Some(old) if old.name == o.name && old.value == o.value => {
                if old.definition != o.definition {
                    changed.push(o.id);
                }
            }
            old => {
                changed.push(o.id);
                names.extend(old.map(|o| o.name.clone()));
            }
        }
    }
    for old in before.objects.values() {
        if !after.objects.contains_key(&old.id) {
            names.insert(old.name.clone());
        }
    }
    names.extend(
        after
            .closure(&changed)
            .iter()
            .filter_map(|id| after.objects.get(id))
            .map(|o| o.name.clone()),
    );
    names
}

// Gangene regnearket ble holdt i takt med objektene. Bare i debug, så en test kan se at en
// prøvekjøring ([`Construction::try_out`]) ikke gjør det (ytelse.md, post 5).
#[cfg(debug_assertions)]
thread_local!(static SETTLED: std::cell::Cell<usize> = const { std::cell::Cell::new(0) });

/// Gangene regnearket er holdt i takt med objektene i denne tråden. Bare for tester, i debug.
#[cfg(debug_assertions)]
#[doc(hidden)]
pub fn sheet_settled() -> usize {
    SETTLED.get()
}

/// Etter en endring: regn om celler og objekter som viser til hverandre til alt stemmer.
pub(crate) fn settle(before: &State, after: &mut State) -> Result<(), GeoError> {
    check_names(after)?;
    let empty = |s: &State| s.sheet.sheet.cells().next().is_none();
    if empty(before) && empty(after) {
        return Ok(());
    }
    #[cfg(debug_assertions)]
    SETTLED.set(SETTLED.get() + 1);
    let rewired = references_changed(before, after);
    sync_names(after);
    // Hvilke objekter som leser celler, trengs ikke før noe krever det.
    let mut reading: Option<HashMap<ObjectId, Vec<CellRef>>> = None;
    if rewired
        && !after.sheet.sheet.external_names().is_empty()
        && mixed_cycle(after, reading.insert(readers(after)))
    {
        return Err(GeoError::Cycle);
    }
    // Uten navn utenfor arket kan ingen objekter påvirke cellene.
    let mut names = match after.sheet.sheet.external_names().is_empty() {
        true => BTreeSet::new(),
        false => changed_names(before, after),
    };
    let mut seen = Arc::clone(&before.sheet.sheet);
    for _ in 0..MAX_ROUNDS {
        let used: Vec<&str> = {
            let external = after.sheet.sheet.external_names();
            names.iter().map(String::as_str).filter(|n| external.contains(n)).collect()
        };
        if !used.is_empty() {
            with_sheet(after, |sheet, env| {
                sheet.recalculate_external(used, env);
            });
        }
        if Arc::ptr_eq(&seen, &after.sheet.sheet) {
            break;
        }
        let reading = reading.get_or_insert_with(|| readers(after));
        if reading.is_empty() {
            break;
        }
        let dirty = changed_cells(&seen, &after.sheet.sheet);
        seen = Arc::clone(&after.sheet.sheet);
        let affected: Vec<ObjectId> = reading
            .iter()
            .filter(|(_, cells)| cells.iter().any(|c| dirty.contains(c)))
            .map(|(id, _)| *id)
            .collect();
        if affected.is_empty() {
            break;
        }
        let closure = after.closure(&affected);
        names = BTreeSet::new();
        for id in after.ordered(&closure) {
            after.refresh(id);
            names.extend(after.objects.get(&id).map(|o| o.name.clone()));
        }
    }
    Ok(())
}

/// Etter at vinkelenheten er byttet: regn om celler og objekter til de stemmer overens.
pub(crate) fn recalculate(state: &mut State) {
    for _ in 0..MAX_ROUNDS {
        let before = Arc::clone(&state.sheet.sheet);
        with_sheet(state, |sheet, env| {
            sheet.recalculate(env);
        });
        for id in state.topological_order() {
            state.refresh(id);
        }
        if changed_cells(&before, &state.sheet.sheet).is_empty() {
            break;
        }
    }
}

/// Regn om arket med `change`, og flytt alt som viser til cellene, dit `to` sier: formlene i
/// `change`, og her diagrammene, objektene, tekstene, vilkårene og fargene.
fn relocate(
    state: &mut State,
    to: Relocation,
    change: impl FnOnce(&mut Sheet, &dyn Env) -> Result<(), SheetError>,
) -> Result<(), GeoError> {
    // Objektene må leses før arket regnes om, mens referansene ennå er kjent.
    let reading = readers(state);
    let mentions: Vec<(ObjectId, BTreeSet<CellRef>)> = state
        .objects
        .values()
        .map(|o| (o.id, mentioned_cells(state, o)))
        .filter(|(_, cells)| !cells.is_empty())
        .collect();
    with_sheet(state, change).map_err(|_| GeoError::InvalidDefinition(msg!("geo.outsideSheet")))?;
    Arc::make_mut(&mut state.sheet.extras).charts.retain_mut(|chart| {
        let range = to.range(CellRange::new(chart.first, chart.last));
        if let Some(range) = range {
            (chart.first, chart.last) = (range.start(), range.end());
        }
        // Et diagram står på siden, så en blokk som limes inn, flytter det ikke og sletter det
        // ikke; det viser det som nå står i cellene.
        let Relocation::Shift(_) = to else { return true };
        chart.anchor = to.cell(chart.anchor).unwrap_or(chart.anchor);
        range.is_some()
    });
    for (id, cells) in &mentions {
        let map = |name: &str| {
            let cell = cell_name(name).filter(|c| cells.contains(c))?;
            Some(to.cell(cell))
        };
        shift_object(state.get_mut(*id)?, &map);
    }
    let ids: Vec<ObjectId> = reading.keys().copied().collect();
    for id in state.ordered(&state.closure(&ids)) {
        state.refresh(id);
    }
    Ok(())
}

/// Flytt cellereferansene i et objektuttrykk. En referanse til en slettet celle blir udefinert.
fn shift_references(expr: &mut Expr, map: &impl Fn(&str) -> Option<Option<CellRef>>) {
    match expr {
        Expr::Symbol(name) => match map(name) {
            Some(Some(cell)) => *name = cell.to_string(),
            Some(None) => {
                *expr = Expr::binary(setika_expr::BinaryOp::Div, Expr::int(0), Expr::int(0));
            }
            None => {}
        },
        Expr::Text(template) => {
            *template = crate::text::rewrite_names(template, &|name| match map(name) {
                Some(Some(cell)) => Renamed::To(cell.to_string()),
                Some(None) => Renamed::Gone,
                None => Renamed::Keep,
            });
        }
        other => other.children_mut().into_iter().for_each(|e| shift_references(e, map)),
    }
}

impl Construction {
    /// Er `name` navnet på en celle med innhold, og ikke på et objekt?
    pub fn is_filled_cell(&self, name: &str) -> bool {
        refers_to_cell(&self.state, name)
            && cell_name(name).is_some_and(|c| !self.sheet().input(c).is_empty())
    }

    /// Regnearket i dokumentet.
    pub fn sheet(&self) -> &Sheet {
        &self.state.sheet.sheet
    }

    pub fn sheet_extras(&self) -> &SheetExtras {
        &self.state.sheet.extras
    }
    pub fn set_sheet_extras(&mut self, extras: SheetExtras) -> Result<(), GeoError> {
        self.edit(|state| {
            state.sheet.extras = Arc::new(extras);
            Ok(())
        })
    }

    /// Kolonnene med annen bredde enn standard, i piksler.
    pub fn column_widths(&self) -> &BTreeMap<u16, u16> {
        &self.state.sheet.widths
    }

    /// Endre arket, med objektene som eksterne navn. Ett angresteg; ved feil endres ingenting.
    pub fn edit_sheet<T>(
        &mut self,
        f: impl FnOnce(&mut Sheet, &dyn Env) -> Result<T, GeoError>,
    ) -> Result<T, GeoError> {
        self.edit(|state| {
            sync_names(state);
            with_sheet(state, f)
        })
    }

    pub fn set_column_width(&mut self, col: u16, width: Option<u16>) -> Result<(), GeoError> {
        self.edit(|state| {
            let widths = Arc::make_mut(&mut state.sheet.widths);
            match width {
                Some(w) => widths.insert(col, w.clamp(*WIDTHS.start(), *WIDTHS.end())),
                None => widths.remove(&col),
            };
            Ok(())
        })
    }

    /// Sett inn eller slett rader (`rows`) eller kolonner. Formler og objekter som viser til
    /// cellene følger med. Gir flyttingen, til CAS-radene.
    pub fn shift_sheet(
        &mut self,
        rows: bool,
        delete: bool,
        at: u16,
        count: u16,
    ) -> Result<Relocation, GeoError> {
        self.edit(|state| {
            sync_names(state);
            let shift = Shift { rows, delete, at, count };
            let to = Relocation::Shift(shift);
            relocate(state, to, |sheet, env| sheet.shift(shift, env))?;
            if rows {
                // To skiller havner på samme rad bare når alle radene til den første deloppgaven
                // slettes; da forsvinner den skilleren, og den neste står (E44 (3)). Lista går i
                // stigende rekkefølge, så den siste vinner.
                let extras = Arc::make_mut(&mut state.sheet.extras);
                extras.markers = std::mem::take(&mut extras.markers)
                    .into_iter()
                    .filter_map(|(r, l)| {
                        let row = if delete && r >= at {
                            r.saturating_sub(count).max(at)
                        } else {
                            to.cell(CellRef::new(0, r)?)?.row()
                        };
                        Some((row, l))
                    })
                    .collect();
            } else {
                let widths = std::mem::take(Arc::make_mut(&mut state.sheet.widths));
                let moved = widths
                    .into_iter()
                    .filter_map(|(col, w)| Some((to.cell(CellRef::new(col, 0)?)?.col(), w)));
                state.sheet.widths = Arc::new(moved.collect());
            }
            Ok(to)
        })
    }

    /// Lim inn et utklipp som er klippet ut, på en ny plass. Er området det ble klippet ut fra
    /// fortsatt tomt, følger formler, diagrammer og objekter som viser til cellene med, som i Excel.
    /// `cut` er nummeret på utklippet når det ble klippet ut av dette arket. Er det alt limt inn én
    /// gang, viser det som står igjen, ikke til det: da er en ny `=A1` skrevet etterpå. Ellers er
    /// det ingen flytting lenger: det som viser til cellene, står, og bare referansene inne i
    /// blokken følger den. Gir flyttingen når det som viser til cellene, fulgte med.
    pub fn move_cells(
        &mut self,
        clip: &Clip,
        corner: CellRef,
        cut: Option<u64>,
    ) -> Result<Option<Relocation>, GeoError> {
        let outside = |_| GeoError::InvalidDefinition(msg!("geo.outsideSheet"));
        let to = clip.moved_to(corner).map_err(outside)?;
        self.edit(|state| {
            sync_names(state);
            let follow = cut.is_some()
                && cut != state.sheet.moved
                && state.sheet.sheet.is_blank(clip.source());
            if cut.is_some() {
                state.sheet.moved = cut;
            }
            if follow {
                relocate(state, to, |sheet, env| sheet.paste_moved(clip, to, true, env))?;
            } else {
                with_sheet(state, |sheet, env| sheet.paste_moved(clip, to, false, env))
                    .map_err(outside)?;
            }
            Ok(follow.then_some(to))
        })
    }

    /// `expr` med cellene det viser til, der de er etter flyttingen, og navnene som skal byttes.
    /// En celle som er borte, er udefinert, og navnene i `taken` er ikke celler. `None` når
    /// uttrykket ikke viser til en celle som er flyttet.
    pub fn relocated(
        &self,
        expr: &Expr,
        to: Relocation,
        taken: &BTreeSet<String>,
    ) -> Option<(Expr, Vec<(String, String)>)> {
        let mut cells = cells_in(&self.state, expr);
        cells.retain(|c| to.cell(*c) != Some(*c) && !taken.contains(&c.to_string()));
        if cells.is_empty() {
            return None;
        }
        let mut moved = expr.clone();
        shift_references(&mut moved, &|name| {
            cell_name(name).filter(|c| cells.contains(c)).map(|c| to.cell(c))
        });
        let names =
            cells.iter().filter_map(|c| Some((c.to_string(), to.cell(*c)?.to_string()))).collect();
        Some((moved, names))
    }

    /// Cellene i arket på lagringsform.
    pub fn export_sheet(&self) -> Vec<SheetCell> {
        let sheet = self.sheet();
        sheet
            .cells()
            .map(|cell| SheetCell {
                cell,
                input: sheet.input(cell).to_owned(),
                format: sheet.format(cell),
            })
            .collect()
    }

    /// Fyll arket etter lasting av objektene. Angreloggen tømmes.
    pub fn import_sheet(
        &mut self,
        cells: Vec<SheetCell>,
        widths: BTreeMap<u16, u16>,
    ) -> Result<(), GeoError> {
        for (col, width) in widths {
            self.set_column_width(col, Some(width))?;
        }
        self.edit_sheet(|sheet, env| {
            sheet.restore(cells.iter().map(|c| (c.cell, c.input.as_str())), env);
            for c in &cells {
                sheet.set_format(c.cell, c.format);
            }
            Ok(())
        })?;
        self.clear_history();
        Ok(())
    }
}
