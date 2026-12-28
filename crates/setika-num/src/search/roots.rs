//! Det ene numeriske rotsøket: adaptiv oppløsning i et intervall, hele tallinja og Newtons metode.
//! Den symbolske motoren bruker det som reserve når en løsning ikke finnes eksakt, og er den eneste
//! som kaller det for nullpunkter, ekstremalpunkter og skjæringer mellom grafer.

use super::Charge;
use super::bracket::{Half, bisection, golden_min, golden_min_abs};

/// Flest røtter et søk på hele tallinja lister opp.
pub const MAX_ROOTS: usize = 20;

/// Halveringsmetoden i et intervall med fortegnsskifte. `None` hvis skiftet skyldes en pol.
fn bisect(f: &dyn Fn(f64) -> f64, a: f64, b: f64, charge: Charge) -> Option<f64> {
    if charge(200) {
        return None;
    }
    let (fa, fb) = (f(a), f(b));
    let reference = fa.abs().min(fb.abs());
    let negative = fa < 0.0;
    let mut undefined = false;
    let (a, b) = bisection(a, b, 200, |m| {
        let fm = f(m);
        undefined = !fm.is_finite();
        if fm == 0.0 || undefined { Half::Here } else { Half::first_if((fm < 0.0) == negative) }
    });
    if undefined {
        return None;
    }
    let m = f64::midpoint(a, b);
    let fm = f(m).abs();
    (fm <= 1e-6 || fm < 1e-3 * reference).then_some(m)
}

/// Punktet mellom `a` (der `holds(f)` gjelder) og `b` (der det ikke gjelder).
fn edge(f: &dyn Fn(f64) -> f64, a: f64, b: f64, holds: impl Fn(f64) -> bool) -> f64 {
    let (a, b) = bisection(a, b, 100, |m| {
        let v = f(m);
        Half::first_if(v.is_finite() && holds(v))
    });
    f64::midpoint(a, b)
}

/// Let etter fortegnsskifter i punkter som nærmer seg `edge` logaritmisk fra `from`.
#[expect(clippy::float_cmp, reason = "søket stopper når x ikke lenger flytter seg")]
fn approach_edge(f: &dyn Fn(f64) -> f64, edge: f64, from: f64, charge: Charge, out: &mut Vec<f64>) {
    let width = from - edge;
    let mut previous = (from, f(from));
    for k in 1..=40 {
        let x = edge + width * 10f64.powf(-0.35 * f64::from(k));
        if x == previous.0 || x == edge {
            break;
        }
        let y = f(x);
        let (p, q) = previous;
        if y.is_finite() && q.is_finite() && y != 0.0 && q != 0.0 && (y < 0.0) != (q < 0.0) {
            out.extend(bisect(f, x.min(p), x.max(p), charge));
        }
        previous = (x, y);
    }
}

/// Hvor mye av nabopunktenes verdi bunnen i et minimum av `|f|` kan ha og fortsatt være en rot.
const TANGENT: f64 = 1e-9;

/// Størst andel av `|f|` rett ved siden av `m` som avrundingsstøy kan forklare.
const NOISE_SHARE: f64 = 1e-6;

