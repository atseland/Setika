//! Linjene under et svar: hvilken form som vises, hvilket tegn den får, og når desimalverdien
//! står i tillegg til det eksakte svaret. Grensesnittet og utskriftene viser bare linjene.
//!
//! Eksakt svar er standard. En linje med `≈` kommer i tillegg når svaret har en tallverdi som
//! skrives annerledes, og det eksakte svaret er uhåndterlig: en brøk med mer enn
//! [`FRACTION_DIGITS`] siffer til sammen, et heltall med mer enn [`INTEGER_DIGITS`] siffer, en
//! funksjon av tall som ikke er regnet ut (`sin(30)`, `ln(2)`; røtter regnes ikke med) eller en
//! tekst lengre enn [`LENGTH`] tegn. I lister, punkter og likninger vurderes hver verdi for seg.

use setika_expr::{BinaryOp, EmptyEnv, Expr, Number, UnaryOp, eval_f64};
use setika_geo::angles;
use std::sync::Arc;

use crate::cas::engine::{self, shown};
use crate::cas::parts;
use crate::format::{Value, rounded_expr};
use crate::{CasMode, ResultLine, ResultSign, ValueDto};

/// Flest siffer i teller og nevner til sammen i en brøk som kan leses.
const FRACTION_DIGITS: usize = 8;
/// Flest siffer i et heltall som kan leses.
const INTEGER_DIGITS: usize = 15;
/// Lengste tekst for én verdi.
const LENGTH: usize = 30;
/// Flest ledd i en sum som står eksakt uten at eleven ber om det (D81).
const LONG_TERMS: usize = 10;
/// Flest siffer i teller og nevner til sammen i en brøk som står eksakt uten at eleven ber om det.
const LONG_FRACTION: usize = 40;
/// Røtter og tallverdier er lesbare slik de står.
const READABLE: [&str; 4] = ["sqrt", "cbrt", "nroot", "abs"];

pub(crate) fn line(sign: ResultSign, value: ValueDto) -> ResultLine {
    with_condition(sign, value, None)
}

/// Bytt verdien på en linje. Bruk denne, ikke `line.value = …`: det et klikk setter inn (D342)
/// følger verdien.
pub(crate) fn set_value(line: &mut ResultLine, value: ValueDto) {
    line.insert = parts::whole(&value);
    line.parts = parts::parts(&value);
    line.value = value;
}

/// Linjen med det et klikk setter inn (D342): hele svaret og delene. Betingelsen er ikke med.
fn with_condition(sign: ResultSign, value: ValueDto, condition: Option<ValueDto>) -> ResultLine {
    ResultLine { sign, insert: parts::whole(&value), parts: parts::parts(&value), value, condition }
}

/// Linjen for et eksakt svar. Har alle løsningene samme betingelse, står den på egen linje under
/// svaret; verdien (`value`) til raden er uendret.
fn split_line(sign: ResultSign, value: ValueDto, expr: &Expr) -> ResultLine {
    // Verdien er skrevet av svaret, avrundet eller ikke; den formen som stemmer, deles.
    let split = [expr.clone(), rounded_expr(expr)]
        .iter()
        .find(|e| shown(e) == value)
        .and_then(setika_cas::split_condition);
    match split {
        Some(s) => with_condition(
            sign,
            ValueDto { text: s.text, latex: s.latex },
            Some(ValueDto { text: s.condition_text, latex: s.condition_latex }),
        ),
        None => line(sign, value),
    }
}

/// Likninger, definisjoner og ulikheter har sitt eget tegn, og står derfor etter en pil.
pub(crate) fn is_statement(expr: &Expr) -> bool {
    match expr {
        Expr::Equation { .. } | Expr::Relation { .. } | Expr::Assign { .. } => true,
        // `-2 < x < 2`, `x <= -2 ∨ x >= 2` (E140).
        Expr::Binary { op: BinaryOp::And | BinaryOp::Or, lhs, rhs } => {
            is_statement(lhs) && is_statement(rhs)
        }
        Expr::List(items) => items.iter().any(is_statement),
        // Betingede løsninger: `Når(x = …, …)`.
        e @ Expr::Call { .. } if setika_cas::all_unknowns(e).is_some() => true,
        Expr::Call { args, .. } => args.first().is_some_and(is_statement),
        _ => false,
    }
}

