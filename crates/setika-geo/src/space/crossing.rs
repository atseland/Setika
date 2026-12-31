//! Punktene en kurve i rommet har felles med et plan, en flate, en kule eller en annen kurve. En kurve
//! uten definisjonsmengde går over alle parameterverdier: da løses likningen i parameteren eksakt når
//! det går, og ellers sier svaret hvilket område det er lett i (#272).
//!
//! Likningen løses med de eksakte tallene i flaten ([`exact`]). Med flyttall ville en tangent bommet,
//! eller truffet to steder. Er bare flyttallene kjent, eller søkes det numerisk, sier
//! [`Hits::undecided`] fra når de ikke kan skille en tangering fra to punkter eller ingen.

use setika_expr::{BinaryOp, BindVar, EmptyEnv, Expr, Number, eval_f64};
use setika_space::{Kind3, Point3, Vec3};

use super::command::{Args, Ty, arguments, find_intersection, type_of};
use super::exact::{self, InFigure, Reader, Thing};
use crate::construction::State;
use crate::expression::{self, GeoEnv};
use crate::search;
use crate::symbolic;

/// Punktene kurven har felles med det andre, etter stigende parameter.
#[derive(Default)]
pub(crate) struct Hits {
    pub points: Vec<Point3>,
    /// Parameteren på (den første) kurven i hvert punkt, når den er løsningen av en likning.
    at: Vec<f64>,
    /// Løsningene som er funnet eksakt underveis, med tallet hver av dem er.
    roots: Vec<(f64, Expr)>,
    /// Parameteren og området punktene er fra, når det kan finnes flere utenfor.
    pub searched: Option<(String, f64, f64)>,
    /// Kurven ligger i det andre, så de har felles punkter overalt.
    pub overlap: bool,
    /// Tallene ligger for tett til å avgjøre hvor mange punkter det er.
    pub undecided: bool,
}

impl Hits {
    fn undecided() -> Self {
        Hits { undecided: true, ..Hits::default() }
    }

    fn overlap() -> Self {
        Hits { overlap: true, ..Hits::default() }
    }
}

/// Et navn i likningen som løses. Søket løser for `x`, og en annen kurve får `y`.
const FIRST: &str = "x";
const SECOND: &str = "y";

/// Koordinatene til et punkt, som uttrykk.
type Triple = [Expr; 3];

/// Kurven i et argument: koordinatene, parameteren og området den er gitt i.
struct Curve {
    components: Triple,
    param: String,
    ends: [f64; 2],
    /// Endene slik de er skrevet.
    bounds: Option<[Expr; 2]>,
    /// Endene eleven ikke har skrevet.
    free: [bool; 2],
    /// Endene som ikke er med.
    open: [bool; 2],
}

impl Curve {
    fn read(state: &State, arg: &Expr) -> Option<Self> {
        let expr = written(state, arg)?;
        let env = GeoEnv::new(state);
        let Kind3::ParametricCurve { components, param, range } = super::kind3(state, expr, &env)?
        else {
            return None;
        };
        let ends = match &range {
            Some([lo, hi]) => [eval_f64(lo, &env).ok()?, eval_f64(hi, &env).ok()?],
            None => crate::graph::reach::standard().into(),
        };
        let [lo, hi] = ends;
        (lo.is_finite() && hi.is_finite() && lo < hi).then(|| Curve {
            components,
            param,
            ends,
            bounds: range,
            free: expression::free_ends(expr),
            open: expression::open_ends(expr),
        })
    }

    fn at(&self, env: &GeoEnv<'_>, t: f64) -> Vec3 {
        Vec3::from(super::curve_at(&self.components, &self.param, env, t))
    }

    fn is_free(&self) -> bool {
        self.free != [false; 2]
    }

    /// Er `t`, funnet numerisk, i definisjonsmengden? Et treff på en åpen grense er utenfor; et treff
    /// tett ved grensen er på den når punktet er det samme.
    fn holds(&self, env: &GeoEnv<'_>, t: f64) -> bool {
        let [l, h] = self.ends;
        let edge = 1e-7 * (h - l);
        (0..2).all(|i| {
            let inwards = if i == 0 { t - l } else { h - t };
            if self.free[i] || inwards >= edge {
                return true;
            }
            let (at, end) = (self.at(env, t), self.at(env, self.ends[i]));
            let same = at.distance(end) <= 1e-9 * (1.0 + end.length());
            if same { !self.open[i] && inwards >= -edge } else { inwards > 0.0 }
        })
    }

