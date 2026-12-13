//! Grafer `y = f(x)`, kurver og områder: numerikken kommer fra `skolecas-num`.

use std::cell::{Cell, RefCell};
use std::collections::HashMap;

use skolecas_cas::{GraphPoint, GraphPoints, PointKind, Wanted};
use skolecas_expr::domain::{self, Bounds};
use skolecas_expr::{BinaryOp, BindVar, Expr, Piece, eval_f64, is_builtin_function, pieces};
use skolecas_num::{
    Viewport, implicit_curve, roots_in_checked, sample_function, sample_parametric,
};

use crate::construction::{GeoObject, State};
use crate::expression::{self, GeoEnv};
use crate::geom::{self, Linear, Point2};
use crate::search;
use crate::{Definition, GeoValue, ObjectId, ObjectKind};

/// Rutebredden i piksler når implisitte kurver spores.
const IMPLICIT_CELL_PX: f64 = 4.0;
/// Prøver når avstanden til en parameterkurve anslås.
const CURVE_PROBES: u32 = 800;

/// Noe som gir `y` for hver `x`.
enum Graph<'a> {
    Body {
        body: &'a Expr,
        var: &'a str,
        domain: Option<Bounds>,
    },
    /// En delt forskrift: verdien er biten der `x` ligger, og udefinert i hull.
    Piecewise {
        var: &'a str,
        pieces: &'a [Piece],
    },
    Straight {
        slope: f64,
        intercept: f64,
    },
}

impl Graph<'_> {
    fn at(&self, env: &GeoEnv<'_>, x: f64) -> f64 {
        match self {
            Graph::Body { domain, .. }
                if domain.as_ref().is_some_and(|d| d.admits(x, env) == Some(false)) =>
            {
                f64::NAN
            }
            Graph::Piecewise { var, pieces } => match pieces::index_at(pieces, var, x, env) {
                Some(i) => value_of(&pieces[i].value, var, env, x),
                None => f64::NAN,
            },
            _ => self.formula(env, x),
        }
    }

    /// Verdien uten hensyn til definisjonsmengden. Søk går over den og siler etterpå, så et åpent
    /// endepunkt ikke gjør at søket mister verdien like ved.
    fn formula(&self, env: &GeoEnv<'_>, x: f64) -> f64 {
        match self {
            Graph::Body { body, var, .. } => value_of(body, var, env, x),
            Graph::Piecewise { .. } => self.at(env, x),
            Graph::Straight { slope, intercept } => slope * x + intercept,
        }
    }
}

fn value_of(body: &Expr, var: &str, env: &GeoEnv<'_>, x: f64) -> f64 {
    eval_f64(body, &BindVar { name: var, value: x, parent: env }).unwrap_or(f64::NAN)
}

/// Uttrykket og variabelen bak en graf, uavhengig av gjeldende verdier.
fn body(object: &GeoObject) -> Option<(&Expr, &str)> {
    let expr = object.effective_expr()?;
    match (object.kind, expr) {
        // En delt forskrift har ikke ett uttrykk; den leses av `GeoEnv::function`.
        (ObjectKind::Function, Expr::Assign { params: Some(params), pieces, .. }) => {
            match (params.as_slice(), pieces.as_slice()) {
                ([var], [piece]) => Some((&piece.value, var.as_str())),
                _ => None,
            }
        }
        (ObjectKind::Equation, _) => expression::explicit_graph(expr).map(|g| (g, "x")),
        _ => None,
    }
}

/// Variabelen og bitene til en funksjon med delt forskrift (mer enn én bit).
fn piecewise(object: &GeoObject) -> Option<(&str, &[Piece])> {
    match (object.kind, object.effective_expr()?) {
        (ObjectKind::Function, Expr::Assign { params: Some(params), pieces, .. })
            if pieces.len() > 1 =>
        {
            match params.as_slice() {
                [var] => Some((var.as_str(), pieces.as_slice())),
                _ => None,
            }
        }
        _ => None,
    }
}

/// Grafen til et objekt, uten å se på om verdien er definert.
fn graph_of(object: &GeoObject) -> Option<Graph<'_>> {
    if let Some((var, pieces)) = piecewise(object) {
        return Some(Graph::Piecewise { var, pieces });
    }
    body(object).map(|(body, var)| Graph::Body { body, var, domain: bounds_of(object) })
}

/// Definisjonsmengden brukeren ga funksjonen, lest som grenser.
fn bounds_of(object: &GeoObject) -> Option<Bounds> {
    let Expr::Assign { params: Some(params), pieces, .. } = object.effective_expr()? else {
        return None;
    };
    let [Piece { condition: Some(domain), .. }] = pieces.as_slice() else {
        return None;
    };
    domain::bounds(domain, params.first()?).ok()
}

/// Søkeområdet `[from, to]` innskrenket til definisjonsmengden. `None` når de ikke overlapper.
fn within_domain(g: &Graph<'_>, env: &GeoEnv<'_>, from: f64, to: f64) -> Option<(f64, f64)> {
    let Graph::Body { domain: Some(d), .. } = g else { return Some((from, to)) };
    let end = |b: &Option<domain::Bound>| {
        b.as_ref().and_then(|b| eval_f64(&b.value, env).ok()).filter(|v| v.is_finite())
    };
    let (lo, hi) =
        (end(&d.lower).map_or(from, |v| v.max(from)), end(&d.upper).map_or(to, |v| v.min(to)));
    (lo <= hi).then_some((lo, hi))
}

/// Kan objektet leses som en graf? Rette linjer regnes med; loddrette gir udefinerte punkter.
pub(crate) fn is_graph(object: &GeoObject) -> bool {
    object.kind == ObjectKind::Line || body(object).is_some() || piecewise(object).is_some()
}

/// Kan objektet inngå i en skjæring med en graf?
pub(crate) fn meets_graphs(object: &GeoObject) -> bool {
    is_graph(object) || object.kind.is_intersectable()
}

fn graph(state: &State, id: ObjectId) -> Option<Graph<'_>> {
    let object = state.objects.get(&id)?;
    if !object.value.is_defined() {
        return None;
    }
    if let GeoValue::Line(l) = &object.value {
        return (l.b != 0.0).then(|| Graph::Straight { slope: -l.a / l.b, intercept: -l.c / l.b });
    }
    graph_of(object)
}

/// Punktene et søk fant, og det kallerne trenger å vite om svaret.
#[derive(Debug, Clone, Default)]
pub(crate) struct Answer {
    pub points: Vec<Point2>,
    /// Topp eller bunn; ett element per punkt, `None` for nullpunkter og skjæringer.
    pub kinds: Vec<Option<PointKind>>,
    /// Det numeriske søket kan ha oversett løsninger.
    pub incomplete: bool,
    /// Noen av punktene er funnet numerisk.
    pub approximate: bool,
    /// Området det er søkt numerisk i fordi hele tallinja ikke lot seg løse.
    pub searched: Option<(f64, f64)>,
    /// Motoren viste at differansen er null overalt: grafene faller sammen (L3-C-3).
    pub everywhere: bool,
    /// Bare det numeriske søket er gjort fordi en bevegelse pågår; det eksakte svaret kommer når
    /// den slippes (L3-C-4).
    pub coarse: bool,
}

