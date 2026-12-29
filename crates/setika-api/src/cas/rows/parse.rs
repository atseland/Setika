//! Fra tekst til uttrykk for én rad (`parse_row`) og tilbake til LaTeX for mattefeltet (`edit_latex`).
//! Eier ikke avgjørelsen definisjon eller likning (`reading`).

use super::locals::Locals;
use super::reading::interpret;
use super::references::{PLACEHOLDER, placeholders, written_position};
use super::row::{Row, RowError};
use crate::InterpretationDto;
use setika_expr::Message;
use setika_expr::TopEquality;
use setika_expr::msg;
use setika_expr::to_latex;
use setika_expr::{Expr, Param, ParseContext, ParseError, Span, parse_with};
use setika_geo::{Construction, ObjectKind};
use std::borrow::Cow;

/// Tolk rad `row` (fra 1). Bare tidligere rader kan refereres.
pub(crate) fn parse_row(
    saved: &Row,
    row: usize,
    c: &Construction,
    locals: &Locals,
) -> Result<(Expr, Vec<usize>), RowError> {
    parse_row_read(saved, row, c, locals).map(|read| (read.expr, read.refs))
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
/// En rad slik motoren leser den.
pub(super) struct Read {
    /// Uttrykket som regnes.
    pub expr: Expr,
    /// Radene `$n` viser til.
    pub refs: Vec<usize>,
    /// Hvordan en tvetydig rad er lest.
    pub choice: Option<InterpretationDto>,
    /// Raden slik eleven skrev den, når den er skrevet om før regningen: en parameterlinje
    /// (`l: (1, 0, 0) + t*[1, a, 0]`) regnes som `Linje(…)`, men vises som skrevet (E98).
    pub written: Option<Expr>,
}

pub(super) fn parse_row_read(
    saved: &Row,
    row: usize,
    c: &Construction,
    locals: &Locals,
) -> Result<Read, RowError> {
    let text = saved.input.as_str();
    if let Some(name) = super::references::gone(text) {
        let shown = super::references::written(text);
        return Err(RowError::whole(&shown, msg!("cas.rowDeleted", name = name)));
    }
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
        // D367: i rommet er `z(x, y) := uttrykk` en flate; rett-knappen skriver `z = uttrykk`.
        if message.is("parse.coordinateName")
            && c.dimension() == setika_geo::Dimension::Space
            && let Some(surface) = surface_form(text)
        {
            return RowError::whole(text, message.with("suggestion", surface));
        }
        // `RegEksp(A2:B5)`: CAS-radene leser ikke regnearkets celler (E38 (8)).
        if refs.is_empty()
            && message.is("parse.expected")
            && let Some(range) = cell_range_at(text, span.start)
        {
            return RowError::whole(text, msg!("cellRange", range = range));
        }
        // Posisjonene gjelder teksten med plassholdere; regn dem tilbake til det eleven skrev.
        let span = if refs.is_empty() {
            span
        } else {
            Span::new(
                written_position(text, span.start, false),
                written_position(text, span.end, true),
            )
        };
        let mut message = message;
        refs_written_back(&mut message, &refs);
        RowError { error: message, span }
    })?;
    if saved.input.contains(":=") && defines_reference(&expr) {
        return Err(RowError::whole(text, msg!("parse.walrusLeft")));
    }
    let expr = call_equation(expr, c);
    // Navnene på gliderne en rad eier (`a_r1`) er ikke eleven sine å skrive (G1): ukjent navn.
    if let Some(hidden) = c.hidden_name_in(&expr) {
        return Err(RowError::whole(text, msg!("unknownName", name = hidden)));
    }
    let (expr, written) = match parameter_line(&expr, c, locals).or_else(|| line_function(&expr, c))
    {
        Some(line) => (line, Some(expr)),
        None => (expr, None),
    };
    let (expr, choice) = interpret(saved, expr, c, locals);
    Ok(Read { expr, refs, choice, written })
}

