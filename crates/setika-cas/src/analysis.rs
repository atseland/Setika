//! Funksjonsdrøfting: nullpunkter, ekstremalpunkter, vendepunkter og tangenter.

use num_rational::BigRational;
use num_traits::Signed;
use setika_expr::msg;
use setika_expr::{BinaryOp, Expr, UnaryOp};

use crate::calculus;
use crate::constraint::{self, Constraint};
use crate::convert;
use crate::decimal;
use crate::error::{CasError, Result, invalid, unsupported};
use crate::node::{self, Node};
use crate::numeric::{self, Fun};
use crate::placeholder;
use crate::precise;
use crate::simplify::{self, simplify};
use crate::solve::{self, Domain, Root};
use crate::upoly::UPoly;

pub(crate) mod domain;
pub(crate) mod found;
pub(crate) mod parametric;
pub(crate) mod periodic;

/// Nullpunktene til `f` som løsninger, i stigende rekkefølge. Et numerisk søk i et intervall ser
/// bort fra omegnen til punktene i `kinks`.
fn zeros_of(f: &Node, var: &str, range: Option<(f64, f64)>, kinks: &[f64]) -> Result<Vec<Root>> {
    let list = match range {
        Some((a, b)) => {
            let fun = Fun::new(f, var)?;
            let mut conditions = Vec::new();
            constraint::as_written(&convert::to_expr(f)?, var, &mut conditions);
            let at = |x| if beside(kinks, x) { f64::NAN } else { fun.at(x) };
            let mut found = numeric::all_roots_in(&at, a, b)?;
            solve::add_factor_roots(&mut found, f, &at, &conditions, var, (a, b))?;
            solve::add_edge_roots(&mut found, &at, &conditions, var, (a, b));
            found.retain(|x| !beside(kinks, *x));
            // Søket i intervallet beviser ikke at lista er fullstendig (E20a).
            crate::budget::mark_searched();
            found.into_iter().filter_map(Root::approximate).collect()
        }
        None => {
            let roots = solve::equation(&convert::to_expr(f)?, var, Domain::Real)?;
            if roots.all {
                return invalid(msg!("cas.zeroEverywhere"));
            }
            roots.list
        }
    };
    if list.iter().any(|r| r.param.is_some()) {
        return unsupported(msg!("cas.infinitelyManyPoints"));
    }
    Ok(list)
}

/// Fortegnet til `g` like ved `at` på en side (`-1.0` eller `1.0`): `Some(true)` for positiv.
/// `None` når `g` er null, ikke-endelig eller bytter fortegn på stykket. `others` er de andre
/// stedene `g` kan skifte fortegn eller slutte å finnes (nullpunkter, poler og endene av
/// definisjonsmengden), som avgjør hvor tett ved det prøves.
fn side_sign(g: &Fun, at: f64, side: f64, others: &[f64]) -> Option<bool> {
    let widest = step(at, 1e-3, others);
    // Flere avstander: der `g` er null på et helt intervall, gir avrunding tilfeldige fortegn.
    let signs = |h: f64| [1.0, 0.77, 0.53, 0.31].map(|k| g.at(at + side * k * h));
    // `e^(-(100000x)^2)` er 0 i flyttall allerede i 0.001. Da prøves det nærmere.
    let values = [1.0, 1e-3, 1e-6]
        .map(|k| signs(k * widest))
        .into_iter()
        .find(|v| !v.iter().all(|v| *v == 0.0 || !v.is_finite()))?;
    let positive = values[0] > 0.0;
    values.iter().all(|v| v.is_finite() && *v != 0.0 && (*v > 0.0) == positive).then_some(positive)
}

/// Avstanden fra `at` det prøves i: `relative`, men godt innenfor det nærmeste av `others`. Uten
/// det havner prøven på feil side av polen i `x - 0.0001·ln(x)` og utenfor `√x - 100x`.
fn step(at: f64, relative: f64, others: &[f64]) -> f64 {
    let size = at.abs().max(1.0);
    let gaps = others.iter().map(|o| (o - at).abs()).filter(|d| *d > 1e-12 * size);
    (gaps.fold(f64::INFINITY, f64::min) / 3.0).min(relative * size)
}

/// Fortegnet til `g` på hver side av `at`.
fn sides(g: &Node, var: &str, at: f64, others: &[f64]) -> Result<(Option<bool>, Option<bool>)> {
    let fun = Fun::new(g, var)?;
    Ok((side_sign(&fun, at, -1.0, others), side_sign(&fun, at, 1.0, others)))
}

/// Skifter `g` fortegn i punktet `at`? `others` er de øvrige nullpunktene.
fn changes_sign(g: &Node, var: &str, at: f64, others: &[f64]) -> Result<bool> {
    Ok(matches!(sides(g, var, at, others)?, (Some(a), Some(b)) if a != b))
}

fn point(f: &Node, var: &str, root: &Root) -> Result<Option<Expr>> {
    if !root.exact && vanishes(f, var, root)? {
        return point_with(root, &node::n(0));
    }
    point_with(root, &f.subs(var, &root.value))
}