/// Er minimumet av `|f|` i `m` en rot uten fortegnsskifte, og ikke bare et sted der funksjonen
/// holder seg litt over (eller under) null? `around` er `|f|` i nabopunktene.
///
/// Dumpen må gå klart mot null i forhold til funksjonens egen størrelse: en liten funksjon som
/// holder seg unna null (`(x² + 1)·e^−40`) har ingen rot, og det har heller ikke `cos(x) − 1 − 10⁻¹²`,
/// som aldri kommer nærmere enn 10⁻¹² (en fast grense i `|f|` godtok begge). Grensen er `TANGENT`
/// ganger nabopunktenes verdi pluss støyen i `f` rundt `m` (et uttrykk med utvidede ledd som
/// `x² − 2x + 1` har avrundingsfeil i bunnen som ikke er mindre enn tallene i leddene).
/// Begge deler skalerer med funksjonen, så å gange den med en konstant gir samme svar.
fn is_tangent_root(f: &dyn Fn(f64) -> f64, m: f64, around: f64) -> bool {
    // Nabopunktene i søket kan ligge langt unna (hele tallinja er prøvd med steg på flere enheter),
    // og da er `|f|` der så stor at nesten alt ser ut som en bunn. Mål også tett ved `m`.
    let reach = (1e-4 * m.abs().max(1.0)).min(1e-2);
    let near = f(m - reach).abs().min(f(m + reach).abs());
    let around = around.min(near);
    let bottom = f(m);
    // Støyen i bunnen kan være flat over noen få prøver, så mange steg tett ved `m` prøves: bare
    // verdier like ved `m` brukes, ikke noe utenfor søkeintervallet.
    let step = 64.0 * f64::EPSILON * m.abs().max(1.0);
    let scatter = (1..=12).map(|k| noise(f, m, bottom, f64::from(k) * step)).fold(0.0, f64::max);
    // Avrundingen i bunnen er ikke mindre enn tallene i leddene, som for et utvidet uttrykk ligner
    // `f` en enhet unna. Støyen kan være flat (alle prøvene like), så den måles ikke bare i bunnen.
    // Det minste av de to sidene teller: vekst bare til én side (`x²·e^(40x) + 0,01`) hever
    // ikke grensen.
    let size = [m - 1.0, m + 1.0].into_iter().map(|x| f(x).abs()).fold(f64::INFINITY, f64::min);
    let scatter =
        if size.is_finite() && size > 1e-100 { scatter.max(size * f64::EPSILON) } else { scatter };
    // Støyen får aldri tillate mer enn en liten del av hva `f` er rett ved siden av `m`: da kan ikke
    // vekst langt unna godkjenne en positiv rest som er stor mot funksjonen lokalt.
    let allowed = (16.0 * scatter).min(NOISE_SHARE * near);
    bottom.abs() <= TANGENT * around + allowed
}

/// En rot uten fortegnsskifte finnes bare med halve presisjonen av `|f|` alene. Prøv et pent
/// tall i nærheten, ellers nullpunktet for den numeriske deriverte.
fn refine_tangent(f: &dyn Fn(f64) -> f64, m: f64) -> f64 {
    let simple = (m * 2520.0).round() / 2520.0;
    if (simple - m).abs() <= 1e-6 && f(simple).abs() <= f(m).abs() {
        return simple;
    }
    let slope = |x: f64| f(x + 1e-5) - f(x - 1e-5);
    let (mut a, mut b) = (m - 1e-6, m + 1e-6);
    let rising = slope(a) > 0.0;
    if (slope(b) > 0.0) == rising {
        return m;
    }
    (a, b) = bisection(a, b, 40, |c| Half::first_if((slope(c) > 0.0) == rising));
    let c = f64::midpoint(a, b);
    if f(c).abs() <= f(m).abs() { c } else { m }
}

/// To røtter mellom `a` og `b`, der `f` har samme fortegn som `outer`: skifter `f` fortegn et
/// sted imellom, halveres det på begge sider. `None` når det ikke finnes to røtter som kan
/// skilles (en dobbeltrot med avrundingsstøy slås sammen av [`closest`]).
fn close_pair(
    f: &dyn Fn(f64) -> f64,
    a: f64,
    b: f64,
    outer: f64,
    charge: Charge,
) -> Option<[f64; 2]> {
    let sign = outer.signum();
    let (m, v) = golden_min(&|x| sign * f(x), a, b);
    if v.is_nan() || v >= 0.0 {
        return None;
    }
    let (first, second) = (bisect(f, a, m, charge)?, bisect(f, m, b, charge)?);
    tell_apart(f, first, second).then_some([first, second])
}

/// Roter nærmere hverandre enn dette (relativt) kontrolleres med [`tell_apart`]. Lenger fra
/// hverandre er de alltid to.
pub(super) const NEAR: f64 = 1e-6;

/// Støyen i `f` rundt `x`: største avvik fra `f(x)` i noen punkter nær ved (flere avrundingsfeil
/// enn endring). Er `f(x)` ikke større enn en femtedel av dette, sier verdien ingenting.
fn noise(f: &dyn Fn(f64) -> f64, x: f64, y: f64, step: f64) -> f64 {
    [-3.0, -2.0, -1.0, 1.0, 2.0, 3.0]
        .into_iter()
        .map(|k| (f(x + k * step) - y).abs())
        .fold(0.0, f64::max)
}