impl Answer {
    fn of(points: Vec<Point2>) -> Self {
        let kinds = vec![None; points.len()];
        Answer { points, kinds, ..Answer::default() }
    }

    /// Svaret fra motoren; `y` er verdien til punktet ved `x`.
    fn from_engine(found: &GraphPoints, y: impl Fn(&GraphPoint) -> f64) -> Self {
        Answer {
            points: found.points.iter().map(|p| Point2::new(p.x, y(p))).collect(),
            kinds: found.points.iter().map(|p| p.kind).collect(),
            incomplete: !found.complete,
            approximate: found.approximate,
            searched: found.searched,
            everywhere: found.everywhere,
            coarse: false,
        }
    }

    /// Punktene som oppfyller `keep`.
    fn filtered(mut self, keep: impl Fn(&Point2) -> bool) -> Self {
        let (points, kinds): (Vec<_>, Vec<_>) =
            self.points.into_iter().zip(self.kinds).filter(|(p, _)| keep(p)).unzip();
        self.points = points;
        self.kinds = kinds;
        self
    }
}

/// Hva et søk så langt har sagt om svarene.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct Flags {
    /// Et numerisk søk kunne ikke se alle løsningene.
    pub incomplete: bool,
    /// Noe er funnet numerisk.
    pub approximate: bool,
    /// Det eksakte søket er utsatt til bevegelsen slippes.
    pub coarse: bool,
}

thread_local! {
    /// Antall søk så langt som ikke kunne se alle løsningene, som svarte tilnærmet, og som
    /// utsatte det eksakte søket.
    static NOTED: Cell<(u64, u64, u64)> = const { Cell::new((0, 0, 0)) };
}

fn note(answer: &Answer) {
    let (incomplete, approximate, coarse) = NOTED.get();
    NOTED.set((
        incomplete.wrapping_add(u64::from(answer.incomplete)),
        approximate.wrapping_add(u64::from(answer.approximate)),
        coarse.wrapping_add(u64::from(answer.coarse)),
    ));
}

/// Kjør `run`, og si hva søkene underveis meldte. Kan nøstes.
pub(crate) fn watching<T>(run: impl FnOnce() -> T) -> (T, Flags) {
    let before = NOTED.get();
    let result = run();
    let after = NOTED.get();
    let flags = Flags {
        incomplete: after.0 != before.0,
        approximate: after.1 != before.1,
        coarse: after.2 != before.2,
    };
    (result, flags)
}

/// Et søk på en graf: slaget, grafene og intervallet.
type Search = (u8, ObjectId, Option<ObjectId>, u64, u64);

thread_local! {
    /// Svarene i den omregningen som pågår, ellers `None`.
    static FOUND: RefCell<Option<HashMap<Search, Answer>>> = const { RefCell::new(None) };
}

/// Mens denne lever, deler punktene på samme graf søket: `Ekstremalpunkt(f)` lager ett punkt per
/// løsning, og hvert av dem ville ellers spurt motoren om hele grafen. Gjelder bare én omregning
/// i avhengighetsrekkefølge, der en graf ikke endres etter at punktene på den er begynt.
pub(crate) struct SharedSearches {
    outermost: bool,
}

impl SharedSearches {
    pub fn begin() -> Self {
        let outermost = FOUND.with_borrow_mut(|f| {
            let first = f.is_none();
            f.get_or_insert_default();
            first
        });
        SharedSearches { outermost }
    }
}

impl Drop for SharedSearches {
    fn drop(&mut self) {
        if self.outermost {
            FOUND.set(None);
        }
    }
}

/// Mens denne lever, huskes ingen søk. Til kladder der samme objekt får nye verdier hele tiden.
pub(crate) struct Unshared(Option<HashMap<Search, Answer>>);

impl Unshared {
    pub fn begin() -> Self {
        Unshared(FOUND.take())
    }
}

impl Drop for Unshared {
    fn drop(&mut self) {
        FOUND.set(self.0.take());
    }
}

/// Svaret på `search`, delt med de andre punktene på grafen mens omregningen pågår. Svaret melder
/// seg til [`watching`] hver gang det brukes, også når det er husket.
fn shared(search: Search, find: impl FnOnce() -> Answer) -> Answer {
    let known = FOUND.with_borrow(|f| f.as_ref().and_then(|f| f.get(&search).cloned()));
    let answer = known.unwrap_or_else(|| {
        // Lånet slippes mens det søkes.
        let answer = find();
        FOUND.with_borrow_mut(|f| {
            if let Some(f) = f {
                f.insert(search, answer.clone());
            }
        });
        answer
    });
    note(&answer);
    answer
}

/// Intervallet et søk er begrenset til: `None` for hele tallinja.
fn interval(from: f64, to: f64) -> Option<(f64, f64)> {
    (from.is_finite() && to.is_finite()).then_some((from, to))
}

/// Definisjonene av punktene en grafkommando uten intervall finner akkurat nå.
pub(crate) fn definitions(
    state: &State,
    kind: crate::command::Kind,
    ids: &[ObjectId],
    from: f64,
    to: f64,
) -> Vec<Definition> {
    use crate::command::Kind;
    let found = match (kind, ids) {
        (Kind::Roots, &[object]) => root_points(state, object, from, to).len(),
        (Kind::Extrema, &[object]) => extremum_points(state, object, from, to).len(),
        (Kind::Intersections, &[a, b]) => {
            let (a, b) = graph_first(state, a, b);
            intersections(state, a, b, from, to).len()
        }
        _ => 0,
    };
    (0..found).filter_map(|index| definition(state, kind, ids, index, (from, to))).collect()
}

fn graph_first(state: &State, a: ObjectId, b: ObjectId) -> (ObjectId, ObjectId) {
    if state.objects.get(&a).is_some_and(|o| is_graph(o)) { (a, b) } else { (b, a) }
}

/// Har motoren vist at differansen mellom grafene `a` og `b` er null overalt? Det kan gjelde bare
/// én gren, eller bare der begge er definert (`x` og `x²/x`); se [`coincide`] for hele grafen.
pub(crate) fn overlap(state: &State, a: ObjectId, b: ObjectId) -> bool {
    let (a, b) = graph_first(state, a, b);
    let (from, to) = search::WHOLE_LINE;
    intersection_answer(state, a, b, from, to).everywhere
}

/// Er grafene `a` og `b` bevist like, med samme definisjonsmengde (runde 2)? Begge må være én
/// forskrift uten vilkår, bevist definert for alle `x`, og motoren må ha vist at differansen er
/// null overalt. Er noe av dette usikkert, er svaret `false`.
pub(crate) fn coincide(state: &State, a: ObjectId, b: ObjectId) -> bool {
    let everywhere =
        |id| plain_body(state, id).is_some_and(|e| skolecas_cas::defined_everywhere(&e, "x"));
    everywhere(a) && everywhere(b) && overlap(state, a, b)
}

