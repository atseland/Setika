//! Punktene en kurve i rommet har felles med et plan, en flate, en kule eller en annen kurve. En kurve
//! uten definisjonsmengde går over alle parameterverdier: da løses likningen i parameteren eksakt når
//! det går, og ellers sier svaret hvilket område det er lett i (#272).

use setika_expr::{BindVar, Expr, Number, eval_f64};
use setika_space::{Kind3, Point3, Vec3};

use super::command::{Args, Ty, arguments, find_intersection, type_of};
use crate::construction::State;
use crate::expression::{self, GeoEnv};
use crate::search;
use crate::symbolic;

/// Punktene kurven har felles med det andre, etter stigende parameter.
#[derive(Default)]
pub(crate) struct Hits {
    pub points: Vec<Point3>,
    /// Parameteren og området punktene er fra, når det kan finnes flere utenfor.
    pub searched: Option<(String, f64, f64)>,
    /// Kurven ligger i det andre, så de har felles punkter overalt.
    pub overlap: bool,
}

/// Et navn i likningen som løses. Søket løser for `x`, og en annen kurve får `y`.
const FIRST: &str = "x";
const SECOND: &str = "y";

/// Kurven i et argument: koordinatene, parameteren og området den er gitt i.
struct Curve {
    components: [Expr; 3],
    param: String,
    ends: [f64; 2],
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
        let ends = match range {
            Some([lo, hi]) => [eval_f64(&lo, &env).ok()?, eval_f64(&hi, &env).ok()?],
            None => crate::graph::reach::standard().into(),
        };
        let [lo, hi] = ends;
        (lo.is_finite() && hi.is_finite() && lo < hi).then(|| Curve {
            components,
            param,
            ends,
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

    /// Er `t` i definisjonsmengden? Et treff på en åpen grense er utenfor.
    fn holds(&self, t: f64) -> bool {
        let [l, h] = self.ends;
        let edge = 1e-7 * (h - l);
        let within = |free: bool, open: bool, inwards: f64| {
            free || if open { inwards >= edge } else { inwards >= -edge }
        };
        within(self.free[0], self.open[0], t - l) && within(self.free[1], self.open[1], h - t)
    }

    /// Koordinatene med parameteren byttet mot `name`.
    fn renamed(&self, name: &str) -> [Expr; 3] {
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
    if curve.is_free()
        && let Some(found) = surface(a, 1 - i).and_then(|f| solved(a.state, &curve, &f))
    {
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
                let points = param_hits(
                    &at,
                    curve.ends,
                    interval(r)?,
                    Some(interval(s)?),
                    &|u, v| {
                        let first = BindVar { name: &params[0], value: u, parent };
                        let second = BindVar { name: &params[1], value: v, parent: &first };
                        Vec3::from(c.each_ref().map(|e| eval_f64(e, &second).unwrap_or(f64::NAN)))
                    },
                    &|t, _| curve.holds(t),
                );
                return Some(Hits { points, searched: curve.searched(), overlap: false });
            }
            _ => return None,
        }
    };
    let [lo, hi] = curve.ends;
    // Varier avstanden mellom prøvene så en periodisk kurve ikke alltid treffes i samme fase.
    if (0..=16).all(|k| distance(lo + (hi - lo) * (f64::from(k) / 16.0).powf(1.5)).abs() < 1e-12) {
        return Some(Hits { overlap: true, ..Hits::default() });
    }
    let roots = setika_num::roots_in_checked(&distance, lo, hi, &|_| false);
    let on_both = roots.points.into_iter().filter(|t| distance(*t).abs() < 1e-7 && curve.holds(*t));
    Some(Hits { points: apart(on_both.map(at)), searched: curve.searched(), overlap: false })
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

/// Tallet som uttrykk.
fn literal(v: f64) -> Option<Expr> {
    let size = Expr::Number(Number::decimal(v.abs())?);
    Some(if v < 0.0 { Expr::negate(size) } else { size })
}

/// Uttrykket i `x`, `y` og `z` som er 0 på planet, kula eller flaten i argument `i`.
fn surface(a: &Args<'_>, i: usize) -> Option<Expr> {
    let difference =
        |l: &Expr, r: &Expr| Expr::binary(setika_expr::BinaryOp::Sub, l.clone(), r.clone());
    let rhs = written(a.state, &a.args[i])?;
    if let Expr::Equation { lhs, rhs } = rhs {
        return Some(difference(lhs, rhs));
    }
    let times = |l: Expr, r: Expr| Expr::binary(setika_expr::BinaryOp::Mul, l, r);
    let sum = |[x, y, z]: [Expr; 3]| {
        let add = |l, r| Expr::binary(setika_expr::BinaryOp::Add, l, r);
        add(add(x, y), z)
    };
    if let Some(plane) = a.plane(i) {
        let n = <[f64; 3]>::from(plane.normal);
        let terms = [
            times(literal(n[0])?, Expr::symbol("x")),
            times(literal(n[1])?, Expr::symbol("y")),
            times(literal(n[2])?, Expr::symbol("z")),
        ];
        return Some(difference(&sum(terms), &literal(plane.d)?));
    }
    if let Some(sphere) = a.sphere(i) {
        let m = <[f64; 3]>::from(sphere.center);
        let square = |name: &str, m: f64| {
            let off = difference(&Expr::symbol(name), &literal(m)?);
            Some(times(off.clone(), off))
        };
        let squares = sum([square("x", m[0])?, square("y", m[1])?, square("z", m[2])?]);
        let radius = literal(sphere.radius)?;
        return Some(difference(&squares, &times(radius.clone(), radius)));
    }
    match super::kind3(a.state, rhs, &GeoEnv::new(a.state))? {
        Kind3::FunctionSurface { z, vars: [u, v] } => {
            let z = symbolic::substitute(&z, &[(u, Expr::symbol("x")), (v, Expr::symbol("y"))]);
            Some(difference(&Expr::symbol("z"), &z))
        }
        Kind3::ImplicitSurface(f) => Some(f),
        _ => None,
    }
}

/// Hvor mange ganger området dobles for å finne et punkt når kurven har uendelig mange.
const DOUBLINGS: i32 = 17;

/// Treffene av likningen `surface = 0` løst for parameteren. `None` når den ikke lar seg løse for
/// alle parameterverdier.
fn solved(state: &State, curve: &Curve, surface: &Expr) -> Option<Hits> {
    let [x, y, z] = curve.renamed(FIRST);
    let place = [("x".to_owned(), x), ("y".to_owned(), y), ("z".to_owned(), z)];
    let found = search::roots_or_error(state, &symbolic::substitute(surface, &place)).ok()?;
    if found.everywhere {
        return Some(Hits { overlap: true, ..Hits::default() });
    }
    if !found.complete || found.stretch.is_some() || found.searched.is_some() {
        return None;
    }
    let env = GeoEnv::new(state);
    let points = |found: &setika_cas::GraphPoints| {
        apart(
            found.points.iter().map(|p| p.x).filter(|t| curve.holds(*t)).map(|t| curve.at(&env, t)),
        )
    };
    if found.families.is_empty() {
        return (!found.needs_view).then(|| Hits {
            points: points(&found),
            searched: None,
            overlap: false,
        });
    }
    // Uendelig mange: de i standardområdet, eller de nærmeste utenfor.
    let mut view = <(f64, f64)>::from(curve.ends);
    for _ in 0..DOUBLINGS {
        let points = points(&found.in_view(view));
        if !points.is_empty() {
            let searched = Some((curve.param.clone(), view.0, view.1));
            return Some(Hits { points, searched, overlap: false });
        }
        let reach = view.1 - view.0;
        view = (
            if curve.free[0] { view.0 - reach / 2.0 } else { view.0 },
            if curve.free[1] { view.1 + reach / 2.0 } else { view.1 },
        );
    }
    Some(Hits {
        points: Vec::new(),
        searched: Some((curve.param.clone(), view.0, view.1)),
        overlap: false,
    })
}

fn two_curves(state: &State, a: &Curve, b: &Curve) -> Option<Hits> {
    let env = GeoEnv::new(state);
    if (a.is_free() || b.is_free())
        && let Some(found) = solved_curves(state, a, b)
    {
        return Some(found);
    }
    let points =
        param_hits(&|t| a.at(&env, t), a.ends, b.ends, None, &|u, _| b.at(&env, u), &|t, u| {
            a.holds(t) && b.holds(u)
        });
    Some(Hits { points, searched: a.searched().or_else(|| b.searched()), overlap: false })
}

/// Treffene av de tre likningene mellom koordinatene løst for begge parameterne. `None` når de ikke
/// lar seg løse eksakt for alle parameterverdier.
fn solved_curves(state: &State, a: &Curve, b: &Curve) -> Option<Hits> {
    let env = GeoEnv::new(state);
    let values = |e: &Expr| -> Option<Expr> {
        let known: Vec<(String, Expr)> = e
            .free_symbols()
            .into_iter()
            .filter(|s| s != FIRST && s != SECOND)
            .map(|s| Some((s.clone(), literal(eval_f64(&Expr::symbol(&s), &env).ok()?)?)))
            .collect::<Option<_>>()?;
        let e = symbolic::substitute(&super::written_out(state, e), &known);
        Some(if state.degrees { crate::angles::radian_form(&e) } else { e })
    };
    let equations = a
        .renamed(FIRST)
        .iter()
        .zip(&b.renamed(SECOND))
        .map(|(l, r)| Some(Expr::equation(values(l)?, values(r)?)))
        .collect::<Option<Vec<_>>>()?;
    let unknowns = [FIRST.to_owned(), SECOND.to_owned()];
    let found =
        setika_cas::solve_in(&Expr::List(equations), &unknowns, setika_cas::Domain::Real).ok()?;
    let mut ts = Vec::new();
    for solution in found {
        let setika_cas::Solution::Values { values, exact: true, conditions } = solution else {
            return None;
        };
        if !conditions.is_empty() {
            return None;
        }
        let of = |name: &str| {
            let (_, value) = values.iter().find(|(v, _)| v == name)?;
            eval_f64(value, &setika_expr::EmptyEnv).ok().filter(|v| v.is_finite())
        };
        match (of(FIRST), of(SECOND)) {
            (Some(t), Some(u)) => ts.push((t, u)),
            // Den ene parameteren kan velges fritt: kurvene ligger på hverandre.
            _ if a.free == [true; 2] && b.free == [true; 2] => {
                return Some(Hits { overlap: true, ..Hits::default() });
            }
            _ => return None,
        }
    }
    ts.retain(|(t, u)| a.holds(*t) && b.holds(*u));
    ts.sort_by(|p, q| p.0.total_cmp(&q.0));
    let points = apart(ts.into_iter().map(|(t, _)| a.at(&env, t)));
    Some(Hits { points, searched: None, overlap: false })
}

/// Treffene i objektet når det er en skjæring med en kurve i rommet.
pub(crate) fn of_object(state: &State, expr: &Expr) -> Option<Hits> {
    let args = find_intersection(state, expr)?;
    hits(&arguments(state, args))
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
) -> Vec<Point3> {
    let val = |[l, h]: [f64; 2], r: f64| l + (h - l) * r;
    let point = |r: f64| a(val(t, r));
    let residual = |[x, y, z]: [f64; 3]| point(x) - b(val(u, y), v.map_or(0., |r| val(r, z)));
    let mut hits = Vec::<(f64, Point3)>::new();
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
    hits.into_iter().map(|(_, p)| p).collect()
}
