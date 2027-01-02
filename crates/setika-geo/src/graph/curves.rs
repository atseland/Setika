//! Tegning og treff: polylinjene til en graf, endepunkter, avstand til en graf og ankerpunkt.

use super::factors::{self, PLANE, Part};
use super::source::{Graph, body, bounds_of, graph_of, piecewise, value_of, within_domain};
use super::{reach, terms};
use crate::construction::{GeoObject, State};
use crate::expression::{self, GeoEnv, PlaneCurve};
use crate::geom::{self, Point2};
use crate::{Definition, GeoValue, ObjectId, ObjectKind, symbolic};
use setika_expr::{BinaryOp, BindVar, Expr, Piece, RelOp, UnaryOp, eval_f64, pieces};
use setika_num::{Viewport, implicit_curve, sample_function, sample_parametric};

/// Rutebredden i piksler når implisitte kurver spores.
const IMPLICIT_CELL_PX: f64 = 4.0;
/// Prøver når avstanden til en parameterkurve anslås.
const CURVE_PROBES: u32 = 800;

/// En polylinje av et samplet objekt.
#[derive(Debug, Clone, PartialEq)]
pub struct Outline {
    pub points: Vec<(f64, f64)>,
    /// Randen av en ulikhet der punktene på randen ikke er med (`y < x`).
    pub open: bool,
}

/// Polylinjene som tegner et samplet objekt i utsnittet. Når en utregning når taket for dybde
/// eller kall, stopper samplingen, og objektet tegnes ikke: en halv graf ville sett ut som om
/// resten var udefinert.
pub(crate) fn outlines(state: &State, id: ObjectId, view: &Viewport) -> Vec<Outline> {
    let closed = |lines: Vec<Vec<(f64, f64)>>| {
        lines.into_iter().map(|points| Outline { points, open: false }).collect()
    };
    let Some(object) = state.objects.get(&id).filter(|o| o.value.is_defined()) else {
        return Vec::new();
    };
    // Parametrisert, ikke sporet i et rutenett.
    if let GeoValue::Conic(c) = &object.value {
        return closed(c.polylines(view));
    }
    let env = GeoEnv::stopping(state);
    let lines = if object.kind == ObjectKind::Inequality {
        borders(state, object, &env, view)
    } else {
        closed(sampled_curves(state, object, &env, view))
    };
    if env.limit_reached() { Vec::new() } else { lines }
}

fn sampled_curves(
    state: &State,
    object: &GeoObject,
    env: &GeoEnv<'_>,
    view: &Viewport,
) -> Vec<Vec<(f64, f64)>> {
    if terms::is_sequence(object)
        && let Some((var, pieces)) = terms::parts(object)
    {
        return pieces.iter().flat_map(|piece| sequence_curves(piece, var, env, view)).collect();
    }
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
    let resolution = resolution(view);
    match (object.kind, &object.value) {
        (ObjectKind::Equation, _) => {
            let Some(f) = factors::difference_of(expr) else { return Vec::new() };
            match factors::parts(state, &f, PLANE) {
                None => implicit_curve(&f, env, view, resolution),
                Some(parts) => part_curves(&parts, env, view, resolution, &|_, _| true),
            }
        }
        (ObjectKind::Curve, _) if crate::ode::is_call(expr) => {
            crate::ode::curves(state, expr, view)
        }
        (ObjectKind::Curve, GeoValue::Curve { from, to }) => expression::plane_curve(expr)
            .map_or_else(Vec::new, |c| {
                let constant = [c.x, c.y].iter().all(|e| !e.free_symbols().contains(c.param));
                if constant {
                    return point_curve(c.x, c.y, env);
                }
                let range = drawn_range(&c, env, curve_ends(expr, *from, *to), view);
                sample_parametric(c.x, c.y, c.param, env, range, view)
            }),
        _ => Vec::new(),
    }
}

