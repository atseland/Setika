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
        indirect
            .then(|| find_decimal_comma(src))
            .flatten()
            .or_else(|| own_argument_comma(src, &error))
    });
    match found {
        Some(comma) => ParseError::new(comma.message(), comma.span),
        None => error,
    }
}

/// E46 (N4): `Løs(2,5x = 10; x)` tolkes som likningssettet `{2, 5x = 10}`, og `2 = 0` gir `{}` som
/// ser ut som et svar. Har leddene i en løsekommando både en likning og et ledd uten `=` eller
/// ulikhet, og teksten et komma mellom sifre, er kommaet ment som desimaltegn: feilen med punktum.
/// En betingelse etter et uttrykk (`Løs(x^2 - 4, 0 < x < 5)`) er ingen likning og står.
pub(crate) fn mixed_solve(src: &str, expr: &crate::Expr) -> Option<ParseError> {
    use crate::commands::{CasOp, OdeOp, Op};
    use crate::{BinaryOp, Expr};
    fn mixed(e: &Expr) -> bool {
        if let Expr::Call { name, args } = e
            && crate::commands::named(name).any(|c| {
                matches!(
                    c.op,
                    Op::Cas(CasOp::Solve | CasOp::ComplexSolve | CasOp::Ode)
                        | Op::NumericOde(OdeOp::Solve)
                )
            })
        {
            // Leddene før semikolonet, eller en liste først.
            let items: Vec<&Expr> = match args.first() {
                Some(Expr::List(items)) => items.iter().collect(),
                _ => args
                    .iter()
                    .take_while(|a| !matches!(a, Expr::Call { name, .. } if name == ";"))
                    .collect(),
            };
            let equation = items.iter().any(|i| matches!(i, Expr::Equation { .. }));
            // Et regneuttrykk, ikke en betingelse (`0 <= x <= 3` er `og` mellom to ulikheter).
            let bare = items.iter().any(|i| match i {
                Expr::Number(_) | Expr::Symbol(_) | Expr::Constant(_) | Expr::Unary { .. } => true,
                Expr::Binary { op, .. } => !matches!(op, BinaryOp::And | BinaryOp::Or),
                _ => false,
            });
            if equation && bare {
                return true;
            }
        }
        e.children().into_iter().any(mixed)
    }
    if !src.contains(',') || !mixed(expr) {
        return None;
    }
    find_decimal_comma(src).map(|comma| ParseError::new(comma.message(), comma.span))
}

/// For `parse.semicolonTwice` og `parse.semicolonOnce` (uten eksempel): et desimalkomma som står rett i argumentlisten til kallet
/// (`Normal(0; 1; 1,96)`), ikke i en liste eller et nøstet kall. `Løs` beholder parserens eget
/// forslag med søkeområdet (`Løs(x^2 = 4; x; 0,10)`).
fn own_argument_comma(src: &str, error: &ParseError) -> Option<DecimalComma> {
    use crate::commands::{self, CasOp, Op};
    if !error.message.is("parse.semicolonTwice") && !error.message.is("parse.semicolonOnce") {
        return None;
    }
    let name = src.get(error.span.start..error.span.end)?;
    if commands::named(name).any(|c| matches!(c.op, Op::Cas(CasOp::Solve))) {
        return None;
    }
    let mut depth = 0_i32;
    let mut quoted = false;
    for (i, b) in src.bytes().enumerate().skip(error.span.end) {
        quoted ^= b == b'"';
        match b {
            _ if quoted => {}
            b'(' | b'[' | b'{' => depth += 1,
            b')' | b']' | b'}' => depth -= 1,
            b',' if depth == 1 => {
                if let Some(found) = at(src, i) {
                    return Some(found);
                }
            }
            _ => {}
        }
        if depth <= 0 && i > error.span.end {
            break;
        }
    }
    None
}

/// Hvilke komma som kan utløse et forslag, også når mellomrom må bevares i mattefeltet.
enum Scope {
    Summary(usize),
    Command { normal: bool, solve: bool, open: usize },
    Pair { open: usize, candidate: Option<usize> },
    Other,
}

