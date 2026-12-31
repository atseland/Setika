//! Excel-filer. Les celler fortløpende så et glissent ark ikke blir en tett matrise.
use super::{Align, CellRef, CellValue, ChartView, MAX_BLOCK, Sheet, charts};
use crate::{ErrorDto, Session};
use calamine::{Data, DataRef, Reader, SheetType, SheetVisible, Xlsx};
use rust_xlsxwriter::*;
use setika_expr::{Message, msg};
use setika_geo::Construction;
use setika_geo::spreadsheet::formulas_from_excel;
use std::{
    collections::BTreeMap,
    io::{Cursor, Read},
};

/// Største samlede størrelse på innholdet i en Excel-fil, pakket ut. Et fullt ark
/// ([`MAX_BLOCK`] celler) er under 20 MB (forslag 2026-12-29).
const MAX_UNPACKED: u64 = 200 << 20;

/// Arket eksporten legger tallene bak histogrammene i.
const HISTOGRAM_SHEET: &str = "Histogramdata";

/// Får innholdet plass i `limit` byte når det er pakket ut? Biblioteket leser tekstene i fila inn i
/// minnet før cellene kan telles, og en liten fil kan pakkes ut til mange gigabyte. Innholdet
/// pakkes ut og telles her, for størrelsen fila selv oppgir, kan være feil.
fn fits_unpacked(bytes: &[u8], limit: u64) -> Result<bool, zip::result::ZipError> {
    let mut archive = zip::ZipArchive::new(Cursor::new(bytes))?;
    let mut left = limit;
    for i in 0..archive.len() {
        let entry = archive.by_index(i)?;
        let size = std::io::copy(&mut entry.take(left + 1), &mut std::io::sink())?;
        if size > left {
            return Ok(false);
        }
        left -= size;
    }
    Ok(true)
}

/// Flest celler et varsel nevner; resten blir «…».
const MAX_NAMED: usize = 10;

/// Er `value`, som arket regnet, det samme som `saved`, svaret Excel lagret i fila sammen med
/// formelen? `None` når fila ikke har noe å sammenlikne med.
fn agrees(saved: &Data, value: &CellValue) -> Option<bool> {
    let number = |wanted: f64| match value {
        CellValue::Number(v) => (v - wanted).abs() <= 1e-9 * v.abs().max(wanted.abs()).max(1e-3),
        CellValue::Empty => wanted == 0.0,
        _ => false,
    };
    let text = |wanted: &str| match value {
        CellValue::Empty => wanted.is_empty(),
        CellValue::Text(t) | CellValue::Interval(t, ..) => t == wanted,
        _ => false,
    };
    Some(match saved {
        Data::Float(v) => number(*v),
        Data::Int(v) => number(*v as f64),
        Data::DateTime(v) => number(v.as_f64()),
        Data::Bool(v) => number(f64::from(u8::from(*v))),
        Data::String(v) => text(v),
        Data::Error(_) => false,
        _ => return None,
    })
}