/// Punktet på kurven for `t`, i planet (`z = 0`); `NaN` der den ikke er definert.
pub(super) fn curve_at(c: &PlaneCurve<'_>, env: &GeoEnv<'_>, t: f64) -> [f64; 3] {
    let at = BindVar { name: c.param, value: t, parent: env };
    let value = |e: &Expr| eval_f64(e, &at).unwrap_or(f64::NAN);
    [value(c.x), value(c.y), 0.0]
}

pub(super) fn curve_ends(expr: &Expr, from: f64, to: f64) -> reach::Range {
    reach::Range { ends: (from, to), free: expression::free_ends(expr) }
}

/// Parameterområdet som tegnes: grensene eleven har gitt, og langt nok til at kurven forlater
/// utsnittet i en ende uten grense (#251).
fn drawn_range(
    c: &PlaneCurve<'_>,
    env: &GeoEnv<'_>,
    given: reach::Range,
    view: &Viewport,
) -> (f64, f64) {
    let bounds = reach::Bounds { lo: [view.xmin, view.ymin, 0.0], hi: [view.xmax, view.ymax, 0.0] };
    reach::visible(&|t| curve_at(c, env, t), bounds, given)
}

fn resolution(view: &Viewport) -> usize {
    (view.px_width / IMPLICIT_CELL_PX).clamp(100.0, 400.0) as usize
}

/// Randen til hver sammenligning i en ulikhet, sporet der `venstre − høyre` er null.
fn borders(state: &State, object: &GeoObject, env: &GeoEnv<'_>, view: &Viewport) -> Vec<Outline> {
    let Some(expr) = object.effective_expr() else { return Vec::new() };
    let h = 0.25 * (view.xmax - view.xmin) / view.px_width;
    let mut sides = Vec::new();
    comparisons(expr, &mut sides);
    let side = |(op, lhs, rhs): (RelOp, &Expr, &Expr)| {
        let f = Expr::binary(BinaryOp::Sub, lhs.clone(), rhs.clone());
        let lines = match factors::parts(state, &f, PLANE) {
            None => implicit_curve(&f, env, view, resolution(view)),
            Some(parts) => part_curves(&parts, env, view, resolution(view), &|part, p| {
                is_border(&f, op, part, env, p, h)
            }),
        };
        let open = holds_on_border(expr, lhs, rhs) == Some(false);
        lines.into_iter().map(move |points| Outline { points, open })
    };
    sides.into_iter().flat_map(side).collect()
}

fn comparisons<'a>(expr: &'a Expr, out: &mut Vec<(RelOp, &'a Expr, &'a Expr)>) {
    if let Expr::Relation { op, lhs, rhs } = expr {
        out.push((*op, lhs, rhs));
    } else {
        for child in expr.children() {
            comparisons(child, out);
        }
    }
}

/// Er punktene på randen `lhs = rhs` med i ulikheten, der bare den randen avgjør? `None` når `expr`
/// ikke sammenligner de to sidene.
fn holds_on_border(expr: &Expr, lhs: &Expr, rhs: &Expr) -> Option<bool> {
    let both = |a: &Expr, b: &Expr, join: fn(bool, bool) -> bool| match (
        holds_on_border(a, lhs, rhs),
        holds_on_border(b, lhs, rhs),
    ) {
        (Some(a), Some(b)) => Some(join(a, b)),
        (a, b) => a.or(b),
    };
    match expr {
        Expr::Relation { op, lhs: l, rhs: r } => {
            let same = (**l == *lhs && **r == *rhs) || (**l == *rhs && **r == *lhs);
            same.then_some(matches!(op, RelOp::Le | RelOp::Ge))
        }
        Expr::Unary { op: UnaryOp::Not, expr } => holds_on_border(expr, lhs, rhs).map(|on| !on),
        Expr::Binary { op: BinaryOp::Or, lhs: a, rhs: b } => both(a, b, |a, b| a || b),
        Expr::Binary { lhs: a, rhs: b, .. } => both(a, b, |a, b| a && b),
        other => other.children().into_iter().find_map(|child| holds_on_border(child, lhs, rhs)),
    }
}

