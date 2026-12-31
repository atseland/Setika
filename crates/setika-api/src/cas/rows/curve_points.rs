//! Punktet på en kurvefunksjon (B27, G3): `Punkt(r)` skrives om til `Punkt(r(a))` med en skjult
//! glider raden eier. Eier gjenkjenningen av kurven og av raden som satte punktet, bokstaven, at
//! gliderens grenser følger kurven, og `Tangentvektor(r, A)` i et slikt punkt. Hvilke grenser en
//! kurve gir, hvilke punkter som kan dras og hvor de havner, eier geo (`curve_point`).

use super::locals::Locals;
use super::object_rows::defined_names;
use super::parse::parse_row;
use super::references::rewrite;
use super::row::Row;
use super::row_sliders::make_sliders;
use super::source::{Curve, Walk, curve_above, is_tangent, with_own_sliders};
use crate::CasMode;
use crate::cas::engine;
use setika_expr::Expr;
use setika_expr::commands::{self, Op, Param, SpaceOp, VectorOp};
use setika_geo::{Construction, Dimension, GeoError, ObjectId, Point2, SliderSpec};
use std::cell::RefCell;

/// Bokstavene glideren velges blant. `e`, `i`, `x`, `y`, `z` og `t` betyr noe annet.
const LETTERS: [&str; 16] =
    ["a", "b", "c", "d", "k", "m", "n", "p", "q", "s", "u", "v", "w", "h", "j", "l"];

/// En rad som setter et punkt på en kurve.
pub(crate) struct CurvePoint {
    /// Radens tekst med glideren skrevet inn, eller `PunktPå(c, 0)` for en bane.
    pub input: String,
    /// Glideren og kurven for en kurvefunksjon; en bane (sirkel, graf, implisitt kurve) har ingen.
    slider: Option<(String, Curve)>,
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
    let parsed = c.parse(input).ok()?;
    let call = match &parsed {
        Expr::Assign { params: None, .. } => parsed.assigned_value()?,
        other => other,
    };
    let Expr::Call { name, args } = call else { return None };
    let is_point = commands::named(name)
        .any(|c| matches!(c.op, Op::Vector(VectorOp::Point) | Op::Space(SpaceOp::Point)));
    let [Expr::Symbol(f)] = args.as_slice() else { return None };
    if !is_point {
        return None;
    }
    // Kurven er det siste i teksten før sluttparentesen.
    let at = input.rfind(f.as_str())?;
    let Some(curve) = curve_here(rows, row, c, f) else {
        let own = match &parsed {
            Expr::Assign { name, .. } => Some(name.as_str()),
            _ => None,
        };
        return path_point(c, input, name, f, own);
    };
    let slider = slider_name(rows, row, c, &curve);
    let input = format!("{}{f}({slider}){}", &input[..at], &input[at + f.len()..]);
    Some(CurvePoint { input, slider: Some((slider, curve)) })
}

/// `Punkt(c)` for en bane i planet (sirkel, kjeglesnitt, linje, graf, implisitt kurve) blir
/// `PunktPå(c, 0)`, som punktverktøyet lager, og kan dras langs banen (E21 (2)). Ligger det et punkt
/// der fra før, starter det et annet sted ([`Construction::free_place`]). På en implisitt
/// kurve har eleven ikke oppgitt noen x, så raden får et anker på kurven, `PunktPå(c, x, y)`, med
/// to desimaler når det holder (F4).
fn path_point(
    c: &Construction,
    input: &str,
    call: &str,
    path: &str,
    own: Option<&str>,
) -> Option<CurvePoint> {
    if c.dimension() == Dimension::Space {
        return None;
    }
    let id = c.find(path)?;
    let object = c.get(id)?;
    if !object.kind.is_path() {
        return None;
    }
    let point_on = commands::norwegian(Op::Construction {
        tag: "PointOnObject",
        params: &[Param::Object, Param::Number],
    });
    let anchor = if c.is_implicit_curve(id) {
        // Finnes ikke noe punkt fra origo, står raden som skrevet.
        let p = c.point_on_implicit(id, Point2::new(0.0, 0.0))?;
        let round = |v: f64| (v * 100.0).round() / 100.0 + 0.0;
        let short = Point2::new(round(p.x), round(p.y));
        let p = if c.point_on_implicit(id, short).is_some() { short } else { p };
        format!("{}, {}", p.x, p.y)
    } else {
        setika_expr::to_text(&c.free_place(id, own))
    };
    let start = input.rfind(call)?;
    let end = input.rfind(')')?;
    (start < end).then(|| CurvePoint {
        input: format!("{}{point_on}({path}, {anchor}){}", &input[..start], &input[end + 1..]),
        slider: None,
    })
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
    let Some((name, curve)) = &point.slider else { return Ok(()) };
    make_sliders(c, rows, row, std::slice::from_ref(name), None)?;
    let Some(slider) = rows[row - 1].sliders.iter().find(|s| &s.name == name) else {
        return Ok(());
    };
    let spec = c.curve_parameter_slider(curve.domain.as_ref(), &curve.param);
    let start =
        if spec.min < 1.0 && 1.0 < spec.max { 1.0 } else { f64::midpoint(spec.min, spec.max) };
    let id = slider.id;
    c.set_slider_range(id, spec)?;
    c.set_number(id, start)
}

