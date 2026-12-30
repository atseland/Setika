//! Likningssystemer: Gauss-eliminasjon og innsettingsmetoden.

use super::*;

pub(crate) fn system_variables(equations: &[Expr]) -> Vec<String> {
    let all: BTreeSet<String> = equations.iter().flat_map(Expr::free_symbols).collect();
    if all.len() > equations.len() {
        let usual: Vec<String> =
            ["x", "y", "z"].iter().filter(|v| all.contains(**v)).map(|v| (*v).to_owned()).collect();
        if !usual.is_empty() && usual.len() <= equations.len() {
            return usual;
        }
    }
    all.into_iter().collect()
}

/// Utfallet av eliminasjonen av et lineært system, regnet som om pivotene ikke er null.
pub(crate) struct Eliminated {
    /// Løsningen: pivotvariablene uttrykt ved de frie. Tom når systemet ikke har løsning.
    pub answer: Vec<(String, Node)>,
    /// Pivotene som ikke er tall: svaret gjelder bare der ingen av dem er null.
    pub guards: Vec<Node>,
    /// Nullrader `0 = c` der `c` har parametre: systemet har løsning bare når alle er null.
    pub nulls: Vec<Node>,
    /// En nullrad `0 = 1` (tall som ikke er null): ingen løsning uansett parametre.
    pub impossible: bool,
}

impl Eliminated {
    /// Har systemet løsning under antakelsene om pivotene?
    pub(crate) fn solvable(&self) -> bool {
        self.nulls.is_empty() && !self.impossible
    }
}

/// Løs et lineært system gitt som rader `koeffisienter, konstant` (`Σ aᵢxᵢ + c = 0`). Pivotene er
/// valgt fra venstre, så de frie ukjente er de siste i `vars`: de uttrykkes ikke ved nye
/// parametre, og pivotvariablene skrives ved dem (`x = 2 − y`).
pub(crate) fn linear_system(mut rows: Vec<Vec<Node>>, vars: &[String]) -> Result<Eliminated> {
    let columns = vars.len();
    let (pivots, guards) = linear::reduce_symbolic(&mut rows, columns)?;
    let mut nulls = Vec::new();
    let mut impossible = false;
    for row in rows.iter().skip(pivots.len()) {
        let rest = &row[columns];
        if simplify::is_zero(rest) {
            continue;
        }
        if rest.as_num().is_none() {
            // Konsistens avhenger av parametrene (`0 = a − 1`).
            nulls.push(rest.clone());
        } else {
            impossible = true;
        }
    }
    let mut answer = Vec::new();
    if nulls.is_empty() && !impossible {
        for (row, col) in pivots.into_iter().enumerate() {
            let mut terms = vec![node::neg(rows[row][columns].clone())];
            for k in col + 1..columns {
                if !rows[row][k].is_zero() {
                    terms.push(node::neg(node::mul(vec![
                        rows[row][k].clone(),
                        node::sym(&vars[k]),
                    ])));
                }
            }
            answer.push((vars[col].clone(), simplify(&node::add(terms))?));
        }
    }
    Ok(Eliminated { answer, guards, nulls, impossible })
}

pub(super) fn numerator(f: &Node) -> Result<Node> {
    let (rat, gens) = mpoly::rational_form(f, true)?;
    Ok(rat.n.to_node(&gens))
}

pub(super) type Assignment = Vec<(String, Node)>;

/// Er likningen oppfylt når alle de ukjente har fått verdi? En eksakt verdi som verken er bevist
/// null eller ulik null, gir en feil.
fn satisfied(f: &Node, exact: bool) -> Result<bool> {
    if !exact {
        return Ok(!f.has_symbols() && numeric::value(f).is_some_and(|v| v.abs() < 1e-6));
    }
    if simplify::is_zero(f) {
        return Ok(true);
    }
    if f.has_symbols() || f.any(&|x| *x == Node::Const(Cn::I)) {
        return Ok(false);
    }
    sign(f).map(|s| s == 0).ok_or(CasError::CannotSolve)
}

