//! Klikk på svar (D342): hvilke deler av et svar som er en verdi eleven kan sette inn, og hva hver
//! del setter inn. Motoren eier svaret; grensesnittet viser bare flatene.
//!
//! Svaret deles slik det vises, i tekst- og LaTeX-formen side om side, ved tegnene motoren selv
//! setter mellom delene (` ∨ `, `, `, ` = `, ` ≈ `). Det som settes inn er altså tallene som
//! vises, også de avrundede. Flater per svartype (agentens forslag i D342):
//! - løsninger skrevet med ∨ hver for seg, og hver verdi i et likningssett;
//! - høyresiden av funksjoner, linjer og navn med en verdi (`f(x) = …`, `f: y = …`, `a = …`);
//! - hvert element i en liste;
//! - punkt og matrise som helhet: de deles ikke;
//! - betingelsen («gjelder når …», `(k ∈ ℤ)`) er aldri en flate; i et svar med flere tilfeller
//!   er løsningen i hvert tilfelle en flate, og betingelsen ved siden av står som tekst;
//! - høyresiden av likningen til et navngitt objekt (`f: x + y = 3`), uansett venstreside
//!   ([`equation_parts`], objekttypen avgjør).
//!
//! En del blir bare en flate når motoren leser teksten igjen. Uten minst én flate som er noe annet
//! enn hele svaret, får linjen ingen deler.

use crate::{AnswerPart, AnswerPick, PickKind, ValueDto};

/// Tegnet mellom løsninger, i tekst og LaTeX.
const OR: (&str, &str) = (" ∨ ", r" \lor ");
/// Tegnet mellom verdier og listeelementer.
const COMMA: (&str, &str) = (", ", ", ");
/// Likhetstegnene mellom et navn og verdien, eksakt og avrundet.
const BINDINGS: [(&str, &str); 2] = [(" = ", " = "), (" ≈ ", r" \approx ")];
/// Hvordan lister begynner og slutter i LaTeX.
const LIST_LATEX: [(&str, &str); 2] = [(r"\left\{", r"\right\}"), (r"\{", r"\}")];

/// Teksten et klikk utenfor flatene setter inn: hele svaret, når motoren kan lese det igjen.
/// Et avrundet svar (`x ≈ 2.645751311`) settes inn med `=` og de viste tallene, fordi `≈` ikke
/// er et tegn motoren leser.
pub(crate) fn whole(value: &ValueDto) -> Option<String> {
    let text = value.text.replace(BINDINGS[1].0, BINDINGS[0].0);
    readable(&text).then_some(text)
}

/// Delene av likningen til et navngitt objekt: `head` er navnet foran (`f: ` eller
/// `f\colon\ ` i LaTeX), og høyresiden er flaten, også når venstresiden er mer enn ett navn
/// (`f: x + y = 3`). `None` når verdien ikke er en likning med én høyreside etter `head`.
pub(crate) fn equation_parts(value: &ValueDto, head: &ValueDto) -> Option<Vec<AnswerPart>> {
    let text = value.text.strip_prefix(&head.text)?;
    let latex = value.latex.strip_prefix(&head.latex)?;
    let sides = split_both(text, latex, BINDINGS[0])?;
    let [(_, left_latex), (right, right_latex)] = sides[..] else { return None };
    let mut out = Parts::new(&value.text);
    out.glue(&head.latex);
    out.glue(left_latex);
    out.glue(BINDINGS[0].1);
    out.pick(right_latex, right, right, PickKind::Value);
    checked(&out, value).then_some(out.0)
}

/// Delene av svaret `value`. Tom når svaret ikke har noen flate utenom hele svaret.
pub(crate) fn parts(value: &ValueDto) -> Vec<AnswerPart> {
    let mut out = Parts::new(&value.text);
    let found = match cases(&value.text, &value.latex, &mut out) {
        Some(found) => found,
        None => line(&value.text, &value.latex, &mut out),
    };
    if found && checked(&out, value) { out.0 } else { Vec::new() }
}

/// Har delene minst én flate som ikke er hele svaret, og blir de satt sammen hele LaTeX-en?
fn checked(out: &Parts, value: &ValueDto) -> bool {
    let picks = out.0.iter().filter(|p| p.pick.is_some()).count();
    let joined: String = out.0.iter().map(|p| p.latex.as_str()).collect();
    picks > 0 && out.0.len() > 1 && joined == value.latex
}