/// Kurven til hver faktor for seg, der resten av likningen har en verdi og `keep` godtar punktet.
fn part_curves(
    parts: &[Part],
    env: &GeoEnv<'_>,
    view: &Viewport,
    resolution: usize,
    keep: &dyn Fn(&Part, Point2) -> bool,
) -> Vec<Vec<(f64, f64)>> {
    let trace = |part: &Part| {
        let admitted = |p: (f64, f64)| {
            part.admits(env, [p.0, p.1, 0.0], PLANE) && keep(part, Point2::new(p.0, p.1))
        };
        // Ett punkt tegnes som en prikk, som i `point_curve`.
        if let Some(p) = factors::only_point(&part.expr, env) {
            let p = (p.x, p.y);
            return if admitted(p) { vec![vec![p, p]] } else { Vec::new() };
        }
        let lines = implicit_curve(&part.expr, env, view, resolution);
        lines.into_iter().flat_map(|line| clipped(&line, &admitted)).collect()
    };
    parts.iter().flat_map(trace).collect()
}

/// Bitene av linjen der `inside` holder, med endene halvert fram langs linjestykkene.
fn clipped(line: &[(f64, f64)], inside: &dyn Fn((f64, f64)) -> bool) -> Vec<Vec<(f64, f64)>> {
    let edge = |mut good: (f64, f64), mut bad: (f64, f64)| {
        for _ in 0..30 {
            let m = (f64::midpoint(good.0, bad.0), f64::midpoint(good.1, bad.1));
            if inside(m) { good = m } else { bad = m }
        }
        good
    };
    let mut out = Vec::new();
    let mut run: Vec<(f64, f64)> = Vec::new();
    let mut last: Option<((f64, f64), bool)> = None;
    for &p in line {
        let now = inside(p);
        match last {
            Some((q, false)) if now => run.push(edge(p, q)),
            Some((q, true)) if !now => {
                run.push(edge(q, p));
                out.push(std::mem::take(&mut run));
            }
            _ => {}
        }
        if now {
            run.push(p);
        }
        last = Some((p, now));
    }
    out.push(run);
    out.retain(|l| l.len() >= 2);
    out
}

/// Skiller `p` på kurven til en faktor noe i ulikheten `f op 0`? Linjen `y = x` hører til
/// løsningen av `(x − y)² ≥ 0` som punktene rundt, og er ingen rand; i `(x − y)² > 0` er den et
/// hull, og i `(x − y)² ≤ 0` hele løsningen. `h` er avstanden det ses til hver side.
fn is_border(f: &Expr, op: RelOp, part: &Part, env: &GeoEnv<'_>, p: Point2, h: f64) -> bool {
    let holds = |v: f64| match op {
        RelOp::Lt => v < 0.0,
        RelOp::Le => v <= 0.0,
        RelOp::Gt => v > 0.0,
        RelOp::Ge => v >= 0.0,
        RelOp::Ne => v.is_finite() && v != 0.0,
    };
    let g = super::implicit::gradient(&part.expr, env, p, h);
    let length = g.x.hypot(g.y);
    let on = matches!(op, RelOp::Le | RelOp::Ge);
    let differs = |x: f64, y: f64| holds(super::implicit::at(f, env, p.x + x, p.y + y)) != on;
    if !length.is_finite() || length == 0.0 {
        // Et enkeltpunkt (`(x² + y²)² < 0`) har ingen retning: se til alle sider.
        return differs(h, 0.0) || differs(-h, 0.0) || differs(0.0, h) || differs(0.0, -h);
    }
    let (x, y) = (h * g.x / length, h * g.y / length);
    differs(x, y) || differs(-x, -y)
}

/// En kurve som ikke avhenger av parameteren (`a(t) := v'(t)` for en rett linje), er ett punkt.
/// Den tegnes som en polylinje med to like punkter, som tegneren viser som en prikk (E88).
fn point_curve(x: &Expr, y: &Expr, env: &GeoEnv<'_>) -> Vec<Vec<(f64, f64)>> {
    let p = (eval_f64(x, env).unwrap_or(f64::NAN), eval_f64(y, env).unwrap_or(f64::NAN));
    if p.0.is_finite() && p.1.is_finite() { vec![vec![p, p]] } else { Vec::new() }
}