/// Hva `f` gjør i et punkt: har et fortegn som ikke er støy, er ikke definert, eller sier ingenting.
enum Side {
    Clear(bool),
    Undefined,
    Noise,
}

fn side(f: &dyn Fn(f64) -> f64, x: f64, step: f64) -> Side {
    let y = f(x);
    if !y.is_finite() {
        Side::Undefined
    } else if y != 0.0 && y.abs() > 5.0 * noise(f, x, y, step) {
        Side::Clear(y > 0.0)
    } else {
        Side::Noise
    }
}

/// Er `a` og `b` anslag for samme rot av `f`? Røtter nærmere hverandre enn `1e-6` (relativt)
/// skilles etter hva `f` gjør mellom dem, ikke etter avstanden alene.
pub fn same_root(f: &dyn Fn(f64) -> f64, a: f64, b: f64) -> bool {
    !tell_apart(f, a, b)
}

/// Er `a` og `b` to røtter, og ikke to anslag for samme rot?
///
/// Det avgjøres av hva `f` gjør mellom dem, ikke av avstanden alene: to enkle røtter har et
/// tydelig fortegnsskifte i hver, mens anslag rundt en dobbeltrot (avrundingsstøy, eller en
/// tangentrot funnet to ganger) ikke har det. Fortegnene måles en fjerdedels avstand utenfor
/// begge røttene og midt imellom, og bare verdier som er klart over støyen teller.
fn tell_apart(f: &dyn Fn(f64) -> f64, a: f64, b: f64) -> bool {
    let (a, b) = (a.min(b), a.max(b));
    let size = a.abs().max(b.abs());
    let gap = b - a;
    if gap > NEAR * size.max(1.0) {
        return true;
    }
    // Så tett at ingen flyttall ligger imellom som kan si noe.
    if gap <= 64.0 * f64::EPSILON * size {
        return false;
    }
    let (eta, mid) = (gap / 4.0, f64::midpoint(a, b));
    let step = (gap * 1e-3).max(16.0 * f64::EPSILON * size);
    // Utenfor kanten av definisjonsmengden finnes ingen verdi å sammenligne med: roten på kanten
    // har da bare fortegnet på den ene siden å gå etter.
    let Side::Clear(middle) = side(f, mid, step) else { return false };
    let apart = |outer: Side| match outer {
        Side::Clear(sign) => sign != middle,
        Side::Undefined => true,
        Side::Noise => false,
    };
    apart(side(f, a - eta, step)) && apart(side(f, b + eta, step))
}

/// Mindre verdier enn dette tett ved en null betyr at funksjonen har underflytet.
const UNDERFLOW: f64 = 1e-290;

/// Er prøven `i` med verdien null et nullpunkt, og ikke bare et sted der funksjonen er blitt for
/// liten for et flyttall (`exp(-x)` langt ute)?
fn zero_is_root(f: &dyn Fn(f64) -> f64, xs: &[f64], ys: &[f64], i: usize) -> bool {
    let before = i.checked_sub(1);
    let after = (i + 1 < ys.len()).then_some(i + 1);
    // Fortegnsskifte over punktet: funksjonen går gjennom null.
    if let (Some(l), Some(r)) = (before, after)
        && ys[l] * ys[r].signum() < 0.0
    {
        return true;
    }
    [before, after].into_iter().flatten().any(|outside| {
        if !ys[outside].is_finite() {
            return true;
        }
        // Halver mot kanten av nullområdet og se hvor små verdiene er der.
        let (some, _) = bisection(xs[outside], xs[i], 60, |m| Half::first_if(f(m) != 0.0));
        // Et nullpunkt av høy orden gir også ørsmå verdier, men bare helt inntil ett punkt.
        let wide = (some - xs[i]).abs() > 1e-3 * (xs[outside] - xs[i]).abs();
        f(some).abs() >= UNDERFLOW || !wide
    })
}

/// Hvor mange bunner i et vidt intervall som prøves for to røtter tett i hverandre (se
/// [`scan_points`]).
const DIPS: usize = 64;

