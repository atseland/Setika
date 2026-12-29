//! «Send til grafikk» for diagrammene i regnearket (B30 Q49).
//!
//! Linjediagrammet er koblet til arket: punktlistene viser til cellene og `Polylinje` går gjennom
//! dem, som punktene i regresjonen. Histogrammet er en kopi med faste tall, for klassegrensene
//! står som intervalltekst i cellene, og ingen referanse kan følge dem. Frekvenser koblet til
//! cellene med faste grenser ville gitt et galt histogram så snart et intervall endres.

use serde::Serialize;
use setika_expr::commands::{self, Op, PathOp};
use setika_expr::{BinaryOp, Expr, msg};
use setika_geo::spreadsheet::{CellRange, CellRef, Value as CellValue};
use setika_geo::{Construction, LabelContent, SheetChart};

use super::charts::view;
use super::lists::cell_symbol;
use crate::cas::rows::defined_names;
use crate::panels::python_graphics::number;
use crate::storage::document;
use crate::{DocSettings, ErrorDto, Session};

/// Punktene grafikkutsnittet skal ramme inn: linjens punkter, eller hjørnene i søylene. `shared`:
/// oppgaven har objekter i grafikken fra før, så sendingen lar aksenavn og målestokk stå.
#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ChartFigure {
    pub points: Vec<[f64; 2]>,
    pub error: Option<ErrorDto>,
    pub shared: bool,
}

enum Objects {
    /// Én punktliste per serie.
    Line(Vec<Vec<Expr>>),
    Histogram {
        edges: Vec<Expr>,
        frequencies: Vec<Expr>,
    },
}

fn invalid() -> ErrorDto {
    msg!("sheet.chartData").into()
}

fn literal(value: f64) -> Result<Expr, ErrorDto> {
    number(value).ok_or_else(invalid)
}

/// Avrundet til 12 sifre, så 0.3 − 0.2 ikke blir stående som 0.09999999999999998 i uttrykket.
fn rounded(value: f64) -> Result<f64, ErrorDto> {
    format!("{value:.11e}").parse().map_err(|_| invalid())
}

/// Objektene for `chart`, med punktene de tegner. `relative`: histogrammets frekvenstetthet delt
/// på antall observasjoner, så arealet er 1.
fn figure(
    c: &Construction,
    chart: &SheetChart,
    relative: bool,
) -> Result<(Objects, Vec<[f64; 2]>), ErrorDto> {
    let s = c.sheet();
    let (shown, rows) = view(s, chart);
    if shown.values.is_empty() {
        return Err(invalid());
    }
    let width = CellRange::new(chart.first, chart.last).width();
    let beside = |first: CellRef, j: u16| CellRef::new(first.col() + j, first.row());
    let mut points = Vec::new();
    match chart.kind.as_str() {
        "line" => {
            let mut series = vec![Vec::new(); usize::from(width - 1)];
            for &first in &rows {
                let CellValue::Number(x) = *s.value(first) else {
                    return Err(msg!("sheet.chartNumericX", cell = first.to_string()).into());
                };
                for (j, items) in (1..width).zip(&mut series) {
                    let cell = beside(first, j).ok_or_else(invalid)?;
                    // Linjen brytes ved en tom celle.
                    match s.value(cell) {
                        CellValue::Empty => {}
                        value => points.push([x, value.number().ok_or_else(invalid)?]),
                    }
                    items.push(Expr::Tuple(vec![cell_symbol(c, first)?, cell_symbol(c, cell)?]));
                }
            }
            Ok((Objects::Line(series), points))
        }
        "histogram" => {
            let classes = rows
                .iter()
                .map(|&first| {
                    let CellValue::Interval(_, a, b) = *s.value(first) else { return None };
                    let f = s.value(beside(first, 1)?).number()?;
                    Some((a, b, f))
                })
                .collect::<Option<Vec<_>>>()
                .ok_or_else(invalid)?;
            let total = rounded(classes.iter().map(|c| c.2).sum())?;
            if relative && total <= 0. {
                return Err(msg!("sheet.chartNoObservations").into());
            }
            let mut limits = vec![classes.first().ok_or_else(invalid)?.0];
            limits.extend(classes.iter().map(|c| c.1));
            // `Histogram` tegner frekvensen selv når klassene er like brede, og deler ellers på
            // bredden. Søylene her skal alltid vise tettheten, så vi spør hva den gjør med 1.
            let factors = setika_num::grouped_heights(&limits, &vec![1.; classes.len()])
                .ok_or_else(invalid)?;
            let mut edges = vec![literal(limits[0])?];
            let mut frequencies = Vec::new();
            for ((a, b, f), factor) in classes.into_iter().zip(factors) {
                let width = rounded(b - a)?;
                let observations = if relative { total } else { 1. };
                points.extend([[a, 0.], [b, f / width / observations]]);
                edges.push(literal(b)?);
                #[expect(clippy::float_cmp, reason = "faktoren er nøyaktig 1 når den ikke deler")]
                let own = if factor == 1. { width } else { 1. };
                let divisor = rounded(own * observations)?;
                #[expect(clippy::float_cmp, reason = "å dele på 1 skrives ikke")]
                let value = if divisor == 1. {
                    literal(f)?
                } else {
                    Expr::binary(BinaryOp::Div, literal(f)?, literal(divisor)?)
                };
                frequencies.push(value);
            }
            Ok((Objects::Histogram { edges, frequencies }, points))
        }
        _ => Err(invalid()),
    }
}

