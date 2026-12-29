//! Én likning: forberedelse, numerisk reservesøk og kontroll av kandidatene.

use super::*;

/// Stemmer kandidaten i likningen `f = 0`?
pub(crate) fn satisfies(f: &Node, var: &str, root: &Root) -> bool {
    let g = f.subs(var, &root.sample());
    if g == Node::Undefined {
        return false;
    }
    if g.has_symbols() || g.any(&|x| *x == Node::Const(Cn::I)) {
        return true;
    }
    vanishes(&g)
}

/// Er `f` ikke definert i kandidaten bare fordi omformingen (en antiderivert som `(12m − cos 6m + 1)/m`)
/// satte en parameter i nevneren, og går `f` mot null der? Betingelsene fra likningen slik den
/// står skrevet er allerede sjekket, så et slikt hull er hevbart og kandidaten er en løsning
/// (`m = 0` i `∫₀⁶ (sin(m x) + 2) dx = 12`). Poler og hopp godtas ikke.
fn removable_zero(f: &Node, var: &str, root: &Root) -> bool {
    if f.subs(var, &root.sample()) != Node::Undefined
        || f.any(&|x| matches!(x, Node::Func(n, _) if n == "abs"))
    {
        return false;
    }
    let Some(x0) = numeric::value(&root.sample()) else { return false };
    let Ok(fun) = Fun::new(f, var) else { return false };
    let scale = x0.abs().max(1.0);
    [1e-3, 1e-4, 1e-5].iter().all(|h| {
        let h = h * scale;
        let (a, b) = (fun.at(x0 - h), fun.at(x0 + h));
        a.is_finite() && b.is_finite() && a.abs() < 100.0 * h && b.abs() < 100.0 * h
    })
}

/// Er det konstante uttrykket null, målt mot størrelsen på leddene?
pub(super) fn vanishes(g: &Node) -> bool {
    if g.is_zero() {
        return true;
    }
    let terms: Vec<&Node> = match g {
        Node::Add(t) => t.iter().collect(),
        other => vec![other],
    };
    let mut total = 0.0;
    let mut scale: f64 = 1.0;
    for t in terms {
        let Some(v) = numeric::value(t) else { return false };
        total += v;
        scale = scale.max(v.abs());
    }
    total.abs() <= 1e-6 * scale
}

/// Poler og kanter av definisjonsmengden: nullpunktene til betingelsene.
pub(crate) fn boundaries(conditions: &[Constraint], var: &str) -> Vec<f64> {
    boundary_sets(conditions, var).into_iter().flat_map(|set| set.points).collect()
}

/// Nullpunktene til én betingelse.
struct Boundaries {
    /// Stigende. Bare de nærmest origo når `endless`.
    points: Vec<f64>,
    /// Betingelsen er streng (`≠ 0` eller `> 0`), så funksjonen kan gå mot uendelig i punktene.
    pole: bool,
    /// Det finnes flere enn søket lister opp, som regel uendelig mange (`sin x ≠ 0`).
    endless: bool,
}

fn boundary_sets(conditions: &[Constraint], var: &str) -> Vec<Boundaries> {
    let mut out = Vec::new();
    for c in conditions {
        if crate::budget::exhausted() {
            break;
        }
        if let Ok(fun) = Fun::new(c.argument(), var) {
            let (points, endless) = numeric::roots_global_counted(&|x| fun.at(x));
            let pole = !matches!(c, Constraint::NonNegative(_));
            out.push(Boundaries { points, pole, endless });
        }
    }
    out
}

/// Følger røttene en uendelig rekke poler (`x^2 = cot(x)`)? Slik er det når søket har funnet en
/// rot helt ute ved de ytterste polene som ble listet opp, eller en rot klistret til en av dem
/// (`x = ln(sin x)`). Lenger ute ligger røttene tettere inntil polene enn prøvepunktene kan se.
fn follows_poles(found: &[f64], sets: &[Boundaries]) -> bool {
    sets.iter().filter(|set| set.pole && set.endless).any(|set| {
        // To mellomrom i hver ende: ved `> 0` er annethvert utenfor definisjonsmengden.
        let p = &set.points;
        let outermost = [p.get(..3), p.len().checked_sub(3).and_then(|i| p.get(i..))];
        let glued = |x: &f64| p.iter().any(|q| (x - q).abs() <= 1e-6 * q.abs().max(1.0));
        outermost.into_iter().flatten().any(|w| found.iter().any(|x| *x >= w[0] && *x <= w[2]))
            || found.iter().any(glued)
    })
}