/// Leddene i en bit av en følge, ett punkt for hvert (se [`point_curve`]). En bit som er definert på
/// tallinja (`n >= 3` i `Hvis(n < 3, a(n), n)`), tegnes som en vanlig graf.
fn sequence_curves(
    piece: &Piece,
    var: &str,
    env: &GeoEnv<'_>,
    view: &Viewport,
) -> Vec<Vec<(f64, f64)>> {
    if !terms::is_discrete(piece, var) {
        return piece_curves(std::slice::from_ref(piece), var, env, view);
    }
    // Flere punkter enn piksler skilles ikke fra hverandre.
    let most = view.px_width.max(100.0) as usize;
    let inside = |p: &Point2| p.y >= view.ymin && p.y <= view.ymax;
    let found = terms::terms(piece, var, env, (view.xmin, view.xmax), most);
    found.into_iter().filter(inside).map(|p| vec![(p.x, p.y); 2]).collect()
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

/// Endene av bitene som ligger i utsnittet, med verdien biten gir der, og hullene (åpen ring der
/// uttrykket ikke er definert, men grensen finnes og er endelig, D345). Der to biter møtes med
/// samme verdi (en sammenhengende overgang), tegnes verken ring eller prikk (brukerens valg
/// 2026-12-07). Funksjoner uten definisjonsmengde har ingen ender.
pub(crate) fn ends(state: &State, id: ObjectId, view: &Viewport) -> Vec<GraphEnd> {
    let Some(object) = state.objects.get(&id).filter(|o| o.value.is_defined()) else {
        return Vec::new();
    };
    let env = GeoEnv::new(state);
    let explicit: [Piece; 1];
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
        // `y = (x - 1)/(x^2 - 1)` er den samme grafen som funksjonen.
        _ if object.kind == ObjectKind::Equation => match body(object) {
            Some((graph, var)) => {
                explicit = [Piece::plain(graph.clone())];
                (var, &explicit)
            }
            None => return Vec::new(),
        },
        _ => return Vec::new(),
    };
    // Leddene i en følge er punkter, og har ingen ender.
    let spans: Vec<Option<pieces::Span>> = pieces
        .iter()
        .map(|p| pieces::span(p, var, &env).filter(|_| !terms::is_discrete(p, var)))
        .collect();
    // Verdien i en ende, eller grensen der uttrykket ikke har verdi, men et hull (E119 (1)):
    // `x/x` i 0. `false` sammen med grensen: funksjonen har ingen verdi der.
    let value = |piece: &Piece, x: f64| -> Option<(f64, bool)> {
        let y = value_of(&piece.value, var, &env, x);
        if y.is_finite() {
            return Some((y, true));
        }
        // Hullet må være selve enden: et hull like ved (1e-10 fra en pol) er et annet punkt. Nærhet
        // alene skiller ikke et hull fra en pol rett ved siden av, så funksjonen må også nærme seg
        // grensen like ved enden, på en av sidene.
        let near = |h: f64| (h - x).abs() <= 1e-12 * h.abs().max(x.abs());
        let step = 1e-6 * x.abs().max(1.0);
        let approaches = |limit: f64| {
            [x - step, x + step].into_iter().any(|t| {
                let v = value_of(&piece.value, var, &env, t);
                v.is_finite() && (v - limit).abs() <= 1e-3 * limit.abs().max(1.0)
            })
        };
        holes(state, &piece.value, var, &env)
            .into_iter()
            .find(|(h, y)| near(*h) && approaches(*y))
            .map(|(_, y)| (y, false))
    };
    let mut out: Vec<GraphEnd> = Vec::new();
    for (i, piece) in pieces.iter().enumerate() {
        let Some(span) = spans[i].filter(|s| !s.is_empty()) else { continue };
        for (x, closed) in span.finite_ends() {
            if x < view.xmin || x > view.xmax {
                continue;
            }
            let Some((y, defined)) = value(piece, x) else { continue };
            let closed = closed && defined;
            // En åpen ende som en annen bit fyller, eller en lukket ende som en annen bit
            // starter fra, med samme verdi: sammenhengende overgang, ingen markering.
            let joined = pieces.iter().zip(&spans).enumerate().any(|(j, (other, s))| {
                let Some(s) = s.filter(|_| j != i) else { return false };
                let meets = if closed {
                    s.finite_ends().iter().any(|(e, _)| (e - x).abs() <= 1e-9 * x.abs().max(1.0))
                } else {
                    s.contains(x)
                };
                meets
                    && value(other, x)
                        .is_some_and(|(v, _)| (v - y).abs() <= 1e-9 * y.abs().max(1.0))
            });
            let end = GraphEnd { x, y, closed };
            if !joined && !out.iter().any(|e| same_end(e, &end)) {
                out.push(end);
            }
        }
        // Hull inni biten: uttrykket er ikke definert, men grensen finnes (D345).
        for (x, y) in holes(state, &piece.value, var, &env) {
            let inside =
                span.contains(x) && span.finite_ends().iter().all(|(e, _)| (e - x).abs() > 1e-12);
            let end = GraphEnd { x, y, closed: false };
            if inside && x >= view.xmin && x <= view.xmax && !out.iter().any(|e| same_end(e, &end))
            {
                out.push(end);
            }
        }
    }
    out
}

