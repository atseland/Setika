//! Er dette en tilordning? Alt som avgjør det, står her.

use std::collections::BTreeSet;

use super::Limits;
use super::pratt::Parser;
use crate::builtins::{self, COORDINATES};
use crate::domain;
use crate::lexer::{self, ParseContext, Tok, Token};
use crate::sequence::{self, int_literal};
use crate::{Constant, Expr, ParseError, Piece, RelOp, Span, msg};

/// Regelen for når `navn = verdi` og `navn(p, …) = verdi` på øverste nivå er en tilordning:
/// navnet er ikke en koordinat, og parametrene, om det er noen, er ulike variabler. Tolkingen,
/// gjenkjenningen av hodet og utskriften spør alle her.
pub(crate) fn equals_defines(name: &str, params: Option<&[String]>) -> bool {
    !COORDINATES.contains(&name) && params.is_none_or(|p| distinct_params(name, p))
}

/// Blir `lhs = …` på øverste nivå en tilordning?
pub(crate) fn assigns_with_equals(lhs: &Expr) -> bool {
    assign_head(lhs).is_some_and(|(name, params)| equals_defines(&name, params.as_deref()))
}

/// Parametrene i et funksjonshode: minst én, ingen like, og ingen med funksjonens navn.
fn distinct_params(name: &str, params: &[String]) -> bool {
    let mut seen = BTreeSet::new();
    !params.is_empty() && params.iter().all(|p| p != name && seen.insert(p))
}

/// Tolk enhetene i en hel inntasting: `navn: verdi`, `hode := verdi`, eller et uttrykk der
/// likheten på øverste nivå kan være en tilordning.
pub(super) fn statement(tokens: Vec<Token>, limits: &'static Limits) -> Result<Expr, ParseError> {
    if let Some(named) = named(&tokens, limits) {
        return named;
    }
    match top_level_position(&tokens, &Tok::Walrus) {
        Some(at) => walrus(&tokens, at, limits),
        None => match equals_with_domain(&tokens, limits) {
            Some(defined) => defined,
            None => expression(tokens, limits),
        },
    }
}

/// `hode := verdi`, med `:=` på plass `at`.
fn walrus(tokens: &[Token], at: usize, limits: &'static Limits) -> Result<Expr, ParseError> {
    let walrus = tokens[at].span;
    let mut left = tokens[..at].to_vec();
    left.push(Token { tok: Tok::Eof, span: walrus });
    let lhs = Parser::new(left, limits).complete()?;
    if let Some((name, _)) = assign_head(&lhs) {
        coordinate_name(&name, Span::new(tokens[0].span.start, walrus.end))?;
    }
    let right = &tokens[at + 1..];
    // `f(x) := a, x < 0; b, x >= 0`: delt forskrift.
    if let Some((name, Some(params))) = assign_head(&lhs)
        && params.len() == 1
        && split_top_level(right, &Tok::Semi).len() > 1
    {
        return pieces(name, params, right, limits);
    }
    let walrus_left = || match constant_head(&tokens[..at]) {
        // `i(x) := …` og `e := 3`: navnet er opptatt (#76).
        Some(name) => ParseError::new(msg!("parse.reservedName", name = name), tokens[0].span),
        None => ParseError::new(msg!("parse.walrusLeft"), Span::new(0, walrus.start)),
    };
    // `a(n) := formel, a(1) = 2, …` og `f(x) := formel, 0 <= x < 5`; alle andre komma etter `:=`
    // er feil som før.
    if let Some((name, Some(params))) = assign_head(&lhs)
        && params.len() == 1
    {
        let parts = split_top_level(right, &Tok::Comma);
        if parts.len() > 1 {
            return sequence_or_domain(name, params, parts, limits);
        }
    }
    let rhs = Parser::new(right.to_vec(), limits).complete()?;
    // `a(1) := 2` er startverdien til en følge.
    if let Expr::Call { name, args } = &lhs
        && let [index] = args.as_slice()
        && int_literal(index).is_some()
        && !builtins::is_builtin_function(name)
    {
        return Ok(Expr::equation(lhs, rhs));
    }
    match assign_head(&lhs) {
        Some((name, params)) => {
            defined(name, params, rhs, Span::new(tokens[0].span.start, end_of(tokens)))
        }
        None => Err(walrus_left()),
    }
}

fn end_of(tokens: &[Token]) -> usize {
    tokens.iter().rev().find(|t| t.tok != Tok::Eof).map_or(0, |t| t.span.end)
}

/// `navn := verdi`. Er verdien `Følge(…)` for en funksjon av én variabel, er det en følge.
fn defined(
    name: String,
    params: Option<Vec<String>>,
    rhs: Expr,
    span: Span,
) -> Result<Expr, ParseError> {
    if let (Some(params), Expr::Call { name: call, args }) = (&params, &rhs)
        && let [param] = params.as_slice()
        && sequence::is_command(call)
    {
        return sequence::definition(&name, param, args).map_err(|m| ParseError::new(m, span));
    }
    Ok(Expr::assign(name, params, rhs))
}

/// Delene etter kommaet i `f(x) := formel, 0 <= x < 5`: en funksjon med definisjonsmengde. Andre
/// deler (startverdier) hører til `Følge`.
fn sequence_or_domain(
    name: String,
    params: Vec<String>,
    parts: Vec<(Vec<Token>, Option<Span>)>,
    limits: &'static Limits,
) -> Result<Expr, ParseError> {
    if let Ok(formula) = Parser::new(parts[0].0.clone(), limits).complete()
        && let Some(domain) = domains(&parts[1..], &name, &params[0], limits)
    {
        let pieces = pieces_on(&formula, domain?);
        return Ok(Expr::Assign { name, params: Some(params), pieces });
    }
    let at = parts[1].1.unwrap_or(parts[1].0[0].span);
    Err(ParseError::new(msg!("parse.sequenceUseCommand", name = name), at))
}

