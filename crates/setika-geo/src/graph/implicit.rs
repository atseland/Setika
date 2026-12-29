//! Punkt på en implisitt kurve `F(x, y) = 0` (E21 (2)): Newton langs gradienten fra et anker.

use super::factors::{self, PLANE};
use crate::construction::{GeoObject, State};
use crate::expression::GeoEnv;
use crate::geom::Point2;
use crate::{ObjectId, ObjectKind};
use setika_expr::{BindVar, Expr, eval_f64};

/// Steg før Newton gir opp.
const STEPS: usize = 60;

/// `F = venstre − høyre` for en likning i `x` og `y`.
pub(crate) fn difference(object: &GeoObject) -> Option<Expr> {
    if object.kind != ObjectKind::Equation {
        return None;
    }
    factors::difference_of(object.effective_expr()?)
}

/// `F(x, y)` for uttrykket, med objektene i `env`; `NaN` der det ikke har en verdi.
pub(crate) fn at(f: &Expr, env: &GeoEnv<'_>, x: f64, y: f64) -> f64 {
    let with_x = BindVar { name: "x", value: x, parent: env };
    let both = BindVar { name: "y", value: y, parent: &with_x };
    eval_f64(f, &both).unwrap_or(f64::NAN)
}

/// Gradienten til `F` i `p` med sentrale differanser.
pub(crate) fn gradient(f: &Expr, env: &GeoEnv<'_>, p: Point2, h: f64) -> Point2 {
    Point2::new(
        (at(f, env, p.x + h, p.y) - at(f, env, p.x - h, p.y)) / (2.0 * h),
        (at(f, env, p.x, p.y + h) - at(f, env, p.x, p.y - h)) / (2.0 * h),
    )
}

/// Punktet på den implisitte kurven `id` nær `anchor`: Newton langs gradienten, og når den ikke
/// lander på kurven, det nærmeste skiftet i `F` langs gradienten eller aksene fra ankeret. Et
/// punkt godtas bare når `F` er null der eller skifter fortegn like ved (F1). `None` når likningen
/// ikke er en implisitt kurve, eller ingen av søkene finner den.
pub(crate) fn point_near(state: &State, id: ObjectId, anchor: Point2) -> Option<Point2> {
    let object = state.objects.get(&id).filter(|o| o.value.is_defined())?;
    let f = difference(object)?;
    let env = GeoEnv::new(state);
    let Some(parts) = factors::parts(state, &f, PLANE) else { return near(&f, &env, anchor) };
    parts
        .iter()
        .filter_map(|part| {
            let p =
                factors::only_point(&part.expr, &env).or_else(|| near(&part.expr, &env, anchor))?;
            part.admits(&env, [p.x, p.y, 0.0], PLANE).then_some(p)
        })
        .min_by(|a, b| a.distance(anchor).total_cmp(&b.distance(anchor)))
}

fn near(f: &Expr, env: &GeoEnv<'_>, anchor: Point2) -> Option<Point2> {
    if let Some(p) = newton(f, env, anchor).and_then(|p| settle(f, env, p)) {
        return Some(p);
    }
    let scale = anchor.x.abs().max(anchor.y.abs()).max(1.0);
    let g = gradient(f, env, anchor, 1e-6 * scale);
    let length = g.x.hypot(g.y);
    let mut directions = vec![Point2::new(1.0, 0.0), Point2::new(0.0, 1.0)];
    if length.is_finite() && length > 0.0 {
        directions.insert(0, Point2::new(g.x / length, g.y / length));
    }
    directions
        .into_iter()
        .filter_map(|d| {
            let along = |t: f64| at(f, env, anchor.x + t * d.x, anchor.y + t * d.y);
            let t = nearest_zero(&along, scale)?;
            Some(Point2::new(anchor.x + t * d.x, anchor.y + t * d.y))
        })
        .filter(|p| p.is_finite())
        .filter_map(|p| settle(f, env, p))
        .min_by(|a, b| a.distance(anchor).total_cmp(&b.distance(anchor)))
}

fn newton(f: &Expr, env: &GeoEnv<'_>, anchor: Point2) -> Option<Point2> {
    let mut p = anchor;
    for _ in 0..STEPS {
        let scale = p.x.abs().max(p.y.abs()).max(1.0);
        let value = at(f, env, p.x, p.y);
        // På kurven, også i et punkt uten gradient (dobbeltpunktet i et blad).
        if value == 0.0 {
            return Some(p);
        }
        let g = gradient(f, env, p, 1e-6 * scale);
        let squared = g.x * g.x + g.y * g.y;
        if !value.is_finite() || !squared.is_finite() || squared == 0.0 {
            return None;
        }
        let step = value / squared;
        p = Point2::new(p.x - step * g.x, p.y - step * g.y);
        if (step * squared.sqrt()).abs() <= 1e-12 * scale {
            return p.is_finite().then_some(p);
        }
    }
    None
}

/// Punktet på kurven ved `p`: `p` selv når `F(p)` er null, ellers nullpunktet der `F` skifter
/// fortegn innenfor 10⁻⁹ (relativt) langs en av aksene, halvert fram (et fortegnsskift alene sier
/// ikke at `p` ligger på kurven: `x^3 + 10^30 y^3 = 1` skifter ved `y = 10⁻¹⁰`, ikke `10⁻¹⁸`).
/// `None` når det ikke er noe fortegnsskift så nær.
fn settle(f: &Expr, env: &GeoEnv<'_>, p: Point2) -> Option<Point2> {
    let value = at(f, env, p.x, p.y);
    if value == 0.0 {
        return Some(p);
    }
    if !value.is_finite() {
        return None;
    }
    let d = 1e-9 * p.x.abs().max(p.y.abs()).max(1.0);
    [Point2::new(1.0, 0.0), Point2::new(0.0, 1.0)].into_iter().find_map(|u| {
        let g = |t: f64| if t == 0.0 { value } else { at(f, env, p.x + t * u.x, p.y + t * u.y) };
        [(-d, 0.0), (0.0, d)].into_iter().find_map(|(a, b)| {
            let (fa, fb) = (g(a), g(b));
            (fa.is_finite() && fb.is_finite() && fa.signum() != fb.signum()).then(|| {
                let t = bisect(&g, a, b, fa);
                Point2::new(p.x + t * u.x, p.y + t * u.y)
            })
        })
    })
}