    /// Grensen `i` i radianer, med navnene satt inn. `None` når den bare er kjent som flyttall.
    fn bound(&self, state: &State, i: usize) -> Option<Expr> {
        exact::written(state, &self.bounds.as_ref()?[i])
    }

    /// Er løsningen `t` i definisjonsmengden? `is_end` sier om grensen selv er en løsning; er den det,
    /// er det den når `t` er den nærmeste (`nearest`). `None` når flyttallene ikke skiller dem.
    fn includes(
        &self,
        t: f64,
        nearest: impl Fn(f64) -> bool,
        is_end: impl Fn(usize) -> Option<bool>,
    ) -> Option<bool> {
        for (i, end) in self.ends.into_iter().enumerate() {
            let inwards = if i == 0 { t - end } else { end - t };
            if self.free[i] || inwards > 1e-7 * (1.0 + end.abs()) {
                continue;
            }
            if inwards < -1e-7 * (1.0 + end.abs()) {
                return Some(false);
            }
            let noise = 8.0 * f64::EPSILON * t.abs().max(end.abs());
            let on_end = match is_end(i) {
                Some(on) => on && nearest(end),
                None if inwards.abs() <= noise => true,
                None if inwards.abs() <= 1e-9 * (1.0 + end.abs()) => return None,
                None => false,
            };
            match (on_end, inwards.abs() <= noise) {
                (true, _) if self.open[i] => return Some(false),
                (true, _) => {}
                (false, true) => return None,
                (false, false) if inwards < 0.0 => return Some(false),
                (false, false) => {}
            }
        }
        Some(true)
    }

    /// Finnes alle koordinatene for `root`, slik de er skrevet? `(t^2 - 2)/(t^2 - 2)` har et hull i
    /// `sqrt(2)`, også når flyttallet der er 1.
    fn exists_at(&self, state: &State, root: &Expr) -> bool {
        let at = [(FIRST.to_owned(), root.clone())];
        self.written(state).iter().all(|c| setika_cas::undefined_where(c, &at, false).is_empty())
    }

    /// Er det bevist at koordinatene finnes for alle parameterverdier?
    fn exists_everywhere(&self, state: &State) -> bool {
        self.written(state).iter().all(|c| setika_cas::defined_everywhere(c, FIRST))
    }

    /// Koordinatene i [`FIRST`] med navnene satt inn.
    fn written(&self, state: &State) -> Triple {
        self.renamed(FIRST).map(|c| exact::written(state, &c).unwrap_or(exact::floats(state, &c)))
    }

    /// Koordinatene for `root`, regnet eksakt. `None` når noe i dem bare er kjent som flyttall.
    fn exact_at(&self, state: &State, root: &Expr) -> Option<Triple> {
        let at = [(FIRST.to_owned(), root.clone())];
        let items = self.renamed(FIRST).map(|c| {
            let value = symbolic::substitute(&exact::written(state, &c)?, &at);
            exact::worked_out(&value).filter(|v| v.free_symbols().is_empty())
        });
        items.into_iter().collect::<Option<Vec<_>>>()?.try_into().ok()
    }

    /// Koordinatene med parameteren byttet mot `name`.
    fn renamed(&self, name: &str) -> Triple {
        let to = [(self.param.clone(), Expr::symbol(name))];
        self.components.each_ref().map(|c| symbolic::substitute(c, &to))
    }

    /// Området det ble lett i, når eleven ikke har skrevet begge endene.
    fn searched(&self) -> Option<(String, f64, f64)> {
        self.is_free().then(|| (self.param.clone(), self.ends[0], self.ends[1]))
    }
}

/// Uttrykket et argument står for: definisjonen av navnet, eller det som er skrevet.
fn written<'a>(state: &'a State, arg: &'a Expr) -> Option<&'a Expr> {
    match arg {
        Expr::Symbol(name) => state.by_name(name).ok()?.effective_expr(),
        written => Some(written),
    }
}

