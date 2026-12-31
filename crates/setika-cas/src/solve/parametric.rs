//! Likninger med parametre og antakelser: løsninger med betingelser.

use super::*;
use crate::decimal;

/// Betingelsene roten gjelder under, forenklet. `None` når den aldri gjelder.
pub(super) fn root_conditions(
    root: &Root,
    p: &Prepared,
    var: &str,
    assumptions: &Assumptions,
) -> Result<Option<Vec<Constraint>>> {
    let mut raw = root.conditions.clone();
    raw.extend(p.conditions.iter().map(|c| c.subs(var, &root.value)));
    raw.extend(p.guards.iter().cloned());
    for (name, sign) in assumptions.iter() {
        if name == var {
            raw.push(assumption_constraint(sign, root.value.clone()));
        }
    }
    let mut sources = vec![&root.value];
    sources.extend(&root.inputs);
    for source in sources {
        constraint::domain(source, &mut raw)?;
    }
    let mut reduced = Vec::new();
    let mut i = 0;
    while i < raw.len() {
        if raw.len() > 60 {
            return Err(CasError::TooLarge);
        }
        if *raw[i].argument() == Node::Undefined {
            return Ok(None);
        }
        // Betingelsens egne ledd må også være definert.
        let mut inner = Vec::new();
        constraint::domain(raw[i].argument(), &mut inner)?;
        for c in inner {
            if !raw.contains(&c) {
                raw.push(c);
            }
        }
        if !condition::reduce(&raw[i], assumptions, &mut reduced)? {
            return Ok(None);
        }
        i += 1;
    }
    let Some(reduced) = condition::settle(reduced) else { return Ok(None) };
    // En betingelse som inneholder den ukjente eller heltallsparameteren, kan ikke vises.
    let loose = reduced.iter().any(|c| {
        c.argument().depends_on(var)
            || root.param.as_ref().is_some_and(|n| c.argument().depends_on(n))
    });
    if loose {
        return Err(CasError::CannotSolve);
    }
    Ok(Some(reduced))
}

pub(super) fn assumption_constraint(sign: Sign, value: Node) -> Constraint {
    match sign {
        Sign::Positive => Constraint::Positive(value),
        Sign::NonNegative => Constraint::NonNegative(value),
        Sign::Negative => Constraint::Positive(node::neg(value)),
        Sign::NonPositive => Constraint::NonNegative(node::neg(value)),
        Sign::NonZero => Constraint::NonZero(value),
    }
}

/// Antall stikkprøver av parametrene når betingelsene kontrolleres.
pub(super) const SAMPLES: u64 = 160;

/// Parameterverdiene i stikkprøve `round`, i samsvar med antakelsene.
pub(super) fn sample_values(
    parameters: &[String],
    assumptions: &Assumptions,
    round: u64,
) -> Option<Vec<(String, Node)>> {
    parameters
        .iter()
        .enumerate()
        .map(|(k, name)| {
            let mut z = (round * 31 + k as u64 + 1).wrapping_mul(0x9E37_79B9_7F4A_7C15);
            z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
            let mut v = PARAMETER_VALUES[((z >> 32) % PARAMETER_VALUES.len() as u64) as usize];
            for (other, sign) in assumptions.iter() {
                if other == name {
                    v = match sign {
                        Sign::Positive | Sign::NonNegative => v.abs(),
                        Sign::Negative | Sign::NonPositive => -v.abs(),
                        Sign::NonZero => v,
                    };
                }
            }
            Some((name.clone(), node::ratio((v * 100.0).round() as i64, 100)))
        })
        .collect()
}

/// En eksponent nær null i `w^n = c` gir `c^(1/n)` så store eller små at flyttall ikke kan
/// etterprøve dem; slike stikkprøver flyttes ut fra null (fortegnet beholdes).
pub(super) fn tame_exponent(f: &Node, var: &str, name: &str, v: &mut Node) {
    let exponent = f.any(&|x| {
        matches!(x, Node::Pow(b, e) if b.depends_on(var) && e.depends_on(name) && !e.depends_on(var))
    });
    if exponent
        && let Some(r) = v.as_num()
        && r.abs() < BigRational::from_integer(1.into())
    {
        let step = BigRational::new(7.into(), 5.into());
        *v = node::num(if r.is_negative() { r - step } else { r + step });
    }
}

