//! Regnearket: DTO-ene og kommandoene panelet bruker. Celleoperasjonene ligger i
//! `sheet/edit.rs`, utklippet i `sheet/clipboard.rs`, filvelgerne i `sheet/files.rs` og lagringen i
//! dokumentet i `sheet/storage.rs`.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use setika_expr::{Message, msg};
use setika_geo::GeoError;
use setika_geo::spreadsheet::{Align, CellRange, CellRef, Sheet, Value as CellValue};

use crate::InputResult;
use crate::errors::geo_error;
use crate::panels::sheet::graphics::ChartFigure;
use crate::wire::{arguments, reply};
use crate::{DocSettings, ErrorDto, Host};

pub(crate) mod charts;
pub(crate) mod clipboard;
mod edit;
pub(crate) mod files;
pub(crate) mod graphics;
mod lists;
mod storage;
mod xlsx;

pub(crate) use lists::{list_of_cells, numeric_rows};
pub(crate) use storage::{read, write};

/// Flest celler ett utsnitt, en kopi eller en innliming kan omfatte.
const MAX_BLOCK: usize = 100_000;

/// Felles for innsetting, dokumentlesing og diagramgalleriet, i galleriets rekkefølge (D339).
pub const SHEET_CHART_TYPES: &[&str] =
    &["column", "line", "pie", "grouped", "stacked", "histogram"];

/// Hva en celle inneholder.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum CellKind {
    Number,
    Text,
    Error,
    Empty,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CellDto {
    pub col: u16,
    pub row: u16,
    /// Råteksten, slik den står i formellinjen.
    pub input: String,
    /// Teksten cellen viser.
    pub text: String,
    /// Skrivemåtene av tallet fra den lengste til den korteste, når cellen har «Automatisk»
    /// desimaler: visningen viser den første som får plass i kolonnen, og `###` når ingen gjør
    /// det (#67). Tom når cellen bare viser `text`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub fits: Vec<String>,
    pub kind: CellKind,
    pub bold: bool,
    pub border: bool,
    pub background: Option<u32>,
    pub percent: bool,
    pub thousands: bool,
    pub decimals: Option<u8>,
    /// `left`, `center`, `right` eller `auto`.
    pub align: Align,
    /// Forklaringen til en feilcelle; cellen selv viser bare koden, som `#SIRKEL` (E154).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error: Option<ErrorDto>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SheetView {
    pub markers: Vec<(u16, String)>,
    pub next: Option<String>,
    pub charts: Vec<ChartView>,
    /// Cellene med innhold i utsnittet.
    pub cells: Vec<CellDto>,
    /// Antall rader og kolonner fra `A1` til siste celle med innhold.
    pub used_rows: u16,
    pub used_cols: u16,
    /// `(kolonne, bredde)` for kolonner med annen bredde enn standard.
    pub widths: Vec<(u16, u16)>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ChartView {
    pub col: u16,
    pub row: u16,
    pub kind: String,
    /// Området diagrammet er laget av, som `A1:B5`.
    pub range: String,
    pub title: String,
    /// Aksenavnene; enheten skriver eleven i navnet (D339).
    pub x: String,
    pub y: String,
    /// Valgene slik de er lagret, så diagrammet kan redigeres.
    pub show_values: bool,
    pub frequency: bool,
    pub labels: Vec<String>,
    pub series: Vec<String>,
    /// Én rad per navn i `labels`. En tom celle er et hull: ingen søyle og ikke noe punkt.
    pub values: Vec<Vec<Option<f64>>>,
    pub widths: Vec<f64>,
    /// Tallet på hver søyle, hvert punkt og hver sektor, ferdig skrevet; tom når «Vis verdier» er av.
    pub value_labels: Vec<Vec<String>>,
    /// Tallene som cellene viser dem (tettheten i et histogram regnet ut), alltid med: teksten
    /// under musepekeren (T33, D331).
    pub value_texts: Vec<Vec<String>>,
    /// Sier hvilket tall histogrammet viser; tom ellers.
    pub value_note: String,
}

impl ChartView {
    /// Tallene i diagrammet, uten hullene.
    pub(crate) fn numbers(&self) -> impl Iterator<Item = f64> + '_ {
        self.values.iter().flatten().filter_map(|v| *v)
    }
}

