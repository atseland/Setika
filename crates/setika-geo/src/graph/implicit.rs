//! Punkt på en implisitt kurve `F(x, y) = 0` (E21 (2)): Newton langs gradienten fra et anker.

use crate::construction::{GeoObject, State};
use crate::expression::GeoEnv;
use crate::geom::Point2;
use crate::{ObjectId, ObjectKind};
use setika_expr::{BinaryOp, BindVar, Expr, UnaryOp, eval_f64};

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

/// Punktet på den implisitte kurven `id` nær `anchor`: Newton langs gradienten, og når den ikke
/// lander på kurven, det nærmeste skiftet i `F` langs gradienten eller aksene fra ankeret. Et
/// punkt godtas bare når `F` er null der eller skifter fortegn like ved (F1). `None` når likningen
/// ikke er en implisitt kurve, eller ingen av søkene finner den.
pub(crate) fn point_near(state: &State, id: ObjectId, anchor: Point2) -> Option<Point2> {
    let object = state.objects.get(&id).filter(|o| o.value.is_defined())?;
    let f = difference(object)?;
    let env = GeoEnv::new(state);
    if let Some(p) = newton(&f, &env, anchor).and_then(|p| settle(&f, &env, p)) {
        return Some(p);
    }
    let scale = anchor.x.abs().max(anchor.y.abs()).max(1.0);
    let parts = terms(&f);
    let g = gradient(&f, &env, anchor, 1e-6 * scale);
    let length = g.x.hypot(g.y);
    let mut directions = vec![Point2::new(1.0, 0.0), Point2::new(0.0, 1.0)];
    if length.is_finite() && length > 0.0 {
        directions.insert(0, Point2::new(g.x / length, g.y / length));
    }
    directions
        .into_iter()
        .filter_map(|d| {
            let along = |t: f64| at(&f, &env, anchor.x + t * d.x, anchor.y + t * d.y);
            let size = |t: f64| {
                let (x, y) = (anchor.x + t * d.x, anchor.y + t * d.y);
                parts.iter().map(|term| at(term, &env, x, y).abs()).sum()
            };
            let t = nearest_zero(&along, &size, scale)?;
            Some(Point2::new(anchor.x + t * d.x, anchor.y + t * d.y))
        })
        .filter(|p| p.is_finite())
        .filter_map(|p| settle(&f, &env, p))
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

/// Punktet på den implisitte kurven `id` med førstekoordinat `x` og andrekoordinat nærmest 0:
/// fortegnsskift i `F(x, y)` og minimumer av `|F|` søkes i voksende intervaller rundt 0 (F2). Et
/// minimum er et punkt når `F` skifter fortegn rett ved det (en kurvebit mellom to prøvepunkter),
/// eller når `F` der er null mot leddene (et berøringspunkt, [`terms`]) (#6). Er `F(x, y)` et
/// polynom i `y` med eksakte nullpunkter, er svaret det nærmeste av dem, og eksakt (E110). I en
/// kurvebit smalere enn et prøvesteg kan svaret være den andre kanten av biten. `None` betyr at
/// søket ikke fant noe, ikke at kurven mangler punktet.
pub(crate) fn point_at_x(state: &State, id: ObjectId, x: f64) -> Option<Point2> {
    let object = state.objects.get(&id).filter(|o| o.value.is_defined())?;
    let f = difference(object)?;
    let env = GeoEnv::new(state);
    let at_y = |y: f64| at(&f, &env, x, y);
    let parts = terms(&f);
    let size = |y: f64| parts.iter().map(|t| at(t, &env, x, y).abs()).sum();
    exact_nearest(state, &f, x)
        .or_else(|| nearest_zero(&at_y, &size, 1.0))
        .map(|y| Point2::new(x, y))
}

/// Det eksakte nullpunktet av `F(x, y)` i `y` nærmest 0 når `F(x, y)` er et polynom i `y`: CAS
/// løser `F(x, y) = 0` med `x` satt inn som tallet eleven skrev (`0.06` er 6/100). Et
/// berøringspunkt er en dobbeltrot og kan ikke skilles fra et lite minimum i flyttall (E110), men
/// eksakt kan det. Bare en hel liste uten numerisk søk godtas. En tom liste er ikke et bevis (en
/// feil i CAS gir også det), så da er svaret `None`, og fortegnssøket avgjør. Svaret huskes av
/// [`crate::search::points`].
fn exact_nearest(state: &State, f: &Expr, x: f64) -> Option<f64> {
    if !polynomial_in_y(f) {
        return None;
    }
    let at_x = crate::construction::literal(x).ok()?;
    // Søket gjelder en funksjon av `x`, så `y` skrives som `x`.
    let g = crate::symbolic::substitute(f, &[("x".into(), at_x), ("y".into(), Expr::symbol("x"))]);
    let found = crate::search::points(state, setika_cas::Wanted::Roots, g, None)?;
    let listed = found.complete
        && !found.approximate
        && !found.needs_view
        && !found.everywhere
        && found.stretch.is_none()
        && found.families.is_empty();
    listed
        .then(|| found.points.iter().map(|p| p.x).filter(|y| y.is_finite()))?
        .min_by(|a, b| a.abs().total_cmp(&b.abs()))
}

/// Er `F` et polynom i `y`, med heltallseksponenter? Navn og andre ledd uten `y` er konstanter.
fn polynomial_in_y(f: &Expr) -> bool {
    let free = |e: &Expr| !e.free_symbols().contains("y");
    match f {
        Expr::Binary { op: BinaryOp::Add | BinaryOp::Sub | BinaryOp::Mul, lhs, rhs } => {
            polynomial_in_y(lhs) && polynomial_in_y(rhs)
        }
        Expr::Binary { op: BinaryOp::Div, lhs, rhs } => polynomial_in_y(lhs) && free(rhs),
        Expr::Binary { op: BinaryOp::Pow, lhs, rhs } => {
            free(f)
                || (polynomial_in_y(lhs)
                    && matches!(&**rhs, Expr::Number(n) if n.to_f64().fract() == 0.0 && n.to_f64() >= 0.0))
        }
        Expr::Unary { op: UnaryOp::Neg, expr } => polynomial_in_y(expr),
        Expr::Symbol(_) => true,
        other => free(other),
    }
}

/// Leddene `F` er en sum av (`x^4 + (y - 1)^2 - 1` har tre). Summen av størrelsen deres er skalaen
/// avrundingen i `F` måles mot: et minimum av `|F|` er null i flyttall bare når det er lite mot
/// leddene, ikke mot hvor mye `F` varierer.
fn terms(f: &Expr) -> Vec<&Expr> {
    match f {
        Expr::Binary { op: BinaryOp::Add | BinaryOp::Sub, lhs, rhs } => {
            let mut all = terms(lhs);
            all.extend(terms(rhs));
            all
        }
        Expr::Unary { op: UnaryOp::Neg, expr } => terms(expr),
        other => vec![other],
    }
}

/// Det nærmeste `t` ved 0 der `g` er null: et fortegnsskift (halvert) eller et berøringspunkt
/// (`size` er størrelsen av leddene i `g`, [`terms`]). Søket går ut fra 0 på begge sider i
/// voksende intervaller (10 til 10⁴ ganger `scale`).
fn nearest_zero(g: &impl Fn(f64) -> f64, size: &impl Fn(f64) -> f64, scale: f64) -> Option<f64> {
    const PROBES: i32 = 400;
    for reach in [10.0, 100.0, 1e3, 1e4] {
        let step = reach * scale / f64::from(PROBES);
        let side = |sign: f64| -> Option<f64> {
            // Prøvepunktet på den andre siden av 0 er naboen før det første, så et minimum av
            // `|g|` nærmere 0 enn første steg også prøves.
            let (mut before, mut a) = (Some(g(-sign * step)), 0.0);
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
                // `|g|` har et minimum ved `a`: kanskje et berøringspunkt.
                if let Some(fp) = before
                    && fa.abs() <= fp.abs()
                    && fa.abs() <= fb.abs()
                    && let Some(t) = touch(g, size, a - sign * step, b)
                {
                    return Some(t);
                }
                (before, a, fa) = (Some(fa), b, fb);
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

/// Berøringspunktet i `[a, b]` der `|g|` har et minimum: der den sentrale differansen skifter
/// fortegn, halvert. Godtas når `g` der er null i flyttall (mot størrelsen `size` av leddene i
/// `g`, [`terms`]), eller når `g`
/// skifter fortegn rett ved minimumet: da er minimumet en kurvebit som ligger helt mellom to
/// prøvepunkter, og nullpunktet halveres fram. Et lite minimum uten fortegnsskift godtas ikke.
fn touch(g: &impl Fn(f64) -> f64, size: &impl Fn(f64) -> f64, a: f64, b: f64) -> Option<f64> {
    let (lo, hi) = (a.min(b), a.max(b));
    let h = 1e-5 * lo.abs().max(hi.abs()).max(1.0);
    let slope = |t: f64| g(t + h).abs() - g(t - h).abs();
    let (s_lo, s_hi) = (slope(lo), slope(hi));
    if !(s_lo.is_finite() && s_hi.is_finite()) || s_lo.signum() == s_hi.signum() {
        return None;
    }
    let t = bisect(&slope, lo, hi, s_lo);
    // Et fortegnsskift rett ved minimumet: mellom `t` og en nabo (en kurvebit smalere enn `h`
    // har `t` inni seg) eller mellom naboene.
    let value = g(t);
    let shift = [(t - h, t), (t, t + h), (t - h, t + h)].into_iter().find_map(|(l, r)| {
        let (gl, gr) = (g(l), g(r));
        (gl.is_finite() && gr.is_finite() && gl.signum() != gr.signum()).then_some((l, r, gl, gr))
    });
    if let Some((l, r, gl, gr)) = shift {
        // Et fortegnsskift over en pol er ikke et nullpunkt: halveringen ender der `|g|` er stor.
        let zero = bisect(g, l, r, gl);
        let at_zero = g(zero);
        return (at_zero.is_finite() && at_zero.abs() <= gl.abs().min(gr.abs())).then_some(zero);
    }
    (value.is_finite() && value.abs() <= 64.0 * f64::EPSILON * size(t)).then_some(t)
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