/// Stemmer betingelsene med det som skjer når parametrene får tallverdier? I hver stikkprøve må
/// betingelsene holde nøyaktig når roten faktisk løser likningen.
pub(super) fn confirmed(
    root: &Root,
    claimed: Option<&[Constraint]>,
    p: &Prepared,
    var: &str,
    parameters: &[String],
    assumptions: &Assumptions,
) -> bool {
    for round in 0..SAMPLES {
        if crate::budget::charge(2_000) {
            return false;
        }
        let Some(mut values) = sample_values(parameters, assumptions, round) else { return false };
        for (name, v) in &mut values {
            tame_exponent(&p.f, var, name, v);
        }
        let distinct =
            (1..values.len()).all(|i| values[..i].iter().all(|(_, v)| *v != values[i].1));
        let at = |n: &Node| values.iter().fold(n.clone(), |acc, (s, v)| acc.subs(s, v));
        let all = |list: &[Constraint]| -> Vec<Constraint> {
            list.iter()
                .map(|c| values.iter().fold(c.clone(), |acc, (s, v)| acc.subs(s, v)))
                .collect()
        };
        let f = at(&p.f);
        let conditions = all(&p.conditions);
        let guards = all(&p.guards);
        let claims = claimed.map(all);
        let test = Test { conditions: &conditions, guards: &[], f: &f, var };
        let sampled = Root { value: at(&root.value), check: true, ..root.clone() };
        for member in sampled.samples(2) {
            let real = member.value != Node::Undefined
                && !is_unreal(&member.value)
                && numeric::value(&member.value).is_some();
            let holds = real
                && guards.iter().all(|c| c.holds(var, &member))
                && test.passes(&member)
                && assumptions.iter().filter(|(n, _)| *n == var).all(|(_, sign)| {
                    assumption_constraint(sign, node::sym(var)).holds(var, &member)
                });
            let said = claims.as_ref().is_some_and(|list| {
                list.iter().all(|c| *c.argument() != Node::Undefined && c.holds(var, &member))
            });
            // En påstand må alltid holde. At roten også kan gjelde utenfor betingelsene, godtas
            // bare i enkeltpunkter der to parametre er like (`a^1 = b` for negativ `a = b`).
            if said && !holds || holds && !said && distinct {
                return false;
            }
        }
    }
    true
}

pub(super) enum Conditional {
    Solved(Roots),
    /// Definisjonsmengden kan ikke skrives som ulikheter (ukjente funksjoner o.l.).
    Unexpressible,
    /// Betingelsene besto ikke kontrollen, eller kunne ikke vises.
    Doubtful,
}

/// Løsningene av en likning med parametre, hver med betingelsene den gjelder under.
pub(super) fn conditional(
    expr: &Expr,
    p: &Prepared,
    var: &str,
    assumptions: &Assumptions,
) -> Result<Conditional> {
    let everything = |roots: Roots| {
        if assumptions.is_empty() { Conditional::Solved(roots) } else { Conditional::Unexpressible }
    };
    if p.is_identity(var) {
        return Ok(everything(Roots { list: Vec::new(), all: true }));
    }
    let (roots, searched) = p.candidates(var, Domain::Real)?;
    if searched {
        return Ok(Conditional::Doubtful);
    }
    if roots.all {
        return Ok(everything(roots));
    }
    let parameters = parameters_of(expr, var);
    let mut out = Vec::new();
    for mut root in roots.list {
        if root.value == Node::Undefined {
            continue;
        }
        if is_unreal(&root.sample()) {
            return Ok(Conditional::Doubtful);
        }
        let claimed = match root_conditions(&root, p, var, assumptions) {
            Ok(c) => c,
            Err(CasError::TooLarge) => return Err(CasError::TooLarge),
            Err(CasError::Unsupported(_)) => return Ok(Conditional::Unexpressible),
            Err(_) => return Ok(Conditional::Doubtful),
        };
        if !confirmed(&root, claimed.as_deref(), p, var, &parameters, assumptions) {
            return Ok(Conditional::Doubtful);
        }
        if let Some(conditions) = claimed {
            root.conditions = conditions;
            out.push(root);
        }
    }
    Ok(Conditional::Solved(finish(Roots::of(out), Domain::Real)?))
}

