//! `$n`-referansene og `#n`-kopiene: plassholdere, innsetting av svar fra radene over, og ny nummerering
//! når en rad fjernes. Eier ikke hva et svar er; det regner `compute` ut.

use super::compute::compute;
use super::row::{Row, RowError};
use crate::cas::engine::SymbolicCas;
use setika_doc::AnswerForm;
use setika_expr::Expr;
use setika_expr::commands;
use setika_expr::msg;
use setika_expr::to_text;
use setika_geo::Construction;
use setika_geo::angles;
use std::collections::BTreeMap;

/// Navnet en `$n`-referanse leses som før den byttes ut.
pub(super) const PLACEHOLDER: &str = "Zref";
/// Flere noder enn dette gir ikke et svar; referanser kan ellers doble uttrykket for hver rad.
pub(super) const MAX_NODES: usize = 5_000;

/// Bytt hver `<merke><tall>` med det `replace` gir for tallet.
fn map_marks<E>(
    text: &str,
    mark: char,
    mut replace: impl FnMut(usize) -> Result<String, E>,
) -> Result<String, E> {
    let mut out = String::new();
    let mut rest = text;
    while let Some(at) = rest.find(mark) {
        out.push_str(&rest[..at]);
        let after = &rest[at + mark.len_utf8()..];
        let digits = after.len() - after.trim_start_matches(|c: char| c.is_ascii_digit()).len();
        match after[..digits].parse::<usize>() {
            // En referanse til en slettet rad står som den er ([`renumber`]).
            Ok(_) if is_gone(&after[..digits]) => {
                out.push(mark);
                out.push_str(&after[..digits]);
                rest = &after[digits..];
            }
            Ok(n) => {
                out.push_str(&replace(n)?);
                rest = &after[digits..];
            }
            Err(_) => {
                out.push(mark);
                rest = after;
            }
        }
    }
    out.push_str(rest);
    Ok(out)
}

/// Som [`map_marks`], men hopper over tekst i anførselstegn: `"Pris $2"` har ingen radreferanse.
pub(super) fn map_marks_outside_text<E>(
    text: &str,
    mark: char,
    mut replace: impl FnMut(usize) -> Result<String, E>,
) -> Result<String, E> {
    let mut out = String::new();
    for (part, quoted) in segments(text) {
        if quoted {
            out.push_str(part);
        } else {
            out.push_str(&map_marks(part, mark, &mut replace)?);
        }
    }
    Ok(out)
}

/// `text` delt i biter utenfor og inne i anførselstegn (`true`); selve anførselstegnene hører til
/// teksten.
fn segments(text: &str) -> Vec<(&str, bool)> {
    let mut out = Vec::new();
    let mut start = 0;
    let mut quoted = false;
    let mut escaped = false;
    for (at, ch) in text.char_indices() {
        if quoted && escaped {
            escaped = false;
        } else if quoted && ch == '\\' {
            escaped = true;
        } else if ch == '"' {
            if quoted {
                out.push((&text[start..at + 1], true));
                start = at + 1;
            } else {
                out.push((&text[start..at], false));
                start = at;
            }
            quoted = !quoted;
        }
    }
    out.push((&text[start..], quoted));
    out
}

/// Sifrene i en referanse til en slettet rad: `$1` blir `$01` når rad 1 slettes ([`renumber`]).
/// Den viser aldri til noen rad, og eleven ser `$1` ([`written`]).
fn is_gone(digits: &str) -> bool {
    digits.len() > 1 && digits.starts_with('0')
}

/// Hvert `$n` i `text` utenfor tekst i anførselstegn: sifrene og om raden er slettet.
fn marks(text: &str) -> Vec<(&str, bool)> {
    let mut out = Vec::new();
    for (mut rest, quoted) in segments(text) {
        if quoted {
            continue;
        }
        while let Some(at) = rest.find('$') {
            let after = &rest[at + 1..];
            let digits = after.len() - after.trim_start_matches(|c: char| c.is_ascii_digit()).len();
            if digits > 0 {
                out.push((&after[..digits], is_gone(&after[..digits])));
            }
            rest = &after[digits..];
        }
    }
    out
}

