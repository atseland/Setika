//! Leksikalsk analyse, inkludert oppdeling av ord til implisitt multiplikasjon.
//!
//! [`context`] holder navnene som er definert, [`words`] deler ord, [`literals`] leser tall og
//! tekster, [`symbols`] tegnene ellers, og [`ode`] det som bare gjelder differensiallikninger.

mod context;
mod literals;
mod ode;
mod symbols;
#[cfg(test)]
mod unicode_tests;
mod words;

use crate::lexical::superscript;
use crate::{Constant, Message, Number, ParseError, Span, msg};

pub use context::ParseContext;
pub use words::is_command_name;
pub(crate) use words::scan_word;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum NameKind {
    /// Innebygd funksjon.
    Builtin,
    /// `navn(` er et funksjonskall.
    Callable,
    /// `navn(` er multiplikasjon.
    Value,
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
    /// Bare ved lesing som før B18 ([`lex_legacy`], [`legacy_exponents`]): e-notasjon leses
    /// ikke, og tallene som ville fått en eksponent, samles her (start, og der `e` står).
    marks: Option<Vec<(usize, usize)>>,
}

impl Lexer<'_> {
    fn push(&mut self, tok: Tok, start: usize, end: usize) {
        self.out.push(Token { tok, span: Span::new(start, end) });
    }

    fn name(&mut self, name: String, kind: NameKind, start: usize, end: usize) {
        self.push(Tok::Name { name, kind }, start, end);
    }

    /// `x ( A )` der `A` er et definert punkt: gjør `x` om til et kall.
    fn coordinate_calls(&mut self) {
        for i in 0..self.out.len().saturating_sub(3) {
            let is_coord = matches!(&self.out[i].tok,
                Tok::Name { name, kind: NameKind::Value } if matches!(name.as_str(), "x" | "y" | "z"));
            let is_point_arg = self.out[i + 1].tok == Tok::LParen
                && matches!(&self.out[i + 2].tok, Tok::Name { name, .. } if self.ctx.is_point(name))
                && self.out[i + 3].tok == Tok::RParen;
            if is_coord
                && is_point_arg
                && let Tok::Name { kind, .. } = &mut self.out[i].tok
            {
                *kind = NameKind::Callable;
            }
        }
    }

    fn scan(&mut self) -> Result<(), ParseError> {
        let mut pos = 0;
        while let Some(c) = char_at(self.src, pos) {
            pos = if c.is_whitespace() { pos + c.len_utf8() } else { self.next(c, pos)? };
        }
        Ok(())
    }

    /// Stedene [`legacy_exponents`] skal skille. Et tegn som ikke kan leses (`$` i `$1`), hoppes
    /// over, så resten av teksten også blir sett. Å merke for mye er ufarlig: før B18 sluttet et
    /// tall alltid foran `e`, så `2e` og `2 e` ga de samme symbolene.
    fn run_marking(mut self) -> Vec<(usize, usize)> {
        let mut pos = 0;
        while let Some(c) = char_at(self.src, pos) {
            pos = match c {
                c if c.is_whitespace() => pos + c.len_utf8(),
                c => self.next(c, pos).unwrap_or(pos + c.len_utf8()),
            };
        }
        self.marks.unwrap_or_default()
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
    Lexer { src, ctx, out: Vec::new(), splits: 0, known: None, marks: None }.run()
}

/// Symbolene slik de ble lest før B18: e-notasjon leses ikke (`2e-3` er `2`, `e`, `-`, `3`).
pub(crate) fn lex_legacy(src: &str, ctx: &ParseContext) -> Result<Vec<Token>, ParseError> {
    Lexer { src, ctx, out: Vec::new(), splits: 0, known: None, marks: Some(Vec::new()) }.run()
}

/// Tekst skrevet før e-notasjon ble lest som tall (B18), skrevet om så den betyr det samme nå.
/// Formene under prøves i rekkefølge, og den første der den nye lesingen gir samme tre som den
/// gamle lesingen av originalen ([`crate::parse_legacy_with`]), eller der begge er feil, brukes.
/// Passer ingen, er svaret feilen `file.legacyExponent`.
///
/// 1. Med `spaces`: et mellomrom foran `e` (`2 e-3`). Det gir de samme symbolene som før.
/// 2. Tallet i parentes (`(2)e-3`): `sin√2e+3` beholder `sin(√2·e) + 3`, der en `*` ville gitt
///    `sin(√2)·e + 3`.
/// 3. En `*` foran `e` (`2*e-3`): `sin 2e-3` er `sin(2e) − 3`, men `sin (2)e-3` er `sin(2)·e − 3`.
/// 4. Tallet og `e` i parentes (`(2e)-3`).
///
/// Uten `spaces` (et ledd i en liste, der mellomrom skiller leddene) hoppes 1 over. Tegn som ikke
/// kan leses (`$` i `$1`), hoppes over. Tekst uten e-notasjon gis tilbake urørt.
///
/// ```
/// use skolecas_expr::legacy_exponents;
/// assert_eq!(legacy_exponents("2e-3 + x", true).unwrap(), "2 e-3 + x");
/// assert_eq!(legacy_exponents("\"2e-3\" + 1.5E3", true).unwrap(), "\"2e-3\" + 1.5 E3");
/// assert_eq!(legacy_exponents("x2e-3 + 2e", true).unwrap(), "x2e-3 + 2e");
/// assert_eq!(legacy_exponents("sin√2e+3", false).unwrap(), "sin√(2)e+3");
/// ```
pub fn legacy_exponents(src: &str, spaces: bool) -> Result<std::borrow::Cow<'_, str>, Message> {
    let ctx = ParseContext::default();
    let lexer =
        Lexer { src, ctx: &ctx, out: Vec::new(), splits: 0, known: None, marks: Some(Vec::new()) };
    let marks = lexer.run_marking();
    if marks.is_empty() {
        return Ok(src.into());
    }
    // Hva som settes inn foran tallet og foran og etter `e`, i hver form.
    let forms: &[(&str, &str, &str)] =
        &[(" ", "", ""), ("(", ")", ""), ("", "*", ""), ("(", "", ")")];
    let before = crate::parse_legacy_with(src, &ctx).ok();
    for &(open, at_e, after_e) in forms.iter().skip(usize::from(!spaces)) {
        // Mellomrommet står foran `e`, ikke foran tallet.
        let (open, at_e) = if open == " " { ("", " ") } else { (open, at_e) };
        let mut out = src.to_owned();
        for &(start, at) in marks.iter().rev() {
            out.insert_str(at + 1, after_e);
            out.insert_str(at, at_e);
            out.insert_str(start, open);
        }
        if crate::parse_with(&out, &ctx).ok() == before {
            return Ok(out.into());
        }
    }
    Err(msg!("file.legacyExponent", text = src))
}
