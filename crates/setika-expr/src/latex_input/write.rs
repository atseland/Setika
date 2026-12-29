//! Redigerbar LaTeX fra et uttrykk: det matte-feltet får når en rad skal vises eller redigeres.
//!
//! Dette er ikke visnings-LaTeX-en ([`crate::to_latex`]). Utskriften bruker bare det
//! [`super::latex_to_input`] leser, og det MathLive kan redigere: `\frac`, `^{…}`, `\sqrt`,
//! `\left|…\right|`, `\cdot` og navn med vanlige bokstaver (`Løs(…)`), så teksten som kommer
//! tilbake, parses til det samme uttrykket.

use crate::builtins;
use crate::lexer::{self, ParseContext, Tok};
use crate::parser::{assigns_with_equals, equals_defines};
use crate::sequence;
use crate::text::{LEVEL_ADD, LEVEL_ATOM, LEVEL_MUL, LEVEL_NEG, LEVEL_NOT, LEVEL_POSTFIX, level};
use crate::{BinaryOp, Constant, Expr, Number, Piece, RelOp, UnaryOp};

/// Tegnet som binder på øverste nivå i teksten eleven skrev. Syntakstreet skiller ikke `a := 3`
/// fra `a = 3`, så det hentes fra teksten.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Top {
    Walrus,
    Colon,
    Equals,
    Double,
    None,
}

impl Top {
    /// Det første av `:=`, `:`, `==` og `=` utenfor parenteser i `src`.
    pub(crate) fn of(src: &str) -> Top {
        let Ok(tokens) = lexer::lex(src, &ParseContext::default()) else { return Top::None };
        let mut depth = 0i32;
        for t in &tokens {
            match t.tok {
                Tok::LParen | Tok::LBrack | Tok::LBrace | Tok::LAngle => depth += 1,
                Tok::RParen | Tok::RBrack | Tok::RBrace | Tok::RAngle => depth -= 1,
                Tok::Walrus if depth == 0 => return Top::Walrus,
                Tok::Colon if depth == 0 => return Top::Colon,
                Tok::EqEq if depth == 0 => return Top::Double,
                Tok::Eq if depth == 0 => return Top::Equals,
                _ => {}
            }
        }
        Top::None
    }
}

/// LaTeX som bygges opp. Et kontrollord (`\cdot`) skilles fra en bokstav som følger. Det andre
/// feltet sier om to navn som ganges, står inntil hverandre (`mv`) eller med luft (`m\,v`).
struct L<'a>(String, bool, &'a std::collections::BTreeSet<(char, char)>, &'a str);

impl<'a> L<'a> {
    fn child(&self) -> L<'a> {
        L(String::new(), self.1, self.2, self.3)
    }

    fn push(&mut self, s: &str) {
        let after_word = {
            let tail = self.0.trim_end_matches(|c: char| c.is_ascii_alphabetic());
            tail.len() < self.0.len() && tail.ends_with('\\')
        };
        if after_word && s.starts_with(|c: char| c.is_alphanumeric()) {
            self.0.push(' ');
        }
        self.0.push_str(s);
    }
}

/// Nivået i den redigerbare formen: en brøk er en egen boks og trenger ingen parentes rundt seg.
fn shown_level(e: &Expr) -> u8 {
    match e {
        Expr::Binary { op: BinaryOp::Div, .. } | Expr::Number(Number::Rational { .. }) => {
            LEVEL_ATOM
        }
        _ => level(e),
    }
}

fn wrap_at(out: &mut L, e: &Expr, at: u8, min: u8) {
    if at < min {
        let mut inner = out.child();
        write(&mut inner, e);
        fenced(out, "(", &inner.0, ")");
    } else {
        write(out, e);
    }
}

fn wrap(out: &mut L, e: &Expr, min: u8) {
    wrap_at(out, e, shown_level(e), min);
}

/// Høye ledd (brøk) får `\left`/`\right`, så parentesen vokser.
fn fenced(out: &mut L, open: &str, inner: &str, close: &str) {
    if inner.contains(r"\frac") {
        out.push(&format!(r"\left{open}{inner}\right{close}"));
    } else {
        out.push(open);
        out.push(inner);
        out.push(close);
    }
}

