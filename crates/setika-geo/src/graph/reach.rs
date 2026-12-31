//! Hvor langt en kurve uten definisjonsmengde tegnes, og hva av den «Vis alt» tar med. Gjelder
//! planet (`z = 0`) og rommet.

type Point = [f64; 3];

/// Parameterområdet en kurve uten definisjonsmengde har når den ikke forlater utsnittet
/// (`[cos(t), sin(t)]`), og det «Vis alt» rammer inn.
pub(crate) fn standard() -> (f64, f64) {
    setika_space::Quality::default().curve_range
}

/// Parameterområdet til en kurve: grensene eleven har skrevet, og standardverdien for en ende som
/// mangler (`free`).
#[derive(Clone, Copy)]
pub(crate) struct Range {
    pub ends: (f64, f64),
    pub free: [bool; 2],
}

impl Range {
    /// Punktet de frie endene flyttes ut fra: den gitte enden, eller midten når begge er frie.
    fn middle(&self) -> f64 {
        match self.free {
            [true, false] => self.ends.1,
            [false, true] => self.ends.0,
            _ => f64::midpoint(self.ends.0, self.ends.1),
        }
    }
}

/// Hvor mange ganger området dobles før letingen gir seg: `|t|` opp til rundt en million.
const DOUBLINGS: i32 = 17;
/// Grensen når kurven fortsatt fjerner seg jevnt (`[0.000001t, 0]`): `t` opp til rundt 10^60.
const FAR_DOUBLINGS: i32 = 200;
/// Så mye lenger unna skal kurven være for hver dobling for at den ikke regnes som begrenset.
const GROWTH: f64 = 1.5;
/// Prøver i standardområdet og i hver dobling.
const BASE_PROBES: u32 = 32;
const PROBES: u32 = 8;
/// Prøver og runder når området snevres inn til det som kan synes.
const NARROW_PROBES: usize = 64;
const NARROW_ROUNDS: usize = 12;

/// En akseparallell boks.
#[derive(Clone, Copy)]
pub(crate) struct Bounds {
    pub lo: Point,
    pub hi: Point,
}

impl Bounds {
    fn include(&mut self, p: Point) {
        for (i, v) in p.into_iter().enumerate() {
            self.lo[i] = self.lo[i].min(v);
            self.hi[i] = self.hi[i].max(v);
        }
    }

    /// Hvilke sider av boksen punktet ligger utenfor; 0 inne i den.
    fn outside(&self, p: Point) -> u8 {
        (0..3).fold(0, |code, i| {
            let below = u8::from(p[i] < self.lo[i]);
            let above = u8::from(p[i] > self.hi[i]);
            code | below << (2 * i) | above << (2 * i + 1)
        })
    }
}

fn is_finite(p: Point) -> bool {
    p.iter().all(|v| v.is_finite())
}

fn along((from, to): (f64, f64), steps: u32) -> impl Iterator<Item = f64> {
    (0..=steps).map(move |i| from + (to - from) * f64::from(i) / f64::from(steps))
}

/// Parameterområdet som skal tegnes for at kurven skal gå helt ut av `view`. Hver frie ende flyttes
/// utover til kurven har forlatt både utsnittet og delen i standardområdet; en ende som aldri gjør
/// det, blir stående. En kurve som fortsatt fjerner seg når letingen ellers gir seg, følges videre.
/// Deretter snevres området inn til det som kan synes, så prøvene ligger tett der også når utsnittet
/// er langt unna eller lite.
pub(crate) fn visible(at: &dyn Fn(f64) -> Point, view: Bounds, given: Range) -> (f64, f64) {
    let base = given.ends;
    if given.free == [false; 2] {
        return base;
    }
    let middle = given.middle();
    let mut around = view;
    along(base, BASE_PROBES).map(at).filter(|p| is_finite(*p)).for_each(|p| around.include(p));
    let end = |start: f64, free: bool| {
        let mut from = start;
        if !free {
            return start;
        }
        for i in 0..FAR_DOUBLINGS {
            let to = middle + 2.0 * (from - middle);
            if i >= DOUBLINGS && !grows(at, middle, from, to) {
                return start;
            }
            let points: Vec<Point> =
                along((from, to), PROBES).map(at).filter(|p| is_finite(*p)).collect();
            if !points.is_empty() && points.iter().all(|p| around.outside(*p) != 0) {
                return from;
            }
            from = to;
        }
        start
    };
    let range = (end(base.0, given.free[0]), end(base.1, given.free[1]));
    if range == base { base } else { narrowed(at, view, range) }
}