/// Innsettingsmetoden. Hver løsning er en tilordning og om den er eksakt.
///
/// `reserved` er navnene i det opprinnelige systemet: en heltallsparameter får aldri et av dem,
/// heller ikke navnet på en ukjent som alt er eliminert (C2).
pub(super) fn substitution(
    equations: Vec<Node>,
    vars: &[String],
    exact: bool,
    depth: u32,
    guards: &mut Vec<Node>,
    reserved: &BTreeSet<String>,
) -> Result<Vec<(Assignment, bool)>> {
    if depth > MAX_DEPTH {
        return Err(CasError::CannotSolve);
    }
    let mut remaining = Vec::new();
    for f in equations {
        if f == Node::Undefined {
            return Ok(Vec::new());
        }
        if vars.iter().any(|v| f.depends_on(v)) {
            remaining.push(f);
        } else if !satisfied(&f, exact)? {
            return Ok(Vec::new());
        }
    }
    if remaining.is_empty() {
        return Ok(vec![(Vec::new(), exact)]);
    }
    // Et produkt er null når en av faktorene er det: grenene løses hver for seg.
    for i in 0..remaining.len() {
        let (mut factors, _) = factor::numerator_factors(&remaining[i])?;
        factors.retain(|g| vars.iter().any(|v| g.depends_on(v)));
        if factors.len() < 2 {
            // Multiplisiteten spiller ingen rolle for løsningene.
            if let Some(g) = factors.pop() {
                remaining[i] = g;
            }
            continue;
        }
        let mut out: Vec<(Assignment, bool)> = Vec::new();
        for g in factors {
            let mut branch = remaining.clone();
            branch[i] = g;
            for solution in substitution(branch, vars, exact, depth + 1, guards, reserved)? {
                if !out.contains(&solution) {
                    out.push(solution);
                }
            }
        }
        return Ok(out);
    }
    let count = |f: &Node| vars.iter().filter(|v| f.depends_on(v)).count();
    remaining.sort_by_key(|f| (count(f), f.size()));
    let others = |skip: usize, name: &str, value: &Node| -> Result<Vec<Node>> {
        remaining
            .iter()
            .enumerate()
            .filter(|(i, _)| *i != skip)
            .map(|(_, f)| {
                let g = f.subs(name, value);
                if g == Node::Undefined { Ok(g) } else { numerator(&g) }
            })
            .collect()
    };
    let without =
        |name: &str| -> Vec<String> { vars.iter().filter(|v| *v != name).cloned().collect() };
    // Først likninger med lineær variabel med tallkoeffisient, deretter én-variabel-likninger.
    let mut linear: Option<(usize, String, Node, Node, Node)> = None;
    'search: for numeric_only in [true, false] {
        if !numeric_only && let Some(i) = remaining.iter().position(|f| count(f) == 1) {
            let f = &remaining[i];
            let name = vars.iter().find(|v| f.depends_on(v)).cloned().unwrap_or_default();
            let mut roots = zeros(&prepare(f, &name), &name, Domain::Real, 0)?;
            let taken: BTreeSet<String> = remaining
                .iter()
                .flat_map(Node::symbols)
                .chain(vars.iter().cloned())
                .chain(reserved.iter().cloned())
                .collect();
            name_parameter(&mut roots, &taken);
            if roots.all {
                return substitution(
                    others(i, &name, &node::n(0))?,
                    vars,
                    exact,
                    depth + 1,
                    guards,
                    reserved,
                );
            }
            let mut out = Vec::new();
            for root in roots.list {
                let rest = without(&name);
                // En periodisk familie (`x = k·π`) kan bare stå i svaret når de andre ukjente er
                // bestemt: satt inn i en likning til, ville parameteren bli en ukjent til (E102).
                // Heltallsparameteren merkes som i `Løs` med én likning (`angle::mark_periodic`).
                // Familien godtas bare når hvert medlem er bevist: roten har ingen egne vilkår, og
                // hver likning som står igjen, er null for hver k. Ellers går systemet den gamle
                // veien, aldri `{}` (C3).
                if root.param.is_some() && (!rest.is_empty() || !root.conditions.is_empty()) {
                    return Err(CasError::CannotSolve);
                }
                let next = others(i, &name, &root.value)?;
                if root.param.is_some() && !next.iter().all(simplify::is_zero) {
                    return Err(CasError::CannotSolve);
                }
                for (mut a, e) in
                    substitution(next, &rest, exact && root.exact, depth + 1, guards, reserved)?
                {
                    a.push((name.clone(), root.value.clone()));
                    out.push((a, e));
                }
            }
            return Ok(out);
        }
        for (i, f) in remaining.iter().enumerate() {
            for v in vars.iter().filter(|v| f.depends_on(v)) {
                let Ok(d) = calculus::differentiate(f, v) else { continue };
                let d = simplify(&d)?;
                if d.depends_on(v) || d.is_zero() || (numeric_only && d.has_symbols()) {
                    continue;
                }
                let rest = f.subs(v, &node::n(0));
                if rest == Node::Undefined {
                    continue;
                }
                let value = simplify(&node::neg(node::div(rest.clone(), d.clone())))?;
                linear = Some((i, v.clone(), value, d, rest));
                break 'search;
            }
        }
    }
    let Some((i, name, value, divisor, remainder)) = linear else {
        let Some(easier) = without_square(&remaining, vars)? else {
            return Err(CasError::CannotSolve);
        };
        return substitution(easier, vars, exact, depth + 1, guards, reserved);
    };
    let rest = without(&name);
    let mut out = Vec::new();
    // Deler vi på et uttrykk med parametre, gjelder svaret bare der det er forskjellig fra null.
    if divisor.has_symbols() && !vars.iter().any(|v| divisor.depends_on(v)) {
        guards.push(divisor.clone());
    }
    // Deler vi på et uttrykk med ukjente, må tilfellet der det er null løses for seg.
    if vars.iter().any(|v| divisor.depends_on(v)) {
        let mut branch = remaining.clone();
        branch[i] = divisor;
        branch.push(remainder);
        out = substitution(branch, vars, exact, depth + 1, guards, reserved)?;
    }
    for (mut a, e) in
        substitution(others(i, &name, &value)?, &rest, exact, depth + 1, guards, reserved)?
    {
        let mut v = value.clone();
        for (w, x) in &a {
            v = v.subs(w, x);
        }
        if v == Node::Undefined {
            continue;
        }
        a.push((name.clone(), simplify(&v)?));
        if !out.contains(&(a.clone(), e)) {
            out.push((a, e));
        }
    }
    Ok(out)
}