fn symbol(out: &mut L, name: &str) {
    let bare = name.trim_end_matches('\'');
    let primes = name.len() - bare.len();
    let (base, sub) = match bare.split_once('_') {
        Some((base, sub)) if !base.is_empty() && !sub.is_empty() => (base, Some(sub)),
        _ => (bare, None),
    };
    for c in base.chars() {
        match builtins::greek_latex(c) {
            Some(g) => out.push(&format!("\\{g}")),
            None => out.push(c.encode_utf8(&mut [0; 4])),
        }
    }
    if let Some(sub) = sub {
        out.push(&format!("_{{{sub}}}"));
    }
    if primes > 0 {
        out.push(&format!("^{{{}}}", r"\prime".repeat(primes)));
    }
}

fn list(out: &mut L, items: &[Expr]) {
    for (i, item) in items.iter().enumerate() {
        if i > 0 {
            out.push(",");
        }
        write(out, item);
    }
}

fn relation(op: RelOp) -> &'static str {
    match op {
        RelOp::Lt => "<",
        RelOp::Le => r"\le",
        RelOp::Gt => ">",
        RelOp::Ge => r"\ge",
        RelOp::Ne => r"\ne",
    }
}

/// Funksjoner med egen LaTeX-kommando, og den.
fn function_command(name: &str) -> Option<&'static str> {
    Some(match name {
        "sin" => r"\sin",
        "cos" => r"\cos",
        "tan" => r"\tan",
        "cot" => r"\cot",
        "sec" => r"\sec",
        "csc" => r"\csc",
        "asin" => r"\arcsin",
        "acos" => r"\arccos",
        "atan" => r"\arctan",
        "sinh" => r"\sinh",
        "cosh" => r"\cosh",
        "tanh" => r"\tanh",
        "ln" => r"\ln",
        "lg" => r"\lg",
        "log" => r"\log",
        "exp" => r"\exp",
        _ => return None,
    })
}

/// Hvordan to faktorer står ved siden av hverandre: `2x`, `(x+1)(x-1)`, `m\,v` eller `a\cdot2`.
fn product_gap(left: &str, right: &str, tight: bool) -> &'static str {
    let right_word = right.starts_with(|c: char| c.is_alphabetic())
        || (right.starts_with('\\')
            && !right.starts_with(r"\frac")
            && !right.starts_with(r"\left"));
    let right_paren = right.starts_with('(') || right.starts_with(r"\left(");
    let left_digit = left.ends_with(|c: char| c.is_ascii_digit());
    let left_paren = left.ends_with(')');
    let left_word = left.ends_with(|c: char| c.is_alphabetic()) || left.ends_with('}');
    if (left_digit && (right_word || right_paren)) || (left_paren && right_paren) {
        ""
    } else if left_word && right_word {
        if tight { "" } else { r"\," }
    } else {
        r"\cdot "
    }
}

/// Den siste faktoren i et produkt.
fn rightmost(e: &Expr) -> &Expr {
    match e {
        Expr::Binary { op: BinaryOp::Mul, rhs, .. } => rightmost(rhs),
        _ => e,
    }
}

/// Et navn på flere bokstaver (`lengde`), uten indeks og sifre.
fn long_name(e: &Expr) -> bool {
    matches!(e, Expr::Symbol(s) | Expr::Call { name: s, .. }
        if s.chars().count() > 1 && s.chars().all(char::is_alphabetic))
}

