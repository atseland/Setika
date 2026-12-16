//! Cellene lest som tall: radene statistikken regner på, og listen en merking blir til.

use std::collections::BTreeMap;

use setika_expr::{Expr, msg};
use setika_geo::Construction;
use setika_geo::spreadsheet::{CellRange, CellRef, Sheet, Value as CellValue};

use super::used_part;
use crate::ErrorDto;

/// Flest elementer en liste laget fra en merking kan få.
const MAX_ELEMENTS: usize = 5_000;

/// Radene i `range` der alle kolonnene har et tall, med cellene.
pub(crate) fn numeric_rows(sheet: &Sheet, range: CellRange) -> Vec<Vec<(CellRef, f64)>> {
    let mut rows: BTreeMap<u16, Vec<(CellRef, f64)>> = BTreeMap::new();
    for c in used_part(sheet, range) {
        if let CellValue::Number(v) = sheet.value(c) {
            rows.entry(c.row()).or_default().push((c, *v));
        }
    }
    rows.into_values().filter(|r| r.len() == usize::from(range.width())).collect()
}

/// Navnet på `cell` i et uttrykk som skal følge cellen. Et objekt med samme navn går foran cellen
/// når uttrykket regnes, så da ville uttrykket vist objektet (E82).
pub(crate) fn cell_symbol(c: &Construction, cell: CellRef) -> Result<Expr, ErrorDto> {
    let name = cell.to_string();
    if c.find(&name).is_some() {
        return Err(msg!("sheet.cellNameTaken", cell = name).into());
    }
    Ok(Expr::symbol(name))
}

/// Listen `{A1, A2, …}` eller `{(A1, B1), …}`, så den følger cellene.
pub(crate) fn list_of_cells(
    c: &Construction,
    range: CellRange,
    points: bool,
) -> Result<Expr, ErrorDto> {
    let sheet = c.sheet();
    let symbol = |cell: CellRef| cell_symbol(c, cell);
    let items: Vec<Expr> = if points {
        if range.width() != 2 {
            return Err(ErrorDto::from(msg!("sheetPointColumns")));
        }
        numeric_rows(sheet, range)
            .iter()
            .map(|r| {
                r.iter().map(|(cell, _)| symbol(*cell)).collect::<Result<_, _>>().map(Expr::Tuple)
            })
            .collect::<Result<_, _>>()?
    } else {
        used_part(sheet, range)
            .into_iter()
            .filter(|cell| matches!(sheet.value(*cell), CellValue::Number(_)))
            .map(symbol)
            .collect::<Result<_, _>>()?
    };
    match items.len() {
        0 => Err(ErrorDto::from(msg!("sheetNoNumbers"))),
        n if n > MAX_ELEMENTS => Err(ErrorDto::from(msg!("sheetTooLarge"))),
        _ => Ok(Expr::List(items)),
    }
}
