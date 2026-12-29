use super::*;
use crate::Session;
use crate::format::decimal_text;
use setika_geo::{Construction, SheetChart};

pub(crate) fn views(c: &Construction) -> Vec<ChartView> {
    c.sheet_extras().charts.iter().map(|chart| view(c.sheet(), chart).0).collect()
}

pub(super) fn view(s: &Sheet, c: &SheetChart) -> (ChartView, Vec<CellRef>) {
    let (out, sources, _) = build(s, c);
    (out, sources)
}

/// Diagrammet, cellene det bygger på, og grunnen når typen ikke kan vise dataene (da er
/// `values` tom). Grunnen er den første raden som feiler, så eleven får vite hva som må rettes.
fn build(s: &Sheet, c: &SheetChart) -> (ChartView, Vec<CellRef>, Option<ChartUnfit>) {
    let mut sources = Vec::new();
    let mut out = ChartView {
        row: c.anchor.row(),
        col: c.anchor.col(),
        kind: c.kind.clone(),
        range: CellRange::new(c.first, c.last).to_string(),
        title: c.title.clone(),
        x: c.x.clone(),
        y: c.y.clone(),
        show_values: c.show_values,
        frequency: c.frequency,
        labels: vec![],
        series: vec![],
        values: vec![],
        widths: vec![],
        value_labels: vec![],
        value_texts: vec![],
        value_note: String::new(),
    };
    let range = CellRange::new(c.first, c.last);
    if range.width() < 2 || range.width() > 13 || range.height() > 501 {
        return (out, sources, Some(ChartUnfit::Area));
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
    let mut unfit = None;
    let empty = |r: &CellRef| matches!(s.value(*r), CellValue::Empty);
    // En sektor og en klasse uten tall kan ikke tegnes; ellers er en tom celle et hull i raden.
    let holes = !hist && c.kind != "pie";
    for row in rows.chunks(w) {
        if row[1..].iter().all(empty) && (!holes || empty(&row[0])) || hist && empty(&row[0]) {
            continue;
        }
        // Tallene først, så intervallene: grunnen sier det første eleven må rette.
        let mut numbers = Vec::new();
        for cell in &row[1..] {
            match s.value(*cell) {
                CellValue::Empty => numbers.push(None),
                value => match value.number().filter(|v| v.is_finite()) {
                    Some(number) => numbers.push(Some(number)),
                    None => unfit = Some(ChartUnfit::Numbers),
                },
            }
        }
        if unfit.is_some() {
            break;
        }
        let width = if hist {
            let CellValue::Interval(_, a, b) = s.value(row[0]) else {
                unfit = Some(ChartUnfit::Intervals);
                break;
            };
            if last.is_some_and(|end: f64| end.total_cmp(a).is_ne()) {
                unfit = Some(ChartUnfit::Intervals);
                break;
            }
            last = Some(*b);
            b - a
        } else {
            1.
        };
        let values: Vec<Option<f64>> = numbers.iter().map(|v| v.map(|v| v / width)).collect();
        if !holes && values.iter().flatten().any(|v| *v < 0.) {
            unfit = Some(ChartUnfit::NotNegative);
            break;
        }
        sources.push(row[0]);
        // Frekvensen og verdiene skrives som cellen viser dem; tettheten er regnet ut her.
        let texts: Vec<String> = if hist && !c.frequency {
            values.iter().flatten().map(|v| decimal_text(*v)).collect()
        } else {
            row[1..].iter().map(|r| shown_text(s, *r)).collect()
        };
        if c.show_values && c.kind != "pie" {
            out.value_labels.push(texts.clone());
        }
        out.value_texts.push(texts);
        out.labels.push(shown_text(s, row[0]));
        out.widths.push(width);
        out.values.push(values);
    }
    if unfit.is_none() && out.values.iter().flatten().all(Option::is_none) {
        unfit = Some(ChartUnfit::Numbers);
    }
    if unfit.is_none() && c.kind == "pie" && out.numbers().all(|v| v == 0.) {
        unfit = Some(ChartUnfit::Zero);
    }
    if unfit.is_some() {
        out.values.clear();
        out.labels.clear();
        out.widths.clear();
        out.value_texts.clear();
        sources.clear();
    }
    if out.values.is_empty() {
        out.value_labels.clear();
    } else if c.show_values {
        if c.kind == "pie" {
            let sum: f64 = out.numbers().sum();
            out.value_labels =
                out.numbers().map(|v| vec![decimal_text(100. * v / sum) + "%"]).collect();
        } else if hist {
            out.value_note = c.value_note.clone();
        }
    }
    (out, sources, unfit)
}

/// Overskrifter: den andre cellen i første rad er tekst.
fn has_header(s: &Sheet, cells: &[CellRef]) -> bool {
    matches!(s.value(cells[1]), CellValue::Text(_))
}

/// Histogrammets y-akse på hvert språk (D330, som `sheet.density` i UI-et). Søylene viser alltid
/// frekvenstetthet, så aksen har fast navn.
const DENSITY: [&str; 3] = ["Frekvenstetthet", "Frekvenstettleik", "Frequency density"];

fn density_axis(language: setika_doc::Language) -> &'static str {
    match language {
        setika_doc::Language::Nb => DENSITY[0],
        setika_doc::Language::Nn => DENSITY[1],
        setika_doc::Language::En => DENSITY[2],
    }
}

