//! Celleoperasjonene: vise, skrive, tømme, flytte og lime inn.

use setika_expr::{Param, msg};
use setika_geo::GeoError;
use setika_geo::spreadsheet::{
    CellError, CellFormat, CellRange, CellRef, CsvOptions, MAX_COLS, MAX_ROWS, Sheet,
    Value as CellValue, WrittenNumber, csv_numbers_as_text, numbers_as_text, pasted,
};

use super::{
    CellDto, MAX_BLOCK, SheetView, TOO_LARGE, block, cell_dto, failed, list_of_cells, parse_range,
    used_part,
};
use crate::{ErrorDto, InputResult, Session};

impl Session {
    pub fn sheet_view(&self, row: u16, rows: u16, col: u16, cols: u16) -> SheetView {
        let _format = self.format_scope();
        let c = self.construction();
        let sheet = c.sheet();
        let corner =
            |col: u16, row: u16| CellRef::new(col.min(MAX_COLS - 1), row.min(MAX_ROWS - 1));
        let window = corner(col, row).zip(corner(
            col.saturating_add(cols.clamp(1, 100) - 1),
            row.saturating_add(rows.clamp(1, 500) - 1),
        ));
        let mut cells = window
            .map(|(a, b)| -> Vec<CellDto> {
                CellRange::new(a, b)
                    .cells()
                    .filter(|c| !sheet.input(*c).is_empty() || !sheet.format(*c).is_default())
                    .map(|c| cell_dto(sheet, c))
                    .collect()
            })
            .unwrap_or_default();
        self.explain_cas_names(&mut cells);
        let used = sheet.used_range();
        SheetView {
            markers: c.sheet_extras().markers.iter().map(|(r, l)| (*r, l.clone())).collect(),
            next: self.subtasks().next,
            charts: super::charts::views(c),
            cells,
            used_rows: used.map_or(0, |r| r.end().row() + 1),
            used_cols: used.map_or(0, |r| r.end().col() + 1),
            widths: c.column_widths().iter().map(|(k, v)| (*k, *v)).collect(),
        }
    }

    pub fn sheet_cell(&self, cell: &str) -> Result<CellDto, ErrorDto> {
        let _format = self.format_scope();
        let range = parse_range(cell)?;
        let mut cell = cell_dto(self.construction().sheet(), range.start());
        self.explain_cas_names(std::slice::from_mut(&mut cell));
        Ok(cell)
    }

    /// Et tall som bare finnes i CAS (`k := 100`), er ukjent i regnearket (D116, D400). Cellen sier
    /// det, ikke bare at navnet er ukjent.
    fn explain_cas_names(&self, cells: &mut [CellDto]) {
        let mut defined: Option<Vec<String>> = None;
        for error in cells.iter_mut().filter_map(|c| c.error.as_mut()) {
            let Some(Param::Text(name)) = matches!(&*error.code, "unknownName" | "parse.product")
                .then(|| error.params.get("name"))
                .flatten()
            else {
                continue;
            };
            let defined = defined.get_or_insert_with(|| {
                self.shared_cas_rows().iter().filter_map(|r| r.defines.clone()).collect()
            });
            if defined.contains(name) {
                *error = msg!("cell.casName", name = name.clone()).into();
            }
        }
    }

    pub(crate) fn change_sheet(
        &mut self,
        f: impl FnOnce(&mut Sheet, &dyn setika_expr::Env) -> Result<(), GeoError>,
    ) -> Result<(), ErrorDto> {
        self.construction_mut().edit_sheet(f).map_err(|e| failed(&e))
    }

    /// Skriv råteksten i en celle. Et tall med komma som desimaltegn avvises; en formel med et
    /// slikt tall settes inn, og svaret forklarer hva som er galt. Andre tall arket ikke leser
    /// (`5 000 kr`), settes inn som tekst, og svaret sier det.
    pub fn sheet_set(&mut self, cell: &str, text: &str) -> Result<(), ErrorDto> {
        let at = parse_range(cell)?.start();
        if let Some(number) = decimal_comma(text) {
            return Err(msg!("decimalComma", name = number).into());
        }
        self.change_sheet(|sheet, env| {
            sheet.set(at, text, env);
            Ok(())
        })?;
        match self.construction().sheet().value(at) {
            CellValue::Error(CellError::Syntax(message))
                if message.decimal_comma().is_some() || message.is("cell.interval") =>
            {
                Err(message.clone().into())
            }
            _ => kept_as_text(numbers_as_text([text])),
        }
    }

    pub fn sheet_clear(&mut self, range: &str) -> Result<(), ErrorDto> {
        let range = parse_range(range)?;
        self.change_sheet(|sheet, env| {
            sheet.clear(range, env);
            Ok(())
        })
    }

    /// Området som tabulatorskilt tekst, med råtekst (`inputs`) eller verdiene slik de vises.
    pub fn sheet_copy(&self, range: &str, inputs: bool) -> Result<String, ErrorDto> {
        let range = block(parse_range(range)?)?;
        let sheet = self.construction().sheet();
        let width = usize::from(range.width());
        let fields: Vec<String> = range
            .cells()
            .map(|c| {
                let text = if inputs { sheet.input(c).to_owned() } else { sheet.exchange_text(c) };
                text.replace(['\t', '\n', '\r'], " ")
            })
            .collect();
        Ok(fields.chunks(width).map(|r| r.join("\t")).collect::<Vec<_>>().join("\n"))
    }