fn digits(text: &str) -> usize {
    text.chars().filter(char::is_ascii_digit).count()
}

fn integer_digits(expr: &Expr) -> Option<usize> {
    match expr {
        Expr::Number(Number::Integer(text)) => Some(digits(text)),
        Expr::Unary { op: UnaryOp::Neg, expr } => integer_digits(expr),
        _ => None,
    }
}

/// Store brøker, store heltall eller funksjoner som står uregnet.
fn heavy(expr: &Expr) -> bool {
    match expr {
        Expr::Number(Number::Integer(text)) => digits(text) > INTEGER_DIGITS,
        Expr::Number(Number::Rational { num, den }) => digits(num) + digits(den) > FRACTION_DIGITS,
        Expr::Binary { op: BinaryOp::Div, lhs, rhs }
            if integer_digits(lhs)
                .zip(integer_digits(rhs))
                .is_some_and(|(a, b)| a + b > FRACTION_DIGITS) =>
        {
            true
        }
        Expr::Call { name, .. } if !READABLE.contains(&name.as_str()) => true,
        other => other.children().into_iter().any(heavy),
    }
}

/// Er det eksakte svaret så uhåndterlig at desimalverdien bør stå ved siden av?
pub(crate) fn unwieldy(expr: &Expr) -> bool {
    // En løsning i gradmodus (`x = asin(2/3)` med gradtegn) vurderes som løsningen selv (L2-C-3).
    if let Some(value) = setika_cas::degree_marked(expr) {
        return unwieldy(value);
    }
    if let Some(items) = expr.vector_items() {
        return items.iter().any(unwieldy);
    }
    match expr {
        Expr::List(items) | Expr::Tuple(items) => items.iter().any(unwieldy),
        Expr::Equation { lhs, rhs } | Expr::Relation { lhs, rhs, .. } => {
            unwieldy(lhs) || unwieldy(rhs)
        }
        Expr::Assign { pieces, .. } => pieces.iter().any(|p| unwieldy(&p.value)),
        value => {
            // Uttrykk med ukjente har ingen desimalverdi.
            value.free_symbols().is_empty()
                && (heavy(value) || setika_cas::display_text(value).chars().count() > LENGTH)
        }
    }
}

/// Er det eksakte svaret så langt at raden viser desimaltallet til eleven ber om det eksakte (D81)?
/// Det gjelder et tall med mer enn [`LONG_TERMS`] ledd i en sum eller faktorer i et produkt, eller
/// en brøk med mer enn [`LONG_FRACTION`] siffer. Et helt tall står alltid eksakt, og et uttrykk med ukjente har ingen
/// desimalverdi. I lister, punkter og likninger vurderes hver verdi for seg.
pub(crate) fn long(expr: &Expr) -> bool {
    // Lengste hele tall i telleren eller nevneren.
    fn longest(expr: &Expr) -> usize {
        integer_digits(expr)
            .unwrap_or_else(|| expr.children().into_iter().map(longest).max().unwrap_or(0))
    }
    fn long_fraction(expr: &Expr) -> bool {
        let here = match expr {
            Expr::Binary { op: BinaryOp::Div, lhs, rhs } => {
                longest(lhs) + longest(rhs) > LONG_FRACTION
            }
            Expr::Number(Number::Rational { num, den }) => {
                digits(num) + digits(den) > LONG_FRACTION
            }
            _ => false,
        };
        here || expr.children().into_iter().any(long_fraction)
    }
    if let Some(value) = setika_cas::degree_marked(expr) {
        return long(value);
    }
    if let Some(items) = expr.vector_items() {
        return items.iter().any(long);
    }
    match expr {
        Expr::List(items) | Expr::Tuple(items) => items.iter().any(long),
        Expr::Equation { lhs, rhs } | Expr::Relation { lhs, rhs, .. } => long(lhs) || long(rhs),
        Expr::Assign { params: None, pieces, .. } => pieces.iter().any(|p| long(&p.value)),
        Expr::Assign { .. } => false,
        value => {
            value.free_symbols().is_empty()
                && (setika_cas::longest_chain(value) > LONG_TERMS || long_fraction(value))
        }
    }
}

