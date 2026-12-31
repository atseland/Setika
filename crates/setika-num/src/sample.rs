//! Adaptiv sampling av grafer og parameterkurver til polylinjer i verdenskoordinater.
//!
//! Kurven deles rekursivt til den er flat i skjermrommet. Når delingen ikke kan gå dypere og det
//! fortsatt er et synlig sprang mellom to nabopunkter, halveres intervallet videre mot spranget:
//! krymper spranget, er kurven sammenhengende (bare bratt); ellers er det en diskontinuitet, og
//! polylinjen brytes. Slik behandles `tan x`, `1/x` og `floor x` med samme kriterium.

use std::cell::Cell;

use setika_expr::{Env, Expr};

use crate::Viewport;
use crate::func::eval_at;

/// En sammenhengende del av en kurve.
pub type Polyline = Vec<(f64, f64)>;

type Point = (f64, f64);

/// Største avvik fra rett linje (piksler) før et intervall deles.
const FLATNESS_PX: f64 = 0.25;
/// Lengste linjestykke (piksler) som godtas uten videre deling.
const MAX_SEGMENT_PX: f64 = 8.0;
/// Sprang (piksler) under denne grensen regnes alltid som sammenhengende.
const VISIBLE_JUMP_PX: f64 = 1.0;
const MAX_DEPTH: u32 = 10;
/// Avstanden fra endepunktet til prøven, som andel av intervallet: `√5 − 2`. Hullene blir høyst
/// `1/2 − PROBE` av intervallet (0,53 piksler med rutenett på 2 piksler), og andelen er
/// irrasjonal, så en periodisk kurve treffer ikke nullpunktene i prøvene også.
const PROBE: f64 = 0.236_067_977_499_789_7;
const BISECTIONS: u32 = 52;
/// Avrundingsfeil (piksler) som er så liten at den ikke synes.
const HIDDEN_NOISE_PX: f64 = 0.05;
/// Avstanden til prøvene som skiller avrundingsfeil fra kurven, som andel av avstanden til kanten.
const NOISE_PROBES: [f64; 4] = [-0.0625, -0.031_25, 0.031_25, 0.0625];
/// En kurve som er glatt mot kanten (potens, rot, logaritme), endrer seg i prøvene med høyst 0,2 av
/// endringen på halve veien til kanten.
const NOISE_SHARE: f64 = 0.25;

#[derive(Debug, Clone, Copy)]
struct Rect {
    x0: f64,
    x1: f64,
    y0: f64,
    y1: f64,
}

impl Rect {
    fn clamp(&self, p: Point) -> Point {
        (p.0.clamp(self.x0, self.x1), p.1.clamp(self.y0, self.y1))
    }

    /// Alle punktene ligger utenfor samme side.
    fn all_beyond_one_side(&self, ps: [Point; 3]) -> bool {
        ps.iter().all(|p| p.0 < self.x0)
            || ps.iter().all(|p| p.0 > self.x1)
            || ps.iter().all(|p| p.1 < self.y0)
            || ps.iter().all(|p| p.1 > self.y1)
    }
}

#[derive(Debug, Clone, Copy)]
struct Screen {
    /// Piksler per verdensenhet.
    kx: f64,
    ky: f64,
    /// Området kurven klippes til (utsnittet med margin).
    clip: Rect,
}

impl Screen {
    fn px(&self, p: Point) -> Point {
        let c = self.clip.clamp(p);
        (c.0 * self.kx, c.1 * self.ky)
    }

    fn jump(&self, a: Point, b: Point) -> f64 {
        dist(self.px(a), self.px(b))
    }

    /// Avstanden også utenfor det klippede området, der `jump` er null.
    fn distance(&self, a: Point, b: Point) -> f64 {
        dist((a.0 * self.kx, a.1 * self.ky), (b.0 * self.kx, b.1 * self.ky))
    }
}

fn dist(a: Point, b: Point) -> f64 {
    (a.0 - b.0).hypot(a.1 - b.1)
}

