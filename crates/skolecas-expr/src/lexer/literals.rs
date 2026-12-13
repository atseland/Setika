//! Tall, tekster og hevet skrift.

use super::{Lexer, Tok, char_at, integer, take_while};
use crate::lexical::superscript;
use crate::{Number, ParseError, Span, msg};

impl Lexer<'_> {
    pub(super) fn number(&mut self, start: usize) -> Result<usize, ParseError> {
        let digit = |c: char| c.is_ascii_digit();
        let int_end = take_while(self.src, start, digit);
        let mut end = int_end;
        let mut fraction = false;
        if char_at(self.src, int_end) == Some('.') {
            end = take_while(self.src, int_end + 1, digit);
            if end == int_end + 1 {
                return Err(ParseError::new(msg!("parse.digitsAfterPoint"), Span::new(start, end)));
            }
            if char_at(self.src, end) == Some('.') {
                return Err(ParseError::new(msg!("parse.twoPoints"), Span::new(start, end + 1)));
            }
            fraction = true;
        }
        if let Some((exponent, exp_end)) = self.exponent(end) {
            let text = scientific(&self.src[start..end], exponent).ok_or_else(|| {
                ParseError::new(msg!("parse.numberTooBig"), Span::new(start, exp_end))
            })?;
            let number = if text.contains('.') {
                let value: f64 = text.parse().unwrap_or(f64::INFINITY);
                Number::Decimal { value, text }
            } else {
                integer(&text)
            };
            self.push(Tok::Num(number), start, exp_end);
            return Ok(exp_end);
        }
        if !fraction {
            let tok = Tok::Num(integer(&self.src[start..int_end]));
            self.push(tok, start, int_end);
            return Ok(int_end);
        }
        let text = &self.src[start..end];
        let value: f64 = text.parse().unwrap_or(f64::INFINITY);
        if !value.is_finite() {
            return Err(ParseError::new(msg!("parse.numberTooBig"), Span::new(start, end)));
        }
        self.push(Tok::Num(Number::Decimal { value, text: text.to_owned() }), start, end);
        Ok(end)
    }

    /// Eksponenten i vitenskapelig notasjon (`e-8`, `E3`) som starter i `at` rett etter sifrene,
    /// og hvor den slutter. Må stå uten mellomrom, og bokstav, `_` eller `.` rett etter gjør
    /// at det er et navn som `2e3x` og ikke et tall.
    fn exponent(&self, at: usize) -> Option<(i32, usize)> {
        if !matches!(char_at(self.src, at), Some('e' | 'E')) {
            return None;
        }
        let mut pos = at + 1;
        let negative = match char_at(self.src, pos) {
            Some('-' | '−') => Some(true),
            Some('+') => Some(false),
            _ => None,
        };
        if let Some(negative) = negative {
            pos += char_at(self.src, pos)?.len_utf8();
            let end = take_while(self.src, pos, |c| c.is_ascii_digit());
            return self.exponent_value(pos, end, negative);
        }
        let end = take_while(self.src, pos, |c| c.is_ascii_digit());
        // `e3` eller `E3` som er et navn i dokumentet (et punkt, en variabel eller en funksjon),
        // er `2·E3`, ikke 2000.
        let name = &self.src[at..end];
        if self.ctx.is_point(name) || self.ctx.is_variable(name) || self.ctx.is_function(name) {
            return None;
        }
        self.exponent_value(pos, end, false)
    }

    fn exponent_value(&self, from: usize, end: usize, negative: bool) -> Option<(i32, usize)> {
        if end == from {
            return None;
        }
        if char_at(self.src, end).is_some_and(|c| c.is_alphabetic() || c == '_' || c == '.') {
            return None;
        }
        // For lang til å være noe annet enn for stort; `scientific` avviser den.
        let magnitude: i32 = self.src[from..end].parse().unwrap_or(i32::MAX);
        Some((if negative { -magnitude } else { magnitude }, end))
    }

    pub(super) fn string(&mut self, start: usize) -> Result<usize, ParseError> {
        let mut text = String::new();
        let mut chars = self.src[start + 1..].char_indices();
        while let Some((i, c)) = chars.next() {
            match c {
                '"' => {
                    let end = start + 1 + i + 1;
                    self.push(Tok::Str(text), start, end);
                    return Ok(end);
                }
                '\\' => match chars.next() {
                    Some((_, e)) => text.push(e),
                    None => break,
                },
                c => text.push(c),
            }
        }
        Err(ParseError::new(msg!("parse.unterminatedText"), Span::new(start, self.src.len())))
    }

    pub(super) fn superscripts(&mut self, start: usize) -> Result<usize, ParseError> {
        let end = take_while(self.src, start, |c| superscript(c).is_some());
        let plain: String = self.src[start..end].chars().filter_map(superscript).collect();
        let (negative, digits) = match plain.strip_prefix('-') {
            Some(rest) => (true, rest),
            None => (false, plain.as_str()),
        };
        let valid =
            digits == "n" || (!digits.is_empty() && digits.chars().all(|c| c.is_ascii_digit()));
        if !valid {
            return Err(ParseError::new(msg!("parse.superscript"), Span::new(start, end)));
        }
        self.push(Tok::Super { digits: digits.to_owned(), negative }, start, end);
        Ok(end)
    }
}

/// Tallet `mantissa·10^exponent` som vanlig desimaltekst (`1e-8` blir `0.00000001`, `2e3` blir
/// `2000`), så resten av motoren aldri ser `e` i et tall. `None` når eksponenten er for stor.
fn scientific(mantissa: &str, exponent: i32) -> Option<String> {
    /// Største eksponent som godtas; `f64` når 308.
    const LIMIT: i32 = 300;
    if exponent.abs() > LIMIT {
        return None;
    }
    let (whole, fraction) = mantissa.split_once('.').unwrap_or((mantissa, ""));
    let digits = format!("{whole}{fraction}");
    let point = i64::try_from(whole.len()).ok()? + i64::from(exponent);
    let len = i64::try_from(digits.len()).ok()?;
    let text = if point <= 0 {
        format!("0.{}{digits}", "0".repeat(usize::try_from(-point).ok()?))
    } else if point >= len {
        format!("{digits}{}", "0".repeat(usize::try_from(point - len).ok()?))
    } else {
        let at = usize::try_from(point).ok()?;
        format!("{}.{}", &digits[..at], &digits[at..])
    };
    // Bort med innledende nuller foran siffer og etterhengende nuller bak desimaltegnet.
    let text = text.trim_start_matches('0');
    let text =
        if text.is_empty() || text.starts_with('.') { format!("0{text}") } else { text.to_owned() };
    Some(if text.contains('.') {
        text.trim_end_matches('0').trim_end_matches('.').to_owned()
    } else {
        text
    })
}
