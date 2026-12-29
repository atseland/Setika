//! Antall ledd som ukjent i `Løs` (L2-C-1): `Løs(Sum(2k; k, 1, n) = 110; n)`.
//!
//! Den lukkede formen av en rekke med bokstav i grensen (`n(n + 1)`) er et polynom som også har
//! negative og ikke-hele røtter, men rekken er bare definert når grensen er et helt tall fra
//! `nedre − 1` (tom sum) og oppover. Rekkekallene leses før de regnes ut: grensen legges til
//! oppgaven, og løsningene der grensen ikke er et helt tall, tas bort.
//!
//! Grensen kan være et uttrykk (`2n`, `n − 1`; runde 2: L2-C-1). Da er det grensen som må være et
//! helt tall, ikke den ukjente: ledd nummer 2n = 11 gir n = 11/2 (rettingsrunde 1).
//!
//! En følge er også bare definert for hele tall, og kravet følger med i definisjonsmengden
//! ([`setika_expr::domain::whole`]). [`split`] tar det ut av oppgaven, og løsningene sjekkes likt.

use setika_expr::domain::{as_whole, split_whole, whole as whole_number};
use setika_expr::{BinaryOp, EmptyEnv, Expr, Piece, RelOp, eval_f64, msg};

use super::{Command, command, lookup};
use crate::condition::WHEN;
use crate::convert;
use crate::error::{CasError, Result, unsupported};
use crate::school::Helper;
use crate::solve::Solution;

/// Noe som må være et helt tall: en grense i en rekke som avhenger av en bokstav (`n`, `2n`,
/// `n − 1`), eller leddnummeret i en følge.
#[derive(Clone)]
pub(super) struct Count {
    pub(super) bound: Expr,
    /// Minste verdi rekken er definert for. `None` for en følge: grensen står i oppgaven.
    pub(super) least: Option<i64>,
}

impl Count {
    /// `n >= 0`, når den minste verdien ikke står i oppgaven fra før.
    fn at_least(&self, bound: &Expr) -> Option<Expr> {
        self.least.map(|k| Expr::relation(RelOp::Ge, bound.clone(), Expr::int(k)))
    }
}

/// Argumentene til `Løs` uten kravene om hele tall fra følgene, som i stedet legges i `out`.
pub(super) fn split(args: &[Expr], out: &mut Vec<Count>) -> Vec<Expr> {
    args.iter().filter_map(|a| without_requirements(a, out)).collect()
}

/// `e` uten kravene om hele tall (se [`split`]). `None` når `e` bare er slike krav.
pub(super) fn without_requirements(e: &Expr, out: &mut Vec<Count>) -> Option<Expr> {
    let mut take = |value: Expr| {
        if !out.iter().any(|c| c.least.is_none() && c.bound == value) {
            out.push(Count { bound: value, least: None });
        }
    };
    match e {
        Expr::Relation { .. } => match as_whole(e) {
            Some(value) => {
                take(value.clone());
                None
            }
            None => Some(e.clone()),
        },
        Expr::Binary { op: BinaryOp::And, .. } => {
            let (rest, found) = split_whole(e);
            found.into_iter().for_each(take);
            rest
        }
        Expr::Assign { name, params, pieces } => {
            let pieces = pieces
                .iter()
                .map(|p| {
                    let condition = p.condition.as_ref().and_then(|c| {
                        let (rest, found) = split_whole(c);
                        found.into_iter().for_each(&mut take);
                        rest
                    });
                    Piece::new(p.value.clone(), condition)
                })
                .collect();
            Some(Expr::Assign { name: name.clone(), params: params.clone(), pieces })
        }
        Expr::List(items) if items.iter().any(|i| !matches!(i, Expr::Number(_))) => {
            let mut kept = split(items, out);
            match kept.len() {
                0 => None,
                1 if items.len() > 1 => kept.pop(),
                _ => Some(Expr::List(kept)),
            }
        }
        other => Some(other.clone()),
    }
}

