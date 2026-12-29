//! Kalkulatoren: eksakt regning med brøker og røtter, desimaltall ved siden av og tidligere svar
//! som `ans`. Den er en frakoblet flate: den regner bare med det som står i regnestykket (tall,
//! konstanter, innebygde funksjoner og tidligere svar) og ser ikke dokumentets objekter. Et navn
//! fra figuren, som en glider `a` eller en funksjon `f`, er for Kalkulatoren et navn uten verdi,
//! akkurat som når figuren er tom. Det eneste som hentes fra dokumentet, er vinkelenheten.
//! Ingenting lagres i dokumentet.

mod history;

pub(crate) use history::History;
pub use history::{CalcEntry, CalcRun};

use setika_doc::Language;
use setika_expr::Message;
use setika_expr::msg;
use setika_expr::{
    EmptyEnv, Expr, ParseError, eval_f64, language_scope, parse_with, to_latex, to_text,
};
use setika_geo::angles;

use setika_geo::Construction;

use crate::cas::degree_answer;
use crate::cas::engine::{self, Definition, Definitions, shown};
use crate::format::{Value, rounded_expr};
use crate::result;
use crate::{CalcDto, CalcResult, CalcTranslation, CasMode, Session, ValueDto};

/// Flest tidligere svar som kan refereres.
const MAX_ANSWERS: usize = 100;

/// Navnet på det siste svaret; `ans1`, `ans2` … er svarene i rekkefølge.
const ANSWER: &str = "ans";

/// Desimalverdien av et svar: ett tall, eller et uttrykk som skrives som det eksakte svaret.
enum Decimal {
    Number(f64),
    Written(Expr),
}

/// Svaret med linjene det vises med, på språket som gjelder; `read` er det eksakte svaret slik
/// det leses.
fn written(input: &Expr, read: &Expr, decimal: &Decimal) -> CalcDto {
    let input_latex = to_latex(input);
    let exact = shown(read);
    let decimal: ValueDto = match decimal {
        Decimal::Number(v) => Value::Number(*v).dto(),
        Decimal::Written(e) => shown(e),
    };
    let statement = result::is_statement(read);
    let decimal_result = vec![result::decimal(Some(&exact), decimal.clone(), statement)];
    // Et langt eksakt svar vises som desimaltall, som i en CAS-rad (D81). `ans` er fortsatt eksakt.
    let lines = match result::long(read) {
        true => decimal_result.clone(),
        false => {
            result::exact(result::sign_of(read), exact.clone(), read, || Some(decimal.clone()))
        }
    };
    let (note, translations) = (None, Vec::new());
    // En vinkel merket med gradtegn brukes videre som `30°` (E146).
    let reuse = to_text(&degree_answer::written(read));
    CalcDto {
        input_latex,
        exact,
        decimal,
        reuse,
        result: lines,
        decimal_result,
        decimal_suggestion: None,
        pair_decimal: None,
        scientific_note: None,
        note,
        translations,
    }
}

/// Svaret på språket `chosen`, med oversettelsene der ordlyden er en annen. `note` er en kode
/// med verdier, og oversettes av grensesnittet.
fn answered(
    chosen: Language,
    input: &Expr,
    read: &Expr,
    decimal: &Decimal,
    note: Option<Message>,
) -> CalcResult {
    let mut answer = written(input, read, decimal);
    answer.note = note.map(Into::into);
    for language in Language::ALL.into_iter().filter(|l| *l != chosen) {
        let _words = language_scope(language.code());
        let other = written(input, read, decimal);
        let differs = other.input_latex != answer.input_latex
            || other.result != answer.result
            || other.decimal_result != answer.decimal_result;
        if differs {
            answer.translations.push(CalcTranslation {
                language,
                input_latex: other.input_latex,
                exact: other.exact,
                decimal: other.decimal,
                result: other.result,
                decimal_result: other.decimal_result,
            });
        }
    }
    CalcResult::Ok { answer: Box::new(answer) }
}

/// `ans` eller `ans3`, også med store bokstaver (`Ans`, `ANS`, L4-C-9): det som står etter
/// `ans`, altså nummeret eller ingenting.
fn answer_number(name: &str) -> Option<&str> {
    let n = name
        .get(..ANSWER.len())
        .filter(|p| p.eq_ignore_ascii_case(ANSWER))
        .map(|_| &name[ANSWER.len()..])?;
    n.bytes().all(|b| b.is_ascii_digit()).then_some(n)
}

fn names_answer(name: &str) -> bool {
    answer_number(name).is_some()
}

/// Har svaret et vilkår («når a ≥ 0», «k ∈ ℤ»)? Bare slike skrives annerledes enn de leses.
fn conditional(answer: &Expr) -> bool {
    setika_cas::has_conditions(answer) && setika_cas::display_text(answer) != to_text(answer)
}