/// Går `f` mot null i kanten `x` av definisjonsmengden, målt mot verdiene like innenfor? En
/// liten verdi alene sier ingenting: `√(x − 1)/10^13 + 10^−14` er aldri null.
fn zero_at_edge(f: &dyn Fn(f64) -> f64, x: f64) -> bool {
    let y = f(x).abs();
    if y == 0.0 {
        return true;
    }
    let h = 1e-6 * x.abs().max(1.0);
    y <= 1e-12 && [x - h, x + h].into_iter().map(f).any(|v| v.is_finite() && y <= 1e-2 * v.abs())
}

/// Røtter akkurat på kanten av definisjonsmengden (`√x − x` i 0) gir ikke fortegnsskifte og
/// treffes bare tilfeldig av prøvepunktene. Bare ikke-strenge betingelser har slike kanter; i
/// nullpunktet til `≠ 0` eller `> 0` finnes ikke funksjonen.
pub(crate) fn add_edge_roots(
    found: &mut Vec<f64>,
    f: &dyn Fn(f64) -> f64,
    conditions: &[Constraint],
    var: &str,
    (low, high): (f64, f64),
) {
    let closed: Vec<Constraint> =
        conditions.iter().filter(|c| matches!(c, Constraint::NonNegative(_))).cloned().collect();
    for x in boundaries(&closed, var) {
        let near = |r: &f64| numeric::same_root(f, *r, x);
        let excluded = in_hole(conditions, var, x);
        if x >= low && x <= high && !excluded && zero_at_edge(f, x) && !found.iter().any(near) {
            found.push(x);
        }
    }
    found.sort_by(f64::total_cmp);
}

/// Er den numeriske roten `x` bare et hull: et punkt der en streng betingelse (`≠ 0`, `> 0`)
/// er brutt innenfor flyttallsnøyaktigheten? Et søk kan komme så nær et hull at uttrykket har en
/// verdi der, og den kan være så liten eller skifte fortegn som om det var en rot.
pub(crate) fn in_hole(conditions: &[Constraint], var: &str, x: f64) -> bool {
    // Så nøyaktig er en numerisk rot; ekte røtter nærmere en pol enn dette skilles ikke fra den.
    let d = 1e-12 * x.abs() + 1e-13;
    conditions.iter().filter(|c| !matches!(c, Constraint::NonNegative(_))).any(|c| {
        let Ok(g) = Fun::new(c.argument(), var) else { return false };
        let (left, at, right) = (g.at(x - d), g.at(x), g.at(x + d));
        if !c.admits(at) || at == 0.0 || (left < 0.0) != (right < 0.0) {
            return true;
        }
        // Et nullpunkt av partall orden (`(x² − 2)²`) skifter ikke fortegn.
        let h = 1e-6 * x.abs().max(1.0);
        let (left, right) = (g.at(x - h), g.at(x + h));
        (left < 0.0) == (right < 0.0) && at.abs() <= 1e-9 * left.abs().min(right.abs())
    })
}

/// Delene av `f` som gjør `f` til null når de selv er null: argumentet til `abs` og røtter,
/// grunntallet i en potens med positiv eksponent og faktorene i et produkt.
fn vanishing_parts(f: &Node, out: &mut Vec<Node>) {
    match f {
        Node::Mul(factors) => factors.iter().for_each(|g| vanishing_parts(g, out)),
        Node::Pow(b, e) if e.as_num().is_some_and(Signed::is_positive) => vanishing_parts(b, out),
        // En negativ potens blir aldri null.
        Node::Pow(_, e) if e.as_num().is_some_and(Signed::is_negative) => {}
        Node::Func(n, a) if matches!(n.as_str(), "abs" | "sqrt" | "cbrt") && a.len() == 1 => {
            vanishing_parts(&a[0], out);
        }
        other => out.push(other.clone()),
    }
}