/// Ukjente som må gi hele tall, og kravene om dem.
type Counted = (Vec<String>, Vec<Count>);

/// De ukjente som står i et av kravene, med kravene om dem, og kravene som bare gjelder bokstaver
/// oppgaven ikke løses for (`k` i `Løs(a(k)*x = 3; x)`). De siste er vilkår for svaret.
pub(super) fn of_unknowns(
    counts: Vec<Count>,
    unknowns: impl FnOnce() -> Vec<String>,
) -> (Option<Counted>, Vec<Expr>) {
    if counts.is_empty() {
        return (None, Vec::new());
    }
    let unknowns = unknowns();
    let (mine, others): (Vec<_>, Vec<_>) = counts
        .into_iter()
        .partition(|c| c.bound.free_symbols().iter().any(|s| unknowns.contains(s)));
    let hit: Vec<String> = unknowns
        .into_iter()
        .filter(|v| mine.iter().any(|c| c.bound.free_symbols().contains(v)))
        .collect();
    // En rekke med bokstav i grensen gir selv vilkåret når den regnes ut.
    let given = others.into_iter().filter(|c| c.least.is_none()).map(|c| whole_number(c.bound));
    (Some((hit, mine)).filter(|(hit, _)| !hit.is_empty()), given.collect())
}

/// Likningen eller ulikheten i en oppgave med definisjonsmengde (`n ↦ 2n + 1 = 21` for n ≥ 1).
pub(super) fn problem(first: &Expr) -> &Expr {
    match first {
        Expr::Assign { pieces, .. } if pieces.len() == 1 => &pieces[0].value,
        other => other,
    }
}

/// Oppgaven med likningen byttet ut (se [`problem`]).
pub(super) fn with_problem(first: &Expr, new: Expr) -> Expr {
    match first {
        Expr::Assign { name, params, pieces } if pieces.len() == 1 => Expr::Assign {
            name: name.clone(),
            params: params.clone(),
            pieces: vec![Piece::new(new, pieces[0].condition.clone())],
        },
        _ => new,
    }
}

/// Feilen når løsningene faller bort fordi ingen av dem gir et helt tall.
fn none_whole(counts: &[Count]) -> CasError {
    CasError::Unsupported(match counts.iter().any(|c| c.least.is_none()) {
        true => msg!("cas.indexNotWhole"),
        false => msg!("cas.countNotWhole"),
    })
}

/// Feilen når svaret har en bokstav, så det ikke kan avgjøres om tallet er helt.
fn with_letters(counts: &[Count]) -> CasError {
    CasError::Unsupported(match counts.iter().any(|c| c.least.is_none()) {
        true => msg!("cas.indexWithParameters"),
        false => msg!("cas.countWithParameters"),
    })
}

/// Grensene i rekkene i `e` som inneholder en bokstav (`n` i `Sum(2k; k, 1, n)`).
pub(super) fn counted(e: &Expr, out: &mut Vec<Count>) {
    if let Expr::Call { name, args } = e
        && let Some((op, _)) = lookup(name)
    {
        match command(op) {
            Command::Sum => {
                let flat = setika_expr::commands::series_arguments(args);
                if let Some([_, Expr::Symbol(k), from, to]) = flat.as_deref()
                    && !to.free_symbols().is_empty()
                    && !to.free_symbols().contains(k)
                    && let Ok(from) = eval_f64(from, &EmptyEnv)
                    && from.fract() == 0.0
                    && from.abs() < 1e9
                {
                    out.push(Count { bound: to.clone(), least: Some(from as i64 - 1) });
                }
            }
            Command::School(
                Helper::ArithmeticSum
                | Helper::GeometricSum
                | Helper::ArithmeticTerm
                | Helper::GeometricTerm,
            ) => {
                if let [_, _, n] = args.as_slice()
                    && !n.free_symbols().is_empty()
                {
                    out.push(Count { bound: n.clone(), least: Some(1) });
                }
            }
            _ => {}
        }
    }
    for c in e.children() {
        counted(c, out);
    }
}

