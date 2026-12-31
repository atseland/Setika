//! Formler fra en Excel-fil, skrevet slik arket leser dem.
//!
//! Excel har en annen rekkefølge enn matematikken: fortegnet hører til tallet før potensen
//! (`-A1^2` er `(-A1)^2`), og `2^3^2` regnes fra venstre. Formelen leses derfor som Excel gjør det,
//! og skrives med parenteser der arket ellers ville lest den annerledes. Det arket ikke har, gir
//! `None`.
//!
//! Arket har heller ikke Excels SANN og USANN: der er de tallene 1 og 0. Oversettelsen holder derfor
//! rede på hva en del kan være ([`Content`]), og en formel som ville merket forskjellen, leses ikke.

use std::collections::{BTreeMap, HashMap};

use setika_expr::commands::{Op, Owner, SheetOp, find_any_case};

use crate::functions::split_criterion;
use crate::number::{parse_number, parse_percent};
use crate::refs::{CellRange, CellRef, MAX_ROWS, RefSpec, column_index};
use crate::statistics::Comparison;

/// Dypeste nesting av parenteser, kall og fortegn. Excel selv stopper på 64 kall.
const MAX_DEPTH: usize = 200;

/// Det en del av en formel, eller en celle i fila, kan være i Excel. Bitene legges sammen.
type Content = u16;
/// Et tall, eller det som står i en celle.
const PLAIN: Content = 1;
const TRUE: Content = 1 << 1;
const FALSE: Content = 1 << 2;
const TRUTH: Content = TRUE | FALSE;
/// Cellen er tom.
const BLANK: Content = 1 << 3;
const TEXT: Content = 1 << 4;
/// Et tall skrevet som tekst: `COUNTIF` regner det som tallet.
const DIGITS: Content = 1 << 5;
/// En tekst som er noe mer enn teksten når den er vilkåret i `COUNTIF`: med jokertegn, en dato eller
/// en sannhetsverdi.
const PATTERN: Content = 1 << 6;
/// En tekst som kan telle tomme celler når den er vilkåret: tom, eller med `=` eller `<>` foran.
const OPERATOR: Content = 1 << 7;

fn text_content(text: &str) -> Content {
    let mut content = TEXT;
    let (_, wanted) = split_criterion(text);
    if parse_percent(text).is_some() {
        content |= DIGITS;
    }
    if text.contains(['*', '?', '~']) || text.trim() != text || read_as_value(wanted) {
        content |= PATTERN;
    }
    if text.is_empty() || text.starts_with(['=', '<']) {
        content |= OPERATOR;
    }
    content
}

/// Leser Excel vilkåret `text` som en dato, et klokkeslett, en sannhetsverdi eller en feilverdi? Da
/// er det ikke teksten som telles.
fn read_as_value(text: &str) -> bool {
    let text = text.trim();
    let written = |c: char| c.is_ascii_digit() || " .,:/-".contains(c);
    text.starts_with('#')
        || ["TRUE", "FALSE"].iter().any(|v| text.eq_ignore_ascii_case(v))
        || (parse_percent(text).is_none()
            && text.contains(|c: char| c.is_ascii_digit())
            && text.chars().all(written))
}

/// En formel i arkets skrivemåte.
struct Read {
    text: String,
    content: Content,
    /// Cellene der innholdet kan være hele svaret (`=B1`, `=IF(A1>2,B1,0)`).
    echoes: Vec<CellRange>,
    /// Cellene formelen leser, med det arket ville regnet annerledes enn Excel.
    refuses: Vec<(CellRange, Content)>,
}

fn read(source: &str) -> Option<Read> {
    let mut reader = Reader { tokens: tokens(source)?, at: 0, depth: 0, refuses: Vec::new() };
    let Part { text, content, echoes, .. } = reader.comparison()?;
    let refuses = reader.refuses;
    (reader.at == reader.tokens.len()).then_some(Read { text, content, echoes, refuses })
}

