//! Oppdeling av formeltekst i referanser og annen tekst.
//!
//! Alt som har med posisjon å gjøre (kopiering, fylling, innsetting og sletting) endrer
//! referansebitene her, og teksten settes sammen igjen. Resten av teksten står urørt.

use std::fmt::Write;

use setika_expr::lexical::{is_greek, is_prime, is_word_letter};
use setika_expr::{ParseContext, is_builtin_function};

use crate::functions;
use crate::refs::{CellRange, CellRef, MAX_ROWS, RefSpec, column_index};
use crate::sheet::parse_number;

/// Navnet områder får i uttrykket: `A1:B5` blir `CellRange(A1, B5)`.
pub(crate) const RANGE: &str = "CellRange";
const BAD_REF: &str = "#REF";

#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Piece {
    /// Tekst som sendes uendret til parseren, bortsett fra at `;` blir `,` og `<>` blir `!=`.
    Text(String),
    /// En tekstkonstant med anførselstegn.
    Quoted(String),
    /// Et funksjonsnavn slik brukeren skrev det, og navnet parseren får.
    Function {
        written: String,
        canonical: String,
    },
    Ref(RefSpec),
    Range(RefSpec, RefSpec),
    /// En referanse som ikke lenger finnes.
    BadRef,
    /// Et tall med E, som `1E3`: en vanlig celle leser det som et tall, men i en formel er `E3`
    /// en celle. Formelen er en feil til brukeren skriver hva som menes.
    Exponent(String),
}

/// Ordene deles som i parseren; `$` hører med, fordi det står i referanser.
fn is_word_start(c: char) -> bool {
    c == '$' || is_word_letter(c)
}

fn is_word_part(c: char) -> bool {
    is_word_start(c) || c.is_ascii_digit() || c == '_' || is_prime(c)
}

fn span(s: &str, f: impl Fn(char) -> bool) -> usize {
    s.find(|c| !f(c)).unwrap_or(s.len())
}

/// Hele ordet i starten av `s` som referanse.
fn whole_ref(s: &str) -> Option<(RefSpec, usize)> {
    let len = span(s, is_word_part);
    RefSpec::prefix(&s[..len]).filter(|(_, n)| *n == len)
}

/// Lengden på et tall med E først i `s` (`1E3`, `2.5e-3`), der de `mantissa` første bytene er
/// tallet foran. `None` når det som følger, hører til et annet ord eller et område.
fn exponent(s: &str, mantissa: usize) -> Option<usize> {
    let (number, rest) = s.split_at(mantissa);
    if number.ends_with('.') || parse_number(number).is_none() {
        return None;
    }
    let rest = rest.strip_prefix(['e', 'E'])?;
    let digits = rest.strip_prefix(['+', '-', '−']).unwrap_or(rest);
    let count = span(digits, |c| c.is_ascii_digit());
    let after = &digits[count..];
    let goes_on =
        after.starts_with(|c| is_word_part(c) || c == '.') || after.trim_start().starts_with(':');
    (count > 0 && !goes_on).then(|| s.len() - after.len())
}

/// `: B5` etter en referanse; gir andre enden og antall byte lest. `None` for `b` hvis
/// andre enden er `#REF`.
fn range_tail(s: &str) -> Option<(Option<RefSpec>, usize)> {
    let after = s.trim_start().strip_prefix(':')?.trim_start();
    // `rest` er alltid en hale av `s`.
    let read = |rest: &str| s.len() - rest.len();
    if let Some(rest) = after.strip_prefix(BAD_REF) {
        return Some((None, read(rest)));
    }
    // `C2:C`: andre enden er bare en kolonne, og området går til siste rad (E37 (2)).
    let (spec, len) = whole_ref(after).or_else(|| {
        let (col, locked, rest) = column(after)?;
        let cell = CellRef::new(col, MAX_ROWS - 1)?;
        (!ends_word(rest)).then_some((
            RefSpec { cell, abs_col: locked, abs_row: true, open: true },
            after.len() - rest.len(),
        ))
    })?;
    Some((Some(spec), read(&after[len..])))
}