/// Det radene over en rad gir punktradene: navnene raden leses med og kurvene. Raden leses slik
/// CAS-raden leses, ikke med figurnavnene alene: er kurveraden skjult, er `r` ikke noe objekt, men
/// fortsatt en funksjon i dokumentet, så `r(a)` er et kall (D357, P25). Den som går gjennom
/// radene, gir det den har, så et punkt ikke krever en ny gjennomgang: hver tangent startet før en
/// gjennomgang som startet en for hver tangent over seg (S4 F1).
pub(super) struct Seen<'a> {
    pub locals: &'a Locals,
    pub curve: &'a dyn Fn(&str) -> Option<Curve>,
}

/// `Punkt(f(x))`, eller `f(x)` når kurven `f` er skrevet på punktform (E88), eventuelt med navn:
/// kurven `f` og argumentet `x`. `r(x)` for en vektorfunksjon er en posisjonsvektor (B27, G2).
fn point_call(seen: &Seen, rows: &[Row], row: usize, c: &Construction) -> Option<(String, Expr)> {
    let (parsed, _) = parse_row(rows.get(row.checked_sub(1)?)?, row, c, seen.locals).ok()?;
    let call = match &parsed {
        Expr::Assign { params: None, .. } => parsed.assigned_value()?,
        other => other,
    };
    let Expr::Call { name, args } = call else { return None };
    let is_point = commands::named(name)
        .any(|c| matches!(c.op, Op::Vector(VectorOp::Point) | Op::Space(SpaceOp::Point)));
    if !is_point {
        let [at] = args.as_slice() else { return None };
        let curve = (seen.curve)(name)?;
        return matches!(curve.value, Expr::Tuple(_)).then(|| (name.clone(), at.clone()));
    }
    let [Expr::Call { name: curve, args: at }] = args.as_slice() else { return None };
    let [at] = at.as_slice() else { return None };
    Some((curve.clone(), at.clone()))
}

/// Grensene gliderne i radene som setter et punkt på en kurve, skal ha slik kurvene er nå.
pub(crate) fn slider_ranges(rows: &[Row], c: &Construction) -> Vec<(ObjectId, SliderSpec)> {
    // Én gjennomgang av radene, ført videre fra rad til rad: dette kjøres for hvert steg en delt
    // glider dras (ytelse.md, post 4).
    let mut above: Option<Walk> = None;
    let mut ranges = Vec::new();
    for (index, saved) in rows.iter().enumerate().filter(|(_, saved)| !saved.sliders.is_empty()) {
        let row = index + 1;
        let walk = above.get_or_insert_with(|| Walk::above(rows, row, c));
        walk.reach(rows, row, c);
        let walk = &*walk;
        let seen = Seen { locals: walk.locals(), curve: &|name| walk.curve(name) };
        let Some((f, Expr::Symbol(at))) = point_call(&seen, rows, row, c) else { continue };
        let Some(slider) = saved.sliders.iter().find(|s| s.name == at) else { continue };
        let Some(curve) = walk.curve(&f) else { continue };
        ranges.push((slider.id, c.curve_parameter_slider(curve.domain.as_ref(), &curve.param)));
    }
    ranges
}