/// Punktet på den implisitte kurven `id` med førstekoordinat `x` og andrekoordinat nærmest 0.
/// Løser CAS `F(x, y) = 0` i `y` eksakt og fullstendig, er svaret det nærmeste nullpunktet, eller
/// `None` når det ikke er noe (E110, #6): da finnes også et berøringspunkt (en dobbeltrot) og en
/// kurvebit som ligger helt mellom to prøvepunkter, og eksakt. Ellers søkes fortegnsskift i
/// `F(x, y)` i voksende intervaller rundt 0 (F2). Et lite minimum av `|F|` uten fortegnsskift
/// godtas aldri: ingen terskel skiller et berøringspunkt fra et minimum nær null
/// (`x^4 + sin(y)^2 = 10^8 - 10^(-6)` i `x = 100`). `None` betyr «fant ikke», ikke at punktet
/// mangler, med mindre CAS har vist det.
pub(crate) fn point_at_x(state: &State, id: ObjectId, x: f64) -> Option<Point2> {
    let object = state.objects.get(&id).filter(|o| o.value.is_defined())?;
    let f = difference(object)?;
    let env = GeoEnv::new(state);
    let nearest = |f: &Expr, part: Option<&factors::Part>| {
        let admits = |y| part.is_none_or(|part| part.admits(&env, [x, y, 0.0], PLANE));
        let y = match exact_nearest(state, f, x, &admits) {
            Some(proven) => proven,
            None => nearest_zero(&|y: f64| at(f, &env, x, y), 1.0).filter(|y| admits(*y)),
        };
        y.map(|y| Point2::new(x, y))
    };
    let Some(parts) = factors::parts(state, &f, PLANE) else { return nearest(&f, None) };
    parts
        .iter()
        .filter_map(|part| nearest(&part.expr, Some(part)))
        .min_by(|a, b| a.y.abs().total_cmp(&b.y.abs()))
}

/// Det eksakte nullpunktet av `F(x, y)` i `y` nærmest 0 som `admits` godtar: CAS løser `F(x, y) = 0` med `x` satt
/// inn som tallet eleven skrev (`0.06` er 6/100). `Some(None)` er et bevis for at det ikke er noe
/// nullpunkt: en fullstendig og eksakt liste uten noen, fra et svar uten feil. `None` når CAS ikke
/// kan svare slik (en feil, tilnærmede røtter, en generell løsning, et utsnitt), og da avgjør
/// fortegnssøket. Svaret huskes av [`crate::search`].
fn exact_nearest(
    state: &State,
    f: &Expr,
    x: f64,
    admits: &dyn Fn(f64) -> bool,
) -> Option<Option<f64>> {
    let at_x = crate::construction::literal(x).ok()?;
    // Søket gjelder en funksjon av `x`, så `y` skrives som `x`.
    let g = crate::symbolic::substitute(f, &[("x".into(), at_x), ("y".into(), Expr::symbol("x"))]);
    let found = crate::search::roots_or_error(state, &g).ok()?;
    let listed = found.complete
        && !found.approximate
        && !found.needs_view
        && !found.everywhere
        && found.stretch.is_none()
        && found.families.is_empty()
        && found.points.iter().all(|p| p.x.is_finite());
    listed.then(|| {
        let ys = found.points.iter().map(|p| p.x).filter(|y| admits(*y));
        ys.min_by(|a, b| a.abs().total_cmp(&b.abs()))
    })
}

/// Det nærmeste `t` ved 0 der `g` er null: et fortegnsskift, halvert.
/// Søket går ut fra 0 på begge sider i voksende intervaller (10 til 10⁴ ganger `scale`).
fn nearest_zero(g: &impl Fn(f64) -> f64, scale: f64) -> Option<f64> {
    const PROBES: i32 = 400;
    for reach in [10.0, 100.0, 1e3, 1e4] {
        let step = reach * scale / f64::from(PROBES);
        let side = |sign: f64| -> Option<f64> {
            let mut a = 0.0;
            let mut fa = g(a);
            for i in 1..=PROBES {
                if fa == 0.0 {
                    return Some(a);
                }
                let b = sign * step * f64::from(i);
                let fb = g(b);
                if fa.is_finite() && fb.is_finite() && fa.signum() != fb.signum() {
                    return Some(bisect(g, a, b, fa));
                }
                (a, fa) = (b, fb);
            }
            None
        };
        let found = [side(1.0), side(-1.0)].into_iter().flatten();
        if let Some(t) = found.min_by(|a, b| a.abs().total_cmp(&b.abs())) {
            return Some(t);
        }
    }
    None
}

fn bisect(f: &impl Fn(f64) -> f64, mut a: f64, mut b: f64, mut fa: f64) -> f64 {
    for _ in 0..80 {
        let m = f64::midpoint(a, b);
        let fm = f(m);
        if fm == 0.0 || !fm.is_finite() {
            return m;
        }
        if fm.signum() == fa.signum() {
            (a, fa) = (m, fm);
        } else {
            b = m;
        }
    }
    f64::midpoint(a, b)
}