/// Kolonnen i starten av `s` (`C`, `c`, `$C`), om den er låst, og resten etter den.
fn column(s: &str) -> Option<(u16, bool, &str)> {
    let (locked, s) = s.strip_prefix('$').map_or((false, s), |s| (true, s));
    let len = span(s, |c| c.is_ascii_alphabetic());
    Some((column_index(&s[..len])?, locked, &s[len..]))
}

/// Fortsetter ordet etter bokstavene? `C:C1` er et vanlig område, `C:f(x)` er ikke kolonner.
fn ends_word(rest: &str) -> bool {
    rest.starts_with(|c| is_word_part(c) || c == '(' || c == '=' || c == '.')
}

/// En hel kolonne, `C:C` eller `A:C`, i starten av `s`: området fra første til siste rad. Radene
/// er låst, så området står som `C$1:C$9999` og følger ikke med når formelen kopieres nedover.
/// Gir også antall byte lest. `$C:$C` låser også kolonnen (L4-C-7).
fn column_range(s: &str) -> Option<(RefSpec, RefSpec, usize)> {
    let (left, left_locked, after) = column(s)?;
    let (right, right_locked, rest) = column(after.strip_prefix(':')?)?;
    // Hele ordet må være bokstavene. Små bokstaver (`c:c`) godtas og står som skrevet (E37 (2)).
    if ends_word(rest) {
        return None;
    }
    let spec = |col, row, abs_col| {
        CellRef::new(col, row).map(|cell| RefSpec { cell, abs_col, abs_row: true, open: true })
    };
    Some((
        spec(left, 0, left_locked)?,
        spec(right, MAX_ROWS - 1, right_locked)?,
        s.len() - rest.len(),
    ))
}

/// Del opp formelteksten (uten det ledende `=`).
pub(crate) fn scan(src: &str, ctx: &ParseContext) -> Vec<Piece> {
    let mut out = Vec::new();
    let mut text = String::new();
    let mut rest = src;
    while let Some(c) = rest.chars().next() {
        let piece;
        let len;
        if c == '"' {
            let mut escaped = false;
            let end = rest[1..].char_indices().find(|&(_, c)| {
                let close = c == '"' && !escaped;
                escaped = c == '\\' && !escaped;
                close
            });
            len = end.map_or(rest.len(), |(i, _)| i + 2);
            piece = Some(Piece::Quoted(rest[..len].to_owned()));
        } else if rest.starts_with(BAD_REF) {
            len = BAD_REF.len() + usize::from(rest[BAD_REF.len()..].starts_with('!'));
            let tail = range_tail(&rest[len..]).map_or(0, |(_, n)| n);
            piece = Some(Piece::BadRef);
            out_push(&mut out, &mut text, piece);
            rest = &rest[len + tail..];
            continue;
        } else if let Some((first, second, n)) = column_range(rest) {
            len = n;
            piece = Some(Piece::Range(first, second));
        } else if is_word_start(c) {
            let n = span(rest, is_word_part);
            let word = &rest[..n];
            let called = rest[n..].trim_start().starts_with('(');
            let function = called.then(|| function_name(word, ctx)).flatten();
            let dotted = dotted_call(rest, n);
            if let Some(canonical) = function {
                len = n;
                piece = Some(Piece::Function { written: word.to_owned(), canonical });
            } else if let Some(d) = dotted {
                // Excel-navn med punktum (`ANTALL.HVIS(`, #74). Et ukjent navn står som tekst, så
                // formelen får feilen om en ukjent funksjon (`formula::unknown_call`).
                len = d;
                piece = function_name(&rest[..d], ctx)
                    .map(|canonical| Piece::Function { written: rest[..d].to_owned(), canonical });
            } else if let Some((first, _)) = whole_ref(rest).filter(|_| {
                // En brukerdefinert funksjon med cellelignende navn beholder betydningen.
                !(called && ctx.is_function(word))
            }) {
                match range_tail(&rest[n..]) {
                    Some((Some(second), m)) => {
                        len = n + m;
                        piece = Some(Piece::Range(first, second));
                    }
                    Some((None, m)) => {
                        len = n + m;
                        piece = Some(Piece::BadRef);
                    }
                    None => {
                        len = n;
                        piece = Some(Piece::Ref(first));
                    }
                }
            } else {
                len = n;
                piece = None;
            }
        } else if c.is_ascii_digit() || c == '.' {
            // Tall leses for seg, så `2A1` blir `2` ganger `A1`.
            let number = span(rest, |c| c.is_ascii_digit() || c == '.');
            // I `a_{2e3}` er tallet en del av indeksen i et navn.
            match exponent(rest, number).filter(|_| !text.ends_with("_{")) {
                Some(whole) => {
                    len = whole;
                    piece = Some(Piece::Exponent(rest[..whole].to_owned()));
                }
                None => {
                    len = number;
                    piece = None;
                }
            }
        } else if is_greek(c) {
            let first = c.len_utf8();
            len = first + span(&rest[first..], |c| c.is_ascii_digit());
            piece = None;
        } else {
            len = c.len_utf8();
            piece = None;
        }
        match piece {
            Some(p) => out_push(&mut out, &mut text, Some(p)),
            None => text.push_str(&rest[..len]),
        }
        rest = &rest[len..];
    }
    out_push(&mut out, &mut text, None);
    out
}

