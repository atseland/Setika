//! Fra tekst til uttrykk for én rad (`parse_row`) og tilbake til LaTeX for mattefeltet (`edit_latex`).
//! Eier ikke avgjørelsen definisjon eller likning (`reading`).

use super::locals::Locals;
use super::reading::interpret;
use super::references::{PLACEHOLDER, placeholders};
use super::row::{Row, RowError};
use crate::InterpretationDto;
use skolecas_expr::Message;
use skolecas_expr::TopEquality;
use skolecas_expr::msg;
use skolecas_expr::to_latex;
use skolecas_expr::{Expr, Param, ParseContext, ParseError, Span, parse_with};
use skolecas_geo::Construction;
use std::borrow::Cow;

/// Tolk rad `row` (fra 1). Bare tidligere rader kan refereres.
pub(crate) fn parse_row(
    saved: &Row,
    row: usize,
    c: &Construction,
    locals: &Locals,
) -> Result<(Expr, Vec<usize>), RowError> {
    parse_row_read(saved, row, c, locals).map(|(expr, refs, _)| (expr, refs))
}

/// Celleområdet som `:` på byte `at` hører til, skrevet som regnearket gjør det (`A2:B5`).
fn cell_range_at(text: &str, at: usize) -> Option<String> {
    if !text.get(at..)?.starts_with(':') {
        return None;
    }
    // En celle er bokstaver etterfulgt av tall (`A2`, `AB10`).
    let is_cell = |word: &str| {
        let letters = word.chars().take_while(char::is_ascii_alphabetic).count();
        letters > 0 && letters < word.len() && word[letters..].chars().all(|c| c.is_ascii_digit())
    };
    let start = text[..at].trim_end_matches(|c: char| c.is_ascii_alphanumeric()).len();
    let first = &text[start..at];
    let rest = &text[at + 1..];
    let end = rest.find(|c: char| !c.is_ascii_alphanumeric()).unwrap_or(rest.len());
    let second = &rest[..end];
    (is_cell(first) && is_cell(second)).then(|| format!("{first}:{second}"))
}

/// Plassholderne for `$n` i en melding skrevet tilbake som `$n`, så eksempelet i
/// `Bytt(Zref_1, a = 4)` blir `Bytt($1; a = 4)` (runde 2: L2-C-8).
fn refs_written_back(message: &mut Message, refs: &[usize]) {
    fn param(p: &mut Param, refs: &[usize]) {
        match p {
            Param::Text(text) => {
                let mut sorted = refs.to_vec();
                // Høyeste nummer først, så `Zref_1` ikke treffer begynnelsen av `Zref_12`.
                sorted.sort_unstable_by(|a, b| b.cmp(a));
                for n in sorted {
                    *text = text.replace(&format!("{PLACEHOLDER}_{n}"), &format!("${n}"));
                }
            }
            Param::Message(inner) => refs_written_back(inner, refs),
            Param::List(items) => items.iter_mut().for_each(|i| param(i, refs)),
        }
    }
    message.params.values_mut().for_each(|p| param(p, refs));
}

/// Som [`parse_row`], med hva eleven kan velge når raden både kan være definisjon og likning.
pub(super) fn parse_row_read(
    saved: &Row,
    row: usize,
    c: &Construction,
    locals: &Locals,
) -> Result<(Expr, Vec<usize>, Option<InterpretationDto>), RowError> {
    let text = saved.input.as_str();
    let (source, refs) = placeholders(text);
    for &n in &refs {
        if n == 0 || n >= row {
            let name = format!("${n}");
            return Err(RowError::whole(text, msg!("unknownRow", name = name)));
        }
    }
    // Konstruksjonens navn og radenes står i `locals`; bare plassholderne for `$n` kommer til.
    let with_refs;
    let ctx = if refs.is_empty() {
        &locals.context
    } else {
        let mut ctx = locals.context.clone();
        for &n in &refs {
            ctx.define_variable(format!("{PLACEHOLDER}_{n}"));
        }
        with_refs = ctx;
        &with_refs
    };
    let expr = parse_with(&source, ctx).map_err(|ParseError { message, span }| {
        // `a) Løs likningen`: merket må stå alene (L1-C-04). Den vanlige meldingen («) har ingen
        // tilhørende start») er riktig, men sier ikke hva læreren skal skrive i stedet.
        if let Some(letter) = crate::assignments::subtasks::marker_with_text(text) {
            return RowError::whole(text, msg!("markerWithText", letter = letter));
        }
        // `RegEksp(A2:B5)`: CAS-radene leser ikke regnearkets celler (E38 (8)).
        if refs.is_empty()
            && message.is("parse.expected")
            && let Some(range) = cell_range_at(text, span.start)
        {
            return RowError::whole(text, msg!("cellRange", range = range));
        }
        // Posisjonene gjelder den omskrevne teksten når raden har referanser.
        let span = if refs.is_empty() { span } else { Span::new(0, text.len()) };
        let mut message = message;
        refs_written_back(&mut message, &refs);
        RowError { error: message, span }
    })?;
    // Navnene på gliderne en rad eier (`a_r1`) er ikke eleven sine å skrive (G1): ukjent navn.
    if let Some(hidden) = hidden_slider_name(&expr, c) {
        return Err(RowError::whole(text, msg!("unknownName", name = hidden)));
    }
    let expr = parameter_line(&expr, c, locals).unwrap_or(expr);
    let (expr, choice) = interpret(saved, expr, c, locals);
    Ok((expr, refs, choice))
}

