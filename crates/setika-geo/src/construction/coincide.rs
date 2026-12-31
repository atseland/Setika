//! Om to figurer faller sammen. Flyttallene kan bare si nei; ligger figurene så tett at de ikke skilles,
//! avgjør måten de er laget på eller tallene slik de er skrevet, og ellers er svaret ukjent (#278).

use super::{Construction, State};
use crate::alongside::{End, Reach, Shared, overlap, slack};
use crate::expression::{Related, measured, parallel_by_construction};
use crate::geom::Linear;
use crate::graph::{
    LINE_DEPTH, argument_id, exact_equation, exact_image, given_point, line_coefficients,
    replace_symbol, replace_y,
};
use crate::space::exact::{bin, is_zero, worked_out};
use crate::{ConicShape, ConicType, Definition, GeoObject, GeoValue, ObjectId};
use setika_expr::BinaryOp::{Add, Div, Mul, Sub};
use setika_expr::{EmptyEnv, Expr, eval_f64};
use std::collections::BTreeSet;

impl Construction {
    /// Står objektet `id` på objekter som faller sammen (like linjer, kjeglesnitt eller plan, en linje i
    /// et plan), enten de har navn eller er skrevet rett inn? Da har en skjæring av dem ingen verdi
    /// fordi de har felles punkter overalt, ikke fordi de ikke møtes (E160).
    pub fn rests_on_coinciding(&self, id: ObjectId) -> Related {
        let Some(object) = self.get(id) else { return Related::No };
        if let Some(found) = self.curve_crossing(id) {
            return found.overlap.into();
        }
        let pair = |state: &State, parents: &[ObjectId]| match parents {
            &[a, b] => match (state.get(a), state.get(b)) {
                (Ok(a), Ok(b)) => coinciding(state, a, b),
                _ => Related::No,
            },
            _ => Related::No,
        };
        match &object.definition {
            Definition::Inline(def) => crate::inline::plain(&self.state, def)
                .map_or(Related::No, |(scratch, plain)| pair(&scratch, &plain.object_parents())),
            // I rommet står kallet som et uttrykk, med argumentene slik de er skrevet.
            Definition::Expression(e) => match e.assigned_value().unwrap_or(e) {
                Expr::Call { args, .. } => crate::space::coinciding(&self.state, args),
                _ => Related::No,
            },
            _ => pair(&self.state, object.parents()),
        }
    }
}

impl Construction {
    /// Endepunktet to linjestykker eller stråler på samme linje møtes i, når `id` er skjæringen mellom
    /// dem: punktet det er laget av, og koordinatene slik de er skrevet.
    pub fn shared_end(&self, id: ObjectId) -> Option<(Option<ObjectId>, Option<Vec<Expr>>)> {
        let end = |state: &State, a: &ObjectId, b: &ObjectId| match alongside(
            state,
            state.get(*a).ok()?,
            state.get(*b).ok()?,
        )? {
            Shared::Point(end) => Some((end.key, end.exact)),
            _ => None,
        };
        match &self.get(id)?.definition {
            Definition::Intersection { a, b, .. } => end(&self.state, a, b),
            Definition::Inline(def) if def.tool() == "Intersection" => {
                match crate::inline::plain(&self.state, def)? {
                    (scratch, Definition::Intersection { a, b, .. }) => end(&scratch, &a, &b),
                    _ => None,
                }
            }
            _ => None,
        }
    }
}

/// Det to kurver har felles når de ligger på samme linje: linjer og linjestykker med ender, eller en
/// linje i et kjeglesnitt som er to linjer (`x² - y² = 0`), eller to slike med en linje felles. `None` når de møtes som andre kurver.
pub(crate) fn shared(state: &State, a: &GeoObject, b: &GeoObject) -> Option<Shared<ObjectId>> {
    let within = || match (straight(&a.value), straight(&b.value)) {
        (Some(line), None) => within_conic(state, (a, line), b),
        (None, Some(line)) => within_conic(state, (b, line), a),
        (None, None) => common_line(state, a, b),
        _ => None,
    };
    alongside(state, a, b).or_else(within)
}