fn joined(parts: Vec<ValueDto>, text: [&str; 2], latex: [&str; 2]) -> ValueDto {
    let join = |f: fn(&ValueDto) -> &String| {
        parts.iter().map(|p| f(p).as_str()).collect::<Vec<_>>().join(", ")
    };
    ValueDto {
        text: format!("{}{}{}", text[0], join(|p| &p.text), text[1]),
        latex: setika_expr::fenced(latex[0], latex[1], &join(|p| &p.latex)),
    }
}

/// Løsninger skrevet med ∨ mellom (`x = 1 ∨ x = 2`), se [`setika_cas::join_solutions`].
fn joined_solutions(groups: Vec<Vec<ValueDto>>) -> ValueDto {
    let side = |f: fn(&ValueDto) -> &String| -> Vec<Vec<String>> {
        groups.iter().map(|g| g.iter().map(|v| f(v).clone()).collect()).collect()
    };
    ValueDto {
        text: setika_cas::join_solutions(&side(|v| &v.text), false),
        latex: setika_cas::join_solutions(&side(|v| &v.latex), true),
    }
}

/// Desimalverdien av et svar skrevet i dokumentets vinkelenhet. `None` når det ikke er tall.
pub(crate) fn approximation(read: &Expr, degrees: bool) -> Option<ValueDto> {
    let each = |items: &[Expr]| {
        items.iter().map(|i| approximation(i, degrees)).collect::<Option<Vec<_>>>()
    };
    // Løsninger i gradmodus: `asin(2/3)` regnes ut i grader og står med gradtegn (L2-C-3).
    if degrees && setika_cas::degree_marked(read).is_some() {
        let decimal = engine::decimal_of(true, read).ok()?;
        let value = setika_cas::degree_marked(&decimal)?;
        // En løsning (`x = 19.471°`) eller et tallsvar (`19.471°`, E146).
        let number = match value {
            Expr::Equation { rhs, .. } => rhs,
            Expr::Relation { .. } | Expr::Binary { op: BinaryOp::And, .. } => return None,
            other => other,
        };
        return number.free_symbols().is_empty().then(|| shown(&rounded_expr(&decimal)));
    }
    if let Some(groups) = setika_cas::solution_groups(read) {
        let parts = groups
            .iter()
            .map(|g| g.iter().map(|e| approximation(e, degrees)).collect::<Option<Vec<_>>>())
            .collect::<Option<Vec<_>>>()?;
        return Some(joined_solutions(parts));
    }
    match read {
        // Løsninger med gradtegn står med ∨ mellom, som det eksakte svaret.
        Expr::List(items)
            if !items.is_empty()
                && items.iter().all(|i| setika_cas::degree_marked(i).is_some()) =>
        {
            Some(joined_solutions(each(items)?.into_iter().map(|v| vec![v]).collect()))
        }
        Expr::List(items) => Some(joined(each(items)?, ["{", "}"], [r"\{", r"\}"])),
        Expr::Tuple(items) => Some(joined(each(items)?, ["(", ")"], ["(", ")"])),
        Expr::Equation { lhs, rhs } => {
            let (head, value) = (shown(lhs), approximation(rhs, degrees)?);
            Some(ValueDto {
                text: format!("{} = {}", head.text, value.text),
                latex: format!("{} = {}", head.latex, value.latex),
            })
        }
        Expr::Assign { pieces, .. } => approximation(&pieces[0].value, degrees),
        value => {
            let radians = if degrees { angles::radian_form(value) } else { value.clone() };
            if let Some(v) = eval_f64(&radians, &EmptyEnv).ok().filter(|v| v.is_finite()) {
                // Motoren vet når flyttallene har mistet sifre (`(1 + 10^-12)^(10^12)`, L2-G-2),
                // når verdien er for liten eller stor for dem (`0.5^2000`), og når perioden er borte
                // (`sin(10^30)`): da gir den en bedre verdi eller ingen, og et galt tall vises ikke.
                return match &engine::decimal_of(degrees, value) {
                    Err(setika_cas::CasError::Unsupported(_)) => None,
                    Ok(Expr::Number(n)) => Some(Value::Number(n.to_f64()).dto()),
                    Ok(Expr::Unary { op: UnaryOp::Neg, expr }) if let Expr::Number(n) = &**expr => {
                        Some(Value::Number(-n.to_f64()).dto())
                    }
                    // `8.71*10^-603` er 0 som flyttall.
                    Ok(decimal) if v == 0.0 || v.abs() < f64::MIN_POSITIVE => {
                        Some(shown(&rounded_expr(decimal)))
                    }
                    _ => Some(Value::Number(v).dto()),
                };
            }
            let decimal = engine::decimal_of(degrees, value).ok()?;
            decimal.free_symbols().is_empty().then(|| shown(&rounded_expr(&decimal)))
        }
    }
}