/// Hvorfor en diagramtype ikke passer til de markerte dataene; teksten står i `sheet.unfit.*`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum ChartUnfit {
    /// Området må ha en kolonne med navn og minst én med tall.
    Area,
    /// Typen viser én tallkolonne.
    OneSeries,
    /// Typen trenger minst to tallkolonner.
    TwoSeries,
    /// Første kolonne må være intervaller som henger sammen, som `[0, 5>`.
    Intervals,
    /// Tallene kan ikke være negative (histogram og sektor).
    NotNegative,
    /// Et sektordiagram trenger minst ett tall som ikke er 0.
    Zero,
    /// Kolonnene etter den første må ha tall.
    Numbers,
}

/// Det kortet sier om en type som passer; teksten står i `sheet.note.*`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum ChartNote {
    /// Første kolonne har bare tall, og stolpediagrammet skriver dem som navn på x-aksen (#55).
    NamesOnXAxis,
    /// Første kolonne har bare tall, og sektordiagrammet bruker dem som navn på sektorene (#55).
    NamesOnSectors,
}

/// Ett kort i diagramgalleriet: forhåndsvisningen av de markerte dataene, eller grunnen til at
/// typen er grå.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ChartCard {
    pub kind: String,
    pub preview: Option<ChartView>,
    pub unfit: Option<ChartUnfit>,
    /// En linje om hvordan typen leser dataene, når den kan overraske (eierens valg O1, #55).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub note: Option<ChartNote>,
}

/// Diagramgalleriet for et område: kortene og forslaget til aksenavn fra overskriftsraden (tomt
/// uten overskrifter).
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ChartGallery {
    pub x: String,
    pub y: String,
    pub cards: Vec<ChartCard>,
    /// Første rad har tall etter første kolonne og leses som data, også når tallene er ment som
    /// overskrifter (årstall). Galleriet sier det, så regelen ikke gjetter stille (#90).
    pub first_row_is_data: bool,
}

/// En celle, 0-basert.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct CellPos {
    pub col: u16,
    pub row: u16,
}

/// En merking: cellen det skrives i, og den andre enden.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct SheetSelection {
    pub active: CellPos,
    pub end: CellPos,
}

/// Tolk en adresse brukeren har skrevet, som `B3` eller `c4:$A$1`, med endene slik de står.
/// `None` når den ikke er gyldig.
pub(crate) fn typed_selection(text: &str) -> Option<SheetSelection> {
    let (active, end) = text.split_once(':').unwrap_or((text, text));
    let cell = |t: &str| t.parse::<CellRef>().ok().map(|c| CellPos { col: c.col(), row: c.row() });
    Some(SheetSelection { active: cell(active)?, end: cell(end)? })
}

/// Svaret på en endring som kan avvises.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct SheetReply {
    pub error: Option<ErrorDto>,
}

fn failed(e: &GeoError) -> ErrorDto {
    match e {
        GeoError::Cycle => msg!("sheetCircular").into(),
        other => geo_error(other, None).into(),
    }
}

fn outcome(result: Result<(), ErrorDto>) -> SheetReply {
    SheetReply { error: result.err() }
}

pub(crate) fn parse_range(text: &str) -> Result<CellRange, ErrorDto> {
    text.parse().map_err(|_| ErrorDto::from(msg!("sheetRange")))
}

pub(crate) fn block(range: CellRange) -> Result<CellRange, ErrorDto> {
    if usize::from(range.width()) * usize::from(range.height()) <= MAX_BLOCK {
        Ok(range)
    } else {
        Err(ErrorDto::from(msg!("sheetTooLarge")))
    }
}

pub(crate) const TOO_LARGE: GeoError = GeoError::InvalidDefinition(msg!("sheet.doesNotFit"));

/// Delen av området som kan ha innhold.
fn used_part(sheet: &Sheet, range: CellRange) -> Vec<CellRef> {
    sheet.cells().filter(|c| range.contains(*c)).collect()
}

/// Teksten cellen viser: cellens eget format, ellers dokumentets avrunding (D331). Må kalles innenfor
/// `format_scope`.
pub(crate) fn shown_text(sheet: &Sheet, c: CellRef) -> String {
    sheet.display_with(c, crate::format::precision())
}

