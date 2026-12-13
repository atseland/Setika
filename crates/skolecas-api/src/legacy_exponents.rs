//! Filer fra før format 3.4, da `2e-3` betydde `2·e − 3` (B18). Uttrykkene i en slik fil skrives
//! om før de leses ([`skolecas_expr::legacy_exponents`]: `2e-3` blir `2 e-3`), så svarene ikke
//! endres. Hver omskriving kontrolleres mot den gamle lesingen; kan en tekst ikke skrives om med
//! samme betydning, åpnes ikke filen (`file.legacyExponent`). Neste lagring skriver den
//! omskrevne teksten i format 3.4. At eldre filer skal beholde betydningen sin, er orkestratorens
//! valg, ikke brukerens.
//!
//! Regnearket røres ikke: datatall har alltid lest `2e3` som 2000, og en formel med e-notasjon
//! var og er en feil som ber eleven velge (`cell.exponent`), med samme regel for hva som er
//! e-notasjon. Resten av en formel (`=2e-3A1`) leses alltid som før B18
//! (`skolecas_expr::parse_legacy_with` i `skolecas_sheet::formula`), uansett filformat.
//! Tekstsvar og bildetekster er ikke uttrykk.
//!
//! Feltene i sannsynlighet og hypotesetest leses med `format::field_value`: et rent tall går
//! utenom parseren og var 0,002 for `2e-3` også før B18, så det står urørt. Alt annet gikk til
//! parseren og skrives om (`2e-3*2` er fortsatt `2·e − 3·2`). Tabellverktøyets felt lagres ikke.

use std::borrow::Cow;

use serde_json::Value;
use skolecas_doc::{FormatVersion, SurfaceContent, Task};
use skolecas_expr::{Message, legacy_exponents};
use skolecas_geo::spreadsheet::parse_number;

fn rewrite(text: &mut String) -> Result<(), Message> {
    if let Cow::Owned(new) = legacy_exponents(text, true)? {
        *text = new;
    }
    Ok(())
}

fn texts(list: Option<&mut Value>) -> Result<(), Message> {
    for item in list.and_then(Value::as_array_mut).into_iter().flatten() {
        if let Value::String(text) = item {
            rewrite(text)?;
        }
    }
    Ok(())
}

fn rewrite_surface(surface: &mut SurfaceContent) -> Result<(), Message> {
    for object in &mut surface.objects {
        rewrite(&mut object.definition)?;
        if let Some(condition) = &mut object.style.condition {
            rewrite(condition)?;
        }
        if let Some(tool) = &mut object.tool_definition {
            texts(tool.get_mut("args"))?;
            texts(tool.get_mut("color_rule"))?;
        }
    }
    for row in &mut surface.cas_rows {
        rewrite(&mut row.input)?;
    }
    Ok(())
}

/// Et felt i panelet: et rent tall står urørt, se modulen.
fn field(value: &mut Value) -> Result<(), Message> {
    match value {
        Value::String(text) if parse_number(text).is_none() => rewrite(text),
        _ => Ok(()),
    }
}

/// Et ledd i en liste. Leddet har ikke mellomrom (det skiller leddene), så tallet settes i
/// parentes i stedet (`(2)e-3`).
fn item(token: &str) -> Result<Cow<'_, str>, Message> {
    if token.is_empty() || parse_number(token).is_some() {
        return Ok(token.into());
    }
    legacy_exponents(token, false)
}

/// En liste: leddene skilles som i `hypothesis` (mellomrom, semikolon, og komma utenfor
/// parenteser), og hvert ledd er et felt.
fn list(value: &mut Value) -> Result<(), Message> {
    let Value::String(text) = value else { return Ok(()) };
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
            out.push_str(&item(&text[start..at])?);
            out.push(c);
            start = at + c.len_utf8();
            if word_end {
                depth = 0;
            }
        }
    }
    out.push_str(&item(&text[start..])?);
    *text = out;
    Ok(())
}

/// Oppgaven slik den skal leses, når den kommer fra en fil i `format`.
pub(crate) fn repaired(task: &Task, format: FormatVersion) -> Result<Cow<'_, Task>, Message> {
    if format.reads_e_as_power() {
        return Ok(Cow::Borrowed(task));
    }
    let mut out = task.clone();
    rewrite_surface(&mut out.plane)?;
    rewrite_surface(&mut out.space)?;
    if let Some(state) = &mut out.probability {
        // Desimalkomma først, så et rent tall avgjøres slik det leses (`2,5e-3` er 0,0025).
        *state = crate::probability::with_points(state.take());
        let (mut single, mut listed) = (Ok(()), Ok(()));
        crate::probability::fields(
            state,
            |v| {
                if single.is_ok() {
                    single = field(v);
                }
            },
            |v| {
                if listed.is_ok() {
                    listed = list(v);
                }
            },
        );
        single?;
        listed?;
    }
    Ok(if out == *task { Cow::Borrowed(task) } else { Cow::Owned(out) })
}