/// Raden slik eleven skrev den: en referanse til en slettet rad står med nummeret eleven skrev
/// (`$1`, ikke `$01`).
pub(crate) fn written(text: &str) -> String {
    if !marks(text).iter().any(|(_, gone)| *gone) {
        return text.to_owned();
    }
    let mut out = String::new();
    for (mut rest, quoted) in segments(text) {
        if quoted {
            out.push_str(rest);
            continue;
        }
        while let Some(at) = rest.find('$') {
            let after = &rest[at + 1..];
            let digits = after.len() - after.trim_start_matches(|c: char| c.is_ascii_digit()).len();
            out.push_str(&rest[..=at]);
            let number = &after[..digits];
            out.push_str(if is_gone(number) { &number[1..] } else { number });
            rest = &after[digits..];
        }
        out.push_str(rest);
    }
    out
}

/// Er `typed` raden `stored` slik eleven ser den, med en referanse til en slettet rad? Da står
/// det lagrede (`$01`), så Enter uten endring ikke viser til raden som har flyttet opp (#163).
/// Mellomrom teller bare der de skiller to navn eller tall (`$1 x` er ikke `$1x`, review S30 F2).
pub(crate) fn unchanged_with_gone(stored: &str, typed: &str) -> bool {
    fn tokens(text: &str) -> String {
        let word = |c: char| c.is_alphanumeric() || c == '.' || c == '_' || c == '$';
        let mut out = String::new();
        let mut space = false;
        for ch in text.chars() {
            if ch.is_whitespace() {
                space = true;
                continue;
            }
            if space && out.chars().last().is_some_and(word) && word(ch) {
                out.push(' ');
            }
            space = false;
            out.push(ch);
        }
        out
    }
    stored != typed && gone(stored).is_some() && tokens(&written(stored)) == tokens(typed)
}

/// Den første referansen i `text` til en slettet rad, slik eleven skrev den (`$1`).
pub(super) fn gone(text: &str) -> Option<String> {
    marks(text).into_iter().find(|(_, gone)| *gone).map(|(digits, _)| format!("${}", &digits[1..]))
}

/// Bytt `$n` med plassholdernavn. Returnerer teksten og radnumrene som ble brukt. En referanse til
/// en slettet rad er rad 0, som ikke finnes.
pub(crate) fn placeholders(text: &str) -> (String, Vec<usize>) {
    let mut refs = Vec::new();
    let mut text = text;
    let buried;
    if marks(text).iter().any(|(_, gone)| *gone) {
        buried = map_marks_gone(text);
        text = &buried;
    }
    let out = map_marks::<std::convert::Infallible>(text, '$', |n| {
        refs.push(n);
        Ok(format!(" {PLACEHOLDER}_{n} "))
    });
    (out.unwrap_or_default(), refs)
}

/// `text` med hver referanse til en slettet rad skrevet `$0`.
fn map_marks_gone(text: &str) -> String {
    let mut out = String::new();
    let mut rest = text;
    while let Some(at) = rest.find('$') {
        let after = &rest[at + 1..];
        let digits = after.len() - after.trim_start_matches(|c: char| c.is_ascii_digit()).len();
        out.push_str(&rest[..=at]);
        out.push_str(if is_gone(&after[..digits]) { "0" } else { &after[..digits] });
        rest = &after[digits..];
    }
    out.push_str(rest);
    out
}

