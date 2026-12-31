//! Konstruksjonen: objektene, avhengighetsgrafen, endringer og angrelogg.

use std::collections::BTreeSet;
use std::sync::Arc;

use setika_expr::msg;
use setika_expr::{
    Env, Expr, ParseContext, ParseError, Span, eval_number, parse_stored, parse_with,
};
use setika_num::Viewport;

use crate::expression::{self, GeoEnv, LimitReached};
use crate::graph;
use crate::history::{Entry, Snapshot};
use crate::naming::is_valid_name;
use crate::sheet;
use crate::{GeoError, GeoValue, Labeling, ObjectId, ObjectKind};

/// Rommet en konstruksjon tolker rader og objekter i (to flater, brukerens valg 2026-12-10;
/// se `docs/to-flater.md`). Fast for konstruksjonen og angres ikke.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Dimension {
    /// 2D-flaten: alt tolkes i planet.
    #[default]
    Plane,
    /// 3D-flaten: alt tolkes i rommet.
    Space,
}

/// Første id på 3D-flaten (2^40, godt under det JavaScript regner eksakt). Planets id-er er
/// mindre, i praksis alltid.
pub const SPACE_FIRST_ID: u64 = 1 << 40;

/// En dynamisk konstruksjon.
#[derive(Debug, Clone, Default)]
pub struct Construction {
    pub(crate) state: State,
    /// Økes bare; id-er gjenbrukes aldri, heller ikke etter angring.
    pub(crate) next_id: u64,
    /// Nummeret på gjeldende innhold; angring henter tilbake det gamle nummeret.
    revision: u64,
    last_revision: u64,
    undo: Vec<Entry>,
    redo: Vec<Entry>,
    groups: Vec<Snapshot>,
    /// Satt mens et dokument leses inn: ingen angrelogg eller tilbakerulling, siden en feil
    /// forkaster hele konstruksjonen.
    pub(crate) loading: bool,
    /// Satt mens en endring bare prøves ([`Construction::try_out`]).
    probing: bool,
    /// Dokumentvalg; de angres ikke.
    pub(crate) degrees: bool,
    /// Utsnittet av grafen som er synlig akkurat nå. Hører ikke til dokumentet og angres ikke.
    pub(crate) view: Option<(f64, f64)>,
    pub(crate) labeling: Labeling,
    /// Navn som er tatt utenfor konstruksjonen (CAS-rader), og som automatiske navn hopper over.
    /// Hører ikke til dokumentet og angres ikke.
    reserved: BTreeSet<String>,
}

impl Construction {
    pub fn new() -> Self {
        Self::default()
    }

    /// En tom konstruksjon for 3D-flaten. Id-ene starter på [`SPACE_FIRST_ID`], så en id aldri
    /// finnes på begge flater.
    pub fn new_space() -> Self {
        let mut c = Self { next_id: SPACE_FIRST_ID, ..Self::default() };
        c.state.dimension = Dimension::Space;
        c
    }

    /// En tom konstruksjon for flaten `dimension`.
    pub fn new_in(dimension: Dimension) -> Self {
        match dimension {
            Dimension::Plane => Self::new(),
            Dimension::Space => Self::new_space(),
        }
    }

    /// En konstruksjon å prøve en inntasting i uten å røre den ekte: kladden til `state`, med
    /// id-er som ikke kolliderer med objektene der.
    pub(crate) fn trial(state: &State) -> Self {
        let next_id = state.objects.keys().map(|id| id.0).max().map_or(0, |id| id + 1);
        Self { state: state.draft(), next_id, ..Self::default() }
    }

    /// Rommet konstruksjonen tolker i.
    pub fn dimension(&self) -> Dimension {
        self.state.dimension
    }

    /// Hører raden `expr` til rommet konstruksjonen tolker i? Det samme som inntastingen sjekker
    /// først ([`crate::space`]), uten å lage noe: en CAS-rad som bare regnes ut og ikke tegnes,
    /// går ellers aldri gjennom grensen. Feilen er `plane.spaceValue`, `plane.spaceVector`,
    /// `space.planePoint` (med `rewrite` når raden kan skrives om) eller `space.planeOnly`.
    pub fn check_room(&self, expr: &Expr) -> Result<(), GeoError> {
        crate::space::gate_row(&self.state, expr)
    }