/// Har definisjonen `f($1) := …` et svar fra en rad over der parameteren skal stå?
fn defines_reference(expr: &Expr) -> bool {
    matches!(expr, Expr::Assign { params: Some(params), .. }
        if params.iter().any(|p| super::references::placeholder(p).is_some()))
}

/// `Vinkel($1, $2) = 45°` og `Avstand(A, B) = x` er likninger med et mål i, ikke definisjoner av en
/// funksjon med parametrene `$1` og `A`. En kommando som skrives med frie navn (`Areal(r) = π r^2`),
/// definerer fortsatt en funksjon.
fn call_equation(expr: Expr, c: &Construction) -> Expr {
    let of_objects = |name: &str, params: &[String]| {
        setika_expr::commands::is_registered(name)
            && params.iter().any(|p| {
                c.find(p)
                    .and_then(|id| c.get(id))
                    .is_some_and(|o| !matches!(o.kind, ObjectKind::Number | ObjectKind::Angle))
            })
    };
    match expr {
        Expr::Assign { name, params: Some(params), mut pieces }
            if pieces.len() == 1
                && pieces[0].condition.is_none()
                && (params.iter().any(|p| super::references::placeholder(p).is_some())
                    || of_objects(&name, &params)) =>
        {
            let args = params.into_iter().map(Expr::Symbol).collect();
            Expr::Equation {
                lhs: Box::new(Expr::Call { name, args }),
                rhs: Box::new(pieces.remove(0).value),
            }
        }
        other => other,
    }
}

/// Raden har funksjonsform, men det som står etter `:=`, er ingen funksjon av x (#12): en
/// loddrett linje skrevet som likning, en linje i rommet, eller `Parallell` og `Vinkelrett` med en
/// funksjon der kommandoen trenger en linje. Ellers ga raden en likningsfunksjon eller
/// `cas.notPoint`, som ikke sier hva som er galt. `text` er raden slik eleven skrev den.
pub(super) fn not_a_function(expr: &Expr, text: &str, c: &Construction) -> Option<Message> {
    use setika_expr::commands::{Op, SpaceOp, named};
    use setika_geo::{Dimension, ObjectKind};
    // I rommet er `x = 3` et plan; raden står som før.
    if let Some(name) = vertical_line_equation(expr).filter(|_| c.dimension() != Dimension::Space) {
        let line = text.split_once(":=").map_or(text, |(_, rhs)| rhs).trim();
        return Some(msg!("row.verticalLineEquation", name = name, line = line));
    }
    let Expr::Assign { name, params: Some(params), pieces } = expr else { return None };
    let ([variable], [piece]) = (params.as_slice(), pieces.as_slice()) else { return None };
    let Expr::Call { name: command, args } = &piece.value else { return None };
    if piece.condition.is_some() || variable == "y" {
        return None;
    }
    if c.dimension() == Dimension::Space {
        let line = named(command).any(|r| {
            matches!(r.op, Op::Space(SpaceOp::Line) | Op::Construction { tag: "LineThrough", .. })
        });
        return line.then(|| msg!("row.spaceLineFunction", name = name.as_str()));
    }
    let (_, _, tag, _) = line_call(expr, c)?;
    if !matches!(tag, "Parallel" | "Perpendicular") {
        return None;
    }
    let function = args.iter().find_map(|a| match a {
        Expr::Symbol(s) => c
            .find(s)
            .and_then(|id| c.get(id))
            .filter(|o| o.kind == ObjectKind::Function)
            .map(|_| s.as_str()),
        _ => None,
    })?;
    Some(msg!("row.lineOfFunction", function = function, command = command.as_str()))
}