/// `f(x) = formel, 0 <= x < 5`, uten kolon. `None` når teksten ikke har den formen, så de
/// vanlige feilmeldingene gjelder.
fn equals_with_domain(
    tokens: &[Token],
    limits: &'static Limits,
) -> Option<Result<Expr, ParseError>> {
    if top_level_position(tokens, &Tok::EqEq).is_some() {
        return None;
    }
    if split_top_level(tokens, &Tok::Semi).len() > 1 {
        return equals_pieces(tokens, limits);
    }
    let parts = split_top_level(tokens, &Tok::Comma);
    let [(first, _), rest @ ..] = parts.as_slice() else { return None };
    let Ok(Expr::Equation { lhs, rhs }) = Parser::new(first.clone(), limits).complete() else {
        return None;
    };
    let (name, Some(params)) = assign_head(&lhs)? else { return None };
    if params.len() != 1 || !equals_defines(&name, Some(&params)) {
        return None;
    }
    if sequence::calls(&rhs, &name) {
        return None;
    }
    let domain = domains(rest, &name, &params[0], limits)?;
    Some(domain.map(|domain| Expr::Assign {
        name,
        params: Some(params),
        pieces: pieces_on(&rhs, domain),
    }))
}

fn domain_problem(
    tokens: &[Token],
    name: &str,
    param: &str,
    problem: domain::Problem,
) -> ParseError {
    let first = tokens.first().map_or(0, |t| t.span.start);
    let last = tokens.iter().rev().find(|t| t.tok != Tok::Eof).map_or(first, |t| t.span.end);
    let span = Span::new(first, last);
    match problem {
        domain::Problem::Variable(_) => {
            ParseError::new(msg!("parse.domainVariable", name = name, param = param), span)
        }
        domain::Problem::Shape => {
            ParseError::new(msg!("parse.domainShape", name = name, param = param), span)
        }
    }
}

/// Delen etter kommaet som definisjonsmengden til `name(param)`, lest til den lagrede formen
/// (se [`crate::domain`]). `None` når delen ikke ser ut som en definisjonsmengde.
fn conditions(
    parts: &[(Vec<Token>, Option<Span>)],
    name: &str,
    param: &str,
    limits: &'static Limits,
) -> Option<Result<Expr, ParseError>> {
    let mut tokens = parts.first()?.0.clone();
    for (part, span) in &parts[1..] {
        tokens.pop();
        tokens.push(Token { tok: Tok::And, span: (*span)? });
        tokens.extend_from_slice(part);
    }
    let expr = Parser::new(tokens.clone(), limits).complete().ok()?;
    domain::is_relations(&expr).then(|| {
        domain::normalize(&expr, param).map_err(|p| domain_problem(&tokens, name, param, p))
    })
}

/// Definisjonsmengden til en funksjon med én formel: et intervall, eller alt utenom et punkt
/// (`x != 2`). `x = 2` alene er en feil; det er skrevet for å regne ut verdien, ikke for å
/// begrense funksjonen.
fn domains(
    rest: &[(Vec<Token>, Option<Span>)],
    name: &str,
    param: &str,
    limits: &'static Limits,
) -> Option<Result<Vec<Expr>, ParseError>> {
    match at_or_beside(rest, param, limits) {
        Some(sides) if sides.len() == 2 => Some(Ok(sides)),
        _ => Some(conditions(rest, name, param, limits)?.map(|c| vec![c])),
    }
}

/// Den samme formelen på hver av mengdene.
fn pieces_on(value: &Expr, domains: Vec<Expr>) -> Vec<Piece> {
    domains.into_iter().map(|c| Piece::new(value.clone(), Some(c))).collect()
}

/// Delene av `tokens` mellom skilletegnene `separator` på øverste nivå, hver med avsluttende
/// `Eof` og stedet for skilletegnet foran. Én del når det ikke er noe skilletegn.
fn split_top_level(tokens: &[Token], separator: &Tok) -> Vec<(Vec<Token>, Option<Span>)> {
    let end = tokens.last().map_or(Span::new(0, 0), |t| t.span);
    let mut parts = vec![(Vec::new(), None)];
    let mut depth = 0i32;
    for t in tokens.iter().filter(|t| t.tok != Tok::Eof) {
        match t.tok {
            Tok::LParen | Tok::LBrack | Tok::LBrace | Tok::LAngle => depth += 1,
            Tok::RParen | Tok::RBrack | Tok::RBrace | Tok::RAngle => depth -= 1,
            _ => {}
        }
        if depth == 0 && t.tok == *separator {
            parts.push((Vec::new(), Some(t.span)));
        } else if let Some((last, _)) = parts.last_mut() {
            last.push(t.clone());
        }
    }
    for (part, _) in &mut parts {
        part.push(Token { tok: Tok::Eof, span: end });
    }
    parts
}

/// `f(x) = a, x < 0; b, x >= 0`, uten kolon. `None` når teksten ikke har den formen.
fn equals_pieces(tokens: &[Token], limits: &'static Limits) -> Option<Result<Expr, ParseError>> {
    if top_level_position(tokens, &Tok::EqEq).is_some() {
        return None;
    }
    let first = split_top_level(tokens, &Tok::Semi).swap_remove(0).0;
    // Hodet og første bit: `f(x) = a, x < 0`.
    let at = top_level_position(&first, &Tok::Eq)?;
    let mut head = first[..at].to_vec();
    head.push(Token { tok: Tok::Eof, span: first[at].span });
    let lhs = Parser::new(head, limits).complete().ok()?;
    let (name, Some(params)) = assign_head(&lhs)? else { return None };
    if params.len() != 1 || !equals_defines(&name, Some(&params)) {
        return None;
    }
    let rest: Vec<Token> = tokens[at + 1..].to_vec();
    Some(pieces(name, params, &rest, limits))
}

