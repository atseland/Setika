//! Formler fra en Excel-fil, skrevet slik arket leser dem.
//!
//! Excel har en annen rekkefølge enn matematikken: fortegnet hører til tallet før potensen
//! (`-A1^2` er `(-A1)^2`), og `2^3^2` regnes fra venstre. Formelen leses derfor som Excel gjør det,
//! og skrives med parenteser der arket ellers ville lest den annerledes. Det arket ikke har, gir
//! `None`.

use setika_expr::commands::{Op, Owner, SheetOp, find_any_case};

use crate::functions::split_criterion;
use crate::number::{parse_number, parse_percent};
use crate::refs::{RefSpec, column_index};
use crate::statistics::Comparison;

/// Dypeste nesting av parenteser, kall og fortegn. Excel selv stopper på 64 kall.
const MAX_DEPTH: usize = 200;

/// Formelen `source` (uten `=`), som den står i en Excel-fil, i arkets skrivemåte. `None` når arket
/// ikke har det som står der, eller ville regnet noe annet.
pub fn formula_from_excel(source: &str) -> Option<String> {
    let mut reader = Reader { tokens: tokens(source)?, at: 0, depth: 0 };
    let read = reader.comparison()?;
    (reader.at == reader.tokens.len()).then_some(read.text)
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
    /// SANN eller USANN i Excel. I en sammenlikning med et tall er det noe annet enn 1 og 0.
    truth: bool,
}

impl Part {
    fn plain(text: String) -> Self {
        Part { text, shape: Shape::Plain, truth: false }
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
    Joined(String),
    Value(String),
}

struct Reader<'a> {
    tokens: Vec<Token<'a>>,
    at: usize,
    depth: usize,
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
            // `1<A1<4` er i Excel SANN eller USANN sammenliknet med 4, aldri en dobbel ulikhet.
            if read.truth != rhs.truth {
                return None;
            }
            let lhs = read.enclosed(chained).operand();
            let text = format!("{}{op}{}", lhs.text, rhs.operand().text);
            read = Part { text, shape: Shape::Plain, truth: true };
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
            read = Part { text, shape: Shape::Power, truth: false };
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
            let text = format!("{signs}{}", read.operand().text);
            read = Part { text, shape: Shape::Signed, truth: false };
        }
        while let Some(percent) = self.eat(&["%"]) {
            let shape = if read.shape == Shape::Signed { Shape::Signed } else { Shape::Plain };
            read = Part { text: read.operand().text + &percent, shape, truth: false };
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
            Kind::Text => Part::plain(format!("{space}{}", text.replace('\\', "\\\\"))),
            Kind::Word if self.peek() == Some("(") => {
                let read = self.call(text)?;
                Part { text: format!("{space}{}", read.text), ..read }
            }
            Kind::Word => Part::plain(format!("{space}{}", self.reference(text)?)),
            Kind::Symbol if text == "(" => {
                let inner = self.comparison()?;
                let close = self.eat(&[")"])?;
                let text = format!("{space}({}{close}", inner.text);
                Part { text, shape: Shape::Plain, truth: inner.truth }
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
    fn reference(&mut self, first: &str) -> Option<String> {
        let cell = |s: &str| RefSpec::prefix(s).is_some_and(|(_, n)| n == s.len());
        let column = |s: &str| column_index(s.strip_prefix('$').unwrap_or(s)).is_some();
        if self.eat(&[":"]).is_none() {
            return cell(first).then(|| first.to_owned());
        }
        let last = self.tokens.get(self.at).filter(|t| t.kind == Kind::Word)?.text;
        self.at += 1;
        (cell(first) && cell(last) || column(first) && column(last))
            .then(|| format!("{first}:{last}"))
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
        let truth = |text: String, shape| Part { text, shape, truth: true };
        match name {
            // Arket har π som en konstant, ikke en funksjon uten argumenter.
            "PI" => {
                self.eat(&["("])?;
                self.eat(&[")"])?;
                return Some(Part::plain("pi".to_owned()));
            }
            "NOT" => {
                let [condition] = <[Part; 1]>::try_from(self.arguments()?).ok()?;
                return Some(truth(format!("ikke ({})", condition.text), Shape::Not));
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
        let args: Vec<String> = self.arguments()?.into_iter().map(|arg| arg.text).collect();
        let read = Part::plain(format!("{known}({})", args.join(",")));
        Some(Part { truth: matches!(known, "AND" | "OR"), ..read })
    }

    /// `COUNTIF` og `COUNTIFS`. Flere vilkår blir ett vilkår i `x` når de gjelder samme område.
    fn count_if(&mut self, name: &str) -> Option<String> {
        self.eat(&["("])?;
        let mut range: Option<String> = None;
        let mut criteria = Vec::new();
        loop {
            let read = self.atom()?.text;
            let same = |r: &String| r.trim().replace('$', "") == read.trim().replace('$', "");
            if !range.as_ref().is_none_or(same) {
                return None;
            }
            range.get_or_insert(read);
            self.eat(&[",", ";"])?;
            criteria.push(self.criterion()?);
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
                several.iter().map(Criterion::on_x).collect::<Option<Vec<_>>>()?.join(" og ")
            }
        };
        Some(format!("COUNTIF({},{criterion})", range?))
    }

    fn criterion(&mut self) -> Option<Criterion> {
        let token = self.tokens.get(self.at)?;
        if token.kind != Kind::Text {
            let wanted = Wanted::Value(self.comparison()?.text);
            return Some(Criterion { comparison: Comparison::Equal, wanted });
        }
        let content = token.text[1..token.text.len() - 1].replace("\"\"", "\"");
        self.at += 1;
        if self.eat(&["&"]).is_some() {
            let (comparison, rest) = split_criterion(&content);
            let joined = self.sum()?.operand().text;
            let wanted = match joined.trim().parse::<f64>() {
                Ok(_) => Wanted::literal(&(content.clone() + joined.trim()))?,
                Err(_) if content.trim().is_empty() => return None,
                Err(_) => Wanted::Joined(joined.trim_start().to_owned()),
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
    /// Vilkåret slik det står alene i `AntallHvis`.
    fn alone(&self) -> Option<String> {
        Some(match &self.wanted {
            Wanted::Literal { written, .. } => {
                format!("\"{}\"", written.replace('\\', "\\\\").replace('"', "\"\""))
            }
            Wanted::Value(value) => value.clone(),
            // Cellen kan ha en tekst, som bare er lik eller ulik.
            Wanted::Joined(value) if self.comparison == Comparison::Equal => value.clone(),
            Wanted::Joined(_) if self.comparison == Comparison::Unequal => return None,
            Wanted::Joined(_) => self.on_x()?,
        })
    }

    /// Vilkåret som en sammenlikning av `x`, når det gjelder tall.
    fn on_x(&self) -> Option<String> {
        let wanted = match &self.wanted {
            Wanted::Literal { rest, .. } => parse_percent(rest)?.to_string(),
            Wanted::Joined(value) => value.clone(),
            Wanted::Value(value) => format!("({})", value.trim_start()),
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
            (r#"COUNTIFS($A$1:C1,">="&C1,A1:$C1,"<>"&3)"#, "COUNTIF($A$1:C1,x>=C1 og x<>3)", 2.0),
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