/// Avstanden fra `p` til linjestykket `a`–`b`.
fn segment_distance(p: Point, a: Point, b: Point) -> f64 {
    let d = (b.0 - a.0, b.1 - a.1);
    let len2 = d.0 * d.0 + d.1 * d.1;
    if len2 == 0.0 {
        return dist(p, a);
    }
    let t = (((p.0 - a.0) * d.0 + (p.1 - a.1) * d.1) / len2).clamp(0.0, 1.0);
    dist(p, (a.0 + t * d.0, a.1 + t * d.1))
}

fn is_finite(p: Point) -> bool {
    p.0.is_finite() && p.1.is_finite()
}

struct Tracer<'a> {
    curve: &'a dyn Fn(f64) -> Point,
    screen: Screen,
    done: Vec<Polyline>,
    current: Polyline,
    /// Gjenstående evalueringer til deling.
    budget: usize,
}

impl Tracer<'_> {
    fn eval(&mut self, t: f64) -> Point {
        self.budget = self.budget.saturating_sub(1);
        (self.curve)(t)
    }

    fn push(&mut self, p: Point) {
        if self.current.last() != Some(&p) {
            self.current.push(p);
        }
    }

    fn cut(&mut self) {
        if self.current.len() >= 2 {
            self.done.push(std::mem::take(&mut self.current));
        } else {
            self.current.clear();
        }
    }

    /// Behandler `(t0, t1]`. Hvis `p0` er endelig, er det allerede siste punkt i `current`.
    fn refine(&mut self, t0: f64, p0: Point, t1: f64, p1: Point, depth: u32) {
        let tm = f64::midpoint(t0, t1);
        let pm = self.eval(tm);
        let finite = [is_finite(p0), is_finite(pm), is_finite(p1)];
        if finite == [false; 3] {
            self.cut();
            return;
        }
        if finite == [true; 3] {
            if self.screen.clip.all_beyond_one_side([p0, pm, p1]) {
                self.push(pm);
                self.push(p1);
                return;
            }
            let (s0, sm, s1) = (self.screen.px(p0), self.screen.px(pm), self.screen.px(p1));
            if segment_distance(sm, s0, s1) <= FLATNESS_PX
                && dist(s0, sm) + dist(sm, s1) <= MAX_SEGMENT_PX
            {
                if depth == 0 && self.probe(t0, p0, tm, pm, t1, p1) {
                    return;
                }
                self.push(pm);
                self.push(p1);
                return;
            }
        }
        if depth < MAX_DEPTH && self.budget > 0 {
            self.refine(t0, p0, tm, pm, depth + 1);
            self.refine(tm, pm, t1, p1, depth + 1);
        } else {
            self.join(t0, p0, tm, pm);
            self.join(tm, pm, t1, p1);
        }
    }

    /// Ser etter det tre punkter på rutenettet ikke ser, før et intervall godtas som flatt: en
    /// topp mellom dem, eller en sinus der hvert prøvepunkt er et nullpunkt (L3-G-3). To prøver
    /// utenfor rutenettet gir hull på høyst `PROBE` av intervallet. Avviker en prøve, deles
    /// intervallet ved prøvene, så funnet blir et endepunkt. Gir `true` når intervallet er tegnet.
    fn probe(&mut self, t0: f64, p0: Point, tm: f64, pm: Point, t1: f64, p1: Point) -> bool {
        let (ta, tb) = (t0 + PROBE * (t1 - t0), t1 - PROBE * (t1 - t0));
        let (a, b) = (self.eval(ta), self.eval(tb));
        let off = |q: Point, from: Point, to: Point| {
            !is_finite(q)
                || segment_distance(self.screen.px(q), self.screen.px(from), self.screen.px(to))
                    > FLATNESS_PX
        };
        if !off(a, p0, pm) && !off(b, pm, p1) {
            return false;
        }
        let points = [(t0, p0), (ta, a), (tm, pm), (tb, b), (t1, p1)];
        for pair in points.windows(2) {
            let [(from, p), (to, q)] = [pair[0], pair[1]];
            if is_finite(p) {
                self.push(p);
            }
            self.refine(from, p, to, q, 1);
        }
        true
    }

    /// Avslutter et intervall som ikke deles mer.
    fn join(&mut self, ta: f64, a: Point, tb: f64, b: Point) {
        match (is_finite(a), is_finite(b)) {
            (true, true) => {
                if self.screen.jump(a, b) > VISIBLE_JUMP_PX && !self.is_continuous(ta, a, tb, b) {
                    self.cut();
                }
                self.push(b);
            }
            (true, false) => {
                let edge = self.domain_edge(ta, a, tb);
                self.push(edge);
                self.cut();
            }
            (false, true) => {
                let edge = self.domain_edge(tb, b, ta);
                self.cut();
                self.push(edge);
                self.push(b);
            }
            (false, false) => self.cut(),
        }
    }

    fn is_continuous(&self, mut ta: f64, mut a: Point, mut tb: f64, mut b: Point) -> bool {
        for _ in 0..BISECTIONS {
            let tm = f64::midpoint(ta, tb);
            if tm <= ta || tm >= tb {
                break;
            }
            let m = (self.curve)(tm);
            if !is_finite(m) {
                return false;
            }
            let (left, right) = (self.screen.jump(a, m), self.screen.jump(m, b));
            if left >= right {
                (tb, b) = (tm, m);
            } else {
                (ta, a) = (tm, m);
            }
            if left.max(right) <= 0.5 * VISIBLE_JUMP_PX {
                return true;
            }
        }
        false
    }

    /// Siste endelige punkt på vei fra `good` mot `bad`, uten avrundingsfeil som synes.
    ///
    /// Ved et hull (`(x² - 5x + 6)/(x - 3)` i 3) gir de siste flyttallene bare avrundingsfeil delt på
    /// nesten null, så der brukes det siste punktet før feilen synes. Mot en asymptote (`ln x`, `1/x`)
    /// og mot kanten av `sqrt x` brukes det siste flyttallet.
    #[expect(
        clippy::float_cmp,
        reason = "halveringen stopper når midtpunktet er et av endepunktene: ingen flere flyttall mellom"
    )]
    fn domain_edge(&self, good: f64, point: Point, mut bad: f64) -> Point {
        let mut edge = (good, point);
        let mut path = Vec::with_capacity(BISECTIONS as usize);
        for _ in 0..BISECTIONS {
            let tm = f64::midpoint(edge.0, bad);
            if tm == edge.0 || tm == bad {
                break;
            }
            let m = (self.curve)(tm);
            if is_finite(m) {
                path.push(edge);
                edge = (tm, m);
            } else {
                bad = tm;
            }
        }
        path.push(edge);
        let noise = path.iter().position(|&(t, p)| self.is_noise(t, p, bad));
        path[noise.unwrap_or(path.len()).max(1) - 1].1
    }

    /// Er verdien `p` i `t` synlig avrundingsfeil? Da varierer kurven like mye tett rundt `t` som på
    /// halve veien til kanten. De siste flyttallene før kanten ligger for grovt til å se det.
    fn is_noise(&self, t: f64, p: Point, edge: f64) -> bool {
        let gap = edge - t;
        let grain = t.next_up() - t;
        if gap.abs() < 8.0 * grain {
            return false;
        }
        let change = |share: f64| {
            let offset = (share * gap).abs().max(grain).copysign(share * gap);
            self.screen.distance(p, (self.curve)(t + offset))
        };
        let near = NOISE_PROBES.into_iter().map(change).fold(0.0, f64::max);
        near > HIDDEN_NOISE_PX && near > NOISE_SHARE * change(0.5)
    }
}

