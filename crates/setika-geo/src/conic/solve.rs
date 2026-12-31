//! Skjæringer, tangenter, polarlinjer og kjeglesnittet gjennom fem punkter.

use super::{Conic, ConicShape, gradient, in_frame, line_from, value_at};
use crate::geom::{Linear, Point2, Vec2};
use crate::value::Line;

/// Relativ toleranse for en dobbel rot (berøring).
const TOUCH: f64 = 1e-10;

fn horner(c: &[f64], t: f64) -> f64 {
    c.iter().rev().fold(0.0, |acc, v| acc * t + v)
}

/// Størrelsen avrundingsfeilen i `horner` måles mot.
fn magnitude(c: &[f64], t: f64) -> f64 {
    c.iter().rev().fold(0.0, |acc, v| acc * t.abs() + v.abs())
}

/// De reelle nullpunktene til `c[0] + c[1]·t + …`, stigende. Doble røtter står én gang.
///
/// Nullpunktene til den deriverte deler tallinjen i monotone biter, så hver bit har høyst ett
/// nullpunkt, og berøringspunktene ligger i delepunktene.
pub(crate) fn real_roots(c: &[f64]) -> Vec<f64> {
    let largest = c.iter().fold(0.0f64, |m, v| m.max(v.abs()));
    let mut n = c.len();
    while n > 0 && c[n - 1].abs() <= 1e-14 * largest {
        n -= 1;
    }
    isolate_roots(&c[..n], TOUCH)
}

/// Som [`real_roots`], for koeffisienter der den øverste ikke er null. `touch` er hvor nær null,
/// relativt til leddene, et vendepunkt må være for å telle som dobbel rot.
pub(crate) fn isolate_roots(c: &[f64], touch: f64) -> Vec<f64> {
    let n = c.len();
    match n {
        0 | 1 => return Vec::new(),
        2 => return vec![-c[0] / c[1]],
        _ => {}
    }
    let derivative: Vec<f64> = c.iter().enumerate().skip(1).map(|(i, v)| v * i as f64).collect();
    let bound = 1.0 + c[..n - 1].iter().fold(0.0f64, |m, v| m.max((v / c[n - 1]).abs()));
    let turns = isolate_roots(&derivative, touch);
    let mut stops = vec![-bound];
    stops.extend(turns.iter().copied().filter(|t| t.abs() < bound));
    stops.push(bound);
    let flat = |t: f64| horner(c, t).abs() <= touch * magnitude(c, t);
    let mut roots = Vec::new();
    for (i, pair) in stops.windows(2).enumerate() {
        let (mut lo, mut hi) = (pair[0], pair[1]);
        if i > 0 && flat(lo) {
            roots.push(lo);
            continue;
        }
        if i + 2 < stops.len() && flat(hi) {
            continue;
        }
        let low = horner(c, lo);
        if low == 0.0 {
            roots.push(lo);
            continue;
        }
        if low.signum() == horner(c, hi).signum() {
            continue;
        }
        for _ in 0..200 {
            let mid = f64::midpoint(lo, hi);
            if mid <= lo || mid >= hi {
                break;
            }
            let v = horner(c, mid);
            if v != 0.0 && v.signum() == low.signum() {
                lo = mid;
            } else {
                hi = mid;
            }
        }
        roots.push(f64::midpoint(lo, hi));
    }
    roots.dedup_by(|a, b| (*a - *b).abs() <= 1e-9 * (1.0 + b.abs()));
    roots
}

/// Parametrene der den rette linjen `origin + t·dir` møter `Q = 0`: den minste først. En berøring
/// står i første plass.
fn line_parameters(q: &[f64; 6], origin: Point2, dir: Vec2) -> [Option<f64>; 2] {
    let [alpha, _, _, beta, _, gamma] = in_frame(q, origin, dir, dir.perp());
    let size = alpha.abs().max(beta.abs()).max(gamma.abs());
    if alpha.abs() <= 1e-12 * size {
        // Parallell med en asymptote eller aksen: høyst ett møtepunkt.
        return [(beta.abs() > 1e-12 * size).then(|| -gamma / beta), None];
    }
    let disc = beta * beta - 4.0 * alpha * gamma;
    // `γ` er `Q` i `origin`, og avrundingen i den følger leddene, ikke summen: en linje som
    // berører, kan få en liten negativ diskriminant (#51). Bare avrundingen, ikke `TOUCH`, så en
    // linje like utenfor ikke blir en tangent.
    let rounding = 4.0 * alpha.abs() * 16.0 * f64::EPSILON * terms(q, origin);
    if disc.abs() <= TOUCH * (beta * beta + (4.0 * alpha * gamma).abs()) + rounding {
        return [Some(-beta / (2.0 * alpha)), None];
    }
    if disc < 0.0 {
        return [None, None];
    }
    // Den stabile formelen unngår tap av siffer når β² er mye større enn 4αγ.
    let k = -0.5 * (beta + disc.sqrt().copysign(beta));
    let (s, t) = (k / alpha, gamma / k);
    [Some(s.min(t)), Some(s.max(t))]
}