/// To likninger der kvadratleddene går bort når den ene trekkes fra den andre (to sirkler): den ene
/// byttes med differansen, som er lineær i en ukjent eller bare har én (ellipser). Systemet er det
/// samme, siden begge koeffisientene er tall ulik null. `None` når ingen to likninger er slik.
fn without_square(equations: &[Node], vars: &[String]) -> Result<Option<Vec<Node>>> {
    for v in vars {
        let mut squares = Vec::new();
        for (i, f) in equations.iter().enumerate() {
            let Ok(d) = calculus::differentiate(f, v).and_then(|d| calculus::differentiate(&d, v))
            else {
                continue;
            };
            let d = simplify(&d)?;
            if !d.is_zero() && !d.has_symbols() && numeric::value(&d).is_some() {
                squares.push((i, d));
            }
        }
        for (k, (i, a)) in squares.iter().enumerate() {
            for (j, b) in &squares[k + 1..] {
                let left = node::mul(vec![b.clone(), equations[*i].clone()]);
                let right = node::mul(vec![a.clone(), equations[*j].clone()]);
                let difference = numerator(&node::sub(left, right))?;
                let mut easier = vars.iter().filter(|w| difference.depends_on(w)).count() == 1;
                for w in vars.iter().filter(|w| difference.depends_on(w)) {
                    let Ok(d) = calculus::differentiate(&difference, w) else { continue };
                    let d = simplify(&d)?;
                    easier |= !d.is_zero() && !d.has_symbols();
                }
                if easier {
                    let mut out = equations.to_vec();
                    out[*j] = difference;
                    return Ok(Some(out));
                }
            }
        }
    }
    Ok(None)
}

