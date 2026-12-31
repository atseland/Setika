//! Fordelingskommandoer i CAS-radene (`Binomisk(10, 0.5, 3, sann)` o.l.): den symbolske motoren
//! kjenner dem ikke, så de regnes ut numerisk her.

use setika_expr::{BinaryOp, Expr, Message, Number, UnaryOp, msg};
use setika_geo::Construction;
use setika_num::{DistributionCommand, distribution_command};

use super::far_tail::{MOST_PLACES, has_far_tail, settled};
use super::model;
use crate::CasMode;
use crate::cas::engine;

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
pub(super) fn is_constant(expr: &Expr) -> bool {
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
    // En sammenligning avgjøres av motoren, med tallene fra [`computed_in_answer`]; som tall ville
    // den blitt 1 eller 0 (#267).
    if !uses_distribution(target) || engine::is_statement(engine::numeric_of(target)) {
        return None;
    }
    let named = |value: Expr| match name {
        Some(name) => Expr::assign(name.clone(), None, value),
        None => value,
    };
    // Binomisk og hypergeometrisk med tall som argumenter gir en kort brøk når den finnes, men
    // ikke i numerisk modus.
    if mode == CasMode::Exact
        && let Some(exact) = exact_value(target)
    {
        return Some(Ok(named(exact)));
    }
    let tail = tail_value(target, c);
    // Halen er regnet direkte og er ikke nær 1, selv om leddene i differansen er det.
    if has_far_tail(target, c) || tail.is_none() && has_near_whole(target, c) {
        return computed_in_answer(target, c).map(|value| value.map(named));
    }
    let value =
        match tail.map_or_else(|| exact_decimal(target).map_or_else(|| eval(target, c), Ok), Ok) {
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
    full_number(value).map(named).map(Ok)
}

/// Brøken en fordelingskommando med eksakte tall gir, når den er kort nok.
fn exact_value(call: &Expr) -> Option<Expr> {
    let Expr::Call { name, args } = call else { return None };
    let found = distribution_command(name).filter(|d| d.accepts(args.len()))?;
    if args.iter().any(setika_cas::has_decimal) {
        return None;
    }
    let simple: Vec<Expr> =
        args.iter().map(|a| setika_cas::simplify(a).ok()).collect::<Option<_>>()?;
    found.exact(&simple)
}

/// Sammenligningen `answer` med brøken satt inn for fordelingene som har en, så
/// `Binomisk(3, 1/3, 1) == 4/9` er avgjort eksakt. Andre svar er uendret.
pub(crate) fn exact_in_comparison(answer: Expr) -> Expr {
    fn go(e: &Expr) -> Expr {
        exact_value(e).unwrap_or_else(|| e.map_children(go))
    }
    let statement = engine::is_statement(answer.assigned_value().unwrap_or(&answer));
    if statement && uses_distribution(&answer) { go(&answer) } else { answer }
}

/// Verdien av en sum der en kumulativ fordeling trekkes fra 1 (`1 - Binomisk(60, 0.5, 59, sann)`)
/// eller fra en kumulativ i samme fordeling (`Binomisk(…, 6, sann) - Binomisk(…, 2, sann)`), med
/// halen regnet direkte, så en liten sannsynlighet ikke blir 0 når to nesten like tall trekkes fra
/// hverandre. Det er slik panelet regner, og kommandoen panelet viser, gir da samme tall (R1).
/// `None` når summen ikke har noe slikt par, eller har et ledd nær 1 i tillegg ([`near_whole`]); da
/// gjelder vanlig utregning.
fn tail_value(e: &Expr, c: &Construction) -> Option<f64> {
    let mut seen = Seen::default();
    let value = stable(e, c, &mut seen)?;
    (seen.paired && !seen.near_one).then_some(value)
}

/// Det [`stable`] har gått forbi: et par den regnet halen av, og et ledd utenfor parene som er
/// nær 1.
#[derive(Default)]
struct Seen {
    paired: bool,
    near_one: bool,
}

/// Et kumulativt fordelingskall med argumentene regnet ut.
fn cumulative(e: &Expr, c: &Construction) -> Option<(DistributionCommand, Vec<f64>)> {
    called(e, c).filter(|(command, args)| command.upper(args).is_some())
}

/// Et fordelingskall med argumentene regnet ut.
pub(super) fn called(e: &Expr, c: &Construction) -> Option<(DistributionCommand, Vec<f64>)> {
    let Expr::Call { name, args } = e else { return None };
    let found = distribution_command(name).filter(|d| d.accepts(args.len()))?;
    let value = |a: &Expr| match a {
        Expr::Symbol(s) if matches!(s.as_str(), "sann" | "true") => Some(1.0),
        Expr::Symbol(s) if matches!(s.as_str(), "usann" | "false") => Some(0.0),
        a => eval(a, c).ok(),
    };
    Some((found, args.iter().map(value).collect::<Option<Vec<f64>>>()?))
}

#[expect(clippy::float_cmp, reason = "leddet 1 står skrevet som tallet 1")]
fn stable(e: &Expr, c: &Construction, seen: &mut Seen) -> Option<f64> {
    // En hale flyttallet runder til 0, regnes med alle sifrene ([`near_whole`]).
    let upper = |command: DistributionCommand, args: &[f64], seen: &mut Seen| {
        seen.near_one |= command.beyond_float(args).is_some();
        command.upper(args)
    };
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
                    sum += upper(*command, args, seen)? - upper(*command, high, seen)?;
                    (used[i], used[j]) = (true, true);
                    seen.paired = true;
                    continue;
                }
                // 1 − F(a) = P(X > a).
                let one = (0..terms.len()).find(|&j| {
                    !used[j]
                        && terms[j].0 > 0.0
                        && matches!(&terms[j].1, Expr::Number(n) if n.to_f64() == 1.0)
                });
                if let Some(j) = one {
                    sum += upper(*command, args, seen)?;
                    (used[i], used[j]) = (true, true);
                    seen.paired = true;
                }
            }
            for (i, (sign, term)) in terms.iter().enumerate() {
                if !used[i] {
                    sum += sign * stable(term, c, seen)?;
                }
            }
            Some(sum)
        }
        Expr::Binary { op: BinaryOp::Mul, lhs, rhs } => {
            Some(stable(lhs, c, seen)? * stable(rhs, c, seen)?)
        }
        Expr::Unary { op: UnaryOp::Neg, expr } => Some(-stable(expr, c, seen)?),
        _ => {
            seen.near_one |= near_whole(e, c).is_some();
            eval(e, c).ok()
        }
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