/// Et svar med flere tilfeller (`{x = 1/a når a ≠ 0, {} når a = 0}`, vist som klamme): løsningen
/// i hvert tilfelle er en flate, og betingelsen står som tekst. `None` når svaret ikke er en
/// klamme.
fn cases(text: &str, latex: &str, out: &mut Parts<'_>) -> Option<bool> {
    const OPEN: &str = r"\begin{cases} ";
    const CLOSE: &str = r" \end{cases}";
    let body = latex.strip_prefix(OPEN)?.strip_suffix(CLOSE)?;
    let Some(inner) = text.strip_prefix('{').and_then(|t| t.strip_suffix('}')) else {
        return Some(false);
    };
    let (rows, items) = (split_top(body, r" \\ "), split_top(inner, COMMA.0));
    if rows.len() != items.len() {
        return Some(false);
    }
    out.glue(OPEN);
    for (i, (row, item)) in rows.into_iter().zip(items).enumerate() {
        let (Some((value_latex, condition)), Some((value, _))) =
            (row.split_once(" & "), item.split_once(" når "))
        else {
            return Some(false);
        };
        if i > 0 {
            out.glue(r" \\ ");
        }
        if !binding(value, value_latex, PickKind::Solution, value, out) {
            out.glue(value_latex);
        }
        out.glue(" & ");
        out.glue(condition);
    }
    out.glue(CLOSE);
    Some(true)
}

/// Kan teksten settes inn og leses av motoren? Minus skal være `-`, ikke `−`.
fn readable(text: &str) -> bool {
    !text.contains('−') && setika_expr::parse(text).is_ok()
}

/// Delene, og hele teksten flatene er biter av.
struct Parts<'a>(Vec<AnswerPart>, &'a str);

impl<'a> Parts<'a> {
    fn new(whole: &'a str) -> Self {
        Parts(Vec::new(), whole)
    }

    /// LaTeX mellom flatene.
    fn glue(&mut self, latex: &str) {
        if latex.is_empty() {
            return;
        }
        match self.0.last_mut() {
            Some(last) if last.pick.is_none() => last.latex.push_str(latex),
            _ => self.0.push(AnswerPart { latex: latex.to_string(), pick: None }),
        }
    }

    /// En flate, når teksten kan leses; ellers står LaTeX-en som tekst mellom flatene.
    fn pick(&mut self, latex: &str, text: &str, said: &str, kind: PickKind) {
        // Flaten er en bit av hele teksten; posisjonen er der biten står.
        let start = (text.as_ptr() as usize).checked_sub(self.1.as_ptr() as usize);
        let at = start.filter(|&s| self.1.get(s..s + text.len()) == Some(text));
        if let Some(at) = at
            && readable(text)
        {
            let at = u32::try_from(self.1[..at].encode_utf16().count()).unwrap_or(u32::MAX);
            let pick = AnswerPick { text: text.to_string(), said: said.to_string(), kind, at };
            self.0.push(AnswerPart { latex: latex.to_string(), pick: Some(pick) });
        } else {
            self.glue(latex);
        }
    }
}

/// `s` delt ved `sep` der den står utenfor alle parenteser.
pub(super) fn split_top<'a>(s: &'a str, sep: &str) -> Vec<&'a str> {
    let mut out = Vec::new();
    let (mut depth, mut start, mut i) = (0i32, 0, 0);
    let bytes = s.as_bytes();
    while i < s.len() {
        if depth == 0 && s.is_char_boundary(i) && s[i..].starts_with(sep) {
            out.push(&s[start..i]);
            i += sep.len();
            start = i;
            continue;
        }
        match bytes[i] {
            b'{' | b'(' | b'[' => depth += 1,
            b'}' | b')' | b']' => depth -= 1,
            _ => {}
        }
        i += 1;
    }
    out.push(&s[start..]);
    out
}

/// Samme oppdeling i tekst og LaTeX, eller `None` når de ikke deles likt.
fn split_both<'a>(
    text: &'a str,
    latex: &'a str,
    sep: (&str, &str),
) -> Option<Vec<(&'a str, &'a str)>> {
    let (t, l) = (split_top(text, sep.0), split_top(latex, sep.1));
    (t.len() == l.len()).then(|| t.into_iter().zip(l).collect())
}

/// Periodiske løsninger slutter med `(k ∈ ℤ)`: den står som tekst etter løsningene.
fn periodic<'a>(text: &'a str, latex: &'a str) -> (&'a str, &'a str, &'a str) {
    let tail = |t: &'a str, l: &'a str| {
        let at_t = t.rfind(" (")?;
        let at_l = l.rfind(r" \quad (")?;
        (t.ends_with("ℤ)") && l.ends_with(r"\mathbb{Z})"))
            .then(|| (&t[..at_t], &l[..at_l], &l[at_l..]))
    };
    tail(text, latex).unwrap_or((text, latex, ""))
}

/// Hele linjen: løsninger med ∨ mellom, et likningssett, et navn med en verdi eller en liste.
fn line(text: &str, latex: &str, out: &mut Parts<'_>) -> bool {
    let (text, latex, tail) = periodic(text, latex);
    let Some(groups) = split_both(text, latex, OR) else { return false };
    let many = groups.len() > 1;
    for (i, (t, l)) in groups.into_iter().enumerate() {
        if i > 0 {
            out.glue(OR.1);
        }
        if !group(t, l, many, out) {
            return false;
        }
    }
    out.glue(tail);
    true
}

