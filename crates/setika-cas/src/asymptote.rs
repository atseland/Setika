//! `Asymptote(f)`: de loddrette, vannrette og skrå asymptotene til en funksjon, eksakt.
//!
//! Loddrette asymptoter leses av kandidatene funksjonen er skrevet med: nullpunktene til
//! nevnere, til grunntall med negativ eksponent og til argumentet i `ln` og `log`. Hver kandidat
//! kontrolleres med de ensidige grensene (grensemotoren), så en forkortet faktor (`(x² − 1)/(x − 1)`
//! i `x = 1`) ikke gir en asymptote. En kandidat som bare er funnet numerisk (`x³ − x − 1`), er
//! avrundet og settes i nullpunktet først ([`calculus::settled_at`]); kan den ikke avgjøres, sier
//! svaret det i stedet for å utelate den. Vannrette og skrå asymptoter leses av grensene mot ±∞;
//! skrå er `y = m·x + b` med `m = lim f/x` og `b = lim (f − m·x)`.
//!
//! En oppgitt definisjonsmengde gjelder: bare siden av en kandidat som ligger i mengden
//! undersøkes, og ±∞ bare når mengden går dit.

use setika_expr::domain::{self, Bound};
use setika_expr::{BinaryOp, Constant, EmptyEnv, Expr, UnaryOp, eval_f64, msg};

use crate::analysis::domain::given_domain;
use crate::error::{CasError, Result, invalid, unsupported};
use crate::{budget, calculus, convert};

/// Funksjoner som er uendelig mange ganger uendelig store: asymptotene deres er en familie
/// (se [`periodic_families`]).
const PERIODIC_POLES: [&str; 4] = ["tan", "cot", "sec", "csc"];

pub(crate) fn asymptotes(f: &Expr, var: &str) -> Result<Expr> {
    let found = find(f, var);
    // Et ukjent tall (`a` i `(2x + a)/(x - 3)`) kan ikke prøves som kandidat for en loddrett
    // asymptote, og nevneren `x^2 + a^2` har ikke nullpunkter som kan regnes ut; da peker meldingen
    // på `Grense(f(x); ∞)`, som klarer parametre. Funksjoner der utregningen lykkes
    // (`a + 1/(x^2 + 1)`) svarer som før.
    let stopped = matches!(found, Err(CasError::Eval(_) | CasError::CannotSolve));
    match unknown(crate::function::body(f)?, var) {
        Some(name) if stopped => with_parameters(&name),
        _ => found,
    }
}

/// Et ukjent tall i funksjonen, utenom den variable.
fn unknown(body: &Expr, var: &str) -> Option<String> {
    body.free_symbols().into_iter().find(|s| s != var)
}

fn with_parameters<T>(name: &str) -> Result<T> {
    unsupported(msg!("cas.asymptoteParameters", name = name))
}

fn find(f: &Expr, var: &str) -> Result<Expr> {
    let body = crate::function::body(f)?;
    let (low, high) = given_ends(f, var)?;
    // Uendelig mange poler (`tan`) har ingen liste; en avgrenset definisjonsmengde har bare de i den.
    let range = low.zip(high);
    // Uten avgrenset mengde blir polene til `tan`, `cot`, `sec` og `csc` en familie
    // `x = π/2 + kπ` (E62 (2)); de andre kandidatene leses som før.
    let periodic = range.is_none() && has_periodic_poles(body, var);
    if periodic && (low.is_some() || high.is_some()) {
        return unsupported(msg!("cas.asymptotePeriodic"));
    }
    let (families, used) =
        if periodic { periodic_families(body, var)? } else { (Vec::new(), Vec::new()) };
    let mut vertical = Vec::new();
    for Candidate { at: candidate, exact } in candidates(body, var, range, &used)? {
        let at = number(&candidate)?;
        let inside = low.is_none_or(|l| at >= l) && high.is_none_or(|h| at <= h);
        let right = inside && high.is_none_or(|h| at < h);
        let left = inside && low.is_none_or(|l| at > l);
        let sides = [(right, true), (left, false)];
        let (mut infinite, mut undecided) = (false, false);
        for (wanted, above) in sides {
            if !wanted {
                continue;
            }
            if exact {
                infinite |= side_is_infinite(body, var, &candidate, above)?;
            } else {
                match side_is_infinite_nearby(body, var, &candidate, above)? {
                    Some(found) => infinite |= found,
                    None => undecided = true,
                }
            }
        }
        // Uendelig fra én side er nok. Ellers må begge sidene være avgjort.
        if undecided && !infinite {
            return cannot_decide(body, var, at);
        }
        if infinite && !vertical.iter().any(|(v, _): &(f64, Expr)| (v - at).abs() <= 1e-12) {
            // Bare en kandidat som blir med i svaret, gjør det tilnærmet.
            if !exact {
                budget::mark_approximated();
            }
            vertical.push((at, candidate));
        }
    }
    vertical.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut out: Vec<Expr> =
        vertical.into_iter().map(|(_, c)| Expr::equation(Expr::symbol(var), c)).collect();
    out.extend(families);
    let infinity = || Expr::Constant(Constant::Infinity);
    let mut lines: Vec<Expr> = Vec::new();
    let ends = [(low.is_none(), Expr::negate(infinity())), (high.is_none(), infinity())];
    for (open, point) in ends {
        if let Some(line) = open.then(|| line_towards(body, var, &point)).transpose()?.flatten()
            && !lines.iter().any(|l| crate::same_value(l, &line))
        {
            lines.push(line);
        }
    }
    out.extend(lines.into_iter().map(|l| Expr::equation(Expr::symbol("y"), l)));
    Ok(Expr::List(out))
}

