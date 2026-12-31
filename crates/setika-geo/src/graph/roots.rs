//! Nullpunkter og topp- og bunnpunkter med eksakt løsning først, og kontroll av knekkpunkter.

use super::answer::{Answer, shared};
use super::features::{intersection_answer, intersections};
use super::line::line_in_x;
use super::source::{Graph, body, graph, is_graph, is_implicit, piecewise};
use crate::construction::{GeoObject, State};
use crate::expression::GeoEnv;
use crate::geom::Point2;
use crate::search;
use crate::{Definition, ObjectId, ObjectKind, Turn};
use setika_cas::{PointKind, Wanted};
use setika_expr::{BinaryOp, Expr, Piece, is_builtin_function, pieces};

/// Intervallet et søk er begrenset til: `None` for hele tallinja.
pub(super) fn interval(from: f64, to: f64) -> Option<(f64, f64)> {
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
        (Kind::Extrema(turn), &[object]) => extremum_points(state, object, turn, from, to).len(),
        (Kind::Intersections, &[a, b]) => {
            let (a, b) = graph_first(state, a, b);
            intersections(state, a, b, from, to).len()
        }
        _ => 0,
    };
    (0..found).filter_map(|index| definition(state, kind, ids, index, (from, to))).collect()
}

/// Kurven det søkes langs, først: grafen, eller det rette objektet når den andre er en implisitt
/// kurve.
pub(crate) fn graph_first(state: &State, a: ObjectId, b: ObjectId) -> (ObjectId, ObjectId) {
    let is = |id: ObjectId, test: fn(&GeoObject) -> bool| {
        state.objects.get(&id).is_some_and(|o| test(o))
    };
    if is(a, is_graph) || is(b, is_implicit) { (a, b) } else { (b, a) }
}

/// Har motoren vist at differansen mellom grafene `a` og `b` er null overalt eller på en strekning? Det kan gjelde bare
/// én gren, eller bare der begge er definert (`x` og `x²/x`); se [`coincide`] for hele grafen.
pub(crate) fn overlap(state: &State, a: ObjectId, b: ObjectId) -> bool {
    let (a, b) = graph_first(state, a, b);
    let (from, to) = search::WHOLE_LINE;
    let found = intersection_answer(state, a, b, from, to);
    found.everywhere || found.stretch.is_some()
}

/// Strekningen der grafen `id` er null, når motoren har vist at den finnes (`g(x) := 0, 0 <= x <= 1`).
pub(crate) fn zero_stretch(state: &State, id: ObjectId) -> Option<(f64, f64)> {
    let (from, to) = search::WHOLE_LINE;
    roots(state, id, from, to).stretch
}

/// Er grafene `a` og `b` bevist like, med samme definisjonsmengde (runde 2)? Begge må være én
/// forskrift uten vilkår, bevist definert for alle `x`, og motoren må ha vist at differansen er
/// null overalt. Er noe av dette usikkert, er svaret `false`.
pub(crate) fn coincide(state: &State, a: ObjectId, b: ObjectId) -> bool {
    let everywhere =
        |id| plain_body(state, id).is_some_and(|e| setika_cas::defined_everywhere(&e, "x"));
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
    // Utvidelsen setter inn forskriftene og mister vilkårene, så en funksjon som kaller en annen
    // med definisjonsmengde (`f(x) := h(x)`), ville sett ut som om den var definert overalt (E34 (6)).
    if calls_restricted(state, body, 0) {
        return None;
    }
    let lookup = crate::symbolic::StateLookup(state);
    let expanded = rename(&crate::symbolic::expand(body, &lookup).ok()?, var, "x");
    let foreign = |e: &Expr| matches!(e, Expr::Call { name, .. } if !is_builtin_function(name));
    let plain = expanded.free_symbols().iter().all(|s| s == "x") && !contains(&expanded, &foreign);
    plain.then_some(expanded)
}

