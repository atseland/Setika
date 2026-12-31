//! Skjæringer mellom grafer, sirkler og kjeglesnitt: eksakte krysninger og det numeriske søket.

use super::answer::Answer;
use super::implicit;
use super::line::{
    exact_line, line_coefficients, line_in_x, solved, touches_settled, written_line,
};
use super::moved;
use super::roots::{Branch, branches, difference, interval, own_domain};
use super::source::{bounds_of, graph, is_implicit, piecewise};
use crate::alongside::{End, Reach, Shared, overlap, slack};
use crate::construction::{GeoObject, State, on_line};
use crate::expression::{GeoEnv, Related};
use crate::geom::{self, Linear, Point2};
use crate::search;
use crate::space::exact::{is_zero, worked_out, written};
use crate::{ArcValue, Definition, GeoValue, ObjectId, ShapeDef};
use setika_cas::Wanted;
use setika_expr::domain::{self, Bound, Bounds};
use setika_expr::pieces::Span;
use setika_expr::{BinaryOp, Expr, Piece, UnaryOp, eval_f64};
use setika_num::roots_in_checked;

/// Nullpunktene til `f` i `[from, to]` med det numeriske søket, for kurver motoren ikke eier
/// (sirkler og kjeglesnitt).
fn numeric_zeros(f: &dyn Fn(f64) -> f64, from: f64, to: f64) -> (Vec<f64>, bool) {
    let found = roots_in_checked(f, from, to, &|_| false);
    (found.points, !found.complete)
}

pub(super) fn find_intersections(
    state: &State,
    a: ObjectId,
    b: ObjectId,
    from: f64,
    to: f64,
) -> Answer {
    let Some(other) = state.objects.get(&b) else { return Answer::of(Vec::new()) };
    if is_implicit(other) {
        return implicit_crossings(state, a, other, (from, to));
    }
    let Some(g) = graph(state, a) else { return Answer::of(Vec::new()) };
    let env = GeoEnv::new(state);
    let f = |x: f64| g.at(&env, x);
    let on_graph = |xs: Vec<f64>| {
        xs.into_iter().map(|x| Point2::new(x, f(x))).filter(|p| p.is_finite()).collect::<Vec<_>>()
    };
    if let Some(l) = other.value.as_linear() {
        let (line, exact) = match l.dir.unit() {
            Some(unit) if unit.x.abs() > geom::EPS => {
                let slope = unit.y / unit.x;
                line_in_x(state, other, slope, l.origin.y - slope * l.origin.x)
            }
            // En bratt linje er ikke loddrett når den er skrevet `y = 10^11*x` (#178). En loddrett
            // linje møter grafen i høyst ett punkt, uansett intervall.
            _ => match written_line(state, other) {
                Some(line) => (Some(line), true),
                // Ett punkt, ikke en kurve: `1/(1/x)` har ingen verdi i 0.
                None => {
                    let env = GeoEnv::strict(state);
                    let x = l.origin.x;
                    let p = Point2::new(x, g.at(&env, x));
                    let own = branches(state, a);
                    let heights: Vec<_> =
                        own.iter().filter_map(|b| with_names(state, &b.value)).collect();
                    let height = heights.first().filter(|_| own.len() == 1);
                    let on_line = p.is_finite() && beside_graph(state, (other, l), height, p);
                    let found = (x >= from && x <= to && on_line).then_some(p);
                    return Answer::of(found.into_iter().collect());
                }
            },
        };
        let Some(line) = line else { return Answer::of_none() };
        let line = Branch { value: line, condition: None };
        let own = branches(state, a);
        if own.is_empty() {
            return Answer::of_none();
        }
        let targets: Vec<_> = own.iter().map(|branch| difference(branch, &line)).collect();
        // Punktet på linjen: like ved en grense kan `f` være en annen bit.
        let y = |x: f64| {
            let on = l.at((x - l.origin.x) / l.dir.x).y;
            let own = f(x);
            if (own - on).abs() <= slack([[x, on].as_slice()]) { own } else { on }
        };
        let segment = x_reach(crate::construction::reach(state, other, l), 0);
        let bounded = segment.ends.iter().any(Option::is_some);
        // Møtes de uendelig mange steder (`sin(x) = 0`), eller må det letes, er utsnittet det
        // linjestykket dekker: der er det endelig mange, også utenfor det som vises. Like langt på
        // hver side ses også et stykke de har felles, når linjestykket bare når inn på starten av det.
        let across = match &segment.ends {
            [Some(p), Some(q)] => {
                let (low, high) = (p.at[0].min(q.at[0]), p.at[0].max(q.at[0]));
                let beside = (high - low).max(slack([[low, high].as_slice()]));
                Some((low - beside, high + beside))
            }
            _ => None,
        };
        let scratch;
        let within = match across {
            Some(_) => {
                scratch = State { view: across, ..state.draft() };
                &scratch
            }
            None => state,
        };
        let spans = branch_reaches(state, a);
        let object = state.objects.get(&a);
        let mut found = Answer::together(own.iter().zip(&targets).zip(spans).map(
            |((branch, target), span)| {
                let height = with_names(state, &branch.value);
                let on_line = |p: &Point2| beside_graph(state, (other, l), height.as_ref(), *p);
                let search = |from, to| {
                    let found = crossings(within, vec![target.clone()], from, to, &f);
                    // Finner søket ingenting, er det ikke vist at de ikke møtes.
                    let whole = across.is_some() && !found.points.is_empty();
                    Answer { searched: found.searched.filter(|_| !whole), ..found }
                        .filtered(on_line)
                };
                let found = search(from, to);
                match span {
                    Some(span) if found.everywhere => {
                        where_all_are_defined(found, &[&span, &segment], (from, to), &y)
                    }
                    _ if bounded && found.stretch.is_some() => {
                        let own = Branch {
                            value: branch.value.clone(),
                            condition: branch.condition.clone().or_else(|| own_domain(object?)),
                        };
                        let probed = difference(&own, &line);
                        along_segment(state, &probed, &segment, (from, to), &y, search)
                    }
                    _ => found,
                }
            },
        ));
        if !exact {
            found = touches_settled(state, found, targets, interval(from, to), &f);
        }
        return found.filtered(|p| p.is_finite() && l.contains_param(l.project_unbounded(*p)));
    }
    // Sirkler og kjeglesnitt er geometri, og avgrenser søket selv; motoren eier dem ikke.
    // Under en bevegelse gjøres bare det numeriske søket: det symbolske kan ta hundrevis av
    // millisekunder per steg (L3-C-4). Punktene merkes ventende og regnes eksakt ved slipp.
    let coarse = state.deferred.active.is_some();
    let bounded = |lo: f64, hi: f64| {
        let (lo, hi) = (from.max(lo), to.min(hi));
        if lo > hi { None } else { Some((lo, hi)) }
    };
    // En bue møter grafen der sirkelen dens gjør det, når punktet ligger på buen (#251).
    let arc = match other.value {
        GeoValue::Arc(arc) => Some(arc),
        _ => None,
    };
    let round = other.value.as_circle().or_else(|| arc.map(|arc| (arc.center, arc.radius)));
    if let Some((c, r)) = round {
        let on_arc = |found: Answer| match arc {
            Some(arc) => on_arc(found, &arc, &f, bounded(c.x - r, c.x + r)),
            None => found,
        };
        let difference = |x: f64| (x - c.x).powi(2) + (f(x) - c.y).powi(2) - r * r;
        let Some((lo, hi)) = bounded(c.x - r, c.x + r) else { return Answer::of(Vec::new()) };
        let (xs, incomplete) = numeric_zeros(&difference, lo, hi);
        let numeric = Answer { incomplete, approximate: true, ..Answer::of(on_graph(xs)) };
        if coarse {
            return on_arc(Answer { coarse, ..numeric });
        }
        let corners = three_points(state, other);
        let r2 = radius_squared(state, other, r);
        let equation = |value| match corners {
            Some(corners) => three_point_equation(literals(corners)?, value),
            None => circle_equation(c, r2.clone()?, value),
        };
        if let Some(e) = written_when_rounded(state, b, equation(Expr::symbol("y")))
            && let Some(found) =
                exact_crossings(state, a, from, to, &f, |value| Some(replace_y(&e, &value)))
            && !found.incomplete
        {
            return on_arc(found);
        }
        let exact = exact_crossings(state, a, from, to, &f, equation);
        let known = exact.as_ref().map(|found| found.points.len());
        let merged = numeric_beside_exact(exact, numeric);
        // Fant bare det numeriske søket et punkt, kan det være støy: grafen går like utenfor
        // sirkelen (#219). Da avgjør likningen slik den er skrevet, når motoren løser den helt.
        if known.is_some_and(|n| merged.points.len() > n)
            && let Some(e) = exact_equation(state, b)
            && let Some(found) =
                exact_crossings(state, a, from, to, &f, |value| Some(replace_y(&e, &value)))
            && !found.incomplete
        {
            return on_arc(found);
        }
        return on_arc(merged);
    }
    if let GeoValue::Locus(lines) = &other.value {
        let points = crate::polyline::with_function(lines, &f, from, to);
        return Answer { approximate: true, ..Answer::of(points) };
    }
    if let GeoValue::Conic(c) = &other.value {
        let at = |x: f64| crate::conic::value_at(&c.q, Point2::new(x, f(x)));
        // Uten valgt intervall letes det i utsnittet; uten utsnitt er det ikke noe sted å lete.
        let area = if search::is_whole(from, to) { state.view } else { Some((from, to)) };
        let exact = (!coarse).then(|| conic_crossings(state, a, from, to, &f, other, c));
        let (exact, sure) = exact.unwrap_or((None, false));
        // Et fullstendig svar fra den eksakte likningen trenger ikke det numeriske søket; det
        // kan bare finne de samme punktene (og tar lang tid langs en asymptote, der likningen er
        // nesten konstant).
        if sure && let Some(found) = exact.as_ref().filter(|e| !e.incomplete) {
            return found.clone();
        }
        // Fra likningen i flyttall står bare punkter støyen ikke kan ha laget.
        let checked = |found: Answer| {
            if sure { found } else { found.filtered(|p| beyond_noise(&c.q, &f, *p)) }
        };
        let Some((lo, hi)) = area else {
            return Answer { coarse, ..checked(numeric_beside_exact(exact, Answer::of_none())) };
        };
        let (xs, incomplete) = numeric_zeros(&at, lo, hi);
        let searched = search::is_whole(from, to).then_some((lo, hi));
        let numeric =
            Answer { incomplete, approximate: true, searched, ..Answer::of(on_graph(xs)) };
        return Answer { coarse, ..checked(numeric_beside_exact(exact, numeric)) };
    }
    let (first, second) = (branches(state, a), branches(state, b));
    if first.is_empty() || second.is_empty() || graph(state, b).is_none() {
        return Answer::of(Vec::new());
    }
    let (spans_a, spans_b) = (branch_reaches(state, a), branch_reaches(state, b));
    let pairs = first.iter().zip(spans_a).flat_map(|(x, sx)| {
        second.iter().zip(spans_b.clone()).map(move |(y, sy)| (difference(x, y), sx.clone(), sy))
    });
    Answer::together(pairs.map(|(target, sx, sy)| {
        let found = crossings(state, vec![target], from, to, &f);
        match (sx, sy) {
            (Some(sx), Some(sy)) if found.everywhere => {
                where_all_are_defined(found, &[&sx, &sy], (from, to), &f)
            }
            _ => found,
        }
    }))
}