    /// Navnene automatiske navn ikke skal bruke, i tillegg til objektenes egne.
    pub fn reserve_names(&mut self, names: BTreeSet<String>) {
        self.reserved = names;
    }

    /// Er navnet tatt, av et objekt eller av en CAS-rad (se [`Self::reserve_names`])? Automatiske
    /// navn bruker dette.
    /// Har et annet objekt enn den deriverte, eller en CAS-rad, navnet `name'`? Da kan ingen
    /// funksjon hete `name` (D335).
    pub(crate) fn primed_in_use(&self, name: &str) -> Option<String> {
        primed_in_use(&self.state, &self.reserved, name)
    }

    pub fn name_taken(&self, name: &str) -> bool {
        self.find(name).is_some() || self.reserved.contains(name)
    }

    /// Neste ledige automatiske navn for et objekt av typen `kind` (`g` etter `f` for en
    /// funksjon), også utenom navnene i `extra`.
    pub fn free_name(&self, kind: ObjectKind, extra: &BTreeSet<String>) -> String {
        let function = kind == ObjectKind::Function;
        crate::naming::auto_name(kind, |n| {
            self.name_taken(n) || extra.contains(n) || (function && self.primed_in_use(n).is_some())
        })
    }

    pub(crate) fn reserved_names(&self) -> impl Iterator<Item = &String> {
        self.reserved.iter()
    }

    /// Nummeret på gjeldende innhold. Det endres ved hver endring og kommer tilbake ved angring,
    /// så eieren kan vite om innholdet er lagret.
    pub fn revision(&self) -> u64 {
        self.revision
    }

    /// Den eksakte likningen til kjeglesnittet `id` som uttrykk lik null, når den er skrevet eller
    /// kan bygges fra tallene i definisjonen. `None` for andre objekter og for kjeglesnitt som bare
    /// finnes med flyttall.
    pub fn exact_conic_equation(&self, id: ObjectId) -> Option<Expr> {
        graph::exact_conic_equation(&self.state, self.state.get(id).ok()?)
    }

    /// Tekstradene i dokumentet.
    pub fn rows(&self) -> &[TextRow] {
        &self.state.rows
    }

    pub fn set_rows(&mut self, rows: Vec<TextRow>) {
        if self.rows() == rows.as_slice() {
            return;
        }
        // Radene har ingen krav som kan feile.
        let _ = self.edit(|state| {
            state.rows = rows.into();
            Ok(())
        });
    }

    /// Definisjonen skrevet som uttrykk, se [`State::definition_expr`].
    pub fn definition_expr(&self, id: ObjectId) -> Result<Expr, GeoError> {
        self.state.definition_expr(id)
    }

    /// Polylinjene som tegner en funksjon, likning, ulikhet eller parameterkurve i utsnittet.
    pub fn curves(&self, id: ObjectId, view: &Viewport) -> Vec<Vec<(f64, f64)>> {
        self.outlines(id, view).into_iter().map(|line| line.points).collect()
    }

    /// Som [`Self::curves`], med hvilke linjer som er en åpen rand av en ulikhet.
    pub fn outlines(&self, id: ObjectId, view: &Viewport) -> Vec<graph::Outline> {
        graph::outlines(&self.state, id, view)
    }

    /// Kan likningen `id` ha løsninger [`Self::curves`] og rommet ikke tegner, fordi forskjellen
    /// mellom sidene er null der uten å skifte fortegn (`cos(x - y) = 1`)?
    pub fn leaves_solutions_undrawn(&self, id: ObjectId) -> bool {
        self.state
            .get(id)
            .is_ok_and(|o| o.value.is_defined() && graph::leaves_solutions_undrawn(&self.state, o))
    }

    /// Endene av bitene til en funksjon med definisjonsmengde eller delt forskrift, som ringer på
    /// grafen: fylt der funksjonen har verdien, åpen der grafen bare nærmer seg.
    pub fn graph_ends(&self, id: ObjectId, view: &Viewport) -> Vec<graph::GraphEnd> {
        graph::ends(&self.state, id, view)
    }

    /// Kopi uten historikk, brukt til forhåndsvisning.
    pub(crate) fn scratch(&self) -> Construction {
        Construction {
            state: self.state.clone(),
            next_id: self.next_id,
            degrees: self.degrees,
            view: self.view,
            labeling: self.labeling,
            reserved: self.reserved.clone(),
            ..Construction::default()
        }
    }

    // Oppslag.