/// Er verdien i en tilnærmet rot bare avrundingen av 0 (`sin(x) + sin(3x)` i 1.5707963)? Den er da
/// ikke større enn feilen flyttall kan gi: den i leddene som går mot hverandre, og den i roten
/// ganger stigningen der.
fn vanishes(f: &Node, var: &str, root: &Root) -> Result<bool> {
    const ROUNDING: f64 = 1e-14;
    let Some(at) = numeric::value(&root.value) else { return Ok(false) };
    let fun = Fun::new(f, var)?;
    let (size, h) = (at.abs().max(1.0), 1e-4 * at.abs().max(1.0));
    let slope = ((fun.at(at + h) - fun.at(at - h)) / (2.0 * h)).abs();
    let error = ROUNDING * size * (magnitude(&f.subs(var, &root.value)) + slope);
    Ok(fun.at(at).abs() <= error)
}

/// Hvor store tall som inngår i `n`: leddene i en sum legges sammen uten fortegn.
fn magnitude(n: &Node) -> f64 {
    match n {
        Node::Add(parts) => parts.iter().map(magnitude).sum(),
        Node::Mul(parts) => parts.iter().map(magnitude).product(),
        _ => numeric::value(n).map_or(0.0, f64::abs),
    }
}

/// Punktet `(x, y)` for roten `root`; `y` er verdien der.
fn point_with(root: &Root, y: &Node) -> Result<Option<Expr>> {
    if *y == Node::Undefined {
        return Ok(None);
    }
    let y = simplify(y)?;
    if !y.has_symbols() && numeric::value(&y).is_none() {
        return Ok(None);
    }
    let x = root.to_expr()?;
    let y = convert::to_expr(&y)?;
    // Et punkt funnet numerisk er tilnærmet; bare svaret merkes, ikke arbeidet underveis.
    let y = if root.exact {
        y
    } else {
        crate::budget::mark_approximated();
        decimal::approximate(&y, 12)?
    };
    Ok(Some(Expr::Tuple(vec![x, y])))
}

/// Et knekkpunkt: roten til `argument` (`u` i `abs(u)` eller `u^(1/3)`).
struct Kink {
    root: Root,
    argument: Node,
}

/// Punkter der `f` er sammenhengende, men den deriverte `d` ikke finnes (knekk, spiss, loddrett
/// tangent). Der kan `d` skifte fortegn uten å ha et nullpunkt. Det andre svaret er alle stedene
/// `d` slutter å finnes, også polene.
fn kinks(
    f: &Node,
    d: &Node,
    var: &str,
    range: Option<(f64, f64)>,
) -> Result<(Vec<Kink>, Vec<f64>)> {
    let mut conditions = Vec::new();
    constraint::as_written(&convert::to_expr(d)?, var, &mut conditions);
    let mut suspects: Vec<Node> = conditions.iter().map(|c| c.argument().clone()).collect();
    absolute_arguments(f, &mut suspects);
    let fun = Fun::new(f, var)?;
    let mut out: Vec<Kink> = Vec::new();
    let mut stops = Vec::new();
    for g in suspects.into_iter().filter(|g| g.depends_on(var)) {
        let g = vanishing_argument(g);
        // Eksakte nullpunkter hvis de finnes; ellers numerisk i intervallet.
        let zeros = match zeros_of(&g, var, None, &[]) {
            Ok(list) => list,
            Err(e) => match range {
                Some((a, b)) => match exact_zeros(&g, var, (a, b), &[]) {
                    Some((list, true)) if list.iter().all(|r| r.exact) => list,
                    _ => zeros_of(&g, var, range, &[])?,
                },
                None => return Err(e),
            },
        };
        for r in zeros {
            let Some(at) = numeric::value(&r.value) else { continue };
            stops.push(at);
            if range.is_some_and(|(a, b)| at < a || at > b) {
                continue;
            }
            let y = value_at_kink(f, var, &g, &r).and_then(|y| numeric::value(&y));
            if continuous(&fun, at, y.unwrap_or_else(|| fun.at(at))) {
                out.push(Kink { root: r, argument: g.clone() });
            }
        }
    }
    Ok((out, stops))
}

/// Endene av definisjonsmengden `domain` som lar seg regne ut.
fn edges(domain: &[Constraint], var: &str) -> Vec<f64> {
    let own = domain.iter().map(Constraint::argument).filter(|g| g.depends_on(var));
    crate::budget::unmarked(|| {
        own.filter_map(|g| zeros_of(g, var, None, &[]).ok())
            .flatten()
            .filter_map(|r| numeric::value(&r.value))
            .collect()
    })
}

/// `abs(u)` og `u^(2/3)` er null akkurat der `u` er det.
fn vanishing_argument(g: Node) -> Node {
    match g {
        Node::Func(n, mut a) if n == "abs" && a.len() == 1 => vanishing_argument(a.remove(0)),
        Node::Pow(b, e) if e.as_num().is_some_and(Signed::is_positive) => vanishing_argument(*b),
        other => other,
    }
}

/// Verdien av `f` i knekkpunktet. Er roten bare tilnærmet, settes argumentet lik null i stedet:
/// flyttallsresten ville ellers blitt blåst opp (`abs(cos x)^(1/6)` er `0.002` i det nærmeste
/// flyttallet til `π/2`). `None` når `argument` ikke står i `f`, eller verdien ikke finnes.
fn value_at_kink(f: &Node, var: &str, argument: &Node, root: &Root) -> Option<Node> {
    let f = if root.exact {
        f.clone()
    } else {
        let replaced = f.replace(argument, &node::n(0));
        if replaced == *f {
            return None;
        }
        replaced
    };
    let y = simplify(&f.subs(var, &root.value)).ok()?;
    (y != Node::Undefined).then_some(y)
}