/// Punktene i `Skjæring(a, b)`, der ett av argumentene er en kurve. `None` når en av dem ikke er
/// definert.
pub(super) fn hits(a: &Args<'_>) -> Option<Hits> {
    let i = usize::from(type_of(a.state, &a.args[0]) != Ty::Curve);
    let curve = Curve::read(a.state, &a.args[i])?;
    if type_of(a.state, &a.args[1 - i]) == Ty::Curve {
        return two_curves(a.state, &curve, &Curve::read(a.state, &a.args[1 - i])?);
    }
    let env = GeoEnv::new(a.state);
    let at = |t| curve.at(&env, t);
    let target = surface(a, 1 - i).map(|f| Target::new(a.state, &curve, &f));
    if let Some(found) = target.as_ref().and_then(|f| solved(a.state, &curve, f)) {
        return Some(found);
    }
    let rhs = written(a.state, &a.args[1 - i])?;
    let kind = || super::kind3(a.state, rhs, &env);
    let distance: Box<dyn Fn(f64) -> f64 + '_> = if let Some(plane) = a.plane(1 - i) {
        Box::new(move |t| plane.signed_distance(at(t)))
    } else if let Some(sphere) = a.sphere(1 - i) {
        Box::new(move |t| at(t).distance(sphere.center) - sphere.radius)
    } else {
        let parent = &env;
        match kind()? {
            Kind3::FunctionSurface { z, vars } => Box::new(move |t| {
                let p = at(t);
                let x = BindVar { name: &vars[0], value: p.x, parent };
                let y = BindVar { name: &vars[1], value: p.y, parent: &x };
                p.z - eval_f64(&z, &y).unwrap_or(f64::NAN)
            }),
            Kind3::ImplicitSurface(f) => Box::new(move |t| {
                let p = at(t);
                let x = BindVar { name: "x", value: p.x, parent };
                let y = BindVar { name: "y", value: p.y, parent: &x };
                let z = BindVar { name: "z", value: p.z, parent: &y };
                eval_f64(&f, &z).unwrap_or(f64::NAN)
            }),
            Kind3::ParametricSurface { components: c, params, ranges: Some([r, s]) } => {
                let interval = |[l, h]: [Expr; 2]| {
                    let (l, h) = (eval_f64(&l, parent).ok()?, eval_f64(&h, parent).ok()?);
                    (l.is_finite() && h.is_finite() && l < h).then_some([l, h])
                };
                let found = param_hits(
                    &at,
                    curve.ends,
                    interval(r)?,
                    Some(interval(s)?),
                    &|u, v| {
                        let first = BindVar { name: &params[0], value: u, parent };
                        let second = BindVar { name: &params[1], value: v, parent: &first };
                        Vec3::from(c.each_ref().map(|e| eval_f64(e, &second).unwrap_or(f64::NAN)))
                    },
                    &|t, _| curve.holds(&env, t),
                );
                return Some(Hits { searched: curve.searched(), ..found });
            }
            _ => return None,
        }
    };
    let [lo, hi] = curve.ends;
    // Varier avstanden mellom prøvene så en periodisk kurve ikke alltid treffes i samme fase.
    if (0..=16).all(|k| distance(lo + (hi - lo) * (f64::from(k) / 16.0).powf(1.5)).abs() < 1e-12) {
        return Some(Hits::overlap());
    }
    let roots = setika_num::roots_in_checked(&distance, lo, hi, &|_| false).points;
    let roots: Vec<f64> = roots.into_iter().filter(|t| distance(*t).abs() < 1e-7).collect();
    let known = target.as_ref().is_some_and(|f| f.exact.is_some());
    if touches_unseen(&distance, &at, [lo, hi], &roots, noise(known)) {
        return Some(Hits { searched: curve.searched(), ..Hits::undecided() });
    }
    let found = match &target {
        Some(target) => place(a.state, &curve, target, &roots),
        None => {
            let held = roots.into_iter().filter(|t| curve.holds(&env, *t)).map(at);
            Hits { points: apart(held.filter(|p| p.is_finite())), ..Hits::default() }
        }
    };
    Some(Hits { searched: curve.searched(), ..found })
}

