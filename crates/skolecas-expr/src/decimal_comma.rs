//! Desimaltegnet er punktum, og komma skiller argumenter og listeledd. Et komma mellom to sifre,
//! uten mellomrom, ser ut som et desimaltegn; når teksten ikke lar seg lese, sier feilmeldingen det.

use crate::{Message, ParseError, Span, msg};

/// Et tall skrevet med komma, og slik det skal skrives.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DecimalComma {
    /// Tallet i teksten, i byte.
    pub span: Span,
    /// Tallet med punktum.
    pub corrected: String,
}

impl DecimalComma {
    pub fn message(&self) -> Message {
        msg!("decimalComma", name = &self.corrected)
    }
}

/// Tallet rundt kommaet i byte `at`, når det ser ut som et desimaltegn.
fn at(src: &str, at: usize) -> Option<DecimalComma> {
    let bytes = src.as_bytes();
    if bytes.get(at) != Some(&b',') {
        return None;
    }
    let start = at - bytes[..at].iter().rev().take_while(|b| b.is_ascii_digit()).count();
    let end = at + 1 + bytes[at + 1..].iter().take_while(|b| b.is_ascii_digit()).count();
    if start == at || end == at + 1 {
        return None;
    }
    // `x1,2` er to ledd, og `1.5,2` er to tall som alt er skrevet med punktum.
    let before = src[..start].chars().next_back();
    if before.is_some_and(|c| c.is_alphabetic() || c == '_' || c == '.' || c == '$')
        || bytes.get(end) == Some(&b'.')
    {
        return None;
    }
    let corrected = format!("{}.{}", &src[start..at], &src[at + 1..end]);
    Some(DecimalComma { span: Span::new(start, end), corrected })
}

/// Det første kommaet i `src`, utenom tekster i anførselstegn, som ser ut som et desimaltegn.
pub fn find_decimal_comma(src: &str) -> Option<DecimalComma> {
    let mut quoted = false;
    src.bytes().enumerate().find_map(|(i, b)| {
        quoted ^= b == b'"';
        (!quoted && b == b',').then(|| at(src, i)).flatten()
    })
}

/// Feilen med forklaringen om desimaltegn, når det er et desimalkomma som ga den.
pub(crate) fn explain(src: &str, error: ParseError) -> ParseError {
    // Parseren stanser ved kommaet. Feil antall argumenter og en `|` uten make meldes andre
    // steder, men kommer av det samme.
    let found = at(src, error.span.start).or_else(|| {
        let indirect = error.message.is("arity") || error.message.is("parse.unterminatedAbs");
        indirect.then(|| find_decimal_comma(src)).flatten()
    });
    match found {
        Some(comma) => ParseError::new(comma.message(), comma.span),
        None => error,
    }
}

/// Hvilke komma som kan utløse et forslag, også når mellomrom må bevares i mattefeltet.
enum Scope {
    Summary(usize),
    Command { normal: bool, open: usize },
    Pair { open: usize, candidate: Option<usize> },
    Other,
}

pub(crate) fn summary_commas(src: &str) -> Option<Vec<(usize, bool)>> {
    use crate::commands::{self, CasOp, Op, Owner};
    use crate::lexer::{ParseContext, Tok, lex};
    if !src.contains(',') || !src.contains('(') {
        return None;
    }
    let tokens = lex(src, &ParseContext::default()).ok()?;
    let mut stack = Vec::new();
    let mut changes = Vec::new();
    for (i, t) in tokens.iter().enumerate() {
        match t.tok {
            Tok::LParen => {
                let scope = match i.checked_sub(1).map(|j| &tokens[j].tok) {
                    Some(Tok::Name { name, .. }) if matches!(commands::find_any_case(Owner::List,name).map(|c|c.op),Some(Op::List(op)) if op.summarizes()) => {
                        Scope::Summary(changes.len())
                    }
                    Some(Tok::Name { name, .. })
                        if commands::named(name).any(|c| {
                            matches!(c.op, Op::Cas(CasOp::Solve) | Op::Distribution { .. })
                        }) =>
                    {
                        Scope::Command {
                            normal: commands::named(name).any(|c| {
                                matches!(
                                    c.op,
                                    Op::Distribution {
                                        family: commands::Distribution::Normal,
                                        inverse: false
                                    }
                                )
                            }),
                            open: i,
                        }
                    }
                    Some(Tok::Name { .. }) => Scope::Other,
                    _ => Scope::Pair { open: i, candidate: None },
                };
                stack.push(scope);
            }
            Tok::LBrack | Tok::LBrace | Tok::LAngle => stack.push(Scope::Other),
            Tok::RParen | Tok::RBrack | Tok::RBrace | Tok::RAngle => {
                if let Scope::Pair { candidate: Some(pos), .. } = stack.pop()? {
                    changes.push((pos, true));
                }
            }
            Tok::Semi => {
                let scope = stack.last_mut()?;
                if let Scope::Summary(start) = scope {
                    changes.truncate(*start);
                }
                *scope = Scope::Other;
            }
            Tok::Comma => {
                let pos = t.span.start;
                let numbers = i > 0
                    && matches!(tokens[i - 1].tok, Tok::Num(_))
                    && matches!(tokens.get(i + 1)?.tok, Tok::Num(_) | Tok::Scientific { .. });
                match stack.last_mut() {
                    Some(Scope::Summary(_)) if numbers => changes.push((pos, false)),
                    Some(Scope::Command { normal, open }) if numbers => {
                        let before = &src[tokens[i - 1].span.start..pos];
                        let after = &src[tokens[i + 1].span.end..];
                        if after.starts_with(char::is_alphabetic)
                            || (src[..tokens[i - 1].span.start].ends_with(',')
                                && (before.trim() == "0"
                                    || (*normal && i == *open + 6 && after.starts_with(')'))))
                        {
                            changes.push((pos, false));
                        }
                    }
                    Some(scope @ Scope::Pair { .. }) => {
                        if let Scope::Pair { open, candidate } = scope
                            && numbers
                            && candidate.is_none()
                            && i > *open + 3
                            && matches!(
                                tokens[i - 2].tok,
                                Tok::Plus | Tok::Minus | Tok::Star | Tok::Slash
                            )
                        {
                            *candidate = Some(pos);
                        } else {
                            *scope = Scope::Other;
                        }
                    }
                    _ => {}
                }
            }
            _ => {}
        }
    }
    changes.sort_unstable();
    (!changes.is_empty()).then_some(changes)
}

