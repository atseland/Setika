//! Punktet på en kurvefunksjon (B27, G3): `Punkt(r)` skrives om til `Punkt(r(a))` med en skjult
//! glider raden eier. Eier gjenkjenningen av kurven, bokstaven og gliderens grenser. Hvilke punkter
//! som kan dras, og hvor de havner, eier geo (`curve_point`).

use super::locals::locals_before;
use super::object_rows::defined_names;
use super::row::Row;
use super::row_sliders::make_sliders;
use super::source::{Curve, curve_above};
use crate::CasMode;
use crate::cas::engine;
use skolecas_expr::Expr;
use skolecas_expr::commands::{self, Op, SpaceOp, VectorOp};
use skolecas_geo::{Construction, Dimension, GeoError, SliderSpec};

/// Bokstavene glideren velges blant. `e`, `i`, `x`, `y`, `z` og `t` betyr noe annet.
const LETTERS: [&str; 16] =
    ["a", "b", "c", "d", "k", "m", "n", "p", "q", "s", "u", "v", "w", "h", "j", "l"];

/// Steget til glideren.
const STEP: f64 = 0.01;

/// En rad som setter et punkt på en kurve.
pub(crate) struct CurvePoint {
    /// Radens tekst med glideren skrevet inn.
    pub input: String,
    slider: String,
    curve: Curve,
}

/// `input` er `Punkt(r)` eller `A := Punkt(r)`, der `r` er en kurvefunksjon fra en rad over `row`.
pub(crate) fn curve_point(
    rows: &[Row],
    row: usize,
    c: &Construction,
    input: &str,
    mode: CasMode,
) -> Option<CurvePoint> {
    if engine::command_of(mode).is_some() {
        return None;
    }
    let locals = locals_before(rows, row, c);
    let parsed = c.parse_over(&locals.figure, input).ok()?;
    let call = match &parsed {
        Expr::Assign { params: None, .. } => parsed.assigned_value()?,
        other => other,
    };
    let Expr::Call { name, args } = call else { return None };
    let is_point = commands::named(name)
        .any(|c| matches!(c.op, Op::Vector(VectorOp::Point) | Op::Space(SpaceOp::Point)));
    let [Expr::Symbol(f)] = args.as_slice() else { return None };
    let curve = curve_here(rows, row, c, f).filter(|_| is_point)?;
    let slider = slider_name(rows, row, c, &curve);
    // Kurven er det siste i teksten før sluttparentesen.
    let at = input.rfind(f.as_str())?;
    let input = format!("{}{f}({slider}){}", &input[..at], &input[at + f.len()..]);
    Some(CurvePoint { input, slider, curve })
}

/// Er `name` en kurvefunksjon en rad definerer, så punktverktøyet kan sette et punkt på den?
pub(crate) fn is_curve_function(rows: &[Row], c: &Construction, name: &str) -> bool {
    curve_here(rows, rows.len() + 1, c, name).is_some()
}

/// Kurven fra en rad over, når den hører til flaten: en plankurve i planet, en romkurve i rommet.
/// Ellers finnes det ikke noe punkt å sette, og raden blir stående som skrevet.
fn curve_here(rows: &[Row], row: usize, c: &Construction, name: &str) -> Option<Curve> {
    let wanted = if c.dimension() == Dimension::Space { 3 } else { 2 };
    curve_above(rows, row, c, name)
        .filter(|curve| curve.value.coordinates().is_some_and(|v| v.len() == wanted))
}

/// Den gliderbokstaven raden har fra før, ellers den første som er ledig.
fn slider_name(rows: &[Row], row: usize, c: &Construction, curve: &Curve) -> String {
    let mut taken = curve.value.free_symbols();
    taken.extend(curve.domain.iter().flat_map(Expr::free_symbols));
    taken.insert(curve.param.clone());
    taken.extend(defined_names(rows));
    let own = rows.get(row - 1).and_then(|r| r.sliders.first());
    if let Some(slider) = own.filter(|s| !taken.contains(&s.name)) {
        return slider.name.clone();
    }
    taken.extend(rows.iter().flat_map(|r| &r.sliders).map(|s| s.name.clone()));
    let numbered = (1..).map(|n| format!("a{n}"));
    LETTERS
        .iter()
        .map(|l| (*l).to_owned())
        .chain(numbered)
        .find(|name| !taken.contains(name) && !c.name_taken(name))
        .unwrap_or_default()
}

/// Gi rad `row` (fra 1) glideren, innenfor definisjonsmengden, og vis punktet.
pub(crate) fn place_slider(
    c: &mut Construction,
    rows: &mut [Row],
    row: usize,
    point: &CurvePoint,
) -> Result<(), GeoError> {
    make_sliders(c, rows, row, std::slice::from_ref(&point.slider))?;
    let Some(slider) = rows[row - 1].sliders.iter().find(|s| s.name == point.slider) else {
        return Ok(());
    };
    let [min, max] = c.curve_parameter_range(point.curve.domain.as_ref(), &point.curve.param);
    let start = if min < 1.0 && 1.0 < max { 1.0 } else { f64::midpoint(min, max) };
    let id = slider.id;
    c.set_slider_range(id, SliderSpec { min, max, step: STEP, position: None })?;
    c.set_number(id, start)
}
