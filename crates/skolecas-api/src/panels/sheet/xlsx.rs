//! Excel-filer. Les celler fortløpende så et glissent ark ikke blir en tett matrise.
use super::{Align, CellRef, CellValue, ChartView, MAX_BLOCK, Sheet, charts};
use crate::{ErrorDto, Session};
use calamine::{DataRef, Reader, Xlsx};
use rust_xlsxwriter::*;
use skolecas_expr::{Message, msg};
use skolecas_geo::Construction;
use std::{collections::BTreeMap, io::Cursor};

fn translate(input: &str, export: bool) -> Option<String> {
    let mut out = String::new();
    let mut rest = input;
    let mut quoted = false;
    let mut function = "";
    let mut calls = Vec::new();
    while let Some(c) = rest.chars().next() {
        if c == '"' {
            quoted = !quoted;
        }
        if !quoted && c.is_alphabetic() {
            let end =
                rest.find(|ch: char| !ch.is_alphanumeric() && ch != '_').unwrap_or(rest.len());
            let word = &rest[..end];
            rest = &rest[end..];
            if rest.trim_start().starts_with('(') {
                use skolecas_expr::commands::{Op, Owner, SheetOp, find_any_case};
                let name = match find_any_case(Owner::Sheet, word).map(|cmd| cmd.op) {
                    Some(Op::Sheet(op)) => match op {
                        SheetOp::If => "IF",
                        SheetOp::And => "AND",
                        SheetOp::Or => "OR",
                        SheetOp::Round => "ROUND",
                        SheetOp::Sum => "SUM",
                        SheetOp::SumProduct => "SUMPRODUCT",
                        SheetOp::Mean => "AVERAGE",
                        SheetOp::Min => "MIN",
                        SheetOp::Max => "MAX",
                        SheetOp::Count => "COUNT",
                        SheetOp::Median => "MEDIAN",
                        SheetOp::CountIf => "COUNTIF",
                        SheetOp::Stdev if export => "STDEVP",
                        SheetOp::StdevSample if export => "STDEV",
                        SheetOp::Variance if export => "VARP",
                        SheetOp::VarianceSample if export => "VAR",
                        _ => return None,
                    },
                    _ if word.eq_ignore_ascii_case("abs") => "ABS",
                    _ if word.eq_ignore_ascii_case("sqrt") => "SQRT",
                    _ => return None,
                };
                function = name;
                out.push_str(name);
            } else {
                out.push_str(word);
            }
            continue;
        }
        if !quoted && matches!(c, '!' | '[' | ']' | '|' | '@' | '#' | '\'' | '&' | '%') {
            return None;
        }
        if export && !quoted {
            match c {
                '(' => calls.push((std::mem::take(&mut function), Vec::<usize>::new())),
                ',' | ';' => {
                    if let Some((_, separators)) = calls.last_mut() {
                        separators.push(out.len() + 1);
                    }
                }
                ')' => {
                    let (name, separators) = calls.pop()?;
                    match name {
                        "ROUND" if separators.is_empty() => out.push_str(",0"),
                        "IF" => {
                            // Hvert ekstra par med vilkår og svar blir en IF i ellers-grenen.
                            for &pos in separators
                                .iter()
                                .take(separators.len().saturating_sub(1))
                                .skip(1)
                                .step_by(2)
                                .rev()
                            {
                                out.insert_str(pos, "IF(");
                                out.push(')');
                            }
                        }
                        _ => {}
                    }
                }
                _ => {}
            }
        }
        out.push(if !quoted && export && c == ';' { ',' } else { c });
        rest = &rest[c.len_utf8()..];
    }
    (!quoted).then_some(out)
}