/// Går `f` mot verdien `y` i `at` fra begge sider? Ved en bratt spiss (`|x|^(1/20)`) er
/// avstanden ennå stor tett ved, men den krymper; ved et sprang står den stille.
fn continuous(f: &Fun, at: f64, y: f64) -> bool {
    let size = at.abs().max(1.0);
    y.is_finite()
        && [-1.0, 1.0].iter().all(|side| {
            let gap = |h: f64| (f.at(at + side * h * size) - y).abs();
            let near = gap(1e-9);
            // `|h|^p` krymper med `10^(-4p)` over disse avstandene; et sprang krymper ikke.
            near < 1e-2 || gap(1e-13) < 0.98 * near
        })
}

/// Så tett ved et knekkpunkt (relativt) er den deriverte avrundingsstøy.
const KINK_MARGIN: f64 = 1e-6;

/// Ligger `x` så tett ved et av punktene i `kinks`?
fn beside(kinks: &[f64], x: f64) -> bool {
    kinks.iter().any(|k| (x - k).abs() <= KINK_MARGIN * k.abs().max(1.0))
}

fn absolute_arguments(f: &Node, out: &mut Vec<Node>) {
    if let Node::Func(n, a) = f
        && n == "abs"
        && a.len() == 1
    {
        out.push(a[0].clone());
    }
    for c in f.children() {
        absolute_arguments(c, out);
    }
}

/// Avrunding gir en sverm av falske nullpunkter rundt en knekk. Behold selve knekken. Et
/// tilnærmet nullpunkt tett ved beholdes bare når `d` skifter fortegn tydelig rundt det, utenfor
/// omegnen søket ser bort fra.
fn drop_noise(roots: &mut Vec<Root>, corners: &[Kink], d: &Node, var: &str) -> Result<()> {
    let positions: Vec<f64> =
        corners.iter().filter_map(|k| numeric::value(&k.root.value)).collect();
    let mut kept = Vec::with_capacity(roots.len());
    for r in roots.drain(..) {
        let near = |a: f64| positions.iter().find(|b| (a - **b).abs() <= 1e-4 * b.abs().max(1.0));
        let noise = match numeric::value(&r.value) {
            Some(a) if !r.exact => match near(a) {
                Some(b) => {
                    (a - b).abs() <= 2.0 * KINK_MARGIN * b.abs().max(1.0)
                        || !changes_sign(d, var, a, &[*b])?
                }
                None => false,
            },
            _ => false,
        };
        if !noise {
            kept.push(r);
        }
    }
    *roots = kept;
    Ok(())
}

/// Typen av et punkt der grafen flater ut eller snur.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PointKind {
    /// Toppunkt: `f'` skifter fra pluss til minus, eller et endepunkt der `f` er størst.
    Maximum,
    /// Bunnpunkt: `f'` skifter fra minus til pluss, eller et endepunkt der `f` er minst.
    Minimum,
    /// Terrassepunkt: `f'(x) = 0` uten fortegnsskifte.
    Terrace,
}

/// Et punkt der den deriverte `d` er null eller ikke finnes.
struct Critical {
    root: Root,
    at: f64,
    /// Fortegnet til `d` på hver side av punktet.
    left: Option<bool>,
    right: Option<bool>,
    /// Er `d` skrevet ut her, og da null? Ellers er det en knekk eller spiss, eller et punkt der
    /// bare grensen er null ([`flattens`]).
    flat: bool,
    /// Argumentene i knekkpunktene roten er lik.
    corners: Vec<Node>,
}

impl Critical {
    fn changes(&self) -> bool {
        matches!((self.left, self.right), (Some(a), Some(b)) if a != b)
    }

    /// Punktet på grafen. I et tilnærmet knekkpunkt er verdien kjent selv om flyttallsroten ikke
    /// gir den.
    fn point(&self, f: &Node, var: &str) -> Result<Option<Expr>> {
        let mut corners = self.corners.iter().filter(|_| !self.root.exact);
        match corners.find_map(|c| value_at_kink(f, var, c, &self.root)) {
            Some(y) => point_with(&self.root, &y),
            None => point(f, var, &self.root),
        }
    }
}

struct Scan {
    f: Node,
    d: Node,
    found: Vec<Critical>,
    /// Alle nullpunktene til `d` og endepunktene, så fortegnet kan avgjøres tett ved hvert.
    values: Vec<f64>,
}

/// De eksakte nullpunktene til `d` i `[a, b]`: løsningene på hele tallinja, og de heltallene en
/// familie (`π/2 + k·π`) gir innenfor intervallet. `None` når likningen ikke lar seg løse eller
/// en familie har for mange medlemmer. Det andre svaret er om noen kommer fra en familie.
pub(crate) fn exact_zeros(
    d: &Node,
    var: &str,
    (a, b): (f64, f64),
    sharp: &[f64],
) -> Option<(Vec<Root>, bool)> {
    if let Ok(list) = zeros_of(d, var, None, sharp) {
        return Some((list, false));
    }
    let roots = solve::equation(&convert::to_expr(d).ok()?, var, Domain::Real).ok()?;
    if roots.all {
        return None;
    }
    let mut out = Vec::new();
    for root in roots.list {
        let Some(param) = root.param.clone() else {
            out.push(root);
            continue;
        };
        let (origin, step) = periodic::linear_in(&root.value, &param)?;
        let (p, q) = ((a - origin) / step, (b - origin) / step);
        let (from, to) = (p.min(q) - 1e-6, p.max(q) + 1e-6);
        if (to - from).is_nan() || to - from >= 2000.0 {
            return None;
        }
        let members = from.ceil() as i64..=to.floor() as i64;
        out.extend(members.filter(|k| root.exists(*k)).map(|k| root.member(k)));
    }
    Some((distinct(out), true))
}