fn out_push(out: &mut Vec<Piece>, text: &mut String, piece: Option<Piece>) {
    if !text.is_empty() {
        out.push(Piece::Text(std::mem::take(text)));
    }
    out.extend(piece);
}

/// Lengden på et kall med punktum i navnet først i `s` (`ANTALL.HVIS(`, `STDEV.S(`), der de `word`
/// første bytene er ordet foran det første punktumet. Hver del etter et punktum starter med en
/// bokstav, så `A1.5` og `2.5` ikke regnes med.
fn dotted_call(s: &str, word: usize) -> Option<usize> {
    let mut n = word;
    while let Some(after) = s[n..].strip_prefix('.')
        && after.chars().next().is_some_and(is_word_letter)
    {
        n += 1 + span(after, is_word_part);
    }
    (n > word && s[n..].trim_start().starts_with('(')).then_some(n)
}

/// Navnet parseren skal få for et funksjonsnavn, hvis det må skrives om.
fn function_name(word: &str, ctx: &ParseContext) -> Option<String> {
    if ctx.is_function(word) {
        return None;
    }
    if let Some(name) = functions::canonical(word) {
        return Some(name.to_owned());
    }
    // `SQRT(` og liknende.
    let lower = word.to_ascii_lowercase();
    (lower != word
        && !word.bytes().any(|b| b.is_ascii_lowercase())
        && RefSpec::prefix(word).is_none()
        && is_builtin_function(&lower))
    .then_some(lower)
}

/// Teksten brukeren ser.
pub(crate) fn source(pieces: &[Piece]) -> String {
    let mut s = String::new();
    for p in pieces {
        match p {
            Piece::Text(t) | Piece::Quoted(t) | Piece::Exponent(t) => s.push_str(t),
            Piece::Function { written, .. } => s.push_str(written),
            Piece::Ref(r) => _ = write!(s, "{r}"),
            Piece::Range(a, b) => _ = write!(s, "{a}:{b}"),
            Piece::BadRef => s.push_str(BAD_REF),
        }
    }
    s
}

/// Teksten parseren får. Mellomrom rundt omskrevne biter hindrer at ord vokser sammen.
pub(crate) fn parse_text(pieces: &[Piece]) -> String {
    let mut s = String::new();
    for p in pieces {
        match p {
            // `!=` med mellomrom foran, så parseren ikke leser fakultet i `A1<>0`.
            Piece::Text(t) => {
                s.push_str(&t.replace(';', ",").replace("<>", "!=").replace("!=", " !="));
            }
            Piece::Quoted(t) | Piece::Exponent(t) => s.push_str(t),
            Piece::Function { canonical, .. } => _ = write!(s, " {canonical}"),
            Piece::Ref(r) => _ = write!(s, " {}", r.cell),
            Piece::Range(a, b) => _ = write!(s, " {RANGE}({},{})", a.cell, b.cell),
            Piece::BadRef => s.push_str(" 0"),
        }
    }
    s
}

