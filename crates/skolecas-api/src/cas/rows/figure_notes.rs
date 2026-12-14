//! Det figuren sier om en rad: glidere som mangler, forklaringen når en kommando får feil argumenter, og
//! «Fra figuren: …». Eier ikke tegningen av raden (`sync`).

use super::locals::Locals;
use super::row::Row;
use super::source::graphics_source;
use super::sync::{may_draw, set_shown};
use crate::ErrorDto;
use crate::cas::engine::SymbolicCas;
use skolecas_expr::Expr;
use skolecas_expr::Message;
use skolecas_expr::commands::{self};
use skolecas_expr::msg;
use skolecas_geo::Sliders;
use skolecas_geo::{Construction, GeoError, ObjectKind};
use std::collections::BTreeSet;

/// Navnene som må bli glidere før rad `row` kan vises, eller før objektet til en vist rad som er
/// skrevet om (`f(x) = a x^2`), kan følge teksten. Glidere lages ikke ved Enter (brukerens valg
/// S1, `SLIDERS_ON_ENTER`), så raden spør med «Lag glidere». Visningen prøves på en kopi av
/// konstruksjonen (`trial`, laget første gang den trengs), og bare når raden har et navn som
/// ikke er definert.
pub(super) fn wanted_sliders(
    c: &Construction,
    rows: &[Row],
    row: usize,
    locals: &Locals,
    trial: &mut Option<Construction>,
) -> Vec<String> {
    let saved = &rows[row - 1];
    let Ok(expr) = c.parse_over(&locals.figure, &saved.input) else { return Vec::new() };
    let params: BTreeSet<&String> = match &expr {
        Expr::Assign { params: Some(p), .. } => p.iter().collect(),
        _ => BTreeSet::new(),
    };
    let unknown = expr.free_symbols().into_iter().any(|n| {
        !matches!(n.as_str(), "x" | "y" | "z")
            && !params.contains(&n)
            && !locals.contains_key(n.as_str())
            && c.find(&n).is_none()
    });
    if !unknown || !may_draw(saved, row, rows, c) {
        return Vec::new();
    }
    let copy = trial.get_or_insert_with(|| c.clone());
    let mut rows = rows.to_vec();
    let tried = copy.transaction(|copy| {
        match rows[row - 1].object(copy).map(|o| o.id) {
            // En vist rad som er skrevet om: prøv å gjøre objektet til det raden sier.
            Some(id) => {
                let expr = graphics_source(&rows, row, copy)?;
                copy.edit_input_with(id, expr, Sliders::Reject)?;
            }
            None => set_shown(copy, &mut rows, row, true, Sliders::Reject)?,
        }
        // Alt prøves bare; kopien rulles tilbake.
        Err::<(), _>(GeoError::Symbolic(msg!("row.noObject")))
    });
    match tried {
        Err(GeoError::UndefinedNames(names)) => names,
        _ => Vec::new(),
    }
}

/// Lot motoren raden stå uregnet: det samme uttrykket, eller samme kommando med navnene satt inn
/// (`Skjæring(f, g)` blir `Skjæring(x^2, x^2)`, L3-C-8)?
pub(super) fn left_as_written(result: Option<&Expr>, full: &Expr) -> bool {
    match (result, full) {
        (Some(Expr::Call { name: a, .. }), Expr::Call { name: b, .. }) => a == b,
        (result, full) => result == Some(full),
    }
}

/// Forklaringen figuren gir når en konstruksjonskommando får argumenter den ikke kan bruke
/// (`Midtpunkt(A, 3, 4)`, `Skjæring(a, y = x)`, `Normal(1, 2)`). Motoren
/// har da bare en uklar feil (`cas.notPoint`) eller lar kallet stå uregnet. Kallet prøves på en
/// kopi av konstruksjonen (`trial`), som rulles tilbake. `None` når figuren godtar kallet, eller
/// feilen ikke forklarer argumentene (et navn som ikke er definert, gir «Lag glidere»).
pub(super) fn figure_refusal(
    c: &Construction,
    rows: &[Row],
    row: usize,
    full: &Expr,
    trial: &mut Option<Construction>,
) -> Option<Message> {
    let value = match full {
        Expr::Assign { params: None, .. } => full.assigned_value().unwrap_or(full),
        other => other,
    };
    let Expr::Call { name, .. } = value else { return None };
    if !commands::named(name).any(|r| r.owner() != commands::Owner::Cas) {
        return None;
    }
    let expr = graphics_source(rows, row, c).ok()?;
    let copy = trial.get_or_insert_with(|| c.clone());
    let mut refused = None;
    let _ = copy.transaction(|copy| {
        if let Err(e) = copy.input_with(expr, Sliders::Reject) {
            refused = Some(e);
        }
        // Alt prøves bare; kopien rulles tilbake.
        Err::<(), _>(GeoError::Symbolic(msg!("row.noObject")))
    });
    match refused? {
        e @ (GeoError::Arguments { .. } | GeoError::WrongType { .. }) => Some(e.message()),
        GeoError::InvalidDefinition(m) | GeoError::InvalidExpression(m) if m.is_sentence() => {
            Some(m)
        }
        // `Boksplott(3)`: uten melding sto kallet uregnet (A6).
        GeoError::InvalidExpression(m) if m.is("geo.listRequired") => Some(msg!("list.required")),
        _ => None,
    }
}

/// Gliderne raden bruker uten å eie dem: navn i raden som ikke er definert i en tidligere rad,
/// og som er en glider i figuren.
pub(super) fn used_sliders(
    saved: &Row,
    expr: &Expr,
    c: &Construction,
    locals: &Locals,
) -> Vec<u64> {
    let own = saved.graphics;
    let params: BTreeSet<&String> = match expr {
        Expr::Assign { params: Some(p), .. } => p.iter().collect(),
        _ => BTreeSet::new(),
    };
    expr.free_symbols()
        .iter()
        // Gliderne står i rader over (H1), så også navn definert over gjelder, men ikke en glider
        // raden selv eller en rad under eier.
        .filter(|n| !params.contains(n) && !locals.is_below(n.as_str()))
        .filter_map(|n| c.find(n))
        .filter(|id| Some(*id) != own)
        .filter(|id| c.get(*id).is_some_and(|o| o.slider.is_some()))
        .map(|id| id.0)
        .collect()
}

/// «Fra figuren: a = 1, f(x) = x²»: tall med verdi, funksjoner med definisjon og andre objekter
/// med navn. `None` når raden ikke bruker noe fra figuren.
pub(super) fn figure_message(
    c: &Construction,
    cas: &SymbolicCas,
    names: &BTreeSet<String>,
) -> Option<ErrorDto> {
    let entries: Vec<Message> = names
        .iter()
        .filter_map(|name| {
            let object = c.get(c.find(name)?)?;
            let dto = crate::object::dto(c, object, cas);
            let (text, latex) = match object.kind {
                // Et tall skrevet rett ut («a = 1») har definisjonen som verdi.
                ObjectKind::Number | ObjectKind::Angle => {
                    match dto.decimal_value.or(dto.exact_value) {
                        Some(value) => (
                            format!("{name} = {}", value.text),
                            format!("{name} = {}", value.latex),
                        ),
                        None => (dto.text, dto.latex),
                    }
                }
                ObjectKind::Function => (dto.text, dto.latex),
                _ => (name.clone(), name.clone()),
            };
            Some(msg!("math.value", text = text).with("latex", latex))
        })
        .collect();
    (!entries.is_empty()).then(|| msg!("cas.fromFigure", names = entries).into())
}