/// Et prøvepunkt på et rundt flyttall, flyttet høyst en milliarddel av en piksel. Et punkt som skal
/// treffe 0 eller 3, treffer da helt. Avrundet til 2,9999999999999996 ligger det så nær et hull at
/// verdien bare er avrundingsfeil.
fn round_position(t: f64, span: f64) -> f64 {
    let grid = 2f64.powi(span.log2().floor() as i32 - 40);
    let steps = (t / grid).round();
    if grid.is_normal() && steps.abs() < 2f64.powi(52) { steps * grid } else { t }
}

/// Avstanden til naboene [`is_isolated`] ser på, som andel av intervallet: godt under en piksel, og
/// uten noe felles mål med prøvepunktene, så naboen ikke også er en brøk med liten nevner.
const NEIGHBOUR: f64 = 0.739_085_133e-5;

/// Har kurven verdi i `t`, men ikke rett ved siden av? `x^x` har det i de negative brøkene med odde
/// nevner (#255): de er punkter hver for seg, ikke en kurve å trekke strek mellom.
fn is_isolated(curve: &dyn Fn(f64) -> Point, t: f64, span: f64) -> bool {
    let step = NEIGHBOUR * span;
    !is_finite(curve(t - step)) && !is_finite(curve(t + step))
}

/// Kurven som polylinjer. Har den verdi i enkeltstående punkter, tegnes de ikke.
fn trace(
    curve: &dyn Fn(f64) -> Point,
    (t0, t1): (f64, f64),
    samples: usize,
    screen: Screen,
) -> Vec<Polyline> {
    let mut found = Vec::with_capacity(samples + 1);
    let undefined = Cell::new(false);
    let watched = |t: f64| {
        let p = curve(t);
        undefined.set(undefined.get() || !is_finite(p));
        p
    };
    let lines = trace_all(&watched, (t0, t1), samples, screen, &mut found);
    let span = t1 - t0;
    if !undefined.get() || !found.iter().any(|&t| is_isolated(curve, t, span)) {
        return lines;
    }
    let connected = |t: f64| {
        let p = curve(t);
        if is_finite(p) && is_isolated(curve, t, span) { (p.0, f64::NAN) } else { p }
    };
    trace_all(&connected, (t0, t1), samples, screen, &mut Vec::new())
}