/// Er kurven klart lenger unna `at(middle)` i `to` enn i `from`?
fn grows(at: &dyn Fn(f64) -> Point, middle: f64, from: f64, to: f64) -> bool {
    let origin = at(middle);
    let away = |t: f64| {
        let p = at(t);
        (0..3).map(|i| (p[i] - origin[i]).powi(2)).sum::<f64>().sqrt()
    };
    let (near, far) = (away(from), away(to));
    near > 0.0 && far.is_finite() && far >= GROWTH * near
}

fn narrowed(at: &dyn Fn(f64) -> Point, view: Bounds, mut range: (f64, f64)) -> (f64, f64) {
    for _ in 0..NARROW_ROUNDS {
        let ts: Vec<f64> = along(range, NARROW_PROBES as u32).collect();
        let codes: Vec<u8> = ts
            .iter()
            .map(|t| Some(at(*t)).filter(|p| is_finite(*p)).map_or(0, |p| view.outside(p)))
            .collect();
        // Et stykke med begge ender på samme side av utsnittet regnes som skjult.
        let seen = |i: &usize| codes[*i] & codes[*i + 1] == 0;
        let (Some(first), Some(last)) =
            ((0..NARROW_PROBES).find(seen), (0..NARROW_PROBES).rev().find(seen))
        else {
            break;
        };
        // Ett stykke ekstra på hver side.
        let next = (ts[first.saturating_sub(1)], ts[(last + 2).min(NARROW_PROBES)]);
        let shrunk = next.1 - next.0 < 0.5 * (range.1 - range.0);
        range = next;
        if !shrunk {
            break;
        }
    }
    range
}

/// Prøver når «Vis alt» skal ramme inn en kurve.
const FRAME_PROBES: u32 = 400;
/// Hvor mye større enn den midterste halvdelen av prøvene rammen får bli når kurven ikke har noen
/// definisjonsmengde, så `[t, e^t]` ikke gir en ramme på 20 000 enheter. En linje er to ganger så
/// lang som den midterste halvdelen, og en sirkel under halvannen gang så stor.
const FRAME_FACTOR: f64 = 2.5;
/// Men aldri mindre enn dette (enheter).
const FRAME_LEAST: f64 = 10.0;

/// Punktene på kurven «Vis alt» rammer inn: hele kurven når eleven har gitt begge endene, ellers
/// standardområdet uten delene som ligger langt fra resten.
pub(crate) fn frame(at: &dyn Fn(f64) -> Point, range: Range) -> Vec<Point> {
    let mut points: Vec<Point> =
        along(range.ends, FRAME_PROBES).map(at).filter(|p| is_finite(*p)).collect();
    if range.free == [false; 2] || points.is_empty() {
        return points;
    }
    let quarter = |axis: usize, part: usize| {
        let mut values: Vec<f64> = points.iter().map(|p| p[axis]).collect();
        values.sort_by(f64::total_cmp);
        values[(values.len() - 1) * part / 4]
    };
    let middle: [(f64, f64); 3] = [0, 1, 2].map(|i| (quarter(i, 1), quarter(i, 3)));
    let spread = middle.iter().map(|(a, b)| b - a).fold(0.0, f64::max);
    let reach = (FRAME_FACTOR * spread).max(FRAME_LEAST) / 2.0;
    points.retain(|p| {
        p.iter().zip(middle).all(|(v, (a, b))| (v - f64::midpoint(a, b)).abs() <= reach)
    });
    points
}

#[cfg(test)]
mod tests {
    use super::*;

    const FREE: Range = Range { ends: (-10.0, 10.0), free: [true; 2] };

    fn view(x: (f64, f64), y: (f64, f64)) -> Bounds {
        Bounds { lo: [x.0, y.0, 0.0], hi: [x.1, y.1, 0.0] }
    }

    fn line(t: f64) -> Point {
        [1.0 + 0.5 * t, 2.0 - 0.25 * t, 0.0]
    }

