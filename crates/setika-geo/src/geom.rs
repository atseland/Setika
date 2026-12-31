//! Analytisk geometri i planet: vektorregning, parametriserte kurver, skjæringer og avbildninger.

use std::f64::consts::TAU;
use std::ops::{Add, Mul, Neg, Sub};

use serde::{Deserialize, Serialize};

/// Relativ toleranse for «sammenfallende», «parallell» og «på kanten».
pub const EPS: f64 = 1e-9;

/// Et punkt (eller en vektor) i planet.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Point2 {
    pub x: f64,
    pub y: f64,
}

/// Samme representasjon som [`Point2`], brukt der verdien er en retning eller forflytning.
pub(crate) type Vec2 = Point2;

impl Point2 {
    pub fn new(x: f64, y: f64) -> Self {
        Point2 { x, y }
    }

    pub fn distance(self, other: Point2) -> f64 {
        (self - other).norm()
    }

    pub fn norm(self) -> f64 {
        self.x.hypot(self.y)
    }

    pub fn dot(self, other: Vec2) -> f64 {
        self.x * other.x + self.y * other.y
    }

    /// z-komponenten av kryssproduktet.
    pub fn cross(self, other: Vec2) -> f64 {
        self.x * other.y - self.y * other.x
    }

    /// Dreid 90° mot klokka.
    pub fn perp(self) -> Vec2 {
        Vec2::new(-self.y, self.x)
    }

    /// Enhetsvektor, eller `None` for (tilnærmet) nullvektoren.
    pub fn unit(self) -> Option<Vec2> {
        let n = self.norm();
        (n.is_finite() && n > f64::MIN_POSITIVE).then(|| self * (1.0 / n))
    }

    /// Retningsvinkelen i `[0, 2π)`.
    pub fn angle(self) -> f64 {
        normalize_angle(self.y.atan2(self.x))
    }

    pub fn polar(angle: f64) -> Vec2 {
        let (s, c) = sin_cos(angle);
        Vec2::new(c, s)
    }

    pub fn midpoint(self, other: Point2) -> Point2 {
        (self + other) * 0.5
    }

    pub fn is_finite(self) -> bool {
        self.x.is_finite() && self.y.is_finite()
    }

    /// Sammenfallende innenfor relativ toleranse.
    pub fn coincides(self, other: Point2) -> bool {
        let scale = 1.0 + self.norm().max(other.norm());
        self.distance(other) <= EPS * 1e-3 * scale
    }
}

impl Add for Point2 {
    type Output = Point2;
    fn add(self, o: Point2) -> Point2 {
        Point2::new(self.x + o.x, self.y + o.y)
    }
}

impl Sub for Point2 {
    type Output = Point2;
    fn sub(self, o: Point2) -> Point2 {
        Point2::new(self.x - o.x, self.y - o.y)
    }
}

impl Mul<f64> for Point2 {
    type Output = Point2;
    fn mul(self, k: f64) -> Point2 {
        Point2::new(self.x * k, self.y * k)
    }
}

impl Neg for Point2 {
    type Output = Point2;
    fn neg(self) -> Point2 {
        Point2::new(-self.x, -self.y)
    }
}

pub fn normalize_angle(a: f64) -> f64 {
    let a = a.rem_euclid(TAU);
    if TAU - a < 1e-12 { 0.0 } else { a }
}