/// Endene av den oppgitte definisjonsmengden som tall. `None` på en side som ikke har noen ende.
fn given_ends(f: &Expr, var: &str) -> Result<(Option<f64>, Option<f64>)> {
    let Some(given) = given_domain(f) else { return Ok((None, None)) };
    let Ok(bounds) = domain::bounds(given, var) else {
        return unsupported(msg!("cas.asymptoteDomain"));
    };
    let value = |b: Option<Bound>| b.map(|b| number(&b.value)).transpose();
    Ok((value(bounds.lower)?, value(bounds.upper)?))
}

fn number(e: &Expr) -> Result<f64> {
    match eval_f64(e, &EmptyEnv) {
        Ok(v) if v.is_finite() => Ok(v),
        _ => invalid(msg!("cas.expectedNumber")),
    }
}

fn is_infinite(e: &Expr) -> bool {
    match e {
        Expr::Constant(Constant::Infinity) => true,
        Expr::Unary { op: UnaryOp::Neg, expr } => is_infinite(expr),
        _ => false,
    }
}

fn mentions_call(e: &Expr, var: &str, names: &[&str]) -> bool {
    match e {
        Expr::Call { name, .. } if names.contains(&name.as_str()) && e.mentions(var) => true,
        other => other.children().into_iter().any(|c| mentions_call(c, var, names)),
    }
}

/// Har funksjonen uendelig mange mulige poler: `tan`, `cot`, `sec` eller `csc`, eller `sin` eller
/// `cos` der funksjonen kan bli uendelig stor (`1/cos(2x)`)?
fn has_periodic_poles(e: &Expr, var: &str) -> bool {
    let mut parts = Vec::new();
    singular_parts(e, var, &mut parts);
    mentions_call(e, var, &PERIODIC_POLES) || parts.iter().any(|p| periodic_part(p, var))
}

/// En del med `sin` eller `cos` av den variable, som kan være null i uendelig mange punkter
/// (`cos(2x)`, `1 + sin(x)`).
fn periodic_part(part: &Expr, var: &str) -> bool {
    mentions_call(part, var, &["sin", "cos"])
}

/// En mulig loddrett asymptote. `exact` er usant for et nullpunkt funnet numerisk.
struct Candidate {
    at: Expr,
    exact: bool,
}

