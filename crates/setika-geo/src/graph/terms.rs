//! Grafen til en følge: løsrevne punkter, ett for hvert ledd. Mellom leddene finnes det ingen verdi, så følgen er
//! ikke en graf søkene og punktene kan bruke ([`super::source::graph_of`]). Den tegnes, treffes og rammes inn her.

use setika_expr::domain::{self, Bounds};
use setika_expr::pieces::Span;
use setika_expr::{BindVar, Expr, Piece, eval_f64};

use super::source::value_of;
use crate::ObjectKind;
use crate::construction::GeoObject;
use crate::expression::GeoEnv;
use crate::geom::Point2;

/// Variabelen og bitene til en funksjon av én variabel, også når det bare er én bit.
pub(super) fn parts(object: &GeoObject) -> Option<(&str, &[Piece])> {
    match (object.kind, object.effective_expr()?) {
        (ObjectKind::Function, Expr::Assign { params: Some(params), pieces, .. }) => {
            match params.as_slice() {
                [var] => Some((var, pieces)),
                _ => None,
            }
        }
        _ => None,
    }
}

/// Mengden til en bit som bare er definert for hele tall.
fn indices(piece: &Piece, var: &str) -> Option<Bounds> {
    let condition = piece.condition.as_ref().filter(|c| domain::needs_whole(c))?;
    domain::bounds(condition, var).ok()
}

/// Er biten et utvalg av ledd, ikke en sammenhengende graf?
pub(super) fn is_discrete(piece: &Piece, var: &str) -> bool {
    indices(piece, var).is_some()
}

/// Er funksjonen en følge, helt eller delvis (`c(n) := Hvis(n < 3, a(n), n)`)?
pub(crate) fn is_sequence(object: &GeoObject) -> bool {
    parts(object).is_some_and(|(var, pieces)| pieces.iter().any(|p| is_discrete(p, var)))
}

/// Leddene i biten med `x` i `[from, to]`. Er det flere enn `most`, tas hvert `k`-te med `k` odde, så en følge som
/// skifter fortegn, viser begge.
pub(super) fn terms(
    piece: &Piece,
    var: &str,
    env: &GeoEnv<'_>,
    (from, to): (f64, f64),
    most: usize,
) -> Vec<Point2> {
    let Some(bounds) = indices(piece, var) else { return Vec::new() };
    let Some(span) = Span::of(&bounds, env) else { return Vec::new() };
    let (from, to) = (from.max(span.from), to.min(span.to));
    // Leddnummeret som en lineær funksjon av `x`: `n`, `2n`, `n + 1`.
    let index = |x: f64| {
        let value = &bounds.whole.first()?.value;
        eval_f64(value, &BindVar { name: var, value: x, parent: env }).ok()
    };
    let (Some(start), Some(one), Some(two)) = (index(0.0), index(1.0), index(2.0)) else {
        return Vec::new();
    };
    let slope = one - start;
    let linear = (two - one - slope).abs() <= 1e-9 * slope.abs();
    if from > to || slope == 0.0 || !linear {
        return Vec::new();
    }
    let at = |x: f64| start + slope * x;
    let slack = |m: f64| 1e-9 * m.abs().max(1.0);
    let (low, high) = (at(from).min(at(to)), at(from).max(at(to)));
    let (low, high) = ((low - slack(low)).ceil(), (high + slack(high)).floor());
    if !(low.is_finite() && high.is_finite()) || low > high || high - low > 1e15 {
        return Vec::new();
    }
    let count = (high - low) as usize + 1;
    let step = if count > most { count.div_ceil(most.max(1)) | 1 } else { 1 } as f64;
    let first = (low / step).ceil() * step;
    (0..=((high - first) / step).max(-1.0) as usize)
        .map(|i| (first + i as f64 * step - start) / slope)
        .filter(|x| *x >= from && *x <= to && bounds.admits(*x, env) == Some(true))
        .map(|x| Point2::new(x, value_of(&piece.value, var, env, x)))
        .filter(|p| p.is_finite())
        .collect()
}

/// Leddene i alle bitene av følgen (se [`terms`]).
pub(super) fn all_terms(
    object: &GeoObject,
    env: &GeoEnv<'_>,
    range: (f64, f64),
    most: usize,
) -> Vec<Point2> {
    let Some((var, pieces)) = parts(object) else { return Vec::new() };
    pieces.iter().flat_map(|p| terms(p, var, env, range, most)).collect()
}