/// Forskriften til grafen i `x` med navnene satt inn, når den er én forskrift uten vilkår eller
/// oppgitt definisjonsmengde og ikke kaller andre egne funksjoner (deres hull ville ikke synes).
fn plain_body(state: &State, id: ObjectId) -> Option<Expr> {
    let object = state.objects.get(&id)?;
    if let Some(Expr::Assign { pieces, .. }) = object.effective_expr()
        && pieces.iter().any(|p| p.condition.is_some())
    {
        return None;
    }
    let (body, var) = body(object)?;
    let lookup = crate::symbolic::StateLookup(state);
    let expanded = rename(&crate::symbolic::expand(body, &lookup).ok()?, var, "x");
    let foreign = |e: &Expr| matches!(e, Expr::Call { name, .. } if !is_builtin_function(name));
    let plain = expanded.free_symbols().iter().all(|s| s == "x") && !contains(&expanded, &foreign);
    plain.then_some(expanded)
}

/// Finnes et deluttrykk som oppfyller `test`?
fn contains(expr: &Expr, test: &dyn Fn(&Expr) -> bool) -> bool {
    test(expr) || expr.children().into_iter().any(|c| contains(c, test))
}

/// Definisjonen av løsning nr. `index` av en grafkommando, enten den finnes akkurat nå eller ikke.
pub(crate) fn definition(
    state: &State,
    kind: crate::command::Kind,
    ids: &[ObjectId],
    index: usize,
    (from, to): (f64, f64),
) -> Option<Definition> {
    use crate::command::Kind;
    Some(match (kind, ids) {
        (Kind::Roots, &[object]) => Definition::Root { object, index, from, to },
        (Kind::Extrema, &[object]) => Definition::Extremum { object, index, from, to },
        (Kind::Intersections, &[a, b]) => {
            let (a, b) = graph_first(state, a, b);
            Definition::GraphIntersection { a, b, index, from, to }
        }
        _ => return None,
    })
}

/// Grafen som uttrykk den symbolske motoren forstår: navnet på en funksjon (da følger
/// definisjonsmengden med), likningens høyreside, eller en rett linje.
fn reference(state: &State, id: ObjectId) -> Option<Expr> {
    let object = state.objects.get(&id)?;
    match graph(state, id)? {
        Graph::Straight { slope, intercept } => straight(slope, intercept),
        Graph::Body { .. } if object.kind == ObjectKind::Function => {
            Some(Expr::symbol(object.name.clone()))
        }
        Graph::Body { body, .. } => Some(body.clone()),
        // Hver bit har sin egen spørring ([`targets`]).
        Graph::Piecewise { .. } => None,
    }
}

/// Spørringene som til sammen gir punktene til grafen: én per bit av en delt forskrift (bitens
/// betingelse følger med som definisjonsmengde), ellers én.
fn targets(state: &State, id: ObjectId) -> Vec<Expr> {
    let Some(object) = state.objects.get(&id) else { return Vec::new() };
    match piecewise(object) {
        Some((var, pieces)) => pieces
            .iter()
            .map(|piece| Expr::Assign {
                name: object.name.clone(),
                params: Some(vec![var.to_owned()]),
                pieces: vec![piece.clone()],
            })
            .collect(),
        None => reference(state, id).into_iter().collect(),
    }
}

/// `expr` med symbolet `from` byttet ut med `to`.
fn rename(expr: &Expr, from: &str, to: &str) -> Expr {
    match expr {
        Expr::Symbol(s) if s == from => Expr::symbol(to),
        other => other.map_children(|e| rename(e, from, to)),
    }
}

/// Én gren av verdien i `x`: uttrykket og betingelsen det gjelder under.
struct Branch {
    value: Expr,
    condition: Option<Expr>,
}

/// Grenene til grafen som verdi i `x`: bitene av en delt forskrift, ellers `f(x)`.
fn branches(state: &State, id: ObjectId) -> Vec<Branch> {
    let Some(object) = state.objects.get(&id) else { return Vec::new() };
    match piecewise(object) {
        Some((var, pieces)) => pieces
            .iter()
            .map(|piece| Branch {
                value: rename(&piece.value, var, "x"),
                condition: piece.condition.as_ref().map(|c| rename(c, var, "x")),
            })
            .collect(),
        None => value_in_x(state, id)
            .map(|value| Branch { value, condition: None })
            .into_iter()
            .collect(),
    }
}

/// Forskjellen mellom to grener som spørring: med betingelsene som definisjonsmengde når det er noen.
fn difference(a: &Branch, b: &Branch) -> Expr {
    let value = Expr::binary(BinaryOp::Sub, a.value.clone(), b.value.clone());
    let condition = match (&a.condition, &b.condition) {
        (Some(x), Some(y)) => Some(Expr::binary(BinaryOp::And, x.clone(), y.clone())),
        (Some(c), None) | (None, Some(c)) => Some(c.clone()),
        (None, None) => None,
    };
    match condition {
        None => value,
        Some(c) => Expr::Assign {
            name: "h".to_owned(),
            params: Some(vec!["x".to_owned()]),
            pieces: vec![Piece::new(value, Some(c))],
        },
    }
}

/// Som [`reference`], men som verdien i `x`: `f(x)`, så en differanse av to grafer kan skrives.
fn value_in_x(state: &State, id: ObjectId) -> Option<Expr> {
    let object = state.objects.get(&id)?;
    match graph(state, id)? {
        Graph::Body { .. } if object.kind == ObjectKind::Function => {
            Some(Expr::call(object.name.clone(), vec![Expr::symbol("x")]))
        }
        _ => reference(state, id),
    }
}

/// Nullpunktene til grafen i `[from, to]`, eller på hele tallinja.
pub(crate) fn root_points(state: &State, id: ObjectId, from: f64, to: f64) -> Vec<Point2> {
    roots(state, id, from, to).points
}

pub(crate) fn roots(state: &State, id: ObjectId, from: f64, to: f64) -> Answer {
    shared((0, id, None, from.to_bits(), to.to_bits()), || {
        let targets = targets(state, id);
        if targets.is_empty() {
            return Answer::of(Vec::new());
        }
        let found = targets.into_iter().map(|target| {
            search::points(state, Wanted::Roots, target, interval(from, to))
                .map_or_else(Answer::of_none, |found| Answer::from_engine(&found, |_| 0.0))
        });
        Answer::together(found)
    })
}

/// Ekstremalpunktene til grafen i `[from, to]`, eller på hele tallinja.
pub(crate) fn extremum_points(state: &State, id: ObjectId, from: f64, to: f64) -> Vec<Point2> {
    extrema(state, id, from, to).points
}

