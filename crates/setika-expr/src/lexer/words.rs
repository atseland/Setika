//! Ord: hele navn med fast eller kjent betydning, og oppdelingen av resten til implisitt
//! multiplikasjon.

use std::collections::BTreeSet;

use super::{Lexer, NameKind, ParseContext, Tok, char_at, integer, take_while};
use crate::builtins::{self, Keyword};
use crate::lexical::{is_greek, is_prime, is_word_letter};
use crate::{ParseError, Span, commands, msg};

/// Et ord med eventuell indeks og apostrofer.
pub(crate) struct Word {
    pub base: String,
    pub sub: Option<String>,
    pub primes: usize,
    pub end: usize,
}

impl Word {
    /// Kanonisk skrivemåte: `base_indeks''`.
    pub fn full(&self) -> String {
        join_name(&self.base, self.sub.as_deref(), self.primes)
    }
}

fn join_name(base: &str, sub: Option<&str>, primes: usize) -> String {
    let mut s = base.to_owned();
    if let Some(sub) = sub {
        s.push('_');
        s.push_str(sub);
    }
    s.extend(std::iter::repeat_n('\'', primes));
    s
}

/// Les et ord som starter på `start` (som må være en bokstav).
#[expect(
    clippy::expect_used,
    reason = "kallerne sjekker at `start` er en bokstav i teksten før de kaller"
)]
pub(crate) fn scan_word(src: &str, start: usize) -> Result<Word, ParseError> {
    let first = char_at(src, start).expect("ordet starter inne i teksten");
    let mut pos = start + first.len_utf8();
    if is_greek(first) {
        pos = take_while(src, pos, |c| c.is_ascii_digit());
    } else {
        pos = take_while(src, pos, |c| is_word_letter(c) || c.is_ascii_digit());
    }
    let base = src[start..pos].to_owned();
    let mut sub = None;
    let mut primes = 0;
    loop {
        match char_at(src, pos) {
            Some(c) if is_prime(c) => {
                primes += 1;
                pos += c.len_utf8();
            }
            Some('_') if sub.is_none() => {
                let (text, end) = scan_subscript(src, pos)?;
                sub = Some(text);
                pos = end;
            }
            _ => break,
        }
    }
    Ok(Word { base, sub, primes, end: pos })
}

fn scan_subscript(src: &str, underscore: usize) -> Result<(String, usize), ParseError> {
    let start = underscore + 1;
    let error = || ParseError::new(msg!("parse.index"), Span::new(underscore, start));
    match char_at(src, start) {
        Some('{') => {
            let inner = start + 1;
            let end = take_while(src, inner, char::is_alphanumeric);
            if end == inner || char_at(src, end) != Some('}') {
                return Err(error());
            }
            Ok((src[inner..end].to_owned(), end + 1))
        }
        Some(c) if c.is_ascii_digit() => {
            let end = take_while(src, start, |c| c.is_ascii_digit());
            Ok((src[start..end].to_owned(), end))
        }
        Some(c) if c.is_alphabetic() => {
            let end = take_while(src, start, char::is_alphanumeric);
            Ok((src[start..end].to_owned(), end))
        }
        _ => Err(error()),
    }
}

/// Klassifiser en enkelt bokstav, ev. med siffer og indeks.
pub(super) fn letter_kind(full: &str, primes: usize) -> NameKind {
    let first = full.chars().next().unwrap_or('x');
    if primes > 0 || !(is_greek(first) || builtins::FACTOR_LETTERS.contains(first)) {
        NameKind::Callable
    } else {
        NameKind::Value
    }
}

fn is_single_letter(base: &str) -> bool {
    let mut chars = base.chars();
    chars.next().is_some() && chars.all(|c| c.is_ascii_digit())
}

/// Har navnet formen til en kommando (`Nullpunkt`, `Tull`): minst tre tegn, stor forbokstav og
/// minst én liten bokstav? Et slikt navn foran `(` leses som et kall.
pub fn is_command_name(base: &str) -> bool {
    base.chars().count() >= 3
        && base.starts_with(char::is_uppercase)
        && base.chars().any(char::is_lowercase)
}

/// Så mange biter letes opp navn for navn; flere enn dette lønner det seg å ordne navnene for.
const SCANNED_SPLITS: usize = 64;

/// De kjente navnene, ordnet så det lengste i starten av et ord kan slås opp.
pub(super) struct Known<'a> {
    names: BTreeSet<&'a str>,
    lengths: BTreeSet<usize>,
}

impl<'a> Known<'a> {
    fn new(ctx: &'a ParseContext) -> Self {
        let own = ctx.names().map(String::as_str);
        let names: BTreeSet<&str> = own.chain(builtins::EMBEDDED.iter().copied()).collect();
        let lengths = names.iter().map(|n| n.len()).filter(|&len| len > 0).collect();
        Known { names, lengths }
    }

