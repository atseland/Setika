//! LaTeX fra matte-feltet til tekst i dagens syntaks.
//!
//! Lesingen oversetter bare: bokstaver, sifre og tegn kopieres, og LaTeX-kommandoene blir tegnene
//! eller ordene dagens leser kjenner (`\le` → `≤`, `\sin` → `sin`, `\frac{a}{b}` → `a/b`).
//! Ordsplitting (`ab`, `Løs(`) og alt som er feil i selve uttrykket, overlates til parseren.
//! Bare tre ting avvises her: en LaTeX-kommando som ikke står i tabellen under, en gruppe der
//! parentesene ikke går opp (`x^{x)}`), og en eksponent på ett siffer med et tall rett etter
//! (`3^14`). Det gjettes aldri.

use crate::{ParseError, Span, builtins, msg};

/// Én bit av LaTeX-teksten.
#[derive(Debug, Clone)]
enum Node {
    /// Et vanlig tegn.
    Char(char, Span),
    /// `\navn` eller `\` + ett tegn (`\,`, `\{`).
    Cmd(String, Span),
    /// `{…}`.
    Group(Vec<Node>, Span),
    /// Innholdet i `\text{…}` og lignende, tegn for tegn (mellomrom teller).
    Text(String, Span),
}

impl Node {
    fn span(&self) -> Span {
        match self {
            Node::Char(_, s) | Node::Cmd(_, s) | Node::Group(_, s) | Node::Text(_, s) => *s,
        }
    }
}

/// Kommandoer der argumentet er tekst, ikke matte.
const TEXT_COMMANDS: &[&str] = &["text", "textrm", "textit", "textnormal", "mbox"];

/// Navn i matte-skrift: argumentet er et navn (`\mathrm{e}`, `\operatorname{Løs}`).
const NAME_COMMANDS: &[&str] =
    &["mathrm", "operatorname", "mathit", "mathsf", "mathbf", "mathnormal", "textup"];

/// Funksjoner MathLive skriver som kommando (`\sin`): de blir ordet.
const FUNCTION_WORDS: &[&str] = &[
    "sin", "cos", "tan", "cot", "sec", "csc", "arcsin", "arccos", "arctan", "sinh", "cosh", "tanh",
    "coth", "ln", "lg", "log", "exp", "min", "max", "gcd", "lcm",
];

fn unbalanced(span: Span) -> ParseError {
    ParseError::new(msg!("latex.unbalanced"), span)
}

fn incomplete(span: Span) -> ParseError {
    ParseError::new(msg!("latex.incomplete"), span)
}

/// Del LaTeX-teksten i biter, med `{…}` som grupper.
fn tokenize(src: &str) -> Result<Vec<Node>, ParseError> {
    let mut stack: Vec<(Vec<Node>, usize)> = vec![(Vec::new(), 0)];
    let mut chars = src.char_indices().peekable();
    while let Some((at, c)) = chars.next() {
        let end = at + c.len_utf8();
        let node = match c {
            '{' => {
                stack.push((Vec::new(), at));
                continue;
            }
            '}' => {
                // Den ytterste plassen er hele teksten, ikke en gruppe.
                if stack.len() < 2 {
                    return Err(unbalanced(Span::new(at, end)));
                }
                let Some((items, start)) = stack.pop() else {
                    return Err(unbalanced(Span::new(at, end)));
                };
                Node::Group(items, Span::new(start, end))
            }
            '\\' => {
                let mut name = String::new();
                let mut stop = end;
                while let Some(&(i, n)) = chars.peek() {
                    if !n.is_ascii_alphabetic() {
                        break;
                    }
                    name.push(n);
                    stop = i + n.len_utf8();
                    chars.next();
                }
                if name.is_empty() {
                    let Some((i, n)) = chars.next() else {
                        return Err(unknown("\\", Span::new(at, end)));
                    };
                    name.push(n);
                    stop = i + n.len_utf8();
                }
                if TEXT_COMMANDS.contains(&name.as_str()) {
                    // `\text{…}`: tegnene som de står, til den lukkende klammen.
                    while chars.peek().is_some_and(|(_, n)| n.is_whitespace()) {
                        chars.next();
                    }
                    let Some((open, '{')) = chars.next() else {
                        return Err(incomplete(Span::new(at, stop)));
                    };
                    let mut text = String::new();
                    let mut depth = 0usize;
                    let mut escaped = false;
                    let mut close = None;
                    for (i, n) in chars.by_ref() {
                        // `\{`, `\_` og de andre unnslupne tegnene er tegn i teksten, ikke klammer
                        // (`asText` i `latexBridge.ts` og `escape_text` skriver dem slik).
                        if escaped {
                            escaped = false;
                            text.push(n);
                            continue;
                        }
                        match n {
                            '\\' if chars_next_is_escapable(src, i) => {
                                escaped = true;
                                continue;
                            }
                            '{' => depth += 1,
                            '}' if depth == 0 => {
                                close = Some(i + 1);
                                break;
                            }
                            '}' => depth -= 1,
                            _ => {}
                        }
                        text.push(n);
                    }
                    let Some(close) = close else {
                        return Err(unbalanced(Span::new(open, src.len())));
                    };
                    let text = text
                        .replace(r"\textbackslash{}", "\\")
                        .replace(r"\textasciicircum{}", "^")
                        .replace(r"\textasciitilde{}", "~");
                    Node::Text(text, Span::new(at, close))
                } else {
                    Node::Cmd(name, Span::new(at, stop))
                }
            }
            '~' => Node::Cmd(" ".into(), Span::new(at, end)),
            c if c.is_whitespace() => continue,
            c => Node::Char(c, Span::new(at, end)),
        };
        if let Some((items, _)) = stack.last_mut() {
            items.push(node);
        }
    }
    match stack.pop() {
        Some((items, _)) if stack.is_empty() => Ok(items),
        Some((_, start)) => Err(unbalanced(Span::new(start, src.len()))),
        None => Ok(Vec::new()),
    }
}

