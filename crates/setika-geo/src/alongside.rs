//! Hva to rette kurver på samme linje har felles: et stykke, ett endepunkt eller ingenting (#280).
//! Linjestykker og stråler har ender, så at de ligger på samme linje, sier ikke at de faller sammen.

use crate::expression::Related;
use crate::space::exact::{bin, is_positive, is_zero};
use setika_expr::BinaryOp::Sub;
use setika_expr::Expr;

/// En ende: stedet i figuren, det som er skrevet eller laget der, og koordinatene uten avrunding.
#[derive(Debug, Clone)]
pub(crate) struct End<K> {
    pub at: Vec<f64>,
    /// To ender med samme nøkkel er samme punkt, også når koordinatene bare er kjent som flyttall.
    pub key: Option<K>,
    pub exact: Option<Vec<Expr>>,
}

/// Retningen og endene til en rett kurve; `None` der den fortsetter i det uendelige.
#[derive(Debug, Clone)]
pub(crate) struct Reach<K> {
    pub dir: Vec<f64>,
    pub ends: [Option<End<K>>; 2],
}

/// Det to rette kurver på samme linje har felles.
#[derive(Debug, Clone)]
pub(crate) enum Shared<K> {
    Nothing,
    /// Bare et endepunkt.
    Point(End<K>),
    /// Uendelig mange punkter.
    Stretch,
    /// De ligger så tett at det ikke kan avgjøres.
    Unknown,
}

fn dot(a: &[f64], b: &[f64]) -> f64 {
    a.iter().zip(b).map(|(a, b)| a * b).sum()
}

/// Avstanden flyttallene i figuren ikke avgjør alene, for punkter med koordinater av denne størrelsen.
pub(crate) fn slack<'a>(places: impl IntoIterator<Item = &'a [f64]>) -> f64 {
    let size = places.into_iter().flatten().fold(0.0, |m: f64, v| m.max(v.abs()));
    1e-9 + 16.0 * f64::EPSILON * size
}

/// Det kurvene har felles, når figuren ser dem på samme linje. `same_line` sier om de ligger der også
/// med tallene slik de er skrevet; `None` når de ikke gjør det og kan møtes i ett punkt.
pub(crate) fn overlap<K: PartialEq + Clone>(
    a: &Reach<K>,
    b: &Reach<K>,
    same_line: impl FnOnce() -> Related,
) -> Option<Shared<K>> {
    let length = dot(&a.dir, &a.dir).sqrt();
    let unit: Vec<f64> = a.dir.iter().map(|v| v / length).collect();
    let along = |e: &End<K>| dot(&e.at, &unit);
    let ahead = |r: &Reach<K>, i: usize| {
        let turned = dot(&r.dir, &unit) < 0.0;
        r.ends[if turned { 1 - i } else { i }].clone()
    };
    // Den siste av startene og den første av slutningene.
    let pick = |p: Option<End<K>>, q: Option<End<K>>, last: bool| match (p, q) {
        (Some(p), Some(q)) => Some(if (along(&p) >= along(&q)) == last { p } else { q }),
        (p, q) => p.or(q),
    };
    let start = pick(ahead(a, 0), ahead(b, 0), true);
    let stop = pick(ahead(a, 1), ahead(b, 1), false);
    let overlapping = |same: Related| match same {
        Related::Yes => Some(Shared::Stretch),
        Related::Unknown => Some(Shared::Unknown),
        Related::No => None,
    };
    let (Some(start), Some(stop)) = (start, stop) else { return overlapping(same_line()) };
    let near = slack([start.at.as_slice(), stop.at.as_slice()]);
    let length = along(&stop) - along(&start);
    if length > near {
        return overlapping(same_line());
    }
    if length < -near {
        return Some(Shared::Nothing);
    }
    if start.key.is_some() && start.key == stop.key {
        return Some(Shared::Point(start));
    }
    // Avstanden langs aksen linjen følger mest.
    let axis = (0..unit.len()).max_by(|i, j| unit[*i].abs().total_cmp(&unit[*j].abs()))?;
    let ahead = || {
        let (p, q) = (start.exact.as_ref()?, stop.exact.as_ref()?);
        let apart = bin(Sub, q.get(axis)?, p.get(axis)?);
        match is_zero(&apart)? {
            true => Some(None),
            false => Some(Some(is_positive(&apart)? == (unit[axis] > 0.0))),
        }
    };
    match ahead() {
        Some(None) => Some(Shared::Point(start)),
        Some(Some(false)) => Some(Shared::Nothing),
        Some(Some(true)) => overlapping(same_line()),
        None => Some(Shared::Unknown),
    }
}