/// `(sin, cos)`, eksakt for hele kvarte omdreininger (L3-C-1): `cos(π)` er `-1`, men `sin(π)` i
/// flyttall er `1.2e-16`, og da får et punkt dreid 180° om origo en støy-koordinat i stedet for 0.
/// Vinkelen regnes som en kvart omdreining bare når den ligger innenfor avrundingen fra en
/// gradomregning (noen få ulp) og er så liten at den avrundingen er mye mindre enn en kvart
/// omdreining; alle andre vinkler gir `f64::sin_cos`.
pub fn sin_cos(angle: f64) -> (f64, f64) {
    let quarters = angle / std::f64::consts::FRAC_PI_2;
    let n = quarters.round();
    // Gradomregningen og delingen gir hver høyst ett par ulp. Over 2^20 kvarte omdreininger
    // (262 144 hele) snappes ingenting.
    let rounding = 8.0 * f64::EPSILON * n.abs().max(1.0);
    if !quarters.is_finite() || n.abs() > 1_048_576.0 || (quarters - n).abs() > rounding {
        return angle.sin_cos();
    }
    match n.rem_euclid(4.0) as u8 {
        0 => (0.0, 1.0),
        1 => (1.0, 0.0),
        2 => (0.0, -1.0),
        _ => (-1.0, 0.0),
    }
}

/// Vinkelen mot klokka fra `from` til `to`, i `[0, 2π)`.
pub fn ccw_angle(from: Vec2, to: Vec2) -> f64 {
    normalize_angle(from.cross(to).atan2(from.dot(to)))
}

/// En rett kurve `origin + t·dir` med `t` i `[min, max]` (linje, stråle eller linjestykke).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Linear {
    pub origin: Point2,
    pub dir: Vec2,
    pub min: f64,
    pub max: f64,
}

impl Linear {
    pub fn at(self, t: f64) -> Point2 {
        self.origin + self.dir * t
    }

    /// Parameteren til nærmeste punkt på den uendelige linjen.
    pub fn project_unbounded(self, p: Point2) -> f64 {
        let len2 = self.dir.dot(self.dir);
        if len2 > 0.0 { (p - self.origin).dot(self.dir) / len2 } else { 0.0 }
    }

    /// Parameteren til nærmeste punkt på selve kurven.
    pub fn project(self, p: Point2) -> f64 {
        self.project_unbounded(p).clamp(self.min, self.max)
    }

    pub fn contains_param(self, t: f64) -> bool {
        t >= self.min - EPS && t <= self.max + EPS
    }

    pub fn distance(self, p: Point2) -> f64 {
        p.distance(self.at(self.project(p)))
    }
}

/// Skjæring mellom to rette kurver. `None` hvis de er parallelle eller ikke møtes.
pub fn linear_linear(a: Linear, b: Linear) -> Option<Point2> {
    let (u, v) = (a.dir.unit()?, b.dir.unit()?);
    if u.cross(v).abs() <= EPS * 1e-3 {
        return None;
    }
    let denom = a.dir.cross(b.dir);
    let w = b.origin - a.origin;
    let t = w.cross(b.dir) / denom;
    let s = w.cross(a.dir) / denom;
    (a.contains_param(t) && b.contains_param(s)).then(|| a.at(t))
}

/// Halve korden i avstand `along` fra sentrum. Ligger korden innenfor avrundingsfeilen (noen få ulp av
/// `scale`) fra sirkelen, er det en berøring og korden er null: ellers ble ett punkt til to med
/// `sqrt(ulp)` mellom.
fn half_chord(radius: f64, along: f64, scale: f64) -> f64 {
    let gap = radius - along.abs();
    if gap <= ROUNDING * scale { 0.0 } else { (gap * (radius + along.abs())).sqrt() }
}

/// Avrundingsfeilen i en avstand regnet av koordinater, som del av det største tallet.
const ROUNDING: f64 = 64.0 * f64::EPSILON;

/// Skjæring mellom rett kurve og sirkel. Indeks 0 er løsningen med minst parameter langs kurven,
/// indeks 1 den andre, som mangler når linjen bare berører sirkelen ([`once`]). Rekkefølgen er
/// dermed stabil under drag.
pub fn linear_circle(l: Linear, center: Point2, radius: f64) -> [Option<Point2>; 2] {
    if l.dir.unit().is_none() {
        return [None, None];
    }
    let t0 = l.project_unbounded(center);
    let d = center.distance(l.at(t0));
    if d > radius + EPS * (1.0 + radius) {
        return [None, None];
    }
    // `(r - d)(r + d)` bevarer presisjonen nær tangering.
    let scale = 1.0 + l.origin.x.abs().max(l.origin.y.abs()) + center.x.abs().max(center.y.abs());
    let h = half_chord(radius, d, scale + radius) / l.dir.norm();
    once([t0 - h, t0 + h].map(|t| l.contains_param(t).then(|| l.at(t))))
}

