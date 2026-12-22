//! Statistikk for tall i regnearket, og tallparene «Regresjon …» sender til regresjonsflaten
//! (D348; regresjonen selv er i `panels/regression.rs`).

use crate::wire::{arguments, reply};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use setika_expr::Message;
use setika_expr::format::round_significant;
use setika_expr::msg;
use setika_geo::spreadsheet::CellRange;
use setika_num::{histogram_equal_width, mean, quartiles, stddev_population, stddev_sample, sum};

use crate::format::decimal_text;
use crate::panels::sheet::{numeric_rows, parse_range};
use crate::{ErrorDto, Host, Session};

/// Et nøkkeltall; grensesnittet oversetter `key`.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct StatRow {
    pub key: &'static str,
    pub value: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct BinDto {
    pub start: f64,
    pub end: f64,
    pub count: usize,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct OneVariable {
    pub rows: Vec<StatRow>,
    /// Minimum, nedre kvartil, median, øvre kvartil og maksimum.
    pub five: [f64; 5],
    pub bins: Vec<BinDto>,
    /// Tallene under diagrammene: venstre og høyre ende av aksen, og medianen.
    pub labels: PlotLabels,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct PlotLabels {
    pub low: String,
    pub high: String,
    pub median: String,
}

/// Gjeldende siffer i merkene på diagrammene.
const LABEL_DIGITS: u8 = 4;

/// Et merke på et diagram: kort, men aldri finere enn dokumentets avrunding.
fn mark(value: f64) -> String {
    decimal_text(round_significant(value, LABEL_DIGITS))
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "status", rename_all = "camelCase")]
pub enum StatsReply<T> {
    Ok { result: T },
    Error { error: ErrorDto },
}

impl<T> From<Result<T, ErrorDto>> for StatsReply<T> {
    fn from(r: Result<T, ErrorDto>) -> Self {
        match r {
            Ok(result) => StatsReply::Ok { result },
            Err(error) => StatsReply::Error { error },
        }
    }
}

fn two_columns(range: &str) -> Result<CellRange, ErrorDto> {
    let range = parse_range(range)?;
    if range.width() == 2 { Ok(range) } else { Err(ErrorDto::from(msg!("sheetTwoColumns"))) }
}

impl Session {
    /// Tallparene i to kolonner, x i den første og y i den andre. Rader uten tall i begge cellene
    /// hoppes over; uten et eneste par er det en feil. «Regresjon …» sender dem til
    /// regresjonsflaten som et øyeblikksbilde (D348).
    pub fn stats_pairs(&self, range: &str) -> Result<Vec<[f64; 2]>, ErrorDto> {
        let range = two_columns(range)?;
        let pairs: Vec<[f64; 2]> = numeric_rows(self.construction().sheet(), range)
            .iter()
            .map(|r| [r[0].1, r[1].1])
            .collect();
        if pairs.is_empty() { Err(msg!("sheetTwoColumns").into()) } else { Ok(pairs) }
    }

    /// Nøkkeltall og histogram for alle tallene i et område.
    pub fn stats_one(&self, range: &str) -> Result<OneVariable, ErrorDto> {
        let _format = self.format_scope();
        let data = self.construction().sheet().column_values(parse_range(range)?);
        let none = || ErrorDto::from(msg!("sheetNoNumbers"));
        let q = quartiles(&data).ok_or_else(none)?;
        let text = |v: Option<f64>| v.map_or_else(|| "?".to_owned(), decimal_text);
        let rows = [
            ("n", Some(data.len() as f64)),
            ("mean", mean(&data)),
            ("sum", Some(sum(&data))),
            ("stdSample", stddev_sample(&data)),
            ("stdPopulation", stddev_population(&data)),
            ("min", Some(q.min)),
            ("q1", Some(q.q1)),
            ("median", Some(q.median)),
            ("q3", Some(q.q3)),
            ("max", Some(q.max)),
        ]
        .into_iter()
        .map(|(key, v)| StatRow { key, value: text(v) })
        .collect();
        // Sturges' regel.
        let classes = ((data.len() as f64).log2().ceil() as usize + 1).clamp(1, 20);
        let bins: Vec<BinDto> = histogram_equal_width(&data, classes)
            .unwrap_or_default()
            .into_iter()
            .map(|b| BinDto { start: b.start, end: b.end, count: b.count })
            .collect();
        let labels = PlotLabels {
            low: mark(bins.first().map_or(q.min, |b| b.start)),
            high: mark(bins.last().map_or(q.max, |b| b.end)),
            median: mark(q.median),
        };
        Ok(OneVariable { rows, five: [q.min, q.q1, q.median, q.q3, q.max], bins, labels })
    }
}

#[derive(Deserialize)]
struct Range {
    range: String,
}

/// Er kommandoen en av modulens?
pub(crate) fn rpc(host: &mut Host, command: &str, args: Value) -> Result<Value, Message> {
    let s = &host.session;
    match command {
        "stats_one" => reply::<StatsReply<OneVariable>>(StatsReply::from(
            s.stats_one(&arguments::<Range>(args)?.range),
        )),
        "stats_pairs" => reply::<StatsReply<Vec<[f64; 2]>>>(StatsReply::from(
            s.stats_pairs(&arguments::<Range>(args)?.range),
        )),
        other => Err(msg!("rpc.unknownCommand", name = other)),
    }
}