/// Det eksakte svaret, og desimalverdien i tillegg når det er uhåndterlig. `expr` er svaret slik
/// det leses; `decimal` er desimalverdien når den alt er regnet ut.
pub(crate) fn exact(
    sign: ResultSign,
    value: ValueDto,
    expr: &Expr,
    decimal: impl FnOnce() -> Option<ValueDto>,
) -> Vec<ResultLine> {
    let extra = unwieldy(expr).then(decimal).flatten().filter(|d| {
        // Svaret står alt på samme form, også som `x := 3*10^20` (`d` er uten navnet).
        d.text != value.text
            && d.latex != value.latex
            && !value.latex.ends_with(&format!("= {}", d.latex))
    });
    let mut first = split_line(sign, value, expr);
    rounded_statement(&mut first, expr);
    let mut lines = vec![first];
    lines.extend(extra.map(|d| line(ResultSign::Approx, d)));
    lines
}

/// D374: et svar som vises avrundet, har `≈` i selve svaret. Et navn med en verdi
/// (`a := 1.23456` gir `a ≈ 1.235`) får `≈` mellom navnet og verdien; en likning, en linje eller
/// en ulikhet med avrundede tall (`y = 0.9996x` gir `y = 1*x`) står med `≈` foran, som andre
/// avrundede svar. `=` står bare når tallene som vises, er lik verdien (`a := 1.5`).
fn rounded_statement(line: &mut ResultLine, expr: &Expr) {
    if line.sign != ResultSign::Gives || line.condition.is_some() {
        return;
    }
    if line.value.text != shown(&rounded_expr(expr)).text || !digits_lost(expr) {
        return;
    }
    if !approximate_name(line, expr) {
        line.sign = ResultSign::Approx;
    }
}

/// Setter `≈` mellom navnet og verdien i `a := 1.23456` og `g := 1.23456x`. En definisjon har pil og
/// `≈` også med ukjente (`g ≈ 1.235*x`); i en likning er `=` en del av svaret (`y = 0.9996x`), så den
/// er uendret, og svaret er usant.
pub(crate) fn approximate_name(line: &mut ResultLine, expr: &Expr) -> bool {
    let Some((name, rhs)) = binding(expr) else { return false };
    if !rhs.free_symbols().is_empty() && !matches!(expr, Expr::Assign { .. }) {
        return false;
    }
    let head = shown(&name);
    let text = line.value.text.strip_prefix(&format!("{} = ", head.text));
    let latex = line.value.latex.strip_prefix(&format!("{} = ", head.latex));
    let (Some(text), Some(latex)) = (text, latex) else { return false };
    let value = ValueDto {
        text: format!("{} ≈ {text}", head.text),
        latex: format!(r"{} \approx {latex}", head.latex),
    };
    set_value(line, value);
    true
}

