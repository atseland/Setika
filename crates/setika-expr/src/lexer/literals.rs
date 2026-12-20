//! Tall, tekster og hevet skrift.
//!
//! E-notasjon (B18, brukerens valg 2026-12-13: «tierpotens skrives som 10^n, med støtte for
//! e-notasjon»): et tall direkte fulgt av `e` eller `E` og et heltall med valgfritt fortegn, uten
//! mellomrom, er ett tall `mantisse·10^eksponent` (`2e-3`, `1.5E10`), som parseren gjør til
//! samme tre som `2*10^(-3)`. Står det en bokstav, `_`, `.` eller en apostrof rett etter
//! eksponenten, er det ingen eksponent, og teksten leses som før (`2e3x` er `2·e3x`, `2e-3x` er
//! `2·e − 3x`). Alt annet leses også som før: `2e`, `2e+x`, `e^2`, `2*e-3` og `2 e-3` har Eulers
//! tall. Regelen for tegnet etter er implementererens forslag (B18), ikke brukerens valg.

use super::{Lexer, Tok, char_at, integer, take_while};
use crate::lexical::{is_prime, superscript};
use crate::{Number, ParseError, Span, msg};

/// Eksponenten i e-notasjon som starter i `at` rett etter sifrene i et tall: om den er negativ,
/// sifrene og hvor den slutter. `None` når teksten der ikke er e-notasjon.
fn exponent(src: &str, at: usize) -> Option<(bool, &str, usize)> {
    if !matches!(char_at(src, at), Some('e' | 'E')) {
        return None;
    }
    let mut pos = at + 1;
    let negative = match char_at(src, pos) {
        Some(c @ ('-' | '−')) => {
            pos += c.len_utf8();
            true
        }
        Some('+') => {
            pos += 1;
            false
        }
        _ => false,
    };
    let end = take_while(src, pos, |c| c.is_ascii_digit());
    // Samme regel som regnearkets formler (`setika-sheet/src/scan.rs`, `exponent`), så en
    // formel aldri leser tallet annerledes enn skanneren som avgjør om den er tvetydig.
    let continues =
        char_at(src, end).is_some_and(|c| c.is_alphabetic() || c == '_' || c == '.' || is_prime(c));
    if end == pos || continues {
        return None;
    }
    Some((negative, &src[pos..end], end))
}

impl Lexer<'_> {
    pub(super) fn number(&mut self, start: usize) -> Result<usize, ParseError> {
        let (mantissa, end) = self.plain_number(start)?;
        let scientific = exponent(self.src, end);
        match scientific {
            Some((negative, digits, exp_end)) if !self.formula => {
                let tok = Tok::Scientific { mantissa, exponent: integer(digits), negative };
                self.push(tok, start, exp_end);
                Ok(exp_end)
            }
            _ => {
                self.push(Tok::Num(mantissa), start, end);
                Ok(end)
            }
        }
    }

    /// Et tall uten eksponent, og hvor det slutter.
    fn plain_number(&self, start: usize) -> Result<(Number, usize), ParseError> {
        let digit = |c: char| c.is_ascii_digit();
        let int_end = take_while(self.src, start, digit);
        if char_at(self.src, int_end) != Some('.') {
            return Ok((integer(&self.src[start..int_end]), int_end));
        }
        let end = take_while(self.src, int_end + 1, digit);
        if end == int_end + 1 {
            return Err(ParseError::new(msg!("parse.digitsAfterPoint"), Span::new(start, end)));
        }
        if char_at(self.src, end) == Some('.') {
            return Err(ParseError::new(msg!("parse.twoPoints"), Span::new(start, end + 1)));
        }
        let text = &self.src[start..end];
        let value: f64 = text.parse().unwrap_or(f64::INFINITY);
        if !value.is_finite() {
            return Err(ParseError::new(msg!("parse.numberTooBig"), Span::new(start, end)));
        }
        Ok((Number::Decimal { value, text: text.to_owned() }, end))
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
                // Bare `\"` og `\\` er unntakstegn. Andre skråstreker står, så LaTeX i en tekst
                // (`"\frac{1}{2}"`) beholder dem (E153).
                '\\' => match chars.next() {
                    Some((_, e @ ('"' | '\\'))) => text.push(e),
                    Some((_, e)) => {
                        text.push('\\');
                        text.push(e);
                    }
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