pub(super) fn parameters_of(expr: &Expr, var: &str) -> Vec<String> {
    let mut all = expr.free_symbols();
    all.remove(var);
    all.into_iter().collect()
}

/// Løs en likning med parametre. Når betingelsene ikke kan stilles opp, gis bare svar uten
/// betingelser, og var det tvil, må de holde i alle stikkprøvene.
pub(super) fn with_parameters(expr: &Expr, var: &str, assumptions: &Assumptions) -> Result<Roots> {
    let p = Prepared::new(expr, var, Domain::Real)?;
    let doubtful = match conditional(expr, &p, var, assumptions)? {
        Conditional::Solved(roots) => return Ok(roots),
        Conditional::Unexpressible => false,
        Conditional::Doubtful => true,
    };
    let roots = equation(expr, var, Domain::Real)?;
    let parameters = parameters_of(expr, var);
    let on_unknown = assumptions.iter().any(|(name, _)| name == var);
    if on_unknown
        || (doubtful
            && !roots
                .list
                .iter()
                .all(|r| confirmed(r, Some(&[]), &p, var, &parameters, assumptions)))
    {
        return Err(undecided());
    }
    Ok(roots)
}

/// Røttene av en likning med parametre der den ukjente er kompleks (`KLøs`), hver med vilkårene
/// `… ≠ 0` den gjelder under: en nevner som ikke må bli null i roten (`x/(x - a) = 0` gir
/// `x = 0 når a ≠ 0`), og det roten deler på (`x = b/a når a ≠ 0`). Fortegnsvilkår (`a ≥ 0`
/// fra en rot) gjelder ikke for komplekse tall og tas ikke med. En rot som aldri gjelder, faller
/// bort.
fn complex_with_parameters(expr: &Expr, var: &str) -> Result<Roots> {
    let p = Prepared::new(expr, var, Domain::Complex)?;
    let mut roots = equation(expr, var, Domain::Complex)?;
    let none = Assumptions::new();
    let mut kept = Vec::with_capacity(roots.list.len());
    for mut root in std::mem::take(&mut roots.list) {
        let mut raw = root.conditions.clone();
        raw.extend(p.conditions.iter().map(|c| c.subs(var, &root.value)));
        raw.extend(p.guards.iter().cloned());
        let mut sources = vec![&root.value];
        sources.extend(&root.inputs);
        for source in sources {
            constraint::domain(source, &mut raw)?;
        }
        let mut reduced = Vec::new();
        let mut holds = true;
        for c in raw.iter().filter(|c| matches!(c, Constraint::NonZero(_))) {
            holds &= condition::reduce(c, &none, &mut reduced)?;
        }
        let reduced = condition::tidy(reduced);
        let shown = reduced.iter().all(|c| {
            !c.argument().depends_on(var)
                && root.param.as_ref().is_none_or(|n| !c.argument().depends_on(n))
        });
        if !shown {
            return Err(undecided());
        }
        if holds {
            root.conditions = reduced;
            kept.push(root);
        }
    }
    roots.list = kept;
    Ok(roots)
}

pub(super) fn undecided() -> CasError {
    CasError::Unsupported(msg!("cas.parameterDependent"))
}

/// Behold løsningene uten parametre som oppfyller antakelsene om den ukjente.
pub(super) fn assumed(mut roots: Roots, var: &str, assumptions: &Assumptions) -> Result<Roots> {
    for (name, sign) in assumptions.iter() {
        if name != var {
            continue;
        }
        // «Alle tall» snevres inn i `everywhere`.
        if roots.all {
            continue;
        }
        if roots.list.iter().any(|r| r.param.is_some()) {
            return unsupported(msg!("cas.assumptionInfinite"));
        }
        let wanted = assumption_constraint(sign, node::sym(var));
        roots.list.retain(|r| wanted.holds(var, r));
    }
    Ok(roots)
}

