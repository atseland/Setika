//! Pratt-parser.
//!
//! [`definition`] avgjør hva som er en tilordning, [`pratt`] er presedenskjernen, [`operands`]
//! leser operandene og [`application`] kallene av innebygde funksjoner.

mod application;
mod definition;
mod operands;
mod pratt;

use crate::lexer::{self, ParseContext, Tok, Token};
use crate::{Constant, Expr, ParseError, Span, msg};

pub use definition::{TopEquality, as_check, top_level_equality};
pub(crate) use definition::{assigns_with_equals, equals_defines};

/// Hvor store tekster som tolkes.
struct Limits {
    /// Sjekkes før noe annet, så ingen del av tolkingen får urimelig mye å gjøre.
    bytes: usize,
    tokens: usize,
    /// Nøsting av parenteser, prefiksoperatorer og potenser: parserens egen rekursjon.
    nesting: usize,
    /// Høyden på syntakstreet. Alt som går gjennom treet, er rekursivt, og venstrekjeder som
    /// `1+1+…` og `x!!!…` gjør treet dypt uten å nøste noe. Lange lister gjør det bare bredt.
    height: usize,
    /// Skrevet av brukeren nå: tvetydige skrivemåter avvises i stedet for å tolkes.
    typed: bool,
}

/// Det brukeren skriver inn.
const TYPED: Limits =
    Limits { bytes: 200_000, tokens: 60_000, nesting: 100, height: 1000, typed: true };

/// Kanonisk tekst fra lagrede filer. Grensene ligger godt over [`TYPED`]: kanonisk tekst er
/// lengre enn det som ble skrevet (`2x` blir `2*x`), og store objekter lages også av programmet.
/// Venstrekjeder av potenser får en parentes per nivå (`((x^2)^2)^2`), så nøstingen må kunne
/// være like stor som høyden.
const STORED: Limits =
    Limits { bytes: 4_000_000, tokens: 1_200_000, nesting: 1600, height: 1500, typed: false };

/// Tolk en inntasting uten forhåndsdefinerte navn.
pub fn parse(src: &str) -> Result<Expr, ParseError> {
    parse_with(src, &ParseContext::default())
}

/// Tolk en inntasting der navnene i `ctx` er definert fra før.
pub fn parse_with(src: &str, ctx: &ParseContext) -> Result<Expr, ParseError> {
    let expr = parse_within(src, ctx, &TYPED, lexer::lex)
        .map_err(|e| crate::decimal_comma::explain(src, e))?;
    match crate::decimal_comma::mixed_solve(src, &expr) {
        Some(error) => Err(error),
        None => Ok(expr),
    }
}

/// Tolk en regnearkformel: e-notasjon leses ikke her (`2e-3A1` er `2·e − 3·A1`), for skanneren i
/// regnearket avgjør om en formel er tvetydig.
pub fn parse_formula_with(src: &str, ctx: &ParseContext) -> Result<Expr, ParseError> {
    parse_within(src, ctx, &TYPED, lexer::lex_formula)
        .map_err(|e| crate::decimal_comma::explain(src, e))
}

/// Tolk kanonisk tekst fra en lagret fil, med romslige grenser: det som kunne lagres, skal kunne
/// åpnes igjen.
pub fn parse_stored(src: &str, ctx: &ParseContext) -> Result<Expr, ParseError> {
    parse_within(src, ctx, &STORED, lexer::lex)
}

/// Variablene en kommando løser for (Q16): navnene etter semikolonet i `Løs(at^2 = 8; t)`, og den
/// ukjente funksjonen i `LøsODE(N' = k N (500 - N))`. En bokstav foran dem er et produkt.
fn solved_variables(src: &str, tokens: &[Token]) -> Vec<String> {
    let text = |t: &Token| &src[t.span.start..t.span.end];
    let mut found = Vec::new();
    for (i, token) in tokens.iter().enumerate() {
        if !matches!(token.tok, Tok::Name { .. })
            || !matches!(tokens.get(i + 1).map(|t| &t.tok), Some(Tok::LParen))
        {
            continue;
        }
        let name = text(token);
        let (solving, ode) =
            (crate::commands::solves_for_variable(name), crate::commands::is_exact_ode(name));
        if !solving && !ode {
            continue;
        }
        let mut depth = 0usize;
        for t in &tokens[i + 1..] {
            match &t.tok {
                Tok::LParen | Tok::LBrack | Tok::LBrace => depth += 1,
                Tok::RParen | Tok::RBrack | Tok::RBrace => {
                    depth -= 1;
                    if depth == 0 {
                        break;
                    }
                }
                Tok::Semi if solving && depth == 1 => {
                    // Alt etter semikolonet til kallet slutter er variabler og valg.
                    let rest = tokens[i + 1..].iter().skip_while(|u| u.span.start <= t.span.start);
                    let mut inner = 1usize;
                    for u in rest {
                        match &u.tok {
                            Tok::LParen | Tok::LBrack | Tok::LBrace => inner += 1,
                            Tok::RParen | Tok::RBrack | Tok::RBrace => {
                                inner -= 1;
                                if inner == 0 {
                                    break;
                                }
                            }
                            Tok::Name { .. } if inner == 1 => found.push(text(u).to_string()),
                            _ => {}
                        }
                    }
                    break;
                }
                Tok::Name { .. } if ode => {
                    if let Some(base) = text(t).strip_suffix('\'') {
                        found.push(base.trim_end_matches('\'').to_string());
                    }
                }
                _ => {}
            }
        }
    }
    found
}