/// Røttene uten gjentakelser: i `sqrt(x)·sin(x)` er 0 både en rot av `sqrt(x)` og medlemmet `k = 0`
/// i familien `k·π` (#206). To røtter er den samme bare når motoren viser at differansen er 0; to
/// ulike løsninger står begge, uansett hvor nær de ligger.
fn distinct(roots: Vec<Root>) -> Vec<Root> {
    let mut out: Vec<Root> = Vec::with_capacity(roots.len());
    for root in roots {
        let at = numeric::value(&root.value);
        let same = |other: &Root| {
            let near = match (at, numeric::value(&other.value)) {
                (Some(a), Some(b)) => (a - b).abs() <= 1e-9 * b.abs().max(1.0),
                _ => false,
            };
            near && root.exact
                && other.exact
                && simplify(&node::add(vec![root.value.clone(), node::neg(other.value.clone())]))
                    .is_ok_and(|d| d.is_zero())
        };
        if !out.iter().any(same) {
            out.push(root);
        }
    }
    out
}

/// De eksakte nullpunktene i `range` når de svarer til de numeriske `roots` ett for ett (eller
/// flere ligger tettere enn søket skiller); ellers beholdes de numeriske. Et eksakt punkt søket
/// ikke så, regnes med når det ligger i en ende av intervallet (`sin(2π)` er ikke null i flyttall),
/// eller når innsetting viser at `d` er null der (`√(sin x)` i `2π`, på kanten av der den finnes).
/// Svaret er om lista er vist, ikke bare funnet ved søk: også en tom liste kan være det.
fn exact_in_range(
    roots: &mut Vec<Root>,
    d: &Node,
    var: &str,
    (a, b): (f64, f64),
    sharp: &[f64],
    periodic_only: bool,
) -> Result<bool> {
    if roots.is_empty() && solve::proves_no_roots(&convert::to_expr(d)?, var, (a, b)) {
        return Ok(true);
    }
    if roots.iter().all(|r| r.exact) && !roots.is_empty() {
        return Ok(true);
    }
    // Uendelig mange og ukjente løsninger er ikke en feil her: da gjelder det numeriske svaret.
    let Some((all, periodic)) = exact_zeros(d, var, (a, b), sharp) else { return Ok(false) };
    if periodic_only && !periodic {
        return Ok(false);
    }
    let edge = |v: f64| {
        (v - a).abs() <= 1e-9 * a.abs().max(1.0) || (v - b).abs() <= 1e-9 * b.abs().max(1.0)
    };
    let mut exact: Vec<(f64, Root)> = all
        .into_iter()
        .filter(|r| r.exact)
        .filter_map(|r| Some((numeric::value(&r.value)?, r)))
        .filter(|(v, _)| (a..=b).contains(v) || edge(*v))
        .collect();
    exact.sort_by(|x, y| x.0.total_cmp(&y.0));
    let mut found: Vec<f64> = roots.iter().filter_map(|r| numeric::value(&r.value)).collect();
    found.sort_by(f64::total_cmp);
    let close = |v: f64, w: f64| (v - w).abs() <= 1e-6 * w.abs().max(1.0);
    let mut numeric_left = found.iter().peekable();
    let mut matched = 0;
    let mut last = None;
    for (v, r) in &exact {
        match numeric_left.peek() {
            Some(w) if close(*v, **w) => {
                last = numeric_left.next().copied();
                matched += 1;
            }
            // Søket ser ett nullpunkt der to eksakte ligger tettere enn presisjonen i det (#209).
            _ if last.is_some_and(|w| close(*v, w)) => {}
            _ if edge(*v) => {}
            _ if !beside(sharp, *v) && is_zero_at(d, var, r) => {}
            _ => return Ok(false),
        }
    }
    if matched == found.len() && numeric_left.next().is_none() {
        *roots = exact.into_iter().map(|(_, r)| r).collect();
        return Ok(true);
    }
    Ok(false)
}

/// Er `d` nøyaktig null i den eksakte roten?
fn is_zero_at(d: &Node, var: &str, root: &Root) -> bool {
    simplify(&d.subs(var, &root.value)).is_ok_and(|v| v.is_zero())
}

/// Nullpunktene i `range`, med eksakte verdier der de finnes ([`exact_in_range`]). Byttes alle ut,
/// er de ikke lenger funnet ved søk (E147); det eksakte søket setter sine egne forbehold.
fn zeros_in_range(
    d: &Node,
    var: &str,
    range: (f64, f64),
    sharp: &[f64],
    periodic_only: bool,
) -> Result<Vec<Root>> {
    let before = crate::budget::peek_caveat();
    let mut roots = match zeros_of(d, var, Some(range), sharp) {
        // Søket skiller ikke nullpunkter som bare berører aksen (`√(1 + cos x)`).
        Err(e) => match exact_zeros(d, var, range, sharp) {
            Some((list, true)) if list.iter().all(|r| r.exact) => {
                let inside = |r: &Root| {
                    numeric::value(&r.value).is_some_and(|v| v >= range.0 && v <= range.1)
                };
                return Ok(list.into_iter().filter(inside).collect());
            }
            _ => return Err(e),
        },
        found => found?,
    };
    let searched = crate::budget::peek_caveat();
    crate::budget::set_caveat(before);
    if !exact_in_range(&mut roots, d, var, range, sharp, periodic_only)? {
        crate::budget::set_caveat(crate::budget::peek_caveat().or(searched));
    }
    Ok(roots)
}

