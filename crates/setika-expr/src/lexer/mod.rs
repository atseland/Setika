//! Leksikalsk analyse, inkludert oppdeling av ord til implisitt multiplikasjon.
//!
//! [`context`] holder navnene som er definert, [`words`] deler ord, [`literals`] leser tall og
//! tekster, [`symbols`] tegnene ellers, og [`ode`] det som bare gjelder differensiallikninger.

mod context;
mod literals;
mod name_set;
mod ode;
mod symbols;
#[cfg(test)]
mod unicode_tests;
mod words;

use crate::lexical::superscript;
use crate::{Constant, Number, ParseError, Span, msg};

pub use context::ParseContext;
pub use words::is_command_name;
pub(crate) use words::scan_word;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum NameKind {
    /// Innebygd funksjon.
    Builtin,
    /// `navn(` er et funksjonskall.
    Callable,
    /// Et definert tall, punkt eller objekt: `navn(` er multiplikasjon i lagret tekst, og en feil
    /// der eleven skriver (G4).
    Value,
    /// Et navn uten kjent betydning. Foran `(` er det et kall i lagret tekst, der produkter alltid
    /// har `*`, og en feil der eleven skriver (G4, brukerens valg 2026-12-20).
    Unknown,
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Tok {
    Num(Number),
    /// E-notasjon: `mantissa·10^exponent`, med minus foran eksponenten når `negative` (B18).
    /// Leses som ett tall, så `1/2e3` er 1/2000.
    Scientific {
        mantissa: Number,
        exponent: Number,
        negative: bool,
    },
    Name {
        name: String,
        kind: NameKind,
    },
    /// `log_b`.
    LogBase(String),
    Const(Constant),
    Str(String),
    Plus,
    Minus,
    Star,
    /// `×`: kryssprodukt mellom vektorer, ellers vanlig gange.
    Cross,
    Slash,
    Caret,
    Bang,
    Percent,
    Degree,
    /// Hevet skrift, f.eks. `²` eller `⁻¹`.
    Super {
        digits: String,
        negative: bool,
    },
    Sqrt,
    Cbrt,
    Pipe,
    LParen,
    RParen,
    LBrack,
    RBrack,
    LBrace,
    RBrace,
    LAngle,
    RAngle,
    Comma,
    /// `;`: skiller rader (delt forskrift, matrise) og «hva» fra «hvordan» i et kommandokall.
    Semi,
    Eq,
    EqEq,
    Walrus,
    /// `:` mellom et navn og det det står for: `k: x^2 + y^2 = 4`.
    Colon,
    Lt,
    Le,
    Gt,
    Ge,
    Ne,
    And,
    Or,
    Not,
    /// `∈`: «ligger i», brukt i definisjonsmengden `x ∈ [0, 5⟩`.
    Elem,
    Eof,
}

#[derive(Debug, Clone)]
pub(crate) struct Token {
    pub tok: Tok,
    pub span: Span,
}

fn char_at(src: &str, pos: usize) -> Option<char> {
    src.get(pos..).and_then(|s| s.chars().next())
}

fn take_while(src: &str, mut pos: usize, f: impl Fn(char) -> bool) -> usize {
    while let Some(c) = char_at(src, pos) {
        if !f(c) {
            break;
        }
        pos += c.len_utf8();
    }
    pos
}

struct Lexer<'a> {
    src: &'a str,
    ctx: &'a ParseContext,
    out: Vec<Token>,
    /// Antall biter delt av ukjente ord, og oppslaget som lages når de blir mange.
    splits: usize,
    known: Option<words::Known<'a>>,
    /// Bare i regnearkets formler ([`lex_formula`]): e-notasjon leses ikke, skanneren avgjør den.
    formula: bool,
}

