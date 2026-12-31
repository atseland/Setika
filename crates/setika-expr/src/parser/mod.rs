//! Pratt-parser.
//!
//! [`definition`] avgjør hva som er en tilordning, [`pratt`] er presedenskjernen, [`operands`]
//! leser operandene og [`application`] kallene av innebygde funksjoner.

mod application;
mod definition;
mod operands;
mod pratt;

use crate::lexer::{self, ParseContext, Tok, Token};
use crate::{Constant, Expr, Message, ParseError, Span, msg};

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
    let expr = parse_within(src, ctx, &TYPED, lexer::lex, false)
        .map_err(|e| crate::decimal_comma::explain(src, e))?;
    match crate::decimal_comma::mixed_solve(src, &expr) {
        Some(error) => Err(error),
        None => Ok(expr),
    }
}

/// Tolk en regnearkformel: e-notasjon leses ikke her (`2e-3A1` er `2·e − 3·A1`), for skanneren i
/// regnearket avgjør om en formel er tvetydig.
pub fn parse_formula_with(src: &str, ctx: &ParseContext) -> Result<Expr, ParseError> {
    parse_within(src, ctx, &TYPED, lexer::lex_formula, true)
        .map_err(|e| crate::decimal_comma::explain(src, e))
}

/// Tolk kanonisk tekst fra en lagret fil, med romslige grenser: det som kunne lagres, skal kunne
/// åpnes igjen.
pub fn parse_stored(src: &str, ctx: &ParseContext) -> Result<Expr, ParseError> {
    parse_within(src, ctx, &STORED, lexer::lex, false)
}

/// Variablene en kommando løser for (Q16): navnene etter semikolonet i `Løs(at^2 = 8; t)`, og den
/// ukjente funksjonen i `LøsODE(N' = k N (500 - N))`, hver med kallet den gjelder i. En bokstav
/// foran dem er et produkt bare inni kallet (E59 F4: `{Løs(a t = 8; t), b t}` gir feil for `b t`).
fn solved_variables(src: &str, tokens: &[Token]) -> Vec<(String, Span)> {
    let mut found = Vec::new();
    for (i, token) in tokens.iter().enumerate() {
        let names = solved_in_call(src, tokens, i);
        if names.is_empty() {
            continue;
        }
        let mut depth = 0usize;
        let mut end = src.len();
        for t in &tokens[i + 1..] {
            match &t.tok {
                Tok::LParen | Tok::LBrack | Tok::LBrace => depth += 1,
                Tok::RParen | Tok::RBrack | Tok::RBrace => {
                    depth = depth.saturating_sub(1);
                    if depth == 0 {
                        end = t.span.end;
                        break;
                    }
                }
                _ => {}
            }
        }
        let call = Span::new(token.span.start, end);
        found.extend(names.into_iter().map(|n| (n, call)));
    }
    found
}

