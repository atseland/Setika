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
//! Feltene i sannsynlighet, hypotesetest og tabell skrives heller ikke om: `format::field_value`
//! leser et rent tall som `2e-3` som 0,002 også før B18, og bare et sammensatt uttrykk med
//! e-notasjon (`2e-3*2`) endrer verdi. Å skrive om feltene ville gjort `2e-3` til Eulers tall der
//! (forslag fra implementereren).

use std::borrow::Cow;

use serde_json::Value;
use skolecas_doc::{FormatVersion, SurfaceContent, Task};
use skolecas_expr::legacy_exponents;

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

/// Oppgaven slik den skal leses, når den kommer fra en fil i `format`.
pub(crate) fn repaired(task: &Task, format: FormatVersion) -> Cow<'_, Task> {
    if format.reads_e_as_power() {
        return Cow::Borrowed(task);
    }
    let mut out = task.clone();
    rewrite_surface(&mut out.plane);
    rewrite_surface(&mut out.space);
    if out == *task { Cow::Borrowed(task) } else { Cow::Owned(out) }
}