/// `|u|` skrevet som `u` eller `−u` der antakelsene gir fortegnet til `u` (`|k|` er `k` når
/// `k > 0`; #97).
fn without_known_abs(n: &Node, assumptions: &Assumptions) -> Node {
    let n = n.map(&mut |c| without_known_abs(c, assumptions));
    match &n {
        Node::Func(name, args) if name == "abs" && args.len() == 1 => {
            let u = &args[0];
            if sign::nonneg(u, assumptions) {
                u.clone()
            } else if sign::nonpos(u, assumptions) {
                node::neg(u.clone())
            } else {
                n
            }
        }
        _ => n,
    }
}

pub(crate) fn single(
    expr: &Expr,
    var: &str,
    domain: Domain,
    assumptions: &Assumptions,
) -> Result<Vec<Solution>> {
    if !assumptions.is_empty() {
        if domain == Domain::Complex {
            return unsupported(msg!("cas.complexAssumptions"));
        }
        let mut symbols = expr.free_symbols();
        symbols.insert(var.to_owned());
        assumptions.check(&symbols)?;
        // Med bokstaver i eksponenten forutsettes positivt grunntall; en negativ ukjent kunne da
        // gitt «ingen løsning» for en likning som har en.
        if assumptions
            .iter()
            .any(|(n, s)| n == var && matches!(s, Sign::Negative | Sign::NonPositive))
            && symbolic_power(expr, var)
        {
            return unsupported(msg!("cas.assumptionExponent"));
        }
    }
    let parameters = expr.free_symbols().iter().any(|s| s != var);
    let roots = if parameters && domain == Domain::Real {
        with_parameters(expr, var, assumptions)?
    } else if parameters {
        complex_with_parameters(expr, var)?
    } else {
        assumed(equation(expr, var, domain)?, var, assumptions)?
    };
    let mut roots = roots;
    if parameters && !assumptions.is_empty() {
        for r in &mut roots.list {
            r.value = simplify(&without_known_abs(&r.value, assumptions))?;
        }
    }
    if roots.all {
        // Også med parametre (`1/(x - a)`) står unntakene i svaret (F2).
        return everywhere(expr, var, domain, assumptions);
    }
    if roots.list.is_empty() && symbolic_power(expr, var) {
        return unsupported(msg!("cas.positiveBase"));
    }
    let identity = if parameters {
        identity_cases(expr, var, &roots.list, domain, assumptions)?
    } else {
        Vec::new()
    };
    let mut out = roots
        .list
        .iter()
        .map(|r| {
            Ok(Solution::Values {
                values: vec![(
                    var.to_owned(),
                    if !r.exact
                        && let Some(v) = numeric::value(&r.value)
                    {
                        decimal::decimal_expr(v, 17)?
                    } else {
                        r.to_expr()?
                    },
                )],
                exact: r.exact,
                conditions: condition::relations(&r.conditions)?,
            })
        })
        .collect::<Result<Vec<_>>>()?;
    out.extend(identity);
    Ok(out)
}

