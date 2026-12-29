//! Kanonisk tekstform med færrest mulig parenteser.
//!
//! For uttrykk laget av [`crate::parse`] gjelder `parse(to_text(e)) == e`. Ble uttrykket tolket med
//! en [`crate::ParseContext`], trengs den samme konteksten tilbake. Negative tall og brøker (som
//! bare lages av programkode) skrives som `-3` og `1/2`, og leses tilbake som operasjoner.

use crate::builtins;
use crate::lexer::{self, NameKind, ParseContext, Tok};
use crate::parser::{assigns_with_equals, equals_defines};
use crate::{BinaryOp, Constant, Expr, Number, Piece, RelOp, UnaryOp};

pub(crate) const LEVEL_OR: u8 = 1;
pub(crate) const LEVEL_AND: u8 = 2;
pub(crate) const LEVEL_NOT: u8 = 3;
pub(crate) const LEVEL_REL: u8 = 4;
pub(crate) const LEVEL_ADD: u8 = 5;
pub(crate) const LEVEL_MUL: u8 = 6;
pub(crate) const LEVEL_NEG: u8 = 7;
pub(crate) const LEVEL_POW: u8 = 9;
pub(crate) const LEVEL_POSTFIX: u8 = 10;
pub(crate) const LEVEL_ATOM: u8 = 11;

pub(crate) fn level(e: &Expr) -> u8 {
    match e {
        Expr::Number(Number::Rational { .. }) => LEVEL_MUL,
        Expr::Number(n) if n.is_negative() => LEVEL_NEG,
        Expr::Unary { op, .. } => match op {
            UnaryOp::Neg => LEVEL_NEG,
            UnaryOp::Not => LEVEL_NOT,
            UnaryOp::Factorial | UnaryOp::Percent | UnaryOp::Degree => LEVEL_POSTFIX,
        },
        Expr::Binary { op, .. } => match op {
            BinaryOp::Or => LEVEL_OR,
            BinaryOp::And => LEVEL_AND,
            BinaryOp::Add | BinaryOp::Sub => LEVEL_ADD,
            BinaryOp::Mul | BinaryOp::Cross | BinaryOp::Div => LEVEL_MUL,
            BinaryOp::Pow => LEVEL_POW,
        },
        Expr::Equation { .. } | Expr::Relation { .. } | Expr::Assign { .. } => LEVEL_REL,
        _ => LEVEL_ATOM,
    }
}

/// Uttrykket slik en elev skriver det, til eksempler i feilmeldinger: et tall foran et navn, en
/// parentes eller et kall står uten `*` (`2x + 1`, ikke `2*x + 1`; E38 (7)). Teksten brukes bare
/// når den leses til det samme uttrykket som [`to_text`]; ellers er det den.
pub fn typed_text(e: &Expr) -> String {
    let canonical = to_text(e);
    let mut out = String::with_capacity(canonical.len());
    let chars: Vec<char> = canonical.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        // `2*x`: et helt tall (eller desimaltall) som står alene foran `*` og en bokstav eller
        // parentes. Ikke en eksponent (`x^2*x`), en nevner (`1/2*x`), en del av et navn
        // (`a_2*x`), eller foran `e`, som ville blitt tierpotens (`2e-1`).
        if c == '*'
            && let Some(next) = chars.get(i + 1)
            && (next.is_alphabetic() || *next == '(')
            && !matches!(next, 'e' | 'E')
            && let Some(start) = number_start(&chars[..i])
        {
            let before = start.checked_sub(1).map(|k| chars[k]);
            let lone = match before {
                None => true,
                Some('-') => !matches!(start.checked_sub(2).map(|k| chars[k]), Some('^' | '/')),
                Some(b) => matches!(b, ' ' | '(' | ',' | ';' | '=' | '+' | '<' | '>' | '{' | '['),
            };
            if lone {
                i += 1;
                continue;
            }
        }
        out.push(c);
        i += 1;
    }
    match (crate::parse(&out), crate::parse(&canonical)) {
        (Ok(typed), Ok(read)) if typed == read => out,
        _ => canonical,
    }
}

/// Hvor tallet som slutter rett før `*` på plass `chars.len()`, begynner, om det er et tall.
fn number_start(chars: &[char]) -> Option<usize> {
    let mut start = chars.len();
    while start > 0 && (chars[start - 1].is_ascii_digit() || chars[start - 1] == '.') {
        start -= 1;
    }
    (start < chars.len() && chars[start].is_ascii_digit()).then_some(start)
}