/// Er linjen så nær å berøre kjeglesnittet, eller så nær parallell med en asymptote (eller aksen til
/// en parabel), at flyttallene ikke avgjør sikkert om og hvor de møtes? `limit` er relativ til
/// størrelsen på kurven.
pub(crate) fn delicate(line: Linear, conic: &Conic, limit: f64) -> bool {
    let size = match conic.shape {
        ConicShape::Ellipse { a, b, .. } | ConicShape::Hyperbola { a, b, .. } => a.max(b),
        ConicShape::Parabola { p, .. } => p.abs(),
        ConicShape::Lines(_) => 1.0,
        ConicShape::Point(_) | ConicShape::Empty => return false,
    };
    let Some(unit) = line.dir.unit() else { return false };
    let (q, start, dir) = match own_frame(conic) {
        Some((origin, axis, local)) => {
            let (v, from) = (axis.perp(), line.at(line.project_unbounded(origin)) - origin);
            let turned = |p: Point2| Point2::new(p.dot(axis), p.dot(v));
            (local, turned(from), turned(unit))
        }
        None => (conic.q, line.origin, unit),
    };
    let [alpha, _, _, beta, _, gamma] = in_frame(&q, start, dir * size, dir.perp() * size);
    let largest = alpha.abs().max(beta.abs()).max(gamma.abs());
    let square = beta * beta;
    // `γ` er en sum som er nær null når fotpunktet er nær berøringspunktet; leddene er det ikke.
    let whole = square + 4.0 * alpha.abs() * terms(&q, start);
    alpha.abs() <= 1e3 * limit * largest || (square - 4.0 * alpha * gamma).abs() <= limit * whole
}

/// Skjæringene mellom en rett kurve og et kjeglesnitt, ordnet langs den rette kurven. Plassene
/// utenfor kurvens parameterområde er tomme.
pub(crate) fn linear_conic(line: Linear, conic: &Conic) -> [Option<Point2>; 2] {
    if matches!(conic.shape, ConicShape::Empty) {
        return [None, None];
    }
    if let ConicShape::Point(p) = conic.shape {
        return [(line.distance(p) <= 1e-9 * (1.0 + p.norm())).then_some(p), None];
    }
    // En dobbel linje har hvert møtepunkt to ganger; den regnes som den linjen den er.
    let params = match own_frame(conic) {
        // Regnet i kjeglesnittets egen ramme fra fotpunktet på linjen: i `q` er konstantleddet
        // omtrent kvadratet av avstanden til origo, og langt ute (sentrum i x = 20 000 og
        // halvakse 1/4) forsvant skjæringene i avrundingen (#51).
        Some((origin, axis, local)) => {
            let (v, d) = (axis.perp(), line.dir);
            let shift = line.project_unbounded(origin);
            let from = line.at(shift) - origin;
            let start = Point2::new(from.dot(axis), from.dot(v));
            line_parameters(&local, start, Point2::new(d.dot(axis), d.dot(v)))
                .map(|t| t.map(|t| t + shift))
        }
        None => line_parameters(&conic.q, line.origin, line.dir),
    };
    params.map(|t| t.filter(|t| line.contains_param(*t)).map(|t| line.at(t)))
}

/// Origo, aksen og koeffisientene i kjeglesnittets egen ramme (sentrum eller toppunkt, aksen og
/// normalen), der tallene er små også når kurven ligger langt fra origo. `None` for de utartede.
fn own_frame(conic: &Conic) -> Option<(Point2, Vec2, [f64; 6])> {
    Some(match conic.shape {
        ConicShape::Ellipse { center, axis, a, b } => {
            (center, axis, [1.0 / (a * a), 0.0, 1.0 / (b * b), 0.0, 0.0, -1.0])
        }
        ConicShape::Hyperbola { center, axis, a, b } => {
            (center, axis, [1.0 / (a * a), 0.0, -1.0 / (b * b), 0.0, 0.0, -1.0])
        }
        ConicShape::Parabola { vertex, axis, p } => {
            (vertex, axis, [0.0, 0.0, 1.0, -4.0 * p, 0.0, 0.0])
        }
        _ => return None,
    })
}