/// Står `tokens` (fra kallets parentes til tallet) etter nøyaktig ett kommaskille på øverste nivå?
/// Sannsynligheten er andre argument: `Binomisk(10, 0,3, 2)`, men `Binomisk(10, 0.3, 0,1)` har
/// 0 som tredje argument og 1 som flagg.
fn second_argument(tokens: &[crate::lexer::Token]) -> bool {
    use crate::lexer::Tok;
    let mut depth = 0_i32;
    let mut commas = 0;
    for t in tokens {
        match t.tok {
            Tok::LParen | Tok::LBrack | Tok::LBrace | Tok::LAngle => depth += 1,
            Tok::RParen | Tok::RBrack | Tok::RBrace | Tok::RAngle => depth -= 1,
            Tok::Comma if depth == 0 => commas += 1,
            _ => {}
        }
    }
    commas == 1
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
                            solve: commands::named(name)
                                .any(|c| matches!(c.op, Op::Cas(CasOp::Solve))),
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
                    Some(Scope::Command { normal, solve, open }) if numbers => {
                        let before = &src[tokens[i - 1].span.start..pos];
                        let after = &src[tokens[i + 1].span.end..];
                        // Et siffer etter et regnetegn i `Løs`, alene som et ledd til slutt:
                        // `Løs(x^2 = 2,25)` har ikke noe søkeområde som heter 25.
                        let bare_after_operator = *solve
                            && i >= 2
                            && matches!(
                                tokens[i - 2].tok,
                                Tok::Eq
                                    | Tok::Plus
                                    | Tok::Minus
                                    | Tok::Star
                                    | Tok::Slash
                                    | Tok::Lt
                                    | Tok::Le
                                    | Tok::Gt
                                    | Tok::Ge
                            )
                            && matches!(
                                tokens.get(i + 2).map(|t| &t.tok),
                                Some(Tok::RParen | Tok::Semi | Tok::Comma)
                            );
                        // `Normal(0, 1, -1,96)`: minustegnet hører til tallet, ikke til skillet.
                        let negative = i >= 2 && matches!(tokens[i - 2].tok, Tok::Minus);
                        let lead = src[..tokens[i - 1].span.start].trim_end();
                        let lead = lead.strip_suffix('-').map_or(lead, str::trim_end);
                        // `Poisson(3, 0,1)` og `Normal(0, 1, 2,1)` leses som to argumenter, med
                        // kumulativ-flagget sist: et gyldig kall, så ikke et forslag.
                        let flag_last = !*solve
                            && matches!(
                                &src[tokens[i + 1].span.start..tokens[i + 1].span.end],
                                "0" | "1"
                            )
                            && after.trim_start().starts_with(')');
                        if !flag_last
                            && (after.starts_with(char::is_alphabetic)
                                || bare_after_operator
                                || (lead.ends_with(',')
                                    && ((before.trim() == "0"
                                        && second_argument(&tokens[*open + 1..i - 1]))
                                        || (*normal
                                            && i == *open + 6 + usize::from(negative)
                                            && after.starts_with(')')))))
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

    /// E46 (N4): et desimalkomma som gjør likningen i en løsekommando til et sett med et ledd
    /// uten `=`, er en feil med punktum; likningssett og betingelser står.
    #[test]
    fn a_decimal_comma_that_splits_an_equation_in_solve_is_an_error() {
        for (input, number) in [
            ("Løs(2,5x=10;x)", "2.5"),
            ("Løs(x + 0,5x = 30; x)", "0.5"),
            ("Løs(3x = 1,5)", "1.5"),
            ("KLøs(1,5x = 3)", "1.5"),
            ("LøsODE(y' = 0,5y, y(0) = 3)", "0.5"),
        ] {
            let error = parse(input).expect_err(input);
            assert!(error.message.is("decimalComma"), "{input}: {error:?}");
            assert_eq!(error.message.text_param("name"), Some(number), "{input}");
        }
        for input in [
            "Løs(x+y=2,5x-y=1)",
            "Løs(x^2=4,0<x)",
            "Løs(x=1,0<=x<=3; x)",
            "Løs(x^2 - 4, x > 0)",
            "Løs({x + y, x - y = 2})",
        ] {
            assert!(parse(input).is_ok(), "{input}");
        }
    }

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
            ("Binomisk(10, 0,3, 2)", "Binomisk(10, 0.3, 2)"),
            ("Normal(0, 1, 1,96)", "Normal(0, 1, 1.96)"),
            ("Løs(x^2 = 2,25)", "Løs(x^2 = 2.25)"),
            ("Løs(x^2 = 2,25; x)", "Løs(x^2 = 2.25; x)"),
            ("Normal(0,1,-1,96)", "Normal(0,1,-1.96)"),
            ("Binomisk(f(1, 2), 0,3, 2)", "Binomisk(f(1, 2), 0.3, 2)"),
            ("Normal(0, 1, - 1,96)", "Normal(0, 1, - 1.96)"),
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
            "(1, 2)",
            "Binomisk(10, 3, 2)",
            "Binomisk(10, 0.3, 0,1)",
            "Poisson(3, 0,1)",
            "Normal(0, 1, 2,1)",
            "Normal(0,1,2,0)",
            "Binomisk(10,0.3,0,1)",
            "Løs(x^2 = 4, x > 0)",
            "Løs(x = 2, 5 = y)",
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

    /// Semikolon mellom argumentene og desimalkomma sist: forslaget skal peke på punktum, ikke
    /// på et nytt kall med `1, 96` som to tall.
    #[test]
    fn semicolons_with_a_decimal_comma_name_the_decimal_point() {
        let error = parse("Normal(0; 1; 1,96)").expect_err("semikolon");
        assert_eq!(error.decimal_comma(), Some("1.96"), "{error}");
        // Intervallforslaget til `Løs` og komma i nøstede lister er parserens.
        for text in ["Løs(x^2 = 4; x; 0,10)", "Normal(0; 1; {1,96})", "Normal(0; 1; f(1,96))"] {
            let error = parse(text).expect_err(text);
            assert_eq!(error.decimal_comma(), None, "{text}: {error}");
        }
        let error = parse("Deriver(x; y; z)").expect_err("semikolon");
        assert!(error.message.is("parse.semicolonOnce"), "{error}");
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