/// Uttrykket slik det står i en beskjed til eleven: kanonisk tekstform med ekte minus (−), ikke
/// bindestrek. Ikke for tekst eleven skal skrive inn igjen (D345).
pub fn display_text(e: &Expr) -> String {
    to_text(e).replace('-', "\u{2212}")
}

/// Uttrykket i kanonisk tekstform.
pub fn to_text(e: &Expr) -> String {
    let mut out = String::new();
    match e {
        Expr::Equation { lhs, rhs } => {
            let op = if assigns_with_equals(lhs) { " == " } else { " = " };
            wrap(&mut out, lhs, LEVEL_ADD);
            out.push_str(op);
            wrap(&mut out, rhs, LEVEL_ADD);
        }
        Expr::Assign { name, params, pieces } => {
            let sequence = crate::sequence::parts(e)
                .map(|p| (p.param, crate::sequence::definition_call(&p)))
                .or_else(|| crate::sequence::explicit(e).map(|p| (p.param, p.call())));
            if let Some((param, call)) = sequence {
                let mut head = String::new();
                symbol(&mut head, name);
                head.push('(');
                symbol(&mut head, param);
                head.push(')');
                return format!("{head} := {}", to_text(&call));
            }
            let pieces = crate::domain::shown_pieces(pieces);
            let [Piece { value, condition: domain }] = &*pieces else {
                return write_pieces(name, params.as_deref(), &pieces);
            };
            // Uten navn er den et uttrykk med definisjonsmengde (`Invers(f)`), som en delt forskrift.
            if name.is_empty() && params.is_some() {
                return write_pieces(name, params.as_deref(), &pieces);
            }
            let plain = equals_defines(name, params.as_deref())
                && (params.is_some() || reads_as_symbol(name));
            symbol(&mut out, name);
            if let Some(params) = params {
                out.push('(');
                for (i, p) in params.iter().enumerate() {
                    if i > 0 {
                        out.push_str(", ");
                    }
                    symbol(&mut out, p);
                }
                out.push(')');
            }
            if params.is_none() && level(value) < LEVEL_ADD {
                // Likninger, ulikheter og logiske uttrykk får navnet med kolon: `k: y = 2*x`.
                out.push_str(": ");
                write(&mut out, value);
            } else if plain {
                out.push_str(" = ");
                wrap(&mut out, value, LEVEL_ADD);
            } else {
                out.push_str(" := ");
                write(&mut out, value);
            }
            if let Some(domain) = domain {
                out.push_str(", ");
                write_domain(&mut out, domain);
            }
        }
        _ => write(&mut out, e),
    }
    out
}

/// En delt forskrift: `f(x) := a, x < 0; b, x >= 0`. Hodet alltid med `:=`, bitene skilt med `;`.
fn write_pieces(name: &str, params: Option<&[String]>, pieces: &[Piece]) -> String {
    let mut out = String::new();
    // En delt forskrift uten navn er et uttrykk (`f(x) + 1`, D344 K1): bare bitene.
    let params = params.filter(|_| !name.is_empty());
    symbol(&mut out, name);
    if let Some(params) = params {
        out.push('(');
        for (i, p) in params.iter().enumerate() {
            if i > 0 {
                out.push_str(", ");
            }
            symbol(&mut out, p);
        }
        out.push(')');
    }
    if !name.is_empty() {
        out.push_str(" := ");
    }
    for (i, piece) in pieces.iter().enumerate() {
        if i > 0 {
            out.push_str("; ");
        }
        write(&mut out, &piece.value);
        let Some(condition) = &piece.condition else { continue };
        // Med navn leses teksten tilbake som en definisjon, så hele mengden må stå.
        if !name.is_empty() {
            out.push_str(", ");
            write_domain(&mut out, condition);
            continue;
        }
        let Some(shown) = crate::domain::visible(condition) else { continue };
        let (range, whole) = crate::domain::split_whole(&shown);
        if let Some(range) = &range {
            out.push_str(", ");
            write_domain(&mut out, range);
        }
        for value in &whole {
            out.push_str(", ");
            write(&mut out, value);
            out.push_str(" ∈ ℤ");
        }
    }
    out
}