/// Navnene i grensene [`counted`] leser i `e` (`m` og `n` i `Sum(k; k, 1, m*n)`). Den som kjenner
/// verdiene, setter dem inn før `Løs` kontrollerer grensen (T4-G-3).
pub fn counted_names(e: &Expr) -> std::collections::BTreeSet<String> {
    let mut out = Vec::new();
    counted(e, &mut out);
    out.iter().flat_map(|c| c.bound.free_symbols()).collect()
}

/// Oppgaven med grensene på antallet lagt til: `Sum(…) = 110` blir `Sum(…) = 110 og n ≥ 0`.
/// Er det et system av ulikheter (`Løs(a < b, c > d)`), får grensene stå som egne ledd.
pub(super) fn bounded(first: &Expr, counts: &[Count]) -> Expr {
    let bounds = counts.iter().filter_map(|c| c.at_least(&c.bound));
    if let Expr::List(items) = first {
        return Expr::List(items.iter().cloned().chain(bounds).collect());
    }
    bounds.fold(first.clone(), |acc, bound| Expr::binary(BinaryOp::And, acc, bound))
}

/// `c·b^(f(n)) = d` med et negativt tall `b` og antallet `n` bare i eksponenten, skrevet som
/// `f(n) = m` når `b^m = d/c` for et helt tall `m`. Et negativt grunntall er bare definert for
/// hele eksponenter (`2·(−3)^(n−1) = −54` gir `n − 1 = 3`), og løseren tar ikke slike potenser.
/// Feil når ingen hel `m` passer, og `None` når likningen har en annen form, eksponenten kan være
/// en brøk (`(−8)^(n/3)`) eller det ikke kan avgjøres.
pub(super) fn negative_base(equation: &Expr, var: &str, counts: &[Count]) -> Result<Option<Expr>> {
    let Some((base, exponent, q)) = power_of_negative(equation, var) else { return Ok(None) };
    if !counts.iter().any(|c| whole_with(&exponent, var, &c.bound)) {
        return Ok(None);
    }
    let value = |e: &Expr| eval_f64(e, &EmptyEnv).unwrap_or(f64::NAN);
    let m = (value(&q).abs().ln() / value(&base).abs().ln()).round();
    if !m.is_finite() || m.abs() > 1000.0 {
        return Ok(None);
    }
    // `|b^m|` er strengt monoton i `m`, så det er bare ett helt tall å prøve.
    let m = Expr::int(m as i64);
    let holds = Expr::equation(Expr::binary(BinaryOp::Pow, base, m.clone()), q);
    match crate::decide(&holds) {
        Some(true) => Ok(Some(Expr::equation(exponent, m))),
        Some(false) => Err(none_whole(counts)),
        None => Ok(None),
    }
}

/// Er `exponent` et helt tall hver gang `bound` er det: `exponent = p·bound + q` med hele `p` og `q`?
fn whole_with(exponent: &Expr, var: &str, bound: &Expr) -> bool {
    let slope = |e: &Expr| {
        let slope = crate::derivative(e, var, 1).and_then(|d| crate::simplify(&d)).ok()?;
        slope.free_symbols().is_empty().then_some(slope)
    };
    let (Some(own), Some(of_bound)) = (slope(exponent), slope(bound)) else { return false };
    let p = Expr::binary(BinaryOp::Div, own, of_bound);
    let scaled = Expr::binary(BinaryOp::Mul, p.clone(), bound.clone());
    let q = crate::simplify(&Expr::binary(BinaryOp::Sub, exponent.clone(), scaled));
    is_whole(&p) == Some(true)
        && q.is_ok_and(|q| q.free_symbols().is_empty() && is_whole(&q) == Some(true))
}

