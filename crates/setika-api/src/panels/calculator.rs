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
use setika_expr::{Expr, ParseError, language_scope, parse_with, to_latex, to_text};
use setika_geo::{Construction, angles};

use crate::cas::degree_answer;
use crate::cas::engine::{Definition, Definitions, shown};
use crate::cas::rows::{Alone, Question, alone, carried_decimals};
use crate::result;
use crate::{CalcDto, CalcResult, CalcReuse, CalcTranslation, Session};

/// Flest tidligere svar som kan refereres.
const MAX_ANSWERS: usize = 100;

/// Navnet på det siste svaret; `ans1`, `ans2` … er svarene i rekkefølge.
const ANSWER: &str = "ans";

/// Svaret skrevet på språket som gjelder. `note` er en kode med verdier, og oversettes av
/// grensesnittet.
fn written(input: &Expr, answer: Alone) -> CalcDto {
    let mut decimal_result = answer.decimal.unwrap_or_else(|| answer.lines.clone());
    // Et langt eksakt svar vises som desimaltall, som i en CAS-rad (D81). `ans` er fortsatt eksakt.
    let mut result = if answer.long { decimal_result.clone() } else { answer.lines };
    // D374: et avrundet navn med en verdi har `≈` i selve svaret.
    for line in result.iter_mut().chain(&mut decimal_result) {
        result::approximate_in_answer(line);
    }
    let decimal = decimal_result.first().map_or_else(|| answer.shown.clone(), |l| l.value.clone());
    CalcDto {
        input_latex: to_latex(input),
        exact: answer.shown,
        decimal,
        // En vinkel merket med gradtegn brukes videre som `30°` (E146).
        reuse: CalcReuse {
            text: to_text(&degree_answer::written(&answer.read)),
            approximate: answer.approximate,
            from_decimals: answer.from_decimals,
        },
        result,
        decimal_result,
        boolean: answer.boolean,
        decimal_suggestion: None,
        pair_decimal: None,
        scientific_note: None,
        note: answer.note.map(Into::into),
        translations: Vec::new(),
    }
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

/// `f` når `f'(2)` står uregnet i svaret: derivertnavnet leses også når `f` er ukjent.
fn derivative(expr: &Expr) -> Option<&str> {
    match expr {
        Expr::Call { name, .. } if name.ends_with('\'') => Some(name.trim_end_matches('\'')),
        other => other.children().into_iter().find_map(derivative),
    }
}

fn failure(e: Message, text: &str) -> CalcResult {
    let error = crate::errors::explained(e, text).into();
    CalcResult::Error { error, start: 0, end: text.encode_utf16().count() }
}

impl Session {
    /// Regn ut uten å lagre noe. `answers` er de tidligere svarene ([`CalcDto::reuse`]), eldste
    /// først.
    pub fn calculate(&self, text: &str, answers: &[CalcReuse]) -> CalcResult {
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
        let used = expr.free_symbols();
        // `f^2(3)` med en funksjon `f` i dokumentet leses her som et tall ganget med 3.
        if used.iter().any(|name| self.construction().name_taken(name))
            && let Err(e) = parse_with(text, &self.construction().parse_context())
            && matches!(
                &*e.message.code,
                "parse.functionPower"
                    | "parse.inverseNotation"
                    | "parse.inverseCall"
                    | "parse.inverseAlone"
            )
            && let Some(name) = e.message.text_param("name")
        {
            return failure(msg!("calc.documentName", name = name.to_owned()), text);
        }
        let mut definitions = Definitions::new();
        // Det første brukte svaret som har et vilkår.
        let mut limited = None;
        let mut previous = Vec::new();
        let mut inexact = Vec::new();
        let mut digits_only = Vec::new();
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
            let value = match c.parse_stored(&answer.text) {
                Ok(value) if answer.from_decimals => carried_decimals(&value),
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
            if answer.approximate {
                inexact.push(name.clone());
            } else if !answer.from_decimals && setika_cas::has_decimal(&value) {
                digits_only.push(name.clone());
            }
            // Et svar `x = -2 ∨ x = 2` er alternativer også når `Løs` leser det (#274).
            let solutions = setika_cas::solution_groups(&value).is_some();
            let definition = Definition::plain(None, radians(value)).of_solutions(solutions);
            definitions.insert(name.clone(), definition);
        }
        // Alene gjentas svaret; regnet videre med kan et vilkår stoppe utregningen.
        let refusal = |reason: Message| match &limited {
            Some(name) if !matches!(&expr, Expr::Symbol(_)) => {
                msg!("calc.conditionalAnswer", name = name, reason = reason)
            }
            _ => reason,
        };
        // E146: en vinkel i Grader overalt står med gradtegn, også når den kom fra et svar.
        let angle = degrees
            && degree_answer::is_angle(&expr, &|name| {
                let (_, value) = previous.iter().find(|(n, _)| n == name)?;
                Some(degree_answer::is_angle(value, &|_| None))
            });
        let asked = radians(expr.clone());
        let question = Question { text, written: &expr, asked: &asked, angle };
        let inexact = |name: &str| inexact.iter().any(|n| n == name);
        let digits_only = |name: &str| digits_only.iter().any(|n| n == name);
        let answered = || alone(&question, c, self.cas(), &definitions, &inexact, &digits_only);
        let answer = match answered() {
            Ok(answer) => answer,
            Err(message) => return failure(refusal(message), text),
        };
        let read = answer.read.clone();
        if let Some(name) = derivative(&read).filter(|n| self.construction().name_taken(n)) {
            return failure(msg!("calc.documentName", name = name.to_owned()), text);
        }
        if limited.is_some() && unrendered(&read, &setika_cas::display_text(&read)) {
            return failure(refusal(msg!("calc.conditionPlace")), text);
        }
        let mut answer = written(&expr, answer);
        // Svaret på de andre språkene, der ordlyden er en annen. Motoren husker svaret.
        let words = || (to_latex(&expr), shown(&read));
        let own = words();
        for language in Language::ALL.into_iter().filter(|l| *l != self.language) {
            let _words = language_scope(language.code());
            if words() != own
                && let Ok(other) = answered()
            {
                let other = written(&expr, other);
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
        CalcResult::Ok { answer: Box::new(answer) }
    }
}