/// Er linjen en del av kjeglesnittet? Da er likningen 0 = 0 når linjen settes inn (#281). Er
/// kjeglesnittet to linjer, holder det at den er den ene.
fn within_conic(
    state: &State,
    (object, line): (&GeoObject, Linear),
    conic: &GeoObject,
) -> Option<Shared<ObjectId>> {
    let GeoValue::Conic(c) = &conic.value else { return None };
    if !seen_within(line, c) {
        return None;
    }
    let exact = || {
        let curve = exact_equation(state, conic.id)?;
        let [a, b, c] = line_coefficients(state, object.id, LINE_DEPTH)?;
        let upright = is_zero(&b)?;
        let (along, across) = if upright { (&b, &a) } else { (&a, &b) };
        for t in [0, 1, 2].map(Expr::int) {
            let rest = bin(Add, &bin(Mul, along, &t), &c);
            let other = Expr::negate(bin(Div, &rest, across));
            let (x, y) = if upright { (other, t) } else { (t, other) };
            if !is_zero(&replace_y(&replace_symbol(&curve, "x", &x), &y))? {
                return Some(false);
            }
        }
        Some(true)
    };
    match exact() {
        Some(true) => Some(Shared::Stretch),
        Some(false) => None,
        None => Some(Shared::Unknown),
    }
}

/// Ser det i figuren ut som linjen er en del av kjeglesnittet?
fn seen_within(line: Linear, c: &crate::Conic) -> bool {
    let size = c.q.iter().fold(0.0, |m: f64, v| m.max(v.abs()));
    // En likning av andre grad i parameteren er 0 overalt når den er det tre steder.
    [0.0, 0.5, 1.0].into_iter().all(|t| {
        let p = line.at(t);
        let far = 1.0 + p.x.abs().max(p.y.abs());
        crate::conic::value_at(&c.q, p).abs() <= 1e-9 * size * far * far
    })
}

/// Har to kjeglesnitt som er rette linjer, en linje felles (`x² - y² = 0` og `(y - x)(x - 1) = 0`)?
/// Likningene har da en felles faktor (#282). Er de samme kurve, svarer [`same_curve`].
fn common_line(state: &State, a: &GeoObject, b: &GeoObject) -> Option<Shared<ObjectId>> {
    let (GeoValue::Conic(p), GeoValue::Conic(q)) = (&a.value, &b.value) else { return None };
    let (ConicShape::Lines(lines), ConicShape::Lines(_)) = (&p.shape, &q.shape) else {
        return None;
    };
    if !lines.iter().any(|line| seen_within(line.linear(), q)) {
        return None;
    }
    let written = |o: &GeoObject| coefficients(&exact_equation(state, o.id)?);
    let exact = || common_factor(&written(a)?, &written(b)?);
    match exact() {
        Some(true) => Some(Shared::Stretch),
        Some(false) => None,
        None => Some(Shared::Unknown),
    }
}

/// Har de to likningene av andre grad en felles faktor? Det har de når resultanten i `y` er null for
/// alle `x`. `x` skyves først til `x + s·y`, så begge har et ledd med `y²`.
fn common_factor(f: &[Expr; 6], g: &[Expr; 6]) -> Option<bool> {
    let sum = |terms: &[Expr]| terms.iter().skip(1).fold(terms[0].clone(), |s, t| bin(Add, &s, t));
    let times = |k: &Expr, n: i64| bin(Mul, k, &Expr::int(n));
    // Leddene med y², y og 1, for `x = at`.
    let in_y = |[a, b, c, d, e, f]: &[Expr; 6], s: i64, at: i64| {
        [
            sum(&[times(a, s * s), times(b, s), c.clone()]),
            sum(&[times(a, 2 * s * at), times(b, at), times(d, s), e.clone()]),
            sum(&[times(a, at * at), times(d, at), f.clone()]),
        ]
    };
    // Et andregradsuttrykk i `s` som ikke er null, er det høyst to steder.
    let mut turned = None;
    for s in 0..5 {
        if !is_zero(&in_y(f, s, 0)[0])? && !is_zero(&in_y(g, s, 0)[0])? {
            turned = Some(s);
            break;
        }
    }
    let s = turned?;
    let cross = |p: &Expr, q: &Expr, r: &Expr, t: &Expr| bin(Sub, &bin(Mul, p, q), &bin(Mul, r, t));
    // Resultanten har grad fire i `x`, så fem nullpunkter er alle.
    for at in -2..=2 {
        let ([p2, p1, p0], [q2, q1, q0]) = (in_y(f, s, at), in_y(g, s, at));
        let ends = cross(&p2, &q0, &p0, &q2);
        let resultant = cross(&ends, &ends, &cross(&p2, &q1, &p1, &q2), &cross(&p1, &q0, &p0, &q1));
        if !is_zero(&resultant)? {
            return Some(false);
        }
    }
    Some(true)
}