/// Definisjonsmengden som tekst.
pub(crate) fn domain_text(domain: &Expr) -> String {
    let mut out = String::new();
    write_domain(&mut out, domain);
    out
}

/// Definisjonsmengden som en kjede `0 <= x < 5` når den har to grenser.
fn write_domain(out: &mut String, domain: &Expr) {
    if let Some((x, at)) = crate::domain::single_point(domain) {
        write(out, x);
        out.push_str(" = ");
        wrap(out, at, LEVEL_ADD);
    } else if let Expr::Binary { op: BinaryOp::And, lhs, rhs } = domain
        && let (Expr::Relation { rhs: middle, .. }, Expr::Relation { op, lhs: again, rhs: end }) =
            (&**lhs, &**rhs)
        && middle == again
    {
        write(out, lhs);
        out.push_str(relation(*op));
        wrap(out, end, LEVEL_ADD);
    } else {
        write(out, domain);
    }
}

fn relation(op: RelOp) -> &'static str {
    match op {
        RelOp::Lt => " < ",
        RelOp::Le => " <= ",
        RelOp::Gt => " > ",
        RelOp::Ge => " >= ",
        RelOp::Ne => " != ",
    }
}

/// Leses navnet som ett symbol uten kontekst?
fn reads_as_symbol(name: &str) -> bool {
    let mut text = String::new();
    symbol(&mut text, name);
    matches!(
        lexer::lex(&text, &ParseContext::default()).as_deref(),
        Ok([first, end]) if end.tok == Tok::Eof && matches!(
            &first.tok,
            Tok::Name { name: n, kind: NameKind::Callable | NameKind::Value | NameKind::Unknown } if n == name
        )
    )
}

fn symbol(out: &mut String, name: &str) {
    let bare = name.trim_end_matches('\'');
    match bare.split_once('_') {
        Some((base, sub))
            if sub.starts_with(|c: char| c.is_ascii_digit())
                && !sub.chars().all(|c| c.is_ascii_digit()) =>
        {
            out.push_str(base);
            out.push_str("_{");
            out.push_str(sub);
            out.push('}');
            out.push_str(&name[bare.len()..]);
        }
        _ => out.push_str(name),
    }
}

/// Skriv `e`, med parentes hvis nivået er lavere enn `min`.
fn wrap(out: &mut String, e: &Expr, min: u8) {
    if level(e) < min {
        out.push('(');
        write(out, e);
        out.push(')');
    } else {
        write(out, e);
    }
}

fn list(out: &mut String, open: &str, items: &[Expr], close: &str) {
    out.push_str(open);
    for (i, item) in items.iter().enumerate() {
        if i > 0 {
            out.push_str(", ");
        }
        write(out, item);
    }
    out.push_str(close);
}