fn write(out: &mut L, e: &Expr) {
    match e {
        Expr::Number(Number::Integer(s)) => out.push(s),
        Expr::Number(Number::Rational { num, den }) => {
            out.push(&format!(r"\frac{{{num}}}{{{den}}}"));
        }
        Expr::Number(Number::Decimal { text, .. }) => out.push(text),
        Expr::Symbol(s) => symbol(out, s),
        Expr::Constant(c) => out.push(match c {
            Constant::Pi => r"\pi",
            Constant::E => r"\mathrm{e}",
            Constant::I => r"\mathrm{i}",
            Constant::Infinity => r"\infty",
        }),
        Expr::Unary { op, expr } => match op {
            UnaryOp::Neg => {
                out.push("-");
                wrap(out, expr, LEVEL_NEG);
            }
            UnaryOp::Not => {
                out.push(r"\neg ");
                wrap(out, expr, LEVEL_NOT);
            }
            UnaryOp::Factorial | UnaryOp::Percent | UnaryOp::Degree => {
                wrap_at(out, expr, level(expr), LEVEL_POSTFIX);
                out.push(match op {
                    UnaryOp::Factorial => "!",
                    UnaryOp::Percent => r"\%",
                    _ => r"\degree",
                });
            }
        },
        Expr::Binary { op: BinaryOp::Div, lhs, rhs } => {
            let mut num = out.child();
            write(&mut num, lhs);
            let mut den = out.child();
            write(&mut den, rhs);
            out.push(&format!(r"\frac{{{}}}{{{}}}", num.0, den.0));
        }
        Expr::Binary { op: BinaryOp::Pow, lhs, rhs } => {
            // `sin^…` ville blitt lest som potens på funksjonsnavnet.
            let builtin = matches!(&**lhs, Expr::Symbol(s) if builtins::is_builtin_function(s));
            let primed = matches!(&**lhs, Expr::Symbol(s) if s.ends_with('\''));
            let at = if builtin || primed { LEVEL_ADD } else { level(lhs) };
            wrap_at(out, lhs, at, LEVEL_POSTFIX);
            let mut exponent = out.child();
            write(&mut exponent, rhs);
            out.push(&format!("^{{{}}}", exponent.0));
        }
        Expr::Binary { op: BinaryOp::Mul, lhs, rhs } => {
            // Tett: `e` og `i` inne i et ord som parseren delte (`lengde`), står som bokstaver.
            let factor = |e: &Expr, min: u8| {
                let mut f = out.child();
                match e {
                    Expr::Constant(Constant::E) if out.1 => f.push("e"),
                    Expr::Constant(Constant::I) if out.1 => f.push("i"),
                    _ => wrap(&mut f, e, min),
                }
                f
            };
            let left = factor(lhs, LEVEL_MUL);
            let right = factor(rhs, LEVEL_MUL + 1);
            out.push(&left.0);
            let after_letter = !left.0.ends_with(|c: char| c.is_ascii_digit());
            let explicit =
                left.0.chars().next_back().zip(right.0.chars().next()).is_some_and(|(a, b)| {
                    a.is_alphabetic()
                        && b.is_alphabetic()
                        && ["*", "·"].iter().any(|t| out.3.contains(&format!("{a}{t}{b}")))
                });
            if explicit || (out.1 && after_letter && (long_name(rightmost(lhs)) || long_name(rhs)))
            {
                // `lengde\cdot bredde`, ikke `lengdebredde`.
                out.push(r"\cdot ");
            } else {
                let separated = left
                    .0
                    .chars()
                    .next_back()
                    .zip(right.0.chars().next())
                    .is_some_and(|pair| out.2.contains(&pair));
                out.push(product_gap(&left.0, &right.0, out.1 && !separated));
            }
            out.push(&right.0);
        }
        Expr::Binary { op, lhs, rhs } => {
            let own = level(e);
            wrap(out, lhs, own);
            out.push(match op {
                BinaryOp::Add => "+",
                BinaryOp::Sub => "-",
                BinaryOp::Cross => r"\times ",
                BinaryOp::And => r"\land ",
                BinaryOp::Or => r"\lor ",
                _ => "",
            });
            wrap(out, rhs, own + 1);
        }
        Expr::Call { name, args } => {
            if let Some(items) = e.vector_items() {
                out.push("[");
                list(out, items);
                out.push("]");
            } else {
                call(out, name, args);
            }
        }
        Expr::List(items) => {
            out.push(r"\lbrace ");
            list(out, items);
            out.push(r"\rbrace ");
        }
        Expr::Tuple(items) => {
            let mut inner = out.child();
            list(&mut inner, items);
            fenced(out, "(", &inner.0, ")");
        }
        Expr::Equation { lhs, rhs } => {
            wrap(out, lhs, LEVEL_ADD);
            out.push("=");
            wrap(out, rhs, LEVEL_ADD);
        }
        Expr::Relation { op, lhs, rhs } => {
            wrap(out, lhs, LEVEL_ADD);
            out.push(relation(*op));
            wrap(out, rhs, LEVEL_ADD);
        }
        Expr::Assign { .. } => statement_into(out, e, Top::None),
        Expr::Matrix(rows) => {
            out.push("[");
            for (i, row) in rows.iter().enumerate() {
                if i > 0 {
                    out.push(",");
                }
                out.push("[");
                list(out, row);
                out.push("]");
            }
            out.push("]");
        }
        Expr::Interval { start, end, start_closed, end_closed } => {
            out.push(if *start_closed { "[" } else { r"\langle " });
            let mut first = out.child();
            write(&mut first, start);
            // `[[` ville startet en matrise.
            if *start_closed && first.0.starts_with('[') {
                first.0 = format!("({})", first.0);
            }
            out.push(&first.0);
            out.push(",");
            write(out, end);
            out.push(if *end_closed { "]" } else { r"\rangle " });
        }
        Expr::Text(s) => out.push(&format!(r#"\text{{"{s}"}}"#)),
    }
}

fn call(out: &mut L, name: &str, args: &[Expr]) {
    match (name, args) {
        ("sqrt", [x]) => {
            let mut inner = out.child();
            write(&mut inner, x);
            out.push(&format!(r"\sqrt{{{}}}", inner.0));
            return;
        }
        ("nroot", [x, n]) => {
            let mut inner = out.child();
            write(&mut inner, x);
            let mut index = out.child();
            write(&mut index, n);
            out.push(&format!(r"\sqrt[{}]{{{}}}", index.0, inner.0));
            return;
        }
        ("abs", [x]) => {
            let mut inner = out.child();
            write(&mut inner, x);
            out.push(&format!(r"\left|{}\right|", inner.0));
            return;
        }
        _ => {}
    }
    match function_command(name) {
        Some(command) => out.push(command),
        None => symbol(out, name),
    }
    let mut inner = out.child();
    match Expr::call_groups(name, args) {
        (main, Some(options)) => {
            list(&mut inner, main);
            inner.push(";");
            list(&mut inner, options);
        }
        (_, None) => list(&mut inner, args),
    }
    fenced(out, "(", &inner.0, ")");
}

/// Definisjonsmengden som en kjede `0 \le x < 5` når den har to grenser.
fn domain(out: &mut L, d: &Expr) {
    if let Expr::Binary { op: BinaryOp::And, lhs, rhs } = d
        && let (Expr::Relation { rhs: middle, .. }, Expr::Relation { op, lhs: again, rhs: end }) =
            (&**lhs, &**rhs)
        && middle == again
    {
        write(out, lhs);
        out.push(relation(*op));
        wrap(out, end, LEVEL_ADD);
    } else {
        write(out, d);
    }
}

fn head(out: &mut L, name: &str, params: Option<&[String]>) {
    symbol(out, name);
    if let Some(params) = params {
        out.push("(");
        for (i, p) in params.iter().enumerate() {
            if i > 0 {
                out.push(",");
            }
            symbol(out, p);
        }
        out.push(")");
    }
}

/// Kallet `Følge(…)` som definerer følgen `e`. `n >= 1` er standard, og står bare når eleven har
/// skrevet det i `src` (uten mellomrom).
fn sequence_call(e: &Expr, src: &str) -> Option<Expr> {
    if let Some(parts) = sequence::parts(e) {
        return Some(sequence::definition_call(&parts));
    }
    let parts = sequence::explicit(e)?;
    match parts.call() {
        Expr::Call { name, args } if parts.from == 1 && !src.contains(';') => {
            Some(Expr::call(name, args[..1].to_vec()))
        }
        call => Some(call),
    }
}

fn statement_into(out: &mut L, e: &Expr, top: Top) {
    match e {
        Expr::Equation { lhs, rhs } => {
            // `a(1) := 2` (startverdi i en følge) leses som likning, men skrives med `:=`.
            let op = match top {
                Top::Walrus => ":=",
                Top::Double => "==",
                _ if assigns_with_equals(lhs) => "==",
                _ => "=",
            };
            wrap(out, lhs, LEVEL_ADD);
            out.push(op);
            wrap(out, rhs, LEVEL_ADD);
        }
        // `Følge` må stå: uten den leses raden som en vanlig funksjon, eller som en liste.
        Expr::Assign { name, params, .. } if let Some(call) = sequence_call(e, out.3) => {
            head(out, name, params.as_deref());
            out.push(if top == Top::Equals { "=" } else { ":=" });
            write(out, &call);
        }
        Expr::Assign { name, params, pieces } => {
            head(out, name, params.as_deref());
            let [Piece { value, condition }] = pieces.as_slice() else {
                out.push(if top == Top::Equals { "=" } else { ":=" });
                for (i, piece) in pieces.iter().enumerate() {
                    if i > 0 {
                        out.push(";");
                    }
                    write(out, &piece.value);
                    if let Some(c) = &piece.condition {
                        out.push(",");
                        domain(out, c);
                    }
                }
                return;
            };
            let named = params.is_none() && level(value) < LEVEL_ADD;
            let plain = equals_defines(name, params.as_deref());
            let op = match top {
                Top::Walrus => ":=",
                Top::Colon => ":",
                Top::Equals if plain => "=",
                _ if named => ":",
                _ if plain => "=",
                _ => ":=",
            };
            out.push(op);
            if op == "=" {
                wrap(out, value, LEVEL_ADD);
            } else {
                write(out, value);
            }
            if let Some(c) = condition {
                out.push(",");
                domain(out, c);
            }
        }
        _ => write(out, e),
    }
}

/// Uttrykket som redigerbar LaTeX. `src` er teksten uttrykket ble lest fra; den avgjør om
/// tilordningen står med `:=`, `:` eller `=`, og om en likning står med `==`. Med `tight` står
/// navn som ganges, inntil hverandre (`mv^{2}`); da avgjør navnekonteksten om de leses likt
/// tilbake. Uten står de med luft (`m\,v^{2}`), som alltid leses likt.
pub fn to_input_latex(e: &Expr, src: &str, tight: bool) -> String {
    // Bevar grenser mellom bokstaver selv før et navn som «ab» blir definert.
    let mut words = src.split_whitespace();
    let gaps = words
        .clone()
        .zip(words.by_ref().skip(1))
        .filter_map(|(l, r)| Some((l.chars().next_back()?, r.chars().next()?)))
        .filter(|(a, b)| a.is_alphabetic() && b.is_alphabetic())
        .collect();
    // Et skrevet gangetegn mellom to navn står som `\cdot` også med luft rundt (`A * B`, T10).
    let compact: String = src.chars().filter(|c| !c.is_whitespace()).collect();
    let mut out = L(String::new(), tight, &gaps, &compact);
    statement_into(&mut out, e, Top::of(src));
    let latex = out.0.trim_end();
    // MathLive ignorerer vanlige mellomrom. Behold bevisste skilletegn ved
    // innliming og redigering, så «Sum(2, 5)» ikke blir til «Sum(2,5)».
    if !src.contains(", ")
        || src.contains('"')
        || src.matches(',').count() != latex.matches(',').count()
    {
        return latex.to_owned();
    }
    let Some(positions) = crate::decimal_comma::summary_commas(src) else {
        return latex.to_owned();
    };
    let mut spaced = String::with_capacity(latex.len());
    let mut commas = src.match_indices(',');
    for c in latex.chars() {
        spaced.push(c);
        if c == ','
            && let Some((i, _)) = commas.next()
            && src[i + 1..].starts_with(' ')
            && positions.binary_search_by_key(&i, |p| p.0).is_ok()
        {
            spaced.push_str(r"\,");
        }
    }
    spaced
}