/// Formlene i en Excel-fil (uten `=`), i arkets skrivemåte. `None` for en formel arket ikke har, eller
/// ville regnet annerledes. `texts` er tekstene i de andre cellene, `None` for et tall. Formlene må
/// leses samlet: `=B1=1` er noe annet i arket bare når B1 er SANN eller USANN.
pub fn formulas_from_excel(
    formulas: &BTreeMap<CellRef, String>,
    texts: &BTreeMap<CellRef, Option<String>>,
) -> BTreeMap<CellRef, Option<String>> {
    let read: BTreeMap<CellRef, Option<Read>> =
        formulas.iter().map(|(cell, source)| (*cell, read(source))).collect();
    let single = |r: &CellRange| (r.start() == r.end()).then(|| r.start());
    // Bare det som er noe annet enn et tall.
    let mut contents: BTreeMap<CellRef, Content> = texts
        .iter()
        .filter_map(|(cell, text)| Some((*cell, text_content(text.as_ref()?))))
        .filter(|(cell, _)| !formulas.contains_key(cell))
        .collect();
    let mut echoed: HashMap<CellRef, Vec<CellRef>> = HashMap::new();
    for (cell, formula) in read.iter().filter_map(|(cell, r)| Some((*cell, r.as_ref()?))) {
        contents.insert(cell, formula.content & !PLAIN);
        for from in formula.echoes.iter().filter_map(single) {
            echoed.entry(from).or_default().push(cell);
        }
    }
    let mut waiting: Vec<CellRef> = contents.keys().copied().collect();
    while let Some(from) = waiting.pop() {
        let content = contents[&from];
        for to in echoed.get(&from).into_iter().flatten() {
            let known = contents.entry(*to).or_default();
            if *known | content != *known {
                *known |= content;
                waiting.push(*to);
            }
        }
    }
    contents.retain(|_, content| *content != 0);
    let differs = |(range, refused): &(CellRange, Content)| {
        let blank = |cell| !formulas.contains_key(&cell) && !texts.contains_key(&cell);
        (refused & BLANK != 0 && single(range).is_some_and(blank))
            || contents.iter().any(|(cell, c)| c & refused != 0 && range.contains(*cell))
    };
    read.into_iter()
        .map(|(cell, r)| (cell, r.filter(|r| !r.refuses.iter().any(differs)).map(|r| r.text)))
        .collect()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Kind {
    Number,
    Text,
    /// Navn, celler og kolonner, med `$`.
    Word,
    Symbol,
}

struct Token<'a> {
    kind: Kind,
    text: &'a str,
    /// Mellomrommet foran, som blir stående.
    space: &'a str,
}

fn span(s: &str, f: impl Fn(char) -> bool) -> usize {
    s.find(|c| !f(c)).unwrap_or(s.len())
}

fn tokens(source: &str) -> Option<Vec<Token<'_>>> {
    let mut out = Vec::new();
    let mut rest = source;
    loop {
        let (space, after) = rest.split_at(span(rest, char::is_whitespace));
        let Some(c) = after.chars().next() else { return Some(out) };
        let letter = |c: char| c.is_alphabetic() || matches!(c, '_' | '$');
        let (kind, len) = if c == '"' {
            let mut end = 1;
            loop {
                end += after[end..].find('"')? + 1;
                // To anførselstegn etter hverandre er ett i teksten.
                if !after[end..].starts_with('"') {
                    break;
                }
                end += 1;
            }
            (Kind::Text, end)
        } else if letter(c) {
            // Navn med punktum (`_xlfn.STDEV.S`) er ett ord, som i regnearkets skanner.
            let word = |s: &str| span(s, |c| letter(c) || c.is_ascii_digit());
            let mut end = word(after);
            while let Some(part) = after[end..].strip_prefix('.')
                && part.starts_with(letter)
            {
                end += 1 + word(part);
            }
            (Kind::Word, end)
        } else if c.is_ascii_digit() || c == '.' {
            let mut end = span(after, |c| c.is_ascii_digit() || c == '.');
            if let Some(exponent) = after[end..].strip_prefix(['E', 'e']) {
                let signed = usize::from(exponent.starts_with(['+', '-']));
                let digits = span(&exponent[signed..], |c| c.is_ascii_digit());
                end += if digits > 0 { 1 + signed + digits } else { 0 };
            }
            (Kind::Number, end)
        } else if ["<=", ">=", "<>"].iter().any(|op| after.starts_with(op)) {
            (Kind::Symbol, 2)
        } else {
            (Kind::Symbol, c.len_utf8())
        };
        out.push(Token { kind, text: &after[..len], space });
        rest = &after[len..];
    }
}

/// Det ytterste i en skrevet del, der det har noe å si for hvordan arket leser det rundt.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Shape {
    Plain,
    /// Fortegn foran: et grunntall trenger parentes.
    Signed,
    Power,
    /// `ikke (…)`, som i arket tar med seg det som står etter.
    Not,
}

struct Part {
    text: String,
    shape: Shape,
    content: Content,
    /// Cellene og områdene delen kan være selve innholdet i.
    echoes: Vec<CellRange>,
    /// Delen er en celle eller et område og ikke noe mer.
    reference: bool,
}

impl Part {
    fn plain(text: String) -> Self {
        Self::new(text, Shape::Plain, PLAIN)
    }

    fn new(text: String, shape: Shape, content: Content) -> Self {
        Part { text, shape, content, echoes: Vec::new(), reference: false }
    }

    /// Delen i en parentes når den har formen `shape`. Mellomrommet foran blir stående foran.
    fn enclosed(mut self, when: bool) -> Self {
        if when {
            let (space, inner) = self.text.split_at(span(&self.text, char::is_whitespace));
            self.text = format!("{space}({inner})");
            self.shape = Shape::Plain;
        }
        self
    }

    fn operand(self) -> Self {
        let not = self.shape == Shape::Not;
        self.enclosed(not)
    }
}

/// Vilkåret i `COUNTIF`: tegnet, og det cellene sammenliknes med.
struct Criterion {
    comparison: Comparison,
    wanted: Wanted,
}

enum Wanted {
    /// En tekst fra formelen (`">2"`), uten jokertegn. `written` er hele teksten.
    Literal {
        written: String,
        rest: String,
    },
    /// `">"&A2`.
    Joined(Part),
    Value(Part),
}