/// Faller siffer bort når tallene i `expr` rundes av til visning? Standardform alene
/// (`0.0004` som `4*10^-4`) endrer ikke verdien.
pub(crate) fn digits_lost(expr: &Expr) -> bool {
    match expr {
        Expr::Number(Number::Decimal { .. }) => {
            let rounded = rounded_expr(expr);
            rounded != *expr && !setika_cas::same_value(expr, &rounded)
        }
        other => other.children().into_iter().any(digits_lost),
    }
}

/// Navnet og verdien når svaret er et navn med én verdi (`a := 1.5`, `x = 2`).
fn binding(expr: &Expr) -> Option<(Expr, &Expr)> {
    match expr {
        Expr::Assign { name, params: None, pieces } => match pieces.as_slice() {
            [piece] if piece.condition.is_none() => {
                Some((Expr::Symbol(name.clone()), &piece.value))
            }
            _ => None,
        },
        Expr::Equation { lhs, rhs } if matches!(**lhs, Expr::Symbol(_)) => {
            Some(((**lhs).clone(), &**rhs))
        }
        _ => None,
    }
}

/// D374: et avrundet svar som er et navn med en verdi (`A = (1, 1.414)`, `x = 1.414 ∨ x = -1.414`),
/// har `≈` mellom navnet og verdien, og pil foran som andre svar med navn. Likninger (`l: y = …`)
/// og funksjoner (`f(x) = …`) har `=` som del av svaret og beholder `≈` foran. Gjøres én gang på
/// radene som vises (`Session::cas_rows`) og i kalkulatoren; radene regnes med tegnet de fikk.
pub(crate) fn approximate_in_answer(line: &mut ResultLine) -> bool {
    if line.sign != ResultSign::Approx {
        return false;
    }
    let Some(value) = approximate_binding(&line.value) else { return false };
    set_value(line, value);
    line.sign = ResultSign::Gives;
    true
}

/// [`approximate_in_answer`] for alle linjene i raden. Svaret raden gir (`output`), følger første
/// linje, så det som leses opp og settes inn, er det som vises.
pub(crate) fn approximate_in_row(dto: &mut crate::CasRowDto) {
    for line in &mut dto.result {
        approximate_in_answer(line);
    }
    // Svaret står med `=` der linjen har `≈`: det et klikk setter inn, er svaret med `=`.
    if let Some(first) = dto.result.first()
        && let Some(output) = dto.output.as_mut()
        && output.text != first.value.text
        && first.insert.as_deref() == Some(output.text.as_str())
    {
        *output = first.value.clone();
    }
}

/// Har raden en linje [`approximate_in_row`] kan endre?
pub(crate) fn may_approximate(dto: &crate::CasRowDto) -> bool {
    dto.result.iter().any(|l| l.sign == ResultSign::Approx)
        || dto.result.first().is_some_and(|l| {
            l.value.text.contains(" ≈ ")
                && dto.output.as_ref().is_some_and(|o| o.text != l.value.text)
        })
}

fn approximate_binding(value: &ValueDto) -> Option<ValueDto> {
    let text: Vec<String> =
        value.text.split(" ∨ ").map(|alt| bound(alt, true, " ≈ ")).collect::<Option<_>>()?;
    let latex: Vec<String> = value
        .latex
        .split(r" \lor ")
        .map(|alt| bound(alt, false, r" \approx "))
        .collect::<Option<_>>()?;
    (text.len() == latex.len())
        .then(|| ValueDto { text: text.join(" ∨ "), latex: latex.join(r" \lor ") })
}

