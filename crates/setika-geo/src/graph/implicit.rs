//! Punkt på en implisitt kurve `F(x, y) = 0` (E21 (2)): Newton langs gradienten fra et anker.

use crate::construction::{GeoObject, State};
use crate::expression::GeoEnv;
use crate::geom::Point2;
use crate::{ObjectId, ObjectKind};
use setika_expr::{BinaryOp, BindVar, Expr, eval_f64};

/// Steg før Newton gir opp.
const STEPS: usize = 60;

/// `F = venstre − høyre` for en likning i `x` og `y`.
pub(crate) fn difference(object: &GeoObject) -> Option<Expr> {
    if object.kind != ObjectKind::Equation {
        return None;
    }
    let Expr::Equation { lhs, rhs } = object.effective_expr()? else { return None };
    Some(Expr::binary(BinaryOp::Sub, (**lhs).clone(), (**rhs).clone()))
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

/// Punktet på den implisitte kurven `id` som Newton langs gradienten fører `anchor` til. `None`
/// når likningen ikke er en implisitt kurve, eller Newton ikke finner kurven.
pub(crate) fn point_near(state: &State, id: ObjectId, anchor: Point2) -> Option<Point2> {
    let object = state.objects.get(&id).filter(|o| o.value.is_defined())?;
    let f = difference(object)?;
    let env = GeoEnv::new(state);
    let mut p = anchor;
    for _ in 0..STEPS {
        let scale = p.x.abs().max(p.y.abs()).max(1.0);
        let value = at(&f, &env, p.x, p.y);
        // På kurven, også i et punkt uten gradient (dobbeltpunktet i et blad).
        if value == 0.0 {
            return Some(p);
        }
        let g = gradient(&f, &env, p, 1e-6 * scale);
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

/// Punktet på den implisitte kurven `id` med førstekoordinat `x` og andrekoordinat nærmest 0:
/// fortegnsskift i `F(x, y)` søkes i voksende intervaller rundt 0 og halveres. Et punkt der
/// kurven bare berører linja `x = a` uten å krysse den, finnes ikke.
pub(crate) fn point_at_x(state: &State, id: ObjectId, x: f64) -> Option<Point2> {
    let object = state.objects.get(&id).filter(|o| o.value.is_defined())?;
    let f = difference(object)?;
    let env = GeoEnv::new(state);
    let at_y = |y: f64| at(&f, &env, x, y);
    const PROBES: i32 = 400;
    for reach in [10.0, 100.0, 1e3, 1e4] {
        let mut best: Option<f64> = None;
        let step = reach / f64::from(PROBES);
        // Fra 0 og utover på begge sider, så det første funnet på hver side er det nærmeste.
        for sign in [1.0, -1.0] {
            let mut a = 0.0;
            let mut fa = at_y(a);
            for i in 1..=PROBES {
                let b = sign * step * f64::from(i);
                let fb = at_y(b);
                if fa == 0.0 {
                    best = Some(best.map_or(a, |y: f64| if a.abs() < y.abs() { a } else { y }));
                    break;
                }
                if fa.is_finite() && fb.is_finite() && fa.signum() != fb.signum() {
                    let y = bisect(&at_y, a, b, fa);
                    best =
                        Some(best.map_or(y, |old: f64| if y.abs() < old.abs() { y } else { old }));
                    break;
                }
                (a, fa) = (b, fb);
            }
        }
        if let Some(y) = best {
            return Some(Point2::new(x, y));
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