/// `a` er én bokstav, eventuelt med indeks (`v_0`, `k_1`).
fn one_letter(a: &str) -> bool {
    let mut chars = a.chars();
    let Some(first) = chars.next() else { return false };
    let rest = chars.as_str();
    first.is_alphabetic() && (rest.is_empty() || rest.starts_with('_'))
}

fn check_products(src: &str, tokens: &[Token], ctx: &ParseContext) -> Result<(), ParseError> {
    let solved = solved_variables(src, tokens);
    for (i, pair) in tokens.windows(2).enumerate() {
        let [left, right] = pair else { continue };
        let letter = |t: &Token| {
            matches!(
                t.tok,
                Tok::Name { kind: lexer::NameKind::Value | lexer::NameKind::Callable, .. }
                    | Tok::Const(Constant::E | Constant::I)
            )
        };
        if !letter(left) || !letter(right) {
            continue;
        }
        let a = &src[left.span.start..left.span.end];
        let b = &src[right.span.start..right.span.end];
        if left.span.end > right.span.start
            || !src[left.span.end..right.span.start].trim().is_empty()
        {
            continue;
        }
        let variable = |n: &str| {
            matches!(n, "x" | "y") || ctx.parameters.contains(n) || solved.iter().any(|v| v == n)
        };
        if (a.starts_with('e') && a.len() > 1 && a[1..].chars().all(|c| c.is_ascii_digit()))
            || (b == "e" && (variable(a) || src[right.span.end..].trim_start().starts_with('^')))
            || (a == "e" && src[..left.span.start].ends_with(|c: char| c.is_ascii_digit()))
        {
            continue;
        }
        if one_letter(a) && variable(b) {
            continue;
        }
        let mut span = Span::new(left.span.start, right.span.end);
        // Ta med hele ordet selv om feilen først viser seg midt i navnet.
        let mut start = i;
        while start > 0 && letter(&tokens[start - 1]) && tokens[start - 1].span.end == span.start {
            start -= 1;
            span.start = tokens[start].span.start;
        }
        let mut end = i + 2;
        while end < tokens.len() && letter(&tokens[end]) && tokens[end].span.start == span.end {
            span.end = tokens[end].span.end;
            end += 1;
        }
        let product = tokens[start..end]
            .iter()
            .map(|t| &src[t.span.start..t.span.end])
            .collect::<Vec<_>>()
            .join("*");
        let name = &src[span.start..span.end];
        let suggestion = if ctx.is_point(a) && ctx.is_point(b) {
            let distance = crate::commands::norwegian(crate::commands::Op::Measure(
                crate::commands::MeasureOp::Distance,
            ));
            format!("{distance}({a}, {b})")
        } else if src[..span.start].trim().is_empty()
            && name.chars().all(char::is_alphabetic)
            && let Some(value) = src[span.end..].trim_start().strip_prefix('=')
            && !value.starts_with('=')
        {
            span.end = src.len();
            format!("{name} := {}", value.trim())
        } else {
            product
        };
        return Err(ParseError::new(
            msg!("parse.product", name = name, suggestion = suggestion),
            span,
        ));
    }
    Ok(())
}

fn parse_within(
    src: &str,
    ctx: &ParseContext,
    limits: &'static Limits,
    lex: fn(&str, &ParseContext) -> Result<Vec<Token>, ParseError>,
) -> Result<Expr, ParseError> {
    let too_long = || ParseError::new(msg!("parse.tooLong"), Span::new(0, src.len()));
    if src.len() > limits.bytes {
        return Err(too_long());
    }
    if src.trim().is_empty() {
        return Err(ParseError::new(msg!("parse.empty"), Span::new(0, src.len())));
    }
    let extended = definition::extended_context(src, ctx);
    let ctx = extended.as_ref().unwrap_or(ctx);
    let tokens = lex(src, ctx)?;
    if limits.typed && ctx.explicit_products() {
        check_products(src, &tokens, ctx)?;
    }
    for (i, token) in tokens.iter().enumerate() {
        let domain_label = matches!(&token.tok, Tok::Name { name, .. }
            if name.strip_prefix("D_").is_some_and(|suffix| suffix.starts_with(char::is_alphabetic)))
            && tokens.get(i + 1).is_some_and(|n| n.tok == Tok::Eq);
        if domain_label || matches!(token.tok, Tok::Elem | Tok::LAngle | Tok::RAngle) {
            return Err(ParseError::new(msg!("parse.inequality"), token.span));
        }
    }
    if tokens.len() > limits.tokens {
        return Err(too_long());
    }
    if limits.typed
        && let Some(span) = glued_not_equal(src, &tokens)
    {
        return Err(ParseError::new(msg!("parse.ambiguousNotEqual"), span));
    }
    definition::statement(tokens, limits)
}

/// `5!=120`: `!=` skrevet inntil det som står foran, kan like gjerne være fakultet og likhet.
fn glued_not_equal(src: &str, tokens: &[Token]) -> Option<Span> {
    let ends_value = |tok: &Tok| {
        matches!(
            tok,
            Tok::Num(_)
                | Tok::Scientific { .. }
                | Tok::Name { .. }
                | Tok::Const(_)
                | Tok::RParen
                | Tok::RBrack
                | Tok::RBrace
                | Tok::RAngle
                | Tok::Pipe
                | Tok::Bang
                | Tok::Percent
                | Tok::Degree
                | Tok::Super { .. }
        )
    };
    let found = tokens.windows(2).find(|w| {
        w[1].tok == Tok::Ne
            && w[0].span.end == w[1].span.start
            && ends_value(&w[0].tok)
            && src.get(w[1].span.start..).is_some_and(|rest| rest.starts_with("!="))
    })?;
    Some(found[1].span)
}

impl From<Constant> for Expr {
    fn from(c: Constant) -> Self {
        Expr::Constant(c)
    }
}