/// `b`, `f(n)` og `d/c` i `c·b^(f(n)) = d` med et negativt tall `b` og `n` bare i eksponenten.
fn power_of_negative(equation: &Expr, var: &str) -> Option<(Expr, Expr, Expr)> {
    const STAND_IN: &str = "Zpow";
    let Expr::Equation { lhs, rhs } = equation else { return None };
    if !rhs.free_symbols().is_empty() {
        return None;
    }
    let mut found: Vec<(Expr, Expr)> = Vec::new();
    fn collect(e: &Expr, var: &str, out: &mut Vec<(Expr, Expr)>) {
        if let Expr::Binary { op: BinaryOp::Pow, lhs, rhs } = e
            && lhs.free_symbols().is_empty()
            && rhs.free_symbols().contains(var)
        {
            out.push(((**lhs).clone(), (**rhs).clone()));
            return;
        }
        e.children().into_iter().for_each(|c| collect(c, var, out));
    }
    collect(lhs, var, &mut found);
    let [(base, exponent)] = found.as_slice() else { return None };
    eval_f64(base, &EmptyEnv).ok().filter(|b| *b < 0.0)?;
    let power = Expr::binary(BinaryOp::Pow, base.clone(), exponent.clone());
    let alone = convert::replace(lhs, &|x| *x == power, &Expr::symbol(STAND_IN));
    if alone.free_symbols().iter().any(|s| s != STAND_IN) {
        return None;
    }
    let q = match crate::solve(&Expr::equation(alone, (**rhs).clone()), &[STAND_IN.to_owned()])
        .ok()?
        .as_slice()
    {
        [Solution::Values { values, exact: true, conditions }]
            if conditions.is_empty() && matches!(values.as_slice(), [(n, _)] if n == STAND_IN) =>
        {
            values[0].1.clone()
        }
        _ => return None,
    };
    eval_f64(&q, &EmptyEnv).ok().filter(|q| q.is_finite() && *q != 0.0)?;
    Some((base.clone(), exponent.clone(), q))
}

/// Er `value` et helt tall? Avgjort eksakt; `None` når det ikke kan avgjøres.
fn is_whole(value: &Expr) -> Option<bool> {
    if let Some(n) = convert::from_expr(value).ok().and_then(|n| n.as_num().cloned()) {
        return Some(n.is_integer());
    }
    let v = eval_f64(value, &EmptyEnv).ok().filter(|v| v.is_finite())?;
    crate::decide(&Expr::equation(value.clone(), Expr::int(v.round() as i64)))
}

/// Er verdiene `var = value` gyldige antall: hver grense er et helt tall, minst den minste
/// verdien. `None` når det ikke kan avgjøres.
fn valid(values: &[(&str, &Expr)], counts: &[Count]) -> Result<Option<bool>> {
    let mut known = true;
    for c in counts {
        let mut bound = c.bound.clone();
        for (var, value) in values {
            bound = crate::substitute(&bound, var, value)?;
        }
        if !bound.free_symbols().is_empty() {
            return Err(with_letters(counts));
        }
        let enough = c.at_least(&bound).map_or(Some(true), |least| crate::decide(&least));
        match (is_whole(&bound), enough) {
            (Some(false), _) | (_, Some(false)) => return Ok(Some(false)),
            (Some(true), Some(true)) => {}
            _ => known = false,
        }
    }
    Ok(known.then_some(true))
}

/// Grensene til et intervall i `var` (`a < n`, `n ≤ b`, `a < n og n < b`), med om de er lukket.
type Side = Option<(Expr, bool)>;