/// Polylinjene, og prøvepunktene der kurven har verdi i `found`.
fn trace_all(
    curve: &dyn Fn(f64) -> Point,
    (t0, t1): (f64, f64),
    samples: usize,
    screen: Screen,
    found: &mut Vec<f64>,
) -> Vec<Polyline> {
    let mut tracer = Tracer { curve, screen, done: Vec::new(), current: Vec::new(), budget: 0 };
    let mut remaining = 40 * samples.max(500);
    let mut ta = t0;
    let mut a = curve(t0);
    if is_finite(a) {
        found.push(t0);
        tracer.push(a);
    }
    for i in 1..=samples {
        let tb = if i == samples {
            t1
        } else {
            round_position(t0 + (t1 - t0) * (i as f64 / samples as f64), t1 - t0)
        };
        let b = curve(tb);
        if is_finite(b) {
            found.push(tb);
        }
        // Ubrukt kvote går videre til neste intervall, så ett vanskelig område ikke tar alt.
        let share = (remaining / (samples - i + 1)).max(48);
        tracer.budget = share;
        tracer.refine(ta, a, tb, b, 0);
        remaining = remaining.saturating_sub(share - tracer.budget);
        (ta, a) = (tb, b);
    }
    tracer.cut();
    clip(tracer.done, screen.clip)
}

/// Klipper polylinjene til rektangelet. Linjer som går ut og inn igjen blir flere polylinjer.
fn clip(lines: Vec<Polyline>, rect: Rect) -> Vec<Polyline> {
    let mut out: Vec<Polyline> = Vec::new();
    for line in lines {
        let mut current: Polyline = Vec::new();
        for pair in line.windows(2) {
            let Some((a, b)) = clip_segment(pair[0], pair[1], rect) else {
                continue;
            };
            if current.last() != Some(&a) {
                if current.len() >= 2 {
                    out.push(std::mem::take(&mut current));
                }
                current.clear();
                current.push(a);
            }
            current.push(b);
        }
        if current.len() >= 2 {
            out.push(current);
        }
    }
    out
}

