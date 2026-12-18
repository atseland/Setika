//! Fordelingskommandoer i CAS-radene (`Binomisk(10, 0.5, 3, sann)` o.l.): den symbolske motoren
//! kjenner dem ikke, så de regnes ut numerisk her.

use setika_expr::{BinaryOp, Expr, Message, UnaryOp, msg};
use setika_geo::Construction;
use setika_num::{DistributionCommand, distribution_command};

use super::model;
use crate::CasMode;

fn uses_distribution(expr: &Expr) -> bool {
    matches!(expr, Expr::Call { name, args }
        if distribution_command(name).is_some_and(|c| c.accepts(args.len())))
        || expr.children().into_iter().any(uses_distribution)
}

/// Feilen for den første fordelingskommandoen i uttrykket der `kumulativ` er skrevet som et tall
/// (`Binomisk(10, 0.3, 3, 4)`, E24), også inne i andre uttrykk.
fn flag_error(expr: &Expr) -> Option<Message> {
    if let Expr::Call { name, args } = expr
        && let Some(message) = distribution_command(name).and_then(|c| c.flag_error(name, args))
    {
        return Some(message);
    }
    expr.children().into_iter().find_map(flag_error)
}

/// Merknaden for den første punktsannsynligheten i uttrykket med en verdi som ikke er et heltall
/// (`Binomisk(10, 0.3, 2.5)` gir 0, R8).
pub(crate) fn fraction_note(expr: &Expr) -> Option<Message> {
    if let Expr::Call { name, args } = expr
        && let Some(note) = distribution_command(name).and_then(|c| c.fraction_note(name, args))
    {
        return Some(note);
    }
    expr.children().into_iter().find_map(fraction_note)
}

/// Ingen ukjente, bortsett fra sann og usann.
fn is_constant(expr: &Expr) -> bool {
    expr.free_symbols().iter().all(|n| matches!(n.as_str(), "true" | "false" | "sann" | "usann"))
}

/// Verdien av en CAS-rad med en fordelingskommando. Den symbolske motoren kjenner dem ikke, så
/// de regnes ut numerisk. `None` for andre rader og når raden ikke gir et tall. En fordelingskommando
/// med bare tall som argumenter, men feil antall eller parametre fordelingen avviser (`p = 1.3`,
/// `σ < 0`), gir en feilmelding i stedet for å bli stående uregnet.
pub(crate) fn cas_value(
    mode: CasMode,
    expr: &Expr,
    c: &Construction,
) -> Option<Result<Expr, Message>> {
    if let Some(message) = flag_error(expr) {
        return Some(Err(message));
    }
    if !matches!(mode, CasMode::Exact | CasMode::Numeric) {
        return None;
    }
    let (name, target) = match expr {
        Expr::Assign { name, params: None, pieces } => (Some(name), &pieces[0].value),
        other => (None, other),
    };
    if let Expr::Call { name: command, args } = target
        && let Some(found) = distribution_command(command)
        && !found.accepts(args.len())
        && args.iter().all(is_constant)
        // `Normal` er også normalvektoren i geometrien, som har sin egen forklaring.
        && !command.eq_ignore_ascii_case("Normal")
    {
        return Some(Err(msg!("prob.commandArity", name = command)));
    }
    if !uses_distribution(target) {
        return None;
    }
    // Binomisk og hypergeometrisk med tall som argumenter gir en kort brøk når den finnes, men
    // ikke i numerisk modus.
    if mode == CasMode::Exact
        && let Expr::Call { name: command, args } = target
        && let Some(found) = distribution_command(command)
        && found.accepts(args.len())
        && !args.iter().any(setika_cas::has_decimal)
        && let Some(simple) =
            args.iter().map(|a| setika_cas::simplify(a).ok()).collect::<Option<Vec<_>>>()
        && let Some(exact) = found.exact(&simple)
    {
        return Some(Ok(match name {
            Some(name) => Expr::assign(name.clone(), None, exact),
            None => exact,
        }));
    }
    let value = match tail_value(target, c)
        .map_or_else(|| exact_decimal(target).map_or_else(|| eval(target, c), Ok), Ok)
    {
        Ok(v) if v.is_finite() => v,
        // Udefinert, uendelig eller avvist: med bare tall som argumenter er det parametrene som er galt.
        _ => {
            return match target {
                Expr::Call { name: command, args }
                    if distribution_command(command).is_some() && is_constant(target) =>
                {
                    Some(Err(parameter_error(command, args, c)))
                }
                _ => None,
            };
        }
    };
    let number = full_number(value)?;
    Some(Ok(match name {
        Some(name) => Expr::assign(name.clone(), None, number),
        None => number,
    }))
}