/// Betingelsen `x = 1` eller `x != 1` på en bit, som mengdene den består av: ett punkt, eller alt
/// under og alt over. `None` for alle andre betingelser.
fn at_or_beside(
    rest: &[(Vec<Token>, Option<Span>)],
    param: &str,
    limits: &'static Limits,
) -> Option<Vec<Expr>> {
    let [(tokens, _)] = rest else { return None };
    let (lhs, value, beside) = match Parser::new(tokens.clone(), limits).complete().ok()? {
        Expr::Equation { lhs, rhs } => (lhs, rhs, false),
        Expr::Relation { op: RelOp::Ne, lhs, rhs } => (lhs, rhs, true),
        _ => return None,
    };
    if !matches!(&*lhs, Expr::Symbol(s) if s == param) || value.mentions(param) {
        return None;
    }
    if !beside {
        return domain::Bounds::closed((*value).clone(), *value).to_expr(param).map(|e| vec![e]);
    }
    let side = |op| Expr::relation(op, Expr::symbol(param), (*value).clone());
    Some(vec![side(RelOp::Lt), side(RelOp::Gt)])
}

/// Bitene av en delt forskrift: `a, x < 0; b, x >= 0`. Hver bit er en formel og en betingelse.
/// Bitene skal ikke overlappe der grensene er tall; hull er lov. Skrives en grense med en ukjent
/// (`x < k`), kan det ikke kontrolleres, og bitene står i den rekkefølgen eleven skrev dem.
fn pieces(
    name: String,
    params: Vec<String>,
    tokens: &[Token],
    limits: &'static Limits,
) -> Result<Expr, ParseError> {
    let param = &params[0];
    let end = tokens.last().map_or(Span::new(0, 0), |t| t.span);
    let mut out = Vec::new();
    let mut spans = Vec::new();
    for (tokens, _) in split_top_level(tokens, &Tok::Semi) {
        let first = tokens.first().map_or(0, |t| t.span.start);
        let parts = split_top_level(&tokens, &Tok::Comma);
        let shape =
            || ParseError::new(msg!("parse.pieceShape", name = &name), Span::new(first, end.end));
        let read = match parts.as_slice() {
            [(value, _)] => vec![Piece::new(Parser::new(value.clone(), limits).complete()?, None)],
            [(value, _), rest @ ..] => {
                let value = Parser::new(value.clone(), limits).complete()?;
                let conditions = match at_or_beside(rest, param, limits) {
                    Some(conditions) => conditions,
                    None => vec![conditions(rest, &name, param, limits).ok_or_else(shape)??],
                };
                pieces_on(&value, conditions)
            }
            _ => return Err(shape()),
        };
        let span = Span::new(first, tokens.last().map_or(first, |t| t.span.end));
        spans.extend(read.iter().map(|_| span));
        out.extend(read);
    }
    if out.len() > 1
        && let Some(at) = out.iter().position(|p| p.condition.is_none())
    {
        return Err(ParseError::new(msg!("parse.pieceCondition", name = &name), spans[at]));
    }
    check_overlap(&name, param, &out, &spans)?;
    Ok(Expr::Assign { name, params: Some(params), pieces: out })
}

/// Gir to biter verdier av parameteren der begge gjelder? Bare grenser som er tall kontrolleres.
#[expect(clippy::expect_used, reason = "bounds er Some bare når stykket har betingelse")]
fn check_overlap(
    name: &str,
    param: &str,
    pieces: &[Piece],
    spans: &[Span],
) -> Result<(), ParseError> {
    let bounds: Vec<Option<domain::Bounds>> = pieces
        .iter()
        .map(|p| p.condition.as_ref().and_then(|c| domain::bounds(c, param).ok()))
        .collect();
    for (j, later) in bounds.iter().enumerate() {
        for (i, earlier) in bounds[..j].iter().enumerate() {
            let (Some(a), Some(b)) = (earlier, later) else { continue };
            if a.overlaps(b, &crate::EmptyEnv) == Some(true) {
                let shown =
                    |k: usize| domain::text(pieces[k].condition.as_ref().expect("betingelse"));
                return Err(ParseError::new(
                    msg!(
                        "parse.pieceOverlap",
                        name = name,
                        param = param,
                        first = shown(i),
                        second = shown(j)
                    ),
                    spans[j],
                ));
            }
        }
    }
    Ok(())
}

/// Et uttrykk uten `:=` og kolon.
#[expect(clippy::expect_used, reason = "assigns_with_equals sjekker at assign_head gir Some")]
fn expression(tokens: Vec<Token>, limits: &'static Limits) -> Result<Expr, ParseError> {
    if let Some(name) = imaginary_definition(&tokens) {
        return Err(ParseError::new(msg!("parse.reservedName", name = name), tokens[0].span));
    }
    let double = top_level_position(ungroup(&tokens), &Tok::EqEq).is_some();
    let named = meant_as_name(&tokens);
    let first = tokens.first().map_or(Span::new(0, 0), |t| t.span);
    let expr = Parser::new(tokens, limits).complete().map_err(|e| with_colon_hint(e, named))?;
    Ok(match expr {
        // `sqrt = 4` og `e = 3`: et innebygd navn kan ikke få en verdi, verken med `=` eller `:=`.
        Expr::Equation { lhs, rhs } if !double && reserved_head(&lhs, &rhs).is_some() => {
            let name = reserved_head(&lhs, &rhs).unwrap_or_default();
            return Err(ParseError::new(msg!("parse.reservedName", name = name), first));
        }
        Expr::Equation { lhs, rhs } if !double && assigns_with_equals(&lhs) => {
            let (name, params) = assign_head(&lhs).expect("sjekket over");
            defined(name, params, *rhs, Span::new(0, 0))?
        }
        other => other,
    })
}

fn constant_text(c: Constant) -> &'static str {
    match c {
        Constant::Pi => "π",
        Constant::E => "e",
        Constant::I => "i",
        Constant::Infinity => "∞",
    }
}