/// Liang–Barsky.
fn clip_segment(a: Point, b: Point, r: Rect) -> Option<(Point, Point)> {
    // Begge endepunktene utenfor samme side: segmentet er helt utenfor. Parameterregningen under
    // kan ikke avgjøre det når y-verdiene er enorme (a.1 + t·d.1 kansellerer), og ga en falsk
    // loddrett strek ved poler av like orden.
    if (a.0 < r.x0 && b.0 < r.x0)
        || (a.0 > r.x1 && b.0 > r.x1)
        || (a.1 < r.y0 && b.1 < r.y0)
        || (a.1 > r.y1 && b.1 > r.y1)
    {
        return None;
    }
    let d = (b.0 - a.0, b.1 - a.1);
    let (mut lo, mut hi) = (0.0_f64, 1.0_f64);
    for (p, q) in [(-d.0, a.0 - r.x0), (d.0, r.x1 - a.0), (-d.1, a.1 - r.y0), (d.1, r.y1 - a.1)] {
        if p == 0.0 {
            if q < 0.0 {
                return None;
            }
        } else if p < 0.0 {
            lo = lo.max(q / p);
        } else {
            hi = hi.min(q / p);
        }
    }
    if lo > hi {
        return None;
    }
    let at = |t: f64| r.clamp((a.0 + t * d.0, a.1 + t * d.1));
    let start = if lo > 0.0 { at(lo) } else { a };
    let end = if hi < 1.0 { at(hi) } else { b };
    Some((start, end))
}

/// Sampler grafen `y = expr(var)` på `[xmin, xmax]`.
///
/// `y_range` er det synlige y-intervallet. Skjermhøyden antas å være 3/4 av `px_width`.
/// Punkter klippes til `y_range` utvidet med én høyde over og under. Udefinerte områder og
/// diskontinuiteter gir brudd mellom polylinjene. Ugyldige grenser gir en tom liste.
pub fn sample_function(
    expr: &Expr,
    var: &str,
    env: &dyn Env,
    xmin: f64,
    xmax: f64,
    px_width: f64,
    y_range: (f64, f64),
) -> Vec<Polyline> {
    let view = Viewport {
        xmin,
        xmax,
        ymin: y_range.0,
        ymax: y_range.1,
        px_width,
        px_height: 0.75 * px_width,
    };
    if !view.is_valid() {
        return Vec::new();
    }
    let margin = view.ymax - view.ymin;
    let screen = Screen {
        kx: view.px_width / (view.xmax - view.xmin),
        ky: view.px_height / margin,
        clip: Rect {
            x0: f64::NEG_INFINITY,
            x1: f64::INFINITY,
            y0: view.ymin - margin,
            y1: view.ymax + margin,
        },
    };
    let samples = ((px_width / 2.0) as usize).clamp(32, 4000);
    trace(&|x| (x, eval_at(expr, var, env, x)), (xmin, xmax), samples, screen)
}

fn viewport_screen(view: &Viewport) -> Screen {
    let (w, h) = (view.xmax - view.xmin, view.ymax - view.ymin);
    Screen {
        kx: view.px_width / w,
        ky: view.px_height / h,
        clip: Rect { x0: view.xmin - w, x1: view.xmax + w, y0: view.ymin - h, y1: view.ymax + h },
    }
}

fn sample_curve(
    curve: &dyn Fn(f64) -> Point,
    (tmin, tmax): (f64, f64),
    view: &Viewport,
) -> Vec<Polyline> {
    if !(view.is_valid() && tmax > tmin && (tmax - tmin).is_finite()) {
        return Vec::new();
    }
    let samples = (view.px_width as usize).clamp(600, 4000);
    trace(curve, (tmin, tmax), samples, viewport_screen(view))
}

/// Sampler parameterkurven `(x(t), y(t))` for `t` i `t_range`.
pub fn sample_parametric(
    x_expr: &Expr,
    y_expr: &Expr,
    t: &str,
    env: &dyn Env,
    t_range: (f64, f64),
    view: &Viewport,
) -> Vec<Polyline> {
    sample_curve(&|v| (eval_at(x_expr, t, env, v), eval_at(y_expr, t, env, v)), t_range, view)
}

#[cfg(test)]
mod tests {
    use setika_expr::{EmptyEnv, parse};

    use super::*;

    fn plot(s: &str, xmin: f64, xmax: f64) -> Vec<Polyline> {
        sample_function(&parse(s).unwrap(), "x", &EmptyEnv, xmin, xmax, 1000.0, (-5.0, 5.0))
    }

    fn assert_clipped(lines: &[Polyline]) {
        for p in lines.iter().flatten() {
            assert!(p.0.is_finite() && p.1.is_finite() && p.1.abs() <= 15.0 + 1e-9, "{p:?}");
        }
    }