/// `l: (1, -2, 3) + t*[2, 0, 1]` i rommet er linjen gjennom punktet med retningen, så den lages
/// som `Linje((1, -2, 3), [2, 0, 1])` og kan tegnes og brukes i skjæring, avstand og vinkel.
/// Uten navn (`(1, -2, 3) + t*[2, 0, 1]`) blir raden linjen alene, og linjen får et automatisk
/// navn som alle andre rader uten navn som viser noe (`cas/names.rs`).
/// Punktet og retningen kan også være navn på et punkt og en vektor i rommet. `None` for alt
/// annet: en funksjon `r(t) := …` av parameteren, en parameter som er definert fra før, og et
/// punkt pluss en vektor uten parameter, som er et punkt.
fn parameter_line(expr: &Expr, c: &Construction, locals: &Locals) -> Option<Expr> {
    use skolecas_expr::BinaryOp;
    use skolecas_expr::commands::{Op, SpaceOp, norwegian};
    use skolecas_geo::{Dimension, ObjectKind};
    if c.dimension() != Dimension::Space {
        return None;
    }
    let (name, value) = match expr {
        Expr::Assign { name, params: None, pieces } => match pieces.as_slice() {
            [piece] if piece.condition.is_none() => (Some(name), &piece.value),
            _ => return None,
        },
        Expr::Assign { .. } => return None,
        other => (None, other),
    };
    let object_of = |e: &Expr, kind: ObjectKind| matches!(e, Expr::Symbol(s) if c.find(s).and_then(|id| c.get(id)).is_some_and(|o| o.kind == kind));
    let point =
        |e: &Expr| matches!(e, Expr::Tuple(v) if v.len() == 3) || object_of(e, ObjectKind::Point3);
    let vector = |e: &Expr| {
        e.vector_items().is_some_and(|i| i.len() == 3) || object_of(e, ObjectKind::Vector3)
    };
    let Expr::Binary { op: BinaryOp::Add, lhs, rhs } = value else { return None };
    let (base, step) = if point(lhs) { (&**lhs, &**rhs) } else { (&**rhs, &**lhs) };
    if !point(base) {
        return None;
    }
    // `t*[v]` eller `[v]*t`.
    let Expr::Binary { op: BinaryOp::Mul, lhs: a, rhs: b } = step else { return None };
    let (parameter, direction) = match (&**a, &**b) {
        (Expr::Symbol(t), v) | (v, Expr::Symbol(t)) if vector(v) => (t, v),
        _ => return None,
    };
    if c.find(parameter).is_some()
        || locals.context.is_variable(parameter)
        || locals.context.is_function(parameter)
        || base.mentions(parameter)
        || direction.mentions(parameter)
    {
        return None;
    }
    let line =
        Expr::call(norwegian(Op::Space(SpaceOp::Line)), vec![base.clone(), direction.clone()]);
    Some(match name {
        Some(name) => Expr::assign(name.clone(), None, line),
        None => line,
    })
}

/// Et navn i uttrykket som er en skjult glider en rad eier, om det finnes.
fn hidden_slider_name(expr: &Expr, c: &Construction) -> Option<String> {
    let names = expr.free_symbols();
    // Billig sjekk først: de skjulte navnene har alltid `_r`.
    if !names.iter().any(|n| n.contains("_r")) {
        return None;
    }
    let display = super::Display::of(c);
    names.into_iter().find(|n| display.hides(n))
}