/// Konstanten alene eller med en parentes etter (`e`, `i(x)`): hodet foran `:=` er en konstant
/// der et navn skal stå.
fn constant_head(head: &[Token]) -> Option<&'static str> {
    let Tok::Const(c) = head.first()?.tok else { return None };
    let bracketed = head.len() > 2
        && head[1].tok == Tok::LParen
        && head.last().is_some_and(|t| t.tok == Tok::RParen);
    (head.len() == 1 || bracketed).then(|| constant_text(c))
}

/// `e(x) = (2x + 1)/(x - 3)`: et funksjonshode med `i`, `e` eller `π` og nøyaktig én variabel foran
/// `=` er en definisjon med et opptatt navn, ikke likningen `e·x = …` (#76, eierens valg 2026-12-23,
/// D357). Med et uttrykk i parentesen (`e(x + 1) = 5`) er det ganging som før. Med flere
/// variabler gjelder det bare `i`, når høyresiden bruker en av dem (`i(x, y) = x + y`).
fn imaginary_definition(tokens: &[Token]) -> Option<&'static str> {
    let Tok::Const(c @ (Constant::I | Constant::E | Constant::Pi)) = tokens.first()?.tok else {
        return None;
    };
    if tokens.get(1)?.tok != Tok::LParen {
        return None;
    }
    let close = tokens.iter().position(|t| t.tok == Tok::RParen)?;
    let mut params = BTreeSet::new();
    for (k, t) in tokens[2..close].iter().enumerate() {
        match (&t.tok, k % 2) {
            (Tok::Name { name, .. }, 0) => {
                params.insert(name.as_str());
            }
            (Tok::Comma, 1) => {}
            _ => return None,
        }
    }
    let rest = tokens.get(close + 1..)?;
    if params.is_empty() || rest.first()?.tok != Tok::Eq {
        return None;
    }
    let uses = || {
        rest.iter()
            .any(|t| matches!(&t.tok, Tok::Name { name, .. } if params.contains(name.as_str())))
    };
    (close == 3 || (c == Constant::I && uses())).then(|| constant_text(c))
}

/// Navnet til en innebygd funksjon alene på venstre side av `=`, eller til en konstant når
/// høyresiden er et tall eller et kall til en konstruksjon i figuren (`e = Eksentrisitet(k)`, E138
/// (a)): den gir en verdi, ikke en ukjent å løse for. Alle radene med navnet må være konstruksjoner
/// (`Avstand` er også et mål), og de frie navnene må stå alene som argumenter, slik objekter gjør.
/// `e = 2x`, `e = Deriver(x^3)`, `e = Gjennomsnitt({x, 2})`, `e = Normal(0, 1, x)` og
/// `e = Avstand((0, 0), (x, 0))` er ekte likninger i x og leses som før.
fn reserved_head(lhs: &Expr, rhs: &Expr) -> Option<String> {
    use crate::commands::{self, Owner};
    let construction = |owner| matches!(owner, Owner::Construction | Owner::Space);
    let command = matches!(rhs, Expr::Call { name, args }
        if !builtins::is_builtin_function(name)
            && commands::named(name).any(|r| construction(r.owner()))
            && commands::named(name)
                .all(|r| construction(r.owner()) || r.owner() == Owner::Measure)
            && args.iter().all(|a| matches!(a, Expr::Symbol(_)) || a.free_symbols().is_empty()));
    match lhs {
        Expr::Symbol(name) if builtins::is_builtin_function(name) => Some(name.clone()),
        Expr::Constant(c) if rhs.free_symbols().is_empty() || command => {
            Some(constant_text(*c).to_owned())
        }
        _ => None,
    }
}

/// `navn: verdi` gir en likning, ulikhet eller et annet uttrykk et navn. `None` når teksten ikke
/// har et kolon på øverste nivå etter første enhet.
fn named(tokens: &[Token], limits: &'static Limits) -> Option<Result<Expr, ParseError>> {
    if tokens.get(1).map(|t| &t.tok) != Some(&Tok::Colon) {
        return None;
    }
    let name = match &tokens[0].tok {
        Tok::Name { name, .. } if !builtins::is_builtin_function(name) => name.clone(),
        _ => {
            return Some(Err(ParseError::new(msg!("parse.misplacedColon"), tokens[1].span)));
        }
    };
    if let Err(e) = coordinate_name(&name, Span::new(tokens[0].span.start, tokens[1].span.end)) {
        return Some(Err(e));
    }
    let rest = tokens[2..].to_vec();
    Some(Parser::new(rest, limits).complete().map(|value| Expr::assign(name, None, value)))
}

/// D367: x, y og z er koordinatene og kan ikke defineres som navn (`z(x, y) := …`, `z := 3`,
/// `z: x + y = 1`), verken i planet eller i rommet. Et definert navn ville erstattet koordinaten i
/// senere rader (`x + y + z = 1` ble en paraboloide). `span` er hodet med `:=` eller kolonet.
fn coordinate_name(name: &str, span: Span) -> Result<(), ParseError> {
    if COORDINATES.contains(&name) {
        return Err(ParseError::new(msg!("parse.coordinateName", name = name), span));
    }
    Ok(())
}

/// Navnet i `k = …`, når det ikke er en koordinat.
fn meant_as_name(tokens: &[Token]) -> Option<String> {
    let Tok::Name { name, .. } = &tokens.first()?.tok else { return None };
    (tokens.get(1)?.tok == Tok::Eq && equals_defines(name, None)).then(|| name.clone())
}

/// `k = x^2 = 4` er den vanlige måten å prøve å gi en likning et navn på; feilen sier hvordan det
/// gjøres.
fn with_colon_hint(error: ParseError, name: Option<String>) -> ParseError {
    match name {
        Some(name) if error.message.is("parse.severalRelations") => {
            ParseError::new(msg!("parse.severalRelationsNamed", name = name), error.span)
        }
        _ => error,
    }
}