/// Er de to likningene den samme kurven?
fn same(a: &[f64; 6], b: &[f64; 6]) -> bool {
    let pivot = (0..6).max_by(|i, j| a[*i].abs().total_cmp(&a[*j].abs())).unwrap_or(0);
    let k = b[pivot] / a[pivot];
    let size = b.iter().fold(0.0f64, |m, v| m.max(v.abs()));
    k != 0.0 && a.iter().zip(b).all(|(x, y)| (x * k - y).abs() <= 1e-9 * size)
}

/// Kandidatene der `other` møter et ikke-utartet kjeglesnitt.
fn candidates(conic: &Conic, other: &[f64; 6]) -> Vec<Point2> {
    match &conic.shape {
        ConicShape::Lines(lines) => {
            let Some(other) = Conic::from_coefficients(*other) else { return Vec::new() };
            return lines.iter().flat_map(|l| linear_conic(l.linear(), &other)).flatten().collect();
        }
        ConicShape::Point(p) => return vec![*p],
        ConicShape::Empty => return Vec::new(),
        _ => {}
    }
    let Some((poly, turn)) = along(conic, other) else { return Vec::new() };
    let point = |s: f64| match &conic.shape {
        ConicShape::Hyperbola { center, axis, a, b } => (s.abs() > 1e-12).then(|| {
            let (x, y) = (a * (s + 1.0 / s) / 2.0, b * (s - 1.0 / s) / 2.0);
            *center + *axis * x + axis.perp() * y
        }),
        ConicShape::Ellipse { .. } => conic.point_at(turn + 2.0 * s.atan()),
        _ => conic.point_at(s),
    };
    real_roots(&poly).into_iter().filter_map(point).collect()
}

/// Parametriseringen av kjeglesnittet satt inn i den andre likningen: et polynom av grad høyst fire,
/// og for en ellipse hvor mye parameteren er vridd.
fn along(conic: &Conic, other: &[f64; 6]) -> Option<([f64; 5], f64)> {
    Some(match &conic.shape {
        ConicShape::Parabola { vertex, axis, p } => {
            let [a, b, c, d, e, f] = in_frame(other, *vertex, *axis, axis.perp());
            let k = 1.0 / (4.0 * p);
            ([f, e, c + d * k, b * k, a * k * k], 0.0)
        }
        ConicShape::Hyperbola { center, axis, a: ha, b: hb } => {
            let [a, b, c, d, e, f] = in_frame(other, *center, *axis, axis.perp());
            // x = a(s + 1/s)/2, y = b(s − 1/s)/2 går gjennom begge grenene; gang med 4s².
            let (aa, bb, cc) = (a * ha * ha, b * ha * hb, c * hb * hb);
            let (dd, ee) = (2.0 * d * ha, 2.0 * e * hb);
            let poly =
                [aa - bb + cc, dd - ee, 2.0 * aa - 2.0 * cc + 4.0 * f, dd + ee, aa + bb + cc];
            (poly, 0.0)
        }
        ConicShape::Ellipse { center, axis, a: ea, b: eb } => {
            let [a, b, c, d, e, f] = in_frame(other, *center, *axis, axis.perp());
            // Vri parameteren så punktet t = ∞ ikke ligger i nærheten av en skjæring.
            let turn = (0..8)
                .map(|i| f64::from(i) * std::f64::consts::FRAC_PI_4 + 0.1)
                .max_by(|s, t| {
                    let far = |phi: f64| {
                        let t = phi + std::f64::consts::PI;
                        value_at(&[a, b, c, d, e, f], Point2::new(ea * t.cos(), eb * t.sin())).abs()
                    };
                    far(*s).total_cmp(&far(*t))
                })
                .unwrap_or(0.0);
            let (cos, sin) = (turn.cos(), turn.sin());
            // x = a·cos(θ), y = b·sin(θ) med θ = vri + 2·atan(s); gang med (1 + s²)².
            let x = [ea * cos, -2.0 * ea * sin, -ea * cos];
            let y = [eb * sin, 2.0 * eb * cos, -eb * sin];
            let w = [1.0, 0.0, 1.0];
            let mut poly = [0.0; 5];
            for i in 0..3 {
                for j in 0..3 {
                    poly[i + j] += a * x[i] * x[j]
                        + b * x[i] * y[j]
                        + c * y[i] * y[j]
                        + d * x[i] * w[j]
                        + e * y[i] * w[j]
                        + f * w[i] * w[j];
                }
            }
            (poly, turn)
        }
        ConicShape::Lines(_) | ConicShape::Point(_) | ConicShape::Empty => return None,
    })
}