    pub fn len(&self) -> usize {
        self.state.objects.len()
    }

    pub fn is_empty(&self) -> bool {
        self.state.objects.is_empty()
    }

    pub fn get(&self, id: ObjectId) -> Option<&GeoObject> {
        self.state.objects.get(&id).map(|o| &**o)
    }

    pub fn value(&self, id: ObjectId) -> Option<&GeoValue> {
        self.get(id).map(|o| &o.value)
    }

    /// Punktene av samme slag på de samme grafene som grafpunktet `id` (`Skjæring(f, g)`,
    /// `Nullpunkt(f)`, `Ekstremalpunkt(f)`), med `id` selv, sortert etter x. Tom for andre objekter.
    pub fn graph_point_siblings(&self, id: ObjectId) -> Vec<ObjectId> {
        let Some(object) = self.get(id) else { return Vec::new() };
        let Some(kind) = graph::graph_point(&object.definition) else { return Vec::new() };
        let parents = object.definition.object_parents();
        let mut found: Vec<(f64, ObjectId)> = self
            .objects()
            .filter(|o| {
                graph::graph_point(&o.definition) == Some(kind)
                    && o.definition.object_parents() == parents
            })
            .filter_map(|o| Some((o.value.as_point()?.x, o.id)))
            .collect();
        found.sort_by(|a, b| a.0.total_cmp(&b.0));
        found.into_iter().map(|(_, id)| id).collect()
    }

    /// Er `id` et skjæringspunkt mellom to grafer som også faller sammen på en strekning (`x` og
    /// `x, x < 0; 2x - 1, x >= 0`)? Punktet er da ikke det eneste de har felles.
    pub fn rests_on_overlapping(&self, id: ObjectId) -> bool {
        let overlapping = |state: &State, definition: &crate::Definition| match definition {
            crate::Definition::GraphIntersection { a, b, .. } => graph::overlap(state, *a, *b),
            _ => false,
        };
        self.get(id).is_some_and(|object| match &object.definition {
            crate::Definition::Inline(def) => crate::inline::plain(&self.state, def)
                .is_some_and(|(scratch, plain)| overlapping(&scratch, &plain)),
            definition => overlapping(&self.state, definition),
        })
    }

    /// Hvorfor objektet `id` ikke har noen verdi, når definisjonen sier det: kjeglesnittet har ikke så
    /// mange asymptoter (brennpunkter, styrelinjer …), grafen møter ikke y-aksen (#248), eller den
    /// bygger på en skjæring i rommet der tallene ligger for tett ([`Self::crossing_too_close`]).
    pub fn missing_answer(&self, id: ObjectId) -> Option<setika_expr::Message> {
        let missing = |state: &State, def: &crate::Definition| match def {
            crate::Definition::YIntercept { .. } => Some(msg!("row.noCrossing")),
            crate::Definition::Conic(def) => crate::conic::missing_solution(state, def),
            crate::Definition::Expression(e) if crate::space::too_close(state, e) => {
                Some(msg!("space.crossingTooClose"))
            }
            _ => None,
        };
        match &self.get(id)?.definition {
            crate::Definition::Inline(def) => crate::inline::plain(&self.state, def)
                .and_then(|(scratch, plain)| missing(&scratch, &plain)),
            definition => missing(&self.state, definition),
        }
    }

    /// Står objektet `id` på to objekter som faller sammen (like linjer, sirkler eller plan, en linje
    /// i et plan), enten de har navn eller er skrevet rett inn? Da har en skjæring av dem ingen verdi
    /// fordi de har felles punkter overalt, ikke fordi de ikke møtes (E160).
    pub fn rests_on_coinciding(&self, id: ObjectId) -> bool {
        let Some(object) = self.get(id) else { return false };
        if let Some(found) = self.curve_crossing(id) {
            return found.overlap;
        }
        let pair = |state: &State, parents: &[ObjectId]| match parents {
            &[a, b] => match (state.get(a), state.get(b)) {
                (Ok(a), Ok(b)) => coinciding(&a.value, &b.value),
                _ => false,
            },
            _ => false,
        };
        match &object.definition {
            crate::Definition::Inline(def) => crate::inline::plain(&self.state, def)
                .is_some_and(|(scratch, plain)| pair(&scratch, &plain.object_parents())),
            // I rommet står kallet som et uttrykk, med argumentene slik de er skrevet.
            crate::Definition::Expression(e) => match e.assigned_value().unwrap_or(e) {
                Expr::Call { args, .. } => match args.as_slice() {
                    [Expr::Symbol(_), Expr::Symbol(_)] => pair(&self.state, object.parents()),
                    // Tre plan faller sammen når alle er det samme planet.
                    [first, rest @ ..] if matches!(rest.len(), 1 | 2) => {
                        let value =
                            |arg| crate::inline::argument_value(&self.state, arg).map(|(_, v)| v);
                        value(first).is_some_and(|a| {
                            rest.iter().all(|b| value(b).is_some_and(|b| coinciding(&a, &b)))
                        })
                    }
                    _ => false,
                },
                _ => false,
            },
            _ => pair(&self.state, object.parents()),
        }
    }