type Holes = Vec<(f64, f64)>;
/// Uttrykket med verdiene satt inn, variabelen og tidsgrensen motoren har fått.
type HoleKey = (String, String, Option<std::time::Duration>);

/// Hullene i grafen til `body` i `var`, med verdiene til gliderne og de andre navnene satt inn.
/// Funksjonene som kalles i den, settes inn: `g(x) := 2f(x)` har hullene til `f`. Regnes symbolsk
/// én gang per uttrykk og huskes, så panorering ikke regner dem på nytt.
fn holes(state: &State, body: &Expr, var: &str, env: &GeoEnv<'_>) -> Vec<(f64, f64)> {
    use std::cell::RefCell;
    use std::collections::HashMap;
    thread_local! {
        /// Delt av alle dokumentene på tråden. Svaret avhenger bare av uttrykket med verdiene satt
        /// inn og av tidsgrensen motoren har fått, og begge står i nøkkelen.
        static HOLES: RefCell<HashMap<HoleKey, Holes>> =
            RefCell::new(HashMap::new());
    }
    // I grader er grensen til `sin(x)/x` i 0 `π/180`, som i grafen.
    let body = if state.degrees { crate::angles::radian_form(body) } else { body.clone() };
    let bound = Expr::Assign {
        name: String::new(),
        params: Some(vec![var.to_owned()]),
        pieces: vec![Piece::plain(body)],
    };
    let written = symbolic::written_out(&bound, &symbolic::StateLookup(state));
    // `g(x) + 1` med `g(x) := Forenkle(x^2/x)` har hullet til `x^2/x`.
    let Some(body) = written.assigned_value().map(symbolic::without_rewrites) else {
        return Vec::new();
    };
    let mut values = Vec::new();
    for name in body.free_symbols().into_iter().filter(|n| n != var) {
        let Ok(value) = eval_f64(&Expr::Symbol(name.clone()), env) else { return Vec::new() };
        let Some(number) = setika_expr::Number::decimal(value) else { return Vec::new() };
        values.push((name, Expr::Number(number)));
    }
    let known = symbolic::substitute(&body, &values);
    let key = (setika_expr::to_text(&known), var.to_owned(), setika_cas::time_limit());
    if let Some(found) = HOLES.with(|h| h.borrow().get(&key).cloned()) {
        return found;
    }
    let found = setika_cas::holes(&known, var);
    // En avbrutt jobb gir opp underveis og kan ha mistet hull.
    if setika_cas::calculation_cancelled() {
        return found;
    }
    HOLES.with(|h| {
        let mut h = h.borrow_mut();
        // Et lite minne: gliderne gir nye uttrykk hele tiden.
        if h.len() > 256 {
            h.clear();
        }
        h.insert(key, found.clone());
    });
    found
}