/// Topp- og bunnpunktene, med typen til hvert.
pub(crate) fn extrema(state: &State, id: ObjectId, from: f64, to: f64) -> Answer {
    shared((1, id, None, from.to_bits(), to.to_bits()), || {
        // En rett linje har ingen; motoren svarer ikke på det.
        let g = graph(state, id);
        if !matches!(g, Some(Graph::Body { .. } | Graph::Piecewise { .. })) {
            return Answer::of(Vec::new());
        }
        let found = targets(state, id).into_iter().map(|target| {
            search::points(state, Wanted::Extrema, target, interval(from, to))
                .map_or_else(Answer::of_none, |found| Answer::from_engine(&found, |p| p.y))
        });
        let answer = Answer::together(found);
        match g {
            Some(Graph::Piecewise { var, pieces }) => {
                knots_rechecked(state, var, pieces, answer, interval(from, to))
            }
            _ => answer,
        }
    })
}

/// Hver bit gir bare indre punkter. Sjekk skjøtene mot hele funksjonen.
fn knots_rechecked(
    state: &State,
    var: &str,
    pieces: &[Piece],
    answer: Answer,
    range: Option<(f64, f64)>,
) -> Answer {
    let env = GeoEnv::new(state);
    let g = Graph::Piecewise { var, pieces };
    let knots: Vec<f64> = pieces
        .iter()
        .filter_map(|p| pieces::span(p, var, &env))
        .flat_map(|s| s.finite_ends())
        .map(|(x, _)| x)
        .collect();
    let mut seams = Answer::default();
    for x in knots {
        if range.is_some_and(|(a, b)| x < a || x > b) {
            continue;
        }
        if let Some(kind) = knot_kind(&|t| g.at(&env, t), x) {
            seams.points.push(Point2::new(x, g.at(&env, x)));
            seams.kinds.push(Some(kind));
        }
    }
    Answer::together([answer, seams])
}

pub(crate) fn knot_kind(f: &dyn Fn(f64) -> f64, x: f64) -> Option<PointKind> {
    let h = 1e-5 * x.abs().max(1.0);
    let middle = f(x);
    if !middle.is_finite() {
        return None;
    }
    let tolerance = 16.0 * f64::EPSILON * middle.abs();
    // Ved f.eks. 1+x^4 rundes begge naboverdiene til 1 på første forsøk.
    // Øk avstanden bare mens ingen av sidene kan skilles fra midten.
    for step in [h, 10. * h, 100. * h] {
        let sides = [f(x - step), f(x + step)];
        if !sides.iter().all(|v| v.is_finite()) {
            return None;
        }
        if sides.iter().all(|v| middle > v + tolerance) {
            return Some(PointKind::Maximum);
        }
        if sides.iter().all(|v| middle < v - tolerance) {
            return Some(PointKind::Minimum);
        }
        if sides.iter().any(|v| (v - middle).abs() > tolerance) {
            break;
        }
    }
    None
}

impl Answer {
    /// Svarene fra flere spørringer til ett, stigende etter `x`. Et punkt som er funnet to ganger,
    /// beholdes én gang.
    fn together(parts: impl IntoIterator<Item = Answer>) -> Self {
        let mut all = Answer::default();
        let mut rows: Vec<(Point2, Option<PointKind>)> = Vec::new();
        for part in parts {
            rows.extend(part.points.iter().copied().zip(part.kinds.iter().copied()));
            all.incomplete |= part.incomplete;
            all.approximate |= part.approximate;
            all.everywhere |= part.everywhere;
            all.coarse |= part.coarse;
            all.searched = match (all.searched, part.searched) {
                (Some((a, b)), Some((c, d))) => Some((a.min(c), b.max(d))),
                (one, other) => one.or(other),
            };
        }
        rows.sort_by(|a, b| a.0.x.total_cmp(&b.0.x));
        rows.dedup_by(|a, b| (a.0.x - b.0.x).abs() <= 1e-9 * b.0.x.abs().max(1.0) && a.1 == b.1);
        (all.points, all.kinds) = rows.into_iter().unzip();
        all
    }

    /// Motoren ga ingen svar (feil i uttrykket): ingen punkter, og søket meldes som uferdig.
    fn of_none() -> Self {
        Answer { incomplete: true, ..Answer::default() }
    }
}

/// Et topp- eller bunnpunkt.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Turning {
    pub at: Point2,
    pub maximum: bool,
}

/// Det motoren vet om grafen over hele tallinja, til beskrivelser og skjermleser.
#[derive(Debug, Clone, PartialEq)]
pub struct GraphFeatures {
    /// Nullpunktenes `x`, stigende.
    pub zeros: Vec<f64>,
    pub turning: Vec<Turning>,
    /// Det numeriske søket etter nullpunkter så alle løsningene.
    pub zeros_complete: bool,
    /// Det samme for topp- og bunnpunktene.
    pub turning_complete: bool,
    /// Noe er funnet numerisk.
    pub approximate: bool,
}

/// Nullpunkter og topp- og bunnpunkter for en graf; `None` når objektet ikke er en funksjon.
pub(crate) fn features(
    state: &State,
    id: ObjectId,
    view: Option<(f64, f64)>,
) -> Option<GraphFeatures> {
    // Skjermleseren beskriver utsnittet den får, ikke det som sist ble satt på konstruksjonen.
    let scratch;
    let state = if state.view == view {
        state
    } else {
        let mut copy = state.draft();
        copy.view = view;
        scratch = copy;
        &scratch
    };
    graph(state, id)?;
    let (from, to) = search::WHOLE_LINE;
    let zeros = roots(state, id, from, to);
    let turning = extrema(state, id, from, to);
    Some(GraphFeatures {
        zeros: zeros.points.iter().map(|p| p.x).collect(),
        turning: turning
            .points
            .iter()
            .zip(&turning.kinds)
            .filter_map(|(at, kind)| {
                Some(Turning { at: *at, maximum: matches!((*kind)?, PointKind::Maximum) })
            })
            .collect(),
        zeros_complete: !zeros.incomplete,
        turning_complete: !turning.incomplete,
        approximate: zeros.approximate || turning.approximate,
    })
}

/// Skjæringen med y-aksen.
pub(crate) fn y_intercept(state: &State, id: ObjectId) -> Option<Point2> {
    let y = graph(state, id)?.at(&GeoEnv::new(state), 0.0);
    y.is_finite().then(|| Point2::new(0.0, y))
}

/// Skjæringspunktene mellom grafen `a` og `b` (graf, rett kurve eller sirkel) i `[from, to]`,
/// sortert etter `x`.
pub(crate) fn intersections(
    state: &State,
    a: ObjectId,
    b: ObjectId,
    from: f64,
    to: f64,
) -> Vec<Point2> {
    intersection_answer(state, a, b, from, to).points
}

pub(crate) fn intersection_answer(
    state: &State,
    a: ObjectId,
    b: ObjectId,
    from: f64,
    to: f64,
) -> Answer {
    shared((2, a, Some(b), from.to_bits(), to.to_bits()), || {
        find_intersections(state, a, b, from, to)
    })
}