    /// Lim inn tabulatorskilt tekst med øverste venstre felt i `at`. Tall arket ikke leser
    /// (`1 234,50`), settes inn som tekst; da er innholdet limt inn, og feilen
    /// `sheet.numbersAsText` sier hvor mange.
    pub fn sheet_paste(&mut self, at: &str, text: &str) -> Result<(), ErrorDto> {
        let at = parse_range(at)?.start();
        let text = text.replace("\r\n", "\n").replace('\r', "\n");
        let text = text.strip_suffix('\n').unwrap_or(&text);
        let mut writes = Vec::new();
        for (r, line) in text.split('\n').enumerate() {
            for (c, field) in line.split('\t').enumerate() {
                let offset = i32::try_from(c).ok().zip(i32::try_from(r).ok());
                let cell = offset
                    .and_then(|(c, r)| at.offset(c, r))
                    .filter(|_| writes.len() < MAX_BLOCK)
                    .ok_or_else(|| failed(&TOO_LARGE))?;
                writes.push((cell, pasted(field)));
            }
        }
        self.change_sheet(|sheet, env| {
            sheet.set_many(writes, env);
            Ok(())
        })?;
        kept_as_text(numbers_as_text(text.split(['\n', '\t'])))
    }

    /// Gjør tallene i området som står som tekst (`1 234,50`), om til tall med punktum.
    pub fn sheet_use_points(&mut self, range: &str) -> Result<(), ErrorDto> {
        let range = parse_range(range)?;
        let sheet = self.construction().sheet();
        let writes: Vec<(CellRef, String)> = used_part(sheet, range)
            .into_iter()
            .filter_map(|c| Some((c, number_in_text(sheet.input(c))?)))
            .collect();
        if writes.is_empty() {
            return Ok(());
        }
        self.change_sheet(|sheet, env| {
            sheet.set_many(writes, env);
            Ok(())
        })
    }

    /// Lim inn et område fra arket selv; relative referanser flyttes med.
    pub fn sheet_copy_paste(&mut self, source: &str, destination: &str) -> Result<(), ErrorDto> {
        let source = block(parse_range(source)?)?;
        let destination = block(parse_range(destination)?)?;
        self.change_sheet(|sheet, env| {
            sheet.copy_paste(source, destination, env).map(drop).map_err(|_| TOO_LARGE)
        })
    }

    /// Fyll `count` rader nedover (`down`) eller kolonner mot høyre fra `source`.
    pub fn sheet_fill(&mut self, source: &str, down: bool, count: u16) -> Result<(), ErrorDto> {
        let source = block(parse_range(source)?)?;
        let lanes = usize::from(if down { source.width() } else { source.height() });
        if lanes * usize::from(count) > MAX_BLOCK {
            return Err(failed(&TOO_LARGE));
        }
        self.change_sheet(|sheet, env| {
            let filled = if down {
                sheet.fill_down(source, count, env)
            } else {
                sheet.fill_right(source, count, env)
            };
            filled.map(drop).map_err(|_| TOO_LARGE)
        })
    }

    /// Sett inn eller slett rader (`rows`) eller kolonner. Alt som viser til cellene, følger med.
    pub fn sheet_structure(
        &mut self,
        rows: bool,
        delete: bool,
        at: u16,
        count: u16,
    ) -> Result<(), ErrorDto> {
        self.with_moved_cells(|c| c.shift_sheet(rows, delete, at, count).map(Some))
            .map_err(|e| failed(&e))?;
        // Adressene i det som er kopiert gjelder ikke lenger.
        self.clipboard.clear();
        Ok(())
    }

    pub fn sheet_column_width(&mut self, col: u16, width: Option<u16>) -> Result<(), ErrorDto> {
        if col >= MAX_COLS {
            return Err(ErrorDto::from(msg!("sheetRange")));
        }
        self.construction_mut().set_column_width(col, width).map_err(|e| failed(&e))
    }

    pub fn sheet_bold(&mut self, range: &str, bold: bool) -> Result<(), ErrorDto> {
        let range = block(parse_range(range)?)?;
        self.change_sheet(|sheet, _| {
            sheet.update_format(range, |f: &mut CellFormat| f.bold = bold);
            Ok(())
        })
    }

    /// Lag en liste (eller en liste med punkter) som følger cellene i området.
    pub fn sheet_make_list(&mut self, range: &str, points: bool) -> InputResult {
        let list = parse_range(range).and_then(|r| list_of_cells(self.construction(), r, points));
        let result =
            list.and_then(|expr| self.construction_mut().input(expr).map_err(|e| failed(&e)));
        match result.map(|ids| ids.first().and_then(|id| self.object(id.0))) {
            Ok(Some(object)) => InputResult::Ok { object: Box::new(object) },
            other => {
                let e = other.err().unwrap_or_else(|| failed(&TOO_LARGE));
                InputResult::Error { error: e, start: 0, end: 0 }
            }
        }
    }