fn unknown(name: &str, span: Span) -> ParseError {
    ParseError::new(msg!("latex.unknownCommand", name = name), span)
}

/// Teksten som bygges opp.
#[derive(Default)]
struct Out {
    text: String,
    /// Det siste var et ord fra en kommando (`sin`, `e`): en bokstav eller et siffer rett etter
    /// skal ikke limes til ordet.
    after_word: bool,
    /// Det siste var en boks (eksponent, brøk, rot). Et tall rett etter står ved siden av boksen,
    /// altså ganget med den: `x^23` er x²·3. Dagens leser godtar ikke `x^(2)3`.
    after_box: bool,
}

impl Out {
    fn push(&mut self, s: &str) {
        if self.after_box && s.starts_with(|c: char| c.is_ascii_digit() || c == '.') {
            self.text.push('·');
        }
        self.after_box = false;
        if self.after_word && s.starts_with(|c: char| c.is_alphanumeric() || c == '_') {
            self.text.push(' ');
        }
        self.after_word = false;
        self.text.push_str(s);
    }

    fn push_char(&mut self, c: char) {
        self.push(c.encode_utf8(&mut [0; 4]));
    }

    /// Et helt ord, skilt fra bokstaver og sifre på begge sider.
    fn word(&mut self, w: &str) {
        if self.text.ends_with(|c: char| c.is_alphanumeric() || c == '_' || c == '\'') {
            self.text.push(' ');
        }
        self.after_word = false;
        self.after_box = false;
        self.text.push_str(w);
        self.after_word = true;
    }

    fn space(&mut self) {
        if !self.text.is_empty() && !self.text.ends_with(' ') {
            self.text.push(' ');
        }
        self.after_word = false;
        self.after_box = false;
    }

    /// Skriv en boks; se [`Out::after_box`].
    fn boxed(&mut self, s: &str) {
        self.push(s);
        self.after_box = true;
    }

    /// Det siste tegnet som ikke er mellomrom, og tegnet foran det.
    fn last_two(&self) -> (Option<char>, Option<char>) {
        let mut rev = self.text.trim_end().chars().rev();
        let last = rev.next();
        let before = rev.find(|c| !c.is_whitespace());
        (last, before)
    }
}

/// Tegn som skiller ledd: en brøk ved siden av dem trenger ingen parentes rundt seg.
const LOOSE: &str = "+=<>,;([{⟨≤≥≠≈:∧∨¬∈|";

/// Kan brøken som kommer nå, skrives `a/b` uten parentes rundt? Venstre side.
fn loose_left(out: &Out) -> bool {
    match out.last_two() {
        (None, _) => true,
        // Et binært minus (`a - b/c`) skiller ledd; et fortegn (`-b/c`) gjør ikke det.
        (Some('-'), before) => before.is_some_and(|b| !LOOSE.contains(b) && b != '-'),
        (Some(c), _) => LOOSE.contains(c),
    }
}

