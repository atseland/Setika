//! Filer fra før format 3.4, da `2e-3` betydde `2·e − 3` (B18). Uttrykkene i en slik fil skrives
//! om før de leses ([`skolecas_expr::legacy_exponents`]: `2e-3` blir `2 e-3`), så svarene ikke
//! endres. Neste lagring skriver den omskrevne teksten i format 3.4. At eldre filer skal beholde
//! betydningen sin, er orkestratorens valg, ikke brukerens.
//!
//! Regnearket røres ikke: datatall har alltid lest `2e3` som 2000, og en formel med e-notasjon
//! var og er en feil som ber eleven velge (`cell.exponent`), med samme regel for hva som er
//! e-notasjon. Det regnearkets skanner ikke regner som e-notasjon (`=2e-3A1`), leses alltid
//! gjennom `legacy_exponents` (`skolecas_sheet::formula`), uansett filformat. Tekstsvar og
//! bildetekster er ikke uttrykk.
//!
//! Feltene i sannsynlighet og hypotesetest leses med `format::field_value`: et rent tall går
//! utenom parseren og var 0,002 for `2e-3` også før B18, så det står urørt. Alt annet gikk til
//! parseren og skrives om (`2e-3*2` er fortsatt `2·e − 3·2`). Tabellverktøyets felt lagres ikke.

use std::borrow::Cow;

use serde_json::Value;
use skolecas_doc::{FormatVersion, SurfaceContent, Task};
use skolecas_expr::legacy_exponents;
use skolecas_geo::spreadsheet::parse_number;

fn rewrite(text: &mut String) {
    if let Cow::Owned(new) = legacy_exponents(text) {
        *text = new;
    }
}

fn texts(list: Option<&mut Value>) {
    for item in list.and_then(Value::as_array_mut).into_iter().flatten() {
        if let Some(text) = item.as_str()
            && let Cow::Owned(new) = legacy_exponents(text)
        {
            *item = Value::String(new);
        }
    }
}

fn rewrite_surface(surface: &mut SurfaceContent) {
    for object in &mut surface.objects {
        rewrite(&mut object.definition);
        if let Some(condition) = &mut object.style.condition {
            rewrite(condition);
        }
        if let Some(tool) = &mut object.tool_definition {
            texts(tool.get_mut("args"));
            texts(tool.get_mut("color_rule"));
        }
    }
    for row in &mut surface.cas_rows {
        rewrite(&mut row.input);
    }
}

/// Et felt i panelet: et rent tall står urørt, se modulen.
fn field(value: &mut Value) {
    if let Value::String(text) = value
        && parse_number(text).is_none()
    {
        rewrite(text);
    }
}

/// Et ledd i en liste. Leddet har ikke mellomrom (det skiller leddene), og da gir `*` de samme
/// symbolene som mellomrommet fra `legacy_exponents`: et funksjonsnavn foran et tall uten
/// parentes, der de to er ulike, ville vært to ledd.
fn item(token: &str) -> Cow<'_, str> {
    if token.is_empty() || parse_number(token).is_some() {
        return token.into();
    }
    match legacy_exponents(token) {
        Cow::Owned(new) => new.replace(' ', "*").into(),
        same => same,
    }
}

/// En liste: leddene skilles som i `hypothesis` (mellomrom, semikolon, og komma utenfor
/// parenteser), og hvert ledd er et felt.
fn list(value: &mut Value) {
    let Value::String(text) = value else { return };
    let mut out = String::with_capacity(text.len());
    let (mut start, mut depth) = (0, 0i32);
    for (at, c) in text.char_indices() {
        depth += match c {
            '(' | '[' | '{' => 1,
            ')' | ']' | '}' => -1,
            _ => 0,
        };
        let word_end = c.is_whitespace() || c == ';';
        if word_end || (c == ',' && depth == 0) {
            out.push_str(&item(&text[start..at]));
            out.push(c);
            start = at + c.len_utf8();
            if word_end {
                depth = 0;
            }
        }
    }
    out.push_str(&item(&text[start..]));
    *text = out;
}

/// Oppgaven slik den skal leses, når den kommer fra en fil i `format`.
pub(crate) fn repaired(task: &Task, format: FormatVersion) -> Cow<'_, Task> {
    if format.reads_e_as_power() {
        return Cow::Borrowed(task);
    }
    let mut out = task.clone();
    rewrite_surface(&mut out.plane);
    rewrite_surface(&mut out.space);
    if let Some(state) = &mut out.probability {
        // Desimalkomma først, så et rent tall avgjøres slik det leses (`2,5e-3` er 0,0025).
        *state = crate::probability::with_points(state.take());
        crate::probability::fields(state, field, list);
    }
    if out == *task { Cow::Borrowed(task) } else { Cow::Owned(out) }
}