/// Referansene i bitene: enkeltceller som områder på én celle.
pub(crate) fn references(pieces: &[Piece]) -> impl Iterator<Item = CellRange> {
    pieces.iter().filter_map(|p| match p {
        Piece::Ref(r) => Some(CellRange::single(r.cell)),
        Piece::Range(a, b) => Some(CellRange::new(a.cell, b.cell)),
        _ => None,
    })
}

/// Har formelen et område med en åpen ende (`C2:C`, `C:C`)?
pub(crate) fn has_open_end(pieces: &[Piece]) -> bool {
    pieces.iter().any(|p| matches!(p, Piece::Range(a, b) if a.open || b.open))
}

/// Bitene med åpne ender skrevet som celler med låst rad (`C$1`, `C$9999`).
pub(crate) fn closed(pieces: &[Piece]) -> Vec<Piece> {
    let close = |r: &RefSpec| RefSpec { open: false, abs_row: r.abs_row || r.open, ..*r };
    pieces
        .iter()
        .map(|p| match p {
            Piece::Range(a, b) => Piece::Range(close(a), close(b)),
            other => other.clone(),
        })
        .collect()
}

/// Flytt relative referanser, slik det skjer når en formel kopieres.
pub(crate) fn offset(pieces: &[Piece], dc: i32, dr: i32) -> Vec<Piece> {
    let moved = |r: &RefSpec| {
        let dc = if r.abs_col { 0 } else { dc };
        let dr = if r.abs_row { 0 } else { dr };
        r.cell.offset(dc, dr).map(|cell| RefSpec { cell, ..*r })
    };
    let moved = pieces
        .iter()
        .map(|p| match p {
            Piece::Ref(r) => moved(r).map_or(Piece::BadRef, Piece::Ref),
            Piece::Range(a, b) => match (moved(a), moved(b)) {
                (Some(a), Some(b)) => Piece::Range(a, b),
                _ => Piece::BadRef,
            },
            other => other.clone(),
        })
        .collect();
    separated(pieces, moved)
}

/// Står de to bitene slik at skanneren ville lest et tall med E?
fn reads_as_exponent(pair: &[Piece]) -> bool {
    let [Piece::Text(text), Piece::Ref(r)] = pair else { return false };
    let joined = scan(&format!("{text}{r}"), &ParseContext::default());
    joined.iter().any(|p| matches!(p, Piece::Exponent(_)))
}

/// En referanse som flyttes til kolonne E rett etter et tall (`2D3` → `2E3`), ville blitt lest
/// som et tall med E; da skrives gangetegnet ut. `before` og `after` er de samme bitene.
fn separated(before: &[Piece], mut after: Vec<Piece>) -> Vec<Piece> {
    for i in 1..after.len() {
        if reads_as_exponent(&after[i - 1..=i])
            && !reads_as_exponent(&before[i - 1..=i])
            && let Piece::Text(text) = &mut after[i - 1]
        {
            text.push('*');
        }
    }
    after
}

/// Innsetting eller sletting av rader eller kolonner.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Shift {
    pub rows: bool,
    pub delete: bool,
    pub at: u16,
    pub count: u16,
}

impl CellRange {
    /// Følg samme innsetting eller sletting som et område i en formel.
    pub fn shifted(self, rows: bool, delete: bool, at: u16, count: u16) -> Option<Self> {
        let spec = |cell| RefSpec { cell, abs_col: false, abs_row: false, open: false };
        let shift = Shift { rows, delete, at, count };
        let (a, b) = shift.range(spec(self.start()), spec(self.end()))?;
        Some(Self::new(a.cell, b.cell))
    }
}

impl Shift {
    fn index(self, c: CellRef) -> u16 {
        if self.rows { c.row() } else { c.col() }
    }

    fn with_index(self, c: CellRef, i: u32) -> Option<CellRef> {
        let i = u16::try_from(i).ok()?;
        if self.rows { CellRef::new(c.col(), i) } else { CellRef::new(i, c.row()) }
    }

    fn limit(self) -> u32 {
        u32::from(if self.rows { MAX_ROWS } else { crate::MAX_COLS })
    }