/// Høyre side: det som kommer etter brøken.
fn loose_right(next: Option<&Node>) -> bool {
    match next {
        None => true,
        Some(Node::Char(c, _)) => "+-=<>,;)]:|/*·".contains(*c),
        Some(Node::Cmd(name, _)) => matches!(
            name.as_str(),
            "cdot"
                | "le"
                | "leq"
                | "ge"
                | "geq"
                | "ne"
                | "neq"
                | "approx"
                | "thickapprox"
                | "right"
                | "rbrace"
                | "}"
                | "rangle"
                | "rbrack"
                | "land"
                | "lor"
                | "wedge"
                | "vee"
                | "coloneq"
                | "coloneqq"
                | "colon"
                | "in"
                | "lt"
                | "gt"
                | "div"
        ),
        _ => false,
    }
}

/// Et ledd som kan stå uten parentes som teller, nevner, eksponent eller radikand: et tall eller
/// én bokstav.
fn simple(text: &str) -> bool {
    let mut chars = text.chars();
    let one_letter = matches!((chars.next(), chars.next()), (Some(c), None) if c.is_alphabetic());
    one_letter
        || (!text.is_empty()
            && text.starts_with(|c: char| c.is_ascii_digit())
            && text.chars().all(|c| c.is_ascii_digit() || c == '.'))
}

/// Begynner det som kommer, med noe som ville blitt limt til et tall eller et navn foran?
fn glues(next: Option<&Node>) -> bool {
    match next {
        Some(Node::Char(c, _)) => c.is_alphanumeric() || *c == '.' || *c == '_',
        Some(Node::Group(items, _)) => glues(items.first()),
        _ => false,
    }
}

/// Begynner det som kommer, med et siffer eller et desimalpunktum (`3^14`, `2^0.5`)?
fn starts_with_number(next: Option<&Node>) -> bool {
    match next {
        Some(Node::Char(c, _)) => c.is_ascii_digit() || *c == '.',
        Some(Node::Group(items, _)) => starts_with_number(items.first()),
        _ => false,
    }
}

/// Parentesene i en gruppe må gå opp i gruppen: `x^{x)}` er en feil, ikke `x^x)`.
fn check_balanced(text: &str, span: Span) -> Result<(), ParseError> {
    let mut depth = 0i32;
    let mut quoted = false;
    for c in text.chars() {
        if c == '"' {
            quoted = !quoted;
        }
        if quoted {
            continue;
        }
        match c {
            '(' | '[' | '{' | '⟨' => depth += 1,
            ')' | ']' | '}' | '⟩' => depth -= 1,
            _ => {}
        }
        if depth < 0 {
            return Err(unbalanced(span));
        }
    }
    if depth == 0 { Ok(()) } else { Err(unbalanced(span)) }
}

/// Teksten til et argument (`{…}` eller én bit), med parentesene sjekket.
fn argument(node: Option<&Node>, owner: Span) -> Result<String, ParseError> {
    let node = node.ok_or_else(|| incomplete(owner))?;
    let mut out = Out::default();
    match node {
        Node::Group(items, _) => sequence(items, &mut out)?,
        other => sequence(std::slice::from_ref(other), &mut out)?,
    }
    let text = out.text.trim().to_owned();
    if text.is_empty() {
        return Err(incomplete(node.span()));
    }
    check_balanced(&text, node.span())?;
    Ok(text)
}

fn parenthesized(text: &str) -> String {
    if simple(text) { text.to_owned() } else { format!("({text})") }
}

/// `\prime` (en eller flere) først i en eksponent: derivert. Gir også resten av eksponenten, for
/// MathLive skriver `f'^2` som `f^{\prime2}`.
fn primes(node: &Node) -> Option<(usize, &[Node])> {
    let is_prime = |n: &Node| matches!(n, Node::Cmd(name, _) if name == "prime");
    match node {
        Node::Group(items, _) => {
            let count = items.iter().take_while(|n| is_prime(n)).count();
            (count > 0).then(|| (count, &items[count..]))
        }
        n if is_prime(n) => Some((1, &[])),
        _ => None,
    }
}

/// Oversett bitene i rekkefølge.
fn sequence(nodes: &[Node], out: &mut Out) -> Result<(), ParseError> {
    let mut i = 0;
    while i < nodes.len() {
        i = item(nodes, i, out)?;
    }
    Ok(())
}

/// Neste bit som ikke bare er luft.
fn next_meaningful(nodes: &[Node], from: usize) -> Option<&Node> {
    nodes[from.min(nodes.len())..]
        .iter()
        .find(|n| !matches!(n, Node::Cmd(name, _) if is_space(name)))
}