pub(super) fn import(
    session: &mut Session,
    bytes: Vec<u8>,
    at: &str,
) -> Result<Option<ErrorDto>, Message> {
    let bad = || msg!("sheet.xlsxRead");
    let too_large = || msg!("sheet.xlsxTooLarge");
    if !fits_unpacked(&bytes, MAX_UNPACKED).map_err(|_| bad())? {
        return Err(too_large());
    }
    let mut book = Xlsx::new(Cursor::new(bytes)).map_err(|_| bad())?;
    let name = book.sheet_names().into_iter().next().ok_or_else(bad)?;
    // Skjulte ark er ofte hjelpetabeller, og diagramark har ingen celler.
    let more_sheets = book.sheets_metadata().iter().any(|sheet| {
        sheet.name != name
            && sheet.name != HISTOGRAM_SHEET
            && sheet.typ == SheetType::WorkSheet
            && sheet.visible == SheetVisible::Visible
    });
    let mut data = BTreeMap::new();
    let mut saved = BTreeMap::new();
    let mut texts = BTreeMap::new();
    let mut formulas = BTreeMap::new();
    let mut warned = false;
    let origin = super::parse_range(at)?.start();
    let address = |(r, c): (u32, u32)| CellRef::new(c.try_into().ok()?, r.try_into().ok()?);
    let mut reader = book.worksheet_cells_reader(&name).map_err(|_| bad())?;
    while let Some(cell) = reader.next_cell().map_err(|_| bad())? {
        let value = cell.get_value().clone();
        let text = match &value {
            DataRef::Empty => continue,
            DataRef::Float(v) => v.to_string(),
            DataRef::Int(v) => v.to_string(),
            // En dato er et tall i Excel, og formlene regner med det (`=A2-A1` er antall dager).
            DataRef::DateTime(v) => v.as_f64().to_string(),
            v => {
                let text = Data::from(v.clone()).to_string();
                if text.starts_with(['[', '<', '⟨']) && text.ends_with([']', '>', '⟩']) {
                    text
                } else {
                    format!("'{text}")
                }
            }
        };
        let at = address(cell.get_position()).ok_or_else(too_large)?;
        texts.insert(at, text.strip_prefix('\'').map(str::to_owned));
        data.insert(at, text);
        saved.insert(at, Data::from(value));
        if data.len() > MAX_BLOCK {
            return Err(too_large());
        }
    }
    drop(reader);
    let mut reader = book.worksheet_cells_reader(&name).map_err(|_| bad())?;
    while let Some(cell) = reader.next_formula().map_err(|_| bad())? {
        let f = cell.get_value();
        if f.is_empty() {
            continue;
        }
        let at = address(cell.get_position()).ok_or_else(too_large)?;
        formulas.insert(at, f.to_owned());
        if formulas.len() > MAX_BLOCK {
            return Err(too_large());
        }
    }
    for (at, read) in formulas_from_excel(&formulas, &texts) {
        warned |= read.is_none();
        data.insert(at, read.map_or_else(|| format!("'={}", formulas[&at]), |f| format!("={f}")));
    }
    if data.len() > MAX_BLOCK {
        return Err(too_large());
    }
    let mut temp = Sheet::new();
    temp.set_many(data, &setika_expr::EmptyEnv);
    // Flytt hele arket med referansene, også de låste. Kopiering ville beholdt
    // den opprinnelige adressen for hver del med $.
    temp.insert_cols(0, origin.col(), &setika_expr::EmptyEnv).map_err(|_| bad())?;
    temp.insert_rows(0, origin.row(), &setika_expr::EmptyEnv).map_err(|_| bad())?;
    let mut writes = Vec::new();
    let mut calculated = Vec::new();
    for cell in temp.cells() {
        let mut text = temp.input(cell).to_owned();
        if text.starts_with('=') {
            if matches!(temp.value(cell), CellValue::Error(_)) {
                warned = true;
                text.insert(0, '\'');
            } else {
                calculated.push(cell);
            }
        }
        writes.push((cell, text));
    }
    session.change_sheet(|sheet, env| {
        sheet.set_many(writes, env);
        Ok(())
    })?;
    // Et annet svar enn Excels skal aldri stå uten at eleven får vite det. Cellene som alt sto i
    // arket, kan være med i formlene, så svarene leses der de havnet.
    let sheet = session.construction().sheet();
    let back = |c: CellRef| c.offset(-i32::from(origin.col()), -i32::from(origin.row()));
    let mut different = calculated.into_iter().filter(|c| {
        let saved = back(*c).and_then(|from| saved.get(&from));
        saved.is_some_and(|v| agrees(v, sheet.value(*c)) == Some(false))
    });
    let mut cells: Vec<String> =
        different.by_ref().take(MAX_NAMED).map(|c| c.to_string()).collect();
    if different.next().is_some() {
        cells.push("…".to_owned());
    }
    let mut notices = Vec::new();
    if more_sheets {
        notices.push(msg!("sheet.xlsxSheets", sheet = name));
    }
    if warned {
        notices.push(msg!("sheet.xlsxFormula"));
    }
    if !cells.is_empty() {
        notices.push(msg!("sheet.xlsxDifferent", cells = cells.join(", ")));
    }
    let notice = notices
        .into_iter()
        .reduce(|first, second| msg!("sheet.xlsxNotices", first = first, second = second));
    Ok(notice.map(Into::into))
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
        let written = s.input(cell);
        let failed = matches!(s.value(cell), CellValue::Error(_));
        if !failed && let Some(formula) = s.excel_formula(cell) {
            let result =
                s.value(cell).number().map_or_else(|| s.display_text(cell), |v| v.to_string());
            ws.write_formula_with_format(r, col, Formula::new(formula).set_result(result), &fmt)?;
            continue;
        }
        if written.trim_start().starts_with('=') {
            converted.push(cell.to_string());
        }
        if failed {
            ws.write_string_with_format(r, col, written, &fmt)?;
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
    helper.set_name(HISTOGRAM_SHEET)?;
    let mut used = false;
    let mut places = Places::default();
    for (i, chart) in c.sheet_extras().charts.iter().enumerate() {
        let (data, sources) = charts::view(s, chart);
        if data.values.is_empty() {
            continue;
        }
        if data.kind == "histogram" {
            used = true;
            histogram(ws, &mut helper, s, &sources, &data, i as u16 * 4, &mut places)?;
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
            let series = graph
                .add_series()
                .set_name(name.as_str())
                .set_categories(("Ark", first, col, end, col))
                .set_values(("Ark", first, y, end, y));
            if !data.value_labels.is_empty() {
                value_labels(series, j, &data, &sources, chart);
            }
        }
        insert(ws, &data, &mut graph, &mut places)?;
    }
    if used {
        book.push_worksheet(helper);
    }
    let notice = (!converted.is_empty())
        .then(|| msg!("sheet.xlsxFormulaExport", cells = converted.join(", ")).into());
    Ok((book.save_to_buffer()?, notice))
}

/// «Vis verdier» på et vanlig diagram. Tallene følger cellene (kildeformatet), og i sektor regner
/// Excel prosenten selv, så etikettene stemmer også etter at dataene er endret der. Tomme celler og
/// rader som ikke er med i diagrammet på skjermen, får ingen etikett. `j` er serien.
fn value_labels(
    series: &mut ChartSeries,
    j: usize,
    d: &ChartView,
    sources: &[CellRef],
    chart: &setika_geo::SheetChart,
) {
    let position = match d.kind.as_str() {
        "stacked" => Some(ChartDataLabelPosition::Center),
        "line" => Some(ChartDataLabelPosition::Above),
        "pie" => None,
        _ => Some(ChartDataLabelPosition::OutsideEnd),
    };
    let mut label = ChartDataLabel::new();
    if d.kind == "pie" {
        label.show_percentage().set_num_format(percent_format(d));
    } else {
        label.show_value();
    }
    if let Some(position) = position {
        label.set_position(position);
    }
    let first = sources[0].row();
    let labels = (first..=chart.last.row())
        .map(|row| {
            let shown = sources.iter().position(|s| s.row() == row);
            if shown.is_some_and(|i| d.values[i][j].is_some()) {
                label.clone()
            } else {
                let mut hidden = ChartDataLabel::new();
                hidden.set_hidden();
                hidden
            }
        })
        .collect::<Vec<_>>();
    series.set_data_label(&label).set_custom_data_labels(&labels);
}

/// Talformatet til sektorprosenten: dokumentets antall desimaler. Gjeldende siffer og standardform
/// kan ikke uttrykkes i et desimalformat; da brukes flest desimaler blant tallene på skjermen.
fn percent_format(d: &ChartView) -> String {
    let places = match crate::format::precision().decimals() {
        Some(digits) => usize::from(digits.min(15)),
        None => d
            .value_labels
            .iter()
            .filter(|label| !label[0].contains('·'))
            .filter_map(|label| label[0].trim_end_matches('%').split_once('.'))
            .map(|(_, fraction)| fraction.len())
            .max()
            .unwrap_or(0),
    };
    if places == 0 { "0%".to_owned() } else { format!("0.{}%", "0".repeat(places)) }
}

/// Festepunktene som er brukt. Excel-biblioteket lagrer diagrammer og bilder etter celle og
/// forskyvning, så to diagrammer av samme område (samme festepunkt) ville gitt bare det siste
/// (#26). Hvert nytt i samme celle forskyves 24 px ned og til høyre, som en stabel.
#[derive(Default)]
struct Places(std::collections::HashMap<(u16, u16), u32>);

impl Places {
    fn offset(&mut self, d: &ChartView) -> u32 {
        let used = self.0.entry((d.row, d.col)).or_insert(0);
        *used += 1;
        (*used - 1) * 24
    }
}

fn insert(
    ws: &mut Worksheet,
    d: &ChartView,
    graph: &mut Chart,
    places: &mut Places,
) -> Result<(), XlsxError> {
    if !d.title.is_empty() {
        graph.title().set_name(d.title.as_str());
    }
    let x = [d.x.as_str(), d.value_note.as_str()]
        .into_iter()
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>()
        .join(" · ");
    if !x.is_empty() {
        graph.x_axis().set_name(x.as_str());
    }
    if !d.y.is_empty() {
        graph.y_axis().set_name(d.y.as_str());
    }
    if d.series.len() == 1 && d.kind != "pie" {
        graph.legend().set_hidden();
    }
    let offset = places.offset(d);
    ws.insert_chart_with_offset(d.row.into(), d.col, graph, offset, offset)?;
    Ok(())
}

fn histogram(
    ws: &mut Worksheet,
    helper: &mut Worksheet,
    s: &Sheet,
    sources: &[CellRef],
    d: &ChartView,
    col: u16,
    places: &mut Places,
) -> Result<(), XlsxError> {
    let mut labels = Vec::new();
    let mut values = Vec::new();
    for (i, height) in d.numbers().enumerate() {
        let CellValue::Interval(_, a, b) = s.value(sources[i]) else {
            return Err(XlsxError::ParameterError("interval".into()));
        };
        if *a < 0. || a.fract() != 0. || b.fract() != 0. || *b > 2958465. {
            let bytes = crate::render::raster::histogram(d)
                .ok_or_else(|| XlsxError::ParameterError("png".into()))?;
            let offset = places.offset(d);
            let image = Image::new_from_buffer(&bytes)?;
            ws.insert_image_with_offset(d.row.into(), d.col, &image, offset, offset)?;
            return Ok(());
        }
        for (k, (x, y)) in [(*a, 0.), (*a, height), ((a + b) / 2., height), (*b, height), (*b, 0.)]
            .into_iter()
            .enumerate()
        {
            let r = (5 * i + k) as u32;
            helper.write_number(r, col, x)?.write_number(r, col + 1, y)?;
            let mut label = ChartDataLabel::new();
            let mut value = ChartDataLabel::new();
            if k == 2 {
                helper.write_number(r, col + 2, 0.)?;
                label.set_value(d.labels[i].as_str()).set_position(ChartDataLabelPosition::Below);
                if let Some(text) = d.value_labels.get(i) {
                    helper.write_number(r, col + 3, height)?;
                    value.set_value(text[0].as_str()).set_position(ChartDataLabelPosition::Above);
                } else {
                    value.set_hidden();
                }
            } else {
                label.set_hidden();
                value.set_hidden();
            }
            labels.push(label);
            values.push(value);
        }
    }
    let last = labels.len() as u32 - 1;
    let mut area = Chart::new(ChartType::Area);
    let mut line = Chart::new(ChartType::Line);
    let x = (HISTOGRAM_SHEET, 0, col, last, col);
    area.add_series()
        .set_categories(x)
        .set_values((HISTOGRAM_SHEET, 0, col + 1, last, col + 1))
        .set_format(ChartFormat::new().set_line(ChartLine::new().set_color("#243950")));
    line.add_series()
        .set_categories(x)
        .set_values((HISTOGRAM_SHEET, 0, col + 2, last, col + 2))
        .set_format(ChartFormat::new().set_no_line())
        .set_marker(ChartMarker::new().set_none())
        .set_data_label(ChartDataLabel::new().show_value())
        .set_custom_data_labels(&labels);
    if !d.value_labels.is_empty() {
        line.add_series()
            .set_categories(x)
            .set_values((HISTOGRAM_SHEET, 0, col + 3, last, col + 3))
            .set_format(ChartFormat::new().set_no_line())
            .set_marker(ChartMarker::new().set_none())
            .set_data_label(ChartDataLabel::new().show_value())
            .set_custom_data_labels(&values);
    }
    area.combine(&line);
    area.x_axis()
        .set_date_axis(true)
        .set_label_position(ChartAxisLabelPosition::None)
        .set_major_tick_type(ChartAxisTickType::None)
        .set_minor_tick_type(ChartAxisTickType::None);
    // Én akseinndeling under null gir plass til intervallene også ved store tettheter.
    let high = d.numbers().fold(0., f64::max);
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
    insert(ws, d, &mut area, places)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::panels::sheet::ChartArgs;
    /// Formelen med svaret Excel lagret.
    fn saved(formula: &str, value: &str) -> Formula {
        Formula::new(formula).set_result(value)
    }

    /// #229: i Excel hører fortegnet til tallet før potensen. Verdien er den samme etter
    /// innlesingen, og etter en ny lagring og innlesing.
    #[test]
    fn a_sign_before_a_power_keeps_the_value_from_excel() {
        let cells = [
            ("=-A1^2", "9", "=(-A1)^2"),
            ("=2-A1^2", "-7", "=2-A1^2"),
            ("=-A1^2^3", "729", "=((-A1)^2)^3"),
            ("=A1*-A2^2", "48", "=A1*(-A2)^2"),
            ("=-(A1^2)", "-9", "=-(A1^2)"),
            ("=IF(A1>9,1)", "FALSE", "=IF(A1>9,1)"),
            ("=COUNTIFS(A1:A2,\">3\",A1:A2,\"<9\")", "1", "=COUNTIF(A1:A2,x>3 og x<9)"),
            ("=LOG(A2+A2,2)", "3", "=log(2, A2+A2)"),
        ];
        let mut b = Workbook::new();
        let ws = b.add_worksheet();
        ws.write_number(0, 0, 3.).unwrap().write_number(1, 0, 4.).unwrap();
        for (row, (formula, value, _)) in cells.into_iter().enumerate() {
            ws.write_formula(row as u32, 1, saved(formula, value)).unwrap();
        }
        let mut s = Session::new();
        assert_eq!(import(&mut s, b.save_to_buffer().unwrap(), "A1").unwrap(), None);
        let read = |s: &Session| -> Vec<(String, String)> {
            (1..=cells.len())
                .map(|row| s.sheet_cell(&format!("B{row}")).unwrap())
                .map(|c| (c.input, c.text))
                .collect()
        };
        let first = read(&s);
        for ((formula, value, written), (input, text)) in cells.into_iter().zip(&first) {
            assert_eq!(input, written, "{formula}");
            assert_eq!(text, if value == "FALSE" { "0" } else { value }, "{formula}");
        }
        let (bytes, warning) = export(s.construction()).unwrap();
        assert!(warning.is_none(), "{warning:?}");
        let mut again = Session::new();
        assert_eq!(import(&mut again, bytes, "A1").unwrap(), None);
        let values = |cells: Vec<(String, String)>| cells.into_iter().map(|c| c.1);
        assert!(values(first).eq(values(read(&again))));
    }

    /// Svaret i fila er et vern: regner arket noe annet enn Excel gjorde, sier importen hvor.
    #[test]
    fn an_answer_that_differs_from_the_file_is_told() {
        let row = |cells: &str| format!(r#"<row r="1"><c r="A1"><v>3</v></c>{cells}</row>"#);
        let notice = |cells: &str, at: &str| {
            let mut s = Session::new();
            let notice = import(&mut s, workbook(&row(cells)), at).unwrap()?;
            Some((notice.code, notice.params.get("cells").map(ToString::to_string)))
        };
        let told = |cells: &str| Some(("sheet.xlsxDifferent".into(), Some(cells.to_owned())));
        for same in [
            r#"<c r="B1"><f>A1/9</f><v>0.333333333333333</v></c>"#,
            r#"<c r="B1"><f>A1*2</f></c>"#,
            r#"<c r="B1" t="b"><f>A1&gt;2</f><v>1</v></c>"#,
            r#"<c r="B1" t="b"><f>IF(A1&gt;5,1)</f><v>0</v></c>"#,
            r#"<c r="B1" t="str"><f>IF(A1&gt;2,"ja","nei")</f><v>ja</v></c>"#,
            r#"<c r="B1" t="str"><f>IF(A1&gt;5,"ja","")</f><v></v></c>"#,
        ] {
            assert_eq!(notice(same, "A1"), None, "{same}");
        }
        for other in [
            r#"<c r="B1"><f>A1*2</f><v>7</v></c>"#,
            r#"<c r="B1" t="e"><f>(-8)^(1/A1)</f><v>#NUM!</v></c>"#,
            r#"<c r="B1" t="b"><f>A1&gt;2</f><v>0</v></c>"#,
            r#"<c r="B1" t="str"><f>IF(A1&gt;2,"ja","nei")</f><v>nei</v></c>"#,
        ] {
            assert_eq!(notice(other, "A1"), told("B1"), "{other}");
            assert_eq!(notice(other, "C4"), told("D4"), "{other}");
        }
        // Teksten som står i stedet for `VLOOKUP`, telles ikke i summen.
        let sum = r#"<c r="B1"><f>VLOOKUP(1,A1:A2,1)</f><v>5</v></c>
            <c r="C1"><f>SUM(A1:B1)</f><v>8</v></c>"#;
        assert_eq!(notice(sum, "A1").unwrap().0, "sheet.xlsxNotices");
    }

    /// Cellene som alt sto i arket, kan være med i formlene. Svarene sammenliknes derfor etter at de er
    /// satt inn, også når formlene er flyttet.
    #[test]
    fn the_answers_are_compared_in_the_sheet_they_end_up_in() {
        let sum = r#"<row r="1"><c r="B1"><f>SUM(A1:A2)</f><v>0</v></c></row>"#;
        let filled =
            r#"<row r="1"><c r="A1"><v>7</v></c><c r="B1"><f>SUM(A1:A2)</f><v>7</v></c></row>"#;
        let column =
            r#"<row r="1"><c r="A1"><v>7</v></c><c r="B1"><f>SUM(A:A)</f><v>7</v></c></row>"#;
        for (there, rows, at, told) in [
            ("A1", sum, "A1", Some("B1")),
            ("C5", sum, "C4", Some("D4")),
            ("A1", sum, "C4", None),
            // Cellen i fila skriver over den som sto der.
            ("A1", filled, "A1", None),
            ("C5", filled, "C4", Some("D4")),
            ("C9", column, "C4", Some("D4")),
            ("E1", column, "A1", None),
        ] {
            let mut s = Session::new();
            s.sheet_set(there, "4").unwrap();
            let notice = import(&mut s, workbook(rows), at).unwrap();
            let cells =
                notice.as_ref().and_then(|n| n.params.get("cells").map(ToString::to_string));
            assert_eq!(cells.as_deref(), told, "{there} {at}: {notice:?}");
        }
    }

    /// En sannhetsverdi i en annen celle: `COUNT` hopper over den i Excel, men ikke i arket.
    #[test]
    fn a_formula_that_reads_a_truth_value_in_another_cell_is_not_read() {
        let rows = r#"<row r="1"><c r="A1"><v>3</v></c><c r="B1" t="b"><f>A1&gt;2</f><v>1</v></c>
            <c r="C1"><f>COUNT(A1:B1)</f><v>1</v></c><c r="D1"><f>IF(B1,5,6)</f><v>5</v></c></row>"#;
        let mut s = Session::new();
        let notice = import(&mut s, workbook(rows), "A1").unwrap();
        assert_eq!(notice.unwrap().code, "sheet.xlsxFormula");
        assert_eq!(s.sheet_cell("C1").unwrap().text, "=COUNT(A1:B1)");
        assert_eq!(s.sheet_cell("D1").unwrap().text, "5");
    }

    #[test]
    fn e44_import_relocates_locked_references() {
        let mut b = Workbook::new();
        let ws = b.add_worksheet();
        ws.write_number(0, 0, 2.).unwrap();
        ws.write_formula(0, 1, saved("=$A$1+$A1+A$1+A1", "8")).unwrap();
        let mut s = Session::new();
        assert!(import(&mut s, b.save_to_buffer().unwrap(), "C4").unwrap().is_none());
        assert_eq!(s.sheet_cell("D4").unwrap().input, "=$C$4+$C4+C$4+C4");
        assert_eq!(s.sheet_cell("D4").unwrap().text, "8");
    }

    /// En Excel-fil med ett ark der `rows` er innholdet i `<sheetData>`. Excel skriver formler som er
    /// fylt bortover eller nedover, som delte formler; `rust_xlsxwriter` gjør det ikke.
    fn workbook(rows: &str) -> Vec<u8> {
        const OPEN: &str = "http://schemas.openxmlformats.org";
        let content = format!("{OPEN}/package/2006/content-types");
        let relations = format!("{OPEN}/package/2006/relationships");
        let office = format!("{OPEN}/officeDocument/2006/relationships");
        let main = format!("{OPEN}/spreadsheetml/2006/main");
        let kind = "application/vnd.openxmlformats-officedocument.spreadsheetml";
        let relation = |to: &str, target: &str| {
            format!(
                r#"<Relationships xmlns="{relations}"><Relationship Id="rId1" Type="{office}/{to}" Target="{target}"/></Relationships>"#
            )
        };
        let files = [
            (
                "[Content_Types].xml",
                format!(
                    r#"<Types xmlns="{content}"><Default Extension="xml" ContentType="application/xml"/><Override PartName="/xl/workbook.xml" ContentType="{kind}.sheet.main+xml"/><Override PartName="/xl/worksheets/sheet1.xml" ContentType="{kind}.worksheet+xml"/></Types>"#
                ),
            ),
            ("_rels/.rels", relation("officeDocument", "xl/workbook.xml")),
            (
                "xl/workbook.xml",
                format!(
                    r#"<workbook xmlns="{main}" xmlns:r="{office}"><sheets><sheet name="Ark" sheetId="1" r:id="rId1"/></sheets></workbook>"#
                ),
            ),
            ("xl/_rels/workbook.xml.rels", relation("worksheet", "worksheets/sheet1.xml")),
            (
                "xl/worksheets/sheet1.xml",
                format!(r#"<worksheet xmlns="{main}"><sheetData>{rows}</sheetData></worksheet>"#),
            ),
        ];
        let mut zip = zip::ZipWriter::new(Cursor::new(Vec::new()));
        for (name, text) in files {
            zip.start_file(name, zip::write::SimpleFileOptions::default()).unwrap();
            std::io::Write::write_all(&mut zip, text.as_bytes()).unwrap();
        }
        zip.finish().unwrap().into_inner()
    }

    /// En formel fylt mot høyre og i en blokk lagres én gang i fila, og cellene peker på den. Hver
    /// celle får sine egne referanser. Den eldre `calamine` leste C2 som `=$B2*B$1`.
    #[test]
    fn filled_formulas_keep_their_own_references() {
        let rows = r#"<row r="1"><c r="B1"><v>1</v></c><c r="C1"><v>2</v></c><c r="D1"><v>3</v></c></row>
            <row r="2"><c r="A2"><v>10</v></c>
              <c r="B2"><f t="shared" ref="B2:D2" si="0">$A2*B$1</f><v>10</v></c>
              <c r="C2"><f t="shared" si="0"/><v>20</v></c>
              <c r="D2"><f t="shared" si="0"/><v>30</v></c></row>
            <row r="3"><c r="B3"><f t="shared" ref="B3:C4" si="1">B1*2</f><v>2</v></c>
              <c r="C3"><f t="shared" si="1"/><v>4</v></c></row>
            <row r="4"><c r="B4"><f t="shared" si="1"/><v>20</v></c>
              <c r="C4"><f t="shared" si="1"/><v>40</v></c></row>"#;
        let mut s = Session::new();
        assert!(import(&mut s, workbook(rows), "A1").unwrap().is_none());
        for (cell, input, value) in [
            ("B2", "=$A2*B$1", "10"),
            ("C2", "=$A2*C$1", "20"),
            ("D2", "=$A2*D$1", "30"),
            ("B3", "=B1*2", "2"),
            ("C3", "=C1*2", "4"),
            ("B4", "=B2*2", "20"),
            ("C4", "=C2*2", "40"),
        ] {
            let read = s.sheet_cell(cell).unwrap();
            assert_eq!((read.input.as_str(), read.text.as_str()), (input, value), "{cell}");
        }
    }

    /// Datoer leses som tallene de er i Excel. Som tekst telte de ikke i `COUNT` og `SUM`, uten at
    /// noe sa fra.
    #[test]
    fn dates_are_read_as_numbers() {
        let mut b = Workbook::new();
        let ws = b.add_worksheet();
        let date = Format::new().set_num_format("yyyy-mm-dd");
        for (row, day) in [45000., 45031.5].into_iter().enumerate() {
            ws.write_number_with_format(row as u32, 0, day, &date).unwrap();
        }
        ws.write_formula(0, 1, saved("=A2-A1", "31.5")).unwrap();
        ws.write_formula(1, 1, saved("=COUNT(A1:A2)", "2")).unwrap();
        let mut s = Session::new();
        assert!(import(&mut s, b.save_to_buffer().unwrap(), "A1").unwrap().is_none());
        let text = |cell: &str| s.sheet_cell(cell).unwrap().text;
        assert_eq!(["A1", "B1", "B2"].map(text), ["45000", "31.5", "2"]);
    }

    /// En fil som er liten pakket, men stor utpakket, stoppes før den leses, og et ark med flere
    /// rader enn regnearket har, sier at fila er for stor, ikke at den er ødelagt.
    #[test]
    fn a_workbook_that_is_too_large_says_so() {
        let bytes = workbook(&" ".repeat(3 << 20));
        assert!(bytes.len() < 10_000, "{}", bytes.len());
        assert!(!fits_unpacked(&bytes, 2 << 20).unwrap());
        assert!(fits_unpacked(&bytes, 4 << 20).unwrap());
        assert!(fits_unpacked(b"ikke en zip", 100).is_err());

        let mut s = Session::new();
        let far = workbook(r#"<row r="10001"><c r="A10001"><v>1</v></c></row>"#);
        assert_eq!(import(&mut s, far, "A1").unwrap_err().code, "sheet.xlsxTooLarge");
        assert_eq!(import(&mut s, b"tull".to_vec(), "A1").unwrap_err().code, "sheet.xlsxRead");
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
            range: Some("A1:B2".into()),
            kind: Some("histogram".into()),
            title: Some("Test".into()),
            x: Some("Verdi".into()),
            y: Some("Frekvenstetthet".into()),
            ..ChartArgs::default()
        })
        .unwrap();
        assert_eq!(s.sheet_view(0, 2, 0, 2).charts[0].values, vec![vec![Some(2.)], vec![Some(1.)]]);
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
    /// «Vis verdier», aksenavnet og teksten som sier hva tallet er, i Excel-diagrammene.
    #[test]
    fn values_and_axis_names_follow_into_excel() {
        let mut s = Session::new();
        s.sheet_paste("A1", "a\t1\nb\t\nc\t2").unwrap();
        s.sheet_paste("D1", "[0, 5>\t10\n[5, 15>\t10").unwrap();
        s.sheet_paste("A5", "d\t1\ne\t2").unwrap();
        let chart = |range: &str, kind: &str, show_values| ChartArgs {
            range: Some(range.into()),
            kind: Some(kind.into()),
            y: Some("Antall (stk)".into()),
            show_values: Some(show_values),
            value_note: Some("Tall på søylene: frekvens".into()),
            frequency: Some(true),
            ..ChartArgs::default()
        };
        // Hvert sitt festepunkt, så nummereringen under er fast (samme celle: se testen under).
        for (range, kind) in [("A1:B3", "column"), ("A5:B6", "pie"), ("D1:E2", "histogram")] {
            s.add_chart(chart(range, kind, true)).unwrap();
        }
        s.add_chart(chart("A3:B3", "column", false)).unwrap();
        let _format = s.format_scope();
        let mut zip =
            zip::ZipArchive::new(Cursor::new(export(s.construction()).unwrap().0)).unwrap();
        // Excel-diagrammene nummereres radvis etter festepunktet.
        let mut xml = |n: usize| {
            let mut xml = String::new();
            zip.by_name(&format!("xl/charts/chart{n}.xml"))
                .unwrap()
                .read_to_string(&mut xml)
                .unwrap();
            xml
        };
        let column = xml(1);
        assert!(
            column.contains("<c:showVal val=\"1\"/>") && column.contains("Antall (stk)"),
            "{column}"
        );
        // Hullet i raden uten verdi har ingen etikett.
        assert!(column.contains("<c:delete val=\"1\"/>"), "{column}");
        let pie = xml(4);
        assert!(pie.contains("<c:showPercent val=\"1\"/>") && pie.contains("0.000%"), "{pie}");
        let histogram = xml(2);
        assert!(histogram.contains("Tall på søylene: frekvens"), "{histogram}");
        assert_eq!(histogram.matches("<c:ser>").count(), 3, "{histogram}");
        let plain = xml(3);
        assert!(!plain.contains("showVal val=\"1\""), "{plain}");
    }

    /// #26: to diagrammer av samme område har samme festepunkt (stolpe og sektor av samme tall).
    /// Begge kommer med i Excel, også histogrammet som bilde, forskjøvet så de ikke dekker hverandre.
    #[test]
    fn charts_on_the_same_cell_are_all_exported() {
        let mut s = Session::new();
        s.sheet_paste("A1", "a\t1\nb\t2").unwrap();
        s.sheet_paste("D1", "[-1, 5>\t10\n[5, 15>\t10").unwrap();
        let chart = |range: &str, kind: &str| ChartArgs {
            range: Some(range.into()),
            kind: Some(kind.into()),
            ..ChartArgs::default()
        };
        for (range, kind) in [
            ("A1:B2", "column"),
            ("A1:B2", "pie"),
            ("A1:B2", "line"),
            ("D1:E2", "histogram"),
            ("D1:E2", "histogram"),
        ] {
            s.add_chart(chart(range, kind)).unwrap();
        }
        assert_eq!(charts::views(s.construction()).len(), 5);
        let mut zip =
            zip::ZipArchive::new(Cursor::new(export(s.construction()).unwrap().0)).unwrap();
        let names = (0..zip.len())
            .map(|i| zip.by_index(i).unwrap().name().unwrap().to_string())
            .collect::<Vec<_>>();
        let count = |prefix: &str| names.iter().filter(|n| n.starts_with(prefix)).count();
        assert_eq!(count("xl/charts/chart"), 3, "{names:?}");
        // Like bilder lagres én gang og vises fra to festepunkter.
        assert_eq!(count("xl/media/image"), 1, "{names:?}");
        let mut drawing = String::new();
        zip.by_name("xl/drawings/drawing1.xml").unwrap().read_to_string(&mut drawing).unwrap();
        assert_eq!(drawing.matches("<xdr:twoCellAnchor").count(), 5, "{drawing}");
    }

    /// Excel regner sektorprosenten selv; formatet har dokumentets desimaler, og med gjeldende
    /// siffer så mange som skjermen viser.
    #[test]
    fn pie_percent_in_excel_is_computed_with_the_documents_decimals() {
        use setika_doc::{Rounding, RoundingMode};
        for (cells, mode, digits, format) in [
            ("a\t14\nb\t86", RoundingMode::Decimals, 0, "0%"),
            ("a\t1\nb\t2", RoundingMode::Decimals, 1, "0.0%"),
            ("a\t1\nb\t1", RoundingMode::Decimals, 3, "0.000%"),
            ("a\t14\nb\t86", RoundingMode::SignificantFigures, 1, "0%"),
            ("a\t1\nb\t2", RoundingMode::SignificantFigures, 3, "0.0%"),
        ] {
            let mut s = Session::new();
            let mut settings = s.settings();
            settings.rounding = Rounding { mode, digits };
            s.set_settings(settings);
            s.sheet_paste("A1", cells).unwrap();
            s.add_chart(ChartArgs {
                range: Some("A1:B2".into()),
                kind: Some("pie".into()),
                show_values: Some(true),
                ..ChartArgs::default()
            })
            .unwrap();
            let _format = s.format_scope();
            let mut zip =
                zip::ZipArchive::new(Cursor::new(export(s.construction()).unwrap().0)).unwrap();
            let mut xml = String::new();
            zip.by_name("xl/charts/chart1.xml").unwrap().read_to_string(&mut xml).unwrap();
            assert!(xml.contains("<c:showPercent val=\"1\"/>"), "{xml}");
            assert!(xml.contains(&format!("formatCode=\"{format}\"")), "{format}: {xml}");
            // Ingen fast tekst som blir stående når dataene endres i Excel.
            assert!(!xml.contains("<a:t>"), "{xml}");
        }
    }

    /// Bildet for grenser Excel ikke kan vise, har ingen tallskala, så søylene har alltid et tall,
    /// også i en søyle som er smalere enn tallet.
    #[test]
    fn histogram_picture_always_has_numbers_on_the_bars() {
        let picture = |cells: &str, show_values: bool| {
            let mut s = Session::new();
            s.sheet_paste("A1", cells).unwrap();
            s.add_chart(ChartArgs {
                range: Some("A1:B2".into()),
                kind: Some("histogram".into()),
                show_values: Some(show_values),
                frequency: Some(true),
                value_note: Some("Tall på søylene: frekvens".into()),
                ..ChartArgs::default()
            })
            .unwrap();
            let bytes = crate::render::raster::histogram(&charts::views(s.construction())[0]);
            tiny_skia::Pixmap::decode_png(&bytes.unwrap()).unwrap()
        };
        // Pikselradene: rett over den høyeste søylen, og nederst der merkingen står.
        let ink = |p: &tiny_skia::Pixmap, rows: std::ops::Range<u32>| -> Vec<bool> {
            rows.flat_map(|y| (0..640).map(move |x| (x, y)))
                .map(|(x, y)| p.pixel(x, y).unwrap().red() < 200)
                .collect()
        };
        let cells = "[0.5, 5>\t10\n[5, 15>\t10";
        let (plain, chosen) = (picture(cells, false), picture(cells, true));
        for p in [&plain, &chosen] {
            assert!(ink(p, 52..66).contains(&true), "mangler tall på søylen");
        }
        // Med «Vis verdier» står frekvensen der tettheten sto, og bildet sier det.
        assert_ne!(ink(&plain, 52..66), ink(&chosen, 52..66));
        assert!(!ink(&plain, 346..360).contains(&true));
        assert!(ink(&chosen, 346..360).contains(&true));
        let narrow = "[0, 0.5>\t10\n[0.5, 1000>\t10";
        for show_values in [false, true] {
            assert!(ink(&picture(narrow, show_values), 52..66).contains(&true), "{show_values}");
        }
    }

    // Rettingsrunde R1: Excel kjenner ikke `C2:C`, så åpne ender skrives med siste rad.
    #[test]
    fn open_ended_ranges_are_written_with_the_last_row() {
        let mut s = Session::new();
        s.sheet_paste("A1", "1\t=Sum(A1:A)\t=Sum(a:a)").unwrap();
        let bytes = export(s.construction()).unwrap().0;
        let mut zip = zip::ZipArchive::new(Cursor::new(&bytes)).unwrap();
        let mut xml = String::new();
        zip.by_name("xl/worksheets/sheet1.xml").unwrap().read_to_string(&mut xml).unwrap();
        assert!(xml.contains("SUM(A1:A$9999)"), "{xml}");
        assert!(xml.contains("SUM(A$1:A$9999)"), "{xml}");
        assert_eq!(s.sheet_cell("B1").unwrap().input, "=Sum(A1:A)");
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
                range: Some(range.into()),
                kind: Some("column".into()),
                ..ChartArgs::default()
            })
            .unwrap();
        }
        s.sheet_set("B2", "").unwrap();
        let data = charts::views(s.construction());
        assert_eq!(data[0].labels, ["a", "b", "c"]);
        assert_eq!(data[0].values, [vec![Some(1.)], vec![None], vec![Some(3.)]]);
        let mut zip =
            zip::ZipArchive::new(Cursor::new(export(s.construction()).unwrap().0)).unwrap();
        let mut xml = String::new();
        zip.by_name("xl/charts/chart1.xml").unwrap().read_to_string(&mut xml).unwrap();
        assert!(xml.contains("$B$1:$B$3"));
        assert!(zip.by_name("xl/charts/chart2.xml").is_err());
    }
    /// Formelen skrives fra uttrykket (`Sheet::excel_formula`). Der Excel ikke har den, står svaret
    /// som et tall, så formlene som leser cellen, fortsatt stemmer (D389).
    #[test]
    fn a_formula_excel_does_not_have_is_saved_as_its_value() {
        let mut s = Session::new();
        s.sheet_paste("A1", "3\n7").unwrap();
        for (cell, input) in [
            ("B1", "=2A1"),
            ("B2", "=Variasjonsbredde(A1:A2)"),
            ("B3", "=B2+1"),
            ("B4", "=A1/0"),
            ("B5", "=A1>2"),
        ] {
            s.sheet_set(cell, input).unwrap();
        }
        let (bytes, warning) = export(s.construction()).unwrap();
        let warning = warning.unwrap();
        assert_eq!(warning.code, "sheet.xlsxFormulaExport");
        assert_eq!(warning.params["cells"].to_string(), "B2, B4");
        let mut book: Xlsx<_> = Xlsx::new(Cursor::new(bytes)).unwrap();
        let formulas = book.worksheet_formula("Ark").unwrap();
        let written = |row| formulas.get_value((row, 1)).map_or("", String::as_str).to_owned();
        assert_eq!([0, 1, 2, 3, 4].map(written), ["2*A1", "", "B2+1", "", "IF(A1>2,1,0)"]);
        let values = book.worksheet_range("Ark").unwrap();
        assert_eq!(values.get_value((1, 1)), Some(&Data::Float(4.0)));
        assert_eq!(values.get_value((3, 1)), Some(&Data::String("=A1/0".into())));
    }

    /// Formlene eksporten skriver med Excels navn (`PI()`, `EXP`, `LN`, `LOG10`, `%`), er fortsatt
    /// formler når filen settes inn igjen.
    #[test]
    fn exported_functions_are_formulas_when_read_back() {
        let mut s = Session::new();
        s.sheet_paste("A1", "3\n7").unwrap();
        let cells = ["=2pi*A1", "=e^(A1/2)", "=ln(A2)+lg(A2)", "=25%*A2", "=exp(1)-e", "=pi"];
        for (row, input) in cells.iter().enumerate() {
            s.sheet_set(&format!("B{}", row + 1), input).unwrap();
        }
        let (bytes, warning) = export(s.construction()).unwrap();
        assert!(warning.is_none(), "{warning:?}");
        let mut other = Session::new();
        assert!(import(&mut other, bytes, "A1").unwrap().is_none());
        for (row, input) in cells.iter().enumerate() {
            let cell = format!("B{}", row + 1);
            let (sent, read) = (s.sheet_cell(&cell).unwrap(), other.sheet_cell(&cell).unwrap());
            assert!(read.input.starts_with('='), "{input}: {}", read.input);
            assert_eq!(read.text, sent.text, "{input}: {}", read.input);
        }
    }

    /// Bare det første arket settes inn, så eleven får vite at det er flere. Et skjult ark er ikke
    /// noe eleven savner.
    #[test]
    fn a_file_with_more_sheets_says_which_one_was_read() {
        let file = |first: &[(&str, bool)], others: &[bool]| {
            let mut book = Workbook::new();
            let ws = book.add_worksheet();
            ws.set_name("Høyder").unwrap();
            for (row, (text, formula)) in first.iter().enumerate() {
                match formula {
                    true => ws.write_formula(row as u32, 0, *text).unwrap(),
                    false => ws.write_string(row as u32, 0, *text).unwrap(),
                };
            }
            for hidden in others {
                let ws = book.add_worksheet();
                ws.write_number(0, 0, 7).unwrap();
                ws.set_hidden(*hidden);
            }
            book.save_to_buffer().unwrap()
        };
        let notice = |bytes| {
            let mut s = Session::new();
            let notice = import(&mut s, bytes, "A1").unwrap()?;
            let sheet = notice.params.get("sheet").map(ToString::to_string);
            Some((notice.code, sheet))
        };
        let named = |code: &str| Some((code.to_owned(), Some("Høyder".to_owned())));
        let text = [("tekst", false)];
        let formula = [("=XLOOKUP(1,B1:B3,C1:C3)", true)];
        assert_eq!(notice(file(&text, &[])), None);
        assert_eq!(notice(file(&text, &[false])), named("sheet.xlsxSheets"));
        assert_eq!(notice(file(&[], &[false])), named("sheet.xlsxSheets"));
        assert_eq!(notice(file(&text, &[true])), None);
        assert_eq!(notice(file(&formula, &[])), Some(("sheet.xlsxFormula".to_owned(), None)));
        assert_eq!(notice(file(&formula, &[false])), Some(("sheet.xlsxNotices".to_owned(), None)));
    }

    /// #153: navn med punktum (`STDAV.P`, `VARIANS.P`, `.S`) lagres som formel, og importen gir
    /// dem tilbake, også med Excels prefiks `_xlfn.` og de eldre `STDEVP` og `VARP`.
    #[test]
    fn dotted_names_are_written_as_formulas_and_read_back() {
        let mut s = Session::new();
        s.sheet_paste("A1", "1\n2\n3\n6").unwrap();
        let cells = [
            ("B1", "=STDAV.P(A1:A4)", "STDEVP(A1:A4)", "=STDEV.P(A1:A4)"),
            ("B2", "=VARIANS.P(A1:A4)", "VARP(A1:A4)", "=VAR.P(A1:A4)"),
            ("B3", "=stdav.s(A1:A4)", "STDEV(A1:A4)", "=STDEV(A1:A4)"),
            ("B4", "=Var.S(A1:A4)", "VAR(A1:A4)", "=VAR(A1:A4)"),
            (
                "B5",
                r#"=ANTALL.HVIS(A1:A4; ">2")"#,
                r#"COUNTIF(A1:A4,"&gt;2")"#,
                r#"=COUNTIF(A1:A4,">2")"#,
            ),
        ];
        for (cell, input, ..) in cells {
            s.sheet_set(cell, input).unwrap();
        }
        let values: Vec<String> = cells.iter().map(|c| s.sheet_cell(c.0).unwrap().text).collect();
        let (bytes, warning) = export(s.construction()).unwrap();
        assert!(warning.is_none(), "{warning:?}");
        let mut zip = zip::ZipArchive::new(Cursor::new(&bytes)).unwrap();
        let mut xml = String::new();
        zip.by_name("xl/worksheets/sheet1.xml").unwrap().read_to_string(&mut xml).unwrap();
        for (_, _, excel, _) in cells {
            assert!(xml.contains(&format!("<f>{excel}</f>")), "{excel}: {xml}");
        }
        drop(zip);
        let mut other = Session::new();
        assert!(import(&mut other, bytes, "A1").unwrap().is_none());
        for ((cell, _, _, back), value) in cells.iter().zip(&values) {
            let read = other.sheet_cell(cell).unwrap();
            assert_eq!((read.input.as_str(), &read.text), (*back, value), "{cell}");
        }
        // Excel skriver `STDEV.P`, `STDEV.S` og `VAR.S` med `_xlfn.`; rust_xlsxwriter gjør det samme.
        let mut b = Workbook::new();
        let ws = b.add_worksheet();
        for (row, v) in [1., 2., 3., 6.].into_iter().enumerate() {
            ws.write_number(row as u32, 0, v).unwrap();
        }
        let (population, sample) = (3.5f64, 14.0f64 / 3.0);
        let sums = [
            ("=STDEV.P(A1:A4)", population.sqrt()),
            ("=_xlfn.VAR.S(A1:A4)+_xlfn.STDEV.S(A1:A4)", sample + sample.sqrt()),
            ("=STDEVP(A1:A4)+VARP(A1:A4)", population.sqrt() + population),
        ];
        for (row, (formula, value)) in sums.into_iter().enumerate() {
            ws.write_formula(row as u32, 1, saved(formula, &value.to_string())).unwrap();
        }
        let mut third = Session::new();
        assert!(import(&mut third, b.save_to_buffer().unwrap(), "A1").unwrap().is_none());
        assert_eq!(third.sheet_cell("B1").unwrap().input, "=STDEV.P(A1:A4)");
        assert_eq!(third.sheet_cell("B2").unwrap().input, "=VAR(A1:A4)+STDEV(A1:A4)");
        assert_eq!(third.sheet_cell("B3").unwrap().input, "=STDEV.P(A1:A4)+VAR.P(A1:A4)");
        assert_eq!(third.sheet_cell("B1").unwrap().text, values[0]);
    }
}