/// Navnene som bare står i verdiene til en tilordning, ikke i likningene: heltallsparameteren i en
/// periodisk løsning (`x = k·π`, E102).
pub(super) fn parameters(differences: &[Node], assignment: &Assignment) -> BTreeSet<String> {
    let written: BTreeSet<String> = differences.iter().flat_map(Node::symbols).collect();
    assignment
        .iter()
        .flat_map(|(_, x)| x.symbols())
        .filter(|s| !written.contains(s) && assignment.iter().all(|(v, _)| v != s))
        .collect()
}

/// Oppfyller tilordningen alle likningene? `None` når det avhenger av frie variabler. En
/// heltallsparameter ([`parameters`]) prøves med heltall, og et heltall der likningen ikke er
/// definert (`sin(x)/x` med `x = 0·π`) gjør svaret uavgjort (C1).
pub(super) fn fits(differences: &[Node], assignment: &Assignment, exact: bool) -> Option<bool> {
    let integers = parameters(differences, assignment);
    let mut all = true;
    for d in differences {
        let g = assignment.iter().fold(d.clone(), |acc, (v, x)| acc.subs(v, x));
        if g == Node::Undefined {
            return Some(false);
        }
        let symbols = g.symbols();
        if symbols.is_empty() {
            all &= vanishes(&g, exact);
            continue;
        }
        if simplify::is_zero(&g) {
            continue;
        }
        let (mut yes, mut no) = (false, false);
        for round in 0..PARAMETER_VALUES.len() {
            let mut h = g.clone();
            for (k, p) in symbols.iter().enumerate() {
                let i = (round * (2 * k + 1) + 5 * k) % PARAMETER_VALUES.len();
                let value = if integers.contains(p) {
                    node::n(i64::try_from(i).ok()? - 7)
                } else {
                    node::num(BigRational::from_float(PARAMETER_VALUES[i])?)
                };
                h = h.subs(p, &value);
            }
            if numeric::value(&h).is_some() {
                if vanishes(&h, false) { yes = true } else { no = true }
            } else if symbols.iter().any(|p| integers.contains(p)) {
                return None;
            }
        }
        match (yes, no) {
            (true, false) => {}
            (false, true) => all = false,
            _ => return None,
        }
    }
    Some(all)
}

/// Løs et likningssystem.
pub(crate) fn system(equations: &[Expr], vars: &[String]) -> Result<Vec<Solution>> {
    if equations.is_empty() {
        return invalid(msg!("cas.emptySystem"));
    }
    if equations.iter().any(|e| matches!(e, Expr::Relation { .. })) {
        return unsupported(msg!("cas.inequalitySystem"));
    }
    let vars = if vars.is_empty() { system_variables(equations) } else { vars.to_vec() };
    let differences = equations.iter().map(convert::difference).collect::<Result<Vec<_>>>()?;
    if differences.iter().any(|d| d.any(&|x| *x == Node::Const(Cn::I)))
        || equations.iter().any(has_unreal_constant)
    {
        return complex_input();
    }
    let numerators = differences.iter().map(numerator).collect::<Result<Vec<_>>>()?;
    let mut conditions = Vec::new();
    for e in equations {
        for v in &vars {
            constraint::as_written(e, v, &mut conditions);
        }
    }
    // Det som må gjelde for parametrene for at likningene selv skal være definert (`x/a`).
    let mut written = Vec::new();
    for p in equations.iter().flat_map(Expr::free_symbols).filter(|p| !vars.contains(p)) {
        for e in equations {
            constraint::as_written(e, &p, &mut written);
        }
    }
    written.retain(|c| !vars.iter().any(|v| c.argument().depends_on(v)));
    let level = Level {
        numerators,
        differences,
        fixed: Vec::new(),
        constraints: written,
        unknown_conditions: conditions,
    };
    let mut all = Vec::new();
    cases(&vars, &level, &mut all)?;
    // Tilfellene uten løsning (`{} når a = −1`) står sist; er alle tomme, er svaret bare `{}`.
    let (mut out, empty): (Vec<Solution>, Vec<Solution>) = all
        .into_iter()
        .partition(|s| !matches!(s, Solution::Values { values, .. } if values.is_empty()));
    if out.is_empty() {
        return Ok(Vec::new());
    }
    out.extend(empty);
    Ok(out)
}