/// `alternative` med `≈` mellom navnet og verdien, når det som står foran første ` = ` (eller
/// `≈`), er et navn og det som står etter, er tall: et punkt, en vektor eller en løsning, ikke en
/// likning som `y = 0.721x`. En vinkel i radianer har enheten etter tallet (`α = 0.927 rad`).
fn bound(alternative: &str, text: bool, approx: &str) -> Option<String> {
    let (name, value) = alternative.split_once(" = ").or_else(|| {
        let (n, v) = alternative.split_once(approx.trim())?;
        Some((n.trim_end(), v.trim_start()))
    })?;
    let simple = |c: char| c.is_alphanumeric() || matches!(c, '_' | '\'' | '′');
    let named = !name.is_empty() && name.chars().all(simple);
    let number = value.strip_suffix(" rad").or_else(|| value.strip_suffix(r"\,\text{rad}"));
    let numbers = !number.unwrap_or(value).chars().any(char::is_alphabetic);
    (!text || named && numbers).then(|| format!("{name}{approx}{value}"))
}

/// Radene [`approximate_in_rows`] skrev om sist, per rad: raden før og etter. En rad som er den
/// samme `Arc`-en som sist, får den samme raden etter, så snapshotet gjenbruker JSON-en (E10).
#[derive(Debug, Default, Clone)]
pub(crate) struct Approximated(Vec<Option<(Arc<crate::CasRowDto>, Arc<crate::CasRowDto>)>>);

/// [`approximate_in_row`] for radene som vises.
pub(crate) fn approximate_in_rows(dtos: &mut [Arc<crate::CasRowDto>], seen: &mut Approximated) {
    seen.0.resize(dtos.len(), None);
    for (dto, seen) in dtos.iter_mut().zip(&mut seen.0) {
        if !may_approximate(dto) {
            *seen = None;
            continue;
        }
        if let Some((before, after)) = seen
            && Arc::ptr_eq(before, dto)
        {
            *dto = Arc::clone(after);
            continue;
        }
        let before = Arc::clone(dto);
        approximate_in_row(Arc::make_mut(dto));
        *seen = Some((before, Arc::clone(dto)));
    }
}

/// Tegnet foran et eksakt svar.
pub(crate) fn sign_of(expr: &Expr) -> ResultSign {
    if is_statement(expr) { ResultSign::Gives } else { ResultSign::Equals }
}

/// Er desimaltallet `value` nøyaktig det samme som det eksakte svaret `exact` (`1/2` og `0.5`)?
/// Samme regel som `decimal_lines` og sannsynlighetsvisningen: `=` bare når ingen siffer er falt
/// bort, ellers `≈` (`1/3` og `0.333…`).
pub(crate) fn shows_exactly(exact: &ValueDto, value: &ValueDto) -> bool {
    exact.text == value.text
        || setika_expr::parse(&exact.text).is_ok_and(|e| same_value(&e, &value.text))
}

/// Desimalformen alene. Den står med `=` når den er den samme som den eksakte, og en likning
/// eller løsning med pil. Er siffer falt bort, står `≈`, også for løsninger (`x ≈ 1.414`, D374).
/// Uten eksakt form kan det ikke avgjøres for en likning; den står med pil som før.
pub(crate) fn decimal(exact: Option<&ValueDto>, value: ValueDto, statement: bool) -> ResultLine {
    let sign = match exact.map(|e| shows_exactly(e, &value)) {
        Some(false) => ResultSign::Approx,
        _ if statement => ResultSign::Gives,
        Some(_) => ResultSign::Equals,
        None => ResultSign::Approx,
    };
    line(sign, value)
}

/// Linjene til en CAS-rad. `read` er svaret slik det leses i dokumentets vinkelenhet, `value`
/// teksten raden viser.
pub(crate) fn row(mode: CasMode, read: &Expr, value: ValueDto, degrees: bool) -> Vec<ResultLine> {
    match mode {
        CasMode::Keep => vec![line(ResultSign::Check, value)],
        CasMode::Numeric if !is_statement(read) => vec![line(ResultSign::Approx, value)],
        CasMode::Numeric => vec![line(ResultSign::Gives, value)],
        CasMode::Exact => exact(sign_of(read), value, read, || approximation(read, degrees)),
        _ => exact(ResultSign::Gives, value, read, || approximation(read, degrees)),
    }
}