/// Tilfellene der likningen er oppfylt for alle verdier av den ukjente (`a x² + b x = 0` med
/// `a = b = 0`), når en annen rot fortsatt gjelder der: uten tilfellet ser `x = 0` ut som hele
/// svaret, også etter `Bytt` (E35). Gjelder ingen rot der (`y = a x + b`, alle med `a ≠ 0`),
/// sier betingelsene alt, og formelen står uten flere tilfeller (brukerens valg om drøfting).
/// Uten røtter (`x^2/x = a x`) står tilfellet alltid, ellers ville `{}` sett ut som hele svaret
/// (E90). Har likningen definisjonskrav på den ukjente, gjelder tilfellet der den er definert
/// (`x < 0` og `x > 0` når `a = 1`). Tomt når likningen ikke er et polynom i den ukjente.
fn identity_cases(
    expr: &Expr,
    var: &str,
    roots: &[Root],
    domain: Domain,
    assumptions: &Assumptions,
) -> Result<Vec<Solution>> {
    let mut domain_conditions = Vec::new();
    constraint::as_written(expr, var, &mut domain_conditions);
    // Antakelser om den ukjente (`x > 0`) snevrer inn mengden der likningen gjelder.
    let mut own = Assumptions::new();
    for (name, sign) in assumptions.iter().filter(|(n, _)| *n == var) {
        own.assume(name, sign);
    }
    let restricted = !domain_conditions.is_empty() || !own.is_empty();
    let Ok(numerator) = convert::difference(expr).and_then(|d| numerator(&d)) else {
        return Ok(Vec::new());
    };
    let Ok((rat, gens)) = mpoly::rational_form(&numerator, false) else { return Ok(Vec::new()) };
    let unknown = node::sym(var);
    let mut index = None;
    for i in rat.n.vars() {
        if gens.list[i] == unknown {
            index = Some(i);
        } else if gens.list[i].depends_on(var) {
            return Ok(Vec::new());
        }
    }
    // Uten den ukjente i telleren (`x/x = a`) er hele telleren ett krav til parametrene.
    let coefficients = match index {
        Some(index) => rat.n.coeffs(index),
        None => vec![rat.n],
    };
    // Kravene til parametrene slik likningen er skrevet (`c ≠ 0` i `(a x^2 + b x)/c = 0`) gjelder
    // også når alle tall er løsninger.
    let mut written = Vec::new();
    for p in parameters_of(expr, var) {
        constraint::as_written(expr, &p, &mut written);
    }
    let none = Assumptions::new();
    let mut required = Vec::new();
    for c in written.iter().filter(|c| !c.argument().depends_on(var)) {
        if !condition::reduce(c, &none, &mut required)? {
            return Ok(Vec::new());
        }
    }
    let required = condition::tidy(required);
    let mut equations = Vec::new();
    for c in coefficients {
        if c.is_zero() {
            continue;
        }
        if c.as_constant().is_some() {
            return Ok(Vec::new());
        }
        equations.push(Expr::equation(convert::to_expr(&c.to_node(&gens))?, Expr::int(0)));
    }
    let cases = match system(&equations, &parameters_of(expr, var)) {
        Ok(cases) => cases,
        Err(CasError::TooLarge) => return Err(CasError::TooLarge),
        Err(_) => return Ok(Vec::new()),
    };
    // Et tilfelle som ikke kan skrives som `a = 0 og b = 0`, kan ikke utelates i stillhet når en
    // rot uten betingelser ellers ville sett ut som hele svaret; da gis en melding.
    let unexpressible = || match roots.is_empty() || roots.iter().any(|r| r.conditions.is_empty()) {
        true => Err(undecided()),
        false => Ok(Vec::new()),
    };
    let mut out = Vec::new();
    for case in cases {
        let Solution::Values { values, exact: true, conditions } = case else {
            return unexpressible();
        };
        let fixed: Vec<(String, Expr)> =
            values.into_iter().filter(|(p, v)| !matches!(v, Expr::Symbol(s) if s == p)).collect();
        if !conditions.is_empty() || fixed.is_empty() {
            return unexpressible();
        }
        let assignment = fixed
            .iter()
            .map(|(p, v)| Ok((p.clone(), convert::from_expr(v)?)))
            .collect::<Result<Vec<_>>>()?;
        // Antakelsene om parametrene (`a > 0`) må gjelde for verdiene i tilfellet.
        let assumed_ok = assumptions
            .iter()
            .filter(|(n, _)| *n != var)
            .all(|(n, sign)| assumption_constraint(sign, node::sym(n)).allows(&assignment, true));
        if !assumed_ok
            || !roots.is_empty()
                && !roots.iter().any(|r| r.conditions.iter().all(|c| c.allows(&assignment, true)))
            || !required.iter().all(|c| c.allows(&assignment, true))
        {
            continue;
        }
        let mut conditions: Vec<Expr> =
            fixed.iter().map(|(p, v)| Expr::equation(Expr::symbol(p), v.clone())).collect();
        for c in &required {
            let set = assignment.iter().fold(c.argument().clone(), |acc, (v, x)| acc.subs(v, x));
            if set.has_symbols() {
                conditions.push(condition::relation(c)?);
            }
        }
        if restricted {
            out.extend(on_domain(expr, var, domain, &own, &fixed, conditions, roots.is_empty())?);
            continue;
        }
        out.push(Solution::Values {
            values: vec![(var.to_owned(), Expr::symbol(var))],
            exact: true,
            conditions,
        });
    }
    Ok(out)
}