/// Røttene mellom prøvepunktene. Med `wide` er stegene så lange (flere enheter) at to røtter kan
/// ligge mellom to prøver uten at `|f|` i bunnen er liten: de [`DIPS`] dypeste bunnene (minst
/// `|f|` i forhold til naboene, samme fortegn) prøves da for et par røtter (KR12, G1).
fn scan_points(
    f: &dyn Fn(f64) -> f64,
    points: &[f64],
    charge: Charge,
    out: &mut Vec<f64>,
    wide: bool,
) {
    let values: Vec<f64> = points.iter().map(|x| f(*x)).collect();
    let mut dips: Vec<(f64, usize)> = Vec::new();
    for i in 0..points.len() {
        let (x, y) = (points[i], values[i]);
        if y == 0.0 {
            // En rot nummer to kan ligge tett inntil.
            for j in [i.checked_sub(1), Some(i + 1)].into_iter().flatten() {
                if j < points.len() && values[j] != 0.0 {
                    approach_edge(f, x, points[j], charge, out);
                }
            }
            // Områder der funksjonen er konstant null gir ingen enkeltrøtter.
            let flat =
                i > 0 && values[i - 1] == 0.0 || i + 1 < points.len() && values[i + 1] == 0.0;
            if !flat && zero_is_root(f, points, &values, i) {
                out.push(x);
            }
            continue;
        }
        if i + 1 < points.len() {
            let z = values[i + 1];
            let next = points[i + 1];
            if y.is_finite() && z.is_finite() && z != 0.0 && (y < 0.0) != (z < 0.0) {
                match bisect(f, x, next, charge) {
                    Some(root) => out.push(root),
                    // En pol: det kan ligge røtter tett inntil den.
                    None => {
                        let pole = edge(f, x, next, |v| (v < 0.0) == (y < 0.0));
                        approach_edge(f, pole, x, charge, out);
                        approach_edge(f, pole, next, charge, out);
                    }
                }
            }
            // Kanten av definisjonsmengden (eller en pol i et prøvepunkt).
            if y.is_finite() != z.is_finite() {
                let (inside, outside) = if y.is_finite() { (x, next) } else { (next, x) };
                let border = edge(f, inside, outside, f64::is_finite);
                approach_edge(f, border, inside, charge, out);
            }
        }
        if i > 0 && i + 1 < points.len() {
            let (p, q) = (values[i - 1], values[i + 1]);
            // Nær en skalert dobbeltrot er sqrt(|f|) omtrent lineær på hver side.
            // Sjekk formen før et ekstra søk, så et sprang ved en pol ikke teller.
            let tangent = || {
                if !p.is_finite() || !q.is_finite() || y.signum() != p.signum() {
                    return false;
                }
                let (left, right) = (p.abs().sqrt(), q.abs().sqrt());
                ((left - right).abs() - 2. * y.abs().sqrt()).abs() < 0.01 * (left + right)
            };
            // Likt langt fra to like prøver (en symmetrisk bunn) teller bare for den ene siden.
            let bottom = y.abs() < p.abs() && y.abs() <= q.abs() && (p < 0.0) == (q < 0.0);
            if wide && bottom && (y < 0.0) == (p < 0.0) && !(y.abs() < 1.0 || tangent()) {
                dips.push((y.abs() / p.abs().min(q.abs()), i));
            }
            if bottom && (y.abs() < 1.0 || tangent()) {
                if y.abs() < 1.0
                    && let Some(pair) = close_pair(f, points[i - 1], points[i + 1], p, charge)
                {
                    out.extend(pair);
                    continue;
                }
                let m = golden_min_abs(f, points[i - 1], points[i + 1]);
                if is_tangent_root(f, m, p.abs().min(q.abs())) {
                    out.push(refine_tangent(f, m));
                }
            }
        }
    }
    dips.sort_by(|a, b| a.0.total_cmp(&b.0));
    for &(_, i) in dips.iter().take(DIPS) {
        if let Some(pair) = close_pair(f, points[i - 1], points[i + 1], values[i - 1], charge) {
            out.extend(pair);
        }
    }
}

/// Av røtter som ligger nesten oppå hverandre (avrundingsstøy rundt en dobbeltrot) beholdes
/// den med minst `|f|`, eller et pent tall like ved som passer minst like godt.
fn closest(f: &dyn Fn(f64) -> f64, mut roots: Vec<f64>) -> Vec<f64> {
    roots.retain(|r| r.is_finite());
    roots.sort_by(f64::total_cmp);
    let near = |a: f64, b: f64| !tell_apart(f, a, b);
    let mut out = Vec::new();
    let mut i = 0;
    while i < roots.len() {
        let mut best = roots[i];
        let mut value = f(best).abs();
        let mut j = i + 1;
        while j < roots.len() && near(roots[j - 1], roots[j]) {
            let v = f(roots[j]).abs();
            if v < value {
                (best, value) = (roots[j], v);
            }
            j += 1;
        }
        let simple = (best * 2520.0).round() / 2520.0;
        if near(simple, best) && f(simple).abs() <= value {
            best = simple;
        }
        out.push(best);
        i = j;
    }
    out
}