/// En posisjon i teksten fra [`placeholders`] regnet tilbake til det eleven skrev. En posisjon inne
/// i en plassholder blir starten av `$n` (eller slutten, med `end`), så et spenn som dekker
/// plassholderen, dekker `$n`.
pub(crate) fn written_position(text: &str, at: usize, end: bool) -> usize {
    let mut shift = 0isize;
    let mut source = 0;
    let mut rest = text;
    let mut written = 0;
    while let Some(found) = rest.find('$') {
        let after = &rest[found + 1..];
        let digits = after.len() - after.trim_start_matches(|c: char| c.is_ascii_digit()).len();
        let Ok(n) =
            after[..digits].parse::<usize>().map(|n| if is_gone(&after[..digits]) { 0 } else { n })
        else {
            written += found + 1;
            source += found + 1;
            rest = after;
            continue;
        };
        let mark_start = written + found;
        let mark_end = mark_start + 1 + digits;
        let from = source + found;
        let to = from + format!(" {PLACEHOLDER}_{n} ").len();
        // Plassholderens venstre grense er like før `$n`, også for slutten av et spenn (`ab$1`).
        if at <= from {
            break;
        }
        if at < to {
            return if end { mark_end } else { mark_start };
        }
        shift = mark_end as isize - to as isize;
        written = mark_end;
        source = to;
        rest = &after[digits..];
    }
    (at as isize + shift).clamp(0, text.len() as isize) as usize
}

pub(super) fn size(expr: &Expr) -> usize {
    1 + expr.children().into_iter().map(size).sum::<usize>()
}

/// Kopi av uttrykket der `f` får bytte ut noder.
pub(crate) fn rewrite(expr: &Expr, f: &dyn Fn(&Expr) -> Option<Expr>) -> Expr {
    if let Some(new) = f(expr) {
        return new;
    }
    let go = |e: &Expr| rewrite(e, f);
    let boxed = |e: &Expr| Box::new(go(e));
    let all = |v: &[Expr]| v.iter().map(go).collect::<Vec<_>>();
    match expr {
        Expr::Number(_) | Expr::Symbol(_) | Expr::Constant(_) | Expr::Text(_) => expr.clone(),
        Expr::Unary { op, expr } => Expr::Unary { op: *op, expr: boxed(expr) },
        Expr::Binary { op, lhs, rhs } => Expr::Binary { op: *op, lhs: boxed(lhs), rhs: boxed(rhs) },
        Expr::Equation { lhs, rhs } => Expr::Equation { lhs: boxed(lhs), rhs: boxed(rhs) },
        Expr::Relation { op, lhs, rhs } => {
            Expr::Relation { op: *op, lhs: boxed(lhs), rhs: boxed(rhs) }
        }
        Expr::Call { name, args } => Expr::Call { name: name.clone(), args: all(args) },
        Expr::List(v) => Expr::List(all(v)),
        Expr::Tuple(v) => Expr::Tuple(all(v)),
        Expr::Assign { name, params, pieces } => Expr::Assign {
            name: name.clone(),
            params: params.clone(),
            pieces: pieces
                .iter()
                .map(|p| setika_expr::Piece::new(go(&p.value), p.condition.as_ref().map(go)))
                .collect(),
        },
        Expr::Matrix(rows) => Expr::Matrix(rows.iter().map(|r| all(r)).collect()),
        Expr::Interval { start, end, start_closed, end_closed } => Expr::Interval {
            start: boxed(start),
            end: boxed(end),
            start_closed: *start_closed,
            end_closed: *end_closed,
        },
    }
}

/// Er `expr` regning med `Sum(…)` og ingenting annet? Da er summen slik den står like god som
/// svaret å sette inn for `$n`: den gir det samme når den regnes ut, og `Løs` kan lese antall ledd.
pub(crate) fn only_sums(expr: &Expr) -> bool {
    match expr {
        Expr::Number(_) | Expr::Symbol(_) | Expr::Constant(_) => true,
        Expr::Unary { expr, .. } => only_sums(expr),
        Expr::Binary { lhs, rhs, .. } => only_sums(lhs) && only_sums(rhs),
        Expr::Call { name, .. } => {
            commands::named(name).any(|r| matches!(r.op, commands::Op::Cas(commands::CasOp::Sum)))
        }
        _ => false,
    }
}