/// `slope·x + intercept`.
fn straight(slope: f64, intercept: f64) -> Option<Expr> {
    let number = |v| crate::construction::literal(v).ok();
    let term = Expr::binary(BinaryOp::Mul, number(slope)?, Expr::symbol("x"));
    Some(Expr::binary(BinaryOp::Add, term, number(intercept)?))
}

/// Er definisjonen et søk over hele tallinja på en graf? Da spørres den symbolske motoren hver
/// gang verdiene endres.
pub(crate) fn needs_engine(state: &State, def: &Definition) -> bool {
    let costly = |id: ObjectId| {
        matches!(graph(state, id), Some(Graph::Body { .. } | Graph::Piecewise { .. }))
    };
    match *def {
        Definition::Root { object, from, to, .. }
        | Definition::Extremum { object, from, to, .. } => {
            search::is_whole(from, to) && costly(object)
        }
        Definition::GraphIntersection { a, b, from, to, .. } => {
            search::is_whole(from, to) && (costly(a) || costly(b))
        }
        _ => false,
    }
}

/// Leter definisjonen i utsnittet av grafen når den ikke kan svare for hele tallinja? Det er
/// søk uten valgt intervall, også de skrevet med argumenter rett inn.
pub(crate) fn uses_view(def: &Definition) -> bool {
    match def {
        Definition::Root { from, to, .. }
        | Definition::Extremum { from, to, .. }
        | Definition::GraphIntersection { from, to, .. } => search::is_whole(*from, *to),
        Definition::Inline(d) => d.searches_interval() && d.interval_arguments() == 0,
        _ => false,
    }
}

/// Intervallet det er søkt numerisk i, når en definisjon uten valgt intervall bare kunne søkes
/// numerisk.
pub(crate) fn limited_search(state: &State, def: &Definition) -> Option<(f64, f64)> {
    let (from, to) = search::WHOLE_LINE;
    match *def {
        Definition::Root { object, from: f, to: t, .. } if search::is_whole(f, t) => {
            roots(state, object, from, to).searched
        }
        Definition::Extremum { object, from: f, to: t, .. } if search::is_whole(f, t) => {
            extrema(state, object, from, to).searched
        }
        Definition::GraphIntersection { a, b, from: f, to: t, .. } if search::is_whole(f, t) => {
            intersection_answer(state, a, b, from, to).searched
        }
        _ => None,
    }
}

/// Nullpunktene til `f` i `[from, to]` med det numeriske søket, for kurver motoren ikke eier
/// (sirkler og kjeglesnitt).
fn numeric_zeros(f: &dyn Fn(f64) -> f64, from: f64, to: f64) -> (Vec<f64>, bool) {
    let found = roots_in_checked(f, from, to, &|_| false);
    (found.points, !found.complete)
}

fn find_intersections(state: &State, a: ObjectId, b: ObjectId, from: f64, to: f64) -> Answer {
    let (Some(g), Some(other)) = (graph(state, a), state.objects.get(&b)) else {
        return Answer::of(Vec::new());
    };
    let env = GeoEnv::new(state);
    let f = |x: f64| g.at(&env, x);
    let on_graph = |xs: Vec<f64>| {
        xs.into_iter().map(|x| Point2::new(x, f(x))).filter(|p| p.is_finite()).collect::<Vec<_>>()
    };
    if let Some(l) = other.value.as_linear() {
        let unit = match l.dir.unit() {
            Some(unit) if unit.x.abs() > geom::EPS => unit,
            // En loddrett linje møter grafen i høyst ett punkt, uansett intervall.
            _ => return Answer::of(vertical_intersection(&f, l, from, to)),
        };
        let slope = unit.y / unit.x;
        let Some(line) = straight(slope, l.origin.y - slope * l.origin.x) else {
            return Answer::of_none();
        };
        let line = Branch { value: line, condition: None };
        let own = branches(state, a);
        if own.is_empty() {
            return Answer::of_none();
        }
        let on_line = |p: &Point2| l.contains_param(l.project_unbounded(*p));
        let targets = own.iter().map(|branch| difference(branch, &line)).collect();
        return crossings(state, targets, from, to, &f).filtered(|p| p.is_finite() && on_line(p));
    }
    // Sirkler og kjeglesnitt er geometri, og avgrenser søket selv; motoren eier dem ikke.
    // Under en bevegelse gjøres bare det numeriske søket: det symbolske kan ta hundrevis av
    // millisekunder per steg (L3-C-4). Punktene merkes ventende og regnes eksakt ved slipp.
    let coarse = state.deferred.active.is_some();
    let bounded = |lo: f64, hi: f64| {
        let (lo, hi) = (from.max(lo), to.min(hi));
        if lo > hi { None } else { Some((lo, hi)) }
    };
    if let Some((c, r)) = other.value.as_circle() {
        let difference = |x: f64| (x - c.x).powi(2) + (f(x) - c.y).powi(2) - r * r;
        let Some((lo, hi)) = bounded(c.x - r, c.x + r) else { return Answer::of(Vec::new()) };
        let (xs, incomplete) = numeric_zeros(&difference, lo, hi);
        let numeric = Answer { incomplete, approximate: true, ..Answer::of(on_graph(xs)) };
        if coarse {
            return Answer { coarse, ..numeric };
        }
        let r2 = radius_squared(state, other, r);
        let exact =
            exact_crossings(state, a, from, to, &f, |value| circle_equation(c, r2.clone()?, value));
        return numeric_beside_exact(exact, numeric);
    }
    if let GeoValue::Locus(lines) = &other.value {
        let points = crate::polyline::with_function(lines, &f, from, to);
        return Answer { approximate: true, ..Answer::of(points) };
    }
    if let GeoValue::Conic(c) = &other.value {
        let at = |x: f64| crate::conic::value_at(&c.q, Point2::new(x, f(x)));
        // Uten valgt intervall letes det i utsnittet; uten utsnitt er det ikke noe sted å lete.
        let area = if search::is_whole(from, to) { state.view } else { Some((from, to)) };
        let written = written_equation(other);
        let exact = (!coarse)
            .then(|| {
                exact_crossings(state, a, from, to, &f, |value| match &written {
                    Some(e) => Some(replace_y(e, &value)),
                    None => conic_equation(&c.q, value),
                })
            })
            .flatten();
        let Some((lo, hi)) = area else {
            return Answer { coarse, ..numeric_beside_exact(exact, Answer::of_none()) };
        };
        let (xs, incomplete) = numeric_zeros(&at, lo, hi);
        let searched = search::is_whole(from, to).then_some((lo, hi));
        let numeric =
            Answer { incomplete, approximate: true, searched, ..Answer::of(on_graph(xs)) };
        return Answer { coarse, ..numeric_beside_exact(exact, numeric) };
    }
    let (first, second) = (branches(state, a), branches(state, b));
    if first.is_empty() || second.is_empty() || graph(state, b).is_none() {
        return Answer::of(Vec::new());
    }
    let targets = first.iter().flat_map(|x| second.iter().map(move |y| difference(x, y))).collect();
    crossings(state, targets, from, to, &f)
}

