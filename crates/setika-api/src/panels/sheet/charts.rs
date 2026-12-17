use super::*;
use crate::Session;
use crate::format::decimal_text;
use setika_geo::{Construction, SheetChart};

pub(crate) fn views(c: &Construction) -> Vec<ChartView> {
    c.sheet_extras().charts.iter().map(|chart| view(c.sheet(), chart).0).collect()
}

pub(super) fn view(s: &Sheet, c: &SheetChart) -> (ChartView, Vec<CellRef>) {
    let mut sources = Vec::new();
    let mut out = ChartView {
        row: c.anchor.row(),
        col: c.anchor.col(),
        kind: c.kind.clone(),
        title: c.title.clone(),
        x: axis_name(&c.x, &c.x_unit),
        y: axis_name(&c.y, &c.y_unit),
        labels: vec![],
        series: vec![],
        values: vec![],
        widths: vec![],
        value_labels: vec![],
        value_note: String::new(),
    };
    let range = CellRange::new(c.first, c.last);
    if range.width() < 2 || range.width() > 13 || range.height() > 501 {
        return (out, sources);
    }
    let hist = c.kind == "histogram";
    let mut rows = range.cells().collect::<Vec<_>>();
    let w = usize::from(range.width());
    if has_header(s, &rows) {
        out.series = rows[1..w].iter().map(|r| shown_text(s, *r)).collect();
        rows.drain(..w);
    } else {
        out.series =
            rows[1..w].iter().map(|r| setika_geo::spreadsheet::column_name(r.col())).collect();
    }
    let mut last = None;
    for row in rows.chunks(w) {
        if row[1..].iter().any(|r| matches!(s.value(*r), CellValue::Empty))
            || hist && matches!(s.value(row[0]), CellValue::Empty)
        {
            continue;
        }
        let width = if hist {
            let CellValue::Interval(_, a, b) = s.value(row[0]) else {
                out.values.clear();
                break;
            };
            if last.is_some_and(|end: f64| end.total_cmp(a).is_ne()) {
                out.values.clear();
                break;
            }
            last = Some(*b);
            b - a
        } else {
            1.
        };
        let Some(values) = row[1..]
            .iter()
            .map(|r| {
                s.value(*r)
                    .number()
                    .map(|v| v / width)
                    .filter(|v| v.is_finite() && (!hist && c.kind != "pie" || *v >= 0.))
            })
            .collect::<Option<Vec<_>>>()
        else {
            out.values.clear();
            break;
        };
        sources.push(row[0]);
        if c.show_values && c.kind != "pie" {
            // Frekvensen og verdiene skrives som cellen viser dem; tettheten er regnet ut her.
            out.value_labels.push(if hist && !c.frequency {
                values.iter().map(|v| decimal_text(*v)).collect()
            } else {
                row[1..].iter().map(|r| shown_text(s, *r)).collect()
            });
        }
        out.labels.push(shown_text(s, row[0]));
        out.widths.push(width);
        out.values.push(values);
    }
    if c.kind == "pie" && out.values.iter().all(|v| v[0] == 0.) {
        out.values.clear();
    }
    if out.values.is_empty() {
        out.value_labels.clear();
    } else if c.show_values {
        if c.kind == "pie" {
            let sum: f64 = out.values.iter().map(|v| v[0]).sum();
            out.value_labels =
                out.values.iter().map(|v| vec![decimal_text(100. * v[0] / sum) + "%"]).collect();
        } else if hist {
            out.value_note = c.value_note.clone();
        }
    }
    (out, sources)
}

/// Overskrifter: den andre cellen i første rad er tekst.
fn has_header(s: &Sheet, cells: &[CellRef]) -> bool {
    matches!(s.value(cells[1]), CellValue::Text(_))
}

/// «Navn (enhet)»; uten navn bare «(enhet)».
fn axis_name(name: &str, unit: &str) -> String {
    match (name.trim(), unit.trim()) {
        (name, "") => name.to_owned(),
        ("", unit) => format!("({unit})"),
        (name, unit) => format!("{name} ({unit})"),
    }
}

/// Grensene for tekstene i et diagram, ved innsetting og ved lesing av fil.
pub(super) fn texts_fit(c: &SheetChart) -> bool {
    [&c.title, &c.x, &c.y, &c.value_note].iter().all(|v| v.len() <= 256)
        && [&c.x_unit, &c.y_unit].iter().all(|v| v.len() <= 64)
}