/// Går `f` mot null i `x` fra sidene der den er definert? Ved et hull (`(x^2 - 2)/(x - √2)`)
/// står verdiene stille.
fn tends_to_zero(f: &dyn Fn(f64) -> f64, x: f64) -> bool {
    let size = x.abs().max(1.0);
    let sides: Vec<(f64, f64)> = [-size, size]
        .iter()
        .map(|side| (f(x + side * 1e-12).abs(), f(x + side * 1e-6).abs()))
        .filter(|(near, far)| near.is_finite() && far.is_finite())
        .collect();
    f(x).is_finite() && !sides.is_empty() && sides.iter().all(|(near, far)| *near <= 0.5 * far)
}

/// En spiss rot (`abs(cbrt(x))`) gir verken fortegnsskifte eller en verdi nær null i flyttall.
/// Den finnes som rot i en del av uttrykket, når betingelsene holder der og hele uttrykket går
/// mot null.
pub(crate) fn add_factor_roots(
    found: &mut Vec<f64>,
    f: &Node,
    whole: &dyn Fn(f64) -> f64,
    conditions: &[Constraint],
    var: &str,
    (a, b): (f64, f64),
) -> Result<()> {
    let mut parts = Vec::new();
    vanishing_parts(f, &mut parts);
    if parts.len() == 1 && parts[0] == *f {
        return Ok(());
    }
    for g in parts.iter().filter(|g| g.depends_on(var)) {
        let fun = Fun::new(g, var)?;
        for x in numeric::all_roots_in(&|x| fun.at(x), a, b)? {
            let near = |r: &f64| numeric::same_root(whole, *r, x);
            let defined = Root::approximate(x)
                .is_some_and(|root| conditions.iter().all(|c| c.holds(var, &root)));
            if !found.iter().any(near) && defined && tends_to_zero(whole, x) {
                found.push(x);
            }
        }
    }
    found.sort_by(f64::total_cmp);
    Ok(())
}

/// Røttene til `f` på hele tallinja, med tette prøver ved poler og kanter. Det andre resultatet
/// er sant når det finnes flere enn søket kan liste opp.
pub(super) fn global_roots(
    f: &dyn Fn(f64) -> f64,
    conditions: &[Constraint],
    var: &str,
) -> (Vec<f64>, bool) {
    let sets = boundary_sets(conditions, var);
    let special: Vec<f64> = sets.iter().flat_map(|set| set.points.iter().copied()).collect();
    let (found, truncated) = numeric::roots_global_around(f, &special);
    let endless = truncated || follows_poles(&found, &sets);
    (found, endless)
}

/// Søk etter løsninger numerisk når de symbolske metodene ikke strekker til.
///
/// Søket gir bare svar det kan stå for: finner det ingenting, flere røtter enn grensen, eller
/// tegn til røtter utenfor søkeområdet, meldes likningen som uløst.
pub(super) fn search(f: &Node, var: &str, conditions: &[Constraint]) -> Result<Roots> {
    // Trappefunksjoner har hele intervaller av løsninger, som et søk ikke finner.
    if numeric::has_steps(f) || wild_oscillation(f, var) || f.symbols().iter().any(|s| s != var) {
        return Err(CasError::CannotSolve);
    }
    let fun = Fun::new(f, var).map_err(|_| CasError::CannotSolve)?;
    let at = |x: f64| fun.at(x);
    let (found, endless) = global_roots(&at, conditions, var);
    if endless {
        return unsupported(msg!("cas.veryManySolutions"));
    }
    let (Some(first), Some(last)) = (found.first(), found.last()) else {
        return Err(CasError::CannotSolve);
    };
    // Med trigonometriske ledd og røtter langt ute fortsetter det som regel i det uendelige,
    // og der er prøvepunktene for spredte.
    if numeric::has_trig(f, var) && first.abs().max(last.abs()) > 40.0 {
        return Err(CasError::CannotSolve);
    }
    if numeric::changes_far_out(&at, *first, -1.0) || numeric::changes_far_out(&at, *last, 1.0) {
        return Err(CasError::CannotSolve);
    }
    let roots = found.into_iter().filter_map(|v| match nsolve::simple_fraction(f, var, v) {
        Some(exact) => Some(Root::exact(exact)),
        None => Root::approximate(v),
    });
    // Også røtter som viser seg å være eksakte brøker: lista er ikke bevist fullstendig (E20a).
    crate::budget::mark_searched();
    Ok(Roots::of(roots.collect()))
}