/// Én løsning, ett likningssett eller hele svaret når det ikke står ∨ i det.
fn group(text: &str, latex: &str, many: bool, out: &mut Parts<'_>) -> bool {
    // Likningssett med flere løsninger står i parentes: `(x = 1, y = 2) ∨ (x = 2, y = 1)`.
    if many && let (Some(t), Some(l)) = (inner(text), inner(latex)) {
        out.glue("(");
        if !system(t, l, out) {
            return false;
        }
        out.glue(")");
        return true;
    }
    if split_top(text, COMMA.0).len() > 1 {
        return system(text, latex, out);
    }
    if many {
        return binding(text, latex, PickKind::Solution, text, out);
    }
    binding(text, latex, PickKind::Value, "", out) || list(text, latex, out)
}

fn inner(s: &str) -> Option<&str> {
    s.strip_prefix('(').and_then(|s| s.strip_suffix(')'))
}

/// Verdiene i et likningssett: `x = 2, y = 1`.
fn system(text: &str, latex: &str, out: &mut Parts<'_>) -> bool {
    let Some(items) = split_both(text, latex, COMMA) else { return false };
    for (i, (t, l)) in items.into_iter().enumerate() {
        if i > 0 {
            out.glue(COMMA.1);
        }
        if !binding(t, l, PickKind::Value, t, out) {
            return false;
        }
    }
    true
}

/// Et navn er et navn, en funksjon (`f(x)`) eller en navngitt linje (`f: y`).
fn is_head(text: &str) -> bool {
    let name = |s: &str| {
        let mut chars = s.chars();
        chars.next().is_some_and(char::is_alphabetic)
            && chars.all(|c| c.is_alphanumeric() || c == '_' || c == '\'')
    };
    let (main, line) = match text.split_once(": ") {
        Some((main, var)) => (main, Some(var)),
        None => (text, None),
    };
    let call = match main.split_once('(') {
        Some((f, args)) => {
            name(f) && args.strip_suffix(')').is_some_and(|a| !a.contains(['(', ')']))
        }
        None => name(main),
    };
    call && line.is_none_or(name)
}

/// `navn = verdi` eller `navn ≈ verdi`: verdien er flaten. `said` er det som leses for flaten;
/// tomt betyr verdien selv.
fn binding(text: &str, latex: &str, kind: PickKind, said: &str, out: &mut Parts<'_>) -> bool {
    for sep in BINDINGS {
        let Some(sides) = split_both(text, latex, sep) else { continue };
        let [(head, head_latex), (value, value_latex)] = sides[..] else { continue };
        if !is_head(head) {
            continue;
        }
        out.glue(head_latex);
        out.glue(sep.1);
        // En navngitt liste (`liste1 = {1, 2}`) får en flate per element.
        if kind == PickKind::Value && said.is_empty() && list(value, value_latex, out) {
            return true;
        }
        out.pick(value_latex, value, if said.is_empty() { value } else { said }, kind);
        return true;
    }
    false
}

/// En liste med en flate per element. En matrise (liste av lister) er én verdi og deles ikke.
fn list(text: &str, latex: &str, out: &mut Parts<'_>) -> bool {
    let Some(inner) = text.strip_prefix('{').and_then(|t| t.strip_suffix('}')) else {
        return false;
    };
    let Some((open, close, inner_latex)) = LIST_LATEX.iter().find_map(|(open, close)| {
        let body = latex.strip_prefix(open)?.strip_suffix(close)?;
        Some((*open, *close, body))
    }) else {
        return false;
    };
    let Some(items) = split_both(inner, inner_latex, COMMA) else { return false };
    if inner.trim().is_empty() || items.iter().any(|(t, _)| t.starts_with('{')) {
        return false;
    }
    // Løsninger skrevet som liste (`{x = -sqrt(a), x = sqrt(a)}` med betingelsen under).
    let solutions = items.iter().all(|(t, _)| split_top(t, " = ").len() == 2);
    out.glue(open);
    for (i, (t, l)) in items.into_iter().enumerate() {
        if i > 0 {
            out.glue(COMMA.1);
        }
        if !(solutions && binding(t, l, PickKind::Solution, t, out)) {
            out.pick(l, t, t, PickKind::Element);
        }
    }
    out.glue(close);
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn split_ignores_separators_inside_brackets() {
        assert_eq!(split_top("{1, 2}, (3, 4), 5", ", "), ["{1, 2}", "(3, 4)", "5"]);
        assert_eq!(split_top(r"\frac{a, b}{c}", ", "), [r"\frac{a, b}{c}"]);
    }

    #[test]
    fn head_is_a_name_function_or_named_line() {
        for head in ["x", "a_1", "f(x)", "f'(x)", "f: y", "liste1", "A"] {
            assert!(is_head(head), "{head}");
        }
        for head in ["x^2 + y^2", "2*x", "f(g(x))", ""] {
            assert!(!is_head(head), "{head}");
        }
    }
}