/// Kaller `expr` en egen funksjon som har vilkår eller definisjonsmengde, direkte eller gjennom
/// andre egne funksjoner? Usikkert (for dypt eller ukjent navn) regnes som ja.
fn calls_restricted(state: &State, expr: &Expr, depth: usize) -> bool {
    let restricted = |e: &Expr| match e {
        Expr::Call { name, .. } if !is_builtin_function(name) => {
            let Ok(object) = state.by_name(name) else { return true };
            match object.effective_expr() {
                Some(Expr::Assign { pieces, .. }) => {
                    depth >= 8
                        || pieces.iter().any(|p| {
                            p.condition.is_some() || calls_restricted(state, &p.value, depth + 1)
                        })
                }
                _ => false,
            }
        }
        _ => false,
    };
    contains(expr, &restricted)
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
        (Kind::Extrema(turn), &[object]) => Definition::Extremum { object, turn, index, from, to },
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
        Graph::Straight { slope, intercept } => line_in_x(state, object, slope, intercept).0,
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
pub(super) struct Branch {
    pub(super) value: Expr,
    pub(super) condition: Option<Expr>,
}

/// Grenene til grafen som verdi i `x`: bitene av en delt forskrift, ellers `f(x)`.
pub(super) fn branches(state: &State, id: ObjectId) -> Vec<Branch> {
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

/// Definisjonsmengden brukeren ga en funksjon med én forskrift, i `x`. `f(x)` i en gren fra
/// [`branches`] har den med for motoren, men ikke når forskriften settes inn.
pub(super) fn own_domain(object: &GeoObject) -> Option<Expr> {
    let Expr::Assign { params: Some(params), pieces, .. } = object.effective_expr()? else {
        return None;
    };
    match (params.as_slice(), pieces.as_slice()) {
        ([var], [Piece { condition: Some(domain), .. }]) => Some(rename(domain, var, "x")),
        _ => None,
    }
}

/// Forskjellen mellom to grener som spørring: med betingelsene som definisjonsmengde når det er noen.
pub(super) fn difference(a: &Branch, b: &Branch) -> Expr {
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
    shared(&state.notes, (0, id, None, from.to_bits(), to.to_bits()), || {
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

/// Punktene av typen `turn` på grafen i `[from, to]`, eller på hele tallinja.
pub(crate) fn extremum_points(
    state: &State,
    id: ObjectId,
    turn: Turn,
    from: f64,
    to: f64,
) -> Vec<Point2> {
    turning(state, id, turn, from, to).points
}

/// Punktene av typen `turn`, stigende etter `x` (D382). Topp- og bunnpunktene er de av
/// [`extrema`] med den typen, så skjøtene i en delt funksjon og familiene følger med; terrasse- og
/// vendepunktene har hvert sitt søk.
pub(crate) fn turning(state: &State, id: ObjectId, turn: Turn, from: f64, to: f64) -> Answer {
    let only = |kind: PointKind| {
        let mut all = extrema(state, id, from, to);
        let (points, kinds) =
            all.points.into_iter().zip(all.kinds).filter(|(_, k)| *k == Some(kind)).unzip();
        all.points = points;
        all.kinds = kinds;
        all
    };
    match turn {
        Turn::Extremum => extrema(state, id, from, to),
        Turn::Maximum => only(PointKind::Maximum),
        Turn::Minimum => only(PointKind::Minimum),
        Turn::Terrace => searched(state, id, (2, Wanted::Terraces), from, to),
        Turn::Inflection => searched(state, id, (3, Wanted::Inflections), from, to),
    }
}

/// Terrasse- eller vendepunktene: motorens svar for hver bit av grafen. `slot` skiller søket fra
/// de andre i delingen ([`shared`]).
fn searched(
    state: &State,
    id: ObjectId,
    (slot, wanted): (u8, Wanted),
    from: f64,
    to: f64,
) -> Answer {
    shared(&state.notes, (slot, id, None, from.to_bits(), to.to_bits()), || {
        if !matches!(graph(state, id), Some(Graph::Body { .. } | Graph::Piecewise { .. })) {
            return Answer::of(Vec::new());
        }
        let found = targets(state, id).into_iter().map(|target| {
            search::points(state, wanted, target, interval(from, to))
                .map_or_else(Answer::of_none, |found| Answer::from_engine(&found, |p| p.y))
        });
        // Skjøtene avgjøres for hele funksjonen (`symbolic::piecewise::seam_points`), som i CAS.
        // Kan en skjøt ikke avgjøres, er det ingen punkter: CAS-raden gir feilen.
        let seams = match whole(state, id) {
            Some(target) => match search::seams(state, wanted, target, interval(from, to)) {
                Some(found) => Some(Answer::from_engine(&found, |p| p.y)),
                None => return Answer::of_none(),
            },
            None => None,
        };
        Answer::together(found.chain(seams))
    })
}

/// Hele den delte forskriften som én spørring, for skjøtene: ved navn, så glidernes verdier
/// settes inn slik CAS-raden gjør.
fn whole(state: &State, id: ObjectId) -> Option<Expr> {
    let object = state.objects.get(&id)?;
    piecewise(object)?;
    Some(Expr::symbol(object.name.clone()))
}

/// Topp- og bunnpunktene, med typen til hvert.
pub(crate) fn extrema(state: &State, id: ObjectId, from: f64, to: f64) -> Answer {
    shared(&state.notes, (1, id, None, from.to_bits(), to.to_bits()), || {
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
            // Skjøtene avgjøres for hele funksjonen (`symbolic::piecewise::seam_extrema`), som i
            // CAS; bare grenser motoren ikke kan lese, sjekkes med verdiene.
            Some(Graph::Piecewise { var, pieces }) => {
                let range = interval(from, to);
                match whole(state, id)
                    .and_then(|target| search::seams(state, Wanted::Extrema, target, range))
                {
                    Some(seams) => Answer::together([answer, Answer::from_engine(&seams, |p| p.y)]),
                    None => knots_rechecked(state, var, pieces, answer, range),
                }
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

/// Er `x` et topp- eller bunnpunkt for `f`, sett fra verdiene tett ved? Avstanden øker bare mens
/// ingen av sidene kan skilles fra midten (`1 + x^4` rundes til 1 tett ved 0): et punkt lenger unna
/// kan ligge på andre siden av en topp eller bunn, særlig langt fra origo (#205).
pub(crate) fn knot_kind(f: &dyn Fn(f64) -> f64, x: f64) -> Option<PointKind> {
    let size = x.abs().max(1.0);
    let middle = f(x);
    if !middle.is_finite() {
        return None;
    }
    // Avrundingen i `f` (`x^2 - 2·10^5·x + 10^10`), målt i flyttallene nærmest `x`.
    let grain = 4.0 * f64::EPSILON * size;
    let noise = [-7.0, -5.0, -3.0, -2.0, -1.0, 1.0, 2.0, 3.0, 5.0, 7.0]
        .iter()
        .map(|k| (f(x + k * grain) - middle).abs())
        .filter(|v| v.is_finite() && *v < 1e-6 * middle.abs().max(1.0))
        .fold(16.0 * f64::EPSILON * middle.abs(), f64::max);
    let tolerance = 4.0 * noise;
    for step in [1e-8, 1e-7, 1e-6, 1e-5, 1e-4, 1e-3].map(|h| h * size) {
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