/// Punktene der grafen møter en sirkel eller et kjeglesnitt, spurt hos den symbolske motoren.
/// `equation` setter grafens verdi inn i likningen til kurven, slik at venstresiden er null i
/// skjæringene. Polynomer løses eksakt, også der kurvene bare berører hverandre (en dobbeltrot
/// gir ikke fortegnsskifte, og det numeriske søket ser den ikke alltid). `None` når grafen ikke
/// kan skrives som uttrykk i `x`.
fn exact_crossings(
    state: &State,
    id: ObjectId,
    from: f64,
    to: f64,
    f: &dyn Fn(f64) -> f64,
    equation: impl Fn(Expr) -> Option<Expr>,
) -> Option<Answer> {
    let own = branches(state, id);
    if own.is_empty() {
        return None;
    }
    let targets = own
        .into_iter()
        .map(|branch| {
            let value = equation(branch.value)?;
            Some(match branch.condition {
                None => value,
                Some(c) => Expr::Assign {
                    name: "h".to_owned(),
                    params: Some(vec!["x".to_owned()]),
                    pieces: vec![Piece::new(value, Some(c))],
                },
            })
        })
        .collect::<Option<Vec<_>>>()?;
    // Sirkler og kjeglesnitt hadde bare det numeriske søket før; et tungt polynom skal ikke
    // holde opp tegningen, så motoren får kort tid og det numeriske svaret står igjen.
    let limit = std::time::Duration::from_millis(300);
    Some(skolecas_cas::with_time_limit(limit, || crossings(state, targets, from, to, f)))
}

fn square(e: Expr) -> Expr {
    Expr::binary(BinaryOp::Pow, e, Expr::int(2))
}

/// `r²` for sirkelen, kvadrert symbolsk (L3-G-1): `0.7·0.7` i flyttall er `0.48999…`, og da blir
/// en dobbeltrot to komplekse røtter, så berøringspunktet forsvinner. Radien skrevet som
/// uttrykk (`sqrt(1.05)`, også med navn satt inn) kvadreres som uttrykk, og sirkelen gjennom et punkt får
/// `dx² + dy²` av koordinatene; ellers kvadreres tallet radien har.
fn radius_squared(state: &State, circle: &GeoObject, radius: f64) -> Option<Expr> {
    let num = |n| crate::construction::literal(n).ok();
    let closed = |e: &Expr| {
        e.free_symbols().is_empty()
            && eval_f64(e, &skolecas_expr::EmptyEnv)
                .is_ok_and(|v| (v - radius).abs() <= 1e-12 * radius.max(1.0))
    };
    // Navn (`r = sqrt(1.05)`, `Avstand(A, B)`) settes inn før kvadreringen (runde 1, F2).
    let lookup = crate::symbolic::StateLookup(state);
    let expanded = written_radius(circle).and_then(|e| crate::symbolic::expand(e, &lookup).ok());
    if let Some(written) = expanded.filter(|e| closed(e)) {
        return Some(square(written));
    }
    if let Some((c, p)) = center_and_through(state, circle) {
        let dx = Expr::binary(BinaryOp::Sub, num(p.x)?, num(c.x)?);
        let dy = Expr::binary(BinaryOp::Sub, num(p.y)?, num(c.y)?);
        return Some(Expr::binary(BinaryOp::Add, square(dx), square(dy)));
    }
    Some(square(num(radius)?))
}

/// Radien slik den er skrevet i `Sirkel(sentrum, radius)`, også inne i en annen kommando.
fn written_radius(circle: &GeoObject) -> Option<&Expr> {
    match &circle.definition {
        Definition::CircleCenterRadius { radius, .. } => Some(radius),
        Definition::Inline(d) if d.tool() == "CircleCenterRadius" => d.arguments().get(1),
        _ => None,
    }
}

/// Sentrum og punktet på sirkelen i `Sirkel(sentrum, punkt)`.
fn center_and_through(state: &State, circle: &GeoObject) -> Option<(Point2, Point2)> {
    let point = |id: &ObjectId| state.objects.get(id)?.value.as_point();
    let argument = |e: &Expr| crate::inline::argument_value(state, e)?.1.as_point();
    match &circle.definition {
        Definition::CircleCenterPoint { center, through } => {
            Some((point(center)?, point(through)?))
        }
        Definition::Inline(d) if d.tool() == "CircleCenterPoint" => match d.arguments() {
            [center, through] => Some((argument(center)?, argument(through)?)),
            _ => None,
        },
        _ => None,
    }
}

/// `(x − cx)² + (v − cy)² − r²`.
fn circle_equation(center: Point2, radius_squared: Expr, v: Expr) -> Option<Expr> {
    let num = |n| crate::construction::literal(n).ok();
    let dx = Expr::binary(BinaryOp::Sub, Expr::symbol("x"), num(center.x)?);
    let dy = Expr::binary(BinaryOp::Sub, v, num(center.y)?);
    let sum = Expr::binary(BinaryOp::Add, square(dx), square(dy));
    Some(Expr::binary(BinaryOp::Sub, sum, radius_squared))
}

/// `venstre − høyre` for et kjeglesnitt skrevet som likning i bare `x` og `y`. Koeffisientene
/// er regnet i flyttall (`1.69 − 1.05` blir `0.6399999999999999`), og som i [`radius_squared`]
/// ødelegger det en dobbeltrot; likningen slik den er skrevet, er eksakt.
fn written_equation(conic: &GeoObject) -> Option<Expr> {
    let Some(Expr::Equation { lhs, rhs }) = conic.effective_expr() else { return None };
    let plain = |e: &Expr| e.free_symbols().iter().all(|s| s == "x" || s == "y");
    (plain(lhs) && plain(rhs))
        .then(|| Expr::binary(BinaryOp::Sub, (**lhs).clone(), (**rhs).clone()))
}

/// `expr` med `y` byttet ut med `value`.
fn replace_y(expr: &Expr, value: &Expr) -> Expr {
    match expr {
        Expr::Symbol(s) if s == "y" => value.clone(),
        other => other.map_children(|e| replace_y(e, value)),
    }
}

/// `q0·x² + q1·x·v + q2·v² + q3·x + q4·v + q5`.
fn conic_equation(q: &[f64; 6], v: Expr) -> Option<Expr> {
    let num = |n| crate::construction::literal(n).ok();
    let x = || Expr::symbol("x");
    let mul = |a, b| Expr::binary(BinaryOp::Mul, a, b);
    let terms = [
        mul(num(q[0])?, square(x())),
        mul(num(q[1])?, mul(x(), v.clone())),
        mul(num(q[2])?, square(v.clone())),
        mul(num(q[3])?, x()),
        mul(num(q[4])?, v),
        num(q[5])?,
    ];
    terms.into_iter().reduce(|a, b| Expr::binary(BinaryOp::Add, a, b))
}