struct Reader<'a> {
    tokens: Vec<Token<'a>>,
    at: usize,
    depth: usize,
    refuses: Vec<(CellRange, Content)>,
}

impl Reader<'_> {
    fn peek(&self) -> Option<&str> {
        self.tokens.get(self.at).filter(|t| t.kind == Kind::Symbol).map(|t| t.text)
    }

    /// Neste tegn, når det er et av `symbols`, med mellomrommet foran.
    fn eat(&mut self, symbols: &[&str]) -> Option<String> {
        let token = self.tokens.get(self.at)?;
        let found = token.kind == Kind::Symbol && symbols.contains(&token.text);
        found.then(|| {
            self.at += 1;
            format!("{}{}", token.space, token.text)
        })
    }

    /// Formelen er en annen i arket når en av cellene `part` viser til, er noe i `content`.
    fn refuse(&mut self, part: &Part, content: Content) {
        self.refuses.extend(part.echoes.iter().map(|range| (*range, content)));
    }

    /// Leddene med `symbols` mellom, lest fra venstre.
    fn chain(&mut self, symbols: &[&str], next: fn(&mut Self) -> Option<Part>) -> Option<Part> {
        let mut read = next(self)?;
        while let Some(op) = self.eat(symbols) {
            let rhs = next(self)?.operand();
            read = Part::plain(format!("{}{op}{}", read.operand().text, rhs.text));
        }
        Some(read)
    }

    fn comparison(&mut self) -> Option<Part> {
        self.depth += 1;
        if self.depth > MAX_DEPTH {
            return None;
        }
        let mut read = self.sum()?;
        let mut chained = false;
        while let Some(op) = self.eat(&["=", "<>", "<", ">", "<=", ">="]) {
            let rhs = self.sum()?;
            // I Excel er en sannhetsverdi aldri lik et tall, og større enn alle. `1<A1<4` er
            // SANN eller USANN sammenliknet med 4, aldri en dobbel ulikhet.
            let kind = |part: &Part| (part.content & TRUTH != 0, part.content & !TRUTH != 0);
            match (kind(&read), kind(&rhs)) {
                ((true, false), (true, false)) => {}
                ((false, _), (false, _)) => {
                    self.refuse(&read, TRUTH);
                    self.refuse(&rhs, TRUTH);
                }
                _ => return None,
            }
            let lhs = read.enclosed(chained).operand();
            let text = format!("{}{op}{}", lhs.text, rhs.operand().text);
            read = Part::new(text, Shape::Plain, TRUTH);
            chained = true;
        }
        self.depth -= 1;
        Some(read)
    }

    fn sum(&mut self) -> Option<Part> {
        self.chain(&["+", "-"], Self::product)
    }

    fn product(&mut self) -> Option<Part> {
        self.chain(&["*", "/"], Self::power)
    }

    fn power(&mut self) -> Option<Part> {
        let mut read = self.signed()?;
        while let Some(op) = self.eat(&["^"]) {
            let exponent = self.signed()?.operand();
            let base = read.shape;
            let base = read.enclosed(matches!(base, Shape::Signed | Shape::Power)).operand();
            let text = format!("{}{op}{}", base.text, exponent.text);
            read = Part::new(text, Shape::Power, PLAIN);
        }
        Some(read)
    }

    /// Fortegn foran, og prosenttegn etter.
    fn signed(&mut self) -> Option<Part> {
        let mut signs = String::new();
        while let Some(sign) = self.eat(&["-", "+"]) {
            signs.push_str(&sign);
        }
        let mut read = self.atom()?;
        if !signs.is_empty() {
            // `+A1` er det som står i A1, også når det ikke er et tall.
            let kept = !signs.contains('-');
            let content = if kept { read.content } else { PLAIN };
            let echoes = if kept { std::mem::take(&mut read.echoes) } else { Vec::new() };
            let text = format!("{signs}{}", read.operand().text);
            read = Part { echoes, ..Part::new(text, Shape::Signed, content) };
        }
        while let Some(percent) = self.eat(&["%"]) {
            let shape = if read.shape == Shape::Signed { Shape::Signed } else { Shape::Plain };
            read = Part::new(read.operand().text + &percent, shape, PLAIN);
        }
        Some(read)
    }

    fn atom(&mut self) -> Option<Part> {
        let token = self.tokens.get(self.at)?;
        let (kind, text, space) = (token.kind, token.text, token.space);
        self.at += 1;
        Some(match kind {
            // Arket har ingen tallform med E, så tallet skrives helt ut.
            Kind::Number if text.contains(['E', 'e']) => {
                Part::plain(format!("{space}{}", parse_number(text)?))
            }
            Kind::Number => Part::plain(format!("{space}{text}")),
            // En skråstrek er et unntakstegn i arket.
            Kind::Text => {
                let content = text_content(&text_inside(text));
                let text = format!("{space}{}", text.replace('\\', "\\\\"));
                Part::new(text, Shape::Plain, content)
            }
            Kind::Word if self.peek() == Some("(") => {
                let read = self.call(text)?;
                Part { text: format!("{space}{}", read.text), ..read }
            }
            Kind::Word => {
                let (written, range) = self.reference(text)?;
                let text = format!("{space}{written}");
                Part { echoes: vec![range], reference: true, ..Part::plain(text) }
            }
            Kind::Symbol if text == "(" => {
                let inner = self.comparison()?;
                let close = self.eat(&[")"])?;
                let text = format!("{space}({}{close}", inner.text);
                Part { text, shape: Shape::Plain, ..inner }
            }
            Kind::Symbol if text == "{" => {
                let mut list = format!("{space}{{{}", self.signed()?.text);
                while let Some(separator) = self.eat(&[",", ";"]) {
                    list += &separator;
                    list += &self.signed()?.text;
                }
                Part::plain(list + &self.eat(&["}"])?)
            }
            Kind::Symbol => return None,
        })
    }

    /// En celle, et område eller hele kolonner. Et annet navn er et navn i Excel-filen.
    fn reference(&mut self, first: &str) -> Option<(String, CellRange)> {
        let cell = |s: &str| {
            RefSpec::prefix(s).filter(|(_, n)| *n == s.len()).map(|(written, _)| written.cell)
        };
        let column = |s: &str| column_index(s.strip_prefix('$').unwrap_or(s));
        if self.eat(&[":"]).is_none() {
            return Some((first.to_owned(), CellRange::single(cell(first)?)));
        }
        let last = self.tokens.get(self.at).filter(|t| t.kind == Kind::Word)?.text;
        self.at += 1;
        let (start, end) = match (cell(first), cell(last)) {
            (Some(a), Some(b)) => (a, b),
            _ => (CellRef::new(column(first)?, 0)?, CellRef::new(column(last)?, MAX_ROWS - 1)?),
        };
        Some((format!("{first}:{last}"), CellRange::new(start, end)))
    }

    /// Argumentene i et kall, med parentesene rundt.
    fn arguments(&mut self) -> Option<Vec<Part>> {
        self.eat(&["("])?;
        let mut read = vec![self.comparison()?];
        while self.eat(&[",", ";"]).is_some() {
            read.push(self.comparison()?);
        }
        self.eat(&[")"])?;
        Some(read)
    }

    fn call(&mut self, written: &str) -> Option<Part> {
        // Excel lagrer funksjoner fra 2010 og senere med prefikset `_xlfn.` (`STDEV.P`, `VAR.S`),
        // og de eldre `STDEVP` og `VARP` er populasjonen.
        let upper = written.to_ascii_uppercase();
        let name = upper.strip_prefix("_XLFN.").unwrap_or(&upper);
        let name = match name {
            "STDEVP" => "STDEV.P",
            "VARP" => "VAR.P",
            _ => name,
        };
        match name {
            // Arket har π som en konstant, ikke en funksjon uten argumenter.
            "PI" => {
                self.eat(&["("])?;
                self.eat(&[")"])?;
                return Some(Part::plain("pi".to_owned()));
            }
            "NOT" => {
                let [condition] = <[Part; 1]>::try_from(self.arguments()?).ok()?;
                let text = format!("ikke ({})", condition.text);
                return Some(Part::new(text, Shape::Not, TRUTH));
            }
            "LOG" => {
                let args = self.arguments()?;
                return Some(Part::plain(match &args[..] {
                    [x] => format!("lg({})", x.text),
                    [x, base] => {
                        format!("log({}, {})", base.text.trim_start(), x.text.trim_start())
                    }
                    _ => return None,
                }));
            }
            // Excels `COUNTIFS` med ett vilkår er `COUNTIF`.
            "COUNTIF" | "COUNTIFS" => return Some(Part::plain(self.count_if(name)?)),
            "COUNTBLANK" => {
                let [range] = <[Part; 1]>::try_from(self.arguments()?).ok()?;
                if !range.reference || range.echoes.iter().any(open) {
                    return None;
                }
                return Some(Part::plain(format!("COUNTIF({},\"\")", range.text)));
            }
            _ => {}
        }
        let known = match find_any_case(Owner::Sheet, name).map(|command| command.op) {
            Some(Op::Sheet(op)) => match op {
                SheetOp::If => "IF",
                SheetOp::And => "AND",
                SheetOp::Or => "OR",
                SheetOp::Round => "ROUND",
                SheetOp::Sum => "SUM",
                SheetOp::SumProduct => "SUMPRODUCT",
                SheetOp::Mean => "AVERAGE",
                SheetOp::Min => "MIN",
                SheetOp::Max => "MAX",
                SheetOp::Count => "COUNT",
                SheetOp::Median => "MEDIAN",
                SheetOp::Stdev => "STDEV.P",
                SheetOp::StdevSample => "STDEV",
                SheetOp::Variance => "VAR.P",
                SheetOp::VarianceSample => "VAR",
                _ => return None,
            },
            _ => match name {
                "ABS" => "ABS",
                "SQRT" => "SQRT",
                "EXP" => "exp",
                "LN" => "ln",
                "LOG10" => "lg",
                _ => return None,
            },
        };
        let mut args = self.arguments()?;
        let mut read = Part::plain(String::new());
        match known {
            "IF" => {
                if !(2..=3).contains(&args.len()) {
                    return None;
                }
                // Uten verdi for usann er svaret USANN.
                read.content = if args.len() == 2 { FALSE } else { 0 };
                for branch in &mut args[1..] {
                    read.content |= branch.content;
                    read.echoes.append(&mut branch.echoes);
                }
            }
            // Excel hopper over en tom celle. Er den usann, som i arket, blir svaret et annet.
            "AND" | "OR" => {
                read.content = TRUTH;
                args.iter().for_each(|arg| self.refuse(arg, BLANK));
            }
            "ABS" | "SQRT" | "ROUND" | "exp" | "ln" | "lg" => {}
            // Funksjonene som leser områder: SANN og USANN telles når de står i kallet, men ikke når
            // de står i en celle. En tekst i kallet leser Excel som et tall.
            _ => {
                for arg in &args {
                    if arg.content & TEXT != 0 {
                        return None;
                    }
                    self.refuse(
                        arg,
                        match known {
                            _ if !arg.reference => TRUTH | BLANK,
                            // USANN er 0, og endrer ikke en sum.
                            "SUM" | "SUMPRODUCT" => TRUE,
                            _ => TRUTH,
                        },
                    );
                }
            }
        }
        let args: Vec<String> = args.into_iter().map(|arg| arg.text).collect();
        read.text = format!("{known}({})", args.join(","));
        Some(read)
    }

    /// `COUNTIF` og `COUNTIFS`. Flere vilkår blir ett vilkår i `x` når de gjelder samme område, med
    /// de samme låsene: ellers viser de til ulike områder når formelen kopieres.
    fn count_if(&mut self, name: &str) -> Option<String> {
        self.eat(&["("])?;
        let mut range: Option<Part> = None;
        let mut criteria = Vec::new();
        loop {
            let read = self.atom()?;
            let same = |r: &Part| r.text.trim() == read.text.trim();
            if !read.reference || !range.as_ref().is_none_or(same) {
                return None;
            }
            let range = range.get_or_insert(read);
            self.eat(&[",", ";"])?;
            let criterion = self.criterion()?;
            let open = range.echoes.iter().any(open);
            if open && criterion.counts_blanks() {
                return None;
            }
            let equality = matches!(criterion.comparison, Comparison::Equal | Comparison::Unequal);
            self.refuse(range, if equality { TRUTH | DIGITS } else { TRUTH });
            match &criterion.wanted {
                Wanted::Literal { .. } => {}
                Wanted::Value(value) => {
                    self.refuse(value, TRUTH | PATTERN | if open { OPERATOR } else { 0 });
                }
                Wanted::Joined(value) => {
                    let text = if criterion.comparison == Comparison::Equal { 0 } else { TEXT };
                    self.refuse(value, TRUTH | BLANK | PATTERN | OPERATOR | text);
                }
            }
            criteria.push(criterion);
            if name == "COUNTIF" || self.eat(&[",", ";"]).is_none() {
                break;
            }
        }
        self.eat(&[")"])?;
        let criterion = match &criteria[..] {
            [only] => only.alone()?,
            // «Ulik» teller også tekst og tomme celler. De faller bort bare når et annet vilkår
            // krever et tall.
            several if several.iter().all(|c| c.comparison == Comparison::Unequal) => return None,
            several => {
                // Vilkårene i `x` gjelder tall, og cellen kan ha en tekst.
                for criterion in several {
                    if let Wanted::Value(value) | Wanted::Joined(value) = &criterion.wanted {
                        self.refuse(value, TEXT);
                    }
                }
                several.iter().map(Criterion::on_x).collect::<Option<Vec<_>>>()?.join(" og ")
            }
        };
        Some(format!("COUNTIF({},{criterion})", range?.text))
    }

    fn criterion(&mut self) -> Option<Criterion> {
        let token = self.tokens.get(self.at)?;
        if token.kind != Kind::Text {
            let value = self.comparison()?;
            // En sannhetsverdi teller SANN og USANN, og en tekst fra et `IF` er et vilkår.
            let wanted = (value.content == PLAIN).then_some(Wanted::Value(value))?;
            return Some(Criterion { comparison: Comparison::Equal, wanted });
        }
        let content = text_inside(token.text);
        self.at += 1;
        if self.eat(&["&"]).is_some() {
            let (comparison, rest) = split_criterion(&content);
            let mut joined = self.sum()?.operand();
            if joined.content != PLAIN {
                return None;
            }
            joined.text = joined.text.trim().to_owned();
            let wanted = match joined.text.parse::<f64>() {
                Ok(_) => Wanted::literal(&(content.clone() + &joined.text))?,
                Err(_) if content.trim().is_empty() => return None,
                Err(_) => Wanted::Joined(joined),
            };
            return rest.is_empty().then_some(Criterion { comparison, wanted });
        }
        let wanted = Wanted::literal(&content)?;
        Some(Criterion { comparison: split_criterion(&content).0, wanted })
    }
}