pub(super) fn import(
    session: &mut Session,
    bytes: Vec<u8>,
    at: &str,
) -> Result<Option<ErrorDto>, Message> {
    let bad = || msg!("sheet.xlsxRead");
    let mut book = Xlsx::new(Cursor::new(bytes)).map_err(|_| bad())?;
    let name = book.sheet_names().into_iter().next().ok_or_else(bad)?;
    let mut data = BTreeMap::new();
    let mut warned = false;
    let origin = super::parse_range(at)?.start();
    let address = |(r, c): (u32, u32)| CellRef::new(c.try_into().ok()?, r.try_into().ok()?);
    let mut reader = book.worksheet_cells_reader(&name).map_err(|_| bad())?;
    while let Some(cell) = reader.next_cell().map_err(|_| bad())? {
        let text = match cell.get_value() {
            DataRef::Empty => continue,
            DataRef::Float(v) => v.to_string(),
            DataRef::Int(v) => v.to_string(),
            v => {
                let text = calamine::Data::from(v.clone()).to_string();
                if text.starts_with(['[', '<', '⟨']) && text.ends_with([']', '>', '⟩']) {
                    text
                } else {
                    format!("'{text}")
                }
            }
        };
        data.insert(address(cell.get_position()).ok_or_else(bad)?, text);
        if data.len() > MAX_BLOCK {
            return Err(msg!("sheetTooLarge"));
        }
    }
    drop(reader);
    let mut reader = book.worksheet_cells_reader(&name).map_err(|_| bad())?;
    while let Some(cell) = reader.next_formula().map_err(|_| bad())? {
        let f = cell.get_value();
        if f.is_empty() {
            continue;
        }
        let text = match translate(f, false) {
            Some(v) => format!("={v}"),
            None => {
                warned = true;
                format!("'={f}")
            }
        };
        data.insert(address(cell.get_position()).ok_or_else(bad)?, text);
        if data.len() > MAX_BLOCK {
            return Err(msg!("sheetTooLarge"));
        }
    }
    let mut temp = Sheet::new();
    temp.set_many(data, &skolecas_expr::EmptyEnv);
    // Flytt hele arket med referansene, også de låste. Kopiering ville beholdt
    // den opprinnelige adressen for hver del med $.
    temp.insert_cols(0, origin.col(), &skolecas_expr::EmptyEnv).map_err(|_| bad())?;
    temp.insert_rows(0, origin.row(), &skolecas_expr::EmptyEnv).map_err(|_| bad())?;
    let mut writes = Vec::new();
    for cell in temp.cells() {
        let mut text = temp.input(cell).to_owned();
        if text.starts_with('=') && matches!(temp.value(cell), CellValue::Error(_)) {
            warned = true;
            text.insert(0, '\'');
        }
        writes.push((cell, text));
    }
    session.change_sheet(|sheet, env| {
        sheet.set_many(writes, env);
        Ok(())
    })?;
    Ok(warned.then(|| msg!("sheet.xlsxFormula").into()))
}