/// En berøring er ett punkt: like løsninger står bare på den første plassen, som for kjeglesnitt
/// og grafer. Det andre objektet er udefinert så lenge kurvene berører hverandre (#268).
fn once([first, second]: [Option<Point2>; 2]) -> [Option<Point2>; 2] {
    [first, second.filter(|p| first != Some(*p))]
}

/// Skjæring mellom to sirkler. Indeks 0 ligger til venstre for retningen fra første til andre
/// sentrum, indeks 1 til høyre; berører de hverandre, er det bare indeks 0 ([`once`]).
pub fn circle_circle(c1: Point2, r1: f64, c2: Point2, r2: f64) -> [Option<Point2>; 2] {
    let delta = c2 - c1;
    let d = delta.norm();
    // Bare avrundingsfeil i koordinatene og radiene regnes som berøring (L3-G-5): noen få ulp av
    // de største tallene. To sirkler 10⁻⁹ fra hverandre, eller 10⁻⁶ langt ute, skjærer ikke
    // hverandre, mens en konstruert berøring (avvik rundt 10⁻¹⁵) fortsatt gir punktet.
    let scale = 1.0 + c1.x.abs().max(c1.y.abs()) + c2.x.abs().max(c2.y.abs()) + r1 + r2;
    let tol = ROUNDING * scale;
    if c1.coincides(c2) || d > r1 + r2 + tol || d < (r1 - r2).abs() - tol {
        return [None, None];
    }
    let u = delta * (1.0 / d);
    let along = (d * d + r1 * r1 - r2 * r2) / (2.0 * d);
    let h = half_chord(r1, along, scale);
    let base = c1 + u * along;
    once([Some(base + u.perp() * h), Some(base - u.perp() * h)])
}

/// Berøringspunktet og tangentretningen for tangent nr. `index` (0 eller 1) fra `p` til sirkelen.
/// `None` når punktet ligger inni sirkelen, og for den andre tangenten når det ligger på den: der er
/// det bare én.
pub fn tangent(p: Point2, center: Point2, radius: f64, index: usize) -> Option<(Point2, Vec2)> {
    let radial = p - center;
    let d = radial.norm();
    let tol = EPS * (1.0 + radius);
    if index > 1 || radius <= 0.0 || d < radius - tol {
        return None;
    }
    let sign = if index == 0 { 1.0 } else { -1.0 };
    if d <= radius + tol {
        return (index == 0).then_some((p, radial.unit()?.perp()));
    }
    let touch = center + Point2::polar(radial.angle() + sign * (radius / d).acos()) * radius;
    Some((touch, touch - p))
}

/// Omsentrum og omradius, eller `None` når punktene ligger på linje.
pub fn circumcircle(a: Point2, b: Point2, c: Point2) -> Option<(Point2, f64)> {
    let (u, v) = (b - a, c - a);
    if u.unit()?.cross(v.unit()?).abs() <= EPS * 1e-3 {
        return None;
    }
    let d = 2.0 * u.cross(v);
    let (uu, vv) = (u.dot(u), v.dot(v));
    let offset = Point2::new((v.y * uu - u.y * vv) / d, (u.x * vv - v.x * uu) / d);
    Some((a + offset, offset.norm()))
}

/// Areal med fortegn (positivt mot klokka).
pub fn signed_area(points: &[Point2]) -> f64 {
    let Some(&first) = points.first() else { return 0.0 };
    edges(points).map(|(a, b)| (a - first).cross(b - first)).sum::<f64>() / 2.0
}

/// Arealet av en enkel mangekant, eller `None` når den krysser seg selv ([`crosses_itself`]).
pub fn polygon_area(points: &[Point2]) -> Option<f64> {
    (!crosses_itself(points)).then(|| signed_area(points).abs())
}

