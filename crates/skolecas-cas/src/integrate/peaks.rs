//! Hvor integranden kan ha smale topper, så kvadraturen kan få hint.

use super::*;

/// Har integranden knekkpunkter eller sprang, så den kan være null på hele delintervaller?
pub(super) fn piecewise(f: &Node) -> bool {
    numeric::has_steps(f)
        || f.any(&|n| matches!(n, Node::Func(m, _) if matches!(m.as_str(), "abs" | "min" | "max")))
}

/// Punktene der integranden kan ha en topp: nullpunktene til den deriverte. `None` når de ikke
/// kan finnes alle sammen.
pub(super) fn features(f: &Node, x: &str) -> Option<Vec<f64>> {
    if piecewise(f) {
        return None;
    }
    let slope = simplify(&differentiate(f, x).ok()?).ok()?;
    if slope.size() > 300 {
        return None;
    }
    let roots = solve::zeros(&solve::prepare(&slope, x), x, Domain::Real, 0).ok()?;
    if roots.list.iter().any(|r| r.param.is_some()) {
        return None;
    }
    // Røtter uten reell verdi er ikke steder på tallinja.
    Some(roots.list.iter().filter_map(|r| numeric::value(&r.value)).collect())
}

/// Flest hint kvadraturen får, og flest deluttrykk som søkes numerisk for å finne dem.
const MAX_HINTS: usize = 60;
const MAX_SEARCHED: usize = 8;

/// Deluttrykkene en smal topp kan komme av. En topp er smal fordi noe forstørrer et indre uttrykk
/// som selv varierer rolig, så toppen finnes der det indre uttrykket er null eller snur.
#[derive(Default)]
pub(super) struct Inner {
    polynomials: Vec<UPoly>,
    /// Eksponenter (`e^g` er størst der `g` er det).
    exponents: Vec<Node>,
    /// Summer som er argumenter eller grunntall.
    sums: Vec<Node>,
    /// Andre sammensatte argumenter og grunntall (`ln(x/c)` i `ln(x/c)^2`).
    others: Vec<Node>,
}

impl Inner {
    fn walk(&mut self, n: &Node, x: &str, argument: bool) {
        if !n.depends_on(x) || crate::budget::exhausted() {
            return;
        }
        let mut found = (n.size() <= 60).then(|| polynomial(n, x)).flatten();
        if found.is_none()
            && let Node::Add(terms) = n
        {
            if argument && !self.sums.contains(n) {
                self.sums.push(n.clone());
            }
            // Polynomleddene samlet: eksponenten kan stå ganget ut ved siden av andre ledd.
            let part: Vec<Node> =
                terms.iter().filter(|t| polynomial(t, x).is_some()).cloned().collect();
            found = polynomial(&node::add(part), x);
        }
        if let Some(p) = found
            && !self.polynomials.contains(&p)
        {
            self.polynomials.push(p);
        }
        match n {
            Node::Pow(b, e) => {
                candidate(&mut self.exponents, e, x);
                candidate(&mut self.others, b, x);
            }
            Node::Func(_, args) => args.iter().for_each(|a| candidate(&mut self.others, a, x)),
            _ => {}
        }
        let inside = matches!(n, Node::Func(..) | Node::Pow(..));
        for c in n.children() {
            self.walk(c, x, inside);
        }
    }

    /// Deluttrykkene som søkes numerisk, de mest sannsynlige først.
    fn searched(&self) -> Result<Vec<&Node>> {
        let mut out: Vec<&Node> = Vec::new();
        for g in self.exponents.iter().chain(&self.sums).chain(&self.others) {
            if !out.contains(&g) {
                out.push(g);
            }
        }
        if out.len() > MAX_SEARCHED {
            return unsupported(msg!("cas.narrowPeak"));
        }
        Ok(out)
    }
}

pub(super) fn polynomial(n: &Node, x: &str) -> Option<UPoly> {
    UPoly::of(n, &node::sym(x)).filter(|p| (1..=12).contains(&p.degree()))
}

/// Ta med `g` når det er sammensatt og ikke et polynom; polynomene løses for seg.
fn candidate(list: &mut Vec<Node>, g: &Node, x: &str) {
    if g.depends_on(x)
        && !matches!(g, Node::Sym(_))
        && g.size() <= 60
        && polynomial(g, x).is_none()
        && !list.contains(g)
    {
        list.push(g.clone());
    }
}

/// Nullpunktene til `g` i `range`.
fn zeros_between(g: &Node, x: &str, (low, high): (f64, f64)) -> Result<Vec<f64>> {
    let fun = Fun::new(g, x)?;
    let at = |t| fun.at(t);
    let roots = numeric::roots_in(&at, low, high);
    if roots.len() > MAX_HINTS {
        numeric::all_roots_in(&at, low, high)
            .map_err(|_| CasError::Unsupported(msg!("cas.narrowPeak")))
    } else {
        Ok(roots)
    }
}