/// Har de to objektene i planet felles punkter overalt?
fn coinciding(state: &State, a: &GeoObject, b: &GeoObject) -> Related {
    if let Some(shared) = shared(state, a, b) {
        return match shared {
            Shared::Stretch => Related::Yes,
            Shared::Unknown => Related::Unknown,
            Shared::Nothing | Shared::Point(_) => Related::No,
        };
    }
    let near = near(&a.value, &b.value);
    if near == Some(false) {
        return Related::No;
    }
    same_curve(state, a, b, near.is_some())
}

/// Er de to den samme kurven, eller ligger de på samme linje? Avgjort av måten de er laget på og
/// tallene slik de er skrevet. `near` sier at figuren ikke skiller dem.
fn same_curve(state: &State, a: &GeoObject, b: &GeoObject, near: bool) -> Related {
    if a.definition == b.definition || same_line(state, a, b) {
        return Related::Yes;
    }
    let equation = |o: &GeoObject| {
        (!measured(state, o.id, &mut BTreeSet::new())).then(|| exact_equation(state, o.id))?
    };
    let exact = || Some(same_set(&coefficients(&equation(a)?)?, &coefficients(&equation(b)?)?));
    // Kjeglesnitt som bare er kjent som avrundede tall, er ikke sammenlignet.
    let unknown = if near { Related::Unknown } else { Related::No };
    exact().flatten().unwrap_or(unknown)
}

/// Hva to rette kurver på samme linje har felles, når minst én av dem har en ende. `None` når de ikke
/// ligger på samme linje, og når begge er hele linjer.
pub(crate) fn alongside(state: &State, a: &GeoObject, b: &GeoObject) -> Option<Shared<ObjectId>> {
    let (l, m) = (straight(&a.value)?, straight(&b.value)?);
    let bounded = |l: Linear| l.min.is_finite() || l.max.is_finite();
    if !(bounded(l) || bounded(m)) {
        return None;
    }
    let (u, v) = (l.dir.unit()?, m.dir.unit()?);
    let places = [l.origin, l.at(1.0), m.origin, m.at(1.0)].map(|p| [p.x, p.y]);
    let near = slack(places.iter().map(<[f64; 2]>::as_slice));
    let shortest = l.dir.norm().min(m.dir.norm());
    let turned = u.cross(v).abs();
    if turned > 1e-12 + (near - 1e-9) / shortest || u.cross(m.origin - l.origin).abs() > near {
        return None;
    }
    overlap(&[&reach(state, a, l), &reach(state, b, m)], || same_curve(state, a, b, true))
}

/// Retningen og endene til linjen, strålen eller linjestykket `object`, der `line` er verdien.
pub(crate) fn reach(state: &State, object: &GeoObject, line: Linear) -> Reach<ObjectId> {
    Reach { dir: vec![line.dir.x, line.dir.y], ends: ends(state, object, line) }
}

/// Linjen, strålen eller linjestykket.
fn straight(value: &GeoValue) -> Option<Linear> {
    match value {
        GeoValue::Vector { .. } => None,
        value => value.as_linear(),
    }
}

/// Endene til linjestykket eller strålen, i rekkefølgen til parameteren.
fn ends(state: &State, object: &GeoObject, line: Linear) -> [Option<End<ObjectId>>; 2] {
    let known = known_ends(state, object, DEPTH);
    let mut known = known.into_iter().flatten();
    [line.min, line.max].map(|t| {
        let at = t.is_finite().then(|| line.at(t))?;
        let (key, exact) = known.next().unwrap_or_default();
        Some(End { at: vec![at.x, at.y], key, exact: exact.map(Vec::from), open: false })
    })
}