/// Stedene funksjonen kan ha en loddrett asymptote: nullpunktene til nevnere, til grunntall med
/// negativ eksponent og til argumentet i logaritmer, uten de som er like.
fn candidates(
    body: &Expr,
    var: &str,
    range: Option<(f64, f64)>,
    used: &[Expr],
) -> Result<Vec<Candidate>> {
    let mut parts = Vec::new();
    singular_parts(body, var, &mut parts);
    parts.retain(|p| !used.contains(p));
    let mut found: Vec<Candidate> = Vec::new();
    // Den samme roten fra to deler står én gang, eksakt om en av dem ga den eksakt. En rot med et
    // ukjent tall (`x = a` for `1/(x - a)`) kan ikke prøves, og skal ikke utelates uten beskjed.
    let mut add = |at: Expr, exact: bool| -> Result<()> {
        let v = match (number(&at), at.free_symbols().first()) {
            (Ok(v), _) => v,
            (Err(_), Some(name)) => return with_parameters(name),
            (Err(_), None) => return Ok(()),
        };
        match found.iter_mut().find(|f| {
            let near = if exact && f.exact { 1e-12 } else { 1e-11 * v.abs().max(1.0) };
            number(&f.at).is_ok_and(|w| (v - w).abs() <= near)
        }) {
            Some(same) if exact && !same.exact => *same = Candidate { at, exact },
            Some(_) => {}
            None => found.push(Candidate { at, exact }),
        }
        Ok(())
    };
    for part in parts {
        // En avgrenset mengde søkes numerisk, også der delen har eksakte nullpunkter: `x = 2` ble
        // `x ≈ 2`, og `sqrt(2)` som flyttall ga ingen pol i det hele tatt (#184). Har delen en
        // komplett eksakt liste uten avgrensning, brukes den; `find` tar bort dem utenfor.
        if range.is_some()
            && let Some(exact) = exact_roots(&part, var)
        {
            exact.into_iter().try_for_each(|at| add(at, true))?;
            continue;
        }
        let before = budget::peek_approximated();
        let roots = match crate::roots_found(&part, var, range) {
            Ok(found) => found,
            // Ingen nullpunkter i det oppgitte intervallet: ingen kandidater fra denne delen.
            Err(CasError::Unsupported(m)) if m.code == "cas.noSolutionInInterval" => continue,
            Err(e) => return Err(e),
        };
        budget::set_approximated(before);
        for root in roots {
            add(root.to_expr()?, root.exact)?;
        }
    }
    Ok(found)
}

/// Nullpunktene til `part` på hele tallinja som tall, når motoren fant dem eksakt og lista er
/// komplett (ikke søkt, ikke tilnærmet, ingen familie). Ellers `None`, og merkene er som før.
fn exact_roots(part: &Expr, var: &str) -> Option<Vec<Expr>> {
    let (approx, caveat) = (budget::peek_approximated(), budget::peek_caveat());
    let roots = crate::roots(part, var, None);
    let clean = budget::peek_approximated() == approx && !budget::peek_caveat().searched;
    budget::set_approximated(approx);
    budget::set_caveat(caveat);
    let roots = roots.ok().filter(|_| clean)?;
    roots
        .into_iter()
        .map(|e| match e {
            Expr::Equation { rhs, .. } if number(&rhs).is_ok() => Some(*rhs),
            _ => None,
        })
        .collect()
}