/// Holder ulikheten `relation` når de ukjente får `values`? Verdiene settes inn eksakt. Er
/// differansen ikke et tall, eller så nær null at det ikke kan avgjøres, gis det en feil.
pub(crate) fn relation_holds(relation: &Expr, values: &[(String, Expr)]) -> Result<bool> {
    let Expr::Relation { op, lhs, rhs } = relation else {
        return unsupported(msg!("cas.boundUndecided"));
    };
    let mut diff =
        convert::from_expr(&Expr::binary(BinaryOp::Sub, (**lhs).clone(), (**rhs).clone()))?;
    for (name, value) in values {
        diff = diff.subs(name, &convert::from_expr(value)?);
    }
    let diff = simplify(&diff)?;
    if diff.has_symbols() {
        return unsupported(msg!("cas.boundUndecided"));
    }
    let Some(sign) = sign(&diff) else {
        return unsupported(msg!("cas.boundUndecided"));
    };
    let order = sign.cmp(&0);
    Ok(match op {
        RelOp::Lt => order == Ordering::Less,
        RelOp::Le => order != Ordering::Greater,
        RelOp::Gt => order == Ordering::Greater,
        RelOp::Ge => order != Ordering::Less,
        RelOp::Ne => order != Ordering::Equal,
    })
}

/// Er alle likningene lineære i de ukjente?
pub(super) fn is_linear_system(equations: &[Expr], vars: &[String]) -> Result<bool> {
    let vars = if vars.is_empty() { system_variables(equations) } else { vars.to_vec() };
    for e in equations {
        if linear::linear_row(&numerator(&convert::difference(e)?)?, &vars)?.is_none() {
            return Ok(false);
        }
    }
    Ok(true)
}

/// Løsningene som oppfyller ulikhetene `relations` (`{x + y = 5, x*y = 6, x > 0}`). Er en løsning tall, avgjøres ulikheten; ellers
/// blir den et vilkår på bokstavene som er igjen (`a = x^2 når x > 0`).
pub(super) fn keep_within(solutions: Vec<Solution>, relations: &[Expr]) -> Result<Vec<Solution>> {
    let mut out = Vec::new();
    'solutions: for solution in solutions {
        let Solution::Values { values, exact, conditions } = solution else {
            return unsupported(msg!("cas.boundUndecided"));
        };
        let (fixed, own): (Vec<Expr>, Vec<Expr>) =
            conditions.into_iter().partition(|c| matches!(c, Expr::Equation { .. }));
        // Verdiene løsningen gir, og dem den gjelder for (`{} når a = 0`).
        let known: Vec<(String, Expr)> = values
            .iter()
            .cloned()
            .chain(fixed.iter().filter_map(|c| match c {
                Expr::Equation { lhs, rhs } => match &**lhs {
                    Expr::Symbol(s) => Some((s.clone(), (**rhs).clone())),
                    _ => None,
                },
                _ => None,
            }))
            .collect();
        let mut constraints = Vec::new();
        for c in &own {
            constraint::given(c, &mut constraints)?;
        }
        let mut open = false;
        for relation in relations {
            let set = crate::inequality::put(relation, &known);
            if !set.free_symbols().is_empty() {
                open = true;
                // `ln(a)^2 >= 0` holder overalt der `ln(a)` finnes, altså bare for `a > 0`.
                for s in set.free_symbols() {
                    constraint::as_written(&set, &s, &mut constraints);
                }
                constraint::given(&set, &mut constraints)?;
            } else if !relation_holds(relation, &known)? {
                continue 'solutions;
            }
        }
        let cases = if open { condition_cases(&constraints)? } else { vec![own] };
        for conditions in cases {
            out.push(Solution::Values {
                values: values.clone(),
                exact,
                conditions: fixed.iter().cloned().chain(conditions).collect(),
            });
        }
    }
    Ok(out)
}