type KnownEnd = (Option<ObjectId>, Option<[Expr; 2]>);

/// Punktene endene er laget av, og koordinatene slik de er skrevet.
fn known_ends(state: &State, object: &GeoObject, depth: usize) -> Option<Vec<KnownEnd>> {
    let depth = depth.checked_sub(1)?;
    let point = |state: &State, id: ObjectId| {
        let exact = (!measured(state, id, &mut BTreeSet::new())).then(|| given_point(state, id));
        (Some(id), exact.flatten())
    };
    match &object.definition {
        Definition::Segment { a, b } => Some(vec![point(state, *a), point(state, *b)]),
        Definition::Ray { start, .. } => Some(vec![point(state, *start)]),
        Definition::Inline(def) if matches!(def.tool(), "Segment" | "Ray") => {
            let mut scratch = state.draft();
            let count = if def.tool() == "Ray" { 1 } else { 2 };
            let ids = def.arguments().iter().take(count).map(|e| argument_id(&mut scratch, e));
            let ids = ids.collect::<Option<Vec<_>>>()?;
            Some(ids.into_iter().map(|id| point(&scratch, id)).collect())
        }
        _ => exact_image(state, object, |scratch, of| {
            let ends = known_ends(scratch, scratch.objects.get(&of)?, depth)?;
            Some(ends.into_iter().map(|(_, exact)| exact).collect())
        })
        .map(|ends| ends.into_iter().map(|exact| (None, exact)).collect()),
    }
}

/// Kan flyttallene skille figurene? `None` for kjeglesnitt som ikke er sirkler; der avgjør tallene i
/// likningen.
fn near(a: &GeoValue, b: &GeoValue) -> Option<bool> {
    // Avrundingen i koordinatene, ikke en toleranse som vokser med avstanden fra origo.
    let rounding = |p: crate::geom::Point2, q: crate::geom::Point2| {
        let size = |o: crate::geom::Point2| o.x.abs().max(o.y.abs());
        16.0 * f64::EPSILON * size(p).max(size(q))
    };
    // En sirkel skrevet som likning (`x^2 + y^2 = 4`).
    let circle = |v: &GeoValue| match v {
        GeoValue::Circle { center, radius } => Some((*center, *radius)),
        GeoValue::Conic(k) if k.kind() == ConicType::Circle => match k.shape {
            ConicShape::Ellipse { center, a, .. } => Some((center, a)),
            _ => None,
        },
        // En bue ligger på sirkelen sin.
        GeoValue::Arc(arc) => Some((arc.center, arc.radius)),
        _ => None,
    };
    if let (GeoValue::Arc(p), GeoValue::Arc(q)) = (a, b) {
        let shared = crate::compute::curves::shared_on_circle(p, q);
        return Some(shared.is_some_and(|shared| shared.is_none()));
    }
    if let (Some(p), Some(q)) = (circle(a), circle(b)) {
        return Some(crate::compute::curves::same_circle(p, q));
    }
    match (a, b) {
        (GeoValue::Conic(_), GeoValue::Conic(_)) => None,
        (GeoValue::Line(a), GeoValue::Line(b)) => {
            let (a, b) = (a.linear(), b.linear());
            let (Some(u), Some(v)) = (a.dir.unit(), b.dir.unit()) else { return Some(false) };
            let apart = u.cross(b.origin - a.origin).abs();
            Some(u.cross(v).abs() <= 1e-12 && apart <= 1e-9 + rounding(a.origin, b.origin))
        }
        _ => Some(false),
    }
}

/// `[A, B, C, D, E, F]` i `A·x² + B·xy + C·y² + D·x + E·y + F`.
pub(crate) fn coefficients(e: &Expr) -> Option<[Expr; 6]> {
    let at = |x: i64, y: i64| {
        worked_out(&replace_y(&replace_symbol(e, "x", &Expr::int(x)), &Expr::int(y)))
    };
    let half = |e: &Expr| bin(Div, e, &Expr::int(2));
    let f = at(0, 0)?;
    let along = |plus: Expr, minus: Expr| {
        let square = bin(Sub, &half(&bin(Add, &plus, &minus)), &f);
        (square, half(&bin(Sub, &plus, &minus)))
    };
    let (a, d) = along(at(1, 0)?, at(-1, 0)?);
    let (c, e_) = along(at(0, 1)?, at(0, -1)?);
    let rest = [&a, &c, &d, &e_, &f].into_iter().fold(at(1, 1)?, |sum, k| bin(Sub, &sum, k));
    Some([a, rest, c, d, e_, f])
}