/// Fortegnet til `d` mellom to eksakte røtter som ligger så tett at flyttall der bare gir støy
/// (#209): regnet eksakt i en brøk midt mellom dem. Det ytre `None` betyr at røttene ikke ligger
/// tett, og flyttallene avgjør. Kan fortegnet ikke avgjøres, er det indre `None`, og svaret er ikke
/// vist komplett.
fn sign_between(d: &Node, var: &str, a: &Root, b: &Root) -> Option<Option<bool>> {
    let (x, y) = (numeric::value(&a.value)?, numeric::value(&b.value)?);
    if !(a.exact && b.exact) || (y - x).abs() > 1e-5 * x.abs().max(1.0) {
        return None;
    }
    let sign = || {
        let (p, q) = (precise::evaluate(&a.value), precise::evaluate(&b.value));
        let (p, q) = match (p, q) {
            (Some(p), Some(q)) => (p, q),
            // Vinkler og logaritmer: flyttallene holder når avstanden er stor mot avrundingen.
            _ if (y - x).abs() > 1e-12 * x.abs().max(1.0) => {
                (BigRational::from_float(x)?, BigRational::from_float(y)?)
            }
            _ => return None,
        };
        let middle = node::num((p + q) / BigRational::from_integer(2.into()));
        simplify::sign_proven(&simplify(&d.subs(var, &middle)).ok()?)
    };
    let positive = sign().filter(|s| *s != 0).map(|s| s > 0);
    if positive.is_none() {
        crate::budget::mark_searched();
    }
    Some(positive)
}

/// Punktene der den deriverte av orden `order` er null eller ikke finnes, med fortegnet på hver
/// side. Med `inside` holdes endepunktene av `range` utenfor. `None` når den deriverte er null.
fn scan(
    f: &Node,
    var: &str,
    order: u32,
    range: Option<(f64, f64)>,
    domain: &[Constraint],
    inside: bool,
) -> Result<Option<Scan>> {
    let f = simplify(f)?;
    let d = calculus::derivative(&f, var, order)?;
    if d.is_zero() {
        return Ok(None);
    }
    let (corners, mut stops) = kinks(&f, &d, var, range)?;
    stops.extend(edges(domain, var));
    // Tett ved et knekkpunkt er `d` skrevet ut ren støy (`e^(2x) − 2e^x` ved `ln 2`), og der er
    // det uansett ingen andre punkter å finne.
    let sharp: Vec<f64> = corners.iter().filter_map(|k| numeric::value(&k.root.value)).collect();
    // Nullpunktene til den deriverte (topp, bunn, terrasse) og til den andre deriverte (vendepunkt)
    // får eksakte svar i intervall.
    let mut roots = match (order, range) {
        (1 | 2, Some(range)) => zeros_in_range(&d, var, range, &sharp, false)?,
        _ => match zeros_of(&d, var, range, &sharp) {
            // Heller ikke søket på hele tallinja fant et nullpunkt. Det er ikke vist at det ikke
            // finnes noe, men knekkpunktene er fortsatt punkter.
            Err(CasError::CannotSolve) if solve::search_is_empty(&convert::to_expr(&d)?, var) => {
                crate::budget::mark_searched();
                crate::budget::mark_incomplete();
                Vec::new()
            }
            found => found?,
        },
    };
    drop_noise(&mut roots, &corners, &d, var)?;
    roots.extend(corners.iter().map(|k| k.root.clone()));
    let value = |r: &Root| numeric::value(&r.value).unwrap_or(f64::INFINITY);
    roots.sort_by(|a, b| value(a).total_cmp(&value(b)));
    // Eksakte røtter er bare like når verdiene er like: `x^3/3 - 0.00000025x^2` har ekstremalpunkter
    // i 0 og 5·10⁻⁷ (E45), og `x^3/3 - x^2/(2·10^13)` i 0 og 5·10⁻¹⁴ (#209). Numeriske røtter slås
    // sammen innenfor søkets presisjon.
    roots.dedup_by(|a, b| solve::same_root(a, b));
    let mut values: Vec<f64> = roots.iter().filter_map(|r| numeric::value(&r.value)).collect();
    let ends = range.filter(|_| inside).map(|(a, b)| [a, b]);
    values.extend(ends.into_iter().flatten());
    let near = |a: f64, b: f64| (a - b).abs() <= 1e-9 * b.abs().max(1.0);
    // Et punkt som selv ligger på kanten, skal ikke måles mot den.
    stops.retain(|s| !values.iter().any(|v| near(*v, *s)));
    values.extend(&stops);
    let mut found = Vec::new();
    for (i, r) in roots.iter().enumerate() {
        let Some(at) = numeric::value(&r.value) else { continue };
        if ends.is_some_and(|e| e.iter().any(|x| near(at, *x))) {
            continue;
        }
        // Punktet må ligge inne i definisjonsmengden slik uttrykket ble skrevet.
        if !interior(domain, var, r, at, &stops)? {
            continue;
        }
        let (left, right) = sides(&d, var, at, &values)?;
        let left =
            i.checked_sub(1).and_then(|j| sign_between(&d, var, &roots[j], r)).unwrap_or(left);
        let right =
            roots.get(i + 1).and_then(|next| sign_between(&d, var, r, next)).unwrap_or(right);

        let here = |k: &&Kink| numeric::value(&k.root.value).is_some_and(|v| near(at, v));
        found.push(Critical {
            root: r.clone(),
            at,
            left,
            right,
            flat: !corners.iter().any(|k| here(&k)),
            corners: corners
                .iter()
                .filter(|k| k.root.value == r.value)
                .map(|k| k.argument.clone())
                .collect(),
        });
    }
    Ok(Some(Scan { f, d, found, values }))
}