/// Krysser eller berører mangekanten seg selv? To kanter som ikke støter inntil hverandre, og
/// som har et punkt felles, gjør at «arealet» ikke er entydig: omløp med fortegn, fylt område og
/// partallsregel gir ulike tall. Skolens areal gjelder enkle mangekanter, så slike mangekanter
/// har ikke noe areal (L3-G-4). Et hjørne som gjentas rett etter seg selv, også første hjørne
/// skrevet på nytt til slutt, er bare en kant med lengde null (L3-C-5).
pub fn crosses_itself(points: &[Point2]) -> bool {
    let same = |a: Point2, b: Point2| (a - b).norm() <= EPS;
    let mut corners: Vec<Point2> = Vec::with_capacity(points.len());
    for &p in points {
        if !corners.last().is_some_and(|&q| same(p, q)) {
            corners.push(p);
        }
    }
    while corners.len() > 1 && same(corners[0], corners[corners.len() - 1]) {
        corners.pop();
    }
    let points = corners.as_slice();
    let n = points.len();
    if n < 4 {
        return false;
    }
    let sides: Vec<(Point2, Point2)> = edges(points).collect();
    for i in 0..n {
        for j in i + 1..n {
            // Naboer deler et hjørne, og første og siste kant også.
            if j == i + 1 || (i == 0 && j == n - 1) {
                continue;
            }
            if segments_meet(sides[i], sides[j]) {
                return true;
            }
        }
    }
    false
}

/// Har de to linjestykkene et punkt felles (også i endepunktene)?
fn segments_meet((a, b): (Point2, Point2), (c, d): (Point2, Point2)) -> bool {
    // Fortegnet til `p` sett fra `from`→`to`, med toleranse for punkter på linja.
    let side = |from: Point2, to: Point2, p: Point2| {
        let (u, v) = (to - from, p - from);
        let scale = u.norm() * v.norm().max(u.norm());
        let cross = u.cross(v);
        if cross.abs() <= EPS * 1e-3 * scale {
            0
        } else if cross > 0.0 {
            1
        } else {
            -1
        }
    };
    let on_segment = |from: Point2, to: Point2, p: Point2| {
        let (lo_x, hi_x) = (from.x.min(to.x) - EPS, from.x.max(to.x) + EPS);
        let (lo_y, hi_y) = (from.y.min(to.y) - EPS, from.y.max(to.y) + EPS);
        (lo_x..=hi_x).contains(&p.x) && (lo_y..=hi_y).contains(&p.y)
    };
    let (d1, d2) = (side(a, b, c), side(a, b, d));
    let (d3, d4) = (side(c, d, a), side(c, d, b));
    if d1 * d2 < 0 && d3 * d4 < 0 {
        return true;
    }
    (d1 == 0 && on_segment(a, b, c))
        || (d2 == 0 && on_segment(a, b, d))
        || (d3 == 0 && on_segment(c, d, a))
        || (d4 == 0 && on_segment(c, d, b))
}

/// Kantene i en lukket mangekant.
pub fn edges(points: &[Point2]) -> impl Iterator<Item = (Point2, Point2)> + '_ {
    points.iter().zip(points.iter().cycle().skip(1)).map(|(a, b)| (*a, *b))
}

pub fn perimeter(points: &[Point2]) -> f64 {
    edges(points).map(|(a, b)| a.distance(b)).sum()
}

pub fn segment(a: Point2, b: Point2) -> Linear {
    Linear { origin: a, dir: b - a, min: 0.0, max: 1.0 }
}

/// Punktet en andel `f` (modulo 1) rundt omkretsen, målt fra første hjørne.
pub fn polygon_at(points: &[Point2], f: f64) -> Option<Point2> {
    let total = perimeter(points);
    let mut left = f.rem_euclid(1.0) * total;
    for (a, b) in edges(points) {
        let len = a.distance(b);
        if left <= len && len > 0.0 {
            return Some(segment(a, b).at(left / len));
        }
        left -= len;
    }
    points.first().copied()
}