    /// #255: `x^x` har verdi i `-1`, `-1/3` og de andre brøkene med odde nevner, og sto som spredte
    /// streker til venstre for 0.
    #[test]
    fn values_at_isolated_points_are_not_drawn() {
        for (xmin, xmax) in [(-5.0, 5.0), (-4.0, 4.0), (-0.004, 0.004), (-1000.0, 1000.0)] {
            for s in ["x^x", "(-2)^x", "x^(x+1)"] {
                let right = if s == "(-2)^x" { f64::INFINITY } else { 0.0 };
                for p in plot(s, xmin, xmax).concat() {
                    assert!(p.0 > right - 1e-8, "{s} på [{xmin}, {xmax}]: {p:?}");
                }
            }
        }
        assert_eq!(plot("x^x", -5.0, 5.0).len(), 1);
        // Røttene og de hele potensene av negative tall er kurver.
        for s in ["x^(1/3)", "x^(-1)", "x^floor(x)", "(-2)^floor(x)", "sqrt(-x)"] {
            assert!(plot(s, -5.0, 5.0).concat().iter().any(|p| p.0 < -1.0), "{s}");
        }
        assert!(plot("x^x", -5.0, -1.0).is_empty());
    }

    #[test]
    fn smooth_function_is_one_accurate_line() {
        let lines = plot("sin(x)", -10.0, 10.0);
        assert_eq!(lines.len(), 1);
        let line = &lines[0];
        assert_eq!(line[0].0, -10.0);
        assert_eq!(line[line.len() - 1].0, 10.0);
        for w in line.windows(2) {
            assert!(w[1].0 > w[0].0);
            let mid = f64::midpoint(w[0].0, w[1].0);
            assert!((f64::midpoint(w[0].1, w[1].1) - mid.sin()).abs() < 0.01);
        }
    }

    #[test]
    fn tan_has_no_vertical_asymptote_lines() {
        let lines = plot("tan(x)", -5.0, 5.0);
        assert_eq!(lines.len(), 5);
        assert_clipped(&lines);
        for line in &lines {
            // tan vokser på hver gren: et fall ville vært en strek over asymptoten.
            assert!(line.windows(2).all(|w| w[1].1 >= w[0].1));
        }
        // Grenene går helt ut av utsnittet.
        assert!(lines[1].first().unwrap().1 < -5.0);
        assert!(lines[1].last().unwrap().1 > 5.0);
    }

    #[test]
    fn reciprocal_splits_at_zero() {
        // Både med og uten et prøvepunkt nøyaktig i polen.
        for (a, b) in [(-5.0, 5.0), (-5.0, 5.1234)] {
            let lines = plot("1/x", a, b);
            assert_eq!(lines.len(), 2);
            assert_clipped(&lines);
            assert!(lines[0].iter().all(|p| p.0 < 0.0 && p.1 < 0.0));
            assert!(lines[1].iter().all(|p| p.0 > 0.0 && p.1 > 0.0));
        }
    }

    #[test]
    fn even_pole_is_not_bridged() {
        let lines = plot("1/(x-0.0123)^2", -5.0, 5.0);
        assert_eq!(lines.len(), 2);
        assert_clipped(&lines);
    }

    /// L3-C-1: polen av like orden havner på et prøvepunkt. Segmentet mellom et punkt med y ~ 1e30
    /// og et med y ~ 1e9 ligger helt over rammen og skal forkastes, ikke bli en loddrett strek.
    #[test]
    fn even_pole_on_sample_point_is_not_bridged() {
        for (src, xmin, xmax, px) in [
            ("1/(x-1)^2", -5.0, 5.0, 800.0),
            ("1/x^2", -5.0, 5.0, 1000.0),
            ("1/x^2", -10.0, 10.0, 640.0),
            ("1/x^2", -10.0, 10.0, 1920.0),
            ("1/x^4", -5.0, 5.0, 1000.0),
            ("1/x^2-3", -5.0, 5.0, 1000.0),
            ("(x+1)/(x-2)^2", -6.0, 10.0, 800.0),
        ] {
            let e = parse(src).unwrap();
            let lines = sample_function(&e, "x", &EmptyEnv, xmin, xmax, px, (-5.0, 5.0));
            assert_eq!(lines.len(), 2, "{src} {px}: {lines:?}");
            assert_clipped(&lines);
            // Ingen loddrett strek som går fra x-aksen og opp.
            for line in &lines {
                for w in line.windows(2) {
                    let vertical = (w[1].0 - w[0].0).abs() < 1e-3 && (w[1].1 - w[0].1).abs() > 5.0;
                    assert!(!vertical, "{src} {px}: loddrett strek {w:?}");
                }
            }
        }
    }