/// Steder en smal topp kan gjemme seg når integranden som helhet ikke har kjente topper: der en
/// polynomdel er null eller snur (`e^(−10^6 (x − c)^2) + 1/x`), og der et annet indre uttrykk
/// er null eller snur (`e^(−10^8 (e^x − 2)^2)`, `e^(−10^8 ln(x/c)^2)`).
pub(super) fn peak_hints(f: &Node, x: &str, range: (f64, f64)) -> Result<Vec<f64>> {
    let mut inner = Inner::default();
    inner.walk(f, x, false);
    let inside = |h: &f64| (range.0..=range.1).contains(h);
    let mut polynomial_hints = Vec::new();
    for p in &inner.polynomials {
        for q in [p.clone(), p.derivative()] {
            if let Some(c) = q.0.iter().map(ToPrimitive::to_f64).collect::<Option<Vec<_>>>() {
                polynomial_hints.extend(numeric::polynomial_roots(&c));
            }
        }
    }
    let mut found: Vec<Vec<f64>> = Vec::new();
    for g in inner.searched()? {
        found.push(zeros_between(g, x, range)?);
        if let Ok(slope) = differentiate(g, x).and_then(|d| simplify(&d))
            && slope.depends_on(x)
        {
            found.push(zeros_between(&slope, x, range)?);
        }
    }
    let mut out: Vec<_> =
        polynomial_hints.into_iter().chain(found.into_iter().flatten()).filter(inside).collect();
    out.sort_by(f64::total_cmp);
    out.dedup();
    Ok(out)
}

/// En felles periode er sikker når alle forekomster av x ligger i sinus
/// eller cosinus med samme absolutte, rasjonale frekvens.
fn period(f: &Node, x: &str) -> Option<f64> {
    fn visit(n: &Node, x: &str, rate: &mut Option<BigRational>) -> Option<()> {
        if !n.depends_on(x) {
            return Some(());
        }
        if let Node::Func(name, args) = n
            && matches!(name.as_str(), "sin" | "cos")
        {
            let p = polynomial(args.first()?, x)?;
            let speed = p.coeff(1).abs();
            if p.degree() != 1 || rate.as_ref().is_some_and(|r| *r != speed) {
                return None;
            }
            *rate = Some(speed);
        } else {
            if matches!(n, Node::Sym(_)) {
                return None;
            }
            for child in n.children() {
                visit(child, x, rate)?;
            }
        }
        Some(())
    }
    let mut rate = None;
    visit(f, x, &mut rate)?;
    let width = std::f64::consts::TAU / rate?.to_f64()?;
    (width.is_finite() && width > 0.0).then_some(width)
}

pub(super) fn integrate_numeric(f: &Node, x: &str, a: f64, b: f64) -> Result<f64> {
    let fun = Fun::new(f, x)?;
    let known = features(f, x);
    let split = piecewise(f);
    let integrate = |low: f64, high: f64| -> Result<f64> {
        let hints = match &known {
            Some(v) if v.len() <= quadrature::MAX_FEATURES => {
                return numeric::quadrature(
                    &|t| fun.at(t),
                    low,
                    high,
                    quadrature::Known { features: Some(v), hints: &[] },
                    split,
                );
            }
            Some(v) => v.iter().copied().filter(|v| (low..=high).contains(v)).collect(),
            None => peak_hints(f, x, (low, high))?,
        };
        // Nytt panel før neste gruppe. Ingen kjente topper kan falle bort.
        if hints.len() > MAX_HINTS * 32 {
            return unsupported(msg!("cas.narrowPeak"));
        }
        let mut left = low;
        let mut sum = 0.0;
        let mut mass = 0.0;
        let mut rest = hints.as_slice();
        loop {
            let (group, next) = rest.split_at(rest.len().min(MAX_HINTS));
            let right = next.first().map_or(high, |v| group[MAX_HINTS - 1].midpoint(*v));
            if right <= left || crate::budget::exhausted() {
                return unsupported(msg!("cas.integralImprecise"));
            }
            let part = numeric::quadrature(
                &|t| fun.at(t),
                left,
                right,
                quadrature::Known { features: None, hints: group },
                split,
            )?;
            sum += part;
            mass += part.abs();
            if next.is_empty() {
                if !sum.is_finite() || sum.abs() < 1e-9 * mass {
                    return unsupported(msg!("cas.integralImprecise"));
                }
                return Ok(sum);
            }
            rest = next;
            left = right;
        }
    };
    let (lo, hi) = (a.min(b), a.max(b));
    let sign = if a > b { -1.0 } else { 1.0 };
    if let Some(width) = period(f, x)
        && hi - lo >= 2.0 * width
    {
        let count = ((hi - lo) / width).floor();
        if count > 1e12 || lo + width <= lo {
            return unsupported(msg!("cas.integralImprecise"));
        }
        // Ta med siste hele periode i reststykket for å unngå et mikroskopisk panel.
        let full = count - 1.0;
        let end = (-full).mul_add(width, hi);
        return Ok(sign * integrate(lo, lo + width)?.mul_add(full, integrate(lo, end)?));
    }
    Ok(sign * integrate(lo, hi)?)
}
