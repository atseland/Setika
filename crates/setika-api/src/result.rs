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
        Expr::List(items) if items.iter().all(|i| setika_cas::degree_marked(i).is_some()) => {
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
                // Motoren vet når flyttallene har mistet sifre (`(1 + 10^-12)^(10^12)`, L2-G-2):
                // da gir den en bedre verdi eller ingen, og et galt tall vises ikke.
                return match &engine::decimal_of(degrees, value) {
                    Err(setika_cas::CasError::Unsupported(m))
                        if m.code == setika_expr::msg!("cas.unreliableDecimal").code =>
                    {
                        None
                    }
                    Ok(Expr::Number(n)) => Some(Value::Number(n.to_f64()).dto()),
                    Ok(Expr::Unary { op: UnaryOp::Neg, expr }) if let Expr::Number(n) = &**expr => {
                        Some(Value::Number(-n.to_f64()).dto())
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
    let mut lines = vec![split_line(sign, value, expr)];
    lines.extend(extra.map(|d| line(ResultSign::Approx, d)));
    lines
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

/// Desimalformen alene. Den står med `=` når den er den samme som den eksakte.
pub(crate) fn decimal(exact: Option<&ValueDto>, value: ValueDto, statement: bool) -> ResultLine {
    let sign = if statement {
        ResultSign::Gives
    } else if exact.is_some_and(|e| shows_exactly(e, &value)) {
        ResultSign::Equals
    } else {
        ResultSign::Approx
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

/// Er `exact` nøyaktig det samme som tallet `text`? Avgjort eksakt av motoren, ikke med flyttall.
pub(crate) fn same_value(exact: &Expr, text: &str) -> bool {
    let Ok(written) = setika_expr::parse(text) else { return false };
    let equal = Expr::Equation { lhs: Box::new(exact.clone()), rhs: Box::new(written) };
    setika_cas::decide(&equal) == Some(true)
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
/// form; `None` også når ingen tall endres (`x = sqrt(a)`).
fn symbolic_decimal(read: &Expr, degrees: bool) -> Option<Vec<ResultLine>> {
    if read.free_symbols().is_empty() || matches!(read, Expr::Assign { params: Some(_), .. }) {
        return None;
    }
    let decimal = rounded_expr(&engine::decimal_of(degrees, read).ok()?);
    // Bare når et tall faktisk er blitt desimaltall; `x/2 + a` som `a + x/2` er samme svar.
    if decimals(&decimal) <= decimals(read) {
        return None;
    }
    let value = shown(&decimal);
    let sign = if is_statement(read) {
        ResultSign::Gives
    } else if same_value(read, &value.text) {
        ResultSign::Equals
    } else {
        ResultSign::Approx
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
