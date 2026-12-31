//! Hva to rette kurver på samme linje har felles: et stykke, ett endepunkt eller ingenting (#280).
//! Linjestykker og stråler har ender, så at de ligger på samme linje, sier ikke at de faller sammen.

use crate::expression::Related;
use crate::space::exact::{bin, is_positive, is_zero};
use setika_expr::BinaryOp::Sub;
use setika_expr::Expr;
use std::cmp::Ordering;

/// En ende: stedet i figuren, det som er skrevet eller laget der, og koordinatene uten avrunding.
#[derive(Debug, Clone)]
pub(crate) struct End<K> {
    pub at: Vec<f64>,
    /// To ender med samme nøkkel er samme punkt, også når koordinatene bare er kjent som flyttall.
    pub key: Option<K>,
    pub exact: Option<Vec<Expr>>,
    /// Er punktet selv ikke med, som i `x < 1`?
    pub open: bool,
}

/// Retningen og endene til en rett kurve; `None` der den fortsetter i det uendelige. For en graf er det
/// `x` den er definert for, med én koordinat.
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

/// Hvilken av to ender som kommer først langs `unit`. Er de så tett at flyttallene ikke skiller dem,
/// avgjør tallene slik de er skrevet; `None` når de ikke er kjent.
fn order<K: PartialEq>(p: &End<K>, q: &End<K>, unit: &[f64]) -> Option<Ordering> {
    let apart = dot(&q.at, unit) - dot(&p.at, unit);
    if apart.abs() > slack([p.at.as_slice(), q.at.as_slice()]) {
        return Some(0.0f64.total_cmp(&apart));
    }
    if p.key.is_some() && p.key == q.key {
        return Some(Ordering::Equal);
    }
    // Avstanden langs aksen linjen følger mest.
    let axis = (0..unit.len()).max_by(|i, j| unit[*i].abs().total_cmp(&unit[*j].abs()))?;
    let apart = bin(Sub, q.exact.as_ref()?.get(axis)?, p.exact.as_ref()?.get(axis)?);
    Some(match is_zero(&apart)? {
        true => Ordering::Equal,
        false if is_positive(&apart)? == (unit[axis] > 0.0) => Ordering::Less,
        false => Ordering::Greater,
    })
}

/// Er de to endene det samme punktet, i alle koordinatene?
fn same_place<K: PartialEq>(p: &End<K>, q: &End<K>) -> Option<bool> {
    if p.key.is_some() && p.key == q.key {
        return Some(true);
    }
    let pairs = p.exact.as_ref()?.iter().zip(q.exact.as_ref()?);
    let mut same = Some(true);
    for (a, b) in pairs {
        match is_zero(&bin(Sub, a, b)) {
            Some(true) => {}
            Some(false) => return Some(false),
            None => same = None,
        }
    }
    same
}

/// Det kurvene har felles, når figuren ser dem på samme linje. `same_line` sier om de ligger der også
/// med tallene slik de er skrevet; `None` når de ikke gjør det og kan møtes i ett punkt.
///
/// Eneste sted som avgjør hva kurver med ender har felles, i planet, i rommet og for grafer (#281). Et
/// punkt er svaret bare når det er vist at begge kurvene har det.
pub(crate) fn overlap<K: PartialEq + Clone>(
    curves: &[&Reach<K>],
    same_line: impl FnOnce() -> Related,
) -> Option<Shared<K>> {
    let first = curves.first()?;
    let length = dot(&first.dir, &first.dir).sqrt();
    let unit: Vec<f64> = first.dir.iter().map(|v| v / length).collect();
    // Den siste av startene og den første av slutningene, og om det er avgjort hvilken det er.
    let mut decided = true;
    let mut pick = |stop: bool| {
        let ends = curves.iter().filter_map(|r| {
            let turned = dot(&r.dir, &unit) < 0.0;
            r.ends[usize::from(turned != stop)].clone()
        });
        ends.reduce(|p, q| {
            let found = order(&p, &q, &unit);
            decided &= found.is_some();
            match found {
                Some(Ordering::Equal) => End { open: p.open || q.open, ..p },
                Some(Ordering::Less) => {
                    if stop {
                        p
                    } else {
                        q
                    }
                }
                Some(Ordering::Greater) => {
                    if stop {
                        q
                    } else {
                        p
                    }
                }
                None => p,
            }
        })
    };
    let (start, stop) = (pick(false), pick(true));
    let overlapping = |same: Related| match same {
        Related::Yes => Some(Shared::Stretch),
        Related::Unknown => Some(Shared::Unknown),
        Related::No => None,
    };
    let (Some(start), Some(stop)) = (start, stop) else { return overlapping(same_line()) };
    let near = slack([start.at.as_slice(), stop.at.as_slice()]);
    let far = (dot(&stop.at, &unit) - dot(&start.at, &unit)).abs() > near;
    match order(&start, &stop, &unit).filter(|_| decided || far) {
        Some(Ordering::Less) => overlapping(same_line()),
        Some(Ordering::Greater) => Some(Shared::Nothing),
        Some(Ordering::Equal) if start.open || stop.open => Some(Shared::Nothing),
        Some(Ordering::Equal) => Some(match same_place(&start, &stop) {
            Some(true) => Shared::Point(start),
            Some(false) => Shared::Nothing,
            None => Shared::Unknown,
        }),
        None => Some(Shared::Unknown),
    }
}
