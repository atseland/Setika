//! Gliderne en rad eier (G1, brukerens valg 2026-12-14): «Lag glidere» på `f(x) := a x e^(-k x)`
//! lager to skjulte tall-objekter som bare raden og grafen den viser følger. Navnene i raden
//! (`a`, `k`) står for dem i grafen ([`super::source::graphics_source`]); i alle andre rader, og
//! i svaret, er `a` og `k` fortsatt frie navn, så generelle svar forblir generelle. Eier ikke
//! hvordan raden tegnes (`sync`) eller hva som går med når den slettes (`removal`).

use super::above::Above;
use super::groups::companions;
use super::object_rows::defined_names;
use super::row::{Row, RowSlider};
use super::source::{Known, Walk, graphics_source_over, graphics_source_with};
use super::sync::{SLIDERS_ON_ENTER, drop_old_sides, set_shown, set_shown_with};
use crate::storage::document;
use crate::{CasRowDto, RowSliderDto, SliderDto, ValueDto};
use setika_expr::msg;
use setika_expr::{Expr, Message};
use setika_geo::{Construction, GeoError, ObjectId, ObjectKind, Sliders};

/// Navnene rad `row` (fra 1) trenger glidere for: det samme som `Sliders::Create` ville laget.
/// Prøves på `c`, som rulles tilbake; send en kopi hvis den ikke skal røres i det hele tatt.
pub(crate) fn undefined_in(
    c: &mut Construction,
    rows: &[Row],
    row: usize,
    above: Option<&Above>,
) -> Vec<String> {
    // Alt prøves bare. Navnene som mangler, kommer fra redigeringen, før regnearket ville blitt
    // holdt i takt; `try_out` hopper over det, så et nytt navn ikke tolker alle formlene (E10).
    let mut rows = rows.to_vec();
    let tried = c.try_out(|c| match rows[row - 1].object(c).map(|o| o.id) {
        // En vist rad som er skrevet om: prøv å gjøre objektet til det raden sier.
        Some(id) => graphics_source_over(above, &rows, row, c)
            .and_then(|expr| c.edit_input_with(id, expr, Sliders::Reject).map(drop)),
        None => set_shown(c, &mut rows, row, true, above),
    });
    match tried {
        Some(GeoError::UndefinedNames(names)) => names,
        // En konstruksjonskommando sier bare det første navnet den ikke kjenner. Står det der
        // kommandoen tar et tall (radien i `Sirkel(M, r)`), kan navnene der bli glidere (D364).
        Some(GeoError::UnknownName(name)) => graphics_source_over(above, &rows, row, c)
            .map(|expr| super::reading::slider_places(&expr, &|n| c.find(n).is_some(), c))
            .ok()
            .filter(|names| names.contains(&name))
            .unwrap_or_default(),
        _ => Vec::new(),
    }
}

/// Det skjulte navnet på glideren raden kaller `name`: `a_r1`, `a_r2`, … Et navn med understrek
/// (`w_1`) mister den, så navnet fortsatt leses som ett symbol. Har eleven alt skrevet navnet i en
/// rad (`a_r1 + 1`), hoppes det over, så raden ikke plutselig viser til glideren (E51).
fn hidden_name(c: &Construction, rows: &[Row], name: &str) -> String {
    let base = name.replace('_', "");
    (1..)
        .map(|n| format!("{base}_r{n}"))
        .find(|candidate| {
            !c.name_taken(candidate) && !rows.iter().any(|r| writes(&r.input, candidate))
        })
        .unwrap_or_default()
}

/// Står navnet `name` som et helt ord i teksten?
fn writes(text: &str, name: &str) -> bool {
    let word = |ch: char| ch.is_alphanumeric() || ch == '_';
    text.match_indices(name).any(|(at, _)| {
        let before = text[..at].chars().next_back();
        let after = text[at + name.len()..].chars().next();
        !before.is_some_and(word) && !after.is_some_and(word)
    })
}

/// Gi rad `row` (fra 1) en glider for hvert navn i `names` (verdi 1), og la raden følge dem: er
/// den vist, får objektet de nye navnene i definisjonen, ellers vises raden.
pub(crate) fn make_sliders(
    c: &mut Construction,
    rows: &mut [Row],
    row: usize,
    names: &[String],
    // Det radene over gir, når utregningen har det: hentes før gliderne endrer konstruksjonen.
    above: Option<&Above>,
) -> Result<(), GeoError> {
    let known = Known::of(above, rows, row, c);
    for name in names {
        if rows[row - 1].sliders.iter().any(|s| s.name == *name) {
            continue;
        }
        let id = c.add_hidden_slider(&hidden_name(c, rows, name))?;
        rows[row - 1].sliders.push(RowSlider { name: name.clone(), id });
    }
    match rows[row - 1].object(c).map(|o| o.id) {
        Some(id) => {
            let expr = graphics_source_with(known, rows, row, c)?;
            let sides = companions(c, rows, id);
            c.edit_input_with(id, expr, SLIDERS_ON_ENTER)?;
            drop_old_sides(c, rows, &sides);
            // «Lag glidere» viser raden; objektet kan stå skjult fra raden ventet på navnene
            // (E40 (7)).
            c.set_visible(id, true)?;
            rows[row - 1].hidden_by_engine = false;
        }
        None => set_shown_with(c, rows, row, true, known)?,
    }
    // Raden er skrevet om (`a x` til `b x`) mens grafen stod igjen: gliderne den ikke bruker lenger,
    // og som ingenting bygger på nå, går med i samme angresteg.
    drop_unused_sliders(c, rows, row)
}