/// Er alle forekomster av `var` inne i trigonometriske funksjoner med lineært argument?
pub(super) fn periodic_in(f: &Node, var: &str) -> bool {
    match f {
        Node::Sym(s) => s != var,
        Node::Func(name, args) if funcs::is_trig(name) && args.len() == 1 => {
            calculus::differentiate(&args[0], var)
                .and_then(|d| simplify(&d))
                .is_ok_and(|d| !d.depends_on(var))
        }
        _ => f.children().iter().all(|c| periodic_in(c, var)),
    }
}

/// Trigonometriske funksjoner med ikke-lineært argument kan svinge vilkårlig tett.
pub(super) fn wild_oscillation(f: &Node, var: &str) -> bool {
    f.any(&|x| {
        matches!(x, Node::Func(name, _) if funcs::is_trig(name))
            && x.depends_on(var)
            && !periodic_in(x, var)
    })
}

/// Alt som skal til for å etterprøve en kandidat.
pub(crate) struct Test<'a> {
    pub(crate) conditions: &'a [Constraint],
    /// Betingelser som bare gjelder parametrene, f.eks. `a > 0` fra `ln(a)`.
    pub(crate) guards: &'a [Constraint],
    pub(crate) f: &'a Node,
    pub(crate) var: &'a str,
}

pub(super) const PARAMETER_VALUES: [f64; 14] =
    [-11.3, -3.7, -1.9, -0.8, -0.3, -0.05, 0.07, 0.4, 0.9, 1.6, 2.8, 5.5, 13.0, 40.0];

impl Test<'_> {
    pub(super) fn passes(&self, root: &Root) -> bool {
        self.conditions.iter().all(|c| c.holds(self.var, root))
            && (!root.check
                || satisfies(self.f, self.var, root)
                || removable_zero(self.f, self.var, root))
    }

    /// `None` når svaret avhenger av verdien til en parameter.
    pub(crate) fn verdict(&self, root: &Root) -> Option<bool> {
        let mut parameters = self.f.symbols();
        parameters.extend(root.sample().symbols());
        parameters.remove(self.var);
        if parameters.is_empty() || (self.conditions.is_empty() && !root.check) {
            return Some(self.passes(root));
        }
        if !self.passes(root) {
            return Some(false);
        }
        let (mut yes, mut no) = (false, false);
        for round in 0..PARAMETER_VALUES.len() * 2 {
            let mut f = self.f.clone();
            let mut value = root.sample();
            let mut conditions = self.conditions.to_vec();
            let mut guards = self.guards.to_vec();
            for (k, p) in parameters.iter().enumerate() {
                let i = (round * (2 * k + 1) + 5 * k + round / PARAMETER_VALUES.len())
                    % PARAMETER_VALUES.len();
                let v = node::num(BigRational::from_float(PARAMETER_VALUES[i])?);
                f = f.subs(p, &v);
                value = value.subs(p, &v);
                for c in conditions.iter_mut().chain(guards.iter_mut()) {
                    *c = c.subs(p, &v);
                }
            }
            let sampled = Root { value, param: None, ..root.clone() };
            if numeric::value(&sampled.value).is_none()
                || !guards.iter().all(|c| c.holds(self.var, &sampled))
            {
                continue;
            }
            let test = Test { conditions: &conditions, guards: &[], f: &f, var: self.var };
            if test.passes(&sampled) { yes = true } else { no = true }
        }
        match (yes, no) {
            (true, false) => Some(true),
            (false, true) => Some(false),
            _ => None,
        }
    }
}

/// Hvilke heltall `k` en periodisk familie gjelder for: `k ≥ low`, `k ≤ high` og unntatt `except`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct KLimits {
    pub low: Option<i64>,
    pub high: Option<i64>,
    pub except: Vec<i64>,
}

impl KLimits {
    /// Grensene som betingelser på parameteren `k`.
    pub(crate) fn constraints(&self, k: &Node) -> Vec<Constraint> {
        let mut out = Vec::new();
        if let Some(l) = self.low {
            out.push(Constraint::NonNegative(node::sub(k.clone(), node::n(l))));
        }
        if let Some(h) = self.high {
            out.push(Constraint::NonNegative(node::sub(node::n(h), k.clone())));
        }
        for e in &self.except {
            out.push(Constraint::NonZero(node::sub(k.clone(), node::n(*e))));
        }
        out
    }
}