/// Er avstanden nesten null et sted uten en rot, eller er to røtter så tett at de kan være én
/// tangering? Avstanden er regnet med flyttall og avgjør det ikke.
fn touches_unseen(
    distance: &dyn Fn(f64) -> f64,
    at: &dyn Fn(f64) -> Point3,
    [lo, hi]: [f64; 2],
    roots: &[f64],
    noise: f64,
) -> bool {
    const STEPS: usize = 2000;
    let close = |a: f64, b: f64| (a - b).abs() <= 1e-6 * (1.0 + a.abs());
    let mut sorted = roots.to_vec();
    sorted.sort_by(f64::total_cmp);
    if sorted.windows(2).any(|w| close(w[0], w[1])) {
        return true;
    }
    let step = (hi - lo) / STEPS as f64;
    let size = |t: f64| distance(t).abs();
    let samples: Vec<f64> = (0..=STEPS).map(|k| size(lo + step * k as f64)).collect();
    (0..=STEPS).any(|k| {
        let here = samples[k];
        let below = |other: Option<&f64>| other.is_none_or(|o| o.is_nan() || here <= *o);
        if !here.is_finite()
            || !below(k.checked_sub(1).map(|k| &samples[k]))
            || !below(samples.get(k + 1))
        {
            return false;
        }
        // Det minste i nabolaget, ved å dele det i tre.
        let middle = lo + step * k as f64;
        let (mut l, mut h) = ((middle - step).max(lo), (middle + step).min(hi));
        if roots.iter().any(|t| (l..=h).contains(t)) {
            return false;
        }
        for _ in 0..80 {
            let third = (h - l) / 3.0;
            let (p, q) = (l + third, h - third);
            if size(p) <= size(q) || size(q).is_nan() { h = q } else { l = p }
        }
        let t = f64::midpoint(l, h);
        size(t).min(here) <= noise * (1.0 + at(t).length())
    })
}

/// Hvor nær null en avstand kan være uten at flyttallene avgjør det. Et mål i figuren er mindre
/// nøyaktig enn et tall som er skrevet.
fn noise(known: bool) -> f64 {
    if known { 1e-12 } else { 1e-10 }
}

/// Likningen i parameteren: den er 0 der kurven treffer flaten.
struct Target {
    /// I [`FIRST`], slik søket vil ha den.
    expr: Expr,
    /// Den samme med tallene satt inn, i radianer. `None` når noen av dem bare er flyttall.
    exact: Option<Expr>,
}

impl Target {
    fn new(state: &State, curve: &Curve, surface: &Surface) -> Self {
        let [x, y, z] = curve.renamed(FIRST);
        let place = [("x".to_owned(), x), ("y".to_owned(), y), ("z".to_owned(), z)];
        let expr = symbolic::substitute(&surface.expr, &place);
        let exact = surface.exact.then(|| exact::written(state, &expr)).flatten();
        Target { expr, exact }
    }

    /// Er `at` en løsning, avgjort eksakt?
    fn is_zero_at(&self, at: &Expr) -> Option<bool> {
        let put = [(FIRST.to_owned(), at.clone())];
        exact::is_zero(&symbolic::substitute(self.exact.as_ref()?, &put))
    }

    /// Løsningen nær `t` som uttrykk.
    fn root_near(&self, t: f64) -> Option<Expr> {
        let equation = Expr::equation(self.exact.clone()?, Expr::int(0));
        let unknown = [FIRST.to_owned()];
        let found = setika_cas::solve_in(&equation, &unknown, setika_cas::Domain::Real).ok()?;
        let near = found.into_iter().filter_map(|solution| {
            let setika_cas::Solution::Values { values, exact: true, .. } = solution else {
                return None;
            };
            let [(_, value)] = values.as_slice() else { return None };
            let value = &member_near(value, t)?;
            let off = (eval_f64(value, &EmptyEnv).ok()? - t).abs();
            (off <= 1e-9 * (1.0 + t.abs())).then(|| (off, value.clone()))
        });
        near.min_by(|a, b| a.0.total_cmp(&b.0)).map(|(_, value)| value)
    }
}

/// Leddet nærmest `t` når løsningen `value` er en familie (`π/2 + k·π`), og ellers løsningen selv.
fn member_near(value: &Expr, t: f64) -> Option<Expr> {
    let names: Vec<String> = value.free_symbols().into_iter().collect();
    let [number] = names.as_slice() else { return names.is_empty().then(|| value.clone()) };
    let member = |k: Expr| symbolic::substitute(value, &[(number.clone(), k)]);
    let at = |k| eval_f64(&member(Expr::int(k)), &EmptyEnv).ok();
    let (first, step) = (at(0)?, at(1)? - at(0)?);
    let k = ((t - first) / step).round();
    (k.abs() < 1e9).then(|| member(Expr::int(k as i64)))
}