impl Session {
    pub(super) fn sheet_chart_headers(&self, range: &str) -> ChartHeaders {
        let _format = self.format_scope();
        let Ok(range) = parse_range(range).map_err(drop).and_then(|r| block(r).map_err(drop))
        else {
            return ChartHeaders::default();
        };
        let s = self.construction().sheet();
        let first = range.cells().take(usize::from(range.width())).collect::<Vec<_>>();
        if first.len() < 2 || !has_header(s, &first) {
            return ChartHeaders::default();
        }
        // Med flere serier har y-aksen ikke ett navn.
        let y = if first.len() == 2 { shown_text(s, first[1]) } else { String::new() };
        ChartHeaders { x: shown_text(s, first[0]), y }
    }

    pub(super) fn add_chart(&mut self, a: ChartArgs) -> Result<(), ErrorDto> {
        let range = block(parse_range(&a.range)?)?;
        let invalid = || ErrorDto::from(msg!("sheet.chartData"));
        if !SHEET_CHART_TYPES.contains(&a.kind.as_str())
            || (matches!(a.kind.as_str(), "column" | "pie" | "histogram") && range.width() != 2)
        {
            return Err(invalid());
        }
        let c = self.construction();
        let mut extras = c.sheet_extras().clone();
        if extras.charts.len() >= 50 {
            return Err(msg!("sheetTooLarge").into());
        }
        let anchor = CellRef::new(range.end().col().saturating_add(1), range.start().row())
            .unwrap_or(range.start());
        let chart = SheetChart {
            kind: a.kind,
            first: range.start(),
            last: range.end(),
            anchor,
            title: a.title,
            x: a.x,
            y: a.y,
            x_unit: a.x_unit,
            y_unit: a.y_unit,
            show_values: a.show_values,
            frequency: a.frequency,
            value_note: a.value_note,
        };
        if !texts_fit(&chart) || view(c.sheet(), &chart).0.values.is_empty() {
            return Err(invalid());
        }
        extras.charts.push(chart);
        self.construction_mut().set_sheet_extras(extras).map_err(|e| failed(&e))
    }

    fn edit_sheet_extra(
        &mut self,
        at: CellRef,
        property: &str,
        value: &str,
    ) -> Result<(), ErrorDto> {
        let mut extras = self.construction().sheet_extras().clone();
        if property == "marker" {
            if value.is_empty() {
                extras.markers.remove(&at.row());
            } else if setika_doc::is_subtask_letter(value) {
                extras.markers.insert(at.row(), value.into());
            } else {
                return Err(msg!("answer.badLetter", letter = value).into());
            }
        } else {
            let i = value
                .parse::<usize>()
                .ok()
                .filter(|i| *i < extras.charts.len())
                .ok_or_else(|| msg!("sheetRange"))?;
            if property == "removeChart" {
                extras.charts.remove(i);
            } else {
                extras.charts[i].anchor = at;
            }
        }
        self.construction_mut().set_sheet_extras(extras).map_err(|e| failed(&e))
    }

    pub(super) fn sheet_style(
        &mut self,
        range: &str,
        property: &str,
        value: &str,
    ) -> Result<(), ErrorDto> {
        if property == "rename" {
            return self.rename_subtask(range, value).map_err(Into::into);
        }
        let range = block(parse_range(range)?)?;
        if matches!(property, "marker" | "removeChart" | "moveChart") {
            return self.edit_sheet_extra(range.start(), property, value);
        }
        self.change_sheet(|s, _| {
            s.update_format(range, |f| match property {
                "percent" => f.percent = value == "1",
                "thousands" => f.thousands = value == "1",
                "border" => f.border = value == "1",
                "background" => {
                    f.background = u32::from_str_radix(value.trim_start_matches('#'), 16)
                        .ok()
                        .filter(|c| *c <= 0xffffff);
                }
                "decimals" => f.decimals = value.parse().ok().filter(|d| *d <= 15),
                "align" => {
                    f.align = match value {
                        "left" => Align::Left,
                        "center" => Align::Center,
                        "right" => Align::Right,
                        _ => Align::Auto,
                    }
                }
                _ => {}
            });
            Ok(())
        })
    }
}