    /// Les CSV inn med øverste venstre felt i `at`.
    pub fn sheet_import_csv(&mut self, at: &str, text: &str) -> Result<(), ErrorDto> {
        let at_cell = parse_range(at)?.start();
        let text = text.strip_prefix('\u{feff}').unwrap_or(text);
        if single_column(text) {
            return self.sheet_paste(at, text);
        }
        self.change_sheet(|sheet, env| {
            sheet
                .import_csv(text, at_cell, env)
                .map(drop)
                .map_err(|_| GeoError::InvalidDefinition(msg!("sheet.csvUnreadable")))
        })?;
        kept_as_text(csv_numbers_as_text(text))?;
        if comma_split(text) {
            return Err(msg!("sheet.csvCommaColumns").into());
        }
        Ok(())
    }

    /// Les en CSV med ett komma på hver linje som én kolonne med desimalkomma, der den ble lest
    /// som to kolonner (`sheet.csvCommaColumns`). Kolonnen til høyre, som den første innlesingen
    /// fylte, tømmes i samme angresteg (R7).
    pub fn sheet_import_csv_decimal_comma(&mut self, at: &str, text: &str) -> Result<(), ErrorDto> {
        let at = parse_range(at)?.start();
        let text = text.strip_prefix('\u{feff}').unwrap_or(text);
        if !comma_split(text) {
            return Err(msg!("sheet.csvUnreadable").into());
        }
        let lines: Vec<String> =
            text.lines().map(|l| decimal_comma(l).unwrap_or_default()).collect();
        let right: Vec<(CellRef, String)> = (0..lines.len())
            .filter_map(|r| at.offset(1, i32::try_from(r).ok()?))
            .map(|cell| (cell, String::new()))
            .collect();
        self.change_sheet(|sheet, env| {
            sheet.set_many(right, env);
            sheet
                .import_csv(&lines.join("\n"), at, env)
                .map(drop)
                .map_err(|_| GeoError::InvalidDefinition(msg!("sheet.csvUnreadable")))
        })
    }

    /// Regnearket som CSV med komma som skilletegn og punktum som desimaltegn. Er hver linje to
    /// tall (`5,5`), settes hvert felt i anførselstegn: ellers kan filen ikke skilles fra én
    /// kolonne med desimalkomma, og innlesingen ville si at tallene er delt (E38 punkt 15).
    pub fn sheet_csv(&self) -> String {
        let text = self.construction().sheet().export_csv(CsvOptions::default());
        if !comma_split(&text) {
            return text;
        }
        text.lines()
            .filter(|l| !l.trim().is_empty())
            .map(|l| format!("\"{}\"\r\n", l.replace(',', "\",\"")))
            .collect()
    }
}

/// En kolonne med desimalkomma har ikke noe skilletegn, så komma skal ikke dele den.
fn single_column(text: &str) -> bool {
    let lines = || text.lines().filter(|l| !l.trim().is_empty());
    !text.contains([';', '\t', '"'])
        && lines().any(|l| !l.contains(','))
        && lines().all(|l| l.matches(',').count() <= 1)
        && lines().any(|l| decimal_comma(l).is_some())
}

/// Har hver linje ett komma mellom to tall (`5,5`)? Da kan filen være én kolonne med
/// desimalkomma like gjerne som to kolonner med heltall. Den leses som to kolonner, og brukeren
/// får vite det (L4-C-8).
fn comma_split(text: &str) -> bool {
    let mut lines = text.lines().filter(|l| !l.trim().is_empty()).peekable();
    !text.contains([';', '\t', '"'])
        && lines.peek().is_some()
        && lines.all(|l| decimal_comma(l).is_some())
}

/// Tallet med punktum, når teksten er ett tall med komma som desimaltegn.
fn decimal_comma(text: &str) -> Option<String> {
    match WrittenNumber::read(text) {
        Some(WrittenNumber::DecimalComma(number)) => Some(number),
        _ => None,
    }
}

/// Tallet med punktum, når celleteksten er et tall arket ikke leser.
fn number_in_text(input: &str) -> Option<String> {
    WrittenNumber::read(input.strip_prefix('\'').unwrap_or(input))?.corrected()
}

/// Si fra når `count` innlagte celler med tall står som tekst.
fn kept_as_text(count: usize) -> Result<(), ErrorDto> {
    if count == 0 {
        return Ok(());
    }
    Err(msg!("sheet.numbersAsText", count = count).into())
}

#[cfg(test)]
mod tests {
    use crate::Session;

    /// E44 (4): `25,5%` limt inn eller skrevet gir varselet om desimalkomma, ikke stille tekst.
    #[test]
    fn a_percent_with_a_decimal_comma_gets_the_warning() {
        let mut session = Session::new();
        let pasted = session.sheet_paste("A1", "25,5%\t3").unwrap_err();
        assert_eq!(pasted.code, "sheet.numbersAsText");
        let typed = session.sheet_set("A2", "25,5%").unwrap_err();
        assert_eq!(typed.code, "decimalComma");
    }
}