/// Punktene på kurven for løsningene `roots`: de som er i definisjonsmengden, og der alle
/// koordinatene finnes.
fn place(state: &State, curve: &Curve, target: &Target, roots: &[f64]) -> Hits {
    let env = GeoEnv::new(state);
    let mut found = Vec::new();
    let everywhere = curve.exists_everywhere(state);
    for &t in roots {
        let nearest = |end: f64| roots.iter().all(|r| (r - end).abs() >= (t - end).abs());
        let is_end = |i| target.is_zero_at(&curve.bound(state, i)?);
        match curve.includes(t, nearest, is_end) {
            Some(true) => {}
            Some(false) => continue,
            None => return Hits::undecided(),
        }
        // Med avrundede tall i flaten er den nærmeste løsningen ikke den eksakte, og flyttallet avgjør.
        if !everywhere && target.root_near(t).is_some_and(|root| !curve.exists_at(state, &root)) {
            continue;
        }
        match point_at(state, curve, &env, t, &|| target.root_near(t)) {
            Some(Some(p)) => found.push((t, p)),
            Some(None) => {}
            None => return Hits::undecided(),
        }
    }
    match apart_exactly(found) {
        Some((at, points)) => Hits { points, at, ..Hits::default() },
        None => Hits::undecided(),
    }
}

/// Punktet på kurven for løsningen `t`. `Some(None)` når en av koordinatene ikke finnes der, og
/// `None` når det ikke kan avgjøres. `root` er løsningen som uttrykk.
fn point_at(
    state: &State,
    curve: &Curve,
    env: &GeoEnv<'_>,
    t: f64,
    root: &dyn Fn() -> Option<Expr>,
) -> Option<Option<Point3>> {
    let p = curve.at(env, t);
    let step = 1e-7 * (1.0 + t.abs());
    let beside = [curve.at(env, t - step), curve.at(env, t + step)];
    let doubtful = if p.is_finite() {
        // En pol: flyttallet nær den er stort, men ikke uendelig.
        beside.iter().any(|q| !q.is_finite() || p.length() > 1e3 * (1.0 + q.length()))
    } else {
        beside.iter().any(|q| q.is_finite())
    };
    if !doubtful {
        return Some(p.is_finite().then_some(p));
    }
    // En kant av definisjonsmengden: `sqrt(t - sqrt(2))` finnes i `sqrt(2)`, `1/(t^2 - 2)` ikke.
    let exact = root().and_then(|root| {
        let items = curve.renamed(FIRST).map(|c| {
            let put = [(FIRST.to_owned(), root.clone())];
            let value = symbolic::substitute(&exact::written(state, &c)?, &put);
            let value = setika_cas::simplify(&value).ok();
            Some(value.and_then(|v| eval_f64(&v, &EmptyEnv).ok()).unwrap_or(f64::NAN))
        });
        let [x, y, z] = items;
        Some(Point3::new(x?, y?, z?))
    });
    match exact {
        Some(p) => Some(p.is_finite().then_some(p)),
        // Kanten er i flyttallet, og flyttallet finnes: det er nok.
        None if p.is_finite() && p.length() < 1e3 * (1.0 + t.abs()) => Some(Some(p)),
        None => None,
    }
}

/// Punktene hver for seg: en kurve som går gjennom det samme punktet flere ganger, gir det én gang.
fn apart(points: impl Iterator<Item = Point3>) -> Vec<Point3> {
    points.fold(Vec::new(), |mut found, p| {
        if !found.iter().any(|q: &Point3| q.distance(p) < 1e-8) {
            found.push(p);
        }
        found
    })
}

/// Som [`apart`] for løsninger av likningen, der to punkter kan ligge tett. `None` når flyttallene
/// ikke skiller dem.
#[expect(clippy::float_cmp, reason = "samme parameter er samme løsning")]
fn apart_exactly(points: Vec<(f64, Point3)>) -> Option<(Vec<f64>, Vec<Point3>)> {
    let mut found: Vec<(f64, Point3)> = Vec::new();
    for (t, p) in points {
        let noise = 1e-12 * (1.0 + t.abs()) * (1.0 + p.length());
        match found.iter().find(|(_, q)| q.distance(p) <= noise.min(1e-8)) {
            Some((s, _)) if *s != t && (s - t).abs() < 1e-6 * (1.0 + t.abs()) => return None,
            Some(_) => {}
            None => found.push((t, p)),
        }
    }
    Some(found.into_iter().unzip())
}

/// Tallet som uttrykk.
fn literal(v: f64) -> Option<Expr> {
    let size = Expr::Number(Number::decimal(v.abs())?);
    Some(if v < 0.0 { Expr::negate(size) } else { size })
}

/// Uttrykket i `x`, `y` og `z` som er 0 på en flate.
struct Surface {
    expr: Expr,
    /// Tallene er de eksakte. Ellers er de flyttallene i figuren.
    exact: bool,
}