/// `m(x) := x = 3` (også `3 = x` og `x = a`): likningen sier bare hvor x er, så den er en loddrett
/// linje og ingen funksjon av x (#12 (a)). Navnet på funksjonen, ellers `None`. Andre
/// likningsfunksjoner (`p(x) := x^2 = 4`, `n(x) := y = 2x + 1`) står som før.
fn vertical_line_equation(expr: &Expr) -> Option<&str> {
    let Expr::Assign { name, params: Some(params), pieces } = expr else { return None };
    let ([x], [piece]) = (params.as_slice(), pieces.as_slice()) else { return None };
    let Expr::Equation { lhs, rhs } = &piece.value else { return None };
    let other = match (&**lhs, &**rhs) {
        (Expr::Symbol(s), other) | (other, Expr::Symbol(s)) if s == x => other,
        _ => return None,
    };
    (x == "x" && piece.condition.is_none() && !other.mentions("x") && !other.mentions("y"))
        .then_some(name.as_str())
}

/// `l: (1, -2, 3) + t*[2, 0, 1]` i rommet (og `(1, 2) + t*[1, 1]` i planet) er linjen gjennom punktet med retningen, så den lages
/// som `Linje((1, -2, 3), [2, 0, 1])` og kan tegnes og brukes i skjæring, avstand og vinkel.
/// Uten navn (`(1, -2, 3) + t*[2, 0, 1]`) blir raden linjen alene, og linjen får et automatisk
/// navn som alle andre rader uten navn som viser noe (`cas/names.rs`).
/// Punktet og retningen kan også være navn på et punkt og en vektor i rommet. `None` for alt
/// annet: en funksjon `r(t) := …` av parameteren, en parameter som er definert fra før, og et
/// punkt pluss en vektor uten parameter, som er et punkt.
fn parameter_line(expr: &Expr, c: &Construction, locals: &Locals) -> Option<Expr> {
    use setika_expr::BinaryOp;
    use setika_expr::commands::{Op, SpaceOp, norwegian};
    use setika_geo::{Dimension, ObjectKind};
    // I planet gjelder det samme med to koordinater (`(1, 2) + t*[1, 1]`, E61 (8)).
    let (size, point_kind, vector_kind) = match c.dimension() {
        Dimension::Space => (3, ObjectKind::Point3, ObjectKind::Vector3),
        _ => (2, ObjectKind::Point, ObjectKind::Vector),
    };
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
        |e: &Expr| matches!(e, Expr::Tuple(v) if v.len() == size) || object_of(e, point_kind);
    let vector =
        |e: &Expr| e.vector_items().is_some_and(|i| i.len() == size) || object_of(e, vector_kind);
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
    // Planets linjeobjekt går gjennom to punkter, så retningen blir punktet `P + v`.
    let through = match size {
        3 => direction.clone(),
        _ => {
            let sum = Expr::binary(BinaryOp::Add, base.clone(), direction.clone());
            match (base, direction.vector_items()) {
                (Expr::Tuple(p), Some(v)) => Expr::Tuple(
                    p.iter()
                        .zip(v)
                        .map(|(a, b)| {
                            let s = Expr::binary(BinaryOp::Add, a.clone(), b.clone());
                            setika_cas::simplify(&s).unwrap_or(s)
                        })
                        .collect(),
                ),
                _ => sum,
            }
        }
    };
    let line = Expr::call(norwegian(Op::Space(SpaceOp::Line)), vec![base.clone(), through]);
    Some(match name {
        Some(name) => Expr::assign(name.clone(), None, line),
        None => line,
    })
}