/// Grensene for tekstene i et diagram, ved innsetting og ved lesing av fil. Et histogram med et
/// annet navn på y-aksen godtas ikke (D330).
pub(super) fn texts_fit(c: &SheetChart) -> bool {
    [&c.title, &c.x, &c.y, &c.value_note].iter().all(|v| v.len() <= 256)
        && (c.kind != "histogram" || DENSITY.contains(&c.y.as_str()))
}

/// Største område et diagram kan lages av.
fn area_fits(range: CellRange) -> bool {
    (2..=13).contains(&range.width()) && range.height() <= 501
}

/// Et diagram av `kind` over `range` uten tekster og verdier, til galleriet og regelen under.
fn bare(kind: &str, range: CellRange) -> SheetChart {
    SheetChart {
        kind: kind.into(),
        first: range.start(),
        last: range.end(),
        anchor: range.start(),
        title: String::new(),
        x: String::new(),
        y: String::new(),
        show_values: false,
        frequency: false,
        value_note: String::new(),
    }
}

/// Om diagramtypen passer til dataene i området, og grunnen når den ikke gjør det. Samme regel
/// for galleriet og innsettingen (D339).
pub(super) fn fit(s: &Sheet, kind: &str, range: CellRange) -> Result<ChartView, ChartUnfit> {
    if !area_fits(range) {
        return Err(ChartUnfit::Area);
    }
    let series = range.width() - 1;
    match kind {
        "column" | "pie" | "histogram" if series != 1 => return Err(ChartUnfit::OneSeries),
        "grouped" | "stacked" if series < 2 => return Err(ChartUnfit::TwoSeries),
        _ => {}
    }
    match build(s, &bare(kind, range)) {
        (shown, _, None) => Ok(shown),
        (_, _, Some(unfit)) => Err(unfit),
    }
}

/// Første kolonne har bare tall under overskriftsraden (tomme celler teller ikke), så stolpe og
/// sektor skriver tallene som navn (#55).
fn first_column_is_numbers(s: &Sheet, range: CellRange) -> bool {
    let w = usize::from(range.width());
    if w < 2 {
        return false;
    }
    let mut cells = range.cells().collect::<Vec<_>>();
    if has_header(s, &cells) {
        cells.drain(..w);
    }
    let firsts = cells.chunks(w).map(|row| s.value(row[0])).collect::<Vec<_>>();
    firsts.iter().any(|v| matches!(v, CellValue::Number(_)))
        && firsts.iter().all(|v| matches!(v, CellValue::Number(_) | CellValue::Empty))
}