/// Hvor langt fra `center` parameteren prøves når grensene på den skal finnes.
const LIMIT_REACH: i64 = 60;

/// Så mange enkeltmedlemmer kan mangle i en familie og skrives som `k ≠ …`.
const MAX_EXCEPTIONS: usize = 3;

/// Mønsteret i `verdicts` (sammenhengende `k`, prøvd rundt `center`): alle, en halvlinje eller et
/// intervall, med noen få unntak. En kant må ligge et stykke fra enden av det prøvde.
fn limits_of(verdicts: &[(i64, bool)], center: i64) -> Option<KLimits> {
    let (from, to) = (verdicts.first()?.0, verdicts.last()?.0);
    let first = verdicts.iter().find(|(_, ok)| *ok)?.0;
    let last = verdicts.iter().rfind(|(_, ok)| *ok)?.0;
    let limits = KLimits {
        low: (first > from).then_some(first),
        high: (last < to).then_some(last),
        except: verdicts
            .iter()
            .filter(|(k, ok)| !ok && (first..=last).contains(k))
            .map(|(k, _)| *k)
            .collect(),
    };
    let near = |k: &i64| (k - center).abs() <= LIMIT_REACH - 10;
    let found = limits.low.iter().chain(&limits.high).chain(&limits.except).all(near);
    (found && limits.except.len() <= MAX_EXCEPTIONS).then_some(limits)
}

/// Grensene på heltallsparameteren til `root` slik at medlemmene finnes ([`Root::exists`]) og
/// oppfyller `test`: en nedre eller øvre grense (`x ≥ 0` gir `k ≥ 0`), og noen få unntak
/// (`m ≠ 0` gir `k ≠ 0`). Vilkårene `root` har fra før, er med i svaret, så det erstatter dem.
/// Medlemmene prøves rundt `center`; `x(k)` er lineær i `k`, så en grense gir en halvlinje.
/// `None` når mønsteret er noe annet (periodiske betingelser, ingen medlemmer, grensen langt unna).
pub(crate) fn family_limits(root: &Root, test: &Test<'_>, center: i64) -> Option<KLimits> {
    let own: Vec<(i64, bool)> = (-LIMIT_REACH..=LIMIT_REACH).map(|k| (k, root.exists(k))).collect();
    let own = limits_of(&own, 0)?;
    // Der familien ikke har medlemmer rundt `center`, avgjør de nærmeste som finnes.
    let center = own.low.map_or(center, |k| center.max(k));
    let center = own.high.map_or(center, |k| center.min(k));
    let (lo, hi) = (center - LIMIT_REACH, center + LIMIT_REACH);
    let from = own.low.map_or(lo, |k| k.max(lo));
    let to = own.high.map_or(hi, |k| k.min(hi));
    let verdicts: Vec<(i64, bool)> = (from..=to)
        .filter(|k| !own.except.contains(k))
        .map(|k| (k, root.member(k)))
        .filter(|(_, member)| within_range(&member.value))
        .map(|(k, member)| Some((k, test.verdict(&member)?)))
        .collect::<Option<_>>()?;
    let outer = limits_of(&verdicts, center)?;
    let (low, high) = (outer.low.or(own.low), outer.high.or(own.high));
    let mut except = outer.except;
    except.extend(
        own.except.iter().filter(|k| low.is_none_or(|l| **k > l) && high.is_none_or(|h| **k < h)),
    );
    except.sort_unstable();
    Some(KLimits { low, high, except })
}

/// Kan verdien prøves med flyttall? `e^(720)` og `e^(-800)` er for store og for små.
fn within_range(value: &Node) -> bool {
    numeric::raw_value(value)
        .is_none_or(|v| v.is_finite() && (v != 0.0 || simplify::is_zero(value)))
}