/// Planet, kula eller flaten i argument `i`.
fn surface(a: &Args<'_>, i: usize) -> Option<Surface> {
    let is_exact = |expr| Some(Surface { expr, exact: true });
    let minus = |l: Expr, r: Expr| Expr::binary(BinaryOp::Sub, l, r);
    let rhs = written(a.state, &a.args[i])?;
    if let Expr::Equation { lhs, rhs } = rhs {
        return is_exact(minus((**lhs).clone(), (**rhs).clone()));
    }
    let axes = || ["x", "y", "z"].map(Expr::symbol);
    let plane = |n, d| minus(exact::dot(&n, &axes()), d);
    let sphere = |m, r: Expr| {
        let from_center = exact::from_to(&m, &axes());
        let squares = exact::dot(&from_center, &from_center);
        minus(squares, Expr::binary(BinaryOp::Mul, r.clone(), r))
    };
    match Reader::new(InFigure(a.state)).read(&a.args[i]) {
        Some(Thing::Plane(n, d)) => return is_exact(plane(n, d)),
        Some(Thing::Sphere(m, r)) => return is_exact(sphere(m, r)),
        _ => {}
    }
    let measured = |[x, y, z]: [f64; 3]| Some([literal(x)?, literal(y)?, literal(z)?]);
    let expr = if let Some(p) = a.plane(i) {
        plane(measured(p.normal.into())?, literal(p.d)?)
    } else if let Some(s) = a.sphere(i) {
        sphere(measured(s.center.into())?, literal(s.radius)?)
    } else {
        return match super::kind3(a.state, rhs, &GeoEnv::new(a.state))? {
            Kind3::FunctionSurface { z, vars: [u, v] } => {
                let z = symbolic::substitute(&z, &[(u, Expr::symbol("x")), (v, Expr::symbol("y"))]);
                is_exact(minus(Expr::symbol("z"), z))
            }
            Kind3::ImplicitSurface(f) => is_exact(f),
            _ => None,
        };
    };
    Some(Surface { expr, exact: false })
}

/// Hvor mange ganger området dobles for å finne et punkt når kurven har uendelig mange.
const DOUBLINGS: i32 = 17;

/// Treffene av likningen løst for parameteren. `None` når den ikke lar seg løse for alle
/// parameterverdier, eller når tallene i den er avrundet: da kan den ikke avgjøre en tangering.
fn solved(state: &State, curve: &Curve, target: &Target) -> Option<Hits> {
    if target.exact.is_none() && !curve.is_free() {
        return None;
    }
    let found = search::roots_or_error(state, &target.expr).ok()?;
    if found.everywhere {
        return Some(Hits::overlap());
    }
    if !found.complete || found.stretch.is_some() || found.searched.is_some() {
        return None;
    }
    if !curve.is_free() && found.approximate {
        return None;
    }
    let all =
        |found: &setika_cas::GraphPoints| found.points.iter().map(|p| p.x).collect::<Vec<_>>();
    if target.exact.is_none() || found.approximate {
        let env = GeoEnv::new(state);
        let equation = exact::floats(state, &target.expr);
        let distance =
            |t: f64| eval_f64(&equation, &BindVar { name: FIRST, value: t, parent: &env });
        let distance = |t: f64| distance(t).unwrap_or(f64::NAN);
        let roots = all(&found.in_view(curve.ends.into()));
        let noise = noise(target.exact.is_some());
        if touches_unseen(&distance, &|t| curve.at(&env, t), curve.ends, &roots, noise) {
            return Some(Hits::undecided());
        }
    }
    if found.families.is_empty() {
        return (!found.needs_view).then(|| place(state, curve, target, &all(&found)));
    }
    // Uendelig mange: de i standardområdet, eller de nærmeste utenfor. Utsnittet er litt større enn
    // området, så et treff på grensen er med og avgjøres eksakt.
    let mut view = <(f64, f64)>::from(curve.ends);
    let room = |v: f64| 1e-9 * (1.0 + v.abs());
    for _ in 0..DOUBLINGS {
        let roots = all(&found.in_view((view.0 - room(view.0), view.1 + room(view.1))));
        let hits = place(state, curve, target, &roots);
        let searched = curve.is_free().then(|| (curve.param.clone(), view.0, view.1));
        if !hits.points.is_empty() || hits.undecided || !curve.is_free() {
            return Some(Hits { searched, ..hits });
        }
        let reach = view.1 - view.0;
        view = (
            if curve.free[0] { view.0 - reach / 2.0 } else { view.0 },
            if curve.free[1] { view.1 + reach / 2.0 } else { view.1 },
        );
    }
    Some(Hits { searched: Some((curve.param.clone(), view.0, view.1)), ..Hits::default() })
}