/// Det eksakte svaret med det numeriske søket som sikkerhet: punkter bare det numeriske søket
/// fant (utenfor det motoren kunne løse), beholdes. Dobbeltrøtter og andre berøringer står i det
/// eksakte svaret.
fn numeric_beside_exact(exact: Option<Answer>, numeric: Answer) -> Answer {
    let Some(exact) = exact else { return numeric };
    let known =
        |p: &Point2| exact.points.iter().any(|e| (e.x - p.x).abs() <= 1e-6 * p.x.abs().max(1.0));
    let (mut points, mut kinds) = (exact.points.clone(), exact.kinds.clone());
    let mut extra = false;
    for (p, kind) in numeric.points.iter().zip(&numeric.kinds) {
        if !known(p) {
            points.push(*p);
            kinds.push(*kind);
            extra = true;
        }
    }
    let mut rows: Vec<_> = points.into_iter().zip(kinds).collect();
    rows.sort_by(|a, b| a.0.x.total_cmp(&b.0.x));
    let (points, kinds) = rows.into_iter().unzip();
    Answer {
        points,
        kinds,
        incomplete: exact.incomplete && numeric.incomplete,
        approximate: exact.approximate || extra,
        searched: exact.searched.or(numeric.searched),
        everywhere: false,
        coarse: false,
    }
}

/// Punktene der differansen er null, spurt hos den symbolske motoren. Motoren holder seg
/// innenfor definisjonsmengdene til begge funksjonene.
fn crossings(
    state: &State,
    differences: Vec<Expr>,
    from: f64,
    to: f64,
    f: &dyn Fn(f64) -> f64,
) -> Answer {
    Answer::together(differences.into_iter().map(|difference| {
        match search::points(state, Wanted::Roots, difference, interval(from, to)) {
            Some(found) => Answer::from_engine(&found, |p| f(p.x)).filtered(|p| p.is_finite()),
            None => Answer::of_none(),
        }
    }))
}

/// Skjæringen mellom grafen og en loddrett linje.
fn vertical_intersection(f: &dyn Fn(f64) -> f64, l: Linear, from: f64, to: f64) -> Vec<Point2> {
    let on_line = |p: &Point2| p.is_finite() && l.contains_param(l.project_unbounded(*p));
    let x = l.origin.x;
    let p = Point2::new(x, f(x));
    Some(p).filter(|p| x >= from && x <= to && on_line(p)).into_iter().collect()
}

/// Sammenligningene i en ulikhet, skrevet som randlikningene.
fn borders(expr: &Expr, out: &mut Vec<Expr>) {
    if let Expr::Relation { lhs, rhs, .. } = expr {
        out.push(Expr::binary(BinaryOp::Sub, (**lhs).clone(), (**rhs).clone()));
    } else {
        for child in expr.children() {
            borders(child, out);
        }
    }
}

/// Polylinjene som tegner et samplet objekt i utsnittet. Når en utregning når taket for dybde
/// eller kall, stopper samplingen, og objektet tegnes ikke: en halv graf ville sett ut som om
/// resten var udefinert.
pub(crate) fn curves(state: &State, id: ObjectId, view: &Viewport) -> Vec<Vec<(f64, f64)>> {
    let Some(object) = state.objects.get(&id).filter(|o| o.value.is_defined()) else {
        return Vec::new();
    };
    // Parametrisert, ikke sporet i et rutenett.
    if let GeoValue::Conic(c) = &object.value {
        return c.polylines(view);
    }
    let env = GeoEnv::stopping(state);
    let lines = sampled_curves(state, object, &env, view);
    if env.limit_reached() { Vec::new() } else { lines }
}

fn sampled_curves(
    state: &State,
    object: &GeoObject,
    env: &GeoEnv<'_>,
    view: &Viewport,
) -> Vec<Vec<(f64, f64)>> {
    if let Some((body, var)) = body(object) {
        let range = (view.ymin, view.ymax);
        let g = Graph::Body { body, var, domain: bounds_of(object) };
        // Grafen tegnes bare over definisjonsmengden.
        let Some((from, to)) = within_domain(&g, env, view.xmin, view.xmax) else {
            return Vec::new();
        };
        let width = view.px_width * (to - from) / (view.xmax - view.xmin);
        return sample_function(body, var, env, from, to, width.max(2.0), range);
    }
    if let Some((var, pieces)) = piecewise(object) {
        return piece_curves(pieces, var, env, view);
    }
    let Some(expr) = object.effective_expr() else { return Vec::new() };
    let resolution = (view.px_width / IMPLICIT_CELL_PX).clamp(100.0, 400.0) as usize;
    match (object.kind, &object.value) {
        (ObjectKind::Equation, _) => implicit_curve(expr, env, view, resolution),
        (ObjectKind::Inequality, _) => {
            let mut sides = Vec::new();
            borders(expr, &mut sides);
            sides.iter().flat_map(|s| implicit_curve(s, env, view, resolution)).collect()
        }
        (ObjectKind::Curve, _) if crate::ode::is_call(expr) => {
            crate::ode::curves(state, expr, view)
        }
        (ObjectKind::Curve, GeoValue::Curve { from, to }) => expression::curve_parts(expr)
            .map_or_else(Vec::new, |c| {
                sample_parametric(c.x, c.y, c.param, env, (*from, *to), view)
            }),
        _ => Vec::new(),
    }
}

/// Hver bit tegnes for seg på sitt eget intervall, så det ikke blir en strek over et sprang eller
/// et hull. Biter som ikke kan leses som et intervall, tegnes ikke.
fn piece_curves(
    pieces: &[Piece],
    var: &str,
    env: &GeoEnv<'_>,
    view: &Viewport,
) -> Vec<Vec<(f64, f64)>> {
    let mut out = Vec::new();
    for piece in pieces {
        let Some(span) = pieces::span(piece, var, env) else { continue };
        let (from, to) = (span.from.max(view.xmin), span.to.min(view.xmax));
        if from > to || span.is_empty() {
            continue;
        }
        let width = view.px_width * (to - from) / (view.xmax - view.xmin);
        out.extend(sample_function(
            &piece.value,
            var,
            env,
            from,
            to,
            width.max(2.0),
            (view.ymin, view.ymax),
        ));
    }
    out
}

/// Et endepunkt på grafen til en funksjon med definisjonsmengde eller delt forskrift.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GraphEnd {
    pub x: f64,
    pub y: f64,
    /// Funksjonen har verdien her (fylt ring); ellers nærmer grafen seg bare (åpen ring).
    pub closed: bool,
}