/// [`tidy`], men en ørliten rot av en bratt funksjon er ikke 0 når `f(0)` klart ikke er null:
/// `e^x − 2 − 10^14·x` er `−1` i 0 og har roten `−10^−14` (#178). Mellom 0 og roten skal `f` avta
/// jevnt, så en verdi flyttallene ikke kan skille, teller ikke.
fn tidy_for(f: &dyn Fn(f64) -> f64, roots: Vec<f64>) -> Vec<f64> {
    let zero = f(0.0);
    let real = |r: f64| {
        zero.is_finite()
            && zero.abs() > 1e-10
            && [0.25, 0.5, 0.75, 1.0]
                .into_iter()
                .all(|k| (f(k * r) - (1.0 - k) * zero).abs() <= 0.1 * zero.abs())
    };
    let mut out = Vec::with_capacity(roots.len());
    for r in roots {
        match r != 0.0 && r.abs() < 1e-13 && real(r) {
            true => out.push(r),
            false => out.extend(tidy(vec![r])),
        }
    }
    out.dedup();
    out
}

/// Rydder bort avrundingsstøy i røttene.
pub(super) fn tidy(roots: Vec<f64>) -> Vec<f64> {
    roots
        .into_iter()
        .map(|r| {
            // Rydd bort avrundingsstøy.
            let near = (r * 1e9).round() / 1e9;
            // Bare ren avrundingsstøy: små røtter skal ikke miste sifre.
            if (near - r).abs() <= 1e-13 * r.abs() || r.abs() < 1e-13 { near + 0.0 } else { r }
        })
        .collect::<Vec<_>>()
        .into_iter()
        .fold(Vec::new(), |mut out, r| {
            if out.last() != Some(&r) {
                out.push(r);
            }
            out
        })
}

/// Flest røtter et intervallsøk lister opp.
const MAX_INTERVAL_ROOTS: usize = 1000;

/// Er funksjonen overalt så liten at fortegnsskiftene bare er avrundingsstøy
/// (`sin(x)^2 + cos(x)^2 - 1`)?
fn is_noise(f: &dyn Fn(f64) -> f64, a: f64, b: f64) -> bool {
    const STEPS: usize = 4000;
    const FLAT: f64 = 1e-12;
    const NOISE_CHANGES: usize = 100;
    let (mut last, mut changes) = (0.0f64, 0);
    for i in 0..=STEPS {
        let y = f(a + (b - a) * i as f64 / STEPS as f64);
        if y.is_finite() && y.abs() >= FLAT {
            return false;
        }
        if y.is_finite() && y != 0.0 {
            changes += usize::from(last != 0.0 && (y > 0.0) != (last > 0.0));
            last = y;
        }
    }
    changes > NOISE_CHANGES
}

/// Røttene et intervallsøk fant.
#[derive(Debug, Clone, PartialEq)]
pub struct Roots {
    /// Sortert stigende.
    pub points: Vec<f64>,
    /// `false` når funksjonen svinger tettere enn søket kan se, så det kan mangle røtter.
    pub complete: bool,
}

/// Alle røtter i `[a, b]`: oppløsningen økes til antallet står stille. Står det ikke stille (eller er
/// det over [`MAX_INTERVAL_ROOTS`]), gis det fineste svaret, merket ufullstendig.
pub fn roots_in_checked(f: &dyn Fn(f64) -> f64, a: f64, b: f64, charge: Charge) -> Roots {
    if !(a < b && (b - a).is_finite()) || is_noise(f, a, b) {
        return Roots { points: Vec::new(), complete: true };
    }
    let mut found = sampled_roots(f, a, b, 4000, charge);
    for steps in [11_003, 31_009, 90_001] {
        if found.len() > MAX_INTERVAL_ROOTS || charge(steps as u64) {
            break;
        }
        let finer = sampled_roots(f, a, b, steps, charge);
        if finer.len() == found.len() && finer.len() <= MAX_INTERVAL_ROOTS {
            return Roots { points: finer, complete: true };
        }
        found = finer;
    }
    found.truncate(MAX_INTERVAL_ROOTS);
    Roots { points: found, complete: false }
}