/// `l(x) := Linje(A, B)`, `Parallell(g, P)` og `Vinkelrett(g, P)` i planet er funksjonen som
/// linjen er grafen til (E120), slik `t(x) := Tangent(2, f)` er det: raden regnes som
/// `y(P) + s·(x - x(P))`. Retningen `(dx, dy)` er `B - A` for en linje gjennom to punkter, også et
/// linjeobjekt laget slik, `(0, 1)` for et annet loddrett linjeobjekt og ellers `(1, Stigning(g))`;
/// `s` er `dy/dx`, og `-dx/dy` for `Vinkelrett`, så en loddrett grunnlinje gir en vannrett linje.
/// Begge former regner både CAS-en og funksjonsobjektet i grafikken med (`Stigning(Linje(A, B))`
/// kan ikke grafikken).
/// Punktene og linjen står med navn i formen, så funksjonen regnes på nytt når de flyttes.
/// Linjen kan være et linjeobjekt eller `Linje(…)` gjennom to punkter, før eller etter punktet.
/// En loddrett linje er ingen funksjon (`row.verticalLine`, se `compute::vertical_line_function`).
/// `None` for alt annet, også i rommet og når navnene ikke er punkter og linjer.
fn line_function(expr: &Expr, c: &Construction) -> Option<Expr> {
    use setika_expr::BinaryOp::{Add, Div, Mul, Sub};
    use setika_expr::commands::{MeasureOp, Op, norwegian};
    use setika_geo::ObjectKind;
    let (name, params, command, args) = line_call(expr, c)?;
    let object_of = |e: &Expr, kind: ObjectKind| matches!(e, Expr::Symbol(s) if c.find(s).and_then(|id| c.get(id)).is_some_and(|o| o.kind == kind));
    let point =
        |e: &Expr| matches!(e, Expr::Tuple(v) if v.len() == 2) || object_of(e, ObjectKind::Point);
    let coordinate = |p: &Expr, i: usize| match p {
        Expr::Tuple(v) => v[i].clone(),
        other => Expr::call(["x", "y"][i], vec![other.clone()]),
    };
    // Retningen `(dx, dy)` til linjen gjennom `a` og `b`.
    let delta = |a: &Expr, b: &Expr| {
        let d = |i| Expr::binary(Sub, coordinate(b, i), coordinate(a, i));
        (d(0), d(1))
    };
    // Retningen til en linje: gjennom to punkter, også et linjeobjekt laget slik (punktene følges),
    // ellers `(1, Stigning(g))`. Den vinkelrette regnes uten stigningen, så en loddrett grunnlinje
    // gir en vannrett linje (B2).
    let direction = |e: &Expr| -> Option<(Expr, Expr)> {
        if let Some((a, b)) = line_points(e) {
            return (point(a) && point(b)).then(|| delta(a, b));
        }
        if !object_of(e, ObjectKind::Line) {
            return None;
        }
        let Expr::Symbol(name) = e else { return None };
        let defined = c.find(name).and_then(|id| c.definition_expr(id).ok());
        if let Some(defined) = &defined
            && let Some((a, b)) = line_points(defined.assigned_value().unwrap_or(defined))
            && point(a)
            && point(b)
        {
            return Some(delta(a, b));
        }
        // `m := Midtnormal(C, D)` står vinkelrett på `D - C`, så retningen er `(-dy, dx)` og
        // stigningen eksakt.
        if let Some(defined) = &defined
            && let Some((a, b)) = bisector_points(defined.assigned_value().unwrap_or(defined))
            && point(a)
            && point(b)
        {
            let (dx, dy) = delta(a, b);
            return Some((Expr::negate(dy), dx));
        }
        // En loddrett linje laget på annen måte (`Vinkelrett(k, P)`, `Midtnormal`) har ingen
        // stigning; retningen er da `(0, 1)`. Raden regnes på nytt når linjen flyttes.
        let vertical = c.find(name).and_then(|id| c.value(id)).is_some_and(|v| match v {
            setika_geo::GeoValue::Line(l) => {
                let d = l.linear().dir;
                d.x.abs() <= 1e-12 * d.x.abs().max(d.y.abs())
            }
            _ => false,
        });
        if vertical {
            return Some((Expr::int(0), Expr::int(1)));
        }
        let slope = Expr::call(norwegian(Op::Measure(MeasureOp::Slope)), vec![e.clone()]);
        Some((Expr::int(1), slope))
    };
    let (at, rise) = match (command, args) {
        ("LineThrough", [a, b]) if point(a) && point(b) => {
            let (dx, dy) = delta(a, b);
            (a.clone(), Expr::binary(Div, dy, dx))
        }
        // Midtnormalen går gjennom midtpunktet og står vinkelrett på `B - A` (#12 (b)).
        ("PerpendicularBisector", [a, b]) if point(a) && point(b) => {
            let (dx, dy) = delta(a, b);
            let half = |i| {
                let sum = Expr::binary(Add, coordinate(a, i), coordinate(b, i));
                Expr::binary(Div, sum, Expr::int(2))
            };
            (Expr::Tuple(vec![half(0), half(1)]), Expr::negate(Expr::binary(Div, dx, dy)))
        }
        (_, [a, b]) => {
            let ((dx, dy), at) = match (direction(a), direction(b)) {
                (Some(d), _) if point(b) => (d, b),
                (_, Some(d)) if point(a) => (d, a),
                _ => return None,
            };
            match command {
                "Perpendicular" => (at.clone(), Expr::negate(Expr::binary(Div, dx, dy))),
                "Parallel" => (at.clone(), Expr::binary(Div, dy, dx)),
                _ => return None,
            }
        }
        _ => return None,
    };
    let run = Expr::binary(Sub, Expr::symbol(params[0].clone()), coordinate(&at, 0));
    let value = Expr::binary(Add, coordinate(&at, 1), Expr::binary(Mul, rise, run));
    Some(Expr::assign(name.to_owned(), Some(params.to_vec()), value))
}