/// Noen steg Newton på de to likningene samtidig.
fn polish(a: &[f64; 6], b: &[f64; 6], mut p: Point2) -> Point2 {
    let residual = |p: Point2| value_at(a, p).abs() + value_at(b, p).abs();
    for _ in 0..8 {
        let (ga, gb) = (gradient(a, p), gradient(b, p));
        let det = ga.cross(gb);
        if det.abs() <= 1e-8 * ga.norm() * gb.norm() {
            break;
        }
        let (va, vb) = (value_at(a, p), value_at(b, p));
        let step = Point2::new((va * gb.y - vb * ga.y) / det, (ga.x * vb - gb.x * va) / det);
        let next = p - step;
        if !next.is_finite() || residual(next) >= residual(p) {
            break;
        }
        p = next;
    }
    p
}

/// Ligger punktet på `Q = 0`, innenfor avrundingen?
fn lies_on(q: &[f64; 6], p: Point2) -> bool {
    value_at(q, p).abs() <= 1e-7 * terms(q, p).max(1e-300)
}

/// Summen av leddene i `Q(p)` i absoluttverdi: størrelsen avrundingen i `Q(p)` måles mot.
fn terms(q: &[f64; 6], p: Point2) -> f64 {
    (q[0] * p.x * p.x).abs()
        + (q[1] * p.x * p.y).abs()
        + (q[2] * p.y * p.y).abs()
        + (q[3] * p.x).abs()
        + (q[4] * p.y).abs()
        + q[5].abs()
}

/// Alle skjæringspunktene mellom to kjeglesnitt (høyst fire), sortert etter `x` og så `y`.
/// Sammenfallende kurver gir ingen.
pub(crate) fn intersect_all(a: &Conic, b: &Conic) -> Vec<Point2> {
    // Regnet med origo i det minste kjeglesnittet, der skjæringene ligger, så koeffisientene er
    // små også langt ute (#51). Med origo i det største ble den lille kurvens konstantledd stort,
    // og nære skjæringer forsvant i avrundingen.
    let origin = shared_origin(a, b);
    let (a, b) = if extent(b) < extent(a) { (b, a) } else { (a, b) };
    let (Some(a), Some(b)) = (moved(a, origin), moved(b, origin)) else { return Vec::new() };
    // Ved lik rang parametriseres det første, altså det minste.
    let mut out = intersect_near(&a, &b);
    for p in &mut out {
        *p = *p + origin;
    }
    out
}

/// Punktet skjæringene mellom kurvene regnes og ordnes fra ([`intersect_all`]).
pub(crate) fn shared_origin(a: &Conic, b: &Conic) -> Point2 {
    let (a, b) = if extent(b) < extent(a) { (b, a) } else { (a, b) };
    own_frame(a).or_else(|| own_frame(b)).map_or(Point2::new(0.0, 0.0), |(origin, ..)| origin)
}

fn extent(c: &Conic) -> f64 {
    match c.shape {
        ConicShape::Ellipse { a, b, .. } => a.max(b),
        _ => f64::INFINITY,
    }
}