/// Alle røtter i `[a, b]`, eller `None` når søket ikke ser dem alle. Se [`roots_in_checked`].
pub fn all_roots_in(f: &dyn Fn(f64) -> f64, a: f64, b: f64, charge: Charge) -> Option<Vec<f64>> {
    let found = roots_in_checked(f, a, b, charge);
    found.complete.then_some(found.points)
}

/// Bredden der jevne prøver ikke lenger er tette nok nær origo og endepunktene (et ensidig
/// intervall søkes i `[a, 10⁶]`); smalere intervaller har steg på høyst 0.11 i det fineste søket.
const WIDE: f64 = 1e4;

/// Røtter i `[a, b]`.
pub fn roots_in(f: &dyn Fn(f64) -> f64, a: f64, b: f64, charge: Charge) -> Vec<f64> {
    sampled_roots(f, a, b, 4000, charge)
}

fn sampled_roots(f: &dyn Fn(f64) -> f64, a: f64, b: f64, steps: usize, charge: Charge) -> Vec<f64> {
    let h = (b - a) / steps as f64;
    let mut points: Vec<f64> = (0..=steps).map(|i| a + h * i as f64).collect();
    // Et vidt intervall (`x ≥ 0` søkes i `[0, 10⁶]`) får like tette prøver nær origo og
    // endepunktene som søket på hele tallinja; med jevne steg på flere enheter forsvant to røtter
    // som ligger tett (KR12, G1).
    if b - a > WIDE {
        let near_ends = (0..=200).map(|i| 1e-4 * 10f64.powf(10.0 * f64::from(i) / 200.0));
        points.extend(near_ends.flat_map(|d| [a + d, b - d]));
        points.extend((-10_000..=10_000).map(|i| f64::from(i) * 0.01));
        points.retain(|x| (a..=b).contains(x));
        points.sort_by(f64::total_cmp);
        points.dedup();
    }
    let mut out = Vec::new();
    scan_points(f, &points, charge, &mut out, b - a > WIDE);
    // Intervallet er lukket: en rot i et endepunkt som flyttallene bare nesten treffer (`sin(x)`
    // i `π`), gir verken null eller fortegnsskifte.
    for (end, inner) in [(a, a + h), (b, b - h)] {
        let y = f(end);
        if y.abs() > 1e-30 && zero_within_rounding(f, end, y, inner) {
            out.push(end);
        }
    }
    tidy_for(f, closest(f, out))
}

/// Skifter `f` fortegn et sted langt forbi den ytterste kjente roten i retning `side`?
pub fn changes_far_out(f: &dyn Fn(f64) -> f64, root: f64, side: f64) -> bool {
    let near = f(root + side * (1.0 + root.abs() * 1e-2));
    if !near.is_finite() || near == 0.0 {
        return false;
    }
    [1e7, 1e9, 1e12, 1e20, 1e40, 1e90]
        .into_iter()
        .filter(|x| *x > root.abs() * 2.0)
        .map(|x| f(side * x))
        .any(|v| !v.is_nan() && v != 0.0 && (v < 0.0) != (near < 0.0))
}

/// Røtter på hele tallinja: tett rundt origo og logaritmisk utover.
pub fn roots_global(f: &dyn Fn(f64) -> f64, charge: Charge) -> Vec<f64> {
    roots_global_counted(f, charge).0
}

/// Som [`roots_global`], og om det fantes flere røtter enn [`MAX_ROOTS`].
pub fn roots_global_counted(f: &dyn Fn(f64) -> f64, charge: Charge) -> (Vec<f64>, bool) {
    roots_global_around(f, &[], charge)
}