/// `l(x) := Linje(…)`, `Parallell(…)`, `Vinkelrett(…)` eller `Midtnormal(A, B)` i planet: navnet, parameteren,
/// kommandoens tag og argumentene. Se [`line_function`].
fn line_call<'a>(
    expr: &'a Expr,
    c: &Construction,
) -> Option<(&'a str, &'a [String], &'static str, &'a [Expr])> {
    use setika_expr::commands::{Op, named};
    if c.dimension() == setika_geo::Dimension::Space {
        return None;
    }
    let Expr::Assign { name, params: Some(params), pieces } = expr else { return None };
    let ([variable], [piece]) = (params.as_slice(), pieces.as_slice()) else { return None };
    if piece.condition.is_some() || variable == "y" {
        return None;
    }
    let Expr::Call { name: command, args } = &piece.value else { return None };
    let tag = named(command).find_map(|r| match r.op {
        Op::Construction { tag, .. }
            if matches!(
                tag,
                "LineThrough" | "Parallel" | "Perpendicular" | "PerpendicularBisector"
            ) =>
        {
            Some(tag)
        }
        _ => None,
    })?;
    Some((name, params, tag, args))
}

/// Punktene i `Linje(A, B)`.
fn line_points(e: &Expr) -> Option<(&Expr, &Expr)> {
    use setika_expr::commands::{Op, named};
    let Expr::Call { name, args } = e else { return None };
    let through = named(name).any(|r| matches!(r.op, Op::Construction { tag: "LineThrough", .. }));
    match args.as_slice() {
        [a, b] if through => Some((a, b)),
        _ => None,
    }
}

/// Punktene i `Midtnormal(A, B)`.
fn bisector_points(e: &Expr) -> Option<(&Expr, &Expr)> {
    use setika_expr::commands::{Op, named};
    let Expr::Call { name, args } = e else { return None };
    let bisector =
        named(name).any(|r| matches!(r.op, Op::Construction { tag: "PerpendicularBisector", .. }));
    match args.as_slice() {
        [a, b] if bisector => Some((a, b)),
        _ => None,
    }
}