    #[expect(clippy::float_cmp, reason = "en trinnfunksjon har nøyaktig samme y på hvert trinn")]
    #[test]
    fn floor_breaks_at_jumps() {
        let lines = plot("floor(x)", -2.5, 2.5);
        assert_eq!(lines.len(), 6);
        for line in &lines {
            assert!(line.iter().all(|p| p.1 == line[0].1), "{line:?}");
        }
    }

    #[expect(clippy::float_cmp, reason = "en trinnfunksjon har nøyaktig samme y på hvert trinn")]
    #[test]
    fn sign_has_no_connecting_line() {
        let lines = plot("sign(x)", -5.0, 5.0);
        assert_eq!(lines.len(), 2);
        for line in &lines {
            assert!(line.iter().all(|p| p.1 == line[0].1));
        }
    }

    #[test]
    fn square_root_reaches_domain_edge() {
        let lines = plot("sqrt(x - 0.01234)", -5.0, 5.0);
        assert_eq!(lines.len(), 1);
        let first = lines[0][0];
        assert!((first.0 - 0.01234).abs() < 1e-9 && first.1 < 1e-4, "{first:?}");
    }

    #[test]
    fn logarithm_runs_out_of_view() {
        let lines = plot("ln(x)", -5.0, 5.0);
        assert_eq!(lines.len(), 1);
        assert!(lines[0][0].1 <= -14.9);
        assert_clipped(&lines);
    }

    #[test]
    fn a_hole_has_no_vertical_line_in_any_width() {
        // Uttrykket, det samme uten hull, og hullet.
        let holes = [
            ("(x^2-5x+6)/(x-3)", "x-2", 3.0),
            ("(x^2-1)/(x^2-3x+2)", "(x+1)/(x-2)", 1.0),
            ("((2+x)^3-8)/x", "x^2+6x+12", 0.0),
            ("(sqrt(x+4)-2)/x", "1/(sqrt(x+4)+2)", 0.0),
            ("(1-cos(x))/x^2", "0.5", 0.0),
            ("(x^2-0.01)/(x-0.1)", "x+0.1", 0.1),
            ("(x^2-2.25)/(x+1.5)", "x-1.5", -1.5),
        ];
        let views = [(-10.0, 10.0), (0.0, 6.0), (-7.3, 9.1), (-5.0, 5.0)];
        for (text, without, hole) in holes {
            let (expr, limit) = (parse(text).unwrap(), parse(without).unwrap());
            for (i, width) in (320..1820).step_by(31).enumerate() {
                let (xmin, xmax) = views[i % views.len()];
                let px = f64::from(width);
                let lines = sample_function(&expr, "x", &EmptyEnv, xmin, xmax, px, (-3.0, 13.0));
                for &(x, y) in lines.iter().flatten().filter(|p| (p.0 - hole).abs() < 1e-3) {
                    let off = (y - eval_at(&limit, "x", &EmptyEnv, x)).abs() * 0.75 * px / 16.0;
                    assert!(off < 0.5, "{text}, {width} px: {off} px feil i ({x}, {y})");
                }
            }
        }
    }

    #[test]
    fn a_weak_asymptote_is_no_hole() {
        for text in ["0.00001/x", "0.00001/x^2"] {
            for width in (320..1820).step_by(31) {
                let expr = parse(text).unwrap();
                let lines =
                    sample_function(&expr, "x", &EmptyEnv, -10.0, 10.0, width.into(), (-5.0, 5.0));
                assert!(highest(&lines) >= 15.0, "{text}, {width} px");
            }
        }
    }