/// Legg objektene inn med ledige navn: `data1` og `data1Linje`, eller `histogram1`. Histogrammet
/// får `caption` som synlig bildetekst, så det sier hva søylene viser uansett hva aksen heter.
/// Legg diagrammet inn og gi navnene på objektene som viser det (histogrammet eller hver linje).
fn add(
    c: &mut Construction,
    objects: Objects,
    caption: &str,
) -> Result<Vec<String>, setika_geo::GeoError> {
    let taken = defined_names(&document::rows(c));
    let free = |c: &Construction, name: &str| !c.name_taken(name) && !taken.contains(name);
    let mut shown = Vec::new();
    match objects {
        Objects::Line(series) => {
            let mut n = 0;
            for items in series {
                let (name, line) = loop {
                    n += 1;
                    let (name, line) = (format!("data{n}"), format!("data{n}Linje"));
                    if free(c, &name) && free(c, &line) {
                        break (name, line);
                    }
                };
                c.input(Expr::assign(name.clone(), None, Expr::List(items)))?;
                let call = Expr::call(
                    commands::norwegian(Op::Path(PathOp::Polyline)),
                    vec![Expr::symbol(name)],
                );
                c.input(Expr::assign(line.clone(), None, call))?;
                shown.push(line);
            }
        }
        Objects::Histogram { edges, frequencies } => {
            let mut n = 1;
            while !free(c, &format!("histogram{n}")) {
                n += 1;
            }
            let call = Expr::call(
                commands::norwegian(Op::Path(PathOp::Histogram)),
                // Ordet gjør lesningen entydig også når grensene kunne vært rådata (E24).
                vec![
                    Expr::List(edges),
                    Expr::List(frequencies),
                    Expr::symbol(setika_geo::HISTOGRAM_FREQUENCIES),
                ],
            );
            let name = format!("histogram{n}");
            c.input(Expr::assign(name.clone(), None, call))?;
            shown.push(name.clone());
            let histogram = c.find(&name).and_then(|id| Some((id, c.get(id)?.style.clone())));
            if let Some((id, mut style)) = histogram {
                style.label_visible = true;
                style.look.label_content = LabelContent::Caption;
                style.look.caption = caption.to_owned();
                c.set_style(id, style)?;
            }
        }
    }
    Ok(shown)
}

impl Session {
    fn chart_objects(
        &self,
        index: usize,
        relative: bool,
    ) -> Result<(Objects, Vec<[f64; 2]>), ErrorDto> {
        let c = self.construction();
        let chart = c.sheet_extras().charts.get(index).ok_or_else(|| msg!("sheetRange"))?;
        figure(c, chart, relative)
    }

    pub(super) fn sheet_chart_figure(&self, index: usize, relative: bool) -> ChartFigure {
        let shared = self.has_plane_figures();
        match self.chart_objects(index, relative) {
            Ok((_, points)) => ChartFigure { points, error: None, shared },
            Err(error) => ChartFigure { points: vec![], error: Some(error), shared },
        }
    }

    /// Send diagram `index` til grafikken og bruk `settings` (aksenavn og målestokk), alt som ett
    /// angresteg. Har oppgaven figurer fra før, står de. Navnet y-aksen i `settings` skulle fått, er
    /// uansett histogrammets bildetekst.
    pub(super) fn sheet_chart_to_graphics(
        &mut self,
        index: usize,
        relative: bool,
        mut settings: DocSettings,
    ) -> Result<(), ErrorDto> {
        let shared = self.has_plane_figures();
        let (objects, _) = self.chart_objects(index, relative)?;
        let caption = &settings.graphics.y_label;
        let names = self
            .with_rows(|s| s.construction_mut().transaction(|c| add(c, objects, caption)))
            .map_err(|e| ErrorDto::from(crate::errors::geo_error(&e, None)))?;
        if !shared {
            // Aksene følger diagrammet så lenge det er synlig (E80, `panels/axes_origin.rs`).
            settings.graphics.axes_from = names;
            self.set_views_with_last_step(settings);
        }
        Ok(())
    }
}