/// Familiene av loddrette asymptoter fra delene med `sin` og `cos` (polene til `tan`, `cot`, `sec`
/// og `csc`, og nevnere som `1 + sin(x)`), som `Når(x = π/2 + kπ, Heltall(k))`, og delene som ga
/// en familie. Familien avgjøres for hver k ([`split_periodic`]): medlemmene der en algebraisk del
/// er null eller har en pol, prøves hver for seg og står som unntak `k ≠ n` når de ikke er
/// asymptoter; de andre prøves med noen medlemmer nær null. Er alle uendelige, står familien; er
/// ingen det, er polene hevet (`tan(x)·cos(x)`). Blandet, eller en grense som ikke kan avgjøres,
/// gir feilkoden. En del uten familie (`x + sin(x)`) leses som andre kandidater.
fn periodic_families(body: &Expr, var: &str) -> Result<(Vec<Expr>, Vec<Expr>)> {
    fn periodic<T>() -> Result<T> {
        unsupported(msg!("cas.asymptotePeriodic"))
    }
    // Uendelig fra minst én side. En side uten grense (svingninger, eller utenfor
    // definisjonsmengden der motoren ikke ser det) avgjør ingenting alene: er heller ikke den
    // andre siden uendelig, kan medlemmet ikke avgjøres, og kallet gir feilkoden.
    let infinite_at = |at: &Expr| {
        let mut unknown = false;
        for above in [true, false] {
            // Bare svaret ja/nei brukes, så et numerisk kontrollert grensetall gjør ikke
            // familien tilnærmet.
            let before = budget::peek_approximated();
            let limit = crate::limit_side(body, var, at, Some(above));
            budget::set_approximated(before);
            match limit {
                Ok(value) if is_infinite(&value) => return Ok(true),
                Ok(_) | Err(CasError::Undefined) => {}
                Err(CasError::Unsupported(m)) if m.code == "cas.limitNoDomain" => {}
                Err(CasError::NoLimit) => unknown = true,
                Err(_) => return periodic(),
            }
        }
        if unknown { periodic() } else { Ok(false) }
    };
    let mut parts = Vec::new();
    singular_parts(body, var, &mut parts);
    let (mut out, mut used): (Vec<Expr>, Vec<Expr>) = (Vec::new(), Vec::new());
    let vars = [var.to_owned()];
    for part in parts.into_iter().filter(|p| periodic_part(p, var)) {
        let equation = Expr::equation(part.clone(), Expr::int(0));
        let plain_call = matches!(&part, Expr::Call { .. });
        let mut found = match crate::solve(&equation, &vars) {
            Ok(found) => found,
            Err(_) if plain_call => return periodic(),
            Err(_) => continue,
        };
        crate::angle::mark_periodic(&mut found, &equation, &vars);
        let family = |s: &crate::solve::Solution| {
            matches!(s, crate::solve::Solution::Values { conditions, .. }
                if crate::angle::parameter(conditions).is_some())
        };
        if !found.iter().any(family) {
            if plain_call {
                return periodic();
            }
            continue;
        }
        if !found.iter().all(family) {
            return periodic();
        }
        used.push(part);
        for solution in found {
            let crate::solve::Solution::Values { values, conditions, .. } = &solution else {
                return periodic();
            };
            let (Some(k), [(_, value)]) = (crate::angle::parameter(conditions), values.as_slice())
            else {
                return periodic();
            };
            let member = |n: i64| crate::substitute(value, k, &Expr::int(n));
            // F1: fem prøvemedlemmer avgjør bare de delene som gjentar seg; et unntak kan bare
            // ligge i et nullpunkt eller en pol for resten (`x - 3π` i `(x - 3π)/sin(x)`).
            let step = crate::simplify(&Expr::binary(BinaryOp::Sub, member(1)?, member(0)?))?;
            let mut points = Vec::new();
            let period = Expr::binary(BinaryOp::Mul, Expr::int(2), step.clone());
            if step.mentions(k) || !split_periodic(body, var, &period, true, &mut points) {
                return periodic();
            }
            let (start, spacing) = (number(&member(0)?)?, number(&step)?);
            let mut special = Vec::new();
            for point in &points {
                let n = ((number(point)? - start) / spacing).round();
                if n.abs() > 1e9 {
                    continue;
                }
                let n = n as i64;
                match crate::decide(&Expr::equation(member(n)?, point.clone())) {
                    Some(true) if !special.contains(&n) => special.push(n),
                    Some(_) => {}
                    None => return periodic(),
                }
            }
            let mut infinite = 0;
            let samples: Vec<i64> = (-4..=4).filter(|n| !special.contains(n)).take(5).collect();
            for &n in &samples {
                if infinite_at(&member(n)?)? {
                    infinite += 1;
                }
            }
            if infinite == 0 {
                continue;
            }
            if infinite != samples.len() {
                return periodic();
            }
            let mut exceptions = Vec::new();
            for &n in &special {
                if !infinite_at(&member(n)?)? {
                    exceptions.push(n);
                }
            }
            exceptions.sort_unstable();
            let mut solution = solution.clone();
            if let crate::solve::Solution::Values { conditions, .. } = &mut solution {
                let k = Expr::symbol(k);
                conditions.extend(
                    exceptions
                        .into_iter()
                        .map(|n| Expr::relation(setika_expr::RelOp::Ne, k.clone(), Expr::int(n))),
                );
            }
            let written = solution.to_expr();
            if !out.contains(&written) {
                out.push(written);
            }
        }
    }
    Ok((out, used))
}