/// Blir verdiene av `x(k)` på den samme siden av `edge` for alle `k` lenger ute enn `from`? Prøvd
/// på noen store `k`: verdiene må gå bort fra `edge` eller ha nådd en grenseverdi. Verdier som ikke
/// finnes (`ln(πk)` for `k ≤ 0`), teller ikke.
pub(crate) fn stays_beside(x: &Fun, from: f64, edge: f64) -> bool {
    let at = [1.0, 10.0, 1e3, 1e6, 1e9].map(|scale| x.at(from * scale));
    if at.iter().all(|v| v.is_nan()) {
        return true;
    }
    // `e^(πk)` går mot 0 uten å nå den: verdiene blir for små for flyttall, ikke lik kanten.
    let vanished = |v: f64| edge == 0.0 && v == 0.0;
    let above = at.iter().find(|v| !vanished(**v)).is_none_or(|v| *v > edge);
    let beside = at.iter().all(|v| vanished(*v) || if above { *v > edge } else { *v < edge });
    let away = at.windows(2).all(|w| if above { w[1] >= w[0] } else { w[1] <= w[0] });
    beside && (away || (at[4] - at[3]).abs() <= 1e-6 * (1.0 + at[4].abs()))
}

/// Behold kandidatene som ligger i definisjonsmengden og oppfyller likningen. Gir `None` når
/// det ikke kan avgjøres, f.eks. når bare noen medlemmer av en periodisk familie gjør det.
pub(super) fn admissible(list: Vec<Root>, test: &Test<'_>) -> Option<Vec<Root>> {
    let mut out = Vec::new();
    for root in list {
        if root.value == Node::Undefined {
            continue;
        }
        if root.param.is_some() {
            let must_check: Vec<&Node> = test
                .conditions
                .iter()
                .map(Constraint::argument)
                .chain(root.check.then_some(test.f))
                .collect();
            // Et endelig utvalg av familien sier bare noe når betingelsene er periodiske og
            // medlemmene ligger med fast avstand. Ellers må betingelsene vise seg som en grense på
            // parameteren (`k ≥ 0`, `k ≠ 0`); `√(π/6 + 2πk)` finnes bare for `k ≥ 0`.
            if !must_check.iter().all(|g| periodic_in(g, test.var)) || root.step().is_none() {
                let limits = family_limits(&root, test, 0)?;
                let mut root = root;
                root.conditions.extend(limits.constraints(&node::sym(root.param.as_deref()?)));
                out.push(root);
                continue;
            }
        }
        let wide = root.param.is_some() && (root.check || !test.conditions.is_empty());
        let results: Vec<bool> = root
            .samples(if wide { 60 } else { 2 })
            .iter()
            .map(|r| test.verdict(r))
            .collect::<Option<_>>()?;
        if results.iter().all(|ok| *ok) {
            out.push(root);
        } else if results.iter().any(|ok| *ok) {
            out.extend(residue_classes(&root, test)?);
        }
    }
    Some(out)
}

/// En periodisk familie der bare noen medlemmer passer (`π/2 + kπ` i `cos(x)/(1 + sin(x)) = 0`):
/// delt i restklasser `k = m·j + r` for den minste `m` der hver klasse passer helt eller ikke i det
/// hele tatt, beholdes klassene som passer (`π/2 + 2jπ`, E33). `None` når ingen `m ≤ 4` deler den.
fn residue_classes(root: &Root, test: &Test<'_>) -> Option<Vec<Root>> {
    let p = root.param.as_deref()?;
    for m in 2..=4i64 {
        let mut kept = Vec::new();
        let mut uniform = true;
        for r in 0..m {
            let step = node::add(vec![node::mul(vec![node::n(m), node::sym(p)]), node::n(r)]);
            let value = simplify::expand(&root.value.subs(p, &step)).ok()?;
            let class = Root { value, ..root.clone() };
            let results: Vec<bool> =
                class.samples(30).iter().map(|r| test.verdict(r)).collect::<Option<_>>()?;
            if results.iter().all(|ok| *ok) {
                kept.push(class);
            } else if results.iter().any(|ok| *ok) {
                uniform = false;
                break;
            }
        }
        if uniform {
            return Some(kept);
        }
    }
    None
}

/// Har inndata konstante deler uten reell verdi, som `√(ln ½)`? Forenklingen kan ellers
/// regne seg tilbake til reelle tall og skjule det.
pub(crate) fn has_unreal_constant(expr: &Expr) -> bool {
    let constant = !matches!(expr, Expr::Equation { .. } | Expr::Relation { .. } | Expr::List(_))
        && expr.free_symbols().is_empty();
    if constant && eval_f64(expr, &EmptyEnv).is_ok_and(f64::is_nan) {
        return true;
    }
    expr.children().iter().any(|c| has_unreal_constant(c))
}