fn cell_dto(sheet: &Sheet, c: CellRef) -> CellDto {
    let format = sheet.format(c);
    CellDto {
        col: c.col(),
        row: c.row(),
        input: match sheet.value(c) {
            CellValue::Number(v)
                if format.percent && !sheet.input(c).trim_start().starts_with('=') =>
            {
                format!("{}%", setika_expr::format::round_significant(v * 100., 15))
            }
            _ => sheet.input(c).to_owned(),
        },
        // Cellens eget format (Format-knappene); uten det dokumentets avrunding, tre desimaler som
        // standard som resten av appen (D331).
        text: shown_text(sheet, c),
        fits: sheet.fitting_texts(c, crate::format::precision()),
        kind: match sheet.value(c) {
            CellValue::Empty => CellKind::Empty,
            CellValue::Number(_) => CellKind::Number,
            CellValue::Text(_) | CellValue::Interval(..) => CellKind::Text,
            CellValue::Error(_) => CellKind::Error,
        },
        bold: format.bold,
        border: format.border,
        background: format.background,
        percent: format.percent,
        thousands: format.thousands,
        decimals: format.decimals,
        align: format.align,
        error: match sheet.value(c) {
            CellValue::Error(e) => Some(e.message().into()),
            _ => None,
        },
    }
}

// Kommandoer.

#[derive(Deserialize)]
struct Window {
    row: u16,
    rows: u16,
    col: u16,
    cols: u16,
}

#[derive(Deserialize)]
struct Cell {
    cell: String,
}

#[derive(Deserialize)]
struct Typed {
    text: String,
}

#[derive(Deserialize)]
struct Set {
    cell: String,
    text: String,
}

#[derive(Deserialize)]
struct Range {
    range: String,
}

#[derive(Deserialize)]
struct Copy {
    range: String,
    inputs: bool,
}

#[derive(Deserialize)]
struct CopyPaste {
    source: String,
    destination: String,
}

#[derive(Deserialize)]
struct Fill {
    source: String,
    down: bool,
    count: u16,
}

#[derive(Deserialize)]
struct Structure {
    rows: bool,
    delete: bool,
    at: u16,
    count: u16,
}

#[derive(Deserialize)]
struct Width {
    col: u16,
    width: Option<u16>,
}

#[derive(Deserialize)]
struct Style {
    range: String,
    property: String,
    value: String,
}
/// Et nytt diagram (`range` og `kind` må være med), eller endringen av diagram `index`: bare
/// feltene som er med, endres, så to raske endringer ikke overskriver hverandre (D339).
#[derive(Default, Deserialize)]
#[serde(rename_all = "camelCase")]
struct ChartArgs {
    #[serde(default)]
    index: Option<usize>,
    #[serde(default)]
    range: Option<String>,
    #[serde(default)]
    kind: Option<String>,
    #[serde(default)]
    title: Option<String>,
    #[serde(default)]
    x: Option<String>,
    #[serde(default)]
    y: Option<String>,
    #[serde(default)]
    show_values: Option<bool>,
    #[serde(default)]
    frequency: Option<bool>,
    #[serde(default)]
    value_note: Option<String>,
}
#[derive(Deserialize)]
struct Figure {
    index: usize,
    relative: bool,
}

#[derive(Deserialize)]
struct SendChart {
    index: usize,
    relative: bool,
    settings: DocSettings,
}

#[derive(Deserialize)]
struct Bold {
    range: String,
    bold: bool,
}

#[derive(Deserialize)]
struct List {
    range: String,
    points: bool,
}