/// Variablene kallet som starter med `tokens[i]` løser for.
fn solved_in_call(src: &str, tokens: &[Token], i: usize) -> Vec<String> {
    let text = |t: &Token| &src[t.span.start..t.span.end];
    let mut found = Vec::new();
    for (i, token) in tokens.iter().enumerate().skip(i).take(1) {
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

/// Vanlige enhetsnavn som ellers ville gitt «Ukjent navn cm. Mente du c*m?» rett etter et tall
/// (#70, eierens valg Q8). Appens egen liste. Én bokstav (`m`, `g`, `h`, `s`, `L`) er et
/// variabelnavn og står ikke her. Er bokstavene definert (`m` og `g` som glidere), er `3mg` et
/// produkt og får forslaget `m*g` som før. `min` (eierens valg O1, #111) og `sec` (agentens forslag)
/// er også innebygde funksjoner; som enhet gjelder de bare når ingenting står etter dem: `20 min(3, 4)`
/// og `2 sec x` er kall.
const UNITS: &[&str] = &[
    "mm", "cm", "dm", "km", "mg", "hg", "kg", "mL", "cL", "dL", "hL", "ml", "cl", "dl", "hl", "kr",
    "kWh", "min", "sec",
];

/// Er navnet både en enhet og en innebygd funksjon (`min`, `sec`)? Rett etter et tall og uten noe å
/// virke på er det en enhet (#111). Fullføringen bruker samme regel og foreslår ikke `Min(` der.
pub fn is_unit_function(name: &str) -> bool {
    UNITS.contains(&name) && crate::builtins::is_builtin_function(name)
}

/// `20 min`: en innebygd funksjon som også er en enhet, rett etter et tall og uten noe å virke på,
/// gir samme feil som `3 kg` (#111, eierens valg O1), ikke produktet `20·min`.
fn check_unit_functions(src: &str, tokens: &[Token]) -> Result<(), ParseError> {
    for (i, pair) in tokens.windows(2).enumerate() {
        let [number, unit] = pair else { continue };
        if !matches!(number.tok, Tok::Num(_) | Tok::Scientific { .. })
            || !matches!(&unit.tok, Tok::Name { name, .. }
                if is_unit_function(name))
            || !src[number.span.end..unit.span.start].trim().is_empty()
        {
            continue;
        }
        let operand = tokens.get(i + 2).is_some_and(|t| {
            matches!(
                t.tok,
                Tok::Num(_)
                    | Tok::Scientific { .. }
                    | Tok::Name { .. }
                    | Tok::LogBase(_)
                    | Tok::Const(_)
                    | Tok::Str(_)
                    | Tok::LParen
                    | Tok::LBrack
                    | Tok::LBrace
                    | Tok::Sqrt
                    | Tok::Cbrt
                    | Tok::Pipe
                    | Tok::Caret
                    | Tok::Super { .. }
            )
        });
        if !operand {
            return Err(ParseError::new(msg!("parse.units"), unit.span));
        }
    }
    Ok(())
}

/// Er ordet i `tokens[start..end]` alene et argument i en kommando for lister (`Antall(tom, 3)`)?
fn names_a_list(tokens: &[Token], start: usize, end: usize) -> bool {
    let ends = |t: &Token| matches!(t.tok, Tok::Comma | Tok::Semi | Tok::RParen);
    if !tokens.get(end).is_some_and(ends) {
        return false;
    }
    let mut depth = 0;
    for (i, token) in tokens[..start].iter().enumerate().rev() {
        match token.tok {
            Tok::RParen => depth += 1,
            Tok::LParen if depth > 0 => depth -= 1,
            Tok::LParen => {
                return i.checked_sub(1).is_some_and(|i| {
                    matches!(&tokens[i].tok, Tok::Name { name, .. } if crate::commands::named(name)
                        .any(|c| c.owner() == crate::commands::Owner::List))
                });
            }
            Tok::Comma | Tok::Semi => {}
            _ if i + 1 == start => return false,
            _ => {}
        }
    }
    false
}

fn check_products(src: &str, tokens: &[Token], ctx: &ParseContext) -> Result<(), ParseError> {
    let solved = solved_variables(src, tokens);
    for (i, pair) in tokens.windows(2).enumerate() {
        let [left, right] = pair else { continue };
        let letter = |t: &Token| {
            matches!(
                t.tok,
                Tok::Name {
                    kind: lexer::NameKind::Value
                        | lexer::NameKind::Callable
                        | lexer::NameKind::Unknown,
                    ..
                } | Tok::Const(Constant::E | Constant::I)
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
        let at = right.span.start;
        let variable = |n: &str| {
            matches!(n, "x" | "y")
                || ctx.parameters.contains(n)
                || solved.iter().any(|(v, call)| v == n && call.start <= at && at < call.end)
        };
        if (a.starts_with('e') && a.len() > 1 && a[1..].chars().all(|c| c.is_ascii_digit()))
            // Q11 (brukerens valg): e trenger ikke gangetegn, også etter én definert bokstav (`ke` med
            // glideren k, E55 K1). Et ukjent ord som `be = 5` får fortsatt forslaget `be := 5`.
            || (b == "e"
                && ((one_letter(a) && ctx.is_variable(a))
                    || variable(a)
                    || src[right.span.end..].trim_start().starts_with('^')))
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
        let parts: Vec<&str> =
            tokens[start..end].iter().map(|t| &src[t.span.start..t.span.end]).collect();
        let points = parts.iter().all(|p| ctx.is_point(p));
        // Et ord av bare kjente verdier (`ab` med glidere a og b) er et produkt, ikke et nytt navn (E55 K2).
        let known = parts.iter().all(|p| ctx.is_variable(p) || ctx.is_point(p));
        let suggestion = if points && parts.len() == 2 {
            let distance = crate::commands::norwegian(crate::commands::Op::Measure(
                crate::commands::MeasureOp::Distance,
            ));
            format!("{distance}({a}, {b})")
        } else if points && let Some(polygon) = polygon_name() {
            // `ABC` med tre punkter er mangekanten, ikke avstanden mellom de to første (E55 O11).
            format!("{polygon}({})", parts.join(", "))
        } else if !known
            && src[..span.start].trim().is_empty()
            && name.chars().all(char::is_alphabetic)
            && let Some(value) = src[span.end..].trim_start().strip_prefix('=')
            && !value.starts_with('=')
            && !value.trim().is_empty()
        {
            span.end = src.len();
            format!("{name} := {}", value.trim())
        } else {
            product
        };
        let after_number = start > 0
            && matches!(tokens[start - 1].tok, Tok::Num(_) | Tok::Scientific { .. })
            && src[tokens[start - 1].span.end..span.start].trim().is_empty();
        // Med mellomrom i navnet (`b t`) er feilen at mellomrom ikke er gange (Q14), ikke et ukjent navn.
        let message = if after_number && !known && UNITS.contains(&name) {
            // `40 cm`: CAS regner uten enheter (#70, eierens valg Q8), og `c*m` er ikke det eleven mente.
            msg!("parse.units")
        } else if name.contains(char::is_whitespace) {
            msg!("parse.spacedProduct", name = name, suggestion = suggestion)
        } else if !known && parts.len() > 2 && names_a_list(tokens, start, end) {
            // `Snitt(tom)`: ordet er navnet på en liste som mangler (#255), ikke produktet `t*o*m`.
            msg!("unknownName", name = name)
        } else {
            msg!("parse.product", name = name, suggestion = suggestion)
        };
        return Err(ParseError::new(message, span));
    }
    Ok(())
}

/// Et navn rett foran `(` som ikke er en funksjon, krever `*` (G4, brukerens valg 2026-12-20):
/// `p(1 - p)`, `t(3)`, `N_0(1 + r)`, `q(1 - q)` i `Løs(…; q)` og `h(3)` uten `h` definert. Motoren
/// gjetter ikke om bokstaven er et tall eller en funksjon. En funksjon er en funksjon i dokumentet,
/// en innebygd funksjon eller en kommando; de har lexeren alt lest som kall. Feilen dekker navnet
/// og parentesen, og forslaget `p*(1 - p)` gir rett-knappen. Regnearkets formler følger Excel og
/// har ikke denne regelen.
fn check_calls(src: &str, tokens: &[Token]) -> Result<(), ParseError> {
    for (i, token) in tokens.iter().enumerate() {
        let Tok::Name { kind: lexer::NameKind::Value | lexer::NameKind::Unknown, .. } = token.tok
        else {
            continue;
        };
        let Some(open) = tokens.get(i + 1).filter(|t| t.tok == Tok::LParen) else { continue };
        let mut depth = 0usize;
        let close = tokens[i + 1..].iter().find(|t| {
            match t.tok {
                Tok::LParen => depth += 1,
                Tok::RParen => depth -= 1,
                _ => {}
            }
            depth == 0
        });
        // Uten `)` sier parseren fra om parentesen.
        let Some(close) = close.filter(|c| c.tok == Tok::RParen) else { continue };
        let name = &src[token.span.start..token.span.end];
        let suggestion = format!("{name}*{}", &src[open.span.start..close.span.end]);
        let message = msg!("parse.notAFunction", name = name, suggestion = suggestion);
        return Err(ParseError::new(message, Span::new(token.span.start, close.span.end)));
    }
    Ok(())
}

/// `f^2(3)` og `f^(-1)(5)` der `f` er en funksjon: potensen står på navnet, og parentesen ble lest som
/// en faktor (`f(x)^2*3`). Motoren gjetter ikke om eleven mener kvadratet, den inverse eller et produkt
/// (samme regel som [`check_calls`], D357). `sin^2(x)` er en innebygd skrivemåte og går en annen vei.
fn check_function_powers(
    src: &str,
    tokens: &[Token],
    ctx: &ParseContext,
) -> Result<(), ParseError> {
    for (i, token) in tokens.iter().enumerate() {
        let Tok::Name { name, .. } = &token.tok else { continue };
        // `g := Deriver(f)` holder et uttrykk, og `g(3)` er et kall.
        let base = name.trim_end_matches('\'');
        if !ctx.is_function(base) && !ctx.is_holding(base) {
            continue;
        }
        let Some(open) = power_end(tokens, i + 1).filter(|end| *end > i + 1) else { continue };
        if tokens.get(open).is_none_or(|t| t.tok != Tok::LParen) {
            // `f^(-1)` uten argument er den inverse i lærebøkene og `1/f(x)` som potens. Et navn på
            // et uttrykk (`g := Deriver(f)`) har ingen invers, så der er det potensen.
            if is_minus_one(&tokens[i + 1..open]) && ctx.is_function(base) {
                let written = &src[token.span.start..token.span.end];
                let span = Span::new(token.span.start, tokens[open - 1].span.end);
                return Err(ParseError::new(
                    lone_inverse(written, inverse_of(written, written == base)),
                    span,
                ));
            }
            continue;
        }
        // Uten `)` sier parseren fra om parentesen.
        let Some(after) = group_end(tokens, open) else { continue };
        let text = |from: usize, to: usize| &src[tokens[from].span.start..tokens[to - 1].span.end];
        let (written, arguments) = (text(i, i + 1), text(open, after));
        let span = Span::new(token.span.start, tokens[after - 1].span.end);
        let message = if is_minus_one(&tokens[i + 1..open]) {
            called_inverse(written, written == base, arguments)
        } else {
            // `{2}` er mattefeltets gruppe, ikke en liste.
            let power = text(i + 1, open).replace('{', "(").replace('}', ")");
            let mut suggestion = format!("{written}{arguments}{power}");
            if tokens.get(after).is_some_and(|t| matches!(t.tok, Tok::Caret | Tok::Super { .. })) {
                suggestion = format!("({suggestion})");
            }
            msg!("parse.functionPower", name = written, suggestion = suggestion)
        };
        return Err(ParseError::new(message, span));
    }
    Ok(())
}

/// `Invers(f)`, eller `Invers(f'(x))`: kommandoen tar navnet på en funksjon eleven har laget, og
/// alt annet som uttrykk.
fn inverse_of(written: &str, named: bool) -> String {
    let command =
        crate::commands::norwegian(crate::commands::Op::Cas(crate::commands::CasOp::Inverse));
    format!("{command}({written}{})", if named { "" } else { "(x)" })
}

/// Meldingen om `f^(-1)(x)` og `ln^(-1)(5)`: den inverse, slik den skrives.
fn called_inverse(written: &str, named: bool, arguments: &str) -> Message {
    let inverse = inverse_of(written, named);
    // `Invers(f)` er uttrykket i `x`. En annen verdi må settes inn i et navn.
    if arguments == "(x)" {
        return msg!("parse.inverseNotation", name = written, suggestion = inverse);
    }
    let helper = if written == "g" { "h" } else { "g" };
    let call = format!("{helper}{arguments}");
    let definition = format!("{helper}(x) := {inverse}");
    msg!("parse.inverseCall", name = written, definition = definition, call = call)
}

/// Meldingen om `f^(-1)` og `sin^(-1)` uten argument: begge betydningene, slik de skrives.
fn lone_inverse(written: &str, inverse: String) -> Message {
    let reciprocal = format!("1/{written}(x)");
    msg!("parse.inverseAlone", name = written, inverse = inverse, reciprocal = reciprocal)
}

/// Plassen etter gruppen som åpnes i `tokens[open]`. `None` når den ikke lukkes.
fn group_end(tokens: &[Token], open: usize) -> Option<usize> {
    let mut depth = 0usize;
    for (i, token) in tokens.iter().enumerate().skip(open) {
        match token.tok {
            Tok::LParen | Tok::LBrack | Tok::LBrace => depth += 1,
            Tok::RParen | Tok::RBrack | Tok::RBrace => {
                depth = depth.checked_sub(1)?;
                if depth == 0 {
                    return Some(i + 1);
                }
            }
            _ => {}
        }
    }
    None
}

/// Plassen etter potensene som starter i `tokens[at]` (`^2`, `²`, `^(-1)`, `^a^2`). `at` når det ikke
/// står noen potens der, og `None` når eksponenten er noe annet enn én operand.
fn power_end(tokens: &[Token], mut at: usize) -> Option<usize> {
    loop {
        match tokens.get(at).map(|t| &t.tok) {
            Some(Tok::Super { .. }) => at += 1,
            Some(Tok::Caret) => {
                at += 1;
                while tokens.get(at).is_some_and(|t| t.tok == Tok::Minus) {
                    at += 1;
                }
                let calls = tokens.get(at + 1).is_some_and(|t| t.tok == Tok::LParen);
                at = match &tokens.get(at)?.tok {
                    Tok::LParen | Tok::LBrace => group_end(tokens, at)?,
                    Tok::Name {
                        kind: lexer::NameKind::Value | lexer::NameKind::Unknown, ..
                    }
                    | Tok::Num(_)
                    | Tok::Const(_) => at + 1,
                    // `f^sqrt(2)(3)`: parentesen rett etter navnet hører til eksponenten.
                    Tok::Name { .. } | Tok::Sqrt | Tok::Cbrt if calls => group_end(tokens, at + 1)?,
                    _ => return None,
                };
            }
            _ => return Some(at),
        }
    }
}

/// `^(-1)`, `^-1`, `^{-1}` eller `⁻¹`, og ingenting mer.
fn is_minus_one(power: &[Token]) -> bool {
    if let [Token { tok: Tok::Super { digits, negative: true }, .. }] = power {
        return digits == "1";
    }
    let inner = power.iter().map(|t| &t.tok).filter(|t| {
        !matches!(t, Tok::Caret | Tok::LParen | Tok::RParen | Tok::LBrace | Tok::RBrace)
    });
    matches!(inner.collect::<Vec<_>>()[..], [Tok::Minus, Tok::Num(n)] if *n == crate::Number::integer(&1.into()))
}

/// `Minimum(k(x); x)`: et kommandonavn som ikke finnes, med semikolon i kallet. Meldingen om
/// semikolon ville foreslått et kall som bare gir «Ukjent kommando», så den meldingen kommer først.
fn check_unknown_with_options(tokens: &[Token], ctx: &ParseContext) -> Result<(), ParseError> {
    for (i, token) in tokens.iter().enumerate() {
        let Tok::Name { name, kind: lexer::NameKind::Callable } = &token.tok else { continue };
        if !lexer::is_command_name(name)
            || ctx.is_function(name)
            || ctx.is_holding(name)
            || ctx.command_spelling(name).is_some()
            || ctx.is_cell_command(name)
            || crate::commands::is_registered(name)
            || tokens.get(i + 1).is_none_or(|t| t.tok != Tok::LParen)
        {
            continue;
        }
        let mut depth = 0usize;
        for t in &tokens[i + 1..] {
            match t.tok {
                Tok::LParen | Tok::LBrack | Tok::LBrace => depth += 1,
                Tok::RParen | Tok::RBrack | Tok::RBrace => depth = depth.saturating_sub(1),
                Tok::Semi if depth == 1 => {
                    return Err(ParseError::new(crate::commands::unknown(name), token.span));
                }
                _ => {}
            }
            if depth == 0 {
                break;
            }
        }
    }
    Ok(())
}

/// `KL = Vektor(K, L)` med punktene K og L: `KL` er lengden av linjestykket (D12), som lexeren
/// skriver om til `Avstand(K, L)`, og raden ble en definisjon av `Avstand`. Et navn får en verdi
/// med `:=`, så forslaget er `KL := Vektor(K, L)` (#89).
fn check_point_pair_name(src: &str, tokens: &[Token]) -> Result<(), ParseError> {
    let distance = crate::commands::norwegian(crate::commands::Op::Measure(
        crate::commands::MeasureOp::Distance,
    ));
    // `(KL) = …`: grupperingsparentesene foran ordet fjernes av parseren, så de telles her (#89).
    let groups = tokens.iter().take_while(|t| t.tok == Tok::LParen).count();
    let [first, open, ..] = &tokens[groups..] else { return Ok(()) };
    // Kallet lexeren har laget av ordet, har ordets plass også for parentesen.
    let rewritten = matches!(&first.tok, Tok::Name { name, .. } if name == distance)
        && open.tok == Tok::LParen
        && open.span == first.span;
    let word = &src[first.span.start..first.span.end];
    let before = src[..first.span.start].chars().filter(|c| !c.is_whitespace());
    if !rewritten || before.ne(std::iter::repeat_n('(', groups)) {
        return Ok(());
    }
    let mut rest = src[first.span.end..].trim_start();
    for _ in 0..groups {
        let Some(after) = rest.strip_prefix(')') else { return Ok(()) };
        rest = after.trim_start();
    }
    let Some(value) = rest.strip_prefix('=') else { return Ok(()) };
    if value.starts_with('=') || value.trim().is_empty() {
        return Ok(());
    }
    let suggestion = format!("{word} := {}", value.trim());
    let message = msg!("parse.pointPairName", name = word, suggestion = suggestion);
    let start = if groups == 0 { first.span.start } else { tokens[0].span.start };
    Err(ParseError::new(message, Span::new(start, src.len())))
}

/// `round(3.567, 1)` og `floor(3.5, 1)`: de innebygde funksjonene som tar ett tall, med flere
/// eller ingen. Uten feil sto kallet urørt som et svar (#79). `round` med to ledd er formen fra
/// regneark og Python; meldingen sier hva `round` gjør her, og hvor svar med siffer finnes.
/// Regnearket har sin egen `round` med to ledd og leses ikke her.
fn check_one_argument(tokens: &[Token]) -> Result<(), ParseError> {
    for (i, token) in tokens.iter().enumerate() {
        let Tok::Name { name, kind: lexer::NameKind::Builtin } = &token.tok else { continue };
        if !crate::builtins::takes_one_number(name)
            || tokens.get(i + 1).is_none_or(|t| t.tok != Tok::LParen)
        {
            continue;
        }
        let mut depth = 0usize;
        let mut commas = 0usize;
        let mut empty = true;
        for t in &tokens[i + 1..] {
            match t.tok {
                Tok::LParen | Tok::LBrack | Tok::LBrace => depth += 1,
                Tok::RParen | Tok::RBrack | Tok::RBrace => depth = depth.saturating_sub(1),
                Tok::Comma | Tok::Semi if depth == 1 => commas += 1,
                _ => {}
            }
            if depth == 0 {
                break;
            }
            if depth > 1 || !matches!(t.tok, Tok::LParen) {
                empty = false;
            }
        }
        let message = match (commas, empty) {
            (0, false) => continue,
            (1, _) if name == "round" => msg!("parse.roundDigits"),
            _ => msg!("arity", name = name.as_str()),
        };
        return Err(ParseError::new(message, token.span));
    }
    Ok(())
}

/// Det norske navnet på kommandoen som lager en mangekant av punkter.
fn polygon_name() -> Option<&'static str> {
    use crate::commands::{COMMANDS, Language, Op};
    let command =
        COMMANDS.iter().find(|c| matches!(c.op, Op::Construction { tag: "Polygon", .. }))?;
    let name = command
        .names
        .iter()
        .find(|n| matches!(n.language, Language::Norwegian | Language::Both))?;
    Some(name.text)
}

fn parse_within(
    src: &str,
    ctx: &ParseContext,
    limits: &'static Limits,
    lex: fn(&str, &ParseContext) -> Result<Vec<Token>, ParseError>,
    formula: bool,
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
    if limits.typed {
        check_unknown_with_options(&tokens, ctx)?;
        check_function_powers(src, &tokens, ctx)?;
        if !formula {
            check_one_argument(&tokens)?;
            check_point_pair_name(src, &tokens)?;
        }
    }
    if limits.typed && ctx.explicit_products() {
        check_unit_functions(src, &tokens)?;
        check_products(src, &tokens, ctx)?;
        if !formula {
            check_calls(src, &tokens)?;
        }
    }
    for (i, token) in tokens.iter().enumerate() {
        let domain_label = matches!(&token.tok, Tok::Name { name, .. }
            if name.strip_prefix("D_").is_some_and(|suffix| suffix.starts_with(char::is_alphabetic)))
            && tokens.get(i + 1).is_some_and(|n| n.tok == Tok::Eq);
        if domain_label || matches!(token.tok, Tok::Elem | Tok::LAngle | Tok::RAngle) {
            // `x ∈ [0, 3]`: meldingen bruker elevens tall og bokstav (E143).
            let message = match interval_example(src, &tokens, i) {
                Some(example) => msg!("parse.inequalityExample", example = example),
                None => msg!("parse.inequality"),
            };
            return Err(ParseError::new(message, token.span));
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
    let numbers: Vec<Span> = tokens
        .iter()
        .filter(|t| matches!(t.tok, Tok::Num(_) | Tok::Scientific { .. }))
        .map(|t| t.span)
        .collect();
    let spaced = spaced_number(src, &tokens);
    definition::statement(tokens, limits).map_err(|e| {
        // `x 2^x`: et tall etter en bokstav med mellomrom mellom er et produkt uten gangetegn
        // (Q14: mellomrom er ikke gange). Si det, med forslaget, i stedet for «Forventet )» (L2-C-11).
        match spaced.filter(|(_, number)| numbers.contains(number) && e.span == *number) {
            Some((left, number)) if limits.typed => {
                let name = &src[left.start..number.end];
                let suggestion =
                    format!("{}*{}", &src[left.start..left.end], &src[number.start..number.end]);
                ParseError::new(
                    msg!("parse.spacedProduct", name = name, suggestion = suggestion),
                    Span::new(left.start, number.end),
                )
            }
            _ => e,
        }
    })
}

/// Det første tallet som står etter en bokstav med bare mellomrom mellom (`x 2`), med bokstaven.
fn spaced_number(src: &str, tokens: &[Token]) -> Option<(Span, Span)> {
    tokens.windows(2).find_map(|pair| {
        let [left, right] = pair else { return None };
        let letter = matches!(left.tok, Tok::Name { .. } | Tok::Const(_));
        let number = matches!(right.tok, Tok::Num(_) | Tok::Scientific { .. });
        let gap = &src[left.span.end.min(right.span.start)..right.span.start];
        (letter && number && !gap.is_empty() && gap.trim().is_empty())
            .then_some((left.span, right.span))
    })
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

/// `x ∈ [0, 3⟩` skrevet som ulikhet, `0 <= x < 3`, når `∈` står på plass `at` mellom en bokstav og
/// et intervall med to grenser. `]0, 3[` og `(0, 3)` er åpne ender, som `⟨0, 3⟩`.
fn interval_example(src: &str, tokens: &[Token], at: usize) -> Option<String> {
    let text = |from: &Token, to: &Token| src.get(from.span.start..to.span.end);
    let (Tok::Elem, Some(Tok::Name { .. })) =
        (&tokens.get(at)?.tok, at.checked_sub(1).map(|b| &tokens[b].tok))
    else {
        return None;
    };
    let variable = text(&tokens[at - 1], &tokens[at - 1])?;
    let left = match tokens.get(at + 1)?.tok {
        Tok::LBrack => "<=",
        Tok::LParen | Tok::LAngle | Tok::RBrack => "<",
        _ => return None,
    };
    let rest = tokens.get(at + 2..)?;
    let mut depth = 0_usize;
    let mut comma = None;
    let mut close = None;
    for (k, t) in rest.iter().enumerate() {
        match t.tok {
            Tok::LParen | Tok::LBrace => depth += 1,
            Tok::RParen | Tok::RBrace if depth > 0 => depth -= 1,
            Tok::Comma if depth == 0 => {
                if comma.is_some() {
                    return None;
                }
                comma = Some(k);
            }
            Tok::RBrack | Tok::RParen | Tok::RAngle | Tok::LBrack if depth == 0 => {
                close = Some(k);
                break;
            }
            _ => {}
        }
    }
    let (comma, close) = (comma?, close?);
    if comma == 0 || close == comma + 1 {
        return None;
    }
    let right = if rest[close].tok == Tok::RBrack { "<=" } else { "<" };
    let low = text(&rest[0], &rest[comma - 1])?.trim();
    let high = text(&rest[comma + 1], &rest[close - 1])?.trim();
    Some(format!("{low} {left} {variable} {right} {high}"))
}