/// Som [`roots_global_counted`], med ekstra tette prøver rundt `special` (poler og kanter), der
/// to fortegnsskifter ellers kan gjemme seg mellom to prøvepunkter.
pub fn roots_global_around(
    f: &dyn Fn(f64) -> f64,
    special: &[f64],
    charge: Charge,
) -> (Vec<f64>, bool) {
    let mut points: Vec<f64> = Vec::new();
    let far: Vec<f64> = (1..=600).map(|i| 100.0 * 10f64.powf(4.0 * f64::from(i) / 600.0)).collect();
    points.extend(far.iter().rev().map(|x| -x));
    // Forskyvningen hindrer at prøvepunktene treffer poler i heltall.
    points.extend((-10_000..=10_000).map(|i| f64::from(i) * 0.01));
    points.extend(far.iter());
    if !special.is_empty() {
        for s in special {
            let size = s.abs().max(1.0);
            points.push(*s);
            for k in 2..=13 {
                for m in [1.0, 3.0] {
                    let d = size * m * 10f64.powi(-k);
                    points.extend([s - d, s + d]);
                }
            }
        }
        points.sort_by(f64::total_cmp);
        points.dedup();
    }
    let mut out = Vec::new();
    scan_points(f, &points, charge, &mut out, false);
    let mut out = tidy_for(f, closest(f, out));
    // Ved uendelig mange røtter beholdes de nærmest origo.
    let truncated = out.len() > MAX_ROOTS;
    if truncated {
        out.sort_by(|a, b| a.abs().total_cmp(&b.abs()));
        out.truncate(MAX_ROOTS);
        out.sort_by(f64::total_cmp);
    }
    (out, truncated)
}

/// Newtons metode med numerisk derivert, startet i `x0`.
pub fn newton(f: &dyn Fn(f64) -> f64, x0: f64) -> Option<f64> {
    let mut x = x0;
    for _ in 0..100 {
        let y = f(x);
        if !y.is_finite() {
            return None;
        }
        if y == 0.0 {
            return is_root(f, x).then_some(x);
        }
        let h = 1e-6 * x.abs().max(1.0);
        let d = (f(x + h) - f(x - h)) / (2.0 * h);
        if !d.is_finite() || d == 0.0 {
            x += h * 10.0;
            continue;
        }
        let mut step = y / d;
        // Demping: godta bare steg som gjør |f| mindre.
        let mut next = x - step;
        for _ in 0..30 {
            if f(next).abs() < y.abs() {
                break;
            }
            step *= 0.5;
            next = x - step;
        }
        if (next - x).abs() <= 1e-14 * x.abs().max(1.0) {
            x = next;
            break;
        }
        x = next;
    }
    is_root(f, x).then_some(x)
}

/// Er `x` et nullpunkt, og ikke bare et sted der `f` er liten (som `1/x` langt ute)?
fn is_root(f: &dyn Fn(f64) -> f64, x: f64) -> bool {
    let y = f(x);
    if y == 0.0 {
        let h = 1e-3 * x.abs().max(1.0);
        // Underflyt gir hele områder med nuller.
        return f(x - h) != 0.0 || f(x + h) != 0.0;
    }
    if y.is_nan() || y.abs() >= 1e-7 || x.abs() > 1e15 {
        return false;
    }
    let h = 1e-7 * x.abs().max(1.0);
    let (a, b) = (f(x - h), f(x + h));
    if a * b < 0.0 {
        return true;
    }
    // Dobbeltrot: verdien må vokse klart når vi går bort fra punktet.
    let h = 1e-3 * x.abs().max(1.0);
    y.abs() < 1e-10 && f(x - h).abs() > 100.0 * y.abs() && f(x + h).abs() > 100.0 * y.abs()
}

/// Er verdien `y` i endepunktet `x` null innenfor avrundingsfeilen? `inner` er neste prøvepunkt.
fn zero_within_rounding(f: &dyn Fn(f64) -> f64, x: f64, y: f64, inner: f64) -> bool {
    // Et steg med Newtons metode flytter ikke x mer enn avrundingen av x selv.
    let step = 1e-7 * (inner - x);
    let slope = (f(x + step) - y) / step;
    y.abs() < 1e-8 && (y / slope).abs() <= 16.0 * f64::EPSILON * x.abs().max(1.0)
}

#[test]
fn scaled_tangent() {
    let roots =
        |offset| roots_in(&|x| 1e12 * (x - 0.123456789).powi(2) + offset, 0., 1., &|_| false);
    assert!(roots(0.).iter().any(|x| (x - 0.123456789).abs() < 1e-10));
    assert!(roots(1.).is_empty());
}