/// Gi gliderne de nye grensene der kurven gir andre enn i `before`, og hold verdien innenfor.
/// Grenser eleven har satt selv, står så langt de ligger i kurvens nye grenser, og snevres inn
/// ellers; ligger de helt utenfor, får glideren kurvens (E88). En radglider som ikke lenger setter
/// et punkt på en kurve, mister merket, så punktet ikke kan dras med den.
pub(crate) fn follow_ranges(
    c: &mut Construction,
    rows: &[Row],
    before: &[(ObjectId, SliderSpec)],
) -> Result<(), GeoError> {
    let now = slider_ranges(rows, c);
    for &(id, spec) in &now {
        if before.contains(&(id, spec)) {
            continue;
        }
        let was = before.iter().find(|(b, _)| *b == id).map(|(_, spec)| spec);
        let current = c.get(id).and_then(|o| o.slider);
        let own = current.filter(|s| was.is_some_and(|w| (w.min, w.max) != (s.min, s.max)));
        let spec = match own {
            Some(own) if own.min.max(spec.min) < own.max.min(spec.max) => {
                SliderSpec { min: own.min.max(spec.min), max: own.max.min(spec.max), ..own }
            }
            _ => spec,
        };
        c.set_slider_range(id, spec)?;
    }
    for id in rows.iter().flat_map(|r| &r.sliders).map(|s| s.id) {
        if now.iter().any(|(curve, _)| *curve == id) {
            continue;
        }
        if let Some(spec) = c.get(id).and_then(|o| o.slider).filter(|s| s.curve) {
            c.set_slider_range(id, SliderSpec { curve: false, ..spec })?;
        }
    }
    Ok(())
}

/// Parameteren til punktet `point` på kurven `curve`, sett fra rad `row` (fra 1): argumentet i
/// raden over som setter det med `Punkt(curve(…))`, og den raden.
fn point_parameter<'a>(
    seen: &Seen,
    rows: &'a [Row],
    row: usize,
    c: &Construction,
    curve: &str,
    point: &str,
) -> Option<(Expr, &'a Row)> {
    let named = |saved: &Row| {
        saved.shown_name(c) == Some(point)
            || matches!(setika_expr::parse(&saved.input),
                Ok(Expr::Assign { name, params: None, .. }) if name == point)
    };
    let above = row.saturating_sub(1).min(rows.len());
    let at = (1..=above).rev().find(|&r| named(&rows[r - 1]))?;
    let (f, argument) = point_call(seen, rows, at, c)?;
    (f == curve).then(|| (argument, &rows[at - 1]))
}

/// `Tangentvektor(r, A)` i rad `row`, der `A` er et punkt en rad over satte på `r`, skrevet med
/// punktets egen parameter (B27), lest med det `seen` gir. Grafikken (`in_graphics`) får radglideren selv, så pilen følger
/// når `A` dras. Svaret får bokstaven, og gir navnene som da ikke skal slås opp: de er frie, som i
/// punktets eget svar. `None` når raden ikke har noe slikt.
pub(super) fn tangent_at_point(
    expr: &Expr,
    rows: &[Row],
    row: usize,
    c: &Construction,
    in_graphics: bool,
    seen: &Seen,
) -> Option<(Expr, Vec<String>)> {
    let found = RefCell::new(None::<Vec<String>>);
    let written = rewrite(expr, &|e| {
        let Expr::Call { name, args } = e else { return None };
        let [Expr::Symbol(curve), Expr::Symbol(point)] = args.as_slice() else { return None };
        if !is_tangent(name) {
            return None;
        }
        let (argument, saved) = point_parameter(seen, rows, row, c, curve, point)?;
        let free = saved.sliders.iter().map(|s| s.name.clone());
        found.borrow_mut().get_or_insert_default().extend(free);
        let argument = if in_graphics { with_own_sliders(&argument, saved, c) } else { argument };
        Some(Expr::call(name, vec![args[0].clone(), argument]))
    });
    found.into_inner().map(|free| (written, free))
}
