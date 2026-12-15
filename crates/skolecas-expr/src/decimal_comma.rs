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

/// Skilletegn mellom tall i oppsummeringskommandoer, uten komma i f.eks. lister og punkter.
pub(crate) fn summary_commas(src: &str) -> Option<Vec<usize>> {
    use crate::commands::{Op, Owner, find_any_case};
    use crate::lexer::{ParseContext, Tok, lex};

    if !src.contains(',') || !src.contains('(') {
        return None;
    }
    let tokens = lex(src, &ParseContext::default()).ok()?;
    let mut stack = Vec::new();
    let mut changes = Vec::new();

    for (i, token) in tokens.iter().enumerate() {
        match token.tok {
            Tok::LParen => {
                let summary = i > 0
                    && matches!(&tokens[i - 1].tok, Tok::Name { name, .. }
                    if matches!(find_any_case(Owner::List, name).map(|cmd| cmd.op),
                        Some(Op::List(op)) if op.summarizes()));
                let command = i.checked_sub(1).and_then(|j| match &tokens[j].tok {
                    Tok::Name { name, .. } => Some(name),
                    _ => None,
                });
                let sensitive = command.is_some_and(|name| {
                    crate::commands::named(name).any(|c| {
                        matches!(
                            c.op,
                            Op::Cas(crate::commands::CasOp::Solve) | Op::Distribution { .. }
                        )
                    })
                });
                stack.push((summary, changes.len(), sensitive, command.is_none()));
            }
            Tok::LBrack | Tok::LBrace | Tok::LAngle => {
                stack.push((false, changes.len(), false, false));
            }
            Tok::RParen | Tok::RBrack | Tok::RBrace | Tok::RAngle => {
                stack.pop()?;
            }
            // Semikolon skiller f.eks. summetegnets uttrykk fra indeks og grenser.
            Tok::Semi => {
                if let Some((active, start, sensitive, pair)) = stack.last_mut() {
                    if *active {
                        changes.truncate(*start);
                    }
                    *active = false;
                    *sensitive = false;
                    *pair = false;
                }
            }
            Tok::Comma
                if stack.last().is_some_and(|&(summary, _, sensitive, pair)| {
                    summary
                        || (sensitive
                            && (src[token.span.start..].starts_with(',')
                                && src[..token.span.start].ends_with('0')
                                && at(src, token.span.start)
                                    .is_some_and(|v| v.corrected.starts_with("0."))))
                        || (pair
                            && i >= 2
                            && matches!(
                                tokens[i - 2].tok,
                                Tok::Plus | Tok::Minus | Tok::Star | Tok::Slash
                            ))
                }) && matches!(tokens[i - 1].tok, Tok::Num(_))
                    && matches!(tokens.get(i + 1)?.tok, Tok::Num(_) | Tok::Scientific { .. }) =>
            {
                changes.push(token.span.start);
            }
            _ => {}
        }
    }
    (!changes.is_empty()).then_some(changes)
}

/// Mulig desimalkomma i et gyldig statistikkall. Bare et forslag: argumentene
/// i det opprinnelige uttrykket skal fortsatt regnes hver for seg.
pub fn summary_decimal_suggestion(src: &str) -> Option<String> {
    let mut fixed = None;
    // Ett siffer kan ikke brukes på begge sider av to desimaltegn i f.eks. 1,2,3.
    let mut used_until = 0;
    for pos in summary_commas(src)? {
        if let Some(found) = at(src, pos)
            && found.span.start >= used_until
        {
            fixed.get_or_insert_with(|| src.to_owned()).replace_range(pos..pos + 1, ".");
            used_until = found.span.end;
        }
    }
    fixed
}

#[cfg(test)]
mod tests {
    use crate::parse;

    #[test]
    fn only_unspaced_summary_arguments_offer_decimals() {
        use super::summary_decimal_suggestion as suggest;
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