pub(super) fn export(c: &Construction) -> Result<(Vec<u8>, Option<ErrorDto>), XlsxError> {
    let mut converted = Vec::new();
    let mut book = Workbook::new();
    let ws = book.add_worksheet();
    ws.set_name("Ark")?;
    let s = c.sheet();
    for (col, width) in c.column_widths() {
        ws.set_column_width_pixels(*col, u32::from(*width))?;
    }
    for cell in s.cells() {
        let r = u32::from(cell.row());
        let col = cell.col();
        let f = s.format(cell);
        let mut fmt = Format::new();
        if f.bold {
            fmt = fmt.set_bold();
        }
        if f.border {
            fmt = fmt.set_border(FormatBorder::Thin);
        }
        if let Some(rgb) = f.background {
            fmt = fmt.set_background_color(Color::RGB(rgb));
        }
        fmt = fmt.set_align(match f.align {
            Align::Center => FormatAlign::Center,
            Align::Left => FormatAlign::Left,
            Align::Right => FormatAlign::Right,
            Align::Auto => FormatAlign::General,
        });
        if f.percent || f.thousands || f.decimals.is_some() {
            let mut pattern = String::from(if f.thousands { "#,##0" } else { "0" });
            match f.decimals {
                Some(0) => {}
                Some(n) => pattern.push_str(&format!(".{}", "0".repeat(n.min(15).into()))),
                None if f.percent => {
                    if s.value(cell).number().is_some_and(|n| (n * 100.).fract() != 0.) {
                        pattern.push_str(".0#########");
                    }
                }
                None => pattern.push_str(".##########"),
            }
            if f.percent {
                pattern.push('%');
            }
            fmt = fmt.set_num_format(pattern);
        }
        if let Some(raw) = s.input(cell).trim_start().strip_prefix('=') {
            if let Some(formula) = translate(raw, true)
                && !matches!(s.value(cell), CellValue::Error(_))
            {
                let result =
                    s.value(cell).number().map_or_else(|| s.display_text(cell), |v| v.to_string());
                ws.write_formula_with_format(
                    r,
                    col,
                    Formula::new(formula).set_result(result),
                    &fmt,
                )?;
            } else {
                converted.push(cell.to_string());
                ws.write_string_with_format(r, col, s.input(cell), &fmt)?;
            }
        } else {
            match s.value(cell) {
                CellValue::Number(v) => {
                    ws.write_number_with_format(r, col, *v, &fmt)?;
                }
                CellValue::Empty => {
                    ws.write_blank(r, col, &fmt)?;
                }
                _ => {
                    ws.write_string_with_format(r, col, s.display_text(cell), &fmt)?;
                }
            }
        }
    }
    let mut helper = Worksheet::new();
    helper.set_name("Histogramdata")?;
    let mut used = false;
    for (i, chart) in c.sheet_extras().charts.iter().enumerate() {
        let (data, sources) = charts::view(s, chart);
        if data.values.is_empty() {
            continue;
        }
        if data.kind == "histogram" {
            used = true;
            histogram(ws, &mut helper, s, &sources, &data, i as u16 * 3)?;
            continue;
        }
        let mut graph = Chart::new(match data.kind.as_str() {
            "stacked" => ChartType::ColumnStacked,
            "line" => ChartType::Line,
            "pie" => ChartType::Pie,
            _ => ChartType::Column,
        });
        let end = u32::from(chart.last.row());
        let first = u32::from(sources[0].row());
        let col = chart.first.col();
        for (j, name) in data.series.iter().enumerate() {
            let y = col + 1 + j as u16;
            graph
                .add_series()
                .set_name(name.as_str())
                .set_categories(("Ark", first, col, end, col))
                .set_values(("Ark", first, y, end, y));
        }
        insert(ws, &data, &mut graph)?;
    }
    if used {
        book.push_worksheet(helper);
    }
    let notice = (!converted.is_empty())
        .then(|| msg!("sheet.xlsxFormulaExport", cells = converted.join(", ")).into());
    Ok((book.save_to_buffer()?, notice))
}

fn insert(ws: &mut Worksheet, d: &ChartView, graph: &mut Chart) -> Result<(), XlsxError> {
    if !d.title.is_empty() {
        graph.title().set_name(d.title.as_str());
    }
    if !d.x.is_empty() {
        graph.x_axis().set_name(d.x.as_str());
    }
    if !d.y.is_empty() {
        graph.y_axis().set_name(d.y.as_str());
    }
    if d.series.len() == 1 && d.kind != "pie" {
        graph.legend().set_hidden();
    }
    ws.insert_chart(d.row.into(), d.col, graph)?;
    Ok(())
}