/// Punktparene i en rad [`line_function`] har skrevet om: `Linje(A, B)` selv, eller linjen i
/// `Parallell` og `Vinkelrett`. Faller de sammen, er det ingen linje (E120).
pub(super) fn line_function_points<'a>(
    written: &'a Expr,
    c: &Construction,
) -> Vec<(&'a Expr, &'a Expr)> {
    let Some((_, _, command, args)) = line_call(written, c) else { return Vec::new() };
    match command {
        "LineThrough" => {
            line_points(written.assigned_value().unwrap_or(written)).into_iter().collect()
        }
        "PerpendicularBisector" => match args {
            [a, b] => vec![(a, b)],
            _ => Vec::new(),
        },
        _ => args.iter().filter_map(line_points).collect(),
    }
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
            (setika_expr::to_input_latex(&symbol, "", false), format!(r"\${n}"))
        })
        .collect();
    setika_expr::editable_latex(&expr, &source, |mut latex| {
        for (shown, mark) in &marks {
            latex = latex.replace(shown.as_str(), mark);
        }
        let back = setika_expr::latex_to_input(&latex).ok()?;
        let (back, _) = placeholders(&back);
        (parse_with(&back, &ctx).ok()? == expr).then_some(latex)
    })
}

pub(super) fn input_latex(text: &str, expr: &Expr, refs: &[usize]) -> String {
    let mut latex = match setika_expr::sequence::parts(expr) {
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
        None => match (expr, setika_expr::top_level_equality(text)) {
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
    let start = setika_expr::sequence::start_value(expr).is_some();
    if text.contains(":=") && (matches!(expr, Expr::Assign { .. }) || start) {
        latex = latex.replacen(" = ", r" \coloneqq ", 1);
    }
    latex
}

/// `z(x, y) := uttrykk` (også `z(x) := …` og `z(y) := …`) skrevet som flaten `z = uttrykk`, for
/// rett-knappen i rommet (D367). Uttrykket står slik eleven skrev det. `None` for andre hoder, og
/// når `z = uttrykk` ikke leses som en likning med et tallutrykk på høyre side (en definisjonsmengde,
/// en delt definisjon, et punkt, en liste eller en kommando), så knappen aldri gir en ny feil.
pub(crate) fn surface_form(text: &str) -> Option<String> {
    let (head, value) = text.split_once(":=")?;
    let inner = head.trim().strip_prefix('z')?.trim_start().strip_prefix('(')?.strip_suffix(')')?;
    let params: Vec<&str> = inner.split(',').map(str::trim).collect();
    let distinct = params.iter().collect::<std::collections::BTreeSet<_>>().len() == params.len();
    if !distinct || !params.iter().all(|p| matches!(*p, "x" | "y")) {
        return None;
    }
    let surface = format!("z = {}", value.trim());
    let Ok(Expr::Equation { lhs, rhs }) = setika_expr::parse(&surface) else {
        return None;
    };
    (matches!(lhs.as_ref(), Expr::Symbol(z) if z == "z") && scalar_in_xy(&rhs)).then_some(surface)
}

/// Et tallutrykk uten z: tall, navn, regneoperasjoner og funksjonskall som ikke er kommandoer.
fn scalar_in_xy(e: &Expr) -> bool {
    match e {
        Expr::Number(_) | Expr::Constant(_) => true,
        Expr::Symbol(name) => name != "z",
        Expr::Unary { expr, .. } => scalar_in_xy(expr),
        Expr::Binary { lhs, rhs, .. } => scalar_in_xy(lhs) && scalar_in_xy(rhs),
        Expr::Call { name, args } => {
            !setika_expr::is_command_name(name) && args.iter().all(scalar_in_xy)
        }
        _ => false,
    }
}

/// Hele inndataen skrevet om etter forslaget i feilen, for rett-knappen: `x(…)` som `x*(…)` (G4),
/// flaten fra `parse.coordinateName` (D367), eller `Løs` med de ukjente etter semikolon (#54). Bare
/// kallet byttes; resten står slik eleven skrev det. `None` når feilen er en annen, eller kallet ikke
/// finnes i teksten slik motoren leste det.
pub(crate) fn correction(input: &str, error: &crate::ErrorDto) -> Option<String> {
    let text = |param: &str| match error.params.get(param) {
        Some(Param::Text(value)) => Some(value.as_str()),
        _ => None,
    };
    match error.code.as_str() {
        // D367: `z(x, y) := uttrykk` i rommet blir flaten, hele raden.
        "parse.coordinateName" => text("suggestion").map(str::to_owned),
        "cas.coordinateOfValue" => {
            let (name, suggestion) = (text("name")?, text("suggestion")?);
            calls(input).find_map(|call| {
                let inner = &input[call.inner.clone()];
                let read = setika_expr::parse(&placeholders(inner).0).ok()?;
                (&input[call.name.clone()] == name
                    && format!("{name}*({})", setika_expr::to_text(&read)) == suggestion)
                    .then(|| replaced(input, &call, &format!("{name}*({inner})")))
            })
        }
        "cas.solveUnknowns" => {
            let example = text("example")?;
            let mut wrong = calls(input).filter(|call| {
                let read = setika_expr::parse(&input[call.name.start..=call.inner.end]);
                let Ok(Expr::Call { name, args }) = read else { return false };
                unknowns_after_comma(&args)
                    && setika_expr::commands::solve_form(&name, &args).as_deref() == Some(example)
            });
            // Har flere kall den samme feilen, sier ikke meldingen hvilket den gjelder.
            let (Some(call), None) = (wrong.next(), wrong.next()) else { return None };
            Some(replaced(input, &call, example))
        }
        _ => None,
    }
}

/// Har kallet til `Løs` en ukjent som kommaledd, og er leddene ellers entydige? Løse ledd ved den
/// ukjente (`Løs(x^2 = 4, x, 0, 3)`) er et søkeområde bare når de er tall i stigende rekkefølge.
fn unknowns_after_comma(args: &[Expr]) -> bool {
    use setika_expr::commands::is_condition;
    let is_symbol = |e: &Expr| matches!(e, Expr::Symbol(_));
    let unknown = |e: &Expr| match e {
        Expr::List(items) | Expr::Tuple(items) => items.iter().all(is_symbol),
        _ => is_symbol(e),
    };
    let (main, options) = Expr::call_groups("", args);
    let rest = main.get(1..).unwrap_or_default();
    let bounds: Option<Vec<f64>> = rest
        .iter()
        .chain(options.unwrap_or_default())
        .filter(|e| !unknown(e) && !is_condition(e) && !matches!(e, Expr::Equation { .. }))
        .map(|e| setika_expr::eval_f64(e, &setika_expr::EmptyEnv).ok().filter(|v| v.is_finite()))
        .collect();
    rest.iter().any(unknown)
        && bounds.is_some_and(|b| b.is_empty() || matches!(b[..], [lo, hi] if lo < hi))
}

/// Et kall i inndataen: navnet, og teksten mellom parentesene.
struct CallSpan {
    name: std::ops::Range<usize>,
    inner: std::ops::Range<usize>,
}

/// Kallene i teksten, `navn(…)` med parentesen lukket, fra venstre.
fn calls(input: &str) -> impl Iterator<Item = CallSpan> + '_ {
    let word = |c: char| c.is_alphanumeric() || c == '_' || c == '\'';
    input.match_indices('(').filter_map(move |(open, _)| {
        let end = input[..open].trim_end().len();
        let start = end
            - input[..end]
                .chars()
                .rev()
                .take_while(|c| word(*c))
                .map(char::len_utf8)
                .sum::<usize>();
        // `2x(…)`: tallet foran er en faktor, ikke en del av navnet.
        let start = start + input[start..end].find(|c: char| !c.is_ascii_digit())?;
        let body = open + 1;
        let mut depth = 1;
        let close = input[body..].char_indices().find_map(|(i, c)| {
            match c {
                '(' | '[' | '{' => depth += 1,
                ')' | ']' | '}' => depth -= 1,
                _ => {}
            }
            (depth == 0).then_some(body + i)
        })?;
        Some(CallSpan { name: start..end, inner: body..close })
    })
}

fn replaced(input: &str, call: &CallSpan, with: &str) -> String {
    format!("{}{with}{}", &input[..call.name.start], &input[call.inner.end + 1..])
}
