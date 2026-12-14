//! Gliderne en rad eier (G1, brukerens valg 2026-12-14): «Lag glidere» på `f(x) := a x e^(-k x)`
//! lager to skjulte tall-objekter som bare raden og grafen den viser følger. Navnene i raden
//! (`a`, `k`) står for dem i grafen ([`super::source::graphics_source`]); i alle andre rader, og
//! i svaret, er `a` og `k` fortsatt frie navn, så generelle svar forblir generelle. Eier ikke
//! hvordan raden tegnes (`sync`) eller hva som går med når den slettes (`removal`).

use super::groups::companions;
use super::locals::locals_before;
use super::object_rows::defined_names;
use super::row::{Row, RowSlider};
use super::source::graphics_source;
use super::sync::{SLIDERS_ON_ENTER, drop_old_sides, set_shown};
use crate::{CasRowDto, RowSliderDto, SliderDto};
use skolecas_expr::msg;
use skolecas_expr::{Expr, Message};
use skolecas_geo::{Construction, GeoError, ObjectId, ObjectKind, Sliders};

/// Navnene rad `row` (fra 1) trenger glidere for: det samme som `Sliders::Create` ville laget.
/// Prøves på `c`, som rulles tilbake; send en kopi hvis den ikke skal røres i det hele tatt.
pub(crate) fn undefined_in(c: &mut Construction, rows: &[Row], row: usize) -> Vec<String> {
    let mut rows = rows.to_vec();
    let mut found = Vec::new();
    let _ = c.transaction(|c| {
        let tried = match rows[row - 1].object(c).map(|o| o.id) {
            // En vist rad som er skrevet om: prøv å gjøre objektet til det raden sier.
            Some(id) => graphics_source(&rows, row, c)
                .and_then(|expr| c.edit_input_with(id, expr, Sliders::Reject).map(drop)),
            None => set_shown(c, &mut rows, row, true),
        };
        if let Err(GeoError::UndefinedNames(names)) = tried {
            found = names;
        }
        // Alt prøves bare.
        Err::<(), _>(GeoError::Symbolic(msg!("row.noObject")))
    });
    found
}

/// Det skjulte navnet på glideren raden kaller `name`: `a_r1`, `a_r2`, … Eleven skriver det ikke.
/// Et navn med understrek (`w_1`) mister den, så navnet fortsatt leses som ett symbol.
fn hidden_name(c: &Construction, name: &str) -> String {
    let base = name.replace('_', "");
    (1..)
        .map(|n| format!("{base}_r{n}"))
        .find(|candidate| !c.name_taken(candidate))
        .unwrap_or_default()
}

/// Gi rad `row` (fra 1) en glider for hvert navn i `names` (verdi 1), og la raden følge dem: er
/// den vist, får objektet de nye navnene i definisjonen, ellers vises raden.
pub(crate) fn make_sliders(
    c: &mut Construction,
    rows: &mut [Row],
    row: usize,
    names: &[String],
) -> Result<(), GeoError> {
    for name in names {
        if rows[row - 1].sliders.iter().any(|s| s.name == *name) {
            continue;
        }
        let id = c.add_hidden_slider(&hidden_name(c, name))?;
        rows[row - 1].sliders.push(RowSlider { name: name.clone(), id });
    }
    match rows[row - 1].object(c).map(|o| o.id) {
        Some(id) => {
            let expr = graphics_source(rows, row, c)?;
            let sides = companions(c, rows, id);
            c.edit_input_with(id, expr, SLIDERS_ON_ENTER)?;
            drop_old_sides(c, &sides);
            Ok(())
        }
        None => set_shown(c, rows, row, true),
    }
}

/// Gliderne raden eier som ikke lenger står i teksten (raden er skrevet om), går med. Bygger noe
/// annet enn raden selv på dem, blir de stående.
pub(crate) fn drop_unused_sliders(
    c: &mut Construction,
    rows: &mut [Row],
    row: usize,
) -> Result<(), GeoError> {
    if rows[row - 1].sliders.is_empty() {
        return Ok(());
    }
    let locals = locals_before(rows, row, c);
    let Ok(expr) = c.parse_over(&locals.figure, &rows[row - 1].input) else { return Ok(()) };
    let used = expr.free_symbols();
    let (keep, gone): (Vec<RowSlider>, Vec<RowSlider>) =
        rows[row - 1].sliders.iter().cloned().partition(|s| used.contains(&s.name));
    let mut kept = keep;
    for slider in gone {
        if c.deletion_set(&[slider.id]).len() == 1 {
            c.delete(slider.id)?;
        } else {
            kept.push(slider);
        }
    }
    rows[row - 1].sliders = kept;
    Ok(())
}

/// Id-ene til alle glidere radene eier.
pub(super) fn owned_sliders(rows: &[Row]) -> impl Iterator<Item = ObjectId> + '_ {
    rows.iter().flat_map(|r| r.sliders.iter().map(|s| s.id))
}

/// Skriv gliderne hver rad eier inn i svarene, med verdiene de har nå. Legges på etter at radene
/// er husket, siden en glider endrer verdien uten at svaret på raden endres.
pub(crate) fn slider_rows(dtos: &mut [CasRowDto], rows: &[Row], c: &Construction) {
    for (dto, row) in dtos.iter_mut().zip(rows) {
        dto.row_sliders = row
            .sliders
            .iter()
            .filter_map(|s| {
                let object = c.get(s.id)?;
                let spec = object.slider?;
                let value = object.value.as_number()?;
                Some(RowSliderDto {
                    id: s.id.0,
                    name: s.name.clone(),
                    slider: SliderDto { value, min: spec.min, max: spec.max, step: spec.step },
                })
            })
            .collect();
    }
}

/// Teksten som gjør verdiene til gliderne i rad `row` (fra 1) til en ny definisjon:
/// `g(x) := Bytt(f(x); a = 3, k = 2)`, med neste ledige funksjonsnavn og verdiene med
/// desimalpunktum. Raden kjøres ikke; grensesnittet legger teksten i inntastingsfeltet.
pub(crate) fn use_values_text(
    c: &Construction,
    rows: &[Row],
    row: usize,
) -> Result<String, Message> {
    let saved = row.checked_sub(1).and_then(|i| rows.get(i)).ok_or_else(|| msg!("row.missing"))?;
    if saved.sliders.is_empty() {
        return Err(msg!("cas.noRowSliders"));
    }
    let values: Vec<String> = saved
        .sliders
        .iter()
        .filter_map(|s| {
            let value = c.get(s.id)?.value.as_number()?;
            Some(format!("{} = {}", s.name, number_text(value)))
        })
        .collect();
    let locals = locals_before(rows, row, c);
    let parsed = c.parse_over(&locals.figure, &saved.input).map_err(|e| e.message)?;
    let by = values.join(", ");
    Ok(match &parsed {
        Expr::Assign { name, params: Some(params), .. } => {
            let call = format!("{name}({})", params.join(", "));
            let fresh = c.free_name(ObjectKind::Function, &defined_names(rows));
            format!("{fresh}({}) := Bytt({call}; {by})", params.join(", "))
        }
        Expr::Assign { name, params: None, .. } => format!("Bytt({name}; {by})"),
        _ => format!("Bytt({}; {by})", saved.input.trim()),
    })
}

/// Tallet med desimalpunktum, uten eksponent: komma ville gitt et par i en kommando.
fn number_text(value: f64) -> String {
    match value {
        v if v == 0.0 => "0".to_owned(),
        v => format!("{v}"),
    }
}
