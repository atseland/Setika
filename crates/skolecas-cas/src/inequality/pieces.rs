//! Endepunkter og intervallstykker for fortegnsskjemaet, og nullpunktene det bygges av.

use num_rational::BigRational;
use skolecas_expr::msg;
use std::cmp::Ordering;

use skolecas_expr::RelOp;

use crate::error::{CasError, Result, unsupported};
use crate::node::{self, Node};
use crate::numeric::{self, Fun};
use crate::simplify::{self, simplify};
use crate::solve::{self, Domain};

/// Et endepunkt: `node` er `None` for uendelig.
#[derive(Debug, Clone)]
pub(super) struct End {
    pub(super) node: Option<Node>,
    pub(super) value: f64,
    pub(super) closed: bool,
    pub(super) exact: bool,
    /// Bevist et annet punkt enn naboer toleransen ellers ville slått det sammen med.
    pub(super) apart: bool,
}

impl End {
    pub(super) fn infinite(value: f64) -> Self {
        End { node: None, value, closed: false, exact: true, apart: false }
    }
}

#[derive(Debug, Clone)]
pub(super) struct Piece {
    pub(super) low: End,
    pub(super) high: End,
}

/// Avstanden flyttallsavrunding alene kan forklare mellom to utregninger av samme tall.
fn rounding(a: f64, b: f64) -> bool {
    (a - b).abs() <= 64.0 * f64::EPSILON * a.abs().max(1.0)
}

/// Er to endepunkter (eller delepunkter) samme tall?
#[expect(clippy::float_cmp, reason = "to endepunkter er like når tallene er like")]
pub(super) fn same(a: &End, b: &End) -> bool {
    match (&a.node, &b.node) {
        (Some(p), Some(q)) if a.apart || b.apart => p == q || rounding(a.value, b.value),
        (Some(p), Some(q)) => solve::same_value((p, a.value, a.exact), (q, b.value, b.exact)),
        _ => a.value == b.value,
    }
}

/// Rekkefølgen på tallinja. Flyttall skiller ikke alltid to eksakte tall som ligger tett.
fn order(a: &End, b: &End) -> Ordering {
    solve::compare_values((a.node.as_ref(), a.value), (b.node.as_ref(), b.value))
}

fn before(a: &End, b: &End) -> bool {
    order(a, b) == Ordering::Less
}

pub(super) fn intersect(a: &[Piece], b: &[Piece]) -> Vec<Piece> {
    let mut out = Vec::new();
    for x in a {
        for y in b {
            let low = if same(&x.low, &y.low) {
                let mut e = x.low.clone();
                e.closed = x.low.closed && y.low.closed;
                e
            } else if before(&y.low, &x.low) {
                x.low.clone()
            } else {
                y.low.clone()
            };
            let high = if same(&x.high, &y.high) {
                let mut e = x.high.clone();
                e.closed = x.high.closed && y.high.closed;
                e
            } else if before(&x.high, &y.high) {
                x.high.clone()
            } else {
                y.high.clone()
            };
            let point = same(&low, &high);
            if (point && low.closed && high.closed) || (!point && before(&low, &high)) {
                out.push(Piece { low, high });
            }
        }
    }
    out.sort_by(|a, b| order(&a.low, &b.low));
    out
}

pub(super) fn union(mut pieces: Vec<Piece>) -> Vec<Piece> {
    pieces.sort_by(|a, b| order(&a.low, &b.low).then(b.low.closed.cmp(&a.low.closed)));
    let mut out: Vec<Piece> = Vec::new();
    for p in pieces {
        if let Some(last) = out.last_mut() {
            let touching = same(&p.low, &last.high) && (p.low.closed || last.high.closed);
            if touching || before(&p.low, &last.high) && !same(&p.low, &last.high) {
                if same(&p.high, &last.high) {
                    last.high.closed |= p.high.closed;
                } else if before(&last.high, &p.high) {
                    last.high = p.high;
                }
                continue;
            }
        }
        out.push(p);
    }
    out
}

pub(super) struct Critical {
    pub(super) node: Node,
    pub(super) value: f64,
    pub(super) exact: bool,
    /// Nullpunkt for differansen mellom sidene.
    pub(super) zero: bool,
    /// Se [`End::apart`].
    pub(super) apart: bool,
}