impl Wanted {
    /// Teksten uten Excels jokertegn: `~*` er stjernen selv, og `*` alene kan ikke arket.
    fn literal(content: &str) -> Option<Self> {
        let wanted = split_criterion(content).1;
        // Arket hopper over et mellomrom ved tegnet; i Excel er det en del av teksten.
        let spaced = content != wanted && content.trim_start_matches(['<', '>', '=']) != wanted;
        let number = parse_percent(wanted).is_some() && !content.starts_with(' ');
        if read_as_value(wanted) || (spaced && !number) {
            return None;
        }
        let mut written = String::new();
        let mut chars = content.chars().peekable();
        while let Some(c) = chars.next() {
            match c {
                '~' if matches!(chars.peek(), Some('*' | '?' | '~')) => {
                    written.extend(chars.next());
                }
                '*' | '?' => return None,
                _ => written.push(c),
            }
        }
        let rest = split_criterion(&written).1.to_owned();
        Some(Wanted::Literal { written, rest })
    }
}

/// Går området til siste rad i arket? Excel har flere rader, så antallet tomme celler er et annet.
fn open(range: &CellRange) -> bool {
    range.end().row() == MAX_ROWS - 1
}

/// Teksten mellom anførselstegnene.
fn text_inside(quoted: &str) -> String {
    quoted[1..quoted.len() - 1].replace("\"\"", "\"")
}