fn histogram(
    ws: &mut Worksheet,
    helper: &mut Worksheet,
    s: &Sheet,
    sources: &[CellRef],
    d: &ChartView,
    col: u16,
) -> Result<(), XlsxError> {
    let mut labels = Vec::new();
    for (i, row) in d.values.iter().enumerate() {
        let CellValue::Interval(_, a, b) = s.value(sources[i]) else {
            return Err(XlsxError::ParameterError("interval".into()));
        };
        if *a < 0. || a.fract() != 0. || b.fract() != 0. || *b > 2958465. {
            let bytes = crate::render::raster::histogram(d)
                .ok_or_else(|| XlsxError::ParameterError("png".into()))?;
            ws.insert_image(d.row.into(), d.col, &Image::new_from_buffer(&bytes)?)?;
            return Ok(());
        }
        for (k, (x, y)) in [(*a, 0.), (*a, row[0]), ((a + b) / 2., row[0]), (*b, row[0]), (*b, 0.)]
            .into_iter()
            .enumerate()
        {
            let r = (5 * i + k) as u32;
            helper.write_number(r, col, x)?.write_number(r, col + 1, y)?;
            let mut label = ChartDataLabel::new();
            if k == 2 {
                helper.write_number(r, col + 2, 0.)?;
                label.set_value(d.labels[i].as_str()).set_position(ChartDataLabelPosition::Below);
            } else {
                label.set_hidden();
            }
            labels.push(label);
        }
    }
    let last = labels.len() as u32 - 1;
    let mut area = Chart::new(ChartType::Area);
    let mut line = Chart::new(ChartType::Line);
    let x = ("Histogramdata", 0, col, last, col);
    area.add_series()
        .set_categories(x)
        .set_values(("Histogramdata", 0, col + 1, last, col + 1))
        .set_format(ChartFormat::new().set_line(ChartLine::new().set_color("#243950")));
    line.add_series()
        .set_categories(x)
        .set_values(("Histogramdata", 0, col + 2, last, col + 2))
        .set_format(ChartFormat::new().set_no_line())
        .set_marker(ChartMarker::new().set_none())
        .set_data_label(ChartDataLabel::new().show_value())
        .set_custom_data_labels(&labels);
    area.combine(&line);
    area.x_axis()
        .set_date_axis(true)
        .set_label_position(ChartAxisLabelPosition::None)
        .set_major_tick_type(ChartAxisTickType::None)
        .set_minor_tick_type(ChartAxisTickType::None);
    // Én akseinndeling under null gir plass til intervallene også ved store tettheter.
    let high = d.values.iter().map(|row| row[0]).fold(0., f64::max);
    let step = if high > 0. {
        let unit = 10f64.powf(high.log10().floor() - 1.);
        (high / unit / 5.).ceil() * unit
    } else {
        0.1
    };
    area.y_axis()
        .set_major_unit(step)
        .set_min(-step)
        .set_num_format(if step < 0.1 { "0.0####;;0" } else { "0.0;;0" })
        .set_label_layout(&ChartLayout::new().set_offset(0.01, 0.35));
    area.plot_area()
        .set_layout(&ChartLayout::new().set_offset(0.16, 0.17).set_dimensions(0.79, 0.66));
    insert(ws, d, &mut area)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::panels::sheet::ChartArgs;
    use std::io::Read;
    #[test]
    fn e44_import_relocates_locked_references() {
        let mut b = Workbook::new();
        let ws = b.add_worksheet();
        ws.write_number(0, 0, 2.).unwrap();
        ws.write_formula(0, 1, "=$A$1+$A1+A$1+A1").unwrap();
        let mut s = Session::new();
        assert!(import(&mut s, b.save_to_buffer().unwrap(), "C4").unwrap().is_none());
        assert_eq!(s.sheet_cell("D4").unwrap().input, "=$C$4+$C4+C$4+C4");
        assert_eq!(s.sheet_cell("D4").unwrap().text, "8");
    }

    #[test]
    fn e44_xlsx_percent_has_no_dangling_decimal() {
        let mut s = Session::new();
        s.sheet_paste("A1", "25%\t25.5%").unwrap();
        let bytes = export(s.construction()).unwrap().0;
        let mut zip = zip::ZipArchive::new(Cursor::new(bytes)).unwrap();
        let mut xml = String::new();
        zip.by_name("xl/styles.xml").unwrap().read_to_string(&mut xml).unwrap();
        assert!(!xml.contains("0.##########%"), "{xml}");
    }

    #[test]
    fn native_histogram_and_formula_roundtrip() {
        let mut s = Session::new();
        s.sheet_paste("A1", "[0, 5>\t10\t=B1*2\n[5, 15>\t10").unwrap();
        s.add_chart(ChartArgs {
            range: "A1:B2".into(),
            kind: "histogram".into(),
            title: "Test".into(),
            x: "Verdi".into(),
            y: "Frekvenstetthet".into(),
        })
        .unwrap();
        assert_eq!(s.sheet_view(0, 2, 0, 2).charts[0].values, vec![vec![2.], vec![1.]]);
        let bytes = export(s.construction()).unwrap().0;
        let mut zip = zip::ZipArchive::new(Cursor::new(&bytes)).unwrap();
        let mut xml = String::new();
        zip.by_name("xl/charts/chart1.xml").unwrap().read_to_string(&mut xml).unwrap();
        assert!(
            xml.contains("dateAx")
                && xml.contains("areaChart")
                && xml.contains("lineChart")
                && xml.contains("[5, 15&gt;")
        );
        drop(zip);
        let mut other = Session::new();
        assert!(import(&mut other, bytes, "A1").unwrap().is_none());
        assert_eq!(other.sheet_cell("C1").unwrap().input, "=B1*2");
        assert_eq!(other.sheet_cell("A1").unwrap().input, "[0, 5>");
        s.sheet_set("A1", "[-1, 5>").unwrap();
        let png = export(s.construction()).unwrap().0;
        assert!(
            zip::ZipArchive::new(Cursor::new(png)).unwrap().by_name("xl/media/image1.png").is_ok()
        );
    }
    #[test]
    fn unsupported_formulas_are_visible() {
        let mut b = Workbook::new();
        b.add_worksheet().write_formula(0, 0, "=VLOOKUP(B2,C1:D4,2)").unwrap();
        let mut s = Session::new();
        assert!(import(&mut s, b.save_to_buffer().unwrap(), "A1").unwrap().is_some());
        assert_eq!(s.sheet_cell("A1").unwrap().text, "=VLOOKUP(B2,C1:D4,2)");
    }

    #[test]
    fn review_empty_chart_rows_and_invalid_chart() {
        let mut s = Session::new();
        s.sheet_paste("A1", "a\t1\nb\t2\nc\t3").unwrap();
        for range in ["A1:B3", "A2:B2"] {
            s.add_chart(ChartArgs {
                range: range.into(),
                kind: "column".into(),
                title: String::new(),
                x: String::new(),
                y: String::new(),
            })
            .unwrap();
        }
        s.sheet_set("B2", "").unwrap();
        let data = charts::views(s.construction());
        assert_eq!(data[0].labels, ["a", "c"]);
        assert_eq!(data[0].values, [vec![1.], vec![3.]]);
        let mut zip =
            zip::ZipArchive::new(Cursor::new(export(s.construction()).unwrap().0)).unwrap();
        let mut xml = String::new();
        zip.by_name("xl/charts/chart1.xml").unwrap().read_to_string(&mut xml).unwrap();
        assert!(xml.contains("$B$1:$B$3"));
        assert!(zip.by_name("xl/charts/chart2.xml").is_err());
    }
    #[test]
    fn review_excel_functions() {
        assert_eq!(translate("avrund(A1)", true).as_deref(), Some("ROUND(A1,0)"));
        assert_eq!(
            translate(r#"Hvis(A1>2;avrund(A1;1);A1>1;"a,b";A1>0;1;0)"#, true).as_deref(),
            Some(r#"IF(A1>2,ROUND(A1,1),IF(A1>1,"a,b",IF(A1>0,1,0)))"#)
        );
        // Både det norske og det engelske navnet blir SUMPRODUCT, med komma mellom områdene.
        for written in ["SummerProdukt(A1:A4; B1:B4)", "sumproduct(A1:A4; B1:B4)"] {
            assert_eq!(translate(written, true).as_deref(), Some("SUMPRODUCT(A1:A4, B1:B4)"));
        }
        assert_eq!(
            translate("SUMPRODUCT(A1:A4,B1:B4)/SUM(B1:B4)", false).as_deref(),
            Some("SUMPRODUCT(A1:A4,B1:B4)/SUM(B1:B4)")
        );
    }
}