/// Andelen av omkretsen fram til punktet på randen nærmest `p`.
pub fn polygon_project(points: &[Point2], p: Point2) -> f64 {
    let total = perimeter(points);
    if total <= 0.0 {
        return 0.0;
    }
    let mut walked = 0.0;
    let mut best = (f64::INFINITY, 0.0);
    for (a, b) in edges(points) {
        let side = segment(a, b);
        let t = side.project(p);
        let dist = p.distance(side.at(t));
        let len = a.distance(b);
        if dist < best.0 {
            best = (dist, (walked + t * len) / total);
        }
        walked += len;
    }
    best.1.rem_euclid(1.0)
}

/// Ligger `p` strengt inne i mangekanten (like-odde-regelen)?
pub fn polygon_contains(points: &[Point2], p: Point2) -> bool {
    edges(points)
        .filter(|(a, b)| (a.y > p.y) != (b.y > p.y))
        .filter(|(a, b)| p.x < a.x + (p.y - a.y) / (b.y - a.y) * (b.x - a.x))
        .count()
        % 2
        == 1
}

/// Summen av leddene, eller 0 når den er mindre enn avrundingen i leddene selv (E34 (5)): to
/// dreininger på 45° eller tre på 60° gir ellers `2·10^-16` der punktet ligger på en akse, og
/// linjelikninger med slike ledd. En sum under denne grensen kan ikke skilles fra 0 i flyttall.
fn denoised(terms: &[f64]) -> f64 {
    let sum: f64 = terms.iter().sum();
    let size: f64 = terms.iter().map(|t| t.abs()).sum();
    if sum.abs() <= 8.0 * f64::EPSILON * size { 0.0 } else { sum }
}

/// Affin avbildning `p ↦ M·p + t`. Alle som lages her er formlike avbildninger.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Affine {
    m: [[f64; 2]; 2],
    t: Vec2,
}

impl Affine {
    fn about(m: [[f64; 2]; 2], fixed: Point2) -> Affine {
        let linear = Affine { m, t: Point2::new(0.0, 0.0) };
        Affine { m, t: fixed - linear.vector(fixed) }
    }

    pub fn translation(v: Vec2) -> Affine {
        Affine { m: [[1.0, 0.0], [0.0, 1.0]], t: v }
    }

    pub fn rotation(center: Point2, angle: f64) -> Affine {
        let (s, c) = sin_cos(angle);
        Self::about([[c, -s], [s, c]], center)
    }

    pub fn dilation(center: Point2, k: f64) -> Affine {
        Self::about([[k, 0.0], [0.0, k]], center)
    }

    pub fn reflect_point(center: Point2) -> Affine {
        Self::dilation(center, -1.0)
    }

    pub fn reflect_line(origin: Point2, dir: Vec2) -> Option<Affine> {
        let u = dir.unit()?;
        let (a, b) = (u.x * u.x - u.y * u.y, 2.0 * u.x * u.y);
        Some(Self::about([[a, b], [b, -a]], origin))
    }

    pub fn point(&self, p: Point2) -> Point2 {
        let [[a, b], [c, d]] = self.m;
        Point2::new(
            denoised(&[a * p.x, b * p.y, self.t.x]),
            denoised(&[c * p.x, d * p.y, self.t.y]),
        )
    }

    pub fn vector(&self, v: Vec2) -> Vec2 {
        let [[a, b], [c, d]] = self.m;
        Point2::new(denoised(&[a * v.x, b * v.y]), denoised(&[c * v.x, d * v.y]))
    }

    /// Lengdeforholdet.
    pub fn scale(&self) -> f64 {
        Point2::new(self.m[0][0], self.m[1][0]).norm()
    }
}

#[cfg(test)]
mod tests {
    use std::f64::consts::{FRAC_PI_2, PI};

    use super::*;