    /// Ny plass for en celle; `None` hvis den slettes eller skyves ut av arket.
    pub fn cell(self, c: CellRef) -> Option<CellRef> {
        let (i, at, n) = (u32::from(self.index(c)), u32::from(self.at), u32::from(self.count));
        let new = if i < at {
            i
        } else if !self.delete {
            i + n
        } else if i < at + n {
            return None;
        } else {
            i - n
        };
        self.with_index(c, new)
    }

    fn spec(self, r: RefSpec) -> Option<RefSpec> {
        self.cell(r.cell).map(|cell| RefSpec { cell, ..r })
    }

    /// Et område krymper når en del av det slettes, og forsvinner bare når alt slettes.
    fn range(self, a: RefSpec, b: RefSpec) -> Option<(RefSpec, RefSpec)> {
        let swapped = self.index(a.cell) > self.index(b.cell);
        let (lo, hi) = if swapped { (b, a) } else { (a, b) };
        let (l, h) = (u32::from(self.index(lo.cell)), u32::from(self.index(hi.cell)));
        let (at, n) = (u32::from(self.at), u32::from(self.count));
        // En åpen ende (`C` i `C2:C` og `C:C`) blir i første eller siste rad når rader settes inn
        // eller slettes. Et område skrevet som `C1:C9999` flytter seg som andre områder (E24).
        let (lo_open, hi_open) = (self.rows && lo.open, self.rows && hi.open);
        if lo_open && hi_open {
            return Some((a, b));
        }
        let (l, h) = if self.delete {
            if l >= at && h < at + n {
                return None;
            }
            let l = if l < at || lo_open { l } else { l.saturating_sub(n).max(at) };
            let h = if h < at || hi_open {
                h
            } else if h < at + n {
                at - 1
            } else {
                h - n
            };
            (l, h)
        } else {
            let l = if l >= at && !lo_open { l + n } else { l };
            let h = if h >= at && !hi_open { (h + n).min(self.limit() - 1) } else { h };
            if l >= self.limit() {
                return None;
            }
            (l, h)
        };
        let lo = RefSpec { cell: self.with_index(lo.cell, l)?, ..lo };
        let hi = RefSpec { cell: self.with_index(hi.cell, h)?, ..hi };
        Some(if swapped { (hi, lo) } else { (lo, hi) })
    }

    pub fn pieces(self, pieces: &[Piece]) -> Vec<Piece> {
        let moved = pieces
            .iter()
            .map(|p| match p {
                Piece::Ref(r) => self.spec(*r).map_or(Piece::BadRef, Piece::Ref),
                Piece::Range(a, b) => {
                    self.range(*a, *b).map_or(Piece::BadRef, |(a, b)| Piece::Range(a, b))
                }
                other => other.clone(),
            })
            .collect();
        separated(pieces, moved)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parsed(s: &str) -> String {
        parse_text(&scan(s, &ParseContext::default()))
    }

    #[test]
    fn rewrite() {
        assert_eq!(parsed("A1^2+B$1"), " A1^2+ B1");
        assert_eq!(parsed("SUM($A$1 : A10;2)"), " Sum( CellRange(A1,A10),2)");
        assert_eq!(parsed("q1(Q1:Q3)"), " Quartile1( CellRange(Q1,Q3))");
        assert_eq!(parsed("2AB12"), "2 AB12");
        assert_eq!(parsed("\"A1;B2\""), "\"A1;B2\"");
        assert_eq!(parsed("SQRT(a1)"), " sqrt(a1)");
    }

    /// Skanneren og parseren er enige om hvor ordene begynner og slutter.
    #[test]
    fn words_end_where_the_parser_ends_them() {
        assert_eq!(parsed("πA1+α2A1+A1ⁿ"), "π A1+α2 A1+ A1ⁿ");
        assert_eq!(parsed("f’(A1)+B2′"), "f’( A1)+B2′");
    }

    #[test]
    fn source_is_preserved() {
        for s in ["SUM( $A$1 : B$2 ) + snitt(c;A1:A3)", "\"x\\\"A1\" + A1", "πA1 + α2", "#REF+1"]
        {
            let pieces = scan(s, &ParseContext::default());
            assert_eq!(source(&pieces).replace(' ', ""), s.replace(' ', ""));
        }
    }
}