fn two_curves(state: &State, a: &Curve, b: &Curve) -> Option<Hits> {
    if let Some(found) = solved_curves(state, a, b) {
        return Some(found);
    }
    let env = GeoEnv::new(state);
    let found =
        param_hits(&|t| a.at(&env, t), a.ends, b.ends, None, &|u, _| b.at(&env, u), &|t, u| {
            a.holds(&env, t) && b.holds(&env, u)
        });
    Some(Hits { searched: a.searched().or_else(|| b.searched()), ..found })
}

/// Treffene av de tre likningene mellom koordinatene løst for begge parameterne. `None` når de ikke
/// lar seg løse eksakt for alle parameterverdier.
fn solved_curves(state: &State, a: &Curve, b: &Curve) -> Option<Hits> {
    let env = GeoEnv::new(state);
    let (left, right) = (a.renamed(FIRST), b.renamed(SECOND));
    let equations = left
        .iter()
        .zip(&right)
        .map(|(l, r)| Some(Expr::equation(exact::written(state, l)?, exact::written(state, r)?)))
        .collect::<Option<Vec<_>>>()?;
    let unknowns = [FIRST.to_owned(), SECOND.to_owned()];
    let found =
        setika_cas::solve_in(&Expr::List(equations), &unknowns, setika_cas::Domain::Real).ok()?;
    let (mut hits, mut roots) = (Vec::new(), Vec::new());
    for solution in found {
        let setika_cas::Solution::Values { values, exact: true, conditions } = solution else {
            return None;
        };
        if !conditions.is_empty() {
            return None;
        }
        let of = |name: &str| {
            let (_, value) = values.iter().find(|(v, _)| v == name)?;
            let number = eval_f64(value, &EmptyEnv).ok().filter(|v| v.is_finite())?;
            Some((number, value))
        };
        let (Some((t, root)), Some((u, other))) = (of(FIRST), of(SECOND)) else {
            // Den ene parameteren kan velges fritt: kurvene ligger på hverandre.
            return (a.free == [true; 2] && b.free == [true; 2]).then(Hits::overlap);
        };
        let includes = |curve: &Curve, number: f64, value: &Expr| {
            let is_end = |i| {
                let end = curve.bound(state, i)?;
                exact::is_zero(&Expr::binary(BinaryOp::Sub, value.clone(), end))
            };
            curve.includes(number, |_| true, is_end)
        };
        match (includes(a, t, root), includes(b, u, other)) {
            (Some(true), Some(true)) => {}
            (Some(false), _) | (_, Some(false)) => continue,
            _ => return Some(Hits::undecided()),
        }
        // Begge kurvene må være definert der.
        if !(a.exists_at(state, root) && b.exists_at(state, other)) {
            continue;
        }
        let first = point_at(state, a, &env, t, &|| Some(root.clone()));
        let second = point_at(state, b, &env, u, &|| Some(other.clone()));
        match (first, second) {
            (Some(Some(p)), Some(Some(_))) => {
                hits.push((t, p));
                roots.push((t, root.clone()));
            }
            (Some(None), _) | (_, Some(None)) => {}
            _ => return Some(Hits::undecided()),
        }
    }
    hits.sort_by(|p, q| p.0.total_cmp(&q.0));
    Some(match apart_exactly(hits) {
        Some((at, points)) => Hits { points, at, roots, ..Hits::default() },
        None => Hits::undecided(),
    })
}

/// Treffene i objektet når det er en skjæring med en kurve i rommet.
pub(crate) fn of_object(state: &State, expr: &Expr) -> Option<Hits> {
    let args = find_intersection(state, expr)?;
    hits(&arguments(state, args))
}

/// Koordinatene til skjæringspunktet `expr` med en kurve, regnet eksakt, og om noe i skjæringen er
/// skrevet med desimaltall. `None` når parameteren der, eller noe i figurene, bare er et flyttall.
pub(crate) fn exact_point(state: &State, expr: &Expr) -> Option<(Triple, bool)> {
    let args = find_intersection(state, expr)?;
    let a = arguments(state, args);
    let hits = hits(&a)?;
    let index = if args.len() > 2 { a.number(2)? } else { 1.0 };
    let t = *hits.at.get((index as usize).checked_sub(1)?)?;
    let i = usize::from(type_of(state, &args[0]) != Ty::Curve);
    let curve = Curve::read(state, &args[i])?;
    let (root, others) = if type_of(state, &args[1 - i]) == Ty::Curve {
        let known = hits.roots.iter().find(|(at, _)| at.total_cmp(&t).is_eq());
        (known?.1.clone(), Curve::read(state, &args[1 - i])?.written(state).to_vec())
    } else {
        let target = Target::new(state, &curve, &surface(&a, 1 - i)?);
        (target.root_near(t)?, vec![target.exact?])
    };
    let decimal = curve.written(state).iter().chain(&others).any(setika_cas::has_decimal);
    Some((curve.exact_at(state, &root)?, decimal))
}