/// Navn og eventuelle parametre hvis `lhs` kan stå til venstre for `:=`.
fn assign_head(lhs: &Expr) -> Option<(String, Option<Vec<String>>)> {
    match lhs {
        Expr::Symbol(name) if !builtins::is_builtin_function(name) => Some((name.clone(), None)),
        Expr::Call { name, args } if !builtins::is_builtin_function(name) => {
            let params = args
                .iter()
                .map(|a| match a {
                    Expr::Symbol(s) => Some(s.clone()),
                    _ => None,
                })
                .collect::<Option<Vec<_>>>()?;
            Some((name.clone(), Some(params)))
        }
        _ => None,
    }
}

/// Konteksten utvidet med navnene hodet i inntastingen definerer. `None` når hodet ikke tilfører
/// noe; konteksten kopieres bare ellers, for den kan ha tusenvis av navn.
pub(super) fn extended_context(src: &str, ctx: &ParseContext) -> Option<ParseContext> {
    let head = definition_head(src)
        .filter(|head| head.params.is_some() || !ctx.is_variable(&head.name))?;
    let mut ctx = ctx.clone();
    match &head.params {
        Some(params) => {
            for p in params {
                ctx.parameters.insert(p.clone());
                ctx.define_variable(p.clone());
            }
            ctx.define_function(head.name);
        }
        None => ctx.define_variable(head.name),
    }
    Some(ctx)
}

struct Head {
    name: String,
    params: Option<Vec<String>>,
}

/// Gjenkjenn `navn(p, q) =`, `navn(p) :=`, `navn :=` og `navn:` i starten av teksten, slik at
/// navnene kan leses som hele ord.
fn definition_head(src: &str) -> Option<Head> {
    fn skip(src: &str, pos: usize) -> usize {
        src.len() - src[pos..].trim_start().len()
    }
    fn word(src: &str, pos: usize) -> Option<(String, usize)> {
        let c = src[pos..].chars().next()?;
        if !c.is_alphabetic() || c == 'π' {
            return None;
        }
        let w = lexer::scan_word(src, pos).ok()?;
        Some((w.full(), w.end))
    }

    let (name, mut pos) = word(src, skip(src, 0))?;
    if builtins::is_reserved(&name) {
        return None;
    }
    pos = skip(src, pos);
    if src[pos..].starts_with(':') {
        return Some(Head { name, params: None });
    }
    if !src[pos..].starts_with('(') {
        return None;
    }
    let mut params = Vec::new();
    // `a(1) := 2`: et heltall i stedet for en parameter gjør `a` til en funksjon uten variabler.
    let start = skip(src, pos + 1);
    let digits =
        src[start..].len() - src[start..].trim_start_matches(|c: char| c.is_ascii_digit()).len();
    if digits > 0 {
        let after = skip(src, start + digits);
        return (src[after..].starts_with(")") && src[skip(src, after + 1)..].starts_with(":="))
            .then_some(Head { name, params: Some(params) });
    }
    loop {
        let (p, end) = word(src, skip(src, pos + 1))?;
        if builtins::canonical(&p).is_some() || builtins::keyword(&p).is_some() {
            return None;
        }
        // `pi` og greske navn beholder sin vanlige betydning.
        if p == "pi" || builtins::greek_by_name(&p).is_some() {
            return None;
        }
        params.push(p);
        pos = skip(src, end);
        match src[pos..].chars().next()? {
            ',' => continue,
            ')' => break,
            _ => return None,
        }
    }
    pos = skip(src, pos + 1);
    let rest = &src[pos..];
    let walrus = rest.starts_with(":=");
    let equals = rest.starts_with('=') && !rest.starts_with("==");
    (walrus || (equals && equals_defines(&name, Some(&params))))
        .then_some(Head { name, params: Some(params) })
}

/// Likhetstegnet en inntasting har på øverste nivå (utenfor parenteser og klammer).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TopEquality {
    /// `=`: definisjon eller likning.
    Single(Span),
    /// `==`: sjekken som svarer sann eller usann.
    Double(Span),
}

/// Likhetstegnet på øverste nivå i `src`, eller `None` når teksten ikke har noe eller ikke lar seg
/// lese. `=` og `==` inne i en kommando (`Løs(x = 2)`, `Hvis(a == 5, 1, 2)`) telles ikke. En `$n`
/// leses som et navn, så teksten til en rad med referanser leses uten å bytte den ut.
pub fn top_level_equality(src: &str) -> Option<TopEquality> {
    let plain = src.replace('$', "Z");
    let tokens = lexer::lex(&plain, &ParseContext::default()).ok()?;
    let tokens = ungroup(&tokens);
    if let Some(at) = top_level_position(tokens, &Tok::EqEq) {
        return Some(TopEquality::Double(tokens[at].span));
    }
    top_level_position(tokens, &Tok::Eq).map(|at| TopEquality::Single(tokens[at].span))
}

// Se gjennom parenteser rundt hele utsagnet. Spennene peker fortsatt i originalteksten.
fn ungroup(mut tokens: &[Token]) -> &[Token] {
    if tokens.last().is_some_and(|t| t.tok == Tok::Eof) {
        tokens = &tokens[..tokens.len() - 1];
    }
    while tokens.len() >= 2
        && tokens[0].tok == Tok::LParen
        && top_level_position(tokens, &Tok::RParen) == Some(tokens.len() - 1)
    {
        tokens = &tokens[1..tokens.len() - 1];
    }
    tokens
}

/// Teksten med `=` på øverste nivå byttet til `==`, så resten av det eleven skrev står som det var.
/// `None` når teksten ikke har en enkel `=` der.
pub fn as_check(src: &str) -> Option<String> {
    let Some(TopEquality::Single(at)) = top_level_equality(src) else { return None };
    Some(format!("{}=={}", &src[..at.start], &src[at.end..]))
}