fn is_space(name: &str) -> bool {
    matches!(
        name,
        "," | ";"
            | ":"
            | " "
            | "!"
            | "quad"
            | "qquad"
            | "enspace"
            | "thinspace"
            | "medspace"
            | "thickspace"
            | "negthinspace"
    )
}

/// Tegnet en enkel kommando står for.
fn symbol(name: &str) -> Option<&'static str> {
    Some(match name {
        "{" | "lbrace" => "{",
        "}" | "rbrace" => "}",
        "lbrack" => "[",
        "rbrack" => "]",
        "lparen" => "(",
        "rparen" => ")",
        "langle" => "⟨",
        "rangle" => "⟩",
        "$" => "$",
        "%" => "%",
        "_" => "_",
        "cdot" | "cdotp" | "ast" => "·",
        "times" => "×",
        "div" => "÷",
        "le" | "leq" | "leqslant" => "≤",
        "ge" | "geq" | "geqslant" => "≥",
        "ne" | "neq" => "≠",
        "lt" => "<",
        "gt" => ">",
        "approx" | "thickapprox" => "≈",
        "coloneq" | "coloneqq" => ":=",
        "colon" => ":",
        "in" => "∈",
        "land" | "wedge" => "∧",
        "lor" | "vee" => "∨",
        "lnot" | "neg" => "¬",
        "infty" => "∞",
        "pi" => "π",
        "degree" | "circ" => "°",
        "prime" => "'",
        "vert" | "lvert" | "rvert" | "mid" => "|",
        "surd" => "√",
        _ => return None,
    })
}

fn greek(name: &str) -> Option<char> {
    match name {
        "varphi" => Some('φ'),
        "varepsilon" => Some('ε'),
        "vartheta" => Some('θ'),
        "varrho" => Some('ρ'),
        "varsigma" => Some('σ'),
        _ => builtins::greek_by_name(name),
    }
}

/// Skilletegnet etter `\left` eller `\right`.
fn delimiter(node: Option<&Node>, owner: Span) -> Result<&'static str, ParseError> {
    match node {
        Some(Node::Char(c, span)) => Ok(match c {
            '(' => "(",
            ')' => ")",
            '[' => "[",
            ']' => "]",
            '|' => "|",
            '.' => "",
            _ => return Err(unknown(&c.to_string(), *span)),
        }),
        Some(Node::Cmd(name, span)) => match name.as_str() {
            "{" | "lbrace" => Ok("{"),
            "}" | "rbrace" => Ok("}"),
            "langle" => Ok("⟨"),
            "rangle" => Ok("⟩"),
            "vert" | "lvert" | "rvert" | "|" => Ok("|"),
            "lbrack" => Ok("["),
            "rbrack" => Ok("]"),
            _ => Err(unknown(&format!("\\{name}"), *span)),
        },
        _ => Err(incomplete(owner)),
    }
}

/// Oversett biten på plass `i`, og gi plassen etter det som ble brukt.
fn item(nodes: &[Node], i: usize, out: &mut Out) -> Result<usize, ParseError> {
    let node = &nodes[i];
    let span = node.span();
    match node {
        Node::Char(c @ ('^' | '_'), _) => {
            let arg = nodes.get(i + 1);
            if *c == '^'
                && let Some((n, power)) = arg.and_then(primes)
            {
                out.push(&"'".repeat(n));
                if !power.is_empty() {
                    let power = Node::Group(power.to_vec(), span);
                    item(&[Node::Char('^', span), power], 0, out)?;
                }
                return Ok(i + 2);
            }
            let next = nodes.get(i + 2);
            // MathLive skriver en eksponent på ett siffer uten klammer: `3^14` er 3^1 fulgt av 4.
            // Feltet tar et siffer rett etter hoppet ut av eksponenten inn igjen (D101, #60), så her
            // har eleven gått ut av eksponenten med pil eller klikk først, eller limt inn LaTeX.
            // Hva eleven mente, gjettes ikke.
            if *c == '^'
                && let Some(Node::Char(d, _)) = arg
                && d.is_ascii_digit()
                && starts_with_number(next)
            {
                return Err(ParseError::new(msg!("latex.exponentDigit"), span));
            }
            let text = argument(arg, span)?;
            let plain = text.chars().all(char::is_alphanumeric);
            out.push_char(*c);
            if *c == '_' {
                if plain
                    && (text.len() == 1 || text.chars().all(|c| c.is_ascii_digit()))
                    && !glues(next)
                {
                    out.boxed(&text);
                } else {
                    out.boxed(&format!("{{{text}}}"));
                }
            } else if simple(&text) && !glues(next) {
                out.boxed(&text);
            } else {
                out.boxed(&format!("({text})"));
            }
            Ok(i + 2)
        }
        Node::Char(c, _) => {
            out.push_char(*c);
            Ok(i + 1)
        }
        Node::Group(items, _) => {
            sequence(items, out)?;
            Ok(i + 1)
        }
        Node::Text(text, _) => {
            let text = text.trim();
            if !text.is_empty() && text.chars().all(|c| c.is_alphanumeric() || c == '_') {
                out.word(text);
            } else {
                out.push(text);
            }
            Ok(i + 1)
        }
        Node::Cmd(name, _) => command(nodes, i, name, span, out),
    }
}