fn sides(item: &Expr, var: &str) -> Option<(Side, Side)> {
    let is_var = |e: &Expr| matches!(e, Expr::Symbol(s) if s == var);
    match item {
        Expr::Relation { op, lhs, rhs } if is_var(lhs) && rhs.free_symbols().is_empty() => match op
        {
            RelOp::Gt => Some((Some((*rhs.clone(), false)), None)),
            RelOp::Ge => Some((Some((*rhs.clone(), true)), None)),
            RelOp::Lt => Some((None, Some((*rhs.clone(), false)))),
            RelOp::Le => Some((None, Some((*rhs.clone(), true)))),
            _ => None,
        },
        Expr::Relation { op, lhs, rhs } if is_var(rhs) && lhs.free_symbols().is_empty() => {
            let flipped = match op {
                RelOp::Gt => RelOp::Lt,
                RelOp::Ge => RelOp::Le,
                RelOp::Lt => RelOp::Gt,
                RelOp::Le => RelOp::Ge,
                _ => return None,
            };
            sides(&Expr::relation(flipped, (**rhs).clone(), (**lhs).clone()), var)
        }
        Expr::Binary { op: BinaryOp::And, lhs, rhs } => {
            let (a_lo, a_hi) = sides(lhs, var)?;
            let (b_lo, b_hi) = sides(rhs, var)?;
            let lo = match (a_lo, b_lo) {
                (Some(_), Some(_)) => return None,
                (lo, None) | (None, lo) => lo,
            };
            let hi = match (a_hi, b_hi) {
                (Some(_), Some(_)) => return None,
                (hi, None) | (None, hi) => hi,
            };
            Some((lo, hi))
        }
        _ => None,
    }
}

/// Mangler et begrenset intervall i `var` verdier der `bound` er et helt tall (`9.51 < n < 10`, og
/// `1/2 < n < 1` for `2n`)? Avgjort eksakt; `false` når intervallet er ubegrenset, `bound` ikke er
/// lineær eller det ikke kan avgjøres.
fn without_whole(item: &Expr, var: &str, bound: &Expr) -> bool {
    let Some((Some((lo, lo_closed)), Some((hi, hi_closed)))) = sides(item, var) else {
        return false;
    };
    // En lineær grense er monoton, så den tar intervallet til et nytt intervall.
    let slope = crate::derivative(bound, var, 1).and_then(|d| crate::simplify(&d));
    let Some(slope) = slope.ok().filter(|s| s.free_symbols().is_empty()) else { return false };
    let rising = match eval_f64(&slope, &EmptyEnv) {
        Ok(s) if s > 0.0 => true,
        Ok(s) if s < 0.0 => false,
        _ => return false,
    };
    let at = |end: &Expr| crate::substitute(bound, var, end).ok();
    let (Some(lo), Some(hi)) = (at(&lo), at(&hi)) else { return false };
    let ((lo, lo_closed), (hi, hi_closed)) = match rising {
        true => ((lo, lo_closed), (hi, hi_closed)),
        false => ((hi, hi_closed), (lo, lo_closed)),
    };
    let Ok(start) = eval_f64(&lo, &EmptyEnv) else { return false };
    if !start.is_finite() || start.abs() > 1e15 {
        return false;
    }
    let above = |m: i64| {
        let op = if lo_closed { RelOp::Ge } else { RelOp::Gt };
        crate::decide(&Expr::relation(op, Expr::int(m), lo.clone()))
    };
    let below = |m: i64| {
        let op = if hi_closed { RelOp::Le } else { RelOp::Lt };
        crate::decide(&Expr::relation(op, Expr::int(m), hi.clone()))
    };
    // Det minste hele tallet i intervallet ligger nær flyttallsverdien av den nedre grensen.
    let first = start.floor() as i64 - 1;
    for m in first..first + 4 {
        match above(m) {
            Some(true) => return below(m) == Some(false),
            Some(false) => {}
            None => return false,
        }
    }
    false
}