    fn longest_prefix(&self, text: &str) -> Option<usize> {
        let mut fitting = self.lengths.range(..=text.len()).rev();
        fitting.find(|&&len| text.get(..len).is_some_and(|p| self.names.contains(p))).copied()
    }
}

impl Lexer<'_> {
    /// Prøv å lese ordet som ett navn med fast eller kjent betydning.
    fn whole_word(&self, w: &Word) -> Option<Tok> {
        let full = w.full();
        let named = |kind| Some(Tok::Name { name: full.clone(), kind });
        if self.ctx.is_function(&full) {
            return named(NameKind::Callable);
        }
        if self.ctx.is_variable(&full) {
            return named(NameKind::Value);
        }
        // `falsk` er det samme som `usann` der `usann` godtas (E37 (3); forslag fra sporet `cas`).
        if full == "falsk" && self.ctx.is_variable("usann") {
            return Some(Tok::Name { name: "usann".to_owned(), kind: NameKind::Value });
        }
        if w.sub.is_none() && w.primes == 0 {
            if let Some(f) = builtins::canonical(&w.base) {
                return Some(Tok::Name { name: f.to_owned(), kind: NameKind::Builtin });
            }
            if let Some(c) = builtins::constant(&w.base) {
                return Some(Tok::Const(c));
            }
            if let Some(k) = builtins::keyword(&w.base) {
                return Some(match k {
                    Keyword::And => Tok::And,
                    Keyword::Or => Tok::Or,
                    Keyword::Not => Tok::Not,
                });
            }
        }
        if w.base == "log"
            && w.primes == 0
            && let Some(sub) = &w.sub
        {
            return Some(Tok::LogBase(sub.clone()));
        }
        if let Some(g) = builtins::greek_by_name(&w.base) {
            let name = join_name(&g.to_string(), w.sub.as_deref(), w.primes);
            let kind = letter_kind(&name, w.primes);
            return Some(Tok::Name { name, kind });
        }
        if is_command_name(&w.base) {
            return named(NameKind::Callable);
        }
        if is_single_letter(&w.base) {
            if self.reads_as_numbered_factor(w) {
                return named(NameKind::Value);
            }
            return named(letter_kind(&full, w.primes));
        }
        None
    }

    /// `median(`: et kommando- eller funksjonsnavn foran en parentes, skrevet med andre store og
    /// små bokstaver enn det registrerte. `None` for brukerens egne navn og ord med fast
    /// betydning slik de står.
    fn other_spelling(&self, w: &Word) -> Option<(String, NameKind)> {
        if !self.ctx.knows_commands()
            || w.sub.is_some()
            || w.primes > 0
            || builtins::is_reserved(&w.base)
            || self.ctx.is_function(&w.base)
            || self.ctx.is_variable(&w.base)
            || !self.src[w.end..].trim_start().starts_with('(')
        {
            return None;
        }
        if let Some(command) = self.ctx.command_spelling(&w.base) {
            return Some((command.to_owned(), NameKind::Callable));
        }
        builtins::canonical_in_any_case(&w.base).map(|f| (f.to_owned(), NameKind::Builtin))
    }

    /// `løs(`: et kommandonavn med små bokstaver foran en parentes.
    fn is_command_call(&self, w: &Word) -> bool {
        w.sub.is_none()
            && w.primes == 0
            && commands::is_lowercase_command_word(&w.base)
            && self.src[w.end..].trim_start().starts_with('(')
    }

    pub(super) fn word(&mut self, start: usize) -> Result<usize, ParseError> {
        let w = scan_word(self.src, start)?;
        if w.primes == 0
            && (w.sub.is_none() && self.ctx.is_cell_command(&w.base)
                || self.ctx.is_holding(&w.full()))
            && self.src[w.end..].trim_start().starts_with('(')
        {
            self.name(w.full(), NameKind::Callable, start, w.end);
            return Ok(w.end);
        }
        if let Some((name, kind)) = self.other_spelling(&w) {
            self.name(name, kind, start, w.end);
            return Ok(w.end);
        }
        match self.whole_word(&w) {
            Some(tok) => self.push(tok, start, w.end),
            None if self.is_command_call(&w) => {
                self.name(w.full(), NameKind::Callable, start, w.end);
            }
            None if w.base.chars().count() == 2
                && w.full() == w.base
                && w.base.chars().all(|c| self.ctx.is_point(&c.to_string())) =>
            {
                let distance =
                    commands::norwegian(commands::Op::Measure(commands::MeasureOp::Distance));
                self.name(distance.to_owned(), NameKind::Callable, start, w.end);
                self.push(Tok::LParen, start, w.end);
                for (i, c) in w.base.char_indices() {
                    if i > 0 {
                        self.push(Tok::Comma, start + i, start + i);
                    }
                    self.name(c.to_string(), NameKind::Value, start + i, start + i + c.len_utf8());
                }
                self.push(Tok::RParen, w.end, w.end);
            }
            None if self.ctx.explicit_products()
                && !self.formula
                && w.base.chars().count() > 2
                && w.base.chars().all(char::is_alphabetic)
                && !w
                    .base
                    .char_indices()
                    .nth(1)
                    .is_some_and(|(i, _)| builtins::is_builtin_function(&w.base[i..]))
                && self.src[w.end..].trim_start().starts_with('(') =>
            {
                // Bokstaver foran en innebygd funksjon (`axsin(x)`) er et produkt uten gangetegn:
                // forslaget er `a*x*sin` (E55 K4), ikke en ukjent kommando.
                let builtin = w
                    .base
                    .char_indices()
                    .skip(2)
                    .find(|(i, _)| builtins::is_builtin_function(&w.base[*i..]));
                let message = match builtin {
                    Some((i, _)) if w.full() == w.base => {
                        let mut parts: Vec<String> =
                            w.base[..i].chars().map(|c| c.to_string()).collect();
                        parts.push(w.base[i..].to_owned());
                        let suggestion = parts.join("*");
                        msg!("parse.product", name = w.base.as_str(), suggestion = suggestion)
                    }
                    _ => commands::unknown(&w.full()),
                };
                return Err(ParseError::new(message, Span::new(start, w.end)));
            }
            None => self.split_word(&w, start),
        }
        Ok(w.end)
    }

    /// Lengden på det lengste kjente navnet først i `rest`.
    fn known_prefix(&mut self, rest: &str) -> Option<usize> {
        let ctx = self.ctx;
        self.splits += 1;
        if self.splits > SCANNED_SPLITS {
            return self.known.get_or_insert_with(|| Known::new(ctx)).longest_prefix(rest);
        }
        let names = ctx.names().map(String::as_str).chain(builtins::EMBEDDED.iter().copied());
        names.filter(|n| !n.is_empty() && rest.starts_with(n)).map(str::len).max()
    }

    /// Del et ukjent ord: lengste kjente navn først, ellers én bokstav (med siffer).
    fn split_word(&mut self, w: &Word, start: usize) {
        let base = w.base.as_str();
        let mut pos = 0;
        while pos < base.len() {
            let rest = &base[pos..];
            let Some(c) = rest.chars().next() else {
                break;
            };
            if c.is_ascii_digit() {
                // Siffer etter et funksjonsnavn: `sin2`.
                let len = take_while(rest, 0, |c| c.is_ascii_digit());
                let tok = Tok::Num(integer(&rest[..len]));
                self.push(tok, start + pos, start + pos + len);
                pos += len;
                continue;
            }
            let len = match self.known_prefix(rest) {
                Some(len) => len,
                None => take_while(rest, c.len_utf8(), |c| c.is_ascii_digit()),
            };
            let last = pos + len == base.len();
            let piece = Word {
                base: rest[..len].to_owned(),
                sub: if last { w.sub.clone() } else { None },
                primes: if last { w.primes } else { 0 },
                end: 0,
            };
            let end = if last { w.end } else { start + pos + len };
            match self.whole_word(&piece) {
                Some(tok) => self.push(tok, start + pos, end),
                // Et kjent navn uten fast betydning her, f.eks. `pi_1`.
                None => self.name(piece.full(), NameKind::Value, start + pos, end),
            }
            pos += len;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::SCANNED_SPLITS;
    use crate::{ParseContext, parse_with, to_text};

    /// Etter mange oppdelinger slås navnene opp i et ordnet register; svaret er det samme.
    #[test]
    fn long_words_split_the_same_way_after_the_index_is_built() {
        let mut ctx = ParseContext::new();
        ctx.define_variable("ab");
        ctx.define_variable("abc");
        let word = "abxabc".repeat(SCANNED_SPLITS);
        let read = to_text(&parse_with(&word, &ctx).unwrap());
        assert_eq!(read, vec!["ab*x*abc"; SCANNED_SPLITS].join("*"));
    }

    /// E37 (3): `falsk` leses som `usann` der `usann` er kjent, ellers som før.
    #[test]
    fn false_is_read_as_usann_where_usann_is_known() {
        let mut ctx = ParseContext::new();
        ctx.define_variable("usann");
        let read = to_text(&parse_with("Binomisk(10, 0.5, 3, falsk)", &ctx).unwrap());
        assert_eq!(read, "Binomisk(10, 0.5, 3, usann)");
        let read = to_text(&parse_with("falsk", &ParseContext::new()).unwrap());
        assert_ne!(read, "usann");
    }
}