fn command(
    nodes: &[Node],
    i: usize,
    name: &str,
    span: Span,
    out: &mut Out,
) -> Result<usize, ParseError> {
    if is_space(name) {
        if name != "!" && name != "negthinspace" {
            out.space();
        }
        return Ok(i + 1);
    }
    if let Some(s) = symbol(name) {
        out.push(s);
        return Ok(i + 1);
    }
    if let Some(g) = greek(name) {
        out.push_char(g);
        return Ok(i + 1);
    }
    if FUNCTION_WORDS.contains(&name) {
        out.word(name);
        return Ok(i + 1);
    }
    match name {
        "exponentialE" => out.word("e"),
        "imaginaryI" => out.word("i"),
        "displaystyle" | "textstyle" | "limits" | "nolimits" => {}
        "placeholder" => return Err(incomplete(span)),
        "frac" | "dfrac" | "tfrac" | "cfrac" => {
            let num = argument(nodes.get(i + 1), span)?;
            let den = argument(nodes.get(i + 2), span)?;
            let next = next_meaningful(nodes, i + 3);
            let fraction = format!("{}/{}", parenthesized(&num), parenthesized(&den));
            if loose_left(out) && loose_right(next) {
                out.boxed(&fraction);
            } else {
                // Etter et navn ville `(` gjort navnet til et kall: `f\frac12` er f·½.
                let after_name =
                    out.last_two().0.is_some_and(|c| c.is_alphabetic() || c == '_' || c == '\'');
                out.boxed(&format!("{}({fraction})", if after_name { "·" } else { "" }));
            }
            return Ok(i + 3);
        }
        "sqrt" => {
            // `\sqrt[n]{x}`: indeksen står i hakeparenteser rett etter.
            if let Some(Node::Char('[', open)) = nodes.get(i + 1) {
                let close = nodes[i + 2..]
                    .iter()
                    .position(|n| matches!(n, Node::Char(']', _)))
                    .map(|p| i + 2 + p)
                    .ok_or_else(|| unbalanced(*open))?;
                let mut index = Out::default();
                sequence(&nodes[i + 2..close], &mut index)?;
                let index = index.text.trim().to_owned();
                if index.is_empty() {
                    return Err(incomplete(*open));
                }
                check_balanced(&index, *open)?;
                let radicand = argument(nodes.get(close + 1), span)?;
                out.word("nroot");
                out.boxed(&format!("({radicand}, {index})"));
                return Ok(close + 2);
            }
            let radicand = argument(nodes.get(i + 1), span)?;
            out.word("sqrt");
            out.boxed(&format!("({radicand})"));
            return Ok(i + 2);
        }
        "left" | "right" | "bigl" | "bigr" | "Bigl" | "Bigr" => {
            let d = delimiter(nodes.get(i + 1), span)?;
            out.push(d);
            return Ok(i + 2);
        }
        n if NAME_COMMANDS.contains(&n) => {
            let text = argument(nodes.get(i + 1), span)?;
            if text.chars().all(|c| c.is_alphanumeric() || c == '_' || c == '\'') {
                out.word(&text);
            } else {
                out.push(&text);
            }
            return Ok(i + 2);
        }
        _ => return Err(unknown(&format!("\\{name}"), span)),
    }
    Ok(i + 1)
}

/// LaTeX fra matte-feltet som tekst i dagens syntaks.
pub fn latex_to_input(latex: &str) -> Result<String, ParseError> {
    let nodes = tokenize(latex)?;
    let mut out = Out::default();
    sequence(&nodes, &mut out)?;
    Ok(out.text.trim().to_owned())
}

/// Står det et unnsluppet tegn (`\{`, `\}`, `\$`, `\&`, `\#`, `\%`, `\_`) etter `\` på `at`?
fn chars_next_is_escapable(src: &str, at: usize) -> bool {
    src[at + 1..].starts_with(['{', '}', '$', '&', '#', '%', '_'])
}