    pub fn find(&self, name: &str) -> Option<ObjectId> {
        self.state.by_name(name).ok().map(|o| o.id)
    }

    /// Som [`Construction::find`], for et navn eleven har skrevet: en radglider finnes ikke.
    pub fn find_written(&self, name: &str) -> Option<ObjectId> {
        self.state.by_name(name).ok().filter(|o| !o.is_row_slider()).map(|o| o.id)
    }

    /// Navnet på en radglider `expr` bruker eller definerer. Skrevet tekst som nevner et, gjelder et
    /// ukjent navn (G1); filer og radens egen graf slår dem opp som andre navn.
    pub fn hidden_name_in(&self, expr: &Expr) -> Option<String> {
        let mut names = expr.free_symbols();
        if let Expr::Assign { name, .. } = expr {
            names.insert(name.clone());
        }
        names.into_iter().find(|n| self.state.names_row_slider(n))
    }

    /// Objektene i opprettelsesrekkefølge.
    pub fn objects(&self) -> impl Iterator<Item = &GeoObject> {
        self.state.objects.values().map(|o| &**o)
    }

    /// Viser objektet, eller noe det bygger på, et gammelt symbolsk svar?
    pub fn is_pending(&self, id: ObjectId) -> bool {
        let pending = &self.state.deferred.pending;
        if pending.is_empty() {
            return false;
        }
        let mut stack = vec![id];
        let mut seen = BTreeSet::new();
        while let Some(id) = stack.pop() {
            if pending.contains(&id) {
                return true;
            }
            if seen.insert(id) {
                stack.extend(self.state.objects.get(&id).into_iter().flat_map(|o| &o.parents));
            }
        }
        false
    }

    /// Rekkefølgen objektene kan gjenskapes i (foreldre før barn), f.eks. ved lagring.
    pub fn topological_order(&self) -> Vec<ObjectId> {
        self.state.topological_order()
    }

    /// `ids` og alt de bygger på, med foreldre foran barn. Figuren til en deloppgave i
    /// besvarelsen viser dette (docs/besvarelse.md, K-figur).
    pub fn lineage(&self, ids: &[ObjectId]) -> Vec<ObjectId> {
        let (mut seen, mut out) = (BTreeSet::new(), Vec::new());
        for id in ids {
            self.state.lineage(*id, &mut seen, &mut out);
        }
        out
    }

    /// Alt som forsvinner hvis `ids` slettes (objektene selv og alle avhengige).
    pub fn deletion_set(&self, ids: &[ObjectId]) -> Vec<ObjectId> {
        let existing: Vec<ObjectId> =
            ids.iter().copied().filter(|id| self.state.objects.contains_key(id)).collect();
        self.state.ordered(&self.state.closure(&existing))
    }

    // Uttrykk.

    /// Parserkontekst der alle objektnavn, kommandoer og målefunksjoner er kjent. `x(A)` blir et
    /// kall når `A` er et punkt eller en vektor.
    pub fn parse_context(&self) -> ParseContext {
        let mut ctx = parse_context(self.objects().map(|o| (o.name.as_str(), o.kind)));
        define_cell_commands(&mut ctx);
        ctx
    }

    /// Del kommandoer og navn fra figuren mellom hele figuren og første CAS-rad.
    pub fn row_contexts(&self, hidden: &BTreeSet<String>) -> (Arc<ParseContext>, ParseContext) {
        let mut base = parse_context(std::iter::empty());
        define_cell_commands(&mut base);
        let mut owned = Vec::new();
        for o in self.objects() {
            if hidden.contains(&o.name) {
                owned.push(o);
            } else {
                register(&mut base, &o.name, o.kind);
            }
        }
        let base = Arc::new(base);
        let mut figure = ParseContext::over(Arc::clone(&base));
        for o in owned {
            register(&mut figure, &o.name, o.kind);
        }
        (Arc::new(figure), ParseContext::over(base))
    }

