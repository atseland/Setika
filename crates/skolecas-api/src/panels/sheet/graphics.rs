//! «Send til grafikk» for diagrammene i regnearket (B30 Q49).
//!
//! Linjediagrammet er koblet til arket: punktlistene viser til cellene og `Polylinje` går gjennom
//! dem, som punktene i regresjonen. Histogrammet er en kopi med faste tall, for klassegrensene
//! står som intervalltekst i cellene, og ingen referanse kan følge dem. Frekvenser koblet til
//! cellene med faste grenser ville gitt et galt histogram så snart et intervall endres.

use serde::Serialize;
use skolecas_expr::commands::{self, Op, PathOp};
use skolecas_expr::{BinaryOp, Expr, msg};
use skolecas_geo::spreadsheet::{CellRange, CellRef, Sheet, Value as CellValue};
use skolecas_geo::{Construction, SheetChart};

use super::charts::view;
use crate::cas::rows::defined_names;
use crate::panels::python_graphics::number;
use crate::storage::document;
use crate::{DocSettings, ErrorDto, Session};

/// Punktene grafikkutsnittet skal ramme inn: linjens punkter, eller hjørnene i søylene.
#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ChartFigure {
    pub points: Vec<[f64; 2]>,
    pub error: Option<ErrorDto>,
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

/// Objektene for `chart`, med punktene de tegner. `relative`: histogrammets frekvenstetthet delt
/// på antall observasjoner, så arealet er 1.
fn figure(
    s: &Sheet,
    chart: &SheetChart,
    relative: bool,
) -> Result<(Objects, Vec<[f64; 2]>), ErrorDto> {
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
                    let y = s.value(cell).number().ok_or_else(invalid)?;
                    points.push([x, y]);
                    items.push(Expr::Tuple(vec![
                        Expr::symbol(first.to_string()),
                        Expr::symbol(cell.to_string()),
                    ]));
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
            // Avrundet, så 0.1 + 0.2 ikke blir stående som 0.30000000000000004 i uttrykket.
            let total: f64 = classes.iter().map(|c| c.2).sum();
            let total: f64 = format!("{total:.11e}").parse().map_err(|_| invalid())?;
            if relative && total <= 0. {
                return Err(msg!("sheet.chartNoObservations").into());
            }
            let mut edges = vec![literal(classes.first().ok_or_else(invalid)?.0)?];
            let mut frequencies = Vec::new();
            for (a, b, f) in classes {
                let height = f / (b - a) / if relative { total } else { 1. };
                points.extend([[a, 0.], [b, height]]);
                edges.push(literal(b)?);
                frequencies.push(if relative {
                    Expr::binary(BinaryOp::Div, literal(f)?, literal(total)?)
                } else {
                    literal(f)?
                });
            }
            Ok((Objects::Histogram { edges, frequencies }, points))
        }
        _ => Err(invalid()),
    }
}

/// Legg objektene inn med ledige navn: `data1` og `data1Linje`, eller `histogram1`.
fn add(c: &mut Construction, objects: Objects) -> Result<(), skolecas_geo::GeoError> {
    let taken = defined_names(&document::rows(c));
    let free = |c: &Construction, name: &str| !c.name_taken(name) && !taken.contains(name);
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
                c.input(Expr::assign(line, None, call))?;
            }
        }
        Objects::Histogram { edges, frequencies } => {
            let mut n = 1;
            while !free(c, &format!("histogram{n}")) {
                n += 1;
            }
            let call = Expr::call(
                commands::norwegian(Op::Path(PathOp::Histogram)),
                vec![Expr::List(edges), Expr::List(frequencies)],
            );
            c.input(Expr::assign(format!("histogram{n}"), None, call))?;
        }
    }
    Ok(())
}

impl Session {
    fn chart_objects(
        &self,
        index: usize,
        relative: bool,
    ) -> Result<(Objects, Vec<[f64; 2]>), ErrorDto> {
        let c = self.construction();
        let chart = c.sheet_extras().charts.get(index).ok_or_else(|| msg!("sheetRange"))?;
        figure(c.sheet(), chart, relative)
    }

    pub(super) fn sheet_chart_figure(&self, index: usize, relative: bool) -> ChartFigure {
        match self.chart_objects(index, relative) {
            Ok((_, points)) => ChartFigure { points, error: None },
            Err(error) => ChartFigure { points: vec![], error: Some(error) },
        }
    }

    /// Send diagram `index` til grafikken og bruk `settings` (aksenavn og målestokk), alt som ett
    /// angresteg.
    pub(super) fn sheet_chart_to_graphics(
        &mut self,
        index: usize,
        relative: bool,
        settings: DocSettings,
    ) -> Result<(), ErrorDto> {
        let (objects, _) = self.chart_objects(index, relative)?;
        self.with_rows(|s| s.construction_mut().transaction(|c| add(c, objects)))
            .map_err(|e| ErrorDto::from(crate::errors::geo_error(&e, None)))?;
        self.set_settings_with_last_step(settings);
        Ok(())
    }
}