impl Lexer<'_> {
    fn push(&mut self, tok: Tok, start: usize, end: usize) {
        self.out.push(Token { tok, span: Span::new(start, end) });
    }

    fn name(&mut self, name: String, kind: NameKind, start: usize, end: usize) {
        self.push(Tok::Name { name, kind }, start, end);
    }

    /// `x ( A )` der `A` er et definert punkt, og `x ( [1, 2] )` med en vektor skrevet inn: gjør
    /// `x` om til et kall. Ellers er `x(…)` ingen funksjon, og raden gir `parse.notAFunction`
    /// (KR12, G4).
    fn coordinate_calls(&mut self) {
        let bound = self.filter_variables();
        for i in 0..self.out.len().saturating_sub(3) {
            let is_coord = matches!(&self.out[i].tok,
                Tok::Name { name, kind: NameKind::Value | NameKind::Unknown } if matches!(name.as_str(), "x" | "y" | "z"));
            let named = matches!(&self.out[i + 2].tok, Tok::Name { name, .. }
                    if self.ctx.is_point(name) || self.ctx.is_vector(name) || bound.iter().any(|(v, span)| v == name && span.contains(&i)))
                && self.out[i + 3].tok == Tok::RParen;
            let written = self.out[i + 2].tok == Tok::LBrack && self.vector_closes_call(i + 2);
            // `z ( r(4) )`: et kall på en funksjon eller kommando er hele argumentet. Om svaret er
            // en vektor eller et punkt, avgjøres når det regnes ut; ellers gir utregningen
            // `cas.coordinateOfValue`. En innebygd funksjon gir aldri et punkt (`x(sin(t))`).
            let called = matches!(&self.out[i + 2].tok, Tok::Name { kind: NameKind::Callable, .. })
                && self.out.get(i + 3).is_some_and(|t| t.tok == Tok::LParen)
                && self.call_closes_call(i + 3);
            let is_point_arg = self.out[i + 1].tok == Tok::LParen && (named || written || called);
            if is_coord
                && is_point_arg
                && let Tok::Name { kind, .. } = &mut self.out[i].tok
            {
                *kind = NameKind::Callable;
            }
        }
    }

    /// Variabelen `Q` i `Filtrer(l; y(Q) > 3, Q)` står for et ledd i lista, og inni kallet er
    /// `x(Q)` og `y(Q)` koordinatene til leddet. Gir variabelen og token-spennet til kallet.
    fn filter_variables(&self) -> Vec<(String, std::ops::Range<usize>)> {
        let mut out = Vec::new();
        for i in 0..self.out.len() {
            let Tok::Name { name, .. } = &self.out[i].tok else { continue };
            if self.out.get(i + 1).map(|t| &t.tok) != Some(&Tok::LParen)
                || !crate::commands::named(name)
                    .any(|c| c.op == crate::commands::Op::List(crate::commands::ListOp::Filter))
            {
                continue;
            }
            let mut depth = 0usize;
            for k in i + 1..self.out.len() {
                match self.out[k].tok {
                    Tok::LParen => depth += 1,
                    Tok::RParen => {
                        depth -= 1;
                        if depth == 0 {
                            if k >= 2
                                && self.out[k - 2].tok == Tok::Comma
                                && let Tok::Name { name, .. } = &self.out[k - 1].tok
                            {
                                out.push((name.clone(), i + 2..k));
                            }
                            break;
                        }
                    }
                    _ => {}
                }
            }
        }
        out
    }

    /// Lukkes parentesen på `open` og står `)` rett etter, så hele argumentet er kallet?
    fn call_closes_call(&self, open: usize) -> bool {
        let mut depth = 0usize;
        for (k, t) in self.out.iter().enumerate().skip(open) {
            match t.tok {
                Tok::LParen => depth += 1,
                Tok::RParen => {
                    depth -= 1;
                    if depth == 0 {
                        return self.out.get(k + 1).is_some_and(|n| n.tok == Tok::RParen);
                    }
                }
                _ => {}
            }
        }
        false
    }

    /// Lukkes hakeparentesen på `open` og står `)` rett etter, så hele argumentet er vektoren?
    fn vector_closes_call(&self, open: usize) -> bool {
        let mut depth = 0usize;
        for (k, t) in self.out.iter().enumerate().skip(open) {
            match t.tok {
                Tok::LBrack => depth += 1,
                Tok::RBrack => {
                    depth -= 1;
                    if depth == 0 {
                        return self.out.get(k + 1).is_some_and(|n| n.tok == Tok::RParen);
                    }
                }
                _ => {}
            }
        }
        false
    }

    fn scan(&mut self) -> Result<(), ParseError> {
        let mut pos = 0;
        while let Some(c) = char_at(self.src, pos) {
            pos = if c.is_whitespace() { pos + c.len_utf8() } else { self.next(c, pos)? };
        }
        Ok(())
    }

    fn run(mut self) -> Result<Vec<Token>, ParseError> {
        self.scan()?;
        let len = self.src.len();
        self.push(Tok::Eof, len, len);
        self.coordinate_calls();
        self.unknown_calls();
        Ok(self.out)
    }

    /// Les det som begynner med `c` på `pos`, og gi posisjonen etter.
    fn next(&mut self, c: char, pos: usize) -> Result<usize, ParseError> {
        let next = char_at(self.src, pos + c.len_utf8());
        if c.is_ascii_digit() || (c == '.' && next.is_some_and(|n| n.is_ascii_digit())) {
            return self.number(pos);
        }
        if c == '"' {
            return self.string(pos);
        }
        if superscript(c).is_some() {
            return self.superscripts(pos);
        }
        if c == 'd'
            && let Some(end) = self.leibniz(pos)
        {
            return Ok(end);
        }
        if c.is_alphabetic() && c != 'π' {
            return self.word(pos);
        }
        if let Some(tok) = symbols::pair(c, next) {
            self.push(tok, pos, pos + 2);
            return Ok(pos + 2);
        }
        let end = pos + c.len_utf8();
        let Some(tok) = symbols::single(c) else {
            let message = msg!("parse.unknownCharacter", char = c);
            return Err(ParseError::new(message, Span::new(pos, end)));
        };
        self.push(tok, pos, end);
        Ok(end)
    }
}

pub(crate) fn integer(digits: &str) -> Number {
    let trimmed = digits.trim_start_matches('0');
    Number::Integer(if trimmed.is_empty() { "0".to_owned() } else { trimmed.to_owned() })
}

pub(crate) fn lex(src: &str, ctx: &ParseContext) -> Result<Vec<Token>, ParseError> {
    Lexer { src, ctx, out: Vec::new(), splits: 0, known: None, formula: false }.run()
}

/// Symbolene i en regnearkformel: e-notasjon leses ikke (`2e-3` er `2`, `e`, `-`, `3`).
pub(crate) fn lex_formula(src: &str, ctx: &ParseContext) -> Result<Vec<Token>, ParseError> {
    Lexer { src, ctx, out: Vec::new(), splits: 0, known: None, formula: true }.run()
}