/// Verdien av en sum der en kumulativ fordeling trekkes fra 1 (`1 - Binomisk(60, 0.5, 59, sann)`)
/// eller fra en kumulativ i samme fordeling (`Binomisk(…, 6, sann) - Binomisk(…, 2, sann)`), med
/// halen regnet direkte, så en liten sannsynlighet ikke blir 0 når to nesten like tall trekkes fra
/// hverandre. Det er slik panelet regner, og kommandoen panelet viser, gir da samme tall (R1).
/// `None` når summen ikke har noe slikt par; da gjelder vanlig utregning.
fn tail_value(e: &Expr, c: &Construction) -> Option<f64> {
    let mut paired = false;
    let value = stable(e, c, &mut paired)?;
    paired.then_some(value)
}

/// Et kumulativt fordelingskall med argumentene regnet ut.
fn cumulative(e: &Expr, c: &Construction) -> Option<(DistributionCommand, Vec<f64>)> {
    let Expr::Call { name, args } = e else { return None };
    let found = distribution_command(name).filter(|d| d.accepts(args.len()))?;
    let value = |a: &Expr| match a {
        Expr::Symbol(s) if matches!(s.as_str(), "sann" | "true") => Some(1.0),
        Expr::Symbol(s) if matches!(s.as_str(), "usann" | "false") => Some(0.0),
        a => eval(a, c).ok(),
    };
    let values = args.iter().map(value).collect::<Option<Vec<f64>>>()?;
    found.upper(&values)?;
    Some((found, values))
}

#[expect(clippy::float_cmp, reason = "leddet 1 står skrevet som tallet 1")]
fn stable(e: &Expr, c: &Construction, paired: &mut bool) -> Option<f64> {
    match e {
        Expr::Binary { op: BinaryOp::Add | BinaryOp::Sub, .. } => {
            let mut terms = Vec::new();
            flatten(e, 1.0, &mut terms);
            let calls: Vec<_> = terms.iter().map(|(_, t)| cumulative(t, c)).collect();
            let mut used = vec![false; terms.len()];
            let mut sum = 0.0;
            for (i, (sign, _)) in terms.iter().enumerate() {
                let Some((command, args)) = calls[i].as_ref().filter(|_| *sign < 0.0) else {
                    continue;
                };
                let parameters = usize::from(command.family().parameters());
                let value = parameters;
                // F(b) − F(a) i samme fordeling: P(X > a) − P(X > b) når F(a) er nær 1.
                let partner = (0..terms.len()).find(|&j| {
                    !used[j]
                        && terms[j].0 > 0.0
                        && calls[j].as_ref().is_some_and(|(other, other_args)| {
                            other == command
                                && other_args.len() == args.len()
                                && other_args[..parameters] == args[..parameters]
                                && other_args[value] >= args[value]
                        })
                });
                if let Some(j) = partner
                    && command.evaluate(args) > 0.5
                    && let Some((_, high)) = calls[j].as_ref()
                {
                    sum += command.upper(args)? - command.upper(high)?;
                    (used[i], used[j]) = (true, true);
                    *paired = true;
                    continue;
                }
                // 1 − F(a) = P(X > a).
                let one = (0..terms.len()).find(|&j| {
                    !used[j]
                        && terms[j].0 > 0.0
                        && matches!(&terms[j].1, Expr::Number(n) if n.to_f64() == 1.0)
                });
                if let Some(j) = one {
                    sum += command.upper(args)?;
                    (used[i], used[j]) = (true, true);
                    *paired = true;
                }
            }
            for (i, (sign, term)) in terms.iter().enumerate() {
                if !used[i] {
                    sum += sign * stable(term, c, paired)?;
                }
            }
            Some(sum)
        }
        Expr::Binary { op: BinaryOp::Mul, lhs, rhs } => {
            Some(stable(lhs, c, paired)? * stable(rhs, c, paired)?)
        }
        Expr::Unary { op: UnaryOp::Neg, expr } => Some(-stable(expr, c, paired)?),
        _ => eval(e, c).ok(),
    }
}

/// Leddene i en sum med fortegn: `a - (b + c)` gir `+a`, `−b`, `−c`.
fn flatten<'a>(e: &'a Expr, sign: f64, terms: &mut Vec<(f64, &'a Expr)>) {
    match e {
        Expr::Binary { op: BinaryOp::Add, lhs, rhs } => {
            flatten(lhs, sign, terms);
            flatten(rhs, sign, terms);
        }
        Expr::Binary { op: BinaryOp::Sub, lhs, rhs } => {
            flatten(lhs, sign, terms);
            flatten(rhs, -sign, terms);
        }
        Expr::Unary { op: UnaryOp::Neg, expr } => flatten(expr, -sign, terms),
        other => terms.push((sign, other)),
    }
}