/// Endene av bitene som ligger i utsnittet, med verdien biten gir der. Der to biter møtes med
/// samme verdi (en sammenhengende overgang), tegnes verken ring eller prikk (brukerens valg
/// 2026-12-07). Funksjoner uten definisjonsmengde har ingen ender.
pub(crate) fn ends(state: &State, id: ObjectId, view: &Viewport) -> Vec<GraphEnd> {
    let Some(object) = state.objects.get(&id).filter(|o| o.value.is_defined()) else {
        return Vec::new();
    };
    let env = GeoEnv::new(state);
    let (var, pieces): (&str, &[Piece]) = match (piecewise(object), object.effective_expr()) {
        (Some(found), _) => found,
        (None, Some(Expr::Assign { params: Some(params), pieces, .. }))
            if object.kind == ObjectKind::Function && pieces.len() == 1 =>
        {
            match params.as_slice() {
                [var] => (var.as_str(), pieces.as_slice()),
                _ => return Vec::new(),
            }
        }
        _ => return Vec::new(),
    };
    let spans: Vec<Option<pieces::Span>> =
        pieces.iter().map(|p| pieces::span(p, var, &env)).collect();
    let value = |piece: &Piece, x: f64| value_of(&piece.value, var, &env, x);
    let mut out: Vec<GraphEnd> = Vec::new();
    for (i, piece) in pieces.iter().enumerate() {
        let Some(span) = spans[i].filter(|s| !s.is_empty()) else { continue };
        for (x, closed) in span.finite_ends() {
            let y = value(piece, x);
            if !y.is_finite() || x < view.xmin || x > view.xmax {
                continue;
            }
            // En åpen ende som en annen bit fyller, eller en lukket ende som en annen bit
            // starter fra, med samme verdi: sammenhengende overgang, ingen markering.
            let joined = pieces.iter().zip(&spans).enumerate().any(|(j, (other, s))| {
                let Some(s) = s.filter(|_| j != i) else { return false };
                let meets = if closed {
                    s.finite_ends().iter().any(|(e, _)| (e - x).abs() <= 1e-9 * x.abs().max(1.0))
                } else {
                    s.contains(x)
                };
                meets && (value(other, x) - y).abs() <= 1e-9 * y.abs().max(1.0)
            });
            let end = GraphEnd { x, y, closed };
            if !joined && !out.iter().any(|e| same_end(e, &end)) {
                out.push(end);
            }
        }
    }
    out
}

fn same_end(a: &GraphEnd, b: &GraphEnd) -> bool {
    a.closed == b.closed
        && (a.x - b.x).abs() <= 1e-9 * b.x.abs().max(1.0)
        && (a.y - b.y).abs() <= 1e-9 * b.y.abs().max(1.0)
}

/// Omtrentlig avstand fra `p` til et samplet objekt, når den er innenfor `tolerance`.
pub(crate) fn distance(state: &State, id: ObjectId, p: Point2, tolerance: f64) -> Option<f64> {
    let object = state.objects.get(&id).filter(|o| o.value.is_defined())?;
    let env = GeoEnv::new(state);
    let nearest = |points: &mut dyn Iterator<Item = Point2>| {
        let mut last: Option<Point2> = None;
        let mut best = f64::INFINITY;
        for q in points {
            if !q.is_finite() {
                last = None;
                continue;
            }
            let d = match last {
                Some(from) => geom::segment(from, q).distance(p),
                None => q.distance(p),
            };
            best = best.min(d);
            last = Some(q);
        }
        (best <= tolerance).then_some(best)
    };
    if let Some(g) = graph_of(object) {
        return nearest(&mut (0..=32).map(|i| {
            let x = p.x + tolerance * (f64::from(i) / 16.0 - 1.0);
            Point2::new(x, g.at(&env, x))
        }));
    }
    let expr = object.effective_expr()?;
    match (object.kind, &object.value) {
        (ObjectKind::Equation, _) => {
            let Expr::Equation { lhs, rhs } = expr else { return None };
            let difference = Expr::binary(BinaryOp::Sub, (**lhs).clone(), (**rhs).clone());
            let f = |x: f64, y: f64| {
                let with_x = BindVar { name: "x", value: x, parent: &env };
                let both = BindVar { name: "y", value: y, parent: &with_x };
                eval_f64(&difference, &both).unwrap_or(f64::NAN)
            };
            // Første ordens anslag: |F| / |∇F|.
            let h = tolerance * 1e-3;
            let gradient = ((f(p.x + h, p.y) - f(p.x - h, p.y)) / (2.0 * h))
                .hypot((f(p.x, p.y + h) - f(p.x, p.y - h)) / (2.0 * h));
            let d = f(p.x, p.y).abs() / gradient;
            (d <= tolerance).then_some(d)
        }
        (ObjectKind::Curve, _) if crate::ode::is_call(expr) => {
            crate::ode::distance(state, expr, p, tolerance)
        }
        (ObjectKind::Curve, GeoValue::Curve { from, to }) => {
            let c = expression::curve_parts(expr)?;
            nearest(&mut (0..=CURVE_PROBES).map(|i| {
                let t = from + (to - from) * f64::from(i) / f64::from(CURVE_PROBES);
                let at = BindVar { name: c.param, value: t, parent: &env };
                let value = |e: &Expr| eval_f64(e, &at).unwrap_or(f64::NAN);
                Point2::new(value(c.x), value(c.y))
            }))
        }
        _ => None,
    }
}

/// Definisjoner som gir et punkt på en graf, og nummeret de har.
pub(crate) fn graph_point(
    def: &Definition,
) -> Option<(std::mem::Discriminant<Definition>, ObjectId)> {
    match def {
        Definition::Root { object, .. }
        | Definition::Extremum { object, .. }
        | Definition::YIntercept { object } => Some((std::mem::discriminant(def), *object)),
        Definition::GraphIntersection { a, .. } => Some((std::mem::discriminant(def), *a)),
        _ => None,
    }
}

impl crate::Construction {
    /// Et endelig punkt nær midten av utsnittet for grafer uten kjente særpunkter.
    pub fn graph_anchor(&self, id: ObjectId, left: f64, right: f64) -> Option<(f64, f64)> {
        let graph = graph(&self.state, id)?;
        let env = GeoEnv::new(&self.state);
        std::iter::once(16).chain((1..=16).flat_map(|i| [16 - i, 16 + i])).find_map(|i| {
            let x = left + (right - left) * f64::from(i) / 32.;
            let y = graph.at(&env, x);
            y.is_finite().then_some((x, y))
        })
    }
}

#[cfg(test)]
mod tests {
    use crate::Construction;

    #[test]
    fn points_sharing_a_search_follow_the_graph() {
        let mut c = Construction::new();
        for text in ["a = 1", "f(x) = x^2 - a", "N = Nullpunkt(f)"] {
            let expr = c.parse(text).expect("tolkes");
            c.input(expr).expect("legges inn");
        }
        let a = c.find("a").expect("a");
        let roots = |c: &Construction| -> Vec<f64> {
            let mut x: Vec<f64> =
                c.objects().filter_map(|o| o.value.as_point().map(|p| p.x)).collect();
            x.sort_by(f64::total_cmp);
            x
        };
        assert_eq!(roots(&c).len(), 2);
        // Innenfor gliderens grenser.
        for value in [4.0, 5.0] {
            c.set_number(a, value).expect("glider");
            let found = roots(&c);
            assert!((found[0] + value.sqrt()).abs() < 1e-6, "{found:?}");
            assert!((found[1] - value.sqrt()).abs() < 1e-6, "{found:?}");
        }
    }
}