fn same_end(a: &GraphEnd, b: &GraphEnd) -> bool {
    a.closed == b.closed
        && (a.x - b.x).abs() <= 1e-9 * b.x.abs().max(1.0)
        && (a.y - b.y).abs() <= 1e-9 * b.y.abs().max(1.0)
}

/// Det nærmeste punktet på polylinjen gjennom `points` (avstand og punkt), innenfor `tolerance`.
fn nearest_of(
    points: &mut dyn Iterator<Item = Point2>,
    p: Point2,
    tolerance: f64,
) -> Option<(f64, Point2)> {
    let mut last: Option<Point2> = None;
    let mut best: Option<(f64, Point2)> = None;
    for q in points {
        if !q.is_finite() {
            last = None;
            continue;
        }
        let (d, at) = match last {
            Some(from) => {
                let side = geom::segment(from, q);
                (side.distance(p), side.at(side.project(p)))
            }
            None => (q.distance(p), q),
        };
        if best.is_none_or(|(b, _)| d < b) {
            best = Some((d, at));
        }
        last = Some(q);
    }
    best.filter(|(d, _)| *d <= tolerance)
}

/// Prøvene langs grafen rundt `p` som treffsøket forbinder.
fn graph_samples(g: &Graph<'_>, env: &GeoEnv<'_>, p: Point2, tolerance: f64) -> Vec<Point2> {
    // Prøver på hver side av en pol eller et hull forbindes ikke: midtverdien må ligge mellom
    // endene, med slingringsmonn for en topp og for treffavstanden.
    let mut samples: Vec<Point2> = Vec::with_capacity(64);
    for i in 0..=32 {
        let x = p.x + tolerance * (f64::from(i) / 16.0 - 1.0);
        let q = Point2::new(x, g.at(env, x));
        if let Some(a) = samples.last().copied().filter(|a| a.is_finite() && q.is_finite()) {
            let middle = g.at(env, f64::midpoint(a.x, q.x));
            let slack = 0.5 * (q.y - a.y).abs() + tolerance;
            if !(middle >= a.y.min(q.y) - slack && middle <= a.y.max(q.y) + slack) {
                samples.push(Point2::new(f64::NAN, f64::NAN));
            }
        }
        samples.push(q);
    }
    samples
}

/// `x` for det nærmeste punktet på grafen til `id` fra `p`, innenfor `tolerance`; det klikket
/// treffer, ikke `x` under pekeren (en bratt graf kan treffes langt til siden for punktet).
pub(crate) fn nearest_x(state: &State, id: ObjectId, p: Point2, tolerance: f64) -> Option<f64> {
    let object = state.objects.get(&id).filter(|o| o.value.is_defined())?;
    let g = graph_of(object)?;
    let env = GeoEnv::new(state);
    nearest_of(&mut graph_samples(&g, &env, p, tolerance).into_iter(), p, tolerance)
        .map(|(_, at)| at.x)
}