/// Er `var` bare brukt i summer, produkter og heltallspotenser?
pub(super) fn rational_in(f: &Node, var: &str) -> bool {
    match f {
        _ if !f.depends_on(var) => true,
        Node::Sym(_) => true,
        Node::Add(a) | Node::Mul(a) => a.iter().all(|c| rational_in(c, var)),
        Node::Pow(b, e) => e.as_num().is_some_and(BigRational::is_integer) && rational_in(b, var),
        _ => false,
    }
}

/// Har uttrykket en verdi som ikke er et reelt tall?
pub(crate) fn is_unreal(value: &Node) -> bool {
    if value.any(&|x| *x == Node::Const(Cn::I)) {
        return true;
    }
    !value.has_symbols() && numeric::raw_value(value).is_some_and(f64::is_nan)
}

pub(super) fn complex_input<T>() -> Result<T> {
    unsupported(msg!("cas.nonReal"))
}

/// En potens med bokstaver i eksponenten forutsetter positivt grunntall, også når den ukjente
/// står der: `x^n = a` gir bare den positive løsningen.
pub(super) fn positive_bases(f: &Node, var: &str, out: &mut Vec<Constraint>) {
    if let Node::Pow(b, e) = f
        && b.depends_on(var)
        && !e.depends_on(var)
        && e.has_symbols()
    {
        out.push(Constraint::Positive((**b).clone()));
    }
    for c in f.children() {
        positive_bases(c, var, out);
    }
}

/// Alt om en likning før kandidatene er kontrollert.
pub(super) struct Prepared {
    pub(super) f: Node,
    /// Navnene som står i likningen, og den ukjente.
    pub(super) taken: BTreeSet<String>,
    pub(super) conditions: Vec<Constraint>,
    pub(super) guards: Vec<Constraint>,
}

impl Prepared {
    pub(super) fn new(expr: &Expr, var: &str, domain: Domain) -> Result<Self> {
        let f = convert::difference(expr)?;
        if domain == Domain::Real
            && (f.any(&|x| *x == Node::Const(Cn::I)) || has_unreal_constant(expr))
        {
            return complex_input();
        }
        if domain == Domain::Complex && !rational_in(&f, var) {
            return unsupported(msg!("cas.complexPolynomials"));
        }
        let mut conditions = Vec::new();
        constraint::as_written(expr, var, &mut conditions);
        if domain == Domain::Real {
            positive_bases(&f, var, &mut conditions);
        }
        let mut guards = Vec::new();
        for p in expr.free_symbols().iter().filter(|p| *p != var) {
            constraint::as_written(expr, p, &mut guards);
        }
        guards.retain(|c| !c.argument().depends_on(var));
        let mut taken = expr.free_symbols();
        taken.insert(var.to_owned());
        Ok(Prepared { f, taken, conditions, guards })
    }

    pub(super) fn test<'a>(&'a self, var: &'a str) -> Test<'a> {
        Test { conditions: &self.conditions, guards: &self.guards, f: &self.f, var }
    }

    /// Identiteter som `sin² x + cos² x = 1` gjelder overalt hvor de er definert.
    pub(super) fn is_identity(&self, var: &str) -> bool {
        self.f.depends_on(var) && simplify::is_zero(&self.f)
    }

    /// Mulige løsninger, og om de måtte søkes numerisk.
    pub(super) fn candidates(&self, var: &str, domain: Domain) -> Result<(Roots, bool)> {
        let prepared = double_angles(&tangent_as_ratio(&prepare(&self.f, var)));
        let found = zeros(&prepared, var, domain, 0).or_else(|e| {
            // `2 sin(x) cos(x) = 1/2` går via `sin(2x)` (L2-C-4).
            let halved = half_angle_products(&prepared);
            if halved == prepared || !matches!(e, CasError::CannotSolve) {
                return Err(e);
            }
            zeros(&halved, var, domain, 0).map_err(|_| e)
        });
        match found {
            Ok(mut r) => {
                name_parameter(&mut r, &self.taken);
                Ok((r, false))
            }
            // Et numerisk søk finner bare reelle røtter.
            Err(CasError::CannotSolve | CasError::TooLarge)
                if domain == Domain::Real && !crate::budget::exhausted() =>
            {
                Ok((search(&self.f, var, &self.conditions)?, true))
            }
            Err(other) => Err(other),
        }
    }
}