/// Ligger `p` på linjen, linjestykket eller strålen når grafen har høyden `height` der ([`on_line`])?
fn beside_graph(
    state: &State,
    (object, line): (&GeoObject, Linear),
    height: Option<&Expr>,
    p: Point2,
) -> bool {
    on_line(state, object, line, p, |[x, y]| {
        Some(Expr::binary(BinaryOp::Sub, replace_symbol(height?, "x", x), y.clone()))
    })
}

/// `x` en gren eller et linjestykke finnes for. `y` for det som letes etter langs en loddrett linje.
type Across = Reach<ObjectId>;

/// Koordinat nr. `axis` av det linjen, linjestykket eller strålen dekker.
fn x_reach(line: Across, axis: usize) -> Across {
    let one = |end: End<ObjectId>| End {
        at: vec![end.at[axis]],
        key: None,
        exact: end.exact.and_then(|e| e.get(axis).cloned()).map(|e| vec![e]),
        open: end.open,
    };
    Reach { dir: vec![line.dir[axis]], ends: line.ends.map(|end| end.map(one)) }
}

/// Søkeområdet. Et tall med få sifre er det eleven skrev.
fn searched((from, to): (f64, f64)) -> Across {
    let end = |v: f64| {
        let exact = short(v).then(|| crate::construction::literal(v).ok()).flatten();
        v.is_finite().then(|| End {
            at: vec![v],
            key: None,
            exact: exact.map(|e| vec![e]),
            open: false,
        })
    };
    Reach { dir: vec![1.0], ends: [end(from), end(to)] }
}

/// Motoren viste at differansen er null overalt, men det gjelder bare der alt i `spans` finnes: begge
/// grenene er definert (E34 (6)), eller grenen er det og linjestykket ligger der (#280). Møtes de ikke,
/// er det ingen skjæring; møtes de i ett punkt, er det punktet skjæringen. Ellers faller de sammen på
/// en strekning. Avgjort med grensene slik de er skrevet (#281).
fn where_all_are_defined(
    found: Answer,
    spans: &[&Across],
    range: (f64, f64),
    y: &dyn Fn(f64) -> f64,
) -> Answer {
    let range = searched(range);
    let all: Vec<&Across> = spans.iter().copied().chain([&range]).collect();
    match overlap(&all, || Related::Yes) {
        Some(Shared::Stretch) | None => found,
        Some(Shared::Nothing) => Answer::of(Vec::new()),
        Some(Shared::Point(end)) => {
            let p = Point2::new(end.at[0], y(end.at[0]));
            Answer::of(Some(p).filter(|p| p.is_finite()).into_iter().collect())
        }
        Some(Shared::Unknown) => Answer::of_none(),
    }
}

/// Svaret der kurven følger linjen et stykke (`abs(x)` og `y = x`), begrenset til linjestykket eller
/// strålen `segment` (#280). `difference` er kurven minus linjen, og `search` leter i et annet intervall.
///
/// Hvor stykket slutter er bare kjent som flyttall. Slutter linjestykket like ved, avgjør
/// differansen i enden slik den er skrevet, og like innenfor den, om de har et stykke, bare enden eller
/// ingenting felles (#281).
fn along_segment(
    state: &State,
    difference: &Expr,
    segment: &Across,
    range: (f64, f64),
    y: &dyn Fn(f64) -> f64,
    search: impl Fn(f64, f64) -> Answer,
) -> Answer {
    let difference = with_names(state, difference);
    let turned = segment.dir[0] < 0.0;
    let [first, last] = &segment.ends;
    let (first, last) = if turned { (last, first) } else { (first, last) };
    let place = |end: &Option<End<ObjectId>>, open: f64| end.as_ref().map_or(open, |e| e.at[0]);
    let (from, to) = (place(first, f64::NEG_INFINITY), place(last, f64::INFINITY));
    let near = slack([[from, to].map(|x| if x.is_finite() { x } else { 0.0 }).as_slice()]);
    // Litt videre enn flyttallene, så et knekkpunkt i enden (`1/3`) er med.
    let (low, high) = ((from - near).max(range.0), (to + near).min(range.1));
    if low > high {
        return Answer::of(Vec::new());
    }
    let mut found = search(low, high);
    let stretch = found.stretch.take();
    let along = found.everywhere || stretch.is_some_and(|(a, b)| b.min(to) - a.max(from) > near);
    let inside_ends = |x: f64| (from..=to).contains(&x);
    let mut ends = Vec::new();
    let mut shared = along;
    for (end, inward) in [(first, 1), (last, -1)] {
        let Some(end) = end else { continue };
        let x = end.at[0];
        if x < range.0 || x > range.1 {
            continue;
        }
        let beside = |p: f64| (p - x).abs() <= near;
        let exact = end.exact.as_ref().and_then(|e| e.first());
        let at = exact.and_then(|x| vanishes(difference.as_ref()?, x));
        let inside = exact.and_then(|x| vanishes(difference.as_ref()?, &just_inside(x, inward)));
        match (at, inside) {
            (Some(true), Some(true)) => {
                found = found.filtered(|p| !beside(p.x));
                shared = true;
            }
            (Some(true), Some(false)) => {
                found = found.filtered(|p| !beside(p.x));
                ends.push(Point2::new(x, y(x)));
            }
            (Some(false), _) => found = found.filtered(|p| !beside(p.x) || inside_ends(p.x)),
            // Bare et stykke som slutter her, er uavklart; et punkt har søket funnet selv.
            _ if !along && stretch.is_some_and(|(a, b)| beside(a) || beside(b)) => {
                found = found.filtered(|p| !beside(p.x));
                found.incomplete = true;
            }
            _ => found = found.filtered(|p| !beside(p.x) || inside_ends(p.x)),
        }
    }
    if shared {
        found.stretch = Some(stretch.unwrap_or((from, to)));
    }
    ends.retain(|p| p.is_finite());
    Answer::together([found, Answer::of(ends)])
}