/// Er halen mindre enn dette, skrives en kumulativ sannsynlighet som `1 - hale`.
const SHORT_TAIL: f64 = 1e-6;

/// En sannsynlighet nær 0 eller 1 med alle sifrene (`0.99999999999999999988…`), skrevet ut fra
/// halen. Flyttallet er 0 eller 1, og da ville svaret stått som eksakt, og `1 - p` i en rad under
/// vært 0 (#271). `None` når avstanden er for liten til å skrives ut ([`has_far_tail`]).
fn near_whole(e: &Expr, c: &Construction) -> Option<Expr> {
    let (command, args) = called(e, c)?;
    if let Some((near_one, log)) = command.beyond_float(&args) {
        if log <= -f64::from(MOST_PLACES) {
            return None;
        }
        // Tolv siffer: logaritmen har ikke flere.
        let digits = (10f64.powf(log - log.floor()) * 1e11).round() as u64;
        let places = usize::try_from(11 - log.floor() as i32).ok()?;
        return beside_whole(i64::from(near_one), near_one, digits, places);
    }
    let tail = command.upper(&args).filter(|u| *u > 0.0 && *u < SHORT_TAIL)?;
    beside(1, -tail)
}

/// Tallet `whole + off` for en liten `off`, med alle sifrene flyttallet mister.
fn beside(whole: i64, off: f64) -> Option<Expr> {
    beside_written(whole, &format!("{off:e}"))
}

/// [`beside`] med avstanden skrevet som `-1.25e-400`.
fn beside_written(whole: i64, off: &str) -> Option<Expr> {
    let (below, off) = off.strip_prefix('-').map_or((false, off), |off| (true, off));
    let (mantissa, exponent) = off.split_once('e')?;
    let digits: u64 = mantissa.replace('.', "").parse().ok()?;
    let decimals = mantissa.split_once('.').map_or(0, |(_, d)| d.len());
    let places = usize::try_from(-exponent.parse::<i32>().ok()?).ok()? + decimals;
    beside_whole(whole, below, digits, places)
}

/// Tallet `digits·10^(-places)` over `whole`, eller under når `below` er sant.
fn beside_whole(whole: i64, below: bool, digits: u64, places: usize) -> Option<Expr> {
    if whole < 0 {
        return beside_whole(-whole, !below, digits, places).map(Expr::negate);
    }
    if whole == 0 && below {
        return beside_whole(0, false, digits, places).map(Expr::negate);
    }
    // Under det hele tallet er desimalene nierkomplementet til `digits - 1`.
    let text = match below {
        true => {
            let nines: String = format!("{:0>places$}", digits.checked_sub(1)?)
                .bytes()
                .map(|d| char::from(b'9' - (d - b'0')))
                .collect();
            format!("{}.{nines}", whole - 1)
        }
        false => format!("{whole}.{digits:0>places$}"),
    };
    Some(Expr::Number(Number::Decimal { value: text.parse().ok()?, text }))
}