    fn p(x: f64, y: f64) -> Point2 {
        Point2::new(x, y)
    }

    fn near(a: Point2, b: Point2) -> bool {
        a.distance(b) < 1e-9
    }

    #[test]
    fn distance() {
        assert_eq!(p(0.0, 0.0).distance(p(3.0, 4.0)), 5.0);
    }

    #[test]
    fn angles() {
        assert!((ccw_angle(p(1.0, 0.0), p(0.0, 1.0)) - FRAC_PI_2).abs() < 1e-12);
        assert!((ccw_angle(p(0.0, 1.0), p(1.0, 0.0)) - 3.0 * FRAC_PI_2).abs() < 1e-12);
        assert_eq!(ccw_angle(p(1.0, 0.0), p(2.0, 0.0)), 0.0);
    }

    #[test]
    fn circle_intersections_are_ordered() {
        let [left, right] = circle_circle(p(0.0, 0.0), 5.0, p(8.0, 0.0), 5.0);
        assert!(near(left.unwrap(), p(4.0, 3.0)));
        assert!(near(right.unwrap(), p(4.0, -3.0)));
        assert_eq!(circle_circle(p(0.0, 0.0), 1.0, p(5.0, 0.0), 1.0), [None, None]);
        assert_eq!(circle_circle(p(0.0, 0.0), 2.0, p(0.0, 0.0), 2.0), [None, None]);
        assert_eq!(circle_circle(p(0.0, 0.0), 5.0, p(1.0, 0.0), 1.0), [None, None]);
    }

    #[test]
    fn line_circle_and_ranges() {
        let line = Linear {
            origin: p(-10.0, 0.0),
            dir: p(1.0, 0.0),
            min: f64::NEG_INFINITY,
            max: f64::INFINITY,
        };
        let [a, b] = linear_circle(line, p(0.0, 0.0), 2.0);
        assert!(near(a.unwrap(), p(-2.0, 0.0)) && near(b.unwrap(), p(2.0, 0.0)));
        let half = segment(p(0.0, 0.0), p(10.0, 0.0));
        let [a, b] = linear_circle(half, p(0.0, 0.0), 2.0);
        assert!(a.is_none() && near(b.unwrap(), p(2.0, 0.0)));
        // En berøring er ett punkt (#268).
        assert_eq!(linear_circle(line, p(0.0, 2.0), 2.0), [Some(p(0.0, 0.0)), None]);
    }

    #[test]
    fn tangents() {
        let (t, _) = tangent(p(2.0, 0.0), p(0.0, 0.0), 1.0, 0).unwrap();
        assert!(near(t, p(0.5, 3f64.sqrt() / 2.0)));
        let (t, d) = tangent(p(1.0, 0.0), p(0.0, 0.0), 1.0, 0).unwrap();
        assert!(near(t, p(1.0, 0.0)) && near(d, p(0.0, 1.0)));
        // Fra et punkt på sirkelen er det bare én tangent (#268).
        assert!(tangent(p(1.0, 0.0), p(0.0, 0.0), 1.0, 1).is_none());
        assert!(tangent(p(0.5, 0.0), p(0.0, 0.0), 1.0, 0).is_none());
    }

    #[test]
    fn polygons() {
        let square = [p(0.0, 0.0), p(2.0, 0.0), p(2.0, 2.0), p(0.0, 2.0)];
        assert_eq!(signed_area(&square), 4.0);
        assert_eq!(perimeter(&square), 8.0);
        assert_eq!(polygon_at(&square, 0.375), Some(p(2.0, 1.0)));
        assert_eq!(polygon_project(&square, p(3.0, 1.0)), 0.375);
        assert!(polygon_contains(&square, p(1.0, 1.0)));
        assert!(!polygon_contains(&square, p(3.0, 1.0)));
    }