/// Differansen med funksjonene og tallene den bruker, satt inn. `None` når noen er målt i figuren.
fn with_names(state: &State, difference: &Expr) -> Option<Expr> {
    match difference {
        Expr::Assign { name, params, pieces } => {
            let one = |p: &Piece| {
                let condition = match &p.condition {
                    Some(c) => Some(written(state, c)?),
                    None => None,
                };
                Some(Piece { value: written(state, &p.value)?, condition })
            };
            let pieces = pieces.iter().map(one).collect::<Option<_>>()?;
            Some(Expr::Assign { name: name.clone(), params: params.clone(), pieces })
        }
        value => written(state, value),
    }
}

/// Er differansen null i `x`, med tallene slik de er skrevet? Utenfor definisjonsmengden er den ikke
/// det. `None` når det ikke kan avgjøres.
fn vanishes(difference: &Expr, x: &Expr) -> Option<bool> {
    let at = |e: &Expr| replace_symbol(e, "x", x);
    match difference {
        Expr::Assign { pieces, .. } => {
            let [Piece { value, condition: Some(condition) }] = pieces.as_slice() else {
                return None;
            };
            Some(setika_cas::decide(&at(condition))? && is_zero(&at(value))?)
        }
        value => is_zero(&at(value)),
    }
}

/// `x` flyttet så lite til siden at ingen skrevet grense ligger imellom.
fn just_inside(x: &Expr, side: i64) -> Expr {
    let step = Expr::binary(BinaryOp::Pow, Expr::int(10), Expr::int(-60));
    let op = if side > 0 { BinaryOp::Add } else { BinaryOp::Sub };
    Expr::binary(op, x.clone(), step)
}

/// Hvor mange steder grafen prøves for å finne ut hvor den følger buen, mellom stedene der den kan
/// begynne eller slutte.
const ARC_PROBES: u32 = 64;

/// Svaret for hele sirkelen begrenset til buen (#251). Følger grafen sirkelen på en strekning, er det
/// bare delen av den på buen som er felles, og en ende på buen kan være det eneste punktet.
/// `reach` er de `x` der sirkelen og søket finnes.
fn on_arc(
    found: Answer,
    arc: &ArcValue,
    f: &dyn Fn(f64) -> f64,
    reach: Option<(f64, f64)>,
) -> Answer {
    let along = match (found.everywhere, found.stretch, reach) {
        (true, _, Some(whole)) => Some(whole),
        (_, Some((a, b)), Some((lo, hi))) => Some((a.max(lo), b.min(hi))),
        _ => None,
    };
    let mut found = found.filtered(|p| arc.spans(*p));
    let Some((lo, hi)) = along else { return found };
    (found.everywhere, found.stretch) = (false, None);
    let mut stops: Vec<f64> = (0..=ARC_PROBES)
        .map(|i| lo + (hi - lo) * f64::from(i) / f64::from(ARC_PROBES))
        .chain([arc.at(0.0).x, arc.at(1.0).x].map(|x| x.clamp(lo, hi)))
        .collect();
    stops.sort_by(f64::total_cmp);
    stops.dedup();
    let near = 1e-7 * (1.0 + arc.radius);
    let shared = |x: f64| {
        let p = Point2::new(x, f(x));
        let on_circle = (p.distance(arc.center) - arc.radius).abs() <= near;
        (p.is_finite() && on_circle && arc.spans(p)).then_some(p)
    };
    let mut covered: Vec<(f64, f64)> = Vec::new();
    for pair in stops.windows(2) {
        if shared(pair[0].midpoint(pair[1])).is_none() {
            continue;
        }
        match covered.last_mut() {
            Some((_, end)) if end.total_cmp(&pair[0]).is_eq() => *end = pair[1],
            _ => covered.push((pair[0], pair[1])),
        }
    }
    let inside = |x: f64| covered.iter().any(|(a, b)| (*a..=*b).contains(&x));
    let mut points: Vec<Point2> = found.points.iter().copied().filter(|p| !inside(p.x)).collect();
    for p in stops.iter().filter(|x| !inside(**x)).filter_map(|x| shared(*x)) {
        if points.iter().all(|q| q.distance(p) > near) {
            points.push(p);
        }
    }
    points.sort_by(|p, q| p.x.total_cmp(&q.x));
    found.kinds = vec![None; points.len()];
    found.points = points;
    found.stretch = covered.first().copied();
    found
}

/// Skjæringene mellom den implisitte kurven og en graf, en linje, et linjestykke eller en stråle
/// (#239). Kurven det søkes langs, settes inn i likningen, så motoren løser den i én ukjent: `x`,
/// eller `y` langs en loddrett linje. Den finner alle punktene, eller sier at svaret er et søk.
fn implicit_crossings(
    state: &State,
    a: ObjectId,
    curve: &GeoObject,
    (from, to): (f64, f64),
) -> Answer {
    let (Some(e), Some(object)) = (implicit::difference(curve), state.objects.get(&a)) else {
        return Answer::of(Vec::new());
    };
    let Some(l) = object.value.as_linear() else {
        let Some(g) = graph(state, a) else { return Answer::of(Vec::new()) };
        let env = GeoEnv::new(state);
        let f = |x: f64| g.at(&env, x);
        let put_in = |value| Some(replace_y(&e, &value));
        return exact_crossings(state, a, from, to, &f, put_in).unwrap_or_else(Answer::of_none);
    };
    let Some(unit) = l.dir.unit() else { return Answer::of(Vec::new()) };
    let written = with_names(state, &e);
    let on_line = |p: &Point2| {
        let along =
            |[x, y]: &[Expr; 2]| Some(replace_y(&replace_symbol(written.as_ref()?, "x", x), y));
        p.is_finite() && on_line(state, object, l, *p, along)
    };
    if unit.x.abs() > geom::EPS {
        let slope = unit.y / unit.x;
        let (value, _) = line_in_x(state, object, slope, l.origin.y - slope * l.origin.x);
        let Some(value) = value else { return Answer::of_none() };
        let f = |x: f64| l.origin.y + slope * (x - l.origin.x);
        let along = replace_y(&e, &value);
        return along_implicit(state, (object, l, 0), &along, (from, to), &f).filtered(on_line);
    }
    let value = exact_equation(state, a)
        .and_then(|line| solved(&line, "x", "y"))
        .or_else(|| crate::construction::literal(l.origin.x).ok());
    let Some(value) = value else { return Answer::of_none() };
    // Søket gjelder en funksjon av `x`, så `y` skrives som `x`.
    let y_as_x = |e: &Expr, x: Expr| {
        crate::symbolic::substitute(e, &[("x".into(), x), ("y".into(), Expr::symbol("x"))])
    };
    let along = y_as_x(&e, y_as_x(&value, Expr::int(0)));
    let mut found = along_implicit(state, (object, l, 1), &along, search::WHOLE_LINE, &|y| y);
    for p in &mut found.points {
        *p = Point2::new(l.origin.x + (p.y - l.origin.y) * unit.x / unit.y, p.y);
    }
    found.filtered(|p| on_line(p) && p.x >= from && p.x <= to)
}

/// Nullpunktene til `along`, den implisitte kurven langs linjen, begrenset til linjestykket når kurven
/// følger det et stykke. Søket går i koordinat nr. `axis`.
fn along_implicit(
    state: &State,
    (object, line, axis): (&GeoObject, Linear, usize),
    along: &Expr,
    (from, to): (f64, f64),
    y: &dyn Fn(f64) -> f64,
) -> Answer {
    let search = |from, to| crossings(state, vec![along.clone()], from, to, y);
    let found = search(from, to);
    let segment = x_reach(crate::construction::reach(state, object, line), axis);
    match found.stretch.is_some() && segment.ends.iter().any(Option::is_some) {
        true => along_segment(state, along, &segment, (from, to), y, search),
        false => found,
    }
}

