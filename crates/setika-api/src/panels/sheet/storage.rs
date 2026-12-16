//! Regnearket i dokumentet.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use setika_doc::Task;
use setika_expr::{Message, msg};
use setika_geo::spreadsheet::{CellFormat, CellRef, column_index, column_name};
use setika_geo::{Construction, SheetCell};

use crate::errors::Reason;

/// Formatering og kolonnebredder, slik de lagres ved siden av celleteksten.
#[derive(Debug, Default, Serialize, Deserialize)]
#[serde(default)]
struct Layout {
    extras: setika_geo::SheetExtras,
    formats: BTreeMap<String, CellFormat>,
    widths: BTreeMap<String, u16>,
}

pub(crate) fn write(c: &Construction, document: &mut Task) -> Result<(), Message> {
    document.spreadsheet.clear();
    let mut layout = Layout { extras: c.sheet_extras().clone(), ..Default::default() };
    for SheetCell { cell, input, format } in c.export_sheet() {
        if !format.is_default() {
            layout.formats.insert(cell.to_string(), format);
        }
        if !input.is_empty() {
            document.spreadsheet.insert(cell.to_string(), input);
        }
    }
    for (col, width) in c.column_widths() {
        layout.widths.insert(column_name(*col), *width);
    }
    document.spreadsheet_layout = match layout.extras == Default::default()
        && layout.formats.is_empty()
        && layout.widths.is_empty()
    {
        true => None,
        false => Some(serde_json::to_value(layout).map_err(Reason::reason)?),
    };
    Ok(())
}

pub(crate) fn read(document: &Task, c: &mut Construction) -> Result<(), Message> {
    let layout: Layout = match &document.spreadsheet_layout {
        Some(v) => serde_json::from_value(v.clone())
            .map_err(|e| msg!("file.sheetLayout", reason = e.to_string()))?,
        None => Layout::default(),
    };
    if layout.extras.charts.len() > 50
        || layout.extras.charts.iter().any(|c| {
            c.first.row() > c.last.row()
                || c.first.col() > c.last.col()
                || !super::SHEET_CHART_TYPES.contains(&c.kind.as_str())
                || !super::charts::texts_fit(c)
        })
    {
        return Err(msg!("sheetRange"));
    }
    if layout
        .extras
        .markers
        .iter()
        .any(|(r, l)| *r >= setika_geo::spreadsheet::MAX_ROWS || !setika_doc::is_subtask_letter(l))
    {
        return Err(msg!("sheetRange"));
    }
    c.set_sheet_extras(layout.extras).map_err(|e| e.message())?;
    if document.spreadsheet.is_empty() && layout.formats.is_empty() && layout.widths.is_empty() {
        c.clear_history();
        return Ok(());
    }
    let address = |text: &str| {
        text.parse::<CellRef>().map_err(|e| msg!("file.sheetAddress", reason = e.message()))
    };
    let mut cells: BTreeMap<CellRef, (String, CellFormat)> = BTreeMap::new();
    for (name, input) in &document.spreadsheet {
        cells.entry(address(name)?).or_default().0 = input.clone();
    }
    for (name, format) in &layout.formats {
        cells.entry(address(name)?).or_default().1 = *format;
    }
    let cells = cells
        .into_iter()
        .map(|(cell, (input, format))| SheetCell { cell, input, format })
        .collect();
    let widths =
        layout.widths.iter().filter_map(|(name, w)| Some((column_index(name)?, *w))).collect();
    c.import_sheet(cells, widths).map_err(|e| msg!("file.sheetRead", reason = e.message()))
}

#[test]
fn e44_marker_only_load_has_no_undo() {
    let mut c = Construction::new();
    let mut extras = c.sheet_extras().clone();
    extras.markers.insert(3, "a".into());
    c.set_sheet_extras(extras).unwrap();
    let mut task = Task::default();
    write(&c, &mut task).unwrap();
    let mut loaded = Construction::new();
    read(&task, &mut loaded).unwrap();
    assert_eq!(loaded.sheet_extras(), c.sheet_extras());
    assert!(!loaded.can_undo());
}