/// Nummeret i et plassholdernavn.
pub(super) fn placeholder(name: &str) -> Option<usize> {
    name.strip_prefix(PLACEHOLDER)?.strip_prefix('_')?.parse().ok()
}

/// Sett inn resultatene fra tidligere rader, med fortegnet til et negativt svar trukket sammen med
/// tegnet foran, som i raden (D369): `x + $1` med `-2` på rad 1 er `x - 2`, også i objektlista og
/// Egenskaper (#147). Verdien er den samme. `None` når en av dem mangler.
pub(super) fn substitute<'a>(
    expr: &Expr,
    result: impl Fn(usize) -> Option<&'a Expr>,
) -> Option<Expr> {
    let values = reference_values(expr, result)?;
    Some(super::written_form::with_signs(expr, &|e| match e {
        Expr::Symbol(name) => values.get(name).cloned(),
        _ => None,
    }))
}

/// Plassholdernavnene i `expr` med radnummeret (fra 1) de viser til.
pub(super) fn referenced(expr: &Expr) -> Vec<(String, usize)> {
    let mut symbols = expr.free_symbols();
    if let Expr::Assign { pieces, .. } = expr {
        for piece in pieces {
            symbols.extend(piece.value.free_symbols());
        }
    }
    symbols.into_iter().filter_map(|s| placeholder(&s).map(|n| (s, n))).collect()
}

/// Svaret hver `$n` i `expr` står for, etter plassholdernavnet. `None` når en av dem mangler.
pub(super) fn reference_values<'a>(
    expr: &Expr,
    result: impl Fn(usize) -> Option<&'a Expr>,
) -> Option<BTreeMap<String, Expr>> {
    // `result` får radens plass fra 0, så ingen må bygge en liste over alle svarene per rad.
    let found = |n: usize| n.checked_sub(1).and_then(&result);
    referenced(expr)
        .into_iter()
        .map(|(s, n)| {
            let value = match found(n)? {
                // En funksjon med definisjonsmengde eller delt forskrift settes inn som kallet,
                // så mengden og de andre bitene følger med (`Løs($1 = 1/4)`, kontroll S23).
                Expr::Assign { name, params: Some(params), pieces }
                    if !name.is_empty() && params.len() == 1 && restricted(pieces) =>
                {
                    Expr::call(name.clone(), params.iter().cloned().map(Expr::Symbol).collect())
                }
                Expr::Assign { pieces, .. } => pieces[0].value.clone(),
                other => other.clone(),
            };
            Some((s, value))
        })
        .collect()
}

/// Om bitene har en definisjonsmengde eller er flere enn én.
fn restricted(pieces: &[setika_expr::Piece]) -> bool {
    pieces.len() > 1 || pieces.iter().any(|p| p.condition.is_some())
}

/// En `$n` i `expr` som står for et svar uten navn med definisjonsmengde (`x^2, 0 <= x <= 1` fra
/// `f(x)`): verdien alene ville mistet mengden, så raden regnes ikke ut (kontroll S23).
pub(super) fn loses_domain<'a>(expr: &Expr, result: impl Fn(usize) -> Option<&'a Expr>) -> bool {
    let mut symbols = expr.free_symbols();
    if let Expr::Assign { pieces, .. } = expr {
        for piece in pieces {
            symbols.extend(piece.value.free_symbols());
        }
    }
    symbols.iter().filter_map(|s| placeholder(s)).any(|n| {
        matches!(
            n.checked_sub(1).and_then(&result),
            Some(Expr::Assign { name, pieces, .. }) if name.is_empty() && restricted(pieces)
        )
    })
}

/// `expr` med svarene i `values` satt inn for plassholderne.
pub(super) fn filled(expr: &Expr, values: &BTreeMap<String, Expr>) -> Expr {
    rewrite(expr, &|e| match e {
        Expr::Symbol(name) => values.get(name).cloned(),
        _ => None,
    })
}