/// Likningen gjelder for alle verdier der den er definert. Over ℝ gis definisjonsmengden når den
/// er et endelig antall intervaller (`x/x = 1` gir `x < 0` og `x > 0`), ellers står «alle tall der
/// uttrykket er definert». Over ℂ gis punktene som må unntas (`x ≠ 0`).
fn everywhere(
    expr: &Expr,
    var: &str,
    domain: Domain,
    assumptions: &Assumptions,
) -> Result<Vec<Solution>> {
    let all = || Ok(vec![Solution::All { vars: vec![var.to_owned()] }]);
    let Expr::Equation { lhs, rhs } = expr else { return all() };
    if domain == Domain::Real {
        // Antakelsene om den ukjente (`x > 0`) er ulikheter i samme oppgave.
        let mut question = Expr::relation(RelOp::Le, (**lhs).clone(), (**rhs).clone());
        for (name, sign) in assumptions.iter().filter(|(n, _)| *n == var) {
            let wanted = condition::relation(&assumption_constraint(sign, node::sym(name)))?;
            question =
                Expr::Binary { op: BinaryOp::And, lhs: Box::new(question), rhs: Box::new(wanted) };
        }
        // Går ikke det (parametre: `1/(x - a)`), listes unntakene som over ℂ under.
        if let Ok(pieces) = crate::inequality::solve_inequality(&question, var) {
            return Ok(pieces);
        }
    }
    let mut written = Vec::new();
    constraint::as_written(expr, var, &mut written);
    // `n!` er aldri 0, og `n ≥ 1` sier det `n ≥ 0` sier.
    let none = Assumptions::new();
    written.retain(|c| !c.proven(&none));
    let written = match domain {
        Domain::Real => condition::settle(written.clone()).unwrap_or(written),
        Domain::Complex => written,
    };
    let mut conditions: Vec<Expr> = Vec::new();
    for c in written {
        let Constraint::NonZero(n) = c else {
            // Over ℝ står de andre kravene (`x ≥ 0` fra `sqrt(x)`) også i svaret.
            if domain == Domain::Real {
                let relation = condition::relation(&c)?;
                if !conditions.contains(&relation) {
                    conditions.push(relation);
                }
            }
            continue;
        };
        let n = convert::to_expr(&n)?;
        let zero = Expr::equation(n.clone(), Expr::int(0));
        // F2: unntak som ikke kan listes (`sin(x) = 0` har uendelig mange, `x^5 + x + 1 = 0` bare
        // numeriske), står som kravet selv: `sin(x) ≠ 0`. Ellers ville svaret sagt «alle tall».
        let listed = match equation(&zero, var, domain) {
            Ok(found) if found.all => return all(),
            Ok(found) if found.list.iter().all(|r| r.exact && r.param.is_none()) => found.list,
            _ => {
                let excluded = Expr::relation(RelOp::Ne, n, Expr::int(0));
                if !conditions.contains(&excluded) {
                    conditions.push(excluded);
                }
                continue;
            }
        };
        for r in &listed {
            let excluded = Expr::relation(RelOp::Ne, Expr::symbol(var), r.to_expr()?);
            if !conditions.contains(&excluded) {
                conditions.push(excluded);
            }
        }
    }
    if conditions.is_empty() {
        return all();
    }
    Ok(vec![Solution::Values {
        values: vec![(var.to_owned(), Expr::symbol(var))],
        exact: true,
        conditions,
    }])
}