impl Session {
    /// Diagramgalleriet for området: ett kort per type, med forhåndsvisning eller grunnen til at
    /// typen ikke passer, og forslaget til aksenavn fra overskriftsraden.
    pub(super) fn sheet_chart_gallery(&self, range: &str) -> ChartGallery {
        let _format = self.format_scope();
        let s = self.construction().sheet();
        let range = parse_range(range).map_err(drop).and_then(|r| block(r).map_err(drop));
        let numbers_as_names = range.is_ok_and(|r| first_column_is_numbers(s, r));
        let cards = SHEET_CHART_TYPES
            .iter()
            .map(|kind| {
                let shown = range.map_err(|()| ChartUnfit::Area).and_then(|r| fit(s, kind, r));
                let note = match *kind {
                    _ if shown.is_err() || !numbers_as_names => None,
                    "column" => Some(ChartNote::NamesOnXAxis),
                    "pie" => Some(ChartNote::NamesOnSectors),
                    _ => None,
                };
                ChartCard {
                    kind: (*kind).into(),
                    unfit: shown.as_ref().err().copied(),
                    preview: shown.ok(),
                    note,
                }
            })
            .collect();
        let mut gallery = ChartGallery { cards, ..ChartGallery::default() };
        let Ok(range) = range else { return gallery };
        let first = range.cells().take(usize::from(range.width())).collect::<Vec<_>>();
        // Med flere serier gir tall i første rad forklaringen kolonnebokstaver i stedet for navn.
        gallery.first_row_is_data = first.len() >= 3
            && matches!(s.value(first[0]), CellValue::Text(_) | CellValue::Empty)
            && first[1..].iter().all(|c| matches!(s.value(*c), CellValue::Number(_)));
        if first.len() >= 2 && has_header(s, &first) {
            gallery.x = shown_text(s, first[0]);
            // Med flere serier har y-aksen ikke ett navn.
            if first.len() == 2 {
                gallery.y = shown_text(s, first[1]);
            }
        }
        gallery
    }

    /// Setter inn et diagram, eller endrer feltene som er med i diagram `index` (ny type, tittel,
    /// akser eller «Vis verdier») på samme plass.
    pub(super) fn add_chart(&mut self, a: ChartArgs) -> Result<(), ErrorDto> {
        let invalid = || ErrorDto::from(msg!("sheet.chartData"));
        let c = self.construction();
        let mut extras = c.sheet_extras().clone();
        let mut chart = match a.index {
            Some(i) => extras.charts.get(i).ok_or_else(|| msg!("sheetRange"))?.clone(),
            None if extras.charts.len() >= 50 => return Err(msg!("sheetTooLarge").into()),
            None => {
                let range = block(parse_range(a.range.as_deref().ok_or_else(invalid)?)?)?;
                let mut new = bare(a.kind.as_deref().ok_or_else(invalid)?, range);
                new.anchor = CellRef::new(range.end().col().saturating_add(1), range.start().row())
                    .unwrap_or(range.start());
                new
            }
        };
        if let Some(range) = &a.range {
            let range = block(parse_range(range)?)?;
            (chart.first, chart.last) = (range.start(), range.end());
        }
        let set = |to: &mut String, from: Option<String>| {
            if let Some(v) = from {
                *to = v;
            }
        };
        set(&mut chart.kind, a.kind);
        set(&mut chart.title, a.title);
        set(&mut chart.x, a.x);
        set(&mut chart.y, a.y);
        set(&mut chart.value_note, a.value_note);
        chart.show_values = a.show_values.unwrap_or(chart.show_values);
        chart.frequency = a.frequency.unwrap_or(chart.frequency);
        if chart.kind == "histogram" {
            chart.y = density_axis(self.language).into();
        }
        let range = CellRange::new(chart.first, chart.last);
        if !SHEET_CHART_TYPES.contains(&chart.kind.as_str())
            || !texts_fit(&chart)
            || fit(c.sheet(), &chart.kind, range).is_err()
        {
            return Err(invalid());
        }
        match a.index {
            Some(i) => extras.charts[i] = chart,
            None => extras.charts.push(chart),
        }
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