/// Møtepunktene mellom grafen og kjeglesnittet hos motoren, og om likningen var eksakt. Den eksakte
/// likningen (skrevet, eller bygd fra definisjonen med tall eleven kan ha skrevet) går først. Ellers
/// løses likningen i flyttall; finner den ingenting (eller bare støy, se [`beyond_noise`]), eller to
/// punkter så tett at de kan være én berøring, prøves
/// likningen bygd fra koordinater med rot (`(sqrt(3), 0)`), der et berøringspunkt ellers går tapt.
/// Den tar motoren ofte lenger tid med, så den prøves bare da (E34).
fn conic_crossings(
    state: &State,
    id: ObjectId,
    from: f64,
    to: f64,
    f: &dyn Fn(f64) -> f64,
    conic: &GeoObject,
    c: &crate::Conic,
) -> (Option<Answer>, bool) {
    let built = |roots| {
        let built = focal_equation(state, conic, roots)
            .or_else(|| directrix_equation(state, conic, roots))
            .or_else(|| five_point_equation(state, conic, roots));
        built.filter(|e| fits(e, c))
    };
    let solve =
        |e: &Expr| exact_crossings(state, id, from, to, f, |value| Some(replace_y(e, &value)));
    if let Some(e) = written_equation(conic).or_else(|| built(false)) {
        return (solve(&e), true);
    }
    if let Some(e) = written_when_rounded(state, conic.id, conic_equation(&c.q, Expr::symbol("y")))
        && let Some(found) = solve(&e).filter(|found| !found.incomplete)
    {
        return (Some(found), true);
    }
    let float = exact_crossings(state, id, from, to, f, |value| conic_equation(&c.q, value))
        .map(|found| found.filtered(|p| beyond_noise(&c.q, f, *p)));
    // To punkter nærmere hverandre enn støyen i koeffisientene kan være én berøring.
    let unsure = |found: &Answer| found.points.is_empty() || found.blurred();
    if float.as_ref().is_none_or(unsure)
        && let Some(e) = built(true)
        && let Some(found) = solve(&e).filter(|found| !found.incomplete || !found.points.is_empty())
    {
        return (Some(found), true);
    }
    (float.map(Answer::unblurred), false)
}

/// Det hver gren fra [`branches`] er definert for, i samme rekkefølge: bitens betingelse, eller
/// den oppgitte definisjonsmengden til en funksjon med én forskrift. `None` når den ikke kan
/// regnes ut.
fn branch_reaches(state: &State, id: ObjectId) -> Vec<Option<Across>> {
    let Some(object) = state.objects.get(&id) else { return Vec::new() };
    let env = GeoEnv::new(state);
    let reach = |bounds: &Bounds| {
        let span = Span::of(bounds, &env)?;
        let end = |bound: &Option<Bound>, at: f64, closed: bool| {
            let bound = bound.as_ref().filter(|_| at.is_finite())?;
            let exact = written(state, &bound.value).and_then(|e| worked_out(&e));
            Some(End { at: vec![at], key: None, exact: exact.map(|e| vec![e]), open: !closed })
        };
        let from = end(&bounds.lower, span.from, span.from_closed);
        let to = end(&bounds.upper, span.to, span.to_closed);
        Some(Reach { dir: vec![1.0], ends: [from, to] })
    };
    if let Some((var, pieces)) = piecewise(object) {
        let bounds = |piece: &Piece| match &piece.condition {
            Some(condition) => domain::bounds(condition, var).ok(),
            None => Some(Bounds::default()),
        };
        return pieces.iter().map(|piece| reach(&bounds(piece)?)).collect();
    }
    vec![reach(&bounds_of(object).unwrap_or_default())]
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
    Some(setika_cas::with_time_limit(limit, || crossings(state, targets, from, to, f)))
}