const fn sign(comparison: Comparison) -> &'static str {
    match comparison {
        Comparison::Equal => "=",
        Comparison::Unequal => "<>",
        Comparison::Less => "<",
        Comparison::LessOrEqual => "<=",
        Comparison::Greater => ">",
        Comparison::GreaterOrEqual => ">=",
    }
}

impl Criterion {
    /// Er de tomme cellene med blant dem som telles?
    fn counts_blanks(&self) -> bool {
        let empty = matches!(&self.wanted, Wanted::Literal { rest, .. } if rest.is_empty());
        self.comparison == if empty { Comparison::Equal } else { Comparison::Unequal }
    }

    /// Vilkåret slik det står alene i `AntallHvis`.
    fn alone(&self) -> Option<String> {
        Some(match &self.wanted {
            Wanted::Literal { written, .. } => {
                format!("\"{}\"", written.replace('\\', "\\\\").replace('"', "\"\""))
            }
            Wanted::Value(value) => value.text.clone(),
            // Cellen kan ha en tekst, som bare er lik eller ulik.
            Wanted::Joined(value) if self.comparison == Comparison::Equal => value.text.clone(),
            Wanted::Joined(_) if self.comparison == Comparison::Unequal => return None,
            Wanted::Joined(_) => self.on_x()?,
        })
    }