    /// L3-G-4: en mangekant som krysser seg selv har ikke noe areal.
    #[test]
    fn crossing_polygons_have_no_area() {
        let bow_tie = [p(0.0, 0.0), p(2.0, 2.0), p(0.0, 2.0), p(2.0, 0.0)];
        assert!(crosses_itself(&bow_tie));
        assert_eq!(polygon_area(&bow_tie), None);
        // Asymmetrisk: lisseformelen gir 9/2, men fylt areal er 5,1.
        let lopsided = [p(0.0, 0.0), p(4.0, 3.0), p(0.0, 3.0), p(1.0, 0.0)];
        assert!(crosses_itself(&lopsided));
        assert_eq!(polygon_area(&lopsided), None);
        // Enkle mangekanter, også ikke-konvekse, og trekanter har areal.
        let square = [p(0.0, 0.0), p(2.0, 0.0), p(2.0, 2.0), p(0.0, 2.0)];
        assert_eq!(polygon_area(&square), Some(4.0));
        let dart = [p(0.0, 0.0), p(4.0, 0.0), p(2.0, 1.0), p(4.0, 4.0)];
        assert!(!crosses_itself(&dart));
        assert_eq!(polygon_area(&[p(0.0, 0.0), p(4.0, 0.0), p(0.0, 3.0)]), Some(6.0));
        // Et hjørne som berører en annen kant er heller ikke en enkel mangekant.
        let pinched = [p(0.0, 0.0), p(4.0, 0.0), p(4.0, 4.0), p(2.0, 0.0), p(0.0, 4.0)];
        assert!(crosses_itself(&pinched));
    }

    /// L3-C-5/L3-G-3: et hjørne som gjentas rett etter seg selv (også første hjørne skrevet på
    /// nytt til slutt) er en kant med lengde null, ikke et kryss.
    #[test]
    fn a_repeated_neighbour_corner_is_not_a_crossing() {
        let (a, b, c) = (p(0.0, 0.0), p(4.0, 0.0), p(4.0, 3.0));
        assert_eq!(polygon_area(&[a, b, c, a]), Some(6.0));
        assert_eq!(polygon_area(&[a, b, b, c]), Some(6.0));
        let square = [p(0.0, 0.0), p(2.0, 0.0), p(2.0, 2.0), p(0.0, 2.0), p(0.0, 0.0)];
        assert_eq!(polygon_area(&square), Some(4.0));
        // Et hjørne som besøkes igjen senere, berører mangekanten selv.
        let d = p(0.0, 3.0);
        assert!(crosses_itself(&[a, b, c, b, d]));
    }

    /// L3-C-1: en kvart, halv eller hel omdreining gir eksakte koordinater, ikke `6.1e-17`.
    #[test]
    fn quarter_turns_are_exact() {
        let a = p(1.0, 0.0);
        let half = Affine::rotation(p(0.0, 0.0), 180f64.to_radians()).point(a);
        assert_eq!(half, p(-1.0, 0.0));
        assert_eq!(Affine::rotation(p(0.0, 0.0), PI).point(a), p(-1.0, 0.0));
        assert_eq!(Affine::rotation(p(0.0, 0.0), FRAC_PI_2).point(a), p(0.0, 1.0));
        assert_eq!(Affine::rotation(p(0.0, 0.0), -FRAC_PI_2).point(a), p(0.0, -1.0));
        assert_eq!(Affine::rotation(p(0.0, 0.0), 270f64.to_radians()).point(a), p(0.0, -1.0));
        assert_eq!(Affine::rotation(p(0.0, 0.0), 3600f64.to_radians()).point(a), a);
        assert_eq!(Point2::polar(FRAC_PI_2), p(0.0, 1.0));
        assert_eq!(Point2::polar(PI), p(-1.0, 0.0));
        // Andre vinkler røres ikke.
        let (s, c) = 0.5f64.sin_cos();
        assert_eq!(Point2::polar(0.5), p(c, s));
        assert_eq!(Point2::polar(FRAC_PI_2 + 1e-9).x, (FRAC_PI_2 + 1e-9).cos());
        assert!(Point2::polar(f64::NAN).x.is_nan());
        // Runde 1, F3: mange omdreininger pluss 45° er ikke en kvart omdreining.
        for turns in [1e6, 1e12, 1e15] {
            let angle = turns * FRAC_PI_2 + PI / 4.0;
            assert_eq!(sin_cos(angle), angle.sin_cos(), "{turns}");
        }
        assert_eq!(Affine::rotation(p(0.0, 0.0), 36000f64.to_radians()).point(a), a);
    }