pub(super) fn square(e: Expr) -> Expr {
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
            && eval_f64(e, &setika_expr::EmptyEnv)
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

/// Punktene i `Sirkel(A, B, C)`, også inne i en annen kommando.
fn three_points(state: &State, circle: &GeoObject) -> Option<[Point2; 3]> {
    let point = |id: &ObjectId| state.objects.get(id)?.value.as_point();
    let argument = |e: &Expr| crate::inline::argument_value(state, e)?.1.as_point();
    match &circle.definition {
        Definition::CircleThreePoints { a, b, c } => Some([point(a)?, point(b)?, point(c)?]),
        Definition::Inline(d) if d.tool() == "CircleThreePoints" => match d.arguments() {
            [a, b, c] => Some([argument(a)?, argument(b)?, argument(c)?]),
            _ => None,
        },
        _ => None,
    }
}

/// Koordinatene til punktene som tall.
fn literals(points: [Point2; 3]) -> Option<[[Expr; 2]; 3]> {
    let num = |n| crate::construction::literal(n).ok();
    let [a, b, c] = points.map(|p| Some([num(p.x)?, num(p.y)?]));
    Some([a?, b?, c?])
}

/// `x² + v² + D·x + E·v + F` for sirkelen gjennom tre punkter, med `D`, `E` og `F` løst eksakt
/// fra koordinatene (Cramers regel). Sentrum og r² i flyttall gir ellers et par punkter der
/// grafen bare berører sirkelen (E34 (3)).
fn three_point_equation(points: [[Expr; 2]; 3], v: Expr) -> Option<Expr> {
    let (add, sub, mul) = (
        |a, b| Expr::binary(BinaryOp::Add, a, b),
        |a, b| Expr::binary(BinaryOp::Sub, a, b),
        |a, b| Expr::binary(BinaryOp::Mul, a, b),
    );
    let mut rows = Vec::new();
    for [x, y] in points {
        let squares = add(square(x.clone()), square(y.clone()));
        rows.push([x, y, Expr::int(1), Expr::negate(squares)]);
    }
    // Determinanten av kolonnene `cols` i radene.
    let det = |cols: [usize; 3]| {
        let at = |r: usize, c: usize| rows[r][cols[c]].clone();
        let minor = |r1, r2, c1, c2| sub(mul(at(r1, c1), at(r2, c2)), mul(at(r1, c2), at(r2, c1)));
        let terms = [
            mul(at(0, 0), minor(1, 2, 1, 2)),
            mul(at(0, 1), minor(1, 2, 0, 2)),
            mul(at(0, 2), minor(1, 2, 0, 1)),
        ];
        let [a, b, c] = terms;
        add(sub(a, b), c)
    };
    let whole = det([0, 1, 2]);
    let over = |e: Expr| Expr::binary(BinaryOp::Div, e, whole.clone());
    let (d, e, f) = (over(det([3, 1, 2])), over(det([0, 3, 2])), over(det([0, 1, 3])));
    let x = || Expr::symbol("x");
    let sum = [square(x()), square(v.clone()), mul(d, x()), mul(e, v), f];
    sum.into_iter().reduce(add)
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
/// Den eksakte likningen til kjeglesnittet (venstre minus høyre side): skrevet av eleven, eller
/// bygd fra definisjonen med tallene eleven skrev (brennpunkter, styrelinje, fem punkter). `None`
/// når den ikke finnes, så formen i figuren bare har flyttall.
pub(crate) fn exact_conic_equation(state: &State, conic: &GeoObject) -> Option<Expr> {
    exact_conic_within(state, conic, LINE_DEPTH)
}

/// Likningen til bildet av en sirkel eller et kjeglesnitt: originalens, der hvert punkt er flyttet
/// tilbake.
fn moved_equation(state: &State, object: &GeoObject, depth: u32) -> Option<Expr> {
    let (scratch, of, moved) = moved::origin(state, object, depth)?;
    let (original, depth) = (scratch.objects.get(&of)?, depth.checked_sub(1)?);
    let of = match &original.value {
        GeoValue::Conic(_) => exact_conic_within(&scratch, original, depth),
        _ => exact_equation_within(&scratch, of, depth),
    }?;
    let [x, y] = moved.back().image(&["x", "y"].map(Expr::symbol));
    Some(crate::symbolic::substitute(&of, &[("x".into(), x), ("y".into(), y)]))
}

fn exact_conic_within(state: &State, conic: &GeoObject, depth: u32) -> Option<Expr> {
    let GeoValue::Conic(c) = &conic.value else { return None };
    let known = |e: Expr| {
        let lookup = crate::symbolic::StateLookup(state);
        crate::symbolic::expand(&e, &lookup).unwrap_or(e)
    };
    let moved = || moved_equation(state, conic, depth).filter(|e| fits(e, c));
    written_equation(conic).map(known).or_else(moved).or_else(|| {
        // Med `roots` står tallene slik de er skrevet, også når de har flere sifre enn vi stoler
        // på i et flyttall (`(0, 4.000000000001)`, #278).
        [false, true].into_iter().find_map(|roots| {
            focal_equation(state, conic, roots)
                .or_else(|| directrix_equation(state, conic, roots))
                .or_else(|| five_point_equation(state, conic, roots))
                .filter(|e| fits(e, c))
        })
    })
}

/// Likningen `uttrykk = 0` til en rett linje, en sirkel eller et kjeglesnitt med tallene og
/// punktene slik de er skrevet, også når kurven er laget av punkter (`Linje(A, B)`). `None` når den
/// ikke finnes, eller ikke går gjennom kurven i figuren.
pub(crate) fn exact_equation(state: &State, id: ObjectId) -> Option<Expr> {
    exact_equation_within(state, id, LINE_DEPTH)
}

/// Hvor mange linjer på rad som følges (en parallell til en parallell). Grensen verner stakken.
pub(crate) const LINE_DEPTH: u32 = 8;

/// [`exact_equation`], der en linje kan bygge på `depth` andre linjer.
pub(super) fn exact_equation_within(state: &State, id: ObjectId, depth: u32) -> Option<Expr> {
    let object = state.objects.get(&id)?;
    let lookup = crate::symbolic::StateLookup(state);
    let written =
        object.effective_expr().and_then(|e| zero_side(&crate::symbolic::expand(e, &lookup).ok()?));
    match &object.value {
        GeoValue::Conic(c) => {
            let whole = |roots| {
                focal_equation(state, object, roots)
                    .or_else(|| directrix_equation(state, object, roots))
                    .or_else(|| five_point_equation(state, object, roots))
            };
            let samples = [0.4, 1.9, 3.3].map(|t| c.point_at(t));
            let near = |e: &Expr| passes(e, samples.into_iter().flatten());
            written
                .filter(near)
                .or_else(|| moved_equation(state, object, depth).filter(near))
                .or_else(|| whole(false).filter(near))
                .or_else(|| whole(true).filter(near))
        }
        GeoValue::Circle { center, radius } => {
            let samples = [0.4, 1.9, 3.3].map(|t| *center + Point2::polar(t) * *radius);
            exact_circle(state, object)
                .or_else(|| moved_equation(state, object, depth))
                .filter(|e| passes(e, samples))
        }
        GeoValue::Arc(arc) => {
            let samples = [0.4, 1.9, 3.3].map(|t| arc.center + Point2::polar(t) * arc.radius);
            exact_circle(state, object).filter(|e| passes(e, samples))
        }
        value => {
            let line = value.as_linear()?;
            let samples = [line.origin, line.at(1.0)];
            written.or_else(|| exact_line(state, object, depth)).filter(|e| passes(e, samples))
        }
    }
}

/// Likningen til `id` slik den er skrevet, når `figure`, likningen med tallene i figuren, er en
/// annen kurve: `1/3` og `1.0000000000000001` er avrundet i flyttall, og da blir en sirkel som
/// går klar av grafen, en berøring, og en berøring to punkter (#219). `None` når de er samme kurve,
/// eller det ikke kan avgjøres.
fn written_when_rounded(state: &State, id: ObjectId, figure: Option<Expr>) -> Option<Expr> {
    let written = exact_equation(state, id)?;
    (setika_cas::same_curve([&written, &figure?]) == Some(false)).then_some(written)
}

/// Punktet `id` med koordinatene slik de er skrevet. Tallene til et fritt punkt er definisjonen
/// selv, så de er eksakte uansett antall sifre, i motsetning til i [`literal_point`].
pub(crate) fn given_point(state: &State, id: ObjectId) -> Option<[Expr; 2]> {
    match &state.objects.get(&id)?.definition {
        Definition::FreePoint { x, y } => {
            let num = |n| crate::construction::literal(n).ok();
            Some([num(*x)?, num(*y)?])
        }
        _ => exact_object(state, id, true),
    }
}

/// Sirkelen fra sentrum og radius, sentrum og et punkt, eller tre punkter, og sirkelen en bue ligger
/// på, når de er gitt eksakt.
fn exact_circle(state: &State, circle: &GeoObject) -> Option<Expr> {
    let add = |a, b| Expr::binary(BinaryOp::Add, a, b);
    let sub = |a, b| Expr::binary(BinaryOp::Sub, a, b);
    let apart = |[x, y]: [Expr; 2], [cx, cy]: &[Expr; 2]| {
        add(square(sub(x, cx.clone())), square(sub(y, cy.clone())))
    };
    let mut scratch = state.draft();
    let (tool, ids) = match &circle.definition {
        Definition::CircleCenterRadius { center, .. } => ("CircleCenterRadius", vec![*center]),
        Definition::CircleCenterPoint { center, through } => {
            ("CircleCenterPoint", vec![*center, *through])
        }
        Definition::CircleThreePoints { a, b, c } => ("CircleThreePoints", vec![*a, *b, *c]),
        Definition::Shape(
            def
            @ (ShapeDef::Arc { .. } | ShapeDef::ArcThrough { .. } | ShapeDef::Semicircle { .. }),
        ) => (def.tag(), def.object_parents()),
        Definition::Inline(d) => {
            let points = match d.tool() {
                "CircleCenterRadius" => d.arguments().get(..1)?,
                "CircleCenterPoint" | "CircleThreePoints" | "Arc" | "ArcThrough" | "Semicircle" => {
                    d.arguments()
                }
                _ => return None,
            };
            let ids = points.iter().map(|e| argument_id(&mut scratch, e)).collect::<Option<_>>()?;
            (d.tool(), ids)
        }
        _ => return None,
    };
    let points: Vec<_> =
        ids.into_iter().map(|id| given_point(&scratch, id)).collect::<Option<_>>()?;
    let at = [Expr::symbol("x"), Expr::symbol("y")];
    match (tool, points.as_slice()) {
        ("CircleCenterRadius", [center]) => {
            let lookup = crate::symbolic::StateLookup(state);
            let radius = crate::symbolic::expand(written_radius(circle)?, &lookup).ok()?;
            Some(sub(apart(at, center), square(radius)))
        }
        ("CircleCenterPoint", [center, through]) | ("Arc", [center, through, _]) => {
            Some(sub(apart(at, center), apart(through.clone(), center)))
        }
        // Halvsirkelen over AB: vinkelen i P er rett, så PA·PB = 0 (Tales).
        ("Semicircle", [[ax, ay], [bx, by]]) => {
            let [x, y] = at;
            let along = |p: Expr, a: &Expr, b: &Expr| {
                Expr::binary(BinaryOp::Mul, sub(p.clone(), a.clone()), sub(p, b.clone()))
            };
            Some(add(along(x, ax, bx), along(y, ay, by)))
        }
        ("CircleThreePoints" | "ArcThrough", [a, b, c]) => {
            let points = [a.clone(), b.clone(), c.clone()];
            three_point_equation(points, Expr::symbol("y"))
        }
        _ => None,
    }
}

fn written_equation(conic: &GeoObject) -> Option<Expr> {
    zero_side(conic.effective_expr()?)
}

/// `venstre − høyre` for en likning i bare `x` og `y`.
pub(super) fn zero_side(equation: &Expr) -> Option<Expr> {
    let Expr::Equation { lhs, rhs } = equation else { return None };
    let plain = |e: &Expr| e.free_symbols().iter().all(|s| s == "x" || s == "y");
    (plain(lhs) && plain(rhs))
        .then(|| Expr::binary(BinaryOp::Sub, (**lhs).clone(), (**rhs).clone()))
}

/// Ellipsen eller hyperbelen fra brennpunktene og `a` som `(D1 − D2)² − 8a²(D1 + D2) + 16a⁴`,
/// der `D1` og `D2` er kvadratet av avstandene til brennpunktene: `d1 + d2 = 2a` og
/// `|d1 − d2| = 2a` gir begge denne likningen. `a` brukes slik den er skrevet. Koeffisientene i
/// flyttall (`1/3` blir `0.333…`) ødelegger ellers en dobbeltrot, eller gir et par punkter langt
/// ute langs en asymptote som grafen aldri når (E34 (3)).
fn focal_equation(state: &State, conic: &GeoObject, roots: bool) -> Option<Expr> {
    use crate::ConicDef as C;
    enum Size<'a> {
        Written(&'a Expr),
        Through([Expr; 2]),
    }
    let object = |id: &ObjectId| exact_object(state, *id, roots);
    let argument = |e: &Expr| exact_argument(state, e, roots);
    let (f1, f2, size, ellipse) = match &conic.definition {
        Definition::Conic(C::EllipseRadius { f1, f2, a }) => {
            (object(f1)?, object(f2)?, Size::Written(a), true)
        }
        Definition::Conic(C::HyperbolaRadius { f1, f2, a }) => {
            (object(f1)?, object(f2)?, Size::Written(a), false)
        }
        Definition::Conic(C::EllipsePoint { f1, f2, point }) => {
            (object(f1)?, object(f2)?, Size::Through(object(point)?), true)
        }
        Definition::Conic(C::HyperbolaPoint { f1, f2, point }) => {
            (object(f1)?, object(f2)?, Size::Through(object(point)?), false)
        }
        Definition::Inline(d) => {
            let [f1, f2, third] = d.arguments() else { return None };
            let (f1, f2) = (argument(f1)?, argument(f2)?);
            match d.tool() {
                "EllipseRadius" => (f1, f2, Size::Written(third), true),
                "HyperbolaRadius" => (f1, f2, Size::Written(third), false),
                "EllipsePoint" => (f1, f2, Size::Through(argument(third)?), true),
                "HyperbolaPoint" => (f1, f2, Size::Through(argument(third)?), false),
                _ => return None,
            }
        }
        _ => return None,
    };
    let (add, sub, mul) = (
        |a, b| Expr::binary(BinaryOp::Add, a, b),
        |a, b| Expr::binary(BinaryOp::Sub, a, b),
        |a, b| Expr::binary(BinaryOp::Mul, a, b),
    );
    // Kvadratet av avstanden fra `(x, y)` til `p`.
    let apart = |x: Expr, y: Expr, p: &[Expr; 2]| -> Expr {
        add(square(sub(x, p[0].clone())), square(sub(y, p[1].clone())))
    };
    let a_squared = match &size {
        Size::Written(a) => {
            let lookup = crate::symbolic::StateLookup(state);
            let a = crate::symbolic::expand(a, &lookup).ok()?;
            let finite = eval_f64(&a, &setika_expr::EmptyEnv).is_ok_and(f64::is_finite);
            (a.free_symbols().is_empty() && finite).then(|| square(a))?
        }
        Size::Through(p) => {
            let distance = |f| Expr::call("sqrt", vec![apart(p[0].clone(), p[1].clone(), f)]);
            let (d1, d2) = (distance(&f1), distance(&f2));
            let both = if ellipse { add(d1, d2) } else { sub(d1, d2) };
            Expr::binary(BinaryOp::Div, square(both), Expr::int(4))
        }
    };
    let (x, y) = (Expr::symbol("x"), Expr::symbol("y"));
    let (d1, d2) = (apart(x.clone(), y.clone(), &f1), apart(x, y, &f2));
    let terms = [
        square(sub(d1.clone(), d2.clone())),
        Expr::negate(mul(mul(Expr::int(8), a_squared.clone()), add(d1, d2))),
        mul(Expr::int(16), square(a_squared)),
    ];
    terms.into_iter().reduce(add)
}

/// Kjeglesnittet gjennom fem punkter som determinanten av `[x², xy, y², x, y, 1]` for `(x, y)` og de
/// fem punktene, med koordinatene slik de er skrevet. Som i [`focal_equation`] mister
/// koeffisientene i flyttall ellers berøringspunkter.
fn five_point_equation(state: &State, conic: &GeoObject, roots: bool) -> Option<Expr> {
    let points: Vec<[Expr; 2]> = match &conic.definition {
        Definition::Conic(crate::ConicDef::FivePoints { points }) => {
            points.iter().map(|id| exact_object(state, *id, roots)).collect::<Option<_>>()?
        }
        Definition::Inline(d) if d.tool() == "ConicFivePoints" => {
            d.arguments().iter().map(|e| exact_argument(state, e, roots)).collect::<Option<_>>()?
        }
        _ => return None,
    };
    let row = |[x, y]: [Expr; 2]| {
        let mul = |a: &Expr, b: &Expr| Expr::binary(BinaryOp::Mul, a.clone(), b.clone());
        vec![mul(&x, &x), mul(&x, &y), mul(&y, &y), x, y, Expr::int(1)]
    };
    let mut rows = vec![row([Expr::symbol("x"), Expr::symbol("y")])];
    rows.extend(points.into_iter().map(row));
    let mut minors = std::collections::HashMap::new();
    determinant(&rows, &[0, 1, 2, 3, 4, 5], &mut minors)
}

/// Determinanten av kolonnene `cols` i radene fra og med rad `rows.len() − cols.len()`, utviklet
/// langs den første av dem. Hver underdeterminant av tall forenkles én gang (`minors`); ellers
/// vokser uttrykket til hundretusener av tegn, og motoren gir opp.
fn determinant(
    rows: &[Vec<Expr>],
    cols: &[usize],
    minors: &mut std::collections::HashMap<Vec<usize>, Expr>,
) -> Option<Expr> {
    let first = rows.len() - cols.len();
    if let [c] = cols {
        return Some(rows[first][*c].clone());
    }
    if let Some(known) = minors.get(cols) {
        return Some(known.clone());
    }
    let mut sum: Option<Expr> = None;
    for (i, c) in cols.iter().enumerate() {
        let rest: Vec<usize> = cols.iter().copied().filter(|k| k != c).collect();
        let term =
            Expr::binary(BinaryOp::Mul, rows[first][*c].clone(), determinant(rows, &rest, minors)?);
        let op = if i % 2 == 0 { BinaryOp::Add } else { BinaryOp::Sub };
        sum = Some(match sum {
            None => term,
            Some(s) => Expr::binary(op, s, term),
        });
    }
    let sum = sum?;
    // Rad 0 er `(x, y)`; der står summen urørt som likningen.
    if first == 0 {
        return Some(sum);
    }
    let simple = setika_cas::simplify(&setika_cas::expand(&sum).ok()?).ok()?;
    minors.insert(cols.to_vec(), simple.clone());
    Some(simple)
}

/// Koordinatene til punktet `id` som eksakte uttrykk: tallene når de kan være skrevet av eleven (se
/// [`short`]), og med `roots` også slik de er skrevet (`A = (sqrt(3), 0)`). `None` for et punkt som
/// er regnet ut i flyttall, der likningen ikke kan bli eksakt. Et `Midtpunkt` av punkter med eksakte
/// koordinater får `((x₁ + x₂)/2, (y₁ + y₂)/2)` (E112), og et punkt speilet i et punkt eller en
/// linje, eller skjæringen mellom to linjer, med eksakte data får formelen sin (#7).
fn exact_object(state: &State, id: ObjectId, roots: bool) -> Option<[Expr; 2]> {
    exact_object_within(state, id, roots, MIDPOINT_DEPTH)
}

/// Som [`exact_object`] for et argument skrevet inne i en kommando: `(sqrt(3), 0)` eller et navn.
fn exact_argument(state: &State, e: &Expr, roots: bool) -> Option<[Expr; 2]> {
    exact_argument_within(state, e, roots, MIDPOINT_DEPTH)
}

/// Hvor mange ledd med midtpunkter som utvides. Begge foreldrene utvides i hvert ledd, så en kjede
/// der hvert punkt er midt mellom de to foregående, gir et uttrykk som vokser som Fibonacci-tallene;
/// med grensen er det høyst 2⁸ punkter i uttrykket, og lenger kjeder regnes i flyttall som før.
const MIDPOINT_DEPTH: u32 = 8;

fn exact_object_within(state: &State, id: ObjectId, roots: bool, depth: u32) -> Option<[Expr; 2]> {
    let object = state.objects.get(&id)?;
    let value = object.value.as_point()?;
    if roots {
        let half = |a: Option<[Expr; 2]>, b: Option<[Expr; 2]>| midpoint(a?, b?, value);
        let inner = depth.checked_sub(1);
        let found = match &object.definition {
            Definition::Expression(e) => written_point(state, e, value),
            Definition::Midpoint { a, b } => inner.and_then(|d| {
                half(
                    exact_object_within(state, *a, roots, d),
                    exact_object_within(state, *b, roots, d),
                )
            }),
            Definition::Center { object: circle } => {
                circle_center(state, *circle).and_then(|p| same_point(p, value))
            }
            Definition::Inline(d) if d.tool() == "Midpoint" => match (d.arguments(), inner) {
                ([a, b], Some(d)) => half(
                    exact_argument_within(state, a, roots, d),
                    exact_argument_within(state, b, roots, d),
                ),
                _ => None,
            },
            Definition::Intersection { a, b, .. } => inner.and_then(|d| {
                if let Some(end) = shared_end(state, *a, *b) {
                    return same_point(end, value);
                }
                let line = |id| exact_line_within(state, id, roots, d);
                crossing(line(*a)?, line(*b)?, value)
            }),
            // Uten eksakt form går det videre til tallene nederst, som for de andre.
            Definition::Inline(t) if t.tool() == "Intersection" => inner.and_then(|d| {
                let [first, second, ..] = t.arguments() else { return None };
                let mut scratch = state.draft();
                let mut id = |e: &Expr| argument_id(&mut scratch, e);
                let (first, second) = (id(first)?, id(second)?);
                if let Some(end) = shared_end(&scratch, first, second) {
                    return same_point(end, value);
                }
                let line = |id| exact_line_within(&scratch, id, roots, d);
                crossing(line(first)?, line(second)?, value)
            }),
            // Et bilde av et punkt: speilet, forskjøvet, dreid eller forstørret.
            _ => inner.and_then(|d| {
                let (scratch, of, moved) = moved::origin(state, object, d)?;
                same_point(moved.image(&exact_object_within(&scratch, of, roots, d)?), value)
            }),
        };
        if found.is_some() {
            return found;
        }
    }
    if let Definition::Expression(e) = &object.definition
        && let Some(point) = long_numbers(e, value)
    {
        return Some(point);
    }
    literal_point(value)
}

/// Tallparet `e` når koordinatene er tall skrevet med flere sifre enn flyttallene `value` har:
/// `(0, 1.0000000000000001)` er ikke `(0, 1)`, og en parabel som går klar av grafen, må ikke
/// berøre den (#219).
fn long_numbers(e: &Expr, value: Point2) -> Option<[Expr; 2]> {
    fn number(e: &Expr) -> bool {
        match e {
            Expr::Number(_) => true,
            Expr::Unary { op: UnaryOp::Neg, expr } => matches!(**expr, Expr::Number(_)),
            _ => false,
        }
    }
    let Expr::Tuple(items) = e else { return None };
    let [x, y] = items.as_slice() else { return None };
    let rounded = |e: &Expr, v: f64| !crate::construction::same_number(e, v);
    (number(x) && number(y) && (rounded(x, value.x) || rounded(y, value.y)))
        .then(|| [x.clone(), y.clone()])
}

/// Midtpunktet mellom `a` og `b` som eksakte uttrykk, når det gir `value`.
fn midpoint(a: [Expr; 2], b: [Expr; 2], value: Point2) -> Option<[Expr; 2]> {
    let half = |p: Expr, q: Expr| {
        Expr::binary(BinaryOp::Div, Expr::binary(BinaryOp::Add, p, q), Expr::int(2))
    };
    let [ax, ay] = a;
    let [bx, by] = b;
    same_point([half(ax, bx), half(ay, by)], value)
}

/// `a·x + b·y = c` for linjen, strålen eller linjestykket `id` som eksakte uttrykk: gjennom to
/// eksakte punkter, skrevet som likning, eller fra tallene når de kan være skrevet av eleven.
/// `None` for alt annet, også vektorer.
fn exact_line_within(state: &State, id: ObjectId, roots: bool, depth: u32) -> Option<[Expr; 3]> {
    let object = state.objects.get(&id)?;
    let line = match &object.value {
        GeoValue::Line(_) | GeoValue::Segment { .. } | GeoValue::Ray { .. } => {
            object.value.as_linear()?
        }
        _ => return None,
    };
    let (sub, mul) =
        (|a, b| Expr::binary(BinaryOp::Sub, a, b), |a, b| Expr::binary(BinaryOp::Mul, a, b));
    let through = |[x1, y1]: [Expr; 2], [x2, y2]: [Expr; 2]| {
        let (a, b) = (sub(y2, y1.clone()), sub(x1.clone(), x2));
        let c = Expr::binary(BinaryOp::Add, mul(a.clone(), x1), mul(b.clone(), y1));
        [a, b, c]
    };
    let found = match &object.definition {
        Definition::LineThrough { a, b } if roots => depth.checked_sub(1).and_then(|d| {
            let point = |id| exact_object_within(state, id, roots, d);
            Some(through(point(*a)?, point(*b)?))
        }),
        Definition::Expression(Expr::Equation { lhs, rhs }) => {
            let lookup = crate::symbolic::StateLookup(state);
            let side = |e: &Expr| crate::symbolic::expand(e, &lookup).ok();
            let left = sub(side(lhs)?, side(rhs)?);
            let plain = left.free_symbols().iter().all(|s| s == "x" || s == "y");
            plain.then(|| {
                let at = |x: i64, y: i64| {
                    replace_symbol(&replace_symbol(&left, "x", &Expr::int(x)), "y", &Expr::int(y))
                };
                let c = Expr::negate(at(0, 0));
                [sub(at(1, 0), at(0, 0)), sub(at(0, 1), at(0, 0)), c]
            })
        }
        _ => None,
    };
    let fits = |[a, b, c]: &[Expr; 3]| {
        let n = |e: &Expr| eval_f64(e, &setika_expr::EmptyEnv).ok().filter(|v| v.is_finite());
        let (Some(a), Some(b), Some(c)) = (n(a), n(b), n(c)) else { return false };
        let size = a.abs() + b.abs();
        let (o, u) = (line.origin, line.dir);
        let tolerance = 1e-12 * (size * (1.0 + o.x.abs() + o.y.abs()) + c.abs());
        size > 0.0
            && (a * o.x + b * o.y - c).abs() <= tolerance
            && (a * u.x + b * u.y).abs() <= 1e-12 * size * (u.x.abs() + u.y.abs())
    };
    if let Some(found) = found.filter(fits) {
        return Some(found);
    }
    let (o, u) = (line.origin, line.dir);
    let ends = [literal_point(o)?, literal_point(Point2::new(o.x + u.x, o.y + u.y))?];
    let [p, q] = ends;
    Some(through(p, q)).filter(fits)
}

/// Skjæringen mellom linjene `a₁x + b₁y = c₁` og `a₂x + b₂y = c₂` (Cramers regel), når den gir
/// `value`.
fn crossing([a1, b1, c1]: [Expr; 3], [a2, b2, c2]: [Expr; 3], value: Point2) -> Option<[Expr; 2]> {
    let (sub, mul, div) = (
        |a, b| Expr::binary(BinaryOp::Sub, a, b),
        |a: &Expr, b: &Expr| Expr::binary(BinaryOp::Mul, a.clone(), b.clone()),
        |a, b| Expr::binary(BinaryOp::Div, a, b),
    );
    let whole = sub(mul(&a1, &b2), mul(&a2, &b1));
    let x = div(sub(mul(&c1, &b2), mul(&c2, &b1)), whole.clone());
    let y = div(sub(mul(&a1, &c2), mul(&a2, &c1)), whole);
    same_point([x, y], value)
}

/// Endepunktet to linjestykker eller stråler på samme linje møtes i.
fn shared_end(state: &State, a: ObjectId, b: ObjectId) -> Option<[Expr; 2]> {
    let (a, b) = (state.objects.get(&a)?, state.objects.get(&b)?);
    match crate::construction::alongside(state, a, b)? {
        Shared::Point(end) => end.exact?.try_into().ok(),
        _ => None,
    }
}

/// Sentrum i sirkelen `id`, av likningen `k·(x² + y²) + a·x + b·y + c = 0`: `-a/2k` og `-b/2k`.
fn circle_center(state: &State, id: ObjectId) -> Option<[Expr; 2]> {
    if !matches!(state.objects.get(&id)?.value, GeoValue::Circle { .. }) {
        return None;
    }
    let e = exact_equation(state, id)?;
    let at = |x, y| {
        let e = replace_y(&replace_symbol(&e, "x", &Expr::int(x)), &Expr::int(y));
        setika_cas::simplify(&e).ok()
    };
    let sub = |a: Expr, b: Expr| Expr::binary(BinaryOp::Sub, a, b);
    let along = |plus: Expr, minus: Expr, middle: Expr| {
        // f(1) − f(−1) = 2a og f(1) + f(−1) − 2f(0) = 2k.
        let slope = sub(minus.clone(), plus.clone());
        let twice = Expr::binary(BinaryOp::Mul, Expr::int(2), middle);
        let bend = sub(Expr::binary(BinaryOp::Add, plus, minus), twice);
        let bend = Expr::binary(BinaryOp::Mul, Expr::int(2), bend);
        setika_cas::simplify(&Expr::binary(BinaryOp::Div, slope, bend)).ok()
    };
    let middle = at(0, 0)?;
    Some([along(at(1, 0)?, at(-1, 0)?, middle.clone())?, along(at(0, 1)?, at(0, -1)?, middle)?])
}

/// `found` når begge koordinatene gir `value`.
fn same_point(found: [Expr; 2], value: Point2) -> Option<[Expr; 2]> {
    let matches = |c: &Expr, v: f64| {
        eval_f64(c, &setika_expr::EmptyEnv).is_ok_and(|w| (w - v).abs() <= 1e-12 * v.abs().max(1.0))
    };
    (matches(&found[0], value.x) && matches(&found[1], value.y)).then_some(found)
}

/// Objektet `e` står for: navnet, eller et argument skrevet inne i en kommando, laget i `scratch`.
pub(crate) fn argument_id(scratch: &mut State, e: &Expr) -> Option<ObjectId> {
    if let Expr::Symbol(name) = e
        && let Ok(object) = scratch.by_name(name)
    {
        return Some(object.id);
    }
    let (name, _) = crate::inline::materialize(scratch, e).ok()?;
    Some(scratch.by_name(&name).ok()?.id)
}

fn exact_argument_within(state: &State, e: &Expr, roots: bool, depth: u32) -> Option<[Expr; 2]> {
    if let Expr::Symbol(name) = e
        && let Ok(object) = state.by_name(name)
    {
        return exact_object_within(state, object.id, roots, depth);
    }
    let mut scratch = state.draft();
    let (name, _) = crate::inline::materialize(&mut scratch, e).ok()?;
    let id = scratch.by_name(&name).ok()?.id;
    exact_object_within(&scratch, id, roots, depth)
}

/// Tallparet `e` med navn satt inn, når begge koordinatene er tall uten ukjente og gir `value`.
fn written_point(state: &State, e: &Expr, value: Point2) -> Option<[Expr; 2]> {
    let lookup = crate::symbolic::StateLookup(state);
    let Ok(Expr::Tuple(items)) = crate::symbolic::expand(e, &lookup) else { return None };
    let [x, y] = <[Expr; 2]>::try_from(items).ok()?;
    let matches = |c: &Expr, v: f64| {
        c.free_symbols().is_empty()
            && eval_f64(c, &setika_expr::EmptyEnv)
                .is_ok_and(|w| (w - v).abs() <= 1e-12 * v.abs().max(1.0))
    };
    (matches(&x, value.x) && matches(&y, value.y)).then_some([x, y])
}

fn literal_point(p: Point2) -> Option<[Expr; 2]> {
    let num = |n| crate::construction::literal(n).ok();
    (short(p.x) && short(p.y)).then(|| Some([num(p.x)?, num(p.y)?])).flatten()
}

/// Parabelen fra brennpunktet `F` og styrelinjen `a·x + b·y + c = 0`, som
/// `(a² + b²)·((x − Fx)² + (y − Fy)²) − (a·x + b·y + c)²`. Linjen tas slik den er skrevet
/// (`y = -1.00000000000000001`), og ellers fra tallene i figuren når de er korte. Som i [`focal_equation`]
/// mister koeffisientene i flyttall ellers et berøringspunkt (`Parabel((0.1, 0.2), y = 0)` mot
/// `y = 0.1` fant ikke toppunktet).
fn directrix_equation(state: &State, conic: &GeoObject, roots: bool) -> Option<Expr> {
    use crate::ConicDef as C;
    let mut scratch = state.draft();
    let (focus, directrix) = match &conic.definition {
        Definition::Conic(C::Parabola { focus, directrix }) => {
            (exact_object(state, *focus, roots)?, *directrix)
        }
        Definition::Inline(d) if d.tool() == "ParabolaFocus" => {
            let [focus, directrix] = d.arguments() else { return None };
            (exact_argument(state, focus, roots)?, argument_id(&mut scratch, directrix)?)
        }
        _ => return None,
    };
    let (add, sub, mul) = (
        |a, b| Expr::binary(BinaryOp::Add, a, b),
        |a, b| Expr::binary(BinaryOp::Sub, a, b),
        |a, b| Expr::binary(BinaryOp::Mul, a, b),
    );
    let (x, y) = (Expr::symbol("x"), Expr::symbol("y"));
    let [a, b, c] = line_coefficients(&scratch, directrix, LINE_DEPTH)?;
    let [fx, fy] = focus;
    let length = add(square(a.clone()), square(b.clone()));
    let apart = add(square(sub(x.clone(), fx)), square(sub(y.clone(), fy)));
    let across = add(add(mul(a, x), mul(b, y)), c);
    Some(sub(mul(length, apart), square(across)))
}

/// Om likningen bygd fra definisjonen går gjennom kjeglesnittet slik det er regnet.
/// Ellers står flyttallene.
fn fits(equation: &Expr, conic: &crate::Conic) -> bool {
    passes(equation, [0.4, 1.9, 3.3].into_iter().filter_map(|t| conic.point_at(t)))
}

/// Om `equation = 0` går gjennom punktene: avstanden `|E| / |∇E|` er bare avrundingsstøy.
fn passes(equation: &Expr, points: impl IntoIterator<Item = Point2>) -> bool {
    let at = |x: f64, y: f64| {
        let (Ok(x), Ok(y)) = (crate::construction::literal(x), crate::construction::literal(y))
        else {
            return f64::NAN;
        };
        let e = replace_y(&replace_symbol(equation, "x", &x), &y);
        eval_f64(&e, &setika_expr::EmptyEnv).unwrap_or(f64::NAN)
    };
    points.into_iter().all(|p| {
        let h = 1e-6 * (1.0 + p.norm());
        let gx = (at(p.x + h, p.y) - at(p.x - h, p.y)) / (2.0 * h);
        let gy = (at(p.x, p.y + h) - at(p.x, p.y - h)) / (2.0 * h);
        let here = at(p.x, p.y).abs();
        // To linjer som faller sammen (`(y - 1)² = 0`): gradienten er null på kurven.
        let beside = at(p.x + h, p.y).abs().max(at(p.x, p.y + h).abs());
        here / gx.hypot(gy) <= 1e-7 * (1.0 + p.norm()) || here <= 1e-2 * beside
    })
}

/// Om `p` er et møtepunkt mellom grafen og kjeglesnittet `q = 0` som koeffisientene i flyttall kan
/// skille fra avrundingsstøy (E34). Når grafen går langs en asymptote, opphever x²-leddene
/// hverandre, og støyen i `q` (omtrent 10⁻¹⁶ relativt) gir et falskt nullpunkt langt ute. Der er
/// `q` langs grafen like ved punktet ikke større enn støyen. Ved et ekte møtepunkt (også en
/// berøring) vokser `q` bort fra punktet, så det står.
fn beyond_noise(q: &[f64; 6], f: &dyn Fn(f64) -> f64, p: Point2) -> bool {
    let h = 1e-4 * (1.0 + p.x.abs());
    let sides: Vec<f64> = [p.x - h, p.x + h]
        .into_iter()
        .map(|x| Point2::new(x, f(x)))
        .filter(|s| s.is_finite())
        .map(|s| {
            let terms = [
                q[0] * s.x * s.x,
                q[1] * s.x * s.y,
                q[2] * s.y * s.y,
                q[3] * s.x,
                q[4] * s.y,
                q[5],
            ];
            let noise = 16.0 * f64::EPSILON * terms.iter().map(|t| t.abs()).sum::<f64>();
            terms.iter().sum::<f64>().abs() - noise
        })
        .collect();
    sides.iter().all(|excess| *excess > 0.0)
}

/// `expr` med `name` byttet ut med `value`.
pub(crate) fn replace_symbol(expr: &Expr, name: &str, value: &Expr) -> Expr {
    match expr {
        Expr::Symbol(s) if s == name => value.clone(),
        other => other.map_children(|e| replace_symbol(e, name, value)),
    }
}

/// Om tallet kan være skrevet av eleven: høyst 12 gjeldende sifre. En rot eller `1/3` er lagret
/// med 16 til 17 sifre, og som desimaltall er den ikke eksakt.
pub(super) fn short(v: f64) -> bool {
    let text = format!("{v:e}");
    let mantissa = text.split('e').next().unwrap_or_default();
    mantissa.chars().filter(char::is_ascii_digit).count() <= 12
}

/// `expr` med `y` byttet ut med `value`.
pub(crate) fn replace_y(expr: &Expr, value: &Expr) -> Expr {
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
    // Grafen følger kurven et stykke (`sqrt(1 - x^2)` på enhetssirkelen): det numeriske søket
    // finner bare støy der.
    if exact.everywhere || exact.stretch.is_some() {
        return exact;
    }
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
        stretch: None,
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