    /// Vilkåret som en sammenlikning av `x`, når det gjelder tall.
    fn on_x(&self) -> Option<String> {
        let wanted = match &self.wanted {
            Wanted::Literal { rest, .. } => parse_percent(rest)?.to_string(),
            Wanted::Joined(value) => value.text.clone(),
            Wanted::Value(value) => format!("({})", value.text.trim_start()),
        };
        Some(format!("x{}{wanted}", sign(self.comparison)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{CellRef, Sheet, Value};
    use setika_expr::EmptyEnv;

    fn at(s: &str) -> CellRef {
        s.parse().unwrap()
    }

    /// Arket med A1 = 3, B1 = 4 og C1 = 2, og formelen i D1.
    fn sheet(formula: &str) -> Sheet {
        let mut sheet = Sheet::new();
        sheet.set_many([(at("A1"), "3"), (at("B1"), "4"), (at("C1"), "2")], &EmptyEnv);
        sheet.set(at("D1"), &format!("={formula}"), &EmptyEnv);
        sheet
    }

    fn value(formula: &str) -> f64 {
        let sheet = sheet(formula);
        match sheet.value(at("D1")) {
            Value::Number(v) => *v,
            other => panic!("{formula}: {other:?}"),
        }
    }

    /// Svarene er Excels (regnet med LibreOffice, som har samme rekkefølge). Det som skrives ut
    /// igjen til Excel, gir samme svar etter en ny innlesing.
    #[test]
    fn signs_and_powers_are_read_in_the_order_excel_has() {
        for (excel, written, expected) in [
            ("-A1^2", "(-A1)^2", 9.0),
            ("2-A1^2", "2-A1^2", -7.0),
            ("-2^2", "(-2)^2", 4.0),
            ("B1*-A1^2", "B1*(-A1)^2", 36.0),
            ("2^-1", "2^-1", 0.5),
            ("-A1^2^3", "((-A1)^2)^3", 729.0),
            ("-(A1)^2", "(-(A1))^2", 9.0),
            ("(-A1)^2", "(-A1)^2", 9.0),
            ("-(A1^2)", "-(A1^2)", -9.0),
            ("9=-A1^2", "9=(-A1)^2", 1.0),
            ("2^3^2", "(2^3)^2", 64.0),
            ("2^(3^2)", "2^(3^2)", 512.0),
            ("C1^-A1^2", "(C1^-A1)^2", 0.015625),
            ("B1/-C1*3", "B1/-C1*3", -6.0),
            ("-50%^2", "(-50%)^2", 0.25),
            ("4^50%", "4^50%", 2.0),
            ("-A1%", "-A1%", -0.03),
            ("--A1", "--A1", 3.0),
            ("--A1^2", "(--A1)^2", 9.0),
            ("2^+3^2", "(2^+3)^2", 64.0),
            ("1 - -A1^2", "1 - (-A1)^2", -8.0),
            ("SUM(-A1^2, -$B$1^2)", "SUM((-A1)^2, (-$B$1)^2)", 25.0),
            ("IF(-A1^2>0,1,-1^2)", "IF((-A1)^2>0,1,(-1)^2)", 1.0),
        ] {
            let read = formula_from_excel(excel);
            assert_eq!(read.as_deref(), Some(written), "{excel}");
            assert_eq!(value(written), expected, "{excel}");
            let again = sheet(written).excel_formula(at("D1")).unwrap();
            assert_eq!(value(&formula_from_excel(&again).unwrap()), expected, "{excel}: {again}");
        }
    }

    fn formula_from_excel(source: &str) -> Option<String> {
        formulas_from_excel(
            &BTreeMap::from([(at("D1"), source.to_owned())]),
            &["A1", "B1", "C1"].map(|c| (at(c), None)).into(),
        )
        .remove(&at("D1"))?
    }

    #[test]
    fn functions_of_the_newer_kinds_are_read() {
        for (excel, written, expected) in [
            ("LOG(8,2)", "log(2, 8)", 3.0),
            ("LOG(100)", "lg(100)", 2.0),
            ("NOT(A1>2)", "ikke (A1>2)", 0.0),
            ("NOT(A1>9)*3", "(ikke (A1>9))*3", 3.0),
            ("IF(NOT(A1>9),5,6)", "IF(ikke (A1>9),5,6)", 5.0),
            ("NOT(A1>9)=(B1>2)", "(ikke (A1>9))=(B1>2)", 1.0),
            ("COUNTBLANK(A1:A4)", r#"COUNTIF(A1:A4,"")"#, 3.0),
            (r#"COUNTIFS(A1:C1,">2")"#, r#"COUNTIF(A1:C1,">2")"#, 2.0),
            (r#"COUNTIFS(A1:C1,">2",A1:C1,"<4")"#, "COUNTIF(A1:C1,x>2 og x<4)", 1.0),
            (r#"COUNTIFS($A$1:C1,">="&C1,$A$1:C1,"<>"&3)"#, "COUNTIF($A$1:C1,x>=C1 og x<>3)", 2.0),
            (r#"COUNTIF(A1:C1,">"&2.5)"#, r#"COUNTIF(A1:C1,">2.5")"#, 2.0),
            (r#"COUNTIF(A1:C1,">"&C1+1)"#, "COUNTIF(A1:C1,x>C1+1)", 1.0),
            (r#"COUNTIF(A1:C1,"="&C1)"#, "COUNTIF(A1:C1,C1)", 1.0),
            (r#"COUNTIF(A1:C1,"<>3")"#, r#"COUNTIF(A1:C1,"<>3")"#, 2.0),
            ("1E+3+1.5E-3", "1000+0.0015", 1000.0015),
            ("PI()-PI( )", "pi-pi", 0.0),
        ] {
            let read = formula_from_excel(excel);
            assert_eq!(read.as_deref(), Some(written), "{excel}");
            assert_eq!(value(written), expected, "{excel}");
        }
    }

    #[test]
    fn texts_keep_quotes_backslashes_and_escaped_wildcards() {
        for (excel, shown) in [
            (r#""a""b""#, r#"a"b"#),
            (r#""C:\""#, r"C:\"),
            (r#""a^-b""#, "a^-b"),
            (r#""""""#, r#"""#),
        ] {
            let read = formula_from_excel(excel).unwrap();
            assert_eq!(sheet(&read).value(at("D1")), &Value::Text(shown.into()), "{excel}: {read}");
        }
        assert_eq!(
            formula_from_excel(r#"COUNTIF(A1:A3,"=j~*")"#).as_deref(),
            Some(r#"COUNTIF(A1:A3,"=j*")"#)
        );
    }

    /// D1 lest sammen med en fil der A1 er 3, A2 mangler, A3 er teksten «3», A4 er `A1>2` (SANN), A5 er
    /// `IF(A1>9,1)` (USANN), A6 er `A4`, A7 er teksten «x*», A8 teksten «>2», og B1 er 1.
    fn read_with(formula: &str) -> Option<String> {
        let formulas = [("A4", "A1>2"), ("A5", "IF(A1>9,1)"), ("A6", "A4"), ("D1", formula)];
        let texts = [("A1", None), ("B1", None), ("A3", Some("3")), ("A7", Some("x*"))];
        formulas_from_excel(
            &formulas.map(|(c, f)| (at(c), f.to_owned())).into(),
            &texts
                .into_iter()
                .chain([("A8", Some(">2"))])
                .map(|(c, t)| (at(c), t.map(str::to_owned)))
                .collect(),
        )
        .remove(&at("D1"))?
    }

    /// SANN og USANN er ikke 1 og 0 i Excel, og en tom celle er ikke alltid 0. Formelen leses bare når
    /// det ikke har noe å si.
    #[test]
    fn a_truth_value_or_an_empty_cell_that_would_matter_is_not_read() {
        for excel in [
            // I samme formel.
            "IF(A1<2,1)=0",
            "IF(A1>2,A1>1,0)=1",
            "A1>(A1>2)",
            "COUNTIF(A1:B1,A1>2)",
            r#"COUNTIF(A1:B1,">"&(A1>2))"#,
            r#"SUM("3",A1)"#,
            // I en celle formelen leser, også gjennom en annen celle.
            "A4=1",
            "A6=1",
            "A5=0",
            "+A6>B1",
            "SUM(A1:A4)",
            "SUM(A6)",
            "AVERAGE(A5,A1)",
            "COUNT(A:A)",
            "MIN(A1:A5)",
            "COUNTIF(A4:A5,1)",
            "COUNTIF(A1:B1,A4)",
            r#"COUNTIF(A1:B1,">"&A5)"#,
            "MAX(IF(A1>2,A6,1))",
            // Tomme celler.
            "AND(A2,A1>2)",
            "OR(A2)",
            r#"COUNTIF(A1:B1,">"&A2)"#,
            "COUNT(IF(A1>2,A2,1))",
            // Tekster med en egen betydning i vilkåret.
            "COUNTIF(A1:A3,3)",
            r#"COUNTIF(A1:A3,"<>3")"#,
            "COUNTIF(A1:B1,A7)",
            r#"COUNTIF(A1:B1,"<>"&A7)"#,
            r#"COUNTIF(A1:B1,"TRUE")"#,
            r#"COUNTIF(A1:B1,"1/2")"#,
            r#"COUNTIF(A1:B1," >2")"#,
            r#"COUNTIF(A1:B1,"= x")"#,
            r#"COUNTIFS(A1:B1,A3,A1:B1,">2")"#,
        ] {
            assert_eq!(read_with(excel), None, "{excel}");
        }
        for same in [
            "(A1>2)=(B1>2)",
            "IF(A4,1,0)",
            "IF(A4,B1,A1)=1",
            "A4*1",
            "-A6",
            "A4+A5",
            "AND(A4,A6)",
            "SUM(A1,A5)",
            "SUM(A1>2,B1)",
            "SUM(A1:A3)",
            "COUNT(A1:A3)",
            "A2=0",
            "IF(A2=\"\",1,0)",
            "SUM(A1:A2)",
            r#"COUNTIF(A1:A3,">2")"#,
            r#"COUNTIF(A1:B1,"3a")"#,
            "COUNTIF(A1:B1,A8)",
            "COUNTIF(B:B,A1)",
        ] {
            assert!(read_with(same).is_some(), "{same}");
        }
    }

    /// Excel har over en million rader, så antallet tomme celler i en hel kolonne er et annet enn i
    /// arket.
    #[test]
    fn empty_cells_in_a_whole_column_are_not_counted() {
        for excel in [
            "COUNTBLANK(A:A)",
            r#"COUNTIF(A:A,"")"#,
            r#"COUNTIF(A:A,"=")"#,
            r#"COUNTIF($A:$C,"<>3")"#,
            r#"COUNTIF(A:A,"<>ja")"#,
        ] {
            assert_eq!(formula_from_excel(excel), None, "{excel}");
        }
        for excel in ["SUM(A:A)", r#"COUNTIF(A:A,"<>")"#, r#"COUNTIF(A:A,">2")"#, "AVERAGE(A:C)"] {
            assert_eq!(formula_from_excel(excel).as_deref(), Some(excel));
        }
    }

    /// Det arket ikke har, eller ville regnet annerledes, leses ikke.
    #[test]
    fn what_the_sheet_reads_differently_is_not_read() {
        for excel in [
            "1<A1<4",
            "(A1>2)=1",
            "A1&B1",
            "A1:B2 B1:C2",
            "Ark2!A1",
            "e",
            "x+1",
            "TRUE",
            "SUM(1:3)",
            "SUM((A1,B1))",
            "IF(A1>2,,5)",
            "ROUND(A1,)",
            "VLOOKUP(A1,B1:C4,2)",
            "PERCENTILE(A1:A4,0.5)",
            "A1#",
            r#"COUNTIF(A1:A3,"j*")"#,
            r#"COUNTIF(A1:A3,"<>"&B1)"#,
            r#"COUNTIFS(A1:A3,">1",B1:B3,"<4")"#,
            r#"COUNTIFS(A1:A3,"<>1",A1:A3,"<>4")"#,
            r#"COUNTIFS($A$1:$A$3,">0",A1:A3,"<5")"#,
            r#"COUNTIFS(A1:A3,"ja",A1:A3,"nei")"#,
            r#""uten slutt"#,
            "(A1",
            "A1)",
            "",
        ] {
            assert_eq!(formula_from_excel(excel), None, "{excel}");
        }
        assert_eq!(formula_from_excel(&"(".repeat(100_000)), None);
        assert!(formula_from_excel(&format!("{}A1^2", "-".repeat(1000))).is_some());
    }
}