/// Står et vilkår i `expr` et sted der `shown`, teksten svaret vises med, har den interne formen?
/// Vilkår skrives ut ved svaret selv og i lister, men ikke i punkter eller funksjonsuttrykk.
fn unrendered(expr: &Expr, shown: &str) -> bool {
    matches!(expr, Expr::Call { .. }) && conditional(expr) && shown.contains(&to_text(expr))
        || expr.children().into_iter().any(|part| unrendered(part, shown))
}

fn failure(e: Message, text: &str) -> CalcResult {
    let error = crate::errors::explained(e, text).into();
    CalcResult::Error { error, start: 0, end: text.encode_utf16().count() }
}

impl Session {
    /// Regn ut uten å lagre noe. `answers` er de tidligere svarene ([`CalcDto::reuse`]), eldste
    /// først.
    pub fn calculate(&self, text: &str, answers: &[String]) -> CalcResult {
        let _format = self.format_scope();
        let degrees = self.construction().degrees();
        // Et tomt dokument med dokumentets vinkelenhet: Kalkulatoren ser ikke figurens objekter.
        let mut blank = Construction::new();
        blank.set_degrees(degrees);
        let c = &blank;
        // Motoren regner i radianer, som i CAS-radene.
        let radians = |e: Expr| if degrees { angles::radian_form(&e) } else { e };
        let answers = &answers[answers.len().saturating_sub(MAX_ANSWERS)..];
        let mut ctx = c.parse_context();
        // Alle numrene er navn, ellers leses `ans5` før det finnes som `ans·5`. Også `Ans` og
        // `ANS`, som på lommeregnerne (L4-C-9).
        let names: Vec<String> = [ANSWER, "Ans", "ANS"]
            .into_iter()
            .flat_map(|a| {
                (0..=MAX_ANSWERS).map(move |n| match n {
                    0 => a.to_owned(),
                    n => format!("{a}{n}"),
                })
            })
            .collect();
        for name in &names {
            ctx.define_variable(name.clone());
        }
        let parsed = parse_with(text, &ctx);
        let expr = match parsed {
            Ok(expr) => expr,
            Err(ParseError { mut message, span }) => {
                // E137: et navn som bare finnes i dokumentet, er ingen funksjon her. Meldingen sier
                // hvorfor, i stedet for å foreslå `*` (D358 Q2).
                if message.code == "parse.notAFunction"
                    && let Some(name) = message.text_param("name")
                    && self.construction().name_taken(name)
                {
                    message = msg!("calc.documentName", name = name.to_owned());
                }
                let at = |byte: usize| text.get(..byte).map_or(0, |s| s.encode_utf16().count());
                return CalcResult::Error {
                    error: message.into(),
                    start: at(span.start),
                    end: at(span.end),
                };
            }
        };
        let mut definitions = Definitions::new();
        let used = expr.free_symbols();
        // Det første brukte svaret som har et vilkår.
        let mut limited = None;
        let mut previous = Vec::new();
        for name in used.iter().filter(|n| names_answer(n)) {
            let answer = match answer_number(name) {
                Some("") => answers.last(),
                Some(n) => n.parse::<usize>().ok().and_then(|n| answers.get(n.checked_sub(1)?)),
                None => None,
            };
            let Some(answer) = answer else {
                let message = match answers.is_empty() {
                    true => msg!("noAnswer"),
                    false => msg!("calc.noSuchAnswer", name = name),
                };
                return failure(message, text);
            };
            let value = match c.parse_stored(answer) {
                Ok(value) => value,
                Err(e) => {
                    return failure(
                        msg!("calc.unreadAnswer", name = name, reason = e.message),
                        text,
                    );
                }
            };
            if conditional(&value) {
                limited.get_or_insert_with(|| name.clone());
            }
            // Svaret står slik det ble lest, så det regnes om som annen inntasting.
            previous.push((name.clone(), value.clone()));
            definitions.insert(name.clone(), Definition::plain(None, radians(value)));
        }
        // Alene gjentas svaret; regnet videre med kan et vilkår stoppe utregningen.
        let refusal = |reason: Message| match &limited {
            Some(name) if !matches!(&expr, Expr::Symbol(_)) => {
                msg!("calc.conditionalAnswer", name = name, reason = reason)
            }
            _ => reason,
        };
        let input = expr.clone();
        let asked = radians(expr.clone());
        let cas = self.cas();
        // Fordelinger kjenner den symbolske motoren ikke.
        let mut used = Vec::new();
        // Fordelingene regnes utenom motoren: ingen merker fra et tidligere spørsmål.
        setika_cas::clear_approximation();
        let exact = match crate::probability::cas_value(CasMode::Exact, &asked, c) {
            Some(Ok(value)) => value,
            Some(Err(message)) => return failure(refusal(message), text),
            None => {
                let (answer, names) = cas.evaluate_tracked(CasMode::Exact, &asked, &definitions);
                used = names;
                // Fordelingene motoren lot stå (`Sum(Binomisk(…, k, …), k, 0, 3)`), regnet ut
                // som i CAS-radene (E37 (5)).
                let answer = answer
                    .and_then(|a| crate::probability::computed_in_answer(&a, c).unwrap_or(Ok(a)));
                match answer {
                    Ok(result) => result,
                    Err(message) => {
                        return failure(refusal(message), text);
                    }
                }
            }
        };
        // Merknaden om hvor sikkert svaret er, også under et eksakt svar, som på CAS-raden (E97).
        let approximated = setika_cas::was_approximated();
        let fallback = crate::solve_note::caveat(
            crate::solve_note::operation(&asked),
            setika_cas::caveat(),
            approximated,
        );
        let question = engine::with_functions(&asked, &definitions);
        let read = angles::read_back(degrees, &question, &exact);
        // E146: en vinkel i Grader overalt står med gradtegn, også når den kom fra et svar.
        let angle = degrees
            && degree_answer::is_angle(&input, &|name| {
                let (_, value) = previous.iter().find(|(n, _)| n == name)?;
                Some(degree_answer::is_angle(value, &|_| None))
            });
        let read = if angle { degree_answer::marked(read) } else { read };
        if limited.is_some() && unrendered(&read, &setika_cas::display_text(&read)) {
            return failure(refusal(msg!("calc.conditionPlace")), text);
        }
        // Desimaltallene regnes av svaret på radianform.
        let number = eval_f64(&exact, &EmptyEnv).ok().filter(|v| v.is_finite());
        // Vinkelsvar på likninger har gradtegn.
        let solutions = setika_cas::degree_decimal(&read, engine::DIGITS).and_then(Result::ok);
        let decimal = match (number, solutions) {
            // Et tall merket som vinkel står med gradtegn også som desimaltall.
            (_, Some(solutions)) => Decimal::Written(rounded_expr(&solutions)),
            (Some(v), None) => Decimal::Number(v),
            (None, None) => match cas.evaluate(CasMode::Numeric, &exact, &Default::default()) {
                Ok(result) => {
                    Decimal::Written(rounded_expr(&angles::read_back(degrees, &question, &result)))
                }
                Err(message) => {
                    return failure(refusal(message), text);
                }
            },
        };
        let note = crate::solve_note::empty_solution(&asked, &exact, |complex| {
            cas.evaluate(CasMode::Exact, &complex, &definitions).ok()
        });
        let approximate = approximated && fallback.is_some();
        let mut result = answered(self.language, &input, &read, &decimal, fallback.or(note));
        if let CalcResult::Ok { answer } = &mut result {
            if setika_cas::has_decimal(&expr)
                || used.iter().any(|n| {
                    definitions
                        .get(n)
                        .is_some_and(|d| d.pieces.iter().any(|p| setika_cas::has_decimal(&p.value)))
                })
            {
                answer.result.clone_from(&answer.decimal_result);
                for other in &mut answer.translations {
                    other.result.clone_from(&other.decimal_result);
                }
            }
            if approximate {
                for line in answer.result.iter_mut().chain(&mut answer.decimal_result) {
                    line.sign = crate::ResultSign::Approx;
                }
                for other in &mut answer.translations {
                    for line in other.result.iter_mut().chain(&mut other.decimal_result) {
                        line.sign = crate::ResultSign::Approx;
                    }
                }
            }
            // D374: et avrundet navn med en verdi har `≈` i selve svaret.
            for line in answer.result.iter_mut().chain(&mut answer.decimal_result).chain(
                answer
                    .translations
                    .iter_mut()
                    .flat_map(|o| o.result.iter_mut().chain(o.decimal_result.iter_mut())),
            ) {
                result::approximate_in_answer(line);
            }
            answer.scientific_note = crate::format::scientific_note(text);
            answer.decimal_suggestion =
                setika_expr::decimal_suggestion(text).and_then(|(fixed, pair)| {
                    answer.pair_decimal = pair;
                    if previous.is_empty() {
                        return Some(fixed);
                    }
                    // Forslaget kan godtas lenge etter at ans og radnumrene har endret seg.
                    fn freeze(e: &Expr, previous: &[(String, Expr)]) -> Expr {
                        if let Expr::Symbol(s) = e
                            && let Some((_, v)) = previous.iter().find(|(n, _)| n == s)
                        {
                            return v.clone();
                        }
                        e.map_children(|child| freeze(child, previous))
                    }
                    Some(to_text(&freeze(&parse_with(&fixed, &ctx).ok()?, &previous)))
                });
        }
        result
    }
}