fn write(out: &mut String, e: &Expr) {
    match e {
        Expr::Number(Number::Integer(s)) => out.push_str(s),
        Expr::Number(Number::Rational { num, den }) => {
            out.push_str(num);
            out.push('/');
            out.push_str(den);
        }
        Expr::Number(Number::Decimal { text, .. }) => out.push_str(text),
        Expr::Symbol(s) => symbol(out, s),
        Expr::Constant(c) => out.push_str(match c {
            Constant::Pi => "π",
            Constant::E => "e",
            Constant::I => "i",
            Constant::Infinity => "∞",
        }),
        Expr::Unary { op, expr } => match op {
            UnaryOp::Neg => {
                out.push('-');
                wrap(out, expr, LEVEL_NEG);
            }
            UnaryOp::Not => {
                // ¬ binder tett: alt sammensatt etter tegnet står i parentes.
                out.push('¬');
                wrap(out, expr, LEVEL_NEG);
            }
            UnaryOp::Factorial | UnaryOp::Percent | UnaryOp::Degree => {
                wrap(out, expr, LEVEL_POSTFIX);
                out.push(match op {
                    UnaryOp::Factorial => '!',
                    UnaryOp::Percent => '%',
                    _ => '°',
                });
            }
        },
        Expr::Binary { .. } if let Some((low, first, middle, op, end)) = crate::ast::chain(e) => {
            wrap(out, low, LEVEL_ADD);
            out.push_str(relation(first));
            wrap(out, middle, LEVEL_ADD);
            out.push_str(relation(op));
            wrap(out, end, LEVEL_ADD);
        }
        Expr::Binary { op, lhs, rhs } => {
            let own = level(e);
            let (left, right) = match op {
                BinaryOp::Pow => (LEVEL_POSTFIX, LEVEL_NEG),
                _ => (own, own + 1),
            };
            // `sin^…` ville blitt lest som potens på funksjonsnavnet.
            if *op == BinaryOp::Pow
                && matches!(&**lhs, Expr::Symbol(s) if builtins::is_builtin_function(s))
            {
                out.push('(');
                write(out, lhs);
                out.push(')');
            } else {
                wrap(out, lhs, left);
            }
            out.push_str(match op {
                BinaryOp::Add => " + ",
                BinaryOp::Sub => " - ",
                BinaryOp::Mul => "*",
                BinaryOp::Cross => " × ",
                BinaryOp::Div => "/",
                BinaryOp::Pow => "^",
                // Som visningen (∧, ∨), så skjermleser og kopi sier det samme (E140).
                BinaryOp::And => " ∧ ",
                BinaryOp::Or => " ∨ ",
            });
            wrap(out, rhs, right);
        }
        Expr::Call { name, args } => {
            if let Some(items) = e.vector_items() {
                return list(out, "[", items, "]");
            }
            symbol(out, name);
            match Expr::call_groups(name, args) {
                (main, Some(options)) => {
                    out.push('(');
                    for (i, item) in main.iter().enumerate() {
                        if i > 0 {
                            out.push_str(", ");
                        }
                        write(out, item);
                    }
                    out.push_str("; ");
                    for (i, item) in options.iter().enumerate() {
                        if i > 0 {
                            out.push_str(", ");
                        }
                        write(out, item);
                    }
                    out.push(')');
                }
                (_, None) => list(out, "(", args, ")"),
            }
        }
        Expr::List(items) => list(out, "{", items, "}"),
        Expr::Tuple(items) => list(out, "(", items, ")"),
        Expr::Equation { lhs, rhs } => {
            wrap(out, lhs, LEVEL_ADD);
            out.push_str(" = ");
            wrap(out, rhs, LEVEL_ADD);
        }
        Expr::Relation { op, lhs, rhs } => {
            wrap(out, lhs, LEVEL_ADD);
            out.push_str(relation(*op));
            wrap(out, rhs, LEVEL_ADD);
        }
        Expr::Assign { .. } => out.push_str(&to_text(e)),
        Expr::Matrix(rows) => {
            out.push('[');
            for (i, row) in rows.iter().enumerate() {
                if i > 0 {
                    out.push_str(", ");
                }
                list(out, "[", row, "]");
            }
            out.push(']');
        }
        Expr::Interval { start, end, start_closed, end_closed } => {
            out.push(if *start_closed { '[' } else { '⟨' });
            let mut first = String::new();
            write(&mut first, start);
            // `[[` ville startet en matrise.
            if *start_closed && first.starts_with('[') {
                first = format!("({first})");
            }
            out.push_str(&first);
            out.push_str(", ");
            write(out, end);
            out.push(if *end_closed { ']' } else { '⟩' });
        }
        Expr::Text(s) => {
            out.push('"');
            // Lexeren leser bare `\"` og `\\` som unntakstegn (E153), så en skråstrek dobles bare
            // foran `"`, `\` og slutten: `"\frac{1}{2}"` står som eleven skrev den.
            let mut chars = s.chars().peekable();
            while let Some(c) = chars.next() {
                let escaped = matches!(chars.peek(), None | Some('"' | '\\'));
                if c == '"' || c == '\\' && escaped {
                    out.push('\\');
                }
                out.push(c);
            }
            out.push('"');
        }
    }
}

#[cfg(test)]
mod display_tests {
    use super::display_text;
    use crate::{BinaryOp, Expr};

    /// D345: en beskjed viser ekte minus, både foran et tall og mellom ledd.
    #[test]
    fn display_text_uses_a_true_minus() {
        assert_eq!(display_text(&Expr::negate(Expr::int(1))), "\u{2212}1");
        let difference = Expr::binary(BinaryOp::Sub, Expr::symbol("a"), Expr::int(1));
        assert_eq!(display_text(&difference), "a \u{2212} 1");
    }
}