/// Hele rettingen og eventuelt desimaltallet som ble lest som del av et par.
pub fn decimal_suggestion(src: &str) -> Option<(String, Option<String>)> {
    let mut fixed = None;
    let mut number = None;
    let mut used_until = 0;
    for (pos, pair) in summary_commas(src)? {
        if let Some(found) = at(src, pos)
            && found.span.start >= used_until
        {
            fixed.get_or_insert_with(|| src.to_owned()).replace_range(pos..pos + 1, ".");
            if pair {
                number = Some(found.corrected);
            }
            used_until = found.span.end;
        }
    }
    Some((fixed?, number))
}

#[cfg(test)]
mod tests {
    use crate::parse;

    #[test]
    fn only_unspaced_summary_arguments_offer_decimals() {
        let suggest = |s: &str| super::decimal_suggestion(s).map(|v| v.0);
        for (input, wanted) in [
            ("(1200 + 0,45x)", "(1200 + 0.45x)"),
            ("Binomisk(10,0,3,2)", "Binomisk(10,0.3,2)"),
            ("Løs(0,5x=30;x)", "Løs(0.5x=30;x)"),
            ("Maks(2,5)", "Maks(2.5)"),
            ("Sum(2,5, 4)", "Sum(2.5, 4)"),
            ("Snitt(1,5, 2,5)", "Snitt(1.5, 2.5)"),
            ("2*Median(-1,5, 3)", "2*Median(-1.5, 3)"),
            ("Mean(1,5, 4)", "Mean(1.5, 4)"),
            ("Sum(1,2,3)", "Sum(1.2,3)"),
        ] {
            assert_eq!(suggest(input).as_deref(), Some(wanted), "{input}");
        }
        for input in [
            "(1,2)",
            "3*(1,2)",
            "(-1,2)",
            "(2+1,2,3)",
            "Maks(2, 5)",
            "Maks(2.5,4)",
            "Sum(k^2; k,1,10)",
            "Sum({2,5})",
            "Sum((2,5), 7)",
            "Sum(sin(2,5), 7)",
            "Liste(1,2)",
            "A = (2,5)",
            "f(2,5)",
            "2,5",
        ] {
            assert_eq!(suggest(input), None, "{input}");
        }
    }

    #[test]
    fn a_comma_that_looks_like_a_decimal_separator_is_explained() {
        for (text, corrected) in [
            ("2,5*4", "2.5"),
            ("x^2,5", "2.5"),
            ("f(x) = 100*1,03^x", "1.03"),
            ("p = 0,3", "0.3"),
            ("a := 2,5", "2.5"),
            ("k: y = 2,5x", "2.5"),
            ("2x+5,5=10", "5.5"),
            ("-1,96", "1.96"),
            ("sin(2,5)", "2.5"),
            ("sqrt(2,25) + 1", "2.25"),
            ("|2,5|", "2.5"),
        ] {
            let error = parse(text).expect_err(text);
            assert_eq!(error.decimal_comma(), Some(corrected), "{text}: {error}");
            let marked = &text[error.span.start..error.span.end];
            assert_eq!(marked.replace(',', "."), corrected, "{text}");
        }
    }

    #[test]
    fn commas_that_separate_things_are_left_alone() {
        for text in ["f(2,5)", "(2,5)", "{1,5}", "Sum(1,5)", "max(2,5)", "[1,5]", "log(2,8)"] {
            assert!(parse(text).is_ok(), "{text}");
        }
        for text in ["2, 5", "x1,5 +", "1.5,2", "(1,5", "a,b", "Tekst(\"1,5 kg\") 2"] {
            let error = parse(text).expect_err(text);
            assert_eq!(error.decimal_comma(), None, "{text}: {error}");
        }
    }
}