fn has_near_whole(e: &Expr, c: &Construction) -> bool {
    near_whole(e, c).is_some() || e.children().into_iter().any(|child| has_near_whole(child, c))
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
    let number = Number::decimal(value)?;
    let Number::Decimal { text, .. } = &number else { return None };
    setika_expr::parse(text).ok()
}

/// Har uttrykket et desimaltall med flere siffer enn et flyttall holder?
fn long_decimal(e: &Expr) -> bool {
    matches!(e, Expr::Number(Number::Decimal { text, .. }) if text.len() > 20)
        || e.children().into_iter().any(long_decimal)
}

/// Tallet `n` som desimaltall. Et tall flyttallet runder til et helt tall, beholder alle sifrene.
fn plain_number(n: &Expr) -> Option<Expr> {
    let value = setika_expr::eval_f64(n, &setika_expr::EmptyEnv).ok()?;
    if value.fract() != 0.0 && value.abs() >= f64::MIN_POSITIVE || value.abs() > 1e6 {
        return full_number(value);
    }
    let whole = value as i64;
    let off =
        setika_cas::simplify(&Expr::binary(BinaryOp::Sub, n.clone(), Expr::int(whole))).ok()?;
    match setika_expr::eval_f64(&off, &setika_expr::EmptyEnv).ok()? {
        0.0 if off == Expr::int(0) => Some(Expr::int(whole)),
        small if small.abs() < f64::MIN_POSITIVE => match setika_num::leading_digits(&off) {
            // Mindre enn det minste flyttallet som har alle sifrene.
            Some((below, digits, places)) => beside_whole(whole, below, digits, places),
            // Et rottegn skjuler avstanden for flyttallet.
            None => {
                let off = setika_cas::Enclosed::single(&off, &|_| None)?.number().ok()?;
                beside(whole, setika_expr::eval_f64(&off, &setika_expr::EmptyEnv).ok()?)
            }
        },
        off => beside(whole, off),
    }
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
/// svaret ikke har noe slikt kall. En sannsynlighet uten sifre å regne med ([`has_far_tail`]) står som
/// kallet.
pub(crate) fn computed_in_answer(answer: &Expr, c: &Construction) -> Option<Result<Expr, Message>> {
    fn go(e: &Expr, c: &Construction, found: &mut bool) -> Result<Expr, Message> {
        if let Expr::Call { name, args } = e
            && distribution_command(name).is_some_and(|d| d.accepts(args.len()))
            && is_constant(e)
        {
            *found = true;
            if has_far_tail(e, c) {
                return Ok(e.clone());
            }
            if let Some(number) = near_whole(e, c) {
                return Ok(number);
            }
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
            e if has_far_tail(&e, c) => Ok(e),
            // `Numerisk(p > 0)` er sann eller usann.
            e if engine::is_statement(engine::numeric_of(&e)) && !engine::is_statement(&e) => {
                let decided = reduced(engine::numeric_of(&e).clone(), c)?;
                match setika_cas::decide(&decided) {
                    Some(truth) => Ok(Expr::symbol(if truth { "true" } else { "false" })),
                    None => setika_cas::simplify(&e).map_err(|e| e.message()),
                }
            }
            // Sidene i en sammenligning, ikke sannheten som 1 eller 0.
            e if engine::is_statement(&e) => e.try_map_children(|side| reduced(side.clone(), c)),
            // Med flere siffer enn et flyttall har, regnes det eksakt, så `1 - p` ikke blir 0. Går
            // ikke det, er flyttallet ikke noe svar: der er sannsynligheten nøyaktig 1.
            e if long_decimal(&e) => {
                let n = setika_cas::simplify(&e).map_err(|e| e.message())?;
                let finite = setika_expr::eval_f64(&n, &setika_expr::EmptyEnv);
                match plain_number(&n) {
                    Some(number) => Ok(number),
                    None if finite.is_ok_and(f64::is_finite) => Err(msg!("cas.unreliableDecimal")),
                    None => Ok(n),
                }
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
    let mut found = has_far_tail(answer, c);
    let answer = match settled(answer, c) {
        Ok(answer) => answer,
        Err(message) => return Some(Err(message)),
    };
    let replaced = go(&answer, c, &mut found);
    found.then(|| replaced.and_then(|e| reduced(e, c)))
}

/// Tallet `e` uten ukjente: eksakt når det ikke har noen fordeling i seg.
pub(super) fn number(e: &Expr, c: &Construction) -> Option<Expr> {
    if !is_constant(e) {
        return None;
    }
    match computed_in_answer(e, c) {
        Some(number) => number.ok(),
        None => setika_cas::simplify(e).ok(),
    }
}