/// Gliderne raden eier som ikke lenger står i teksten (raden er skrevet om), eller som en rad over
/// nå definerer (`k := 2`, #258), går med. Bygger noe annet enn raden selv på dem, blir de stående.
pub(crate) fn drop_unused_sliders(
    c: &mut Construction,
    rows: &mut [Row],
    row: usize,
) -> Result<(), GeoError> {
    if rows[row - 1].sliders.is_empty() {
        return Ok(());
    }
    // Raden leses slik CAS-raden leses: en skjult kurverad er fortsatt en funksjon (D357, E167).
    let above = Walk::above(rows, row, c);
    let Ok(expr) = above.parse(&rows[row - 1], row, c) else { return Ok(()) };
    let used = expr.free_symbols();
    let (keep, gone): (Vec<RowSlider>, Vec<RowSlider>) = rows[row - 1]
        .sliders
        .iter()
        .cloned()
        .partition(|s| used.contains(&s.name) && !above.locals().contains_key(&s.name));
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
pub(crate) fn slider_rows(dtos: &mut [std::sync::Arc<CasRowDto>], rows: &[Row], c: &Construction) {
    for (dto, row) in dtos.iter_mut().zip(rows) {
        // Bare en rad med glidere kopieres; de andre deler raden med utregningen (E10).
        if row.sliders.is_empty() && dto.row_sliders.is_empty() {
            continue;
        }
        std::sync::Arc::make_mut(dto).row_sliders = row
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
    // Raden leses slik CAS-raden leses: en skjult kurverad er fortsatt en funksjon (D357, P25).
    let parsed = Walk::above(rows, row, c).parse(saved, row, c)?;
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
        0.0 => "0".to_owned(),
        v => format!("{v}"),
    }
}

/// Navnene eleven ser for de skjulte gliderne (`a`, ikke `a_r1`). Alt som går ut til eleven i
/// objektene, svarene og a11y-teksten går gjennom den, og et skjult navn skrevet i en rad er et
/// ukjent navn ([`Display::hides`]).
#[derive(Debug, Default, Clone, PartialEq)]
pub(crate) struct Display {
    /// `(skjult navn, navn eleven ser)`.
    names: Vec<(String, String)>,
}

impl Display {
    pub(crate) fn of(c: &Construction) -> Display {
        if !document::has_row_sliders(c) {
            return Display::default();
        }
        let names = document::rows(c)
            .iter()
            .flat_map(|r| &r.sliders)
            .filter_map(|s| Some((c.get(s.id)?.name.clone(), s.name.clone())))
            .collect();
        Display { names }
    }

    pub(crate) fn is_empty(&self) -> bool {
        self.names.is_empty()
    }

    /// Er `name` navnet eleven ser for en radglider (`a`)?
    pub(crate) fn shows(&self, name: &str) -> bool {
        self.names.iter().any(|(_, shown)| shown == name)
    }

    /// Er `name` navnet på en av gliderne? Eleven skal ikke kunne skrive det.
    pub(crate) fn hides(&self, name: &str) -> bool {
        self.names.iter().any(|(hidden, _)| hidden == name)
    }

    /// Navnet eleven ser for objektet `name`.
    pub(crate) fn name<'a>(&'a self, name: &'a str) -> &'a str {
        self.names.iter().find(|(hidden, _)| hidden == name).map_or(name, |(_, shown)| shown)
    }

    pub(crate) fn expr(&self, expr: &Expr) -> Expr {
        if self.is_empty() {
            return expr.clone();
        }
        let mut shown = super::references::rewrite(expr, &|e| match e {
            Expr::Symbol(n) if self.hides(n) => Some(Expr::symbol(self.name(n).to_owned())),
            _ => None,
        });
        // Glideren selv: `a_r1 = 1` heter `a`.
        if let Expr::Assign { name, .. } = &mut shown {
            *name = self.name(name).to_owned();
        }
        shown
    }

    /// Tekst der de skjulte navnene er byttet ut, bare der de står som egne navn.
    pub(crate) fn text(&self, text: &str) -> String {
        self.names
            .iter()
            .fold(text.to_owned(), |text, (hidden, shown)| replace_name(&text, hidden, shown))
    }

    /// Som [`Display::text`] for LaTeX (`a_{r1}` blir `a`).
    pub(crate) fn latex(&self, latex: &str) -> String {
        self.names.iter().fold(latex.to_owned(), |latex, (hidden, shown)| {
            let from = setika_expr::to_latex(&Expr::symbol(hidden.clone()));
            let to = setika_expr::to_latex(&Expr::symbol(shown.clone()));
            replace_name(&latex, &from, &to)
        })
    }

    pub(crate) fn value(&self, value: ValueDto) -> ValueDto {
        if self.is_empty() {
            return value;
        }
        ValueDto { text: self.text(&value.text), latex: self.latex(&value.latex) }
    }
}

/// `text` med hvert `from` som står for seg selv (ikke midt i et lengre navn) byttet med `to`.
fn replace_name(text: &str, from: &str, to: &str) -> String {
    let part = |c: char| c.is_alphanumeric() || c == '_';
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(at) = rest.find(from) {
        let (before, after) = (&rest[..at], &rest[at + from.len()..]);
        let whole = !before.chars().next_back().is_some_and(part)
            && !after.chars().next().is_some_and(part);
        out.push_str(before);
        out.push_str(if whole { to } else { from });
        rest = after;
    }
    out.push_str(rest);
    out
}