/// Verdiene i likningene `var = verdi` blant `parts`, for de ukjente `vars`.
fn count_values<'a>(parts: &'a [Expr], vars: &[String]) -> Vec<(&'a str, &'a Expr)> {
    parts
        .iter()
        .filter_map(|p| match p {
            Expr::Equation { lhs, rhs } => match &**lhs {
                Expr::Symbol(s) if vars.contains(s) => Some((s.as_str(), &**rhs)),
                _ => None,
            },
            _ => None,
        })
        .collect()
}

/// Løsningene der antallet er gyldig (se [`valid`]). Intervaller uten et gyldig antall tas bort; de
/// andre står som de er, med vilkåret når det gjelder et uttrykk (`2n`).
pub(super) fn whole(result: Expr, vars: &[String], counts: &[Count]) -> Result<Expr> {
    let Expr::List(items) = result else { return Ok(result) };
    let mut kept = Vec::new();
    let mut dropped = false;
    for item in items {
        // Et system gir hver løsning som en liste av likninger (`n = 10, a = 110`).
        let parts = match &item {
            Expr::List(parts) => parts.as_slice(),
            other => std::slice::from_ref(other),
        };
        let values = count_values(parts, vars);
        if !values.is_empty() {
            if values.iter().any(|(_, v)| !v.free_symbols().is_empty()) {
                return Err(with_letters(counts));
            }
            match valid(&values, counts)? {
                Some(true) => kept.push(item),
                Some(false) => dropped = true,
                None => return unsupported(msg!("cas.boundUndecided")),
            }
            continue;
        }
        match &item {
            Expr::Call { name, .. }
                if name == WHEN && item.free_symbols().iter().any(|s| vars.contains(s)) =>
            {
                return Err(with_letters(counts));
            }
            _ if let [var] = vars
                && counts.iter().any(|c| without_whole(&item, var, &c.bound)) => {}
            _ => kept.push(item),
        }
    }
    if kept.is_empty() && dropped {
        return Err(none_whole(counts));
    }
    // Løsningene i et intervall er tallene der `2n` er helt, ikke bare de hele: det må stå.
    let interval =
        |e: &Expr| matches!(e, Expr::Relation { .. } | Expr::Binary { op: BinaryOp::And, .. });
    let told = counts
        .iter()
        .filter(|c| c.least.is_none() && !matches!(c.bound, Expr::Symbol(_)))
        .filter(|_| kept.iter().any(interval))
        .map(|c| whole_number(c.bound.clone()))
        .collect();
    Ok(crate::with_conditions(Expr::List(kept), told))
}

/// `NLøs`: tilnærmede løsninger der antallet er gyldig. `NLøs` tar ikke imot grensen som
/// betingelse, så røttene sjekkes etterpå (`n = -11` tas bort). En rot nær et helt tall godtas
/// bare når det hele tallet passer eksakt i `equation` (runde 2: L2-G-6), og vises da som det
/// hele tallet.
pub(super) fn whole_numeric(
    result: Expr,
    vars: &[String],
    counts: &[Count],
    equation: &Expr,
    conditions: &[Expr],
) -> Result<Expr> {
    let Expr::List(items) = result else { return Ok(result) };
    let system = items.iter().any(|i| matches!(i, Expr::List(_)));
    let [var] = vars else { return whole_system(items, vars, counts) };
    if system {
        return whole_system(items, vars, counts);
    }
    let mut kept = Vec::new();
    let mut dropped = false;
    for item in items {
        if let Expr::Equation { lhs, rhs } = &item
            && matches!(&**lhs, Expr::Symbol(s) if s == var)
        {
            if !rhs.free_symbols().is_empty() {
                return Err(with_letters(counts));
            }
            let v = eval_f64(rhs, &EmptyEnv).map_err(|_| CasError::CannotSolve)?;
            let Some(m) = exact_near(var, v, counts, conditions) else {
                dropped = true;
                continue;
            };
            if valid(&[(var, &m)], counts)? != Some(true) {
                dropped = true;
                continue;
            }
            let holds = match crate::substitute(equation, var, &m) {
                Ok(e @ (Expr::Equation { .. } | Expr::Relation { .. })) => crate::decide(&e),
                _ => None,
            };
            match holds {
                Some(true) => kept.push(Expr::equation(Expr::symbol(var), m)),
                Some(false) => dropped = true,
                // Kan ikke avgjøres eksakt: roten står som den er, med ≈.
                None => kept.push(item),
            }
        } else {
            kept.push(item);
        }
    }
    if kept.is_empty() && dropped {
        return Err(none_whole(counts));
    }
    Ok(Expr::List(kept))
}