/// Bytt `#n` med svaret på rad `n` slik det er nå. I motsetning til `$n` følger det ikke med.
pub(crate) fn copy_outputs(
    text: &str,
    row: usize,
    rows: &[Row],
    c: &Construction,
    cas: &SymbolicCas,
) -> Result<String, RowError> {
    if !text.contains('#') {
        return Ok(text.to_owned());
    }
    let (_, results) =
        compute(&rows[..rows.len().min(row.saturating_sub(1))], c, cas, AnswerForm::Exact);
    map_marks(text, '#', |n| {
        let found = n.checked_sub(1).and_then(|i| results.get(i)?.as_ref());
        let Some(result) = found else {
            // Et deloppgavemerke (`a)`) har ingen verdi (T34).
            if n < row
                && let Some(letter) = n
                    .checked_sub(1)
                    .and_then(|i| crate::assignments::subtasks::marker(&rows.get(i)?.input))
            {
                let marker = format!("{letter})");
                return Err(RowError::whole(
                    text,
                    msg!("cas.rowIsSubtaskMarker", row = n, marker = marker),
                ));
            }
            let name = format!("#{n}");
            return Err(RowError::whole(text, msg!("unknownRow", name = name)));
        };
        let value = match result {
            Expr::Assign { pieces, .. } => &pieces[0].value,
            other => other,
        };
        let value = &if c.degrees() { angles::degree_form(value) } else { value.clone() };
        let copy = to_text(value);
        let atom = matches!(
            value,
            Expr::Number(_)
                | Expr::Symbol(_)
                | Expr::Constant(_)
                | Expr::List(_)
                | Expr::Tuple(_)
                | Expr::Call { .. }
        );
        Ok(if atom || copy.trim() == text.trim() { copy } else { format!("({copy})") })
    })
}

/// Etter at rad `removed` (fra 1) er fjernet: referansene til radene etter får nye numre, og
/// referanser til den fjernede raden peker ingen steder. De står med nummeret eleven skrev, merket
/// som slettet (`$01`, [`written`]), så de aldri viser til raden som flytter opp (#163).
pub(crate) fn renumber(rows: &mut [Row], removed: usize) {
    for row in rows.iter_mut().skip(removed - 1) {
        let renumbered = map_marks_outside_text::<std::convert::Infallible>(&row.input, '$', |n| {
            Ok(match n {
                n if n == removed => format!("$0{n}"),
                n if n > removed => format!("${}", n - 1),
                n => format!("${n}"),
            })
        });
        row.input = renumbered.unwrap_or_default();
    }
}

// Visning i grafikken.

#[cfg(test)]
mod tests {
    use super::*;

    /// En referanse til en slettet rad (`$01`) står når radene får nye numre, og når rader kommer
    /// til over (`give_rows_above`, som bruker samme tegnvei). Eleven ser `$1`, og plassholderen
    /// er rad 0, som ikke finnes (#163).
    #[test]
    fn a_reference_to_a_deleted_row_stays_deleted() {
        let shifted =
            map_marks_outside_text::<std::convert::Infallible>("x + $01 + $3 + \"$2\"", '$', |n| {
                Ok(format!("${}", n + 5))
            });
        assert_eq!(shifted.unwrap(), "x + $01 + $8 + \"$2\"");
        assert_eq!(written("x + $01 + $012 + $2"), "x + $1 + $12 + $2");
        assert_eq!(gone("x + $3 + $012").as_deref(), Some("$12"));
        assert_eq!(placeholders("$01 + $2").1, [0, 2]);
        assert_eq!(written("x + $0 + $10"), "x + $0 + $10");
        // Tekst i anførselstegn har ingen radreferanse (review S30 F4).
        assert_eq!(gone("\"Pris $01\""), None);
        assert_eq!(written("\"Pris $01\" + $01"), "\"Pris $01\" + $1");
        // Posisjonene i teksten fra plassholderne går tilbake til `$01` i det lagrede.
        let (source, _) = placeholders("$01 + 1");
        let end = source.find('+').unwrap();
        assert_eq!(written_position("$01 + 1", end, false), 4);
    }
}