/// Går den deriverte mot 0 fra begge sider av knekkpunktet `c`? Da er den deriverte av
/// funksjonen 0 der, selv om den ikke er skrevet ut i punktet: `x·|x|` har `f'(x) = 2|x|` (#205).
/// Grensene avgjør i et eksakt punkt, og [`slope_at_kink`] ellers. Lar det seg ikke avgjøre, er
/// svaret en feil: tallverdier alene skiller ikke stigningen `0` fra `10^-6`.
fn flattens(scan: &Scan, var: &str, c: &Critical) -> Result<bool> {
    // Regningen avgjør bare typen; merkene den setter, gjelder ikke punktet.
    let level = crate::budget::peek_approximated();
    let flat = crate::budget::unmarked(|| flat_at_kink(scan, var, c));
    crate::budget::set_approximated(level);
    match flat? {
        Some(flat) => Ok(flat),
        None => {
            let x = decimal::approximate(&c.root.to_expr()?, 6)?;
            unsupported(msg!("cas.terraceUndecided", x = setika_expr::display_text(&x)))
        }
    }
}

fn flat_at_kink(scan: &Scan, var: &str, c: &Critical) -> Result<Option<bool>> {
    let Scan { f, d, values: others, .. } = scan;
    if c.root.exact {
        let (expr, point) = (convert::to_expr(d)?, c.root.to_expr()?);
        let limits = [false, true].map(|above| crate::limit_side(&expr, var, &point, Some(above)));
        if let [Ok(left), Ok(right)] = &limits {
            return Ok(Some([left, right].iter().all(|l| **l == Expr::int(0))));
        }
    }
    let fun = Fun::new(d, var)?;
    let slope = |side: f64, h: f64| fun.at(c.at + side * h * c.at.abs().max(1.0)).abs();
    let mut flat = true;
    for side in [-1.0, 1.0] {
        let [far, near, nearest] = [1e-4, 1e-6, 1e-8].map(|h| slope(side, h));
        // Loddrett tangent: stigningen vokser mot punktet.
        if near > 1.1 * far && nearest > 1.1 * near {
            return Ok(Some(false));
        }
        match slope_at_kink(f, var, c, side, others)? {
            Some(false) => return Ok(Some(false)),
            Some(true) if near < 0.9 * far && nearest < 0.9 * near => {}
            _ => flat = false,
        }
    }
    Ok(flat.then_some(true))
}

/// Er stigningen til `f` lik 0 når knekkpunktet nås fra siden `side`? Punktet er kjent som
/// nullpunktet til argumentene `u` i knekken. På siden er `|u| = t` og `u = ±t`, så stigningen er
/// `∂f/∂x + ∂f/∂t·|u|'`, og i punktet er `t = 0`. Et polynom reduseres også med `u`. Blir det 0
/// igjen, er grensen 0. `None` når resten verken er 0 eller klart ulik 0.
fn slope_at_kink(
    f: &Node,
    var: &str,
    c: &Critical,
    side: f64,
    others: &[f64],
) -> Result<Option<bool>> {
    let mut inner = f.clone();
    let mut sizes = Vec::new();
    for (i, u) in c.corners.iter().enumerate() {
        let Some(positive) = side_sign(&Fun::new(u, var)?, c.at, side, others) else {
            return Ok(None);
        };
        let name = placeholder::simultaneous(i);
        let t = node::sym(&name);
        let (minus_u, minus_t) = (simplify(&node::neg(u.clone()))?, node::neg(t.clone()));
        let (size, plus, minus) =
            if positive { (u, &t, &minus_t) } else { (&minus_u, &minus_t, &t) };
        inner = inner
            .replace(&Node::Func("abs".into(), vec![u.clone()]), &t)
            .replace(u, plus)
            .replace(&minus_u, minus);
        sizes.push((name, calculus::derivative(size, var, 1)?));
    }
    let mut terms = vec![calculus::derivative(&inner, var, 1)?];
    for (name, growth) in &sizes {
        terms.push(node::mul(vec![calculus::derivative(&inner, name, 1)?, growth.clone()]));
    }
    let mut g = node::add(terms);
    for (name, _) in &sizes {
        g = g.subs(name, &node::n(0));
    }
    let mut g = match simplify(&g) {
        Ok(g) if g != Node::Undefined => g,
        Ok(_) | Err(CasError::Undefined) => return Ok(None),
        Err(e) => return Err(e),
    };
    let x = node::sym(var);
    for u in &c.corners {
        if let (Some(p), Some(q)) = (UPoly::of(&g, &x), UPoly::of(u, &x))
            && !q.is_zero()
        {
            g = p.divrem(&q).1.to_node(&x);
        }
    }
    if simplify::is_zero(&g) {
        return Ok(Some(true));
    }
    if !g.depends_on(var) {
        return Ok(simplify::sign_proven(&g).map(|s| s == 0));
    }
    // Roten er bare kjent som flyttall. Stigningen er klart ulik 0 når den er nesten den samme i
    // hele omegnen roten ligger i.
    let value = |x: f64| {
        let x = node::num(BigRational::from_float(x)?);
        match numeric::reliable(&g.subs(var, &x)) {
            numeric::Value::Good(v) if v.is_finite() => Some(v),
            _ => None,
        }
    };
    let h = 1e-9 * c.at.abs().max(1.0);
    let [Some(before), Some(here), Some(after)] = [c.at - h, c.at, c.at + h].map(value) else {
        return Ok(None);
    };
    let steady = [before, after].iter().all(|v| (v - here).abs() < 0.1 * here.abs());
    Ok(steady.then_some(false))
}