/// Løs likningen `expr` (eller `expr = 0`) med hensyn på `var`. Med parametre gis bare svar som
/// gjelder uansett verdiene (bortsett fra enkeltverdier); se [`conditional`] for resten.
pub(crate) fn equation(expr: &Expr, var: &str, domain: Domain) -> Result<Roots> {
    let p = Prepared::new(expr, var, domain)?;
    if p.is_identity(var) {
        return Ok(Roots { list: Vec::new(), all: true });
    }
    let (mut roots, searched) = p.candidates(var, domain)?;
    // Betingelsene fra omformingene er brukt opp; `admissible` legger til grenser på parameteren.
    for root in &mut roots.list {
        root.conditions.clear();
        root.ascend()?;
    }
    let test = p.test(var);
    let parameters = p.f.symbols().iter().any(|s| s != var);
    let failed = || if parameters { undecided() } else { CasError::CannotSolve };
    roots.list = match admissible(roots.list, &test) {
        Some(list) => list,
        None if !searched && !parameters => {
            admissible(search(&p.f, var, &p.conditions)?.list, &test).ok_or_else(failed)?
        }
        None => return Err(failed()),
    };
    if domain == Domain::Real && !parameters && (searched || roots.list.is_empty()) {
        edge::supplement(&mut roots.list, &p.f, var, &p.conditions, SEARCHED);
    }
    finish(roots, domain)
}

/// Som [`equation`], for løsningene mellom `low` og `high`: periodiske familier deles i
/// medlemmene der, så betingelser som bare noen av dem oppfyller, kan prøves for hvert
/// (`cos(x)/(1 + sin(x)) = 0` har `π/2`, men ikke `3π/2`, L2-C-4). Medlemmer like utenfor
/// grensene er med; kalleren sorterer dem bort.
pub(crate) fn equation_between(expr: &Expr, var: &str, low: f64, high: f64) -> Result<Roots> {
    const MAX_MEMBERS: i64 = 1_000;
    let p = Prepared::new(expr, var, Domain::Real)?;
    if p.is_identity(var) || p.f.symbols().iter().any(|s| s != var) {
        return Err(CasError::CannotSolve);
    }
    let (roots, searched) = p.candidates(var, Domain::Real)?;
    if searched {
        return Err(CasError::CannotSolve);
    }
    let mut list = Vec::new();
    for mut root in roots.list {
        root.conditions.clear();
        if root.param.is_none() {
            list.push(root);
            continue;
        }
        let at = |k: i64| numeric::value(&root.member(k).value);
        let (Some(o), Some(one), Some(two)) = (at(0), at(1), at(2)) else {
            return Err(CasError::CannotSolve);
        };
        let period = one - o;
        // Bare familier med fast avstand (`a + k·p`) kan telles.
        if period == 0.0
            || !period.is_finite()
            || ((two - one) - period).abs() > 1e-9 * period.abs()
        {
            return Err(CasError::CannotSolve);
        }
        let (x, y) = ((low - o) / period, (high - o) / period);
        let (first, last) = (x.min(y).floor() - 1.0, x.max(y).ceil() + 1.0);
        if !(last - first).is_finite() || last - first > MAX_MEMBERS as f64 {
            return Err(CasError::CannotSolve);
        }
        list.extend((first as i64..=last as i64).map(|k| root.member(k)));
    }
    let list = admissible(list, &p.test(var)).ok_or(CasError::CannotSolve)?;
    finish(Roots::of(list), Domain::Real)
}

/// Fjern løsninger en familie alt har: `x = π/2 + k·π` er med i `x = k·π/2`, og `x = 0` i `x = k·π`.
fn drop_contained(list: &mut Vec<Root>) {
    let mut i = 0;
    while i < list.len() {
        if list.iter().enumerate().any(|(j, family)| j != i && family.contains(&list[i])) {
            list.remove(i);
        } else {
            i += 1;
        }
    }
}

pub(super) fn finish(mut roots: Roots, domain: Domain) -> Result<Roots> {
    if domain == Domain::Real && roots.list.iter().any(|r| is_unreal(&r.sample())) {
        return Err(CasError::CannotSolve);
    }
    sort_roots(&mut roots.list);
    drop_contained(&mut roots.list);
    Ok(roots)
}