/// Kan oppførselen i hvert medlem av en familie leses av noen få medlemmer, når `period` er to
/// ganger avstanden mellom medlemmene?
/// Ja når funksjonen er bygd av deler som gjentar seg (med perioden eller to ganger den, med
/// eller uten skiftet fortegn) og algebraiske deler uten `sin` og `cos` (`x - 3π`, `1/x`), satt
/// sammen med `·` og `/`, eller med `+` helt ytterst. Da kan bare nullpunktene og polene til de
/// algebraiske delene være unntak, og de legges i `points`. Noe annet (`x·tan(x) − 3π·tan(x)`,
/// `ln(x)·tan(x)`) gir `false`, og kallet svarer med en feilkode heller enn å gjette.
fn split_periodic(e: &Expr, var: &str, period: &Expr, top: bool, points: &mut Vec<Expr>) -> bool {
    if repeats(e, var, period) {
        return true;
    }
    if algebraic(e, var) {
        let mut parts = vec![e.clone()];
        singular_parts(e, var, &mut parts);
        for part in parts {
            // Hver rot kontrolleres som eksakt under, så et numerisk søk underveis merker ikke svaret.
            let before = budget::peek_approximated();
            let found = crate::roots_found(&part, var, None);
            budget::set_approximated(before);
            let Ok(found) = found else { return false };
            for root in found {
                let Ok(value) = root.to_expr() else { return false };
                if !root.exact || root.param.is_some() || number(&value).is_err() {
                    return false;
                }
                points.push(value);
            }
        }
        return true;
    }
    match e {
        Expr::Binary { op: BinaryOp::Mul | BinaryOp::Div, lhs, rhs } => {
            split_periodic(lhs, var, period, false, points)
                && split_periodic(rhs, var, period, false, points)
        }
        Expr::Unary { op: UnaryOp::Neg, expr } => split_periodic(expr, var, period, top, points),
        Expr::Binary { op: BinaryOp::Pow, lhs, rhs } if matches!(**rhs, Expr::Number(_)) => {
            split_periodic(lhs, var, period, false, points)
        }
        // Et ledd som er endelig der de andre er uendelige, endrer ikke en asymptote; bare
        // polene til de algebraiske leddene (`tan(x) + 1/(x - π/2)`) kan være unntak.
        // Hvert ledd må gjenta seg eller være algebraisk: `x/sin(x) − 3π/sin(x)` er
        // `(x − 3π)/sin(x)`, med et unntak ingen av leddene viser alene.
        Expr::Binary { op: BinaryOp::Add | BinaryOp::Sub, lhs, rhs } if top => {
            [lhs, rhs].into_iter().all(|term| {
                matches!(**term, Expr::Binary { op: BinaryOp::Add | BinaryOp::Sub, .. })
                    && split_periodic(term, var, period, true, points)
                    || repeats(term, var, period)
                    || (algebraic(term, var) && split_periodic(term, var, period, false, points))
            })
        }
        _ => false,
    }
}

/// Gjentar uttrykket seg med perioden `period`? Avgjort av formen: hver forekomst av den variable
/// står i `sin`, `cos`, `tan`, `cot`, `sec` eller `csc` av et lineært argument `a·x + b`, der
/// `a·period` er et helt antall perioder for funksjonen. Andre funksjoner av et slikt uttrykk
/// (`ln(cos(x))`) gjentar seg også.
fn repeats(e: &Expr, var: &str, period: &Expr) -> bool {
    if !e.mentions(var) {
        return true;
    }
    match e {
        Expr::Call { name, args } if TRIGONOMETRIC.contains(&name.as_str()) => {
            let [argument] = args.as_slice() else { return false };
            let own = if matches!(name.as_str(), "tan" | "cot") { 1 } else { 2 };
            linear(argument, var)
                && slope(argument, var).is_some_and(|a| {
                    let turns = Expr::binary(
                        BinaryOp::Div,
                        Expr::binary(BinaryOp::Mul, a, period.clone()),
                        Expr::binary(BinaryOp::Mul, Expr::int(own), Expr::Constant(Constant::Pi)),
                    );
                    crate::simplify(&turns).is_ok_and(|t| integer(&t))
                })
        }
        Expr::Symbol(_) => false,
        Expr::Call { .. } | Expr::Binary { .. } | Expr::Unary { .. } => {
            e.children().into_iter().all(|c| repeats(c, var, period))
        }
        _ => false,
    }
}

const TRIGONOMETRIC: [&str; 6] = ["sin", "cos", "tan", "cot", "sec", "csc"];

/// Er uttrykket `a·x + b` med tall `a` og `b`, skrevet med `+`, `−` og tallfaktorer?
fn linear(e: &Expr, var: &str) -> bool {
    match e {
        _ if !e.mentions(var) => true,
        Expr::Symbol(_) => true,
        Expr::Binary { op: BinaryOp::Add | BinaryOp::Sub, lhs, rhs } => {
            linear(lhs, var) && linear(rhs, var)
        }
        Expr::Binary { op: BinaryOp::Mul, lhs, rhs } => {
            (!lhs.mentions(var) && linear(rhs, var)) || (!rhs.mentions(var) && linear(lhs, var))
        }
        Expr::Binary { op: BinaryOp::Div, lhs, rhs } => !rhs.mentions(var) && linear(lhs, var),
        Expr::Unary { op: UnaryOp::Neg, expr } => linear(expr, var),
        _ => false,
    }
}