/// Punkter der den deriverte av orden `order - 1` har ekstremalverdi, altså der den deriverte av
/// orden `order` skifter fortegn.
fn turning(
    f: &Node,
    var: &str,
    order: u32,
    range: Option<(f64, f64)>,
    domain: &[Constraint],
) -> Result<Vec<Expr>> {
    let Some(scan) = scan(f, var, order, range, domain, false)? else { return Ok(Vec::new()) };
    let mut out = Vec::new();
    for c in scan.found.iter().filter(|c| c.changes()) {
        out.extend(c.point(&scan.f, var)?);
    }
    Ok(out)
}

/// Et punkt med typen sin.
pub(crate) struct Classified {
    pub kind: PointKind,
    pub at: f64,
    pub point: Expr,
}

/// Topp-, bunn- og terrassepunktene til `f`, i stigende rekkefølge etter `x`. Typen følger av
/// fortegnet til `f'` på hver side av punktet, ikke av `f''`, som er null i `x⁴` og `x³`.
///
/// Med `ends` er det endepunkter av definisjonsmengden (nedre og øvre; en ende som mangler, er
/// uendelig). De teller med som topp- eller bunnpunkt etter hvilken vei `f` går inn i mengden, og
/// et punkt som ligger i et endepunkt, rapporteres bare der. Et endepunkt der `f` ikke er definert
/// (mengden er åpen der), er aldri et punkt.
pub(crate) fn stationary(
    f: &Node,
    var: &str,
    range: Option<(f64, f64)>,
    ends: [Option<Root>; 2],
    domain: &[Constraint],
    wanted: &[PointKind],
) -> Result<Vec<Classified>> {
    let Some(scan) = scan(f, var, 1, range, domain, true)? else { return Ok(Vec::new()) };
    let mut out = Vec::new();
    for c in &scan.found {
        let kind = match (c.left, c.right) {
            (Some(true), Some(false)) => PointKind::Maximum,
            (Some(false), Some(true)) => PointKind::Minimum,
            (Some(a), Some(b)) if a == b => PointKind::Terrace,
            _ => continue,
        };
        // Et knekkpunkt som ikke er spurt etter, regnes ikke ut, så det ikke gjør svaret tilnærmet.
        if kind == PointKind::Terrace
            && !c.flat
            && !(wanted.contains(&kind) && flattens(&scan, var, c)?)
        {
            continue;
        }
        if let Some(point) = c.point(&scan.f, var)? {
            out.push(Classified { kind, at: c.at, point });
        }
    }
    let slope = Fun::new(&scan.d, var)?;
    let [lower, upper] = ends;
    for (root, inward) in
        [(lower, 1.0), (upper, -1.0)].into_iter().filter_map(|(root, inward)| Some((root?, inward)))
    {
        let Some(at) = numeric::value(&root.value) else { continue };
        let h = step(at, 1e-6, &scan.values);
        if !domain.iter().all(|c| c.holds(var, &root)) || !admitted(domain, var, at + inward * h)? {
            continue;
        }
        let y = scan.f.subs(var, &root.value);
        let (Some(rising), Some(point)) =
            (side_sign(&slope, at, inward, &scan.values), point_with(&root, &y)?)
        else {
            continue;
        };
        // Stiger `f` inn i intervallet, er endepunktet lavest ved venstre ende og høyest ved høyre.
        let kind = if rising == (inward > 0.0) { PointKind::Minimum } else { PointKind::Maximum };
        out.push(Classified { kind, at, point });
    }
    out.retain(|c| wanted.contains(&c.kind));
    out.sort_by(|a, b| a.at.total_cmp(&b.at));
    Ok(out)
}

/// Er funksjonen definert i flyttallet `x`?
fn admitted(domain: &[Constraint], var: &str, x: f64) -> Result<bool> {
    for c in domain {
        if !c.admits(Fun::new(c.argument(), var)?.at(x)) {
            return Ok(false);
        }
    }
    Ok(true)
}

/// Er funksjonen definert i `at` og på begge sider av punktet? `stops` er kantene den kan slutte i.
fn interior(domain: &[Constraint], var: &str, root: &Root, at: f64, stops: &[f64]) -> Result<bool> {
    let h = step(at, 1e-6, stops);
    Ok(domain.iter().all(|c| c.holds(var, root))
        && admitted(domain, var, at - h)?
        && admitted(domain, var, at + h)?)
}

pub(crate) fn roots(
    f: &Node,
    var: &str,
    range: Option<(f64, f64)>,
    domain: &[Constraint],
) -> Result<Vec<Root>> {
    let mut list = match range {
        Some(range) => zeros_in_range(f, var, range, &[], true)?,
        None => zeros_of(f, var, None, &[])?,
    };
    // Forenklingen kan ha fjernet betingelser (`0·ln x`), så de hentes fra inndata.
    list.retain(|r| domain.iter().all(|c| c.holds(var, r)));
    if range.is_some() || list.is_empty() {
        solve::edge::supplement(&mut list, f, var, domain, range.unwrap_or(solve::SEARCHED));
    }
    Ok(list)
}