/// Omtrentlig avstand fra `p` til et samplet objekt, når den er innenfor `tolerance`.
pub(crate) fn distance(state: &State, id: ObjectId, p: Point2, tolerance: f64) -> Option<f64> {
    let object = state.objects.get(&id).filter(|o| o.value.is_defined())?;
    let env = GeoEnv::new(state);
    let nearest =
        |points: &mut dyn Iterator<Item = Point2>| nearest_of(points, p, tolerance).map(|(d, _)| d);
    if let Some(g) = graph_of(object) {
        return nearest(&mut graph_samples(&g, &env, p, tolerance).into_iter());
    }
    if terms::is_sequence(object) {
        return sequence_distance(object, &env, p, tolerance);
    }
    let expr = object.effective_expr()?;
    match (object.kind, &object.value) {
        (ObjectKind::Equation, _) => {
            let f = super::implicit::difference(object)?;
            // Første ordens anslag: |F| / |∇F|.
            let estimate = |f: &Expr| {
                let g = super::implicit::gradient(f, &env, p, tolerance * 1e-3);
                let (value, slope) = (super::implicit::at(f, &env, p.x, p.y), g.x.hypot(g.y));
                let foot = Point2::new(
                    p.x - value * g.x / (slope * slope),
                    p.y - value * g.y / (slope * slope),
                );
                Some((value.abs() / slope, foot)).filter(|(d, _)| *d <= tolerance)
            };
            let Some(parts) = factors::parts(state, &f, PLANE) else {
                return estimate(&f).map(|(d, _)| d);
            };
            let near = |part: &Part| {
                if let Some(only) = factors::only_point(&part.expr, &env) {
                    return Some((only.distance(p), only)).filter(|(d, _)| *d <= tolerance);
                }
                estimate(&part.expr)
            };
            parts
                .iter()
                .filter_map(|part| {
                    near(part).filter(|(_, q)| part.admits(&env, [q.x, q.y, 0.0], PLANE))
                })
                .map(|(d, _)| d)
                .min_by(f64::total_cmp)
        }
        (ObjectKind::Curve, _) if crate::ode::is_call(expr) => {
            crate::ode::distance(state, expr, p, tolerance)
        }
        (ObjectKind::Curve, GeoValue::Curve { from, to }) => {
            let c = expression::plane_curve(expr)?;
            let view = Viewport {
                xmin: p.x - tolerance,
                xmax: p.x + tolerance,
                ymin: p.y - tolerance,
                ymax: p.y + tolerance,
                px_width: 1.0,
                px_height: 1.0,
            };
            let (from, to) = drawn_range(&c, &env, curve_ends(expr, *from, *to), &view);
            nearest(&mut (0..=CURVE_PROBES).map(|i| {
                let t = from + (to - from) * f64::from(i) / f64::from(CURVE_PROBES);
                let [x, y, _] = curve_at(&c, &env, t);
                Point2::new(x, y)
            }))
        }
        _ => None,
    }
}

/// Avstanden fra `p` til det nærmeste leddet i en følge, eller til grafen der en bit er
/// definert på tallinja.
fn sequence_distance(
    object: &GeoObject,
    env: &GeoEnv<'_>,
    p: Point2,
    tolerance: f64,
) -> Option<f64> {
    let (var, pieces) = terms::parts(object)?;
    let near = |piece: &Piece| {
        if terms::is_discrete(piece, var) {
            let range = (p.x - tolerance, p.x + tolerance);
            let found = terms::terms(piece, var, env, range, CURVE_PROBES as usize);
            return found.iter().map(|q| q.distance(p)).min_by(f64::total_cmp);
        }
        let g = Graph::Piecewise { var, pieces: std::slice::from_ref(piece) };
        nearest_of(&mut graph_samples(&g, env, p, tolerance).into_iter(), p, tolerance)
            .map(|(d, _)| d)
    };
    pieces.iter().filter_map(near).filter(|d| *d <= tolerance).min_by(f64::total_cmp)
}

/// Definisjoner som gir et punkt på en graf: slaget (med typen til et ekstremalpunkt, så et
/// toppunkt ikke er det samme som et ekstremalpunkt på samme sted, D382) og grafen.
pub(crate) fn graph_point(
    def: &Definition,
) -> Option<(std::mem::Discriminant<Definition>, Option<crate::Turn>, ObjectId)> {
    let kind = std::mem::discriminant(def);
    match def {
        Definition::Extremum { object, turn, .. } => Some((kind, Some(*turn), *object)),
        Definition::Root { object, .. } | Definition::YIntercept { object } => {
            Some((kind, None, *object))
        }
        Definition::GraphIntersection { a, .. } => Some((kind, None, *a)),
        _ => None,
    }
}