/// Er `exact` nøyaktig det samme som `text`? Avgjort eksakt av motoren, ikke med flyttall, også
/// med ukjente (`x + 1/2` og `x + 0.5`, D374).
pub(crate) fn same_value(exact: &Expr, text: &str) -> bool {
    setika_expr::parse(text).is_ok_and(|written| setika_cas::same_value(exact, &written))
}

/// Et svar skrevet som desimaltall.
struct Decimal {
    value: ValueDto,
    /// Desimaltallet skrives annerledes enn det eksakte svaret.
    differs: bool,
    /// Desimaltallet er ikke nøyaktig det samme som svaret: siffer er falt bort.
    inexact: bool,
}

/// Tallet `read` (uten ukjente) som desimaltall.
fn decimal_number(read: &Expr, degrees: bool) -> Option<Decimal> {
    let value = approximation(read, degrees)?;
    let other = value.text != shown(&rounded_expr(read)).text;
    let inexact = other && !same_value(read, &value.text);
    // Et heltall er det samme i begge former, også når det står som produkt (`2^2*3` fra
    // `Faktoriser(12)`): da er det uttrykket som er svaret.
    let whole = !inexact && value.text.trim_start_matches('-').chars().all(|c| c.is_ascii_digit());
    Some(Decimal { value, differs: other && !whole, inexact })
}

/// `name` og desimalverdien av høyresiden. Et avrundet tall står med `≈`, et eksakt med `=`.
fn decimal_binding(head: ValueDto, rhs: &Expr, degrees: bool) -> Option<Decimal> {
    let Decimal { value, differs, inexact } = decimal_number(rhs, degrees)?;
    let (text, latex) = if inexact { ("≈", r"\approx") } else { ("=", "=") };
    Some(Decimal {
        value: ValueDto {
            text: format!("{} {text} {}", head.text, value.text),
            latex: format!("{} {latex} {}", head.latex, value.latex),
        },
        differs,
        inexact,
    })
}

fn decimal_answer(read: &Expr, degrees: bool) -> Option<Decimal> {
    let each = |items: &[Expr]| {
        items.iter().map(|i| decimal_answer(i, degrees)).collect::<Option<Vec<_>>>()
    };
    let joined_of = |parts: Vec<Decimal>, text: [&str; 2], latex: [&str; 2]| Decimal {
        differs: parts.iter().any(|p| p.differs),
        inexact: parts.iter().any(|p| p.inexact),
        value: joined(parts.into_iter().map(|p| p.value).collect(), text, latex),
    };
    if let Some(groups) = setika_cas::solution_groups(read) {
        let parts = groups
            .iter()
            .map(|g| g.iter().map(|e| decimal_answer(e, degrees)).collect::<Option<Vec<_>>>())
            .collect::<Option<Vec<_>>>()?;
        let flat = || parts.iter().flatten();
        return Some(Decimal {
            differs: flat().any(|p| p.differs),
            inexact: flat().any(|p| p.inexact),
            value: joined_solutions(
                parts.iter().map(|g| g.iter().map(|p| p.value.clone()).collect()).collect(),
            ),
        });
    }
    match read {
        Expr::List(items) => Some(joined_of(each(items)?, ["{", "}"], [r"\{", r"\}"])),
        Expr::Tuple(items) => Some(joined_of(each(items)?, ["(", ")"], ["(", ")"])),
        // Løsninger og navn med en verdi: `x = sqrt(2)`. Andre likninger er uttrykk og står som de er.
        Expr::Equation { lhs, rhs } if matches!(**lhs, Expr::Symbol(_)) => {
            decimal_binding(shown(lhs), rhs, degrees)
        }
        Expr::Assign { name, params: None, pieces } => match pieces.as_slice() {
            [piece] if piece.condition.is_none() => {
                decimal_binding(shown(&Expr::Symbol(name.clone())), &piece.value, degrees)
            }
            _ => None,
        },
        Expr::Equation { .. } | Expr::Assign { .. } | Expr::Relation { .. } => None,
        value => decimal_number(value, degrees),
    }
}