    #[test]
    fn gaps_in_domain() {
        let lines = plot("sqrt(x^2 - 4)", -5.0, 5.0);
        assert_eq!(lines.len(), 2);
        assert!((lines[0].last().unwrap().0 + 2.0).abs() < 1e-9);
        assert!((lines[1][0].0 - 2.0).abs() < 1e-9);
    }

    #[test]
    fn steep_but_continuous_stays_connected() {
        for s in ["1000000x", "cbrt(x - 0.001234) * 3", "atan(100000(x-0.01234))"] {
            assert_eq!(plot(s, -5.0, 5.0).len(), 1, "{s}");
        }
    }

    #[test]
    fn wild_oscillation_terminates() {
        let lines = plot("sin(1/x)", -1.0, 1.0);
        assert!(!lines.is_empty());
        assert!(lines.iter().map(Vec::len).sum::<usize>() < 100_000);
    }

    /// Utsnittet fra L3-G-3: [−10, 10] på begge akser i 800 × 600 piksler, 40 piksler per enhet.
    fn plot_800(s: &str) -> Vec<Polyline> {
        sample_function(&parse(s).unwrap(), "x", &EmptyEnv, -10.0, 10.0, 800.0, (-10.0, 10.0))
    }

    fn highest(lines: &[Polyline]) -> f64 {
        lines.iter().flatten().map(|p| p.1).fold(f64::NEG_INFINITY, f64::max)
    }

    /// L3-G-3: en topp smalere enn rutenettet (bredde ca. 0,2 piksler) tegnes, uansett hvor i
    /// prøveintervallet (0,05 enheter) den står. Prøvene finner en topp som er over
    /// flathetsgrensen innenfor 0,26 piksler fra en prøve; en enda smalere topp kan gå tapt.
    #[test]
    fn a_narrow_peak_is_drawn_wherever_it_stands() {
        for k in 0..20 {
            let centre = 0.012 + 0.05 * f64::from(k) / 20.0;
            let lines = plot_800(&format!("exp(-100000*(x - {centre})^2)"));
            // Innen én piksel (30 piksler per enhet i høyden) av toppen.
            assert!(highest(&lines) > 1.0 - 1.0 / 30.0, "{centre}: {}", highest(&lines));
        }
    }

    /// L3-G-3: en sinus med periode lik rutenettet (2 piksler), halve (1 piksel) eller dobbelt
    /// tegnes med utslaget, ikke som x-aksen der hvert prøvepunkt er et nullpunkt.
    #[test]
    fn a_dense_sine_is_not_drawn_flat() {
        for k in [20.0, 40.0, 80.0] {
            let lines = plot_800(&format!("sin({k}*pi*x)"));
            let lowest = lines.iter().flatten().map(|p| p.1).fold(f64::INFINITY, f64::min);
            assert!(highest(&lines) > 0.9 && lowest < -0.9, "{k}: {lowest} {}", highest(&lines));
        }
    }

    #[test]
    fn nothing_to_draw() {
        assert!(plot("sqrt(-1 - x^2)", -5.0, 5.0).is_empty());
        assert!(plot("unknownname", -5.0, 5.0).is_empty());
        assert!(plot("x", 5.0, -5.0).is_empty());
        assert!(plot("x + 1000", -5.0, 5.0).is_empty());
    }

    const VIEW: Viewport = Viewport {
        xmin: -5.0,
        xmax: 5.0,
        ymin: -5.0,
        ymax: 5.0,
        px_width: 800.0,
        px_height: 800.0,
    };

    #[test]
    fn parametric_circle() {
        let (x, y) = (parse("3cos(t)").unwrap(), parse("3sin(t)").unwrap());
        let lines = sample_parametric(&x, &y, "t", &EmptyEnv, (0.0, std::f64::consts::TAU), &VIEW);
        assert_eq!(lines.len(), 1);
        assert!(lines[0].iter().all(|p| (p.0.hypot(p.1) - 3.0).abs() < 1e-9));
        assert!(dist(lines[0][0], *lines[0].last().unwrap()) < 1e-9);
    }
}