    /// Tolk en inntasting med konstruksjonens navn.
    pub fn parse(&self, text: &str) -> Result<Expr, ParseError> {
        self.parse_over(&Arc::new(self.parse_context()), text)
    }

    /// Som [`Construction::parse`], med `base` fra [`Construction::parse_context`] bygget fra før.
    /// Den koster like mye som antall objekter, så den som tolker mange tekster, bygger den én gang.
    pub fn parse_over(&self, base: &Arc<ParseContext>, text: &str) -> Result<Expr, ParseError> {
        let mut ctx = ParseContext::over(Arc::clone(base));
        if let Some(name) = command_head(text) {
            ctx.define_variable(name);
        }
        sheet::define_cells(&mut ctx, text);
        let expr = parse_with(text, &ctx)?;
        match self.hidden_name_in(&expr) {
            Some(name) => {
                Err(ParseError::new(msg!("unknownName", name = name), Span::new(0, text.len())))
            }
            None => Ok(expr),
        }
    }

    /// Tolk kanonisk tekst fra en lagret fil, f.eks. et synlighetsvilkår.
    pub fn parse_stored(&self, text: &str) -> Result<Expr, ParseError> {
        let mut ctx = self.parse_context();
        sheet::define_cells(&mut ctx, text);
        parse_stored(text, &ctx)
    }

    /// Valider og regn ut et tall­uttrykk. `NaN` betyr udefinert.
    pub fn eval(&self, expr: &Expr) -> Result<f64, GeoError> {
        expression::check_numeric(&self.state, expr)?;
        eval_number(expr, &self.env()).map_err(|e| GeoError::InvalidExpression(e.message()))
    }

    /// Verdien til et funksjonsobjekt, f.eks. ved plotting.
    pub fn eval_function(&self, id: ObjectId, args: &[f64]) -> Option<f64> {
        self.eval_function_checked(id, args).unwrap_or(Some(f64::NAN))
    }

    /// Som [`Construction::eval_function`], men sier fra når utregningen nådde taket for dybde
    /// eller antall kall, i stedet for å svare `NaN`.
    pub fn eval_function_checked(
        &self,
        id: ObjectId,
        args: &[f64],
    ) -> Result<Option<f64>, LimitReached> {
        let env = GeoEnv::new(&self.state);
        let value = env.function(id, args);
        if env.limit_reached() { Err(LimitReached) } else { Ok(value) }
    }

    /// Verdien til et funksjonsobjekt slik en verditabell viser den, uten avrundingsrest. `None` der
    /// funksjonen ikke er definert, også når bare en mellomregning ikke er det (`1/(1/x)` i 0).
    pub fn defined_value(&self, id: ObjectId, args: &[f64]) -> Option<f64> {
        let env = GeoEnv::strict(&self.state);
        env.function(id, args).filter(|v| v.is_finite() && !env.limit_reached())
    }

    /// Evaluatormiljø med konstruksjonens tall, funksjoner og målefunksjoner.
    pub fn env(&self) -> impl Env + '_ {
        GeoEnv::new(&self.state)
    }
}

/// Parserkontekst for objekter med gitte navn og typer.
pub(crate) fn parse_context<'a>(
    objects: impl IntoIterator<Item = (&'a str, ObjectKind)>,
) -> ParseContext {
    // Kommandoene kjennes uansett store og små bokstaver.
    let mut ctx = crate::names::command_context();
    ctx.require_product_signs();
    crate::distributions::flag_names().for_each(|name| ctx.define_variable(name));
    // `Histogram(a; b, rådata)`: ordet som sier hvordan listene leses.
    crate::paths::reading_words().for_each(|name| ctx.define_variable(name));
    // Kommandoene og målefunksjonene leses som kall. `x` og `y` utelates: `x(A)` blir et kall når
    // `A` er et punkt eller en vektor, ellers en feil som ber om `*` (G4).
    crate::names::function_names()
        .filter(|n| !expression::COORDINATES.contains(n))
        .for_each(|name| ctx.define_function(name));
    for (name, kind) in objects {
        register(&mut ctx, name, kind);
    }
    ctx
}