fn top_level_position(tokens: &[Token], wanted: &Tok) -> Option<usize> {
    let mut depth = 0i32;
    for (i, t) in tokens.iter().enumerate() {
        match t.tok {
            Tok::LParen | Tok::LBrack | Tok::LBrace | Tok::LAngle => depth += 1,
            Tok::RParen | Tok::RBrack | Tok::RBrace | Tok::RAngle => depth -= 1,
            _ => {}
        }
        if depth == 0 && t.tok == *wanted {
            return Some(i);
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{BinaryOp, parse, to_text};

    fn assigned(src: &str) -> Option<(String, Option<Vec<String>>)> {
        match parse(src).unwrap_or_else(|e| panic!("{src}: {e}")) {
            Expr::Assign { name, params, .. } => Some((name, params)),
            _ => None,
        }
    }

    #[test]
    fn the_top_level_sign_is_found_outside_commands_and_brackets() {
        let sign = |s: &str| top_level_equality(s);
        assert_eq!(sign("a = 3"), Some(TopEquality::Single(Span::new(2, 3))));
        assert_eq!(sign("a == 3"), Some(TopEquality::Double(Span::new(2, 4))));
        for inside in
            ["Løs(x = 2)", "Hvis(a == 5, 1, 2)", "{x + y = 3, x - y = 1}", "a + 1", "a := 3"]
        {
            assert_eq!(sign(inside), None, "{inside}");
        }
        // `$n` leses som et navn, så teksten kan gjøres om uten å bytte den ut.
        assert_eq!(sign("$2 = 6"), Some(TopEquality::Single(Span::new(3, 4))));
    }

    #[test]
    fn a_single_equals_can_be_rewritten_to_a_check_and_nothing_else_changes() {
        assert_eq!(as_check("a = 3").as_deref(), Some("a == 3"));
        assert_eq!(as_check("  2a=10 ").as_deref(), Some("  2a==10 "));
        assert_eq!(as_check("$2 = 6").as_deref(), Some("$2 == 6"));
        assert_eq!(as_check("1/3 + 1/4 = 7/12").as_deref(), Some("1/3 + 1/4 == 7/12"));
        for none in ["a == 3", "Løs(x = 2)", "a := 3", "x^2"] {
            assert_eq!(as_check(none), None, "{none}");
        }
    }

    #[test]
    fn the_rule_for_equals() {
        let p = |v: &[&str]| v.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>();
        assert!(equals_defines("a", None));
        assert!(equals_defines("f", Some(&p(&["x", "y"]))));
        for coordinate in COORDINATES {
            assert!(!equals_defines(coordinate, None));
            assert!(!equals_defines(coordinate, Some(&p(&["t"]))));
        }
        assert!(!equals_defines("f", Some(&p(&[]))));
        assert!(!equals_defines("f", Some(&p(&["x", "x"]))));
        assert!(!equals_defines("f", Some(&p(&["f"]))));
    }

    /// Tolkingen, gjenkjenningen av hodet og utskriften svarer likt.
    #[test]
    fn every_reader_of_the_rule_agrees() {
        let cases = [
            ("a = 3", true, "a = 3"),
            ("x = 3", false, "x = 3"),
            ("f(x) = x^2", true, "f(x) = x^2"),
            ("areal(r) = r^2", true, "areal(r) = r^2"),
            ("areal(r, r) = 1", false, "a*r*e*a*l(r, r) = 1"),
            ("f(2) = 4", false, "f(2) = 4"),
            ("y(t) = 2", false, "y(t) = 2"),
            ("a == 3", false, "a == 3"),
            ("f(x, x) := 1", true, "f(x, x) := 1"),
            ("k: y = 2x", true, "k: y = 2*x"),
        ];
        for (src, assigns, canonical) in cases {
            assert_eq!(assigned(src).is_some(), assigns, "{src}");
            let e = parse(src).unwrap();
            assert_eq!(to_text(&e), canonical, "{src}");
            assert_eq!(parse(&to_text(&e)).unwrap(), e, "{src}");
        }
    }

    #[test]
    fn a_head_extends_the_context_only_when_it_adds_something() {
        let mut ctx = ParseContext::new();
        assert!(extended_context("a + 1", &ctx).is_none());
        assert!(extended_context("sin(x) = 1", &ctx).is_none());
        assert!(extended_context("f(pi) = 1", &ctx).is_none());
        assert!(extended_context("f(alpha) := 1", &ctx).is_none());
        assert!(extended_context("f(x) == 1", &ctx).is_none());
        let longer = extended_context("fart(tid) = 2", &ctx).unwrap();
        assert!(longer.is_function("fart") && longer.is_variable("tid"));
        assert!(extended_context("navn: 1", &ctx).unwrap().is_variable("navn"));
        ctx.define_variable("navn");
        assert!(extended_context("navn := 1", &ctx).is_none());
    }

    #[test]
    fn errors_around_names() {
        let code = |src: &str| parse(src).unwrap_err().message.code.into_owned();
        assert_eq!(code("2: 3"), "parse.misplacedColon");
        assert_eq!(code("sin: 3"), "parse.misplacedColon");
        assert_eq!(code("2 := 3"), "parse.walrusLeft");
        assert_eq!(code("f(x, 2) := 3"), "parse.walrusLeft");
        assert_eq!(code("f(1, 2) := 3"), "parse.walrusLeft");
        assert_eq!(code("k = x^2 = 4"), "parse.severalRelationsNamed");
        assert_eq!(code("x = x^2 = 4"), "parse.severalRelations");
    }

    #[test]
    fn a_coordinate_cannot_be_defined_as_a_name() {
        // D367: x, y og z er koordinater, i 2D og i rommet.
        for src in [
            "z(x, y) := x^2 + y^2",
            "z(x) := x^2",
            "z(y) := y^2",
            "y(x) := 2x",
            "x(t) := 3t",
            "z := 3",
            "x := 5",
            "z: x + y = 1",
            "y: 2x",
        ] {
            let err = parse(src).unwrap_err();
            assert_eq!(err.message.code, "parse.coordinateName", "{src}");
            assert_eq!(err.span.start, 0, "{src}");
        }
        // Koordinatene som kommandoer og i likninger er som før.
        for src in ["x(A)", "z(A)", "x + y + z = 1", "y = 2x", "z = x^2 + y^2", "f(x, y) := x*y"] {
            assert!(parse(src).is_ok(), "{src}");
        }
    }

    /// #76: `i(x) = …` og `i(x) := …` ble likningen `i·x = …` og `parse.walrusLeft`. Navnet er
    /// opptatt; ganging med i, e og π uten definisjonsform er som før (D357).
    #[test]
    fn a_constant_as_a_function_name_is_a_reserved_name() {
        for src in [
            "i(x) = (2x + 1)/(x - 3)",
            "i(t) = t^2",
            "i(x, y) = x + y",
            // Én variabel og `=`, uansett høyreside (eierens valg 2026-12-23).
            "i(x) = 3",
            "e(x) = (2x + 1)/(x - 3)",
            "e(x) = x + 1",
            "π(t) = 2t",
            "pi(r) = r^2",
            "i(x) := (2x + 1)/(x - 3)",
            "e(x) := x^2",
            "pi(r) := r^2",
            "e := 3",
            "i := 2",
        ] {
            let err = parse(src).unwrap_err();
            assert_eq!(err.message.code, "parse.reservedName", "{src}");
            assert_eq!(err.span.start, 0, "{src}");
        }
        for src in
            ["i(x + 1) = x", "2i(x) = x", "e(x + 1) = 5", "i(x) == x", "e(2) = 5", "e(x, y) = x"]
        {
            assert!(parse(src).is_ok(), "{src}");
        }
        assert!(matches!(parse("a(x) := x"), Ok(Expr::Assign { .. })));
    }

    #[test]
    fn built_in_names_cannot_be_given_a_value_with_equals() {
        for src in ["sqrt = 4", "ln = 2", "sin = 3", "e = 3", "pi = 3", "i = 1", "inf = 2"] {
            let err = parse(src).unwrap_err();
            assert_eq!(err.message.code, "parse.reservedName", "{src}");
        }
        // Egne navn, koordinater og likninger med funksjonskall på venstre side er som før.
        assert!(parse("a = 3").is_ok() && parse("x = 3").is_ok() && parse("sqrt(x) = 3").is_ok());
        assert_eq!(parse("sqrt == 4").unwrap_err().message.code, "parse.missingArgument");
        // En konstant mot et uttrykk i x er en likning.
        assert!(parse("e = 2x").is_ok() && parse("pi = x/2").is_ok());
        // Et kall til en kommando er en verdi, også med navn i (E138 (a)).
        for src in ["e = Eksentrisitet(k)", "pi = Avstand(A, B)"] {
            assert_eq!(parse(src).unwrap_err().message.code, "parse.reservedName", "{src}");
        }
        assert!(parse("e = sqrt(x)").is_ok() && parse("e = Deriver(x^3)").is_ok());
        let integral = parse("e = Integral(1/t; t, 1, x)");
        assert!(integral.is_ok(), "{integral:?}");
        // Kommandoer utenfor figuren gir likninger i x som før: lister, sannsynlighet og vektorer.
        for src in [
            "e = Gjennomsnitt({x, 2})",
            "e = Normal(0, 1, x)",
            "e = Binomisk(10, 0.5, x)",
            "e = Skalarprodukt((x, 1), (1, 2))",
            // En ukjent i et argument gjør raden til en likning, også i en konstruksjon.
            "e = Avstand((0, 0), (x, 0))",
            "pi = Avstand(A, (x, 1))",
            "e = Areal(Polygon((0, 0), (x, 0), (0, 1)))",
        ] {
            assert!(parse(src).is_ok(), "{src}: {:?}", parse(src));
        }
    }

    #[test]
    fn a_sequence_is_written_with_the_sequence_command() {
        let one = parse("a(n) := Følge(2a(n-1) + 3a(n-2), a(1) = 2, a(2) = 4; n >= 3)").unwrap();
        let parts = sequence::parts(&one).expect("en følge");
        assert_eq!((parts.name, parts.param, parts.starts.len()), ("a", "n", 3));
        assert_eq!(to_text(parts.formula), "2*a(n - 1) + 3*a(n - 2)");
        let (starts, from) = sequence::tail(&parts);
        assert_eq!(starts.iter().map(|(i, _)| *i).collect::<Vec<_>>(), [1, 2]);
        assert_eq!(from, [3]);
        // `n >= k` er valgfri.
        let two = parse("a(n) := Følge(2a(n-1) + 3a(n-2), a(1) = 2, a(2) = 4)").unwrap();
        assert_eq!(sequence::tail(&sequence::parts(&two).unwrap()).1, Vec::<i64>::new());
        // Teksten leses til det samme igjen.
        assert_eq!(parse(&to_text(&one)).unwrap(), one);
        // Én rad per verdi: startverdien er en likning med `a(1)` til venstre.
        let start = parse("a(1) := 2").unwrap();
        assert_eq!(sequence::start_value(&start).map(|(n, i, _)| (n, i)), Some(("a", 1)));
        assert!(sequence::parts(&start).is_none());
        let formula = parse("a(n) := 2a(n-1) + 3a(n-2)").unwrap();
        assert!(sequence::parts(&formula).is_none());
        assert!(matches!(formula, Expr::Assign { .. }));
    }

    fn domain_of(src: &str) -> Option<Expr> {
        match parse(src).unwrap_or_else(|e| panic!("{src}: {e}")) {
            Expr::Assign { mut pieces, .. } if pieces.len() == 1 => pieces.remove(0).condition,
            other => panic!("{src}: {other:?}"),
        }
    }

    #[test]
    fn a_function_has_a_domain_in_every_notation() {
        let want = domain_of("f(x) := x^2, 0 <= x < 5").unwrap();
        for src in [
            "f(x) = x^2, 0 <= x < 5",
            "f(x):=x^2,0<=x<5",
            "f(x) := x^2, x >= 0 and x < 5",
            "f(x) := x^2, 0 ≤ x < 5",
            "f(x) := x^2, x >= 0, x < 5",
            "f(x) = x^2, x >= 0, x < 5",
        ] {
            assert_eq!(domain_of(src).as_ref(), Some(&want), "{src}");
        }
        assert_eq!(to_text(&parse("f(x) := x^2, 0 <= x < 5").unwrap()), "f(x) = x^2, 0 <= x < 5");
        // Bare `x > 3` er en ensidig grense, og eksakte grenser er uttrykk.
        for src in ["f(x) := x^2, x > 3", "f(x) := x^2, 3 < x"] {
            assert_eq!(domain_of(src), domain_of("f(x) := x^2, x > 3"), "{src}");
        }
        assert!(domain_of("f(x) := x^2, 0 < x < e").is_some());
        assert!(domain_of("f(x) := x^2, x <= sqrt(2)").is_some());
        assert!(domain_of("f(x) := x^2").is_none());
        // Teksten leses til det samme igjen.
        for src in ["f(x) := x^2, 0 < x < pi/2", "f(x) = x^2, x >= 3"] {
            let e = parse(src).unwrap();
            assert_eq!(parse(&to_text(&e)).unwrap(), e, "{src}");
        }
    }

    #[test]
    fn a_sequence_needs_the_command_and_its_start_values() {
        for src in [
            "a(n) := Følge(2a(n-1), a(1) = 3)",
            "a(n) := Følge(2a(n-1), a(1) = 3; n >= 2)",
            "a(n) := Følge(3n + 1, a(1) = 4; n >= 1)",
        ] {
            let e = parse(src).unwrap();
            assert!(sequence::parts(&e).is_some(), "{src}");
            assert_eq!(parse(&to_text(&e)).unwrap(), e, "{src}");
        }
        // Eksplisitt formel er en funksjon på de hele tallene, med n >= 1 som standard.
        let e = parse("a(n) := Følge(3n + 1; n >= 2)").unwrap();
        assert!(sequence::parts(&e).is_none());
        assert_eq!(sequence::explicit(&e).map(|p| (p.name, p.param, p.from)), Some(("a", "n", 2)));
        assert_ne!(e, parse("a(n) := 3n + 1, n >= 2").unwrap());
        assert_eq!(
            parse("a(n) := Følge(3n + 1)").unwrap(),
            parse("a(n) := Følge(3n + 1; n >= 1)").unwrap()
        );
        assert_eq!(to_text(&e), "a(n) := Følge(3*n + 1; n >= 2)");
        assert_eq!(crate::to_latex(&e), r"a(n) = 3 n + 1,\; n \ge 2");
        assert_eq!(parse(&to_text(&e)).unwrap(), e);
        // Det samme med en mengde `Følge` ikke kan skrive: teksten har hele kravet.
        let Expr::Assign { name, params, mut pieces } = e else { panic!() };
        let whole = domain::whole(parse("2n").unwrap());
        pieces[0].condition = Some(Expr::binary(BinaryOp::And, parse("n <= 4").unwrap(), whole));
        let e = Expr::Assign { name, params, pieces };
        assert_eq!(parse(&to_text(&e)).unwrap(), e);
        assert_eq!(crate::to_latex(&e), r"a(n) = 3 n + 1,\; n \le 4,\; 2 n \in \mathbb{Z}");
        // Følgen gjettes aldri fra formen: komma med startverdier uten `Følge` er en feil.
        let code = |src: &str| parse(src).unwrap_err().message.code.into_owned();
        assert_eq!(code("a(n) := 2a(n-1), a(1) = 3"), "parse.sequenceUseCommand");
        assert_eq!(code("a(n) := Følge(2a(n-1); n >= 2)"), "parse.sequenceStart");
    }

    #[test]
    fn a_domain_must_be_about_the_parameter_of_the_function() {
        let code = |src: &str| parse(src).unwrap_err().message.code.into_owned();
        assert_eq!(code("f(x) := x^2, y > 0"), "parse.domainVariable");
        assert_eq!(code("f(x) := x^2, x != x + 3"), "parse.domainShape");
        assert_eq!(code("f(x) := x^2, x > 1 and x > 2"), "parse.domainShape");
        assert_eq!(code("f(x) := x^2, D_g = [0, 5⟩"), "parse.inequality");
        assert!(parse("f(x) = 2,5").unwrap_err().decimal_comma().is_some());
        assert!(parse("f(x) := {1, 2}, x > 0").is_ok());
    }

    #[test]
    fn what_follows_the_comma_must_be_starting_values() {
        let code = |src: &str| parse(src).unwrap_err().message.code.into_owned();
        assert_eq!(code("a(n) := Følge(a(n-1), 5; n >= 2)"), "parse.sequencePart");
        assert_eq!(code("a(n) := Følge(a(n-1), b(1) = 2; n >= 2)"), "parse.sequencePart");
        assert_eq!(code("a(n) := Følge(a(n-1), a(x) = 2; n >= 2)"), "parse.sequencePart");
        assert_eq!(code("a(n) := Følge(a(n-1), a(1) = 2; n)"), "parse.sequenceRange");
        assert!(parse("x := 1, 2").is_err());
        assert!(parse("f(x, y) := 1, 2").is_err());
        assert!(parse("a(n) := 2,5").unwrap_err().decimal_comma().is_some());
        // Komma inne i parenteser er argumenter som før.
        assert!(parse("f(x) := max(x, 2)").is_ok());
        assert!(parse("f(x) := {x, 2}").is_ok());
    }
}