    #[test]
    fn affine_maps() {
        assert!(near(Affine::rotation(p(1.0, 0.0), PI).point(p(2.0, 0.0)), p(0.0, 0.0)));
        let m = Affine::reflect_line(p(0.0, 0.0), p(1.0, 1.0)).unwrap();
        assert!(near(m.point(p(3.0, 1.0)), p(1.0, 3.0)));
        assert_eq!(Affine::dilation(p(0.0, 0.0), -3.0).scale(), 3.0);
    }

    /// E34 (5): gjentatte dreininger gir ikke støy der punktet ligger på en akse, også om et
    /// annet sentrum enn origo.
    /// L3-G-5: sirkler 10⁻⁹ fra hverandre skjærer ikke; berøring med avrundingsstøy gir punktet.
    #[test]
    fn circles_touch_only_within_rounding() {
        let o = Point2::new(0.0, 0.0);
        assert_eq!(circle_circle(o, 1.0, Point2::new(2.000000001, 0.0), 1.0), [None, None]);
        assert_eq!(circle_circle(o, 2.0, Point2::new(0.999999999, 0.0), 1.0), [None, None]);
        // En berøring er ett punkt (#268).
        let touch = circle_circle(o, 1.0, Point2::new(2.0, 0.0), 1.0);
        assert_eq!(touch, [Some(Point2::new(1.0, 0.0)), None]);
        // Sentrum to enheter ut i retning 60°, regnet med flyttall: berøringen står.
        let (s, c) = (PI / 3.0).sin_cos();
        let far = Point2::new(2.0 * c, 2.0 * s);
        assert!(circle_circle(o, 1.0, far, 1.0)[0].is_some_and(|p| (p.norm() - 1.0).abs() < 1e-12));
        let far = Point2::new(300.0 * c, 300.0 * s);
        assert!(circle_circle(o, 100.0, far, 200.0)[0].is_some());
        // Langt ute følger grensen flyttallspresisjonen: et mellomrom på 10⁻⁶ er ikke berøring.
        let (left, right) = (Point2::new(1_000_000.0, 0.0), Point2::new(1_000_002.000_001, 0.0));
        assert_eq!(circle_circle(left, 1.0, right, 1.0), [None, None]);
        let right = Point2::new(1_000_002.0, 0.0);
        assert!(circle_circle(left, 1.0, right, 1.0)[0].is_some());
    }

    #[test]
    fn repeated_turns_land_on_the_axes() {
        let turns = |center: Point2, start: Point2, degrees: f64, times: usize| {
            let map = Affine::rotation(center, degrees.to_radians());
            (0..times).fold(start, |p, _| map.point(p))
        };
        let origin = Point2::new(0.0, 0.0);
        assert_eq!(turns(origin, Point2::new(1.0, 0.0), 45.0, 2).x, 0.0);
        assert_eq!(turns(origin, Point2::new(1.0, 0.0), 60.0, 3).y, 0.0);
        assert_eq!(turns(origin, Point2::new(2.0, 0.0), 30.0, 3).x, 0.0);
        let center = Point2::new(3.0, -2.0);
        let p = turns(center, Point2::new(5.0, -2.0), 45.0, 2);
        assert_eq!(p.x, 3.0, "{p:?}");
        let p = turns(center, Point2::new(5.0, -2.0), 60.0, 3);
        assert_eq!(p.y, -2.0, "{p:?}");
        // Et lite, ekte tall blir stående.
        let p = Affine::rotation(origin, 1e-9).point(Point2::new(1.0, 0.0));
        assert!(p.y > 0.0);
    }
}
