//! Om et møtepunkt like ved enden av et linjestykke eller en stråle er på det. Flyttallene i figuren
//! skiller ikke enden fra et punkt en milliarddel utenfor, så der avgjør tallene slik de er skrevet.

use super::coincide::reach;
use super::{GeoObject, State, literal};
use crate::ObjectId;
use crate::geom::{EPS, Linear, Point2};
use crate::graph::{exact_equation, replace_symbol, replace_y};
use crate::space::exact::{bin, is_positive, is_zero};
use setika_expr::BinaryOp::{Add, Sub};
use setika_expr::Expr;
use std::cmp::Ordering;

/// Hvor langt fra enden fortegnene leses, i parameteren til linjestykket. Mye lenger enn det
/// flyttallene bommer med, og kortere enn det er mellom to møtepunkter en elev tegner.
const BESIDE: f64 = 1e-7;

/// Ligger møtepunktet `p` mellom `line` og en kurve på linjestykket eller strålen `object`? Like ved en
/// ende avgjør `curve`, uttrykket som er null på kurven, regnet i enden og på hver side av den: bytter
/// det fortegn utenfor enden og ikke innenfor, møtes de ikke. Er enden bare målt i figuren, eller kan ikke fortegnet
/// avgjøres, gjelder avrundingen i flyttallene.
pub(crate) fn on_line(
    state: &State,
    object: &GeoObject,
    line: Linear,
    p: Point2,
    curve: impl Fn(&[Expr; 2]) -> Option<Expr>,
) -> bool {
    let t = line.project_unbounded(p);
    if !line.contains_param(t) {
        return false;
    }
    let beside = [line.min, line.max].map(|end| (t - end).abs() <= EPS);
    if beside == [false, false] {
        return true;
    }
    let ends = reach(state, object, line).ends;
    let signed = |at: &[Expr; 2]| {
        let value = curve(at)?;
        let sign = match is_zero(&value)? {
            true => Ordering::Equal,
            false if is_positive(&value)? => Ordering::Greater,
            false => Ordering::Less,
        };
        Some((sign, value))
    };
    let outside = |end: &[Expr; 2], outward: f64| {
        let (here, _) = signed(end)?;
        if here.is_eq() {
            return Some(false);
        }
        let moved = |by: f64| {
            let step = [line.dir.x, line.dir.y].map(|d| literal(d * by).ok());
            let [Some(dx), Some(dy)] = step else { return None };
            signed(&[bin(Add, &end[0], &dx), bin(Add, &end[1], &dy)])
        };
        let (inside, outside) = (moved(-outward * BESIDE), moved(outward * BESIDE));
        let crossed = |side: &Option<(Ordering, Expr)>| side.as_ref().is_some_and(|s| s.0 != here);
        if crossed(&inside) || crossed(&outside) {
            return Some(!crossed(&inside));
        }
        // De berører hverandre: berøringen er på den siden der de ligger nærmest.
        let nearer = bin(Sub, &inside?.1, &outside?.1);
        Some(is_positive(&nearer)? == here.is_gt())
    };
    let mut near = ends.into_iter().zip(beside).zip([-1.0, 1.0]).filter(|((_, b), _)| *b);
    !near.any(|((end, _), outward)| {
        let exact = end.and_then(|end| <[Expr; 2]>::try_from(end.exact?).ok());
        exact.and_then(|end| outside(&end, outward)).unwrap_or(false)
    })
}

/// Ligger `p`, der `a` møter `b`, på begge to, også like ved endene av dem ([`on_line`])?
pub(crate) fn meets_curve(state: &State, [a, b]: [ObjectId; 2], p: Point2) -> bool {
    [(a, b), (b, a)].into_iter().all(|(own, other)| {
        let Some(object) = state.objects.get(&own) else { return true };
        let Some(line) = object.value.as_linear() else { return true };
        if !(line.min.is_finite() || line.max.is_finite()) {
            return true;
        }
        let equation = std::cell::OnceCell::new();
        on_line(state, object, line, p, |[x, y]| {
            let e = equation.get_or_init(|| exact_equation(state, other)).as_ref()?;
            Some(replace_y(&replace_symbol(e, "x", x), y))
        })
    })
}