#[expect(clippy::float_cmp, reason = "sammenlikningen brukeren skrev, regnet på tall")]
pub(super) fn compare(op: RelOp, l: f64, r: f64) -> bool {
    if l.is_nan() || r.is_nan() {
        return false;
    }
    match op {
        RelOp::Lt => l < r,
        RelOp::Le => l <= r,
        RelOp::Gt => l > r,
        RelOp::Ge => l >= r,
        RelOp::Ne => l != r,
    }
}

/// De to sidene av ulikheten.
pub(super) struct Sides {
    pub(super) left: Fun,
    pub(super) right: Fun,
}

impl Sides {
    /// Er det eksakte punktet `exact` beviselig et annet enn den tilnærmede nullpunktet `near`
    /// for differansen? Slik er det når sidene tydelig er ulike i det eksakte punktet: en rot
    /// tett inntil en kant av definisjonsmengden (`e^(-11) = sqrt(x + 3)`).
    pub(super) fn apart(&self, exact: f64, near: f64) -> bool {
        if rounding(exact, near) {
            return false;
        }
        let (l, r) = (self.left.at(exact), self.right.at(exact));
        let d = (l - r).abs();
        d.is_finite() && d > 1e-12 && d > 1e-9 * l.abs().max(r.abs())
    }
}

/// Nullpunktene og polene til `u` i hver `|u|` i `f`, merket for kontroll (der er `f` null
/// bare hvis den opprinnelige siden er det). Mellom dem har hver `u` fast fortegn.
fn kinks(f: &Node, var: &str, out: &mut Vec<solve::Root>) -> Result<()> {
    if let Node::Func(name, args) = f
        && name == "abs"
        && let [u] = args.as_slice()
        && u.depends_on(var)
    {
        let below = crate::factor::denominator(u)?;
        let parts = if below.depends_on(var) { vec![u.clone(), below] } else { vec![u.clone()] };
        for part in &parts {
            let roots = solve::zeros(&solve::prepare(part, var), var, Domain::Real, 0)?;
            if roots.all {
                return Err(CasError::CannotSolve);
            }
            out.extend(roots.list.into_iter().map(solve::Root::checked));
        }
    }
    for c in f.children() {
        kinks(c, var, out)?;
    }
    Ok(())
}

/// Nullpunktene til `f` når en `|u|` i den gjør `f` null på et helt intervall (L2-C-13).
/// Mellom knekkpunktene har hver `|u|` fast fortegn, så der er `f` et uttrykk uten
/// absoluttverdi, og nullpunktene til det i intervallet er nullpunktene til `f` der. Knekkpunktene
/// alene er ikke nok: `(x − 100)(|x − 1| + |x + 1| − 2)` skifter fortegn i 100.
///
/// Intervallene mellom knekkpunkter der `f` er null overalt, legges i `flat`.
pub(super) fn piecewise_zeros(
    f: &Node,
    var: &str,
    flat: &mut Vec<(f64, f64)>,
) -> Result<Vec<solve::Root>> {
    let mut out = Vec::new();
    kinks(f, var, &mut out)?;
    if out.iter().any(|r| r.param.is_some()) {
        return unsupported(msg!("cas.trigInequality"));
    }
    let mut kinks: Vec<(f64, &Node)> =
        out.iter().filter_map(|r| Some((numeric::value(&r.value)?, &r.value))).collect();
    kinks.sort_by(|a, b| a.0.total_cmp(&b.0));
    // Ulike knekkpunkter som er samme flyttall (`10^17` og `10^17 + 1`), har et intervall mellom
    // seg som ikke kan prøves.
    if kinks.windows(2).any(|w| {
        w[0].0.total_cmp(&w[1].0).is_eq()
            && !simplify::is_zero(&node::sub(w[0].1.clone(), w[1].1.clone()))
    }) {
        return Err(CasError::CannotSolve);
    }
    let mut ends = vec![f64::NEG_INFINITY];
    ends.extend(kinks.iter().map(|k| k.0));
    ends.push(f64::INFINITY);
    ends.dedup();
    for w in ends.windows(2) {
        let (a, b) = (w[0], w[1]);
        let piece = without_abs(f, var, &piece_samples(a, b)?)?;
        let roots = solve::zeros(&solve::prepare(&piece, var), var, Domain::Real, 0)?;
        // Er `f` null på hele intervallet, vet vi det eksakt; prøvepunktene ville latt avrundingen
        // i `|x − 100| + |x − 100.001| − 0.001` avgjøre (runde 2: L2-C-2).
        if roots.all {
            flat.push((a, b));
            continue;
        }
        for r in roots.list {
            if r.param.is_some() {
                return unsupported(msg!("cas.trigInequality"));
            }
            let Some(v) = numeric::value(&r.value) else { continue };
            // Utenfor intervallet er det ikke `f` som er null; i kanten er det et knekkpunkt.
            let slack = 1e-9 * (1.0 + v.abs());
            if v > a - slack && v < b + slack {
                out.push(r.checked());
            }
        }
    }
    Ok(out)
}