/// Er det i flyttall usikkert om kurvene berører hverandre, møtes tett eller går klar? Da har
/// likningen for møtepunktene to røtter, reelle eller ikke, som ligger svært tett.
pub(crate) fn delicate_pair(a: &Conic, b: &Conic) -> bool {
    /// Så tett, relativt til hvor spredt røttene ligger.
    const CLOSE: f64 = 1e-4;
    let origin = shared_origin(a, b);
    let (Some(a), Some(b)) = (moved(a, origin), moved(b, origin)) else { return false };
    if same(&a.q, &b.q) {
        return false;
    }
    let (first, second) = if rank(&a) >= rank(&b) { (a, b) } else { (b, a) };
    if let ConicShape::Lines(lines) = &first.shape {
        return lines.iter().any(|l| delicate(l.linear(), &second, CLOSE * CLOSE));
    }
    let Some((c, _)) = along(&first, &second.q) else { return false };
    let largest = c.iter().fold(0.0f64, |m, v| m.max(v.abs()));
    let Some(n) = c.iter().rposition(|v| v.abs() > 1e-14 * largest) else { return false };
    let c = &c[..=n];
    let spread =
        (0..n).map(|i| (c[i] / c[n]).abs().powf(1.0 / (n - i) as f64)).fold(0.0f64, f64::max);
    let slope: Vec<f64> = c.iter().enumerate().skip(1).map(|(i, v)| v * i as f64).collect();
    real_roots(&slope).into_iter().any(|t| {
        (horner(c, t) / c[n]).abs() <= CLOSE * CLOSE * spread.powi(i32::try_from(n).unwrap_or(4))
    })
}

/// Kjeglesnittet flyttet så `origin` blir origo, regnet fra den kanoniske formen.
fn moved(conic: &Conic, origin: Point2) -> Option<Conic> {
    let back = |p: Point2| p - origin;
    Conic::from_shape(match &conic.shape {
        ConicShape::Ellipse { center, axis, a, b } => {
            ConicShape::Ellipse { center: back(*center), axis: *axis, a: *a, b: *b }
        }
        ConicShape::Hyperbola { center, axis, a, b } => {
            ConicShape::Hyperbola { center: back(*center), axis: *axis, a: *a, b: *b }
        }
        ConicShape::Parabola { vertex, axis, p } => {
            ConicShape::Parabola { vertex: back(*vertex), axis: *axis, p: *p }
        }
        ConicShape::Lines(lines) => ConicShape::Lines(
            lines.iter().map(|l| Line::new(back(l.origin), l.dir)).collect::<Option<_>>()?,
        ),
        ConicShape::Point(p) => ConicShape::Point(back(*p)),
        ConicShape::Empty => ConicShape::Empty,
    })
}

/// Hvor godt kjeglesnittet egner seg til å parametriseres: helst ikke utartet, gjerne en ellipse.
fn rank(c: &Conic) -> u8 {
    match c.shape {
        ConicShape::Point(_) | ConicShape::Empty => 0,
        ConicShape::Lines(_) => 1,
        ConicShape::Ellipse { .. } => 4,
        ConicShape::Parabola { .. } => 3,
        ConicShape::Hyperbola { .. } => 2,
    }
}

fn intersect_near(a: &Conic, b: &Conic) -> Vec<Point2> {
    if same(&a.q, &b.q) {
        return Vec::new();
    }
    let (first, second) = if rank(a) >= rank(b) { (a, b) } else { (b, a) };
    let mut out: Vec<Point2> = Vec::new();
    for p in candidates(first, &second.q) {
        let p = polish(&first.q, &second.q, p);
        let new = out.iter().all(|q| q.distance(p) > 1e-6 * (1.0 + p.norm()));
        if p.is_finite() && new && lies_on(&second.q, p) {
            out.push(p);
        }
    }
    sort(&mut out);
    out.truncate(4);
    out
}

/// Stigende etter `x` og så `y`. Nesten like x regnes som like, så rekkefølgen ikke avgjøres av
/// avrunding.
fn sort(points: &mut [Point2]) {
    points.sort_by(order);
}

/// Rekkefølgen i [`sort`].
pub(crate) fn order(p: &Point2, q: &Point2) -> std::cmp::Ordering {
    if (p.x - q.x).abs() <= 1e-9 * (1.0 + p.x.abs()) {
        p.y.total_cmp(&q.y)
    } else {
        p.x.total_cmp(&q.x)
    }
}

fn proper(conic: &Conic) -> bool {
    matches!(
        conic.shape,
        ConicShape::Ellipse { .. } | ConicShape::Hyperbola { .. } | ConicShape::Parabola { .. }
    )
}

/// Polarlinjen til punktet `p`. `None` når den ligger i det uendelige (`p` i sentrum).
pub fn polar(conic: &Conic, p: Point2) -> Option<Line> {
    let [a, b, c, d, e, f] = conic.q;
    let normal = Point2::new(a * p.x + b / 2.0 * p.y + d / 2.0, b / 2.0 * p.x + c * p.y + e / 2.0);
    let offset = d / 2.0 * p.x + e / 2.0 * p.y + f;
    let size = conic.q.iter().fold(0.0f64, |m, v| m.max(v.abs())) * (1.0 + p.norm());
    (normal.norm() > 1e-12 * size).then(|| line_from(normal.x, normal.y, offset))?
}