pub(crate) fn inflections(
    f: &Node,
    var: &str,
    range: Option<(f64, f64)>,
    domain: &[Constraint],
) -> Result<Vec<Expr>> {
    turning(f, var, 2, range, domain)
}

/// Tangenten til grafen i `x = a`, som likningen `y = …`.
pub(crate) fn tangent(f: &Node, var: &str, a: &Node) -> Result<Expr> {
    let f = simplify(f)?;
    let value = f.subs(var, a);
    let slope = calculus::derivative(&f, var, 1)?.subs(var, a);
    if value == Node::Undefined || slope == Node::Undefined {
        return Err(CasError::Undefined);
    }
    let unreal = |g: &Node| !g.has_symbols() && numeric::value(g).is_none();
    if unreal(&value) || unreal(&slope) {
        return Err(CasError::Undefined);
    }
    // Med parametre (`a`, `k`) samles tangenten som stigningstall ganger x pluss konstantledd, hver
    // faktorisert; ellers ville de utmultipliserte leddene stå spredt (E52).
    if value.has_symbols() || slope.has_symbols() {
        let intercept =
            node::add(vec![value, node::neg(node::mul(vec![slope.clone(), a.clone()]))]);
        return collected_tangent(&simplify(&slope)?, &simplify(&intercept)?, var);
    }
    let line = node::add(vec![
        node::mul(vec![slope.clone(), node::sym(var)]),
        value,
        node::neg(node::mul(vec![slope, a.clone()])),
    ]);
    let line = simplify(&simplify::expand(&line)?)?;
    Ok(Expr::equation(Expr::symbol("y"), convert::to_expr(&line)?))
}

/// `y = stigningstall·x + konstantledd`, der begge er faktorisert og ledd som er 0 eller 1 er
/// utelatt.
fn collected_tangent(slope: &Node, intercept: &Node, var: &str) -> Result<Expr> {
    let slope_term = if slope.is_zero() {
        None
    } else if slope.is_one() {
        Some(Expr::symbol(var))
    } else {
        Some(times(positive_factors(shown(slope)?), var))
    };
    let rhs = match (slope_term, intercept.is_zero()) {
        (Some(term), true) => term,
        (Some(term), false) => append(term, shown(intercept)?),
        (None, _) => shown(intercept)?,
    };
    Ok(Expr::equation(Expr::symbol("y"), rhs))
}

/// Leddet faktorisert når det har symboler; et rent tall står som tallet (`6`, ikke `2*3`).
fn shown(node: &Node) -> Result<Expr> {
    if node.has_symbols() { crate::factor::factor(node) } else { convert::to_expr(node) }
}

/// `-a*(k - 1)` skrevet som `a*(1 - k)`: minustegnet foran et produkt tas inn i første differanse.
fn positive_factors(product: Expr) -> Expr {
    fn flip(e: &Expr) -> Option<Expr> {
        match e {
            Expr::Binary { op: BinaryOp::Sub, lhs, rhs } => {
                Some(Expr::binary(BinaryOp::Sub, (**rhs).clone(), (**lhs).clone()))
            }
            Expr::Binary { op: BinaryOp::Mul, lhs, rhs } => flip(lhs)
                .map(|l| Expr::binary(BinaryOp::Mul, l, (**rhs).clone()))
                .or_else(|| flip(rhs).map(|r| Expr::binary(BinaryOp::Mul, (**lhs).clone(), r))),
            _ => None,
        }
    }
    without_minus(&product).and_then(|positive| flip(&positive)).unwrap_or(product)
}

/// `slope·x`, med x i telleren av en brøk så `-1/(a + 1)^2·x` ikke leses som deling med x.
fn times(slope: Expr, var: &str) -> Expr {
    let x = || Expr::symbol(var);
    match slope {
        Expr::Binary { op: BinaryOp::Div, lhs, rhs } => {
            Expr::binary(BinaryOp::Div, times(*lhs, var), *rhs)
        }
        other => match setika_expr::sequence::int_literal(&other) {
            Some(1) => x(),
            Some(-1) => Expr::negate(x()),
            _ => Expr::binary(BinaryOp::Mul, other, x()),
        },
    }
}

/// `term + constant`, skrevet som `term - …` når konstantleddet starter med minus og uten
/// parenteser rundt en sum.
fn append(term: Expr, constant: Expr) -> Expr {
    match constant {
        Expr::Binary { op: op @ (BinaryOp::Add | BinaryOp::Sub), lhs, rhs } => {
            Expr::binary(op, append(term, *lhs), *rhs)
        }
        constant => match without_minus(&constant) {
            Some(positive) => Expr::binary(BinaryOp::Sub, term, positive),
            None => Expr::binary(BinaryOp::Add, term, constant),
        },
    }
}

/// Uttrykket uten minustegnet foran, når det starter med et.
fn without_minus(e: &Expr) -> Option<Expr> {
    match e {
        Expr::Unary { op: UnaryOp::Neg, expr } => Some((**expr).clone()),
        Expr::Binary { op: op @ (BinaryOp::Mul | BinaryOp::Div), lhs, rhs } => {
            without_minus(lhs).map(|l| Expr::binary(*op, l, (**rhs).clone()))
        }
        _ => None,
    }
}