/// Navnet til et objekt av slaget `kind`, slik CAS-radene og inndataene leser det.
pub fn register(ctx: &mut ParseContext, name: &str, kind: ObjectKind) {
    match kind {
        // Kurver kalles som funksjoner: `P(3)` er punktet på kurven `P`, ikke `P` ganger 3.
        ObjectKind::Function | ObjectKind::Curve | ObjectKind::Curve3 => ctx.define_function(name),
        ObjectKind::Point | ObjectKind::Point3 => ctx.define_point(name),
        ObjectKind::Vector | ObjectKind::Vector3 => ctx.define_vector(name),
        _ => ctx.define_variable(name),
    }
}

/// `R2(f)` er forklaringsgraden, ikke cellen R2 ganget med `f`. Regnearket får ikke denne
/// definisjonen.
pub(crate) fn define_cell_commands(ctx: &mut ParseContext) {
    crate::names::numbered_command_names().for_each(|name| ctx.define_cell_command(name));
}

/// Navnet i `navn = Kommando(…)`, så nye navn på flere bokstaver (`poly1`) leses som ett ord.
fn command_head(text: &str) -> Option<&str> {
    let (name, rest) = text.split_once('=')?;
    let name = name.trim();
    let (call, _) = rest.trim_start().split_once('(')?;
    let call = call.trim_end();
    let is_call = crate::names::is_command_in_any_case(call);
    (is_call && is_valid_name(name)).then_some(name)
}

mod drag;
mod history;

/// Har de to objektene felles punkter overalt? Se [`Construction::rests_on_coinciding`].
fn coinciding(a: &GeoValue, b: &GeoValue) -> bool {
    use crate::SpaceValue as S;
    use setika_space::{LineLine, LinePlane, PlanePlane};
    // Avrundingen i koordinatene, ikke en toleranse som vokser med avstanden fra origo.
    let rounding = |p: crate::geom::Point2, q: crate::geom::Point2| {
        let size = |o: crate::geom::Point2| o.x.abs().max(o.y.abs());
        16.0 * f64::EPSILON * size(p).max(size(q))
    };
    // En sirkel skrevet som likning (`x^2 + y^2 = 4`).
    let circle = |v: &GeoValue| match v {
        GeoValue::Circle { center, radius } => Some((*center, *radius)),
        GeoValue::Conic(k) if k.kind() == crate::ConicType::Circle => match k.shape {
            crate::ConicShape::Ellipse { center, a, .. } => Some((center, a)),
            _ => None,
        },
        // En bue ligger på sirkelen sin.
        GeoValue::Arc(arc) => Some((arc.center, arc.radius)),
        _ => None,
    };
    if let (GeoValue::Arc(p), GeoValue::Arc(q)) = (a, b) {
        return crate::compute::curves::shared_on_circle(p, q)
            .is_some_and(|shared| shared.is_none());
    }
    if let (Some(p), Some(q)) = (circle(a), circle(b)) {
        return crate::compute::curves::same_circle(p, q);
    }
    match (a, b) {
        (GeoValue::Line(a), GeoValue::Line(b)) => {
            let (a, b) = (a.linear(), b.linear());
            let (Some(u), Some(v)) = (a.dir.unit(), b.dir.unit()) else { return false };
            u.cross(v).abs() <= 1e-12
                && u.cross(b.origin - a.origin).abs() <= 1e-9 + rounding(a.origin, b.origin)
        }
        (GeoValue::Space(a), GeoValue::Space(b)) => match (a, b) {
            (S::Plane(p), S::Plane(q)) => {
                matches!(setika_space::plane_plane(p, q), PlanePlane::Coincident)
            }
            (S::Line(l), S::Plane(p)) | (S::Plane(p), S::Line(l)) => {
                matches!(setika_space::line_plane(l, p), LinePlane::Contained)
            }
            (S::Line(l), S::Line(m)) => {
                matches!(setika_space::line_line(l, m), LineLine::Coincident)
            }
            (a, b) => a == b,
        },
        _ => false,
    }
}

#[cfg(test)]
mod panic_tests;

mod edit;
mod resting;
mod sides;
mod state;
pub(crate) use edit::{assign_number, claims_derivative, free_number, image_source, primed_in_use};
pub use sides::Sides;
pub use state::{GeoObject, TextRow};
pub(crate) use state::{State, literal, literal_value, moved, normalize, same_number};