// Newton i normaliserte parameterintervaller. For to kurver brukes minste kvadrater.
// Avvis rangtap langs sammenfallende kurver og sjekk alltid avstanden i rommet.
fn param_hits(
    a: &dyn Fn(f64) -> Vec3,
    t: [f64; 2],
    u: [f64; 2],
    v: Option<[f64; 2]>,
    b: &dyn Fn(f64, f64) -> Vec3,
    keep: &dyn Fn(f64, f64) -> bool,
) -> Hits {
    let val = |[l, h]: [f64; 2], r: f64| l + (h - l) * r;
    let point = |r: f64| a(val(t, r));
    let residual = |[x, y, z]: [f64; 3]| point(x) - b(val(u, y), v.map_or(0., |r| val(r, z)));
    let mut hits = Vec::<(f64, Point3)>::new();
    // Steder der avstanden er null, men der de deriverte ikke skiller et punkt fra en strekning.
    let mut doubts = Vec::<Point3>::new();
    let m = if v.is_some() { 6 } else { 14 };
    let seed = |i: i32| f64::from(i) / f64::from(m);
    for i in 0..=m {
        for j in 0..=m {
            for k in 0..=if v.is_some() { m } else { 0 } {
                let mut r = [seed(i), seed(j), seed(k)];
                for _ in 0..32 {
                    let f = residual(r);
                    if !f.length().is_finite() {
                        break;
                    }
                    let diff = |idx: usize| {
                        let mut l = r;
                        let mut h = r;
                        let step = 1e-5;
                        if r[idx] < step || r[idx] > 1. - step {
                            let d = if r[idx] < step { step } else { -step };
                            l[idx] += d;
                            h[idx] += 2. * d;
                            let first = residual(l) - f;
                            let tangent = first * 4. - (residual(h) - f);
                            if tangent.length() < 1e-6 * first.length() {
                                return Vec3::new(0., 0., 0.);
                            }
                            return tangent / (2. * d);
                        }
                        l[idx] -= step;
                        h[idx] += step;
                        (residual(h) - residual(l)) / (2. * step)
                    };
                    let (x, y) = (diff(0), diff(1));
                    let z = if v.is_some() { diff(2) } else { x.cross(y) };
                    let det = x.dot(y.cross(z));
                    if !det.is_finite() || det.abs() <= 1e-7 * x.length() * y.length() * z.length()
                    {
                        let p = point(r[0]);
                        if f.length() < 1e-12 * (1.0 + p.length())
                            && keep(val(t, r[0]), val(u, r[1]))
                            && doubts.iter().all(|q| q.distance(p) > 1e-4 * (1.0 + p.length()))
                        {
                            doubts.push(p);
                        }
                        break;
                    }
                    let delta = [
                        f.dot(y.cross(z)) / det,
                        f.dot(z.cross(x)) / det,
                        if v.is_some() { f.dot(x.cross(y)) / det } else { 0. },
                    ];
                    if f.length() < 1e-8 && delta.iter().all(|d| d.abs() < 1e-9) {
                        let p = point(r[0]);
                        if keep(val(t, r[0]), val(u, r[1]))
                            && !hits.iter().any(|(_, q)| q.distance(p) < 1e-7)
                        {
                            hits.push((r[0], p));
                        }
                        break;
                    }
                    let next = std::array::from_fn(|d| (r[d] - delta[d]).clamp(0., 1.));
                    if next.map(f64::to_bits) == r.map(f64::to_bits) {
                        break;
                    }
                    r = next;
                }
            }
        }
    }
    hits.sort_by(|a, b| a.0.total_cmp(&b.0));
    let points: Vec<Point3> = hits.into_iter().map(|(_, p)| p).collect();
    // Kurvene har en hel strekning felles.
    if doubts.len() > 2 {
        return Hits::overlap();
    }
    if doubts.iter().any(|d| points.iter().all(|p| p.distance(*d) > 1e-4 * (1.0 + d.length()))) {
        return Hits::undecided();
    }
    Hits { points, ..Hits::default() }
}