/// Er kommandoen en av modulens?
pub(crate) fn rpc(host: &mut Host, command: &str, args: Value) -> Result<Value, Message> {
    let s = &mut host.session;
    match command {
        "sheet_view" => {
            let a: Window = arguments(args)?;
            reply::<SheetView>(s.sheet_view(a.row, a.rows, a.col, a.cols))
        }
        "sheet_address" => {
            reply::<Option<SheetSelection>>(typed_selection(&arguments::<Typed>(args)?.text))
        }
        "sheet_cell" => reply(s.sheet_cell(&arguments::<Cell>(args)?.cell)?),
        "sheet_set" => {
            let a: Set = arguments(args)?;
            reply::<SheetReply>(outcome(s.sheet_set(&a.cell, &a.text)))
        }
        "sheet_clear" => {
            reply::<SheetReply>(outcome(s.sheet_clear(&arguments::<Range>(args)?.range)))
        }
        "sheet_use_points" => {
            reply::<SheetReply>(outcome(s.sheet_use_points(&arguments::<Range>(args)?.range)))
        }
        "sheet_comma_as_decimal" => {
            reply::<SheetReply>(outcome(host.reread_csv_with_decimal_comma()))
        }
        "sheet_copy" => {
            let a: Copy = arguments(args)?;
            reply::<String>(s.sheet_copy(&a.range, a.inputs)?)
        }
        "sheet_paste" => {
            let a: Set = arguments(args)?;
            reply::<SheetReply>(outcome(s.sheet_paste(&a.cell, &a.text)))
        }
        "sheet_copy_paste" => {
            let a: CopyPaste = arguments(args)?;
            reply::<SheetReply>(outcome(s.sheet_copy_paste(&a.source, &a.destination)))
        }
        "sheet_fill" => {
            let a: Fill = arguments(args)?;
            reply::<SheetReply>(outcome(s.sheet_fill(&a.source, a.down, a.count)))
        }
        "sheet_structure" => {
            let a: Structure = arguments(args)?;
            reply::<SheetReply>(outcome(s.sheet_structure(a.rows, a.delete, a.at, a.count)))
        }
        "sheet_column_width" => {
            let a: Width = arguments(args)?;
            reply::<SheetReply>(outcome(s.sheet_column_width(a.col, a.width)))
        }
        "sheet_style" => {
            let a: Style = arguments(args)?;
            reply::<SheetReply>(outcome(s.sheet_style(&a.range, &a.property, &a.value)))
        }
        "sheet_chart_gallery" => {
            reply::<ChartGallery>(s.sheet_chart_gallery(&arguments::<Range>(args)?.range))
        }
        "sheet_chart" => {
            let a: ChartArgs = arguments(args)?;
            reply::<SheetReply>(outcome(s.add_chart(a)))
        }
        "sheet_chart_figure" => {
            let a: Figure = arguments(args)?;
            reply::<ChartFigure>(s.sheet_chart_figure(a.index, a.relative))
        }
        "sheet_chart_to_graphics" => {
            let a: SendChart = arguments(args)?;
            reply::<SheetReply>(outcome(s.sheet_chart_to_graphics(a.index, a.relative, a.settings)))
        }
        "sheet_bold" => {
            let a: Bold = arguments(args)?;
            reply::<SheetReply>(outcome(s.sheet_bold(&a.range, a.bold)))
        }
        "sheet_make_list" => {
            let a: List = arguments(args)?;
            reply::<InputResult>(s.sheet_make_list(&a.range, a.points))
        }
        other => Err(msg!("rpc.unknownCommand", name = other)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn e44_editing_percent() {
        let mut s = crate::Session::new();
        s.sheet_paste("A1", "0.25\t=1/4").unwrap();
        s.sheet_style("A1:B1", "percent", "1").unwrap();
        let input = s.sheet_cell("A1").unwrap().input;
        assert_eq!(input, "25%");
        s.sheet_set("A1", &input).unwrap();
        assert_eq!(s.sheet_cell("A1").unwrap().text, "25%");
        assert_eq!(s.sheet_cell("B1").unwrap().input, "=1/4");
    }

    /// Desimalknappene og tusenskillet tar utgangspunkt i «Automatisk» og endrer bare cellene
    /// eleven har markert (D339).
    #[test]
    fn decimals_and_thousands_start_from_automatic() {
        let mut s = crate::Session::new();
        s.sheet_paste("A1", "=pi\t1234.5678\t2").unwrap();
        let cell = |s: &crate::Session, c: &str| {
            let d = s.sheet_cell(c).unwrap();
            (d.text, d.decimals, d.thousands)
        };
        assert_eq!(cell(&s, "A1"), ("3.142".into(), None, false));
        assert_eq!(cell(&s, "B1"), ("1234.568".into(), None, false));
        assert_eq!(cell(&s, "C1"), ("2".into(), None, false));
        // «Flere desimaler» fra 3 viste gir 4; «Færre» to ganger gir 2.
        s.sheet_style("A1", "decimals", "4").unwrap();
        assert_eq!(cell(&s, "A1"), ("3.1416".into(), Some(4), false));
        s.sheet_style("A1:C1", "decimals", "2").unwrap();
        assert_eq!(cell(&s, "A1"), ("3.14".into(), Some(2), false));
        assert_eq!(cell(&s, "C1"), ("2.00".into(), Some(2), false));
        s.sheet_style("B1", "thousands", "1").unwrap();
        assert_eq!(cell(&s, "B1"), ("1\u{202f}234.57".into(), Some(2), true));
        s.sheet_style("B1", "thousands", "0").unwrap();
        assert_eq!(cell(&s, "B1"), ("1234.57".into(), Some(2), false));
    }

    /// #67: en celle med «Automatisk» får skrivemåtene fra den lengste til den korteste, så
    /// visningen kan runde av før den bruker tierpotens (eierens valg 2026-12-23). `text` er som
    /// før; celler med eget format får ingen andre skrivemåter.
    #[test]
    fn automatic_cells_offer_shorter_texts_before_the_power_of_ten() {
        let mut s = crate::Session::new();
        s.sheet_paste("A1", "275431.6\n=A1+0.3\n58217.9\n7654321\n275432\n=5000/3\n-275431.6")
            .unwrap();
        let fits = |s: &crate::Session, c: &str| s.sheet_cell(c).unwrap().fits;
        assert_eq!(s.sheet_cell("A1").unwrap().text, "2.75·10^5");
        assert_eq!(fits(&s, "A1")[..3], ["275431.6", "275432", "2.75·10^5"]);
        assert_eq!(fits(&s, "A2")[..2], ["275431.9", "275432"]);
        assert_eq!(fits(&s, "A3")[..2], ["58217.9", "58218"]);
        assert_eq!(fits(&s, "A4")[..2], ["7654321", "7.65·10^6"]);
        assert_eq!(fits(&s, "A5")[..2], ["275432", "2.75·10^5"]);
        assert_eq!(fits(&s, "A6")[..3], ["1666.667", "1666.67", "1666.7"]);
        assert_eq!(fits(&s, "A7")[..2], ["-275431.6", "-275432"]);
        // Redigert til et kortere og et lengre tall, og tømt.
        s.sheet_set("A1", "12.5").unwrap();
        assert_eq!(fits(&s, "A1"), ["12.5", "13", "1.25·10^1", "1.3·10^1", "1·10^1"]);
        assert_eq!(fits(&s, "A2")[..2], ["12.8", "13"]);
        s.sheet_set("A1", "123456789.25").unwrap();
        assert_eq!(fits(&s, "A1")[..3], ["123456789.25", "123456789.3", "123456789"]);
        s.sheet_clear("A1").unwrap();
        assert!(fits(&s, "A1").is_empty());
        assert!(fits(&s, "A2")[..1] == ["0.3"]);
        // Valgte desimaler, prosent og tusenskille viser bare `text`.
        for (property, value) in [("decimals", "2"), ("percent", "1"), ("thousands", "1")] {
            s.sheet_set("B1", "275431.6").unwrap();
            s.sheet_style("B1", property, value).unwrap();
            assert!(fits(&s, "B1").is_empty(), "{property}");
            s.sheet_clear("B1").unwrap();
        }
        // Tekst og feil har ingen.
        s.sheet_set("C1", "tekst").unwrap();
        s.sheet_set("C2", "=1/0").unwrap();
        assert!(fits(&s, "C1").is_empty() && fits(&s, "C2").is_empty());
    }

    #[test]
    fn a_typed_address_keeps_its_ends() {
        let read = |text: &str| {
            typed_selection(text).map(|s| (s.active.col, s.active.row, s.end.col, s.end.row))
        };
        for (text, expected) in [
            ("B3", (1, 2, 1, 2)),
            (" aa10 ", (26, 9, 26, 9)),
            ("c4:$A$1", (2, 3, 0, 0)),
            ("A1 : zz9999", (0, 0, 701, 9998)),
        ] {
            assert_eq!(read(text), Some(expected), "{text}");
        }
        for text in ["", "A", "1", "A0", "A01", "A10000", "AAA1", "A1:B2:C3", "A1:", ":A1", "A 1"] {
            assert_eq!(read(text), None, "{text}");
        }
    }
}