/// Identitetstilfellet for en likning med definisjonskrav på den ukjente: likningen med
/// parameterverdiene satt inn løses på nytt, og betingelsene legges til hver del. Lar delene seg
/// ikke skrive (parametre igjen, periodiske unntak), gis en melding når tilfellet ellers ville
/// manglet uten spor.
fn on_domain(
    expr: &Expr,
    var: &str,
    domain: Domain,
    own: &Assumptions,
    fixed: &[(String, Expr)],
    conditions: Vec<Expr>,
    alone: bool,
) -> Result<Vec<Solution>> {
    // Uten forenkling: `x^2/x` skal beholde kravet `x ≠ 0`.
    fn put(e: &Expr, fixed: &[(String, Expr)]) -> Expr {
        match e {
            Expr::Symbol(s) => {
                fixed.iter().find(|(p, _)| p == s).map_or_else(|| e.clone(), |(_, v)| v.clone())
            }
            _ => e.map_children(|c| put(c, fixed)),
        }
    }
    let set = put(expr, fixed);
    let pieces = if set.free_symbols().iter().any(|s| s != var) {
        Vec::new()
    } else {
        single(&set, var, domain, own).unwrap_or_default()
    };
    let mut out = Vec::new();
    for piece in pieces {
        match piece {
            Solution::Interval { var, interval, conditions: own } if own.is_empty() => {
                out.push(Solution::Interval { var, interval, conditions: conditions.clone() });
            }
            Solution::Values { values, exact, conditions: own } => {
                let mut all = conditions.clone();
                all.extend(own);
                out.push(Solution::Values { values, exact, conditions: all });
            }
            Solution::All { vars } => out.push(Solution::Values {
                values: vars.into_iter().map(|v| (v.clone(), Expr::symbol(&v))).collect(),
                exact: true,
                conditions: conditions.clone(),
            }),
            _ => return if alone { Err(undecided()) } else { Ok(Vec::new()) },
        }
    }
    if out.is_empty() && alone {
        return Err(undecided());
    }
    Ok(out)
}

/// En likning med én parameter som er lineær i den ukjente, og uten
/// definisjonsbetingelser på den ukjente: samme casedrøfting som et likningssett (`cases.rs`).
/// `None` når likningen ikke har den formen eller drøftingen ikke lar seg gjøre; kalleren løser
/// den da som en vanlig likning med parametre.
pub(crate) fn linear_cases(
    expr: &Expr,
    var: &str,
    domain: Domain,
    assumptions: &Assumptions,
) -> Result<Option<Vec<Solution>>> {
    // Regelen for hvor langt drøftingen går (brukerens valg): full drøfting for én likning bare med
    // nøyaktig én parameter (`a x = a`). Med flere (`p V = n R T`) blir det mange tilfeller som
    // skjuler formelen; da gis det generelle svaret med betingelser, som `single`. Likningssett
    // drøftes alltid fullt (`system`).
    let parameters = expr.free_symbols().iter().filter(|s| *s != var).count();
    if parameters != 1 || domain != Domain::Real || !assumptions.is_empty() {
        return Ok(None);
    }
    let numerator = numerator(&convert::difference(expr)?)?;
    let mut domain_conditions = Vec::new();
    constraint::as_written(expr, var, &mut domain_conditions);
    if !domain_conditions.is_empty() || linear::linear_row(&numerator, &[var.to_owned()])?.is_none()
    {
        return Ok(None);
    }
    match system(std::slice::from_ref(expr), &[var.to_owned()]) {
        Err(CasError::CannotSolve | CasError::Unsupported(_)) => Ok(None),
        other => other.map(Some),
    }
}

/// Står den ukjente i grunntallet til en potens med bokstaver i eksponenten?
pub(super) fn symbolic_power(e: &Expr, var: &str) -> bool {
    matches!(e, Expr::Binary { op: BinaryOp::Pow, lhs, rhs }
        if lhs.free_symbols().contains(var)
            && !rhs.free_symbols().is_empty()
            && !rhs.free_symbols().contains(var))
        || e.children().into_iter().any(|c| symbolic_power(c, var))
}