/// Svaret som desimaltall, når det skrives annerledes enn det eksakte. Svar med variabler eller
/// betingelser går gjennom [`symbolic_decimal`]. `None` for svar som er like i begge former og for
/// rader som ikke gir et eksakt svar (`Keep` og `Numeric`). Tegnet er `≈` bare når siffer er falt bort; en brøk som
/// `1/4` er nøyaktig `0.25` og står med `=`.
pub(crate) fn decimal_lines(
    mode: CasMode,
    read: &Expr,
    exact: &[ResultLine],
    degrees: bool,
) -> Option<Vec<ResultLine>> {
    if matches!(mode, CasMode::Keep | CasMode::Numeric) {
        return None;
    }
    let numbers =
        decimal_answer(read, degrees).filter(|_| exact.iter().all(|l| l.condition.is_none()));
    let Some(Decimal { value, differs, inexact }) = numbers else {
        return symbolic_decimal(read, degrees);
    };
    // Svaret står alt på standardform (`3*10^20`): da er det ingen annen form å vise.
    if !differs || exact.first().is_some_and(|l| l.value.latex == value.latex) {
        return None;
    }
    let sign = match (is_statement(read), inexact) {
        (true, _) => ResultSign::Gives,
        (false, true) => ResultSign::Approx,
        (false, false) => ResultSign::Equals,
    };
    Some(vec![line(sign, value)])
}

/// Desimalformen av et svar med frie navn eller betingelser (E85 (3)): `sqrt(2)*a` blir
/// `1.414213562*a`, og `x = sqrt(2)/a når a ≠ 0` får tallene som desimaltall og beholder
/// betingelsen. En funksjonsdefinisjon har ingen slik
/// form; `None` også når ingen tall endres (`x = sqrt(a)`), og når et krav ville gått tapt.
fn symbolic_decimal(read: &Expr, degrees: bool) -> Option<Vec<ResultLine>> {
    if read.free_symbols().is_empty() || matches!(read, Expr::Assign { params: Some(_), .. }) {
        return None;
    }
    let decimal = rounded_expr(&engine::decimal_of(degrees, read).ok()?);
    // Bare når et tall faktisk er blitt desimaltall; `x/2 + a` som `a + x/2` er samme svar.
    if decimals(&decimal) <= decimals(read) {
        return None;
    }
    // Desimalformen er regnet ut på nytt. Forkortet den bort et krav (`x^2/x = sqrt(2)*x` som
    // `x = 1.414*x`), er den ikke det samme svaret, og raden har bare den eksakte formen (D345).
    let part = |e: &Expr| e.assigned_value().unwrap_or(e).clone();
    if !setika_cas::lost_conditions(&part(read), &part(&decimal), None).is_empty() {
        return None;
    }
    let value = shown(&decimal);
    // D374: også en løsning med betingelser eller en periodisk løsning får `≈` når siffer er
    // falt bort (`x = 1.414/a når a ≠ 0`); `x = 0.5/a` er den eksakte.
    let sign = match (setika_cas::same_value(read, &decimal), is_statement(read)) {
        (false, _) => ResultSign::Approx,
        (true, true) => ResultSign::Gives,
        (true, false) => ResultSign::Equals,
    };
    // Betingelsen står i verdien, ikke på egen linje: verdien er også svaret som lagres, leses
    // opp og eksporteres for den snudde raden.
    Some(vec![line(sign, value)])
}

/// Hvor mange desimaltall uttrykket har.
fn decimals(expr: &Expr) -> usize {
    usize::from(matches!(expr, Expr::Number(Number::Decimal { .. })))
        + expr.children().into_iter().map(decimals).sum::<usize>()
}