/// Stigningstallet `a` i et lineært argument: verdien i 1 minus verdien i 0.
fn slope(e: &Expr, var: &str) -> Option<Expr> {
    let at = |v: i64| crate::substitute(e, var, &Expr::int(v)).ok();
    crate::simplify(&Expr::binary(BinaryOp::Sub, at(1)?, at(0)?)).ok()
}

/// Et uttrykk uten andre funksjoner av den variable enn `exp` og heltallspotenser: endelig og
/// kontinuerlig utenom nullpunktene til nevnerne.
fn algebraic(e: &Expr, var: &str) -> bool {
    match e {
        Expr::Call { name, args } => {
            !e.mentions(var) || (name == "exp" && args.iter().all(|a| algebraic(a, var)))
        }
        Expr::Binary { op: BinaryOp::Pow, lhs, rhs } if rhs.mentions(var) => {
            matches!(**lhs, Expr::Constant(Constant::E)) && algebraic(rhs, var)
        }
        Expr::Binary { op: BinaryOp::Pow, lhs, rhs } => integer(rhs) && algebraic(lhs, var),
        Expr::Binary {
            op: BinaryOp::Add | BinaryOp::Sub | BinaryOp::Mul | BinaryOp::Div, ..
        }
        | Expr::Unary { op: UnaryOp::Neg, .. }
        | Expr::Symbol(_)
        | Expr::Number(_)
        | Expr::Constant(_) => e.children().into_iter().all(|c| algebraic(c, var)),
        _ => false,
    }
}

fn integer(e: &Expr) -> bool {
    match e {
        Expr::Number(n) => n.to_rational().is_some_and(|r| r.is_integer()),
        Expr::Unary { op: UnaryOp::Neg, expr } => integer(expr),
        _ => false,
    }
}

/// Deluttrykkene som er null der funksjonen kan bli uendelig stor.
fn singular_parts(e: &Expr, var: &str, out: &mut Vec<Expr>) {
    let negative = |e: &Expr| match e {
        Expr::Number(n) => n.is_negative(),
        Expr::Unary { op: UnaryOp::Neg, .. } => true,
        _ => false,
    };
    match e {
        Expr::Binary { op: BinaryOp::Div, rhs, .. } if rhs.mentions(var) => {
            out.push((**rhs).clone());
        }
        Expr::Binary { op: BinaryOp::Pow, lhs, rhs } if negative(rhs) && lhs.mentions(var) => {
            out.push((**lhs).clone());
        }
        // `(1 + 1/x)^x` går mot ∞ der grunntallet går mot 0 og eksponenten er negativ (x → −1⁻).
        Expr::Binary { op: BinaryOp::Pow, lhs, rhs } if lhs.mentions(var) && rhs.mentions(var) => {
            out.push((**lhs).clone());
        }
        // Polene til `tan` og `sec` er nullpunktene til `cos`; til `cot` og `csc` til `sin`.
        Expr::Call { name, args } if PERIODIC_POLES.contains(&name.as_str()) => {
            let base = if matches!(name.as_str(), "tan" | "sec") { "cos" } else { "sin" };
            if let Some(argument) = args.first().filter(|a| a.mentions(var)) {
                out.push(Expr::call(base, vec![argument.clone()]));
            }
        }
        Expr::Call { name, args } if matches!(name.as_str(), "ln" | "lg" | "log") => {
            if let Some(argument) = args.last().filter(|a| a.mentions(var)) {
                out.push(argument.clone());
            }
        }
        _ => {}
    }
    for child in e.children() {
        singular_parts(child, var, out);
    }
}