/// `text` klar til tolking slik en CAS-rad leses: `$n` byttet med plassholderen `Zref_n`, og navnene
/// i `context` med plassholderne som variabler.
fn with_placeholders<'a>(
    text: &str,
    context: &'a ParseContext,
) -> (String, Vec<usize>, Cow<'a, ParseContext>) {
    let (source, refs) = placeholders(text);
    // Ingen plassholdere betyr at vi kan låne hele navnelista uendret.
    let mut ctx = Cow::Borrowed(context);
    for &n in &refs {
        ctx.to_mut().define_variable(format!("{PLACEHOLDER}_{n}"));
    }
    (source, refs, ctx)
}

/// Teksten tolket slik en CAS-rad leses, med plassholdernavnet og radnummeret for hver `$n`.
pub(crate) fn parse_input(
    text: &str,
    context: &ParseContext,
) -> Option<(Expr, Vec<(String, usize)>)> {
    let (source, refs, ctx) = with_placeholders(text, context);
    let expr = parse_with(&source, &ctx).ok()?;
    Some((expr, refs.into_iter().map(|n| (format!("{PLACEHOLDER}_{n}"), n)).collect()))
}

/// Teksten som LaTeX matte-feltet kan redigere (`CasRowDto::input_latex`), lest slik raden leses:
/// med navnene i `context` og `$n` som et eget tegn (`\$1`). `None` når teksten ikke kan leses,
/// eller når LaTeX-en ikke gir det samme uttrykket tilbake.
pub(crate) fn edit_latex(text: &str, context: &ParseContext) -> Option<String> {
    let (source, refs, ctx) = with_placeholders(text, context);
    let expr = parse_with(&source, &ctx).ok()?;
    // Høyeste nummer først er ikke nødvendig: plassholderen står i klammer (`Zref_{1}`).
    let marks: Vec<(String, String)> = refs
        .iter()
        .map(|n| {
            let symbol = Expr::symbol(format!("{PLACEHOLDER}_{n}"));
            (skolecas_expr::to_input_latex(&symbol, "", false), format!(r"\${n}"))
        })
        .collect();
    skolecas_expr::editable_latex(&expr, &source, |mut latex| {
        for (shown, mark) in &marks {
            latex = latex.replace(shown.as_str(), mark);
        }
        let back = skolecas_expr::latex_to_input(&latex).ok()?;
        let (back, _) = placeholders(&back);
        (parse_with(&back, &ctx).ok()? == expr).then_some(latex)
    })
}

pub(super) fn input_latex(text: &str, expr: &Expr, refs: &[usize]) -> String {
    let mut latex = match skolecas_expr::sequence::parts(expr) {
        // `a(n) := Følge(formel, a(1) = 2; n >= 3)`, ikke formelen i krøllparenteser.
        Some(p) => {
            let head = to_latex(&Expr::call(p.name, vec![Expr::symbol(p.param)]));
            let all = std::iter::once(p.formula).chain(p.starts);
            let all: Vec<String> = all.map(to_latex).collect();
            format!("{head} = {}", all.join(r",\; "))
        }
        // `a == 3` står med ≟ (likhetstegn med spørsmålstegn over), slik `:=` står som ≔. Tegnet
        // skrives som ett tegn: KaTeX gir ugyldig MathML for `\overset{?}{=}`, og
        // WKWebView tegner det som «=?» på en linje (sett i den ekte appen).
        None => match (expr, skolecas_expr::top_level_equality(text)) {
            (Expr::Equation { lhs, rhs }, Some(TopEquality::Double(_))) if !text.contains(":=") => {
                format!("{} ≟ {}", to_latex(lhs), to_latex(rhs))
            }
            _ => to_latex(expr),
        },
    };
    // Høyeste nummer først, så `1` ikke treffer begynnelsen av `12`.
    let mut sorted = refs.to_vec();
    sorted.sort_unstable_by(|a, b| b.cmp(a));
    sorted.dedup();
    for n in sorted {
        let shown = to_latex(&Expr::symbol(format!("{PLACEHOLDER}_{n}")));
        latex = latex.replace(&shown, &format!(r"\$ {n}"));
    }
    let start = skolecas_expr::sequence::start_value(expr).is_some();
    if text.contains(":=") && (matches!(expr, Expr::Assign { .. }) || start) {
        latex = latex.replacen(" = ", r" \coloneqq ", 1);
    }
    latex
}