/// Ligger `p` på kurven?
pub(crate) fn is_on(conic: &Conic, p: Point2) -> bool {
    conic.distance(p).is_some_and(|d| d <= 1e-8 * (1.0 + p.norm()))
}

/// Berøringspunktet og tangenten nr. `index` (0 eller 1) fra `p`. Ligger `p` på kurven, er det bare
/// tangent 0.
pub(crate) fn tangent(conic: &Conic, p: Point2, index: usize) -> Option<(Point2, Line)> {
    if !proper(conic) {
        return None;
    }
    let polar = polar(conic, p)?;
    if is_on(conic, p) {
        return (index == 0).then(|| Some((p, Line::new(p, polar.dir)?))).flatten();
    }
    let touch = linear_conic(polar.linear(), conic);
    // Berøringspunktene ligger langs polarlinjen; én berøring alene kan ikke forekomme utenfor
    // kurven, bortsett fra fra et punkt på en asymptote.
    let touch = (*touch.get(index)?)?;
    Some((touch, Line::through(p, touch)?))
}

/// Kjeglesnittet gjennom fem punkter. `None` når punktene ikke bestemmer det entydig.
pub(crate) fn five_points(points: [Point2; 5]) -> Option<Conic> {
    let center = points.iter().fold(Point2::new(0.0, 0.0), |s, p| s + *p) * 0.2;
    let spread = points.iter().map(|p| p.distance(center)).fold(0.0, f64::max);
    (spread > 0.0 && spread.is_finite()).then_some(())?;
    // Regn i normerte koordinater, så alle leddene får samme størrelsesorden.
    let mut m: [[f64; 6]; 5] = std::array::from_fn(|i| {
        let p = (points[i] - center) * (1.0 / spread);
        [p.x * p.x, p.x * p.y, p.y * p.y, p.x, p.y, 1.0]
    });
    let mut column: [usize; 6] = [0, 1, 2, 3, 4, 5];
    for k in 0..5 {
        let (row, col) = (k..5)
            .flat_map(|r| (k..6).map(move |c| (r, c)))
            .max_by(|a, b| m[a.0][a.1].abs().total_cmp(&m[b.0][b.1].abs()))?;
        if m[row][col].abs() <= 1e-10 {
            return None;
        }
        m.swap(k, row);
        for r in &mut m {
            r.swap(k, col);
        }
        column.swap(k, col);
        for r in k + 1..5 {
            let factor = m[r][k] / m[k][k];
            for c in k..6 {
                m[r][c] -= factor * m[k][c];
            }
        }
    }
    let mut solution = [0.0; 6];
    solution[5] = 1.0;
    for k in (0..5).rev() {
        let rest: f64 = (k + 1..6).map(|c| m[k][c] * solution[c]).sum();
        solution[k] = -rest / m[k][k];
    }
    let mut local = [0.0; 6];
    for (value, column) in solution.iter().zip(column) {
        local[column] = *value;
    }
    let size = local.iter().fold(0.0f64, |m, v| m.max(v.abs()));
    let local = local.map(|v| if v.abs() <= 1e-12 * size { 0.0 } else { v / size });
    let normalised = Conic::from_coefficients(local)?;
    // Tilbake til de opprinnelige koordinatene gjennom den kanoniske formen, som tåler det best.
    let map = |p: Point2| center + p * spread;
    let line = |l: &Line| Line::new(map(l.origin), l.dir);
    Conic::from_shape(match normalised.shape {
        ConicShape::Ellipse { center: c, axis, a, b } => {
            ConicShape::Ellipse { center: map(c), axis, a: a * spread, b: b * spread }
        }
        ConicShape::Hyperbola { center: c, axis, a, b } => {
            ConicShape::Hyperbola { center: map(c), axis, a: a * spread, b: b * spread }
        }
        ConicShape::Parabola { vertex, axis, p } => {
            ConicShape::Parabola { vertex: map(vertex), axis, p: p * spread }
        }
        ConicShape::Lines(lines) => {
            ConicShape::Lines(lines.iter().map(line).collect::<Option<_>>()?)
        }
        ConicShape::Point(p) => ConicShape::Point(map(p)),
        ConicShape::Empty => ConicShape::Empty,
    })
}