/// Er grensen fra den ene siden mot `point` uendelig? En side funksjonen ikke er definert på,
/// og en grense som ikke finnes (svingninger), er ikke en asymptote.
fn side_is_infinite(body: &Expr, var: &str, point: &Expr, above: bool) -> Result<bool> {
    // Bare ja/nei brukes: et numerisk kontrollert grensetall gjør ikke asymptoten tilnærmet.
    let before = budget::peek_approximated();
    let limit = crate::limit_side(body, var, point, Some(above));
    budget::set_approximated(before);
    match limit {
        Ok(value) => Ok(is_infinite(&value)),
        // «Ikke definert» fra grensemotoren sier ikke at asymptoten mangler.
        Err(CasError::Undefined) => cannot_decide(body, var, number(point)?),
        Err(e) if outside_domain(&e) => Ok(false),
        Err(e) => Err(e),
    }
}

/// Som [`side_is_infinite`] når `point` er et nullpunkt funnet numerisk. `None` når det ikke kan
/// avgjøres, også der grensen ikke finnes: det numeriske søket skiller ikke de to.
fn side_is_infinite_nearby(
    body: &Expr,
    var: &str,
    point: &Expr,
    above: bool,
) -> Result<Option<bool>> {
    let at = convert::from_expr(point)?;
    let before = budget::peek_approximated();
    let limit = calculus::settled_at(&convert::from_expr(body)?, var, &at)
        .and_then(|f| f.map(|f| calculus::limit_from(&f, var, &at, above)).transpose());
    budget::set_approximated(before);
    match limit {
        Ok(Some((value, _))) => Ok(Some(calculus::is_infinite(&value))),
        Err(CasError::Unsupported(m)) if m.code == "cas.limitNoDomain" => Ok(Some(false)),
        Err(CasError::TooLarge) => Err(CasError::TooLarge),
        Ok(None) | Err(_) => Ok(None),
    }
}

/// Feilen når en kandidat ikke kan avgjøres: en asymptote utelates aldri uten beskjed.
fn cannot_decide<T>(body: &Expr, var: &str, at: f64) -> Result<T> {
    if let Some(name) = unknown(body, var) {
        return with_parameters(&name);
    }
    let at = setika_expr::format::round_significant(at, 4);
    unsupported(msg!("cas.asymptoteUndecided", name = var, at = at))
}

/// Grensemotoren sier at funksjonen ikke finnes der (`ln(x)` mot −∞), eller at grensen ikke finnes.
fn outside_domain(error: &CasError) -> bool {
    match error {
        CasError::Undefined | CasError::NoLimit => true,
        CasError::Unsupported(m) => m.code == "cas.limitNoDomain",
        _ => false,
    }
}

/// Høyresiden `y = …` av den vannrette eller skrå asymptoten mot `point` (±∞), om det finnes en.
fn line_towards(body: &Expr, var: &str, point: &Expr) -> Result<Option<Expr>> {
    // Et numerisk forsøk på en grense som ikke finnes (`tan(x) + x` mot ∞) gjør ikke resten av
    // svaret tilnærmet; bare en linje som brukes, tar med seg merket.
    let before = budget::peek_approximated();
    let line = line_found(body, var, point);
    if !matches!(line, Ok(Some(_))) {
        budget::set_approximated(before);
    }
    line
}

fn line_found(body: &Expr, var: &str, point: &Expr) -> Result<Option<Expr>> {
    let limit = |e: &Expr| match crate::limit_side(e, var, point, None) {
        // Grensen kommer an på det ukjente tallet (`a·x + 1/x`): ett svar per tilfelle er ikke en
        // linje.
        Ok(Expr::List(cases)) => {
            with_parameters(&cases.iter().find_map(|c| unknown(c, var)).unwrap_or_default())
        }
        Ok(v) => Ok(Some(v)),
        Err(e) if outside_domain(&e) => Ok(None),
        Err(e) => Err(e),
    };
    let Some(level) = limit(body)? else { return Ok(None) };
    if !is_infinite(&level) {
        return Ok(Some(level));
    }
    let x = Expr::symbol(var);
    let Some(slope) = limit(&Expr::binary(BinaryOp::Div, body.clone(), x.clone()))? else {
        return Ok(None);
    };
    if is_infinite(&slope) || slope == Expr::int(0) {
        return Ok(None);
    }
    let rest = Expr::binary(
        BinaryOp::Sub,
        body.clone(),
        Expr::binary(BinaryOp::Mul, slope.clone(), x.clone()),
    );
    let Some(offset) = limit(&rest)? else { return Ok(None) };
    if is_infinite(&offset) {
        return Ok(None);
    }
    let line = Expr::binary(BinaryOp::Add, Expr::binary(BinaryOp::Mul, slope, x), offset);
    crate::simplify(&line).map(Some)
}