/// `NLøs` av et system: hver løsning er et sett tall. Et tall som bare er nær et helt tall, kan
/// være det hele tallet med avrunding, og da avgjøres det ikke.
fn whole_system(items: Vec<Expr>, vars: &[String], counts: &[Count]) -> Result<Expr> {
    for item in &items {
        let Expr::List(parts) = item else { continue };
        let values = count_values(parts, vars);
        for c in counts {
            let bound = values
                .iter()
                .try_fold(c.bound.clone(), |b, (var, value)| crate::substitute(&b, var, value))?;
            let Ok(v) = eval_f64(&bound, &EmptyEnv) else { continue };
            if v.fract() != 0.0 && (v - v.round()).abs() <= 1e-6 * v.abs().max(1.0) {
                return unsupported(msg!("cas.boundUndecided"));
            }
        }
    }
    whole(Expr::List(items), vars, counts)
}

/// Den eksakte verdien av `var` nær roten `v` der den første grensen er et helt tall: `n = 5` for
/// grensen `n`, `n = 11/2` for grensen `2n` når 2n ≈ 11. Av flere kandidater gjelder den nærmeste
/// som ikke bryter søkebetingelsene (`0 ≤ n ≤ 1`; rettingsrunde 2: ±10^-7 ligger begge nær 10^-7).
/// `None` når grensen ikke er nær et helt tall der, eller verdien ikke kan finnes eksakt.
fn exact_near(var: &str, v: f64, counts: &[Count], conditions: &[Expr]) -> Option<Expr> {
    let near = |x: f64| x.abs() < 1e15 && (x - x.round()).abs() <= 1e-9 * x.abs().max(1.0);
    let at_v = |e: &Expr| {
        let point = Expr::Number(setika_expr::Number::decimal(v)?);
        eval_f64(&crate::substitute(e, var, &point).ok()?, &EmptyEnv).ok()
    };
    let allowed = |x: &Expr| {
        conditions.iter().all(|c| {
            crate::substitute(c, var, x).map_or(true, |c| crate::decide(&c) != Some(false))
        })
    };
    let candidates = match counts.first() {
        None => vec![Expr::int(v.round() as i64)].into_iter().filter(|_| near(v)).collect(),
        Some(c) => {
            let b = at_v(&c.bound).filter(|b| near(*b))?;
            let target = Expr::int(b.round() as i64);
            if matches!(&c.bound, Expr::Symbol(s) if s == var) {
                vec![target]
            } else {
                crate::solve(&Expr::equation(c.bound.clone(), target), &[var.to_owned()])
                    .ok()?
                    .into_iter()
                    .filter_map(|s| match s {
                        Solution::Values { values, exact: true, conditions }
                            if conditions.is_empty() =>
                        {
                            match values.as_slice() {
                                [(name, x)] if name == var => Some(x.clone()),
                                _ => None,
                            }
                        }
                        _ => None,
                    })
                    .collect::<Vec<_>>()
            }
        }
    };
    candidates
        .into_iter()
        .filter_map(|x| eval_f64(&x, &EmptyEnv).ok().map(|f| ((f - v).abs(), x)))
        .filter(|(d, x)| *d <= 1e-6 * v.abs().max(1.0) && allowed(x))
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .map(|(_, x)| x)
}