/// Er de to likningene samme kurve? `Unknown` når kurvene ligger så tett at figuren ikke kan ha funnet
/// det de har felles.
fn same_set(f: &[Expr; 6], g: &[Expr; 6]) -> Option<Related> {
    let mut pivot = None;
    for (i, e) in f.iter().enumerate() {
        if !is_zero(e)? {
            pivot = Some(i);
            break;
        }
    }
    let i = pivot?;
    // De like leddene står i samme forhold når alle disse er 0.
    let mut apart = Vec::new();
    for j in 0..6 {
        let off = bin(Sub, &bin(Mul, &f[i], &g[j]), &bin(Mul, &f[j], &g[i]));
        if !is_zero(&off)? {
            apart.push(j);
        }
    }
    Some(match apart.as_slice() {
        [] => Related::Yes,
        // Bare konstantleddet er ulikt: parallelle linjer og sirkler med samme sentrum møtes aldri.
        [5] => Related::No,
        _ => match close(f, g) {
            Some(false) => Related::No,
            _ => Related::Unknown,
        },
    })
}

/// Er likningene like når tallene er rundet av?
fn close(f: &[Expr; 6], g: &[Expr; 6]) -> Option<bool> {
    let scaled = |k: &[Expr; 6]| {
        let k = k.each_ref().map(|e| eval_f64(e, &EmptyEnv).unwrap_or(f64::NAN));
        let top = k.into_iter().fold(0.0, |m: f64, v| if v.abs() > m.abs() { v } else { m });
        k.map(|v| v / top)
    };
    let (f, g) = (scaled(f), scaled(g));
    let known = f.iter().chain(&g).all(|v| v.is_finite());
    known.then(|| f.iter().zip(g).all(|(a, b)| (a - b).abs() <= 1e-9))
}

/// Er linjene den samme fordi de er laget slik: en parallell til linjen gjennom et punkt på den, eller
/// en linje gjennom to punkter på den?
fn same_line(state: &State, a: &GeoObject, b: &GeoObject) -> bool {
    if straight(&a.value).is_none() || straight(&b.value).is_none() {
        return false;
    }
    let shared = |from: &GeoObject, to: &GeoObject| {
        points(from).into_iter().filter(|p| lies_on(state, *p, to, DEPTH)).count()
    };
    let (ab, ba) = (shared(a, b), shared(b, a));
    ab.max(ba) == 2 || ab.max(ba) == 1 && parallel_by_construction(state, a.id, b.id)
}

/// Punktene linjen, linjestykket eller strålen er laget av.
fn points(line: &GeoObject) -> Vec<ObjectId> {
    match &line.definition {
        Definition::LineThrough { a, b }
        | Definition::Segment { a, b }
        | Definition::Ray { start: a, through: b }
            if a != b =>
        {
            vec![*a, *b]
        }
        Definition::Parallel { point, .. } | Definition::Perpendicular { point, .. } => {
            vec![*point]
        }
        _ => Vec::new(),
    }
}

/// Grensen for hvor mange punkter på rad det letes gjennom.
const DEPTH: usize = 8;

fn lies_on(state: &State, point: ObjectId, line: &GeoObject, depth: usize) -> bool {
    let Some(depth) = depth.checked_sub(1) else { return false };
    if points(line).contains(&point) {
        return true;
    }
    match state.get(point).map(|p| &p.definition) {
        Ok(Definition::PointOnObject { object, .. }) => *object == line.id,
        Ok(Definition::Intersection { a, b, .. }) => [a, b].contains(&&line.id),
        Ok(Definition::Midpoint { a, b }) => {
            lies_on(state, *a, line, depth) && lies_on(state, *b, line, depth)
        }
        _ => false,
    }
}