    /// Codex-funnet på S73 (F4): en linje med svært liten retning går ut av utsnittet, en begrenset
    /// kurve blir stående, og det gjør også en ende eleven har skrevet.
    #[test]
    fn a_slow_line_still_leaves_the_view() {
        let slow = |t: f64| [0.000_001 * t, 0.0, 0.0];
        let window = view((-10.0, 10.0), (-10.0, 10.0));
        let (from, to) = visible(&slow, window, FREE);
        assert!(slow(from)[0] <= -10.0 && slow(to)[0] >= 10.0, "{from} {to}");
        let half = Range { ends: (0.0, 10.0), free: [false, true] };
        let (from, to) = visible(&slow, window, half);
        assert!(slow(from)[0].abs() < 1.0 && slow(to)[0] >= 10.0, "{from} {to}");
        for at in [
            &(|t: f64| [t.cos(), t.sin(), 0.0]) as &dyn Fn(f64) -> Point,
            &|t| [t.atan(), 0.0, 0.0],
            &|_| [1.0, 2.0, 0.0],
            &|t| [0.000_001 * t.sin(), 0.0, 0.0],
        ] {
            assert_eq!(visible(at, window, FREE), FREE.ends);
        }
    }

    #[test]
    fn a_line_leaves_every_view() {
        for (x, y) in [
            ((-10.0, 10.0), (-7.0, 7.0)),
            ((-1000.0, 1000.0), (-700.0, 700.0)),
            ((900.0, 920.0), (-460.0, -446.0)),
            ((-920.0, -900.0), (450.0, 470.0)),
        ] {
            let v = view(x, y);
            let (from, to) = visible(&line, v, FREE);
            assert!(v.outside(line(from)) != 0 && v.outside(line(to)) != 0, "{x:?}: {from} {to}");
            let shown = along((from, to), 1000).filter(|t| v.outside(line(*t)) == 0).count();
            assert!(shown > 100, "{x:?}: {shown} av 1000 prøver synes i {from}..{to}");
        }
    }

    #[test]
    fn a_curve_that_stays_is_drawn_as_before() {
        let v = view((-10.0, 10.0), (-7.0, 7.0));
        let circle = |t: f64| [t.cos(), t.sin(), 0.0];
        assert_eq!(visible(&circle, v, FREE), (-10.0, 10.0));
        // Spiralen inn mot origo forlater utsnittet bare bakover.
        let spiral = |t: f64| [(-t / 5.0).exp() * t.cos(), (-t / 5.0).exp() * t.sin(), 0.0];
        assert_eq!(visible(&spiral, view((-100.0, 100.0), (-70.0, 70.0)), FREE).1, 10.0);
        // Ingen verdi, og bare verdi for `t > 0`.
        assert_eq!(visible(&|_| [f64::NAN; 3], v, FREE), (-10.0, 10.0));
        let root = |t: f64| [t.sqrt(), t, 0.0];
        assert!(root(visible(&root, view((-30.0, 30.0), (-20.0, 20.0)), FREE).1)[1] >= 20.0);
    }

    #[test]
    fn the_frame_drops_what_is_far_from_the_rest() {
        let extent = |points: &[Point], i: usize| {
            points.iter().map(|p| p[i]).fold((f64::MAX, f64::MIN), |(a, b), v| (a.min(v), b.max(v)))
        };
        let ends = |a: (f64, f64), b: (f64, f64)| (a.0 - b.0).abs() + (a.1 - b.1).abs() < 0.1;
        assert!(ends(extent(&frame(&line, FREE), 0), (-4.0, 6.0)));
        let circle = |t: f64| [100.0 * t.cos(), 100.0 * t.sin(), 0.0];
        assert!(ends(extent(&frame(&circle, FREE), 1), (-100.0, 100.0)));
        let growing = |t: f64| [t, t.exp(), 0.0];
        assert!(extent(&frame(&growing, FREE), 1).1 < 500.0);
        assert!(
            extent(&frame(&growing, Range { ends: (0.0, 10.0), free: [false; 2] }), 1).1 > 22_000.0
        );
        assert!(frame(&|_| [f64::NAN; 3], FREE).is_empty());
    }

    /// `t > 3` og `t < 3`: den gitte enden står, den andre går ut av utsnittet.
    #[test]
    fn a_given_end_stays() {
        let v = view((-50.0, 50.0), (-50.0, 50.0));
        let after = Range { ends: (3.0, 23.0), free: [false, true] };
        let (from, to) = visible(&line, v, after);
        assert!((from - 3.0).abs() < 1e-12 && line(to)[0] > 50.0, "{from} {to}");
        let before = Range { ends: (-17.0, 3.0), free: [true, false] };
        let (from, to) = visible(&line, v, before);
        assert!(line(from)[0] < -50.0 && (to - 3.0).abs() < 1e-12, "{from} {to}");
        let both = Range { ends: (0.0, 3.0), free: [false; 2] };
        assert_eq!(visible(&line, v, both), (0.0, 3.0));
    }
}