/// Prøvepunkter inni det åpne intervallet `(a, b)`, der fortegnet til hver `u` prøves.
fn piece_samples(a: f64, b: f64) -> Result<Vec<f64>> {
    let samples: Vec<f64> = match (a.is_finite(), b.is_finite()) {
        (true, true) => [0.5, 0.01, 0.99].iter().map(|t| a + (b - a) * t).collect(),
        (false, true) => [1.0, 1e-3, 1e3].iter().map(|d| b - d).collect(),
        (true, false) => [1.0, 1e-3, 1e3].iter().map(|d| a + d).collect(),
        (false, false) => vec![0.0, -1e3, 1e3],
    };
    // Knekkpunkter som er (nesten) samme flyttall, har ingen punkter mellom seg.
    if samples.iter().any(|x| !(*x > a && *x < b)) {
        return Err(CasError::CannotSolve);
    }
    Ok(samples)
}

/// `f` med hver `|u|` byttet ut med `u` eller `−u` etter fortegnet til `u` i prøvepunktene.
/// Skifter `u` fortegn mellom dem, gir vi opp.
fn without_abs(f: &Node, var: &str, samples: &[f64]) -> Result<Node> {
    if !f.depends_on(var) {
        return Ok(f.clone());
    }
    if let Node::Func(name, args) = f
        && name == "abs"
        && let [u] = args.as_slice()
    {
        // Fortegnet avgjøres eksakt i prøvepunktet, ikke av avrundingen.
        let sign_at = |x: f64| -> Result<i8> {
            let at = node::num(BigRational::from_float(x).ok_or(CasError::CannotSolve)?);
            let value = simplify(&u.subs(var, &at)).map_err(|_| CasError::CannotSolve)?;
            simplify::sign_proven(&value).ok_or(CasError::CannotSolve)
        };
        let signs = samples.iter().map(|x| sign_at(*x)).collect::<Result<Vec<i8>>>()?;
        let inner = without_abs(u, var, samples)?;
        return if signs.iter().all(|s| *s > 0) {
            Ok(inner)
        } else if signs.iter().all(|s| *s < 0) {
            Ok(node::neg(inner))
        } else {
            Err(CasError::CannotSolve)
        };
    }
    let mut failed = None;
    let out = f.map(&mut |c| {
        without_abs(c, var, samples).unwrap_or_else(|e| {
            failed = Some(e);
            c.clone()
        })
    });
    failed.map_or(Ok(out), Err)
}

/// Er `f` null i roten `r`? Avgjort eksakt: `2·10^-7` er ikke null. Et tilnærmet punkt eller et
/// fortegn som ikke kan bevises, gir feil.
pub(super) fn exact_zero(f: &Node, var: &str, r: &solve::Root) -> Result<bool> {
    if !r.exact {
        return Err(CasError::CannotSolve);
    }
    match simplify(&f.subs(var, &r.value)) {
        Ok(value) => simplify::sign_proven(&value).map(|s| s == 0).ok_or(CasError::CannotSolve),
        // Udefinert i punktet (en pol i `u`): ikke et nullpunkt.
        Err(CasError::Undefined) => Ok(false),
        Err(e) => Err(e),
    }
}