/// Et kall av en fordelingskommando med tall som argumenter, regnet eksakt og avrundet én gang, så
/// `Binomisk(3, 0.5, 3)` blir nøyaktig `0.125` og rader under regner videre uten støy (E38 (19)).
fn exact_decimal(e: &Expr) -> Option<f64> {
    let Expr::Call { name, args } = e else { return None };
    let found = distribution_command(name).filter(|d| d.accepts(args.len()))?;
    let simple = args.iter().map(|a| setika_cas::simplify(a).ok()).collect::<Option<Vec<_>>>()?;
    found.exact_decimal(&simple)
}

/// Verdien av et uttrykk fra en CAS-rad. Raden og motorens svar er på radianform
/// (`angles::radian_form`). I gradmodus leser konstruksjonen vinkler i grader, så uttrykket
/// skrives i grader før det regnes ut; ellers regnes en vinkel om to ganger (T4-G-2).
fn eval(e: &Expr, c: &Construction) -> Result<f64, setika_geo::GeoError> {
    if c.degrees() { c.eval(&setika_geo::angles::degree_form(e)) } else { c.eval(e) }
}

/// Tallet med full presisjon: senere rader regner videre med det, og raden selv avrunder visningen.
/// Standardvisningen har ti gjeldende sifre, så tallet skrives med alle sifrene flyttallet har
/// (T2-G-1, T4-G-1).
pub(super) fn full_number(value: f64) -> Option<Expr> {
    let number = setika_expr::Number::decimal(value)?;
    let setika_expr::Number::Decimal { text, .. } = &number else { return None };
    setika_expr::parse(text).ok()
}

/// Hvorfor en fordelingskommando med bare tall som argumenter ikke har noen verdi: en liste der
/// det skal stå et tall, eller parameteren sannsynlighetspanelet ville avvist (`prob.p`,
/// `prob.sigmaPositive` …). Ellers den generelle meldingen (L4-C-6).
fn parameter_error(command: &str, args: &[Expr], c: &Construction) -> Message {
    if args.iter().any(|a| matches!(a, Expr::List(_))) {
        return msg!("cas.notList");
    }
    let general = msg!("prob.commandParameters", name = command);
    let Some(family) = distribution_command(command).map(DistributionCommand::family) else {
        return general;
    };
    let values: Option<Vec<f64>> = args
        .iter()
        .take(usize::from(family.parameters()))
        .map(|a| eval(a, c).ok().filter(|v| v.is_finite()))
        .collect();
    match values.map(|v| model(family.id(), &v)) {
        Some(Err(field)) => field.error.into(),
        _ => general,
    }
}

/// Svaret fra den symbolske motoren med fordelingskommandoene regnet ut der argumentene er blitt
/// tall. Motoren kjenner ikke fordelingene og lar dem stå, også etter at den har satt inn en
/// variabel, regnet ut `Sum` eller `Zip` eller satt inn en egen funksjon (L4-C-3). `None` når
/// svaret ikke har noe slikt kall.
pub(crate) fn computed_in_answer(answer: &Expr, c: &Construction) -> Option<Result<Expr, Message>> {
    fn go(e: &Expr, c: &Construction, found: &mut bool) -> Result<Expr, Message> {
        if let Expr::Call { name, args } = e
            && distribution_command(name).is_some_and(|d| d.accepts(args.len()))
            && is_constant(e)
        {
            *found = true;
            return match exact_decimal(e).map_or_else(|| eval(e, c), Ok) {
                Ok(v) if v.is_finite() => full_number(v).ok_or_else(|| msg!("prob.number")),
                _ => Err(parameter_error(name, args, c)),
            };
        }
        e.try_map_children(|child| go(child, c, found))
    }
    // Et tall regnes ut med full presisjon, så det står som desimaltall også i radene under.
    fn reduced(e: Expr, c: &Construction) -> Result<Expr, Message> {
        match e {
            Expr::List(items) => {
                items.into_iter().map(|i| reduced(i, c)).collect::<Result<_, _>>().map(Expr::List)
            }
            e if is_constant(&e)
                && let Some(n) = eval(&e, c).ok().and_then(full_number) =>
            {
                Ok(n)
            }
            e => setika_cas::simplify(&e).map_err(|e| e.message()),
        }
    }
    // Motoren kan ha satt inn et tall der `kumulativ` står (`k := 4`, så `Binomisk(10, 0.3, 3, k)`).
    if let Some(message) = flag_error(answer) {
        return Some(Err(message));
    }
    let mut found = false;
    let replaced = go(answer, c, &mut found);
    found.then(|| replaced.and_then(|e| reduced(e, c)))
}
