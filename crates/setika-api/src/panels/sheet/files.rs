//! CSV- og Excel-filer inn og ut av regnearket.

use std::path::{Path, PathBuf};
use std::sync::Mutex;

use serde::Serialize;
use serde_json::Value;
use setika_expr::{Message, msg};

use super::Cell;
use crate::rpc::{FileChooser, lock};
use crate::storage::deep;
use crate::storage::files::Done;
use crate::storage::files::done;
use crate::wire::arguments;
use crate::{ErrorDto, Host};

/// Svaret på import eller eksport av et regneark.
#[derive(Debug, Clone, Serialize)]
pub struct CsvImport {
    /// `false` når brukeren avbrøt filvelgeren.
    pub done: bool,
    /// Det brukeren bør få vite om innholdet i filen.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub notice: Option<ErrorDto>,
}

/// Største CSV-fil som leses.
const MAX_CSV_BYTES: u64 = 4 * 1024 * 1024;
// Webappen leser høyst `MAX_FILE_BYTES` + 1 byte av en valgt fil (`ui/src/web/files.ts`).
const _: () = assert!(MAX_CSV_BYTES <= setika_doc::MAX_FILE_BYTES);
const _: () = assert!(setika_doc::MAX_TOOL_BYTES <= setika_doc::MAX_FILE_BYTES);
const _: () = assert!(setika_doc::MAX_PYTHON_FILE_BYTES <= setika_doc::MAX_FILE_BYTES);

impl Host {
    /// Les CSV-tekst inn i dokumentet `document`. Svaret har med det brukeren bør få vite om
    /// innholdet som ble lest inn.
    pub(crate) fn import_csv(
        &mut self,
        at: &str,
        text: &str,
        document: u64,
    ) -> Result<Option<ErrorDto>, Message> {
        self.require_reading()?;
        self.same_document(document)?;
        self.comma_csv = None;
        // Regnearket hører til planet, også når 3D er valgt.
        let notice = deep::run(&mut self.session, |session| {
            match session.on_plane(|plane| plane.sheet_import_csv(at, text)) {
                Ok(()) => Ok::<_, Message>(None),
                Err(notice)
                    if matches!(
                        notice.code.as_str(),
                        "sheet.numbersAsText" | "sheet.csvCommaColumns"
                    ) =>
                {
                    Ok(Some(notice))
                }
                Err(error) => Err(error.into()),
            }
        })??;
        if notice.as_ref().is_some_and(|n| n.code == "sheet.csvCommaColumns") {
            self.comma_csv = Some((document, at.to_owned(), text.to_owned()));
        }
        Ok(notice)
    }

    /// Knappen i meldingen `sheet.csvCommaColumns`: les den siste CSV-en på nytt som én kolonne
    /// med desimalkomma (R7).
    pub(crate) fn reread_csv_with_decimal_comma(&mut self) -> Result<(), ErrorDto> {
        let document = self.document();
        let Some((_, at, text)) = self.comma_csv.take().filter(|(d, ..)| *d == document) else {
            return Err(msg!("sheet.csvGone").into());
        };
        deep::run(&mut self.session, |session| {
            session.on_plane(|plane| plane.sheet_import_csv_decimal_comma(&at, &text))
        })?
    }
}

/// Tegnene til byte 0x80–0x9F i Windows-1252, som norsk Excel skriver for «CSV (semikolondelt)».
/// De fem udefinerte byteverdiene (0x81, 0x8D, 0x8F, 0x90 og 0x9D) gir det samme kontrolltegnet som
/// Latin-1. Resten av byteverdiene (0xA0–0xFF, med æ, ø og å) er like i Latin-1 og Windows-1252.
const WINDOWS_1252_80_9F: [char; 32] = [
    '€', '\u{81}', '‚', 'ƒ', '„', '…', '†', '‡', 'ˆ', '‰', 'Š', '‹', 'Œ', '\u{8D}', 'Ž', '\u{8F}',
    '\u{90}', '‘', '’', '“', '”', '•', '–', '—', '˜', '™', 'š', '›', 'œ', '\u{9D}', 'ž', 'Ÿ',
];

fn windows_1252(bytes: Vec<u8>) -> String {
    bytes
        .into_iter()
        .map(|byte| match byte {
            0x80..=0x9F => WINDOWS_1252_80_9F[usize::from(byte - 0x80)],
            _ => char::from(byte),
        })
        .collect()
}

/// UTF-16 med merke (`FF FE` eller `FE FF`), som Excel skriver for «Unicode-tekst». Tegn som ikke
/// er gyldig UTF-16, blir �.
fn utf16(bytes: &[u8]) -> Option<String> {
    let unit: fn([u8; 2]) -> u16 = match bytes.get(..2)? {
        [0xFF, 0xFE] => u16::from_le_bytes,
        [0xFE, 0xFF] => u16::from_be_bytes,
        _ => return None,
    };
    let units = bytes[2..].chunks(2).map(|pair| match *pair {
        [a, b] => unit([a, b]),
        _ => 0xFFFD,
    });
    Some(char::decode_utf16(units).map(|c| c.unwrap_or(char::REPLACEMENT_CHARACTER)).collect())
}

/// Tekst fra en CSV-fil. UTF-16 med merke leses som det; andre filer som ikke er UTF-8, leses som
/// Windows-1252, som norsk Excel på Windows skriver (og som Latin-1 for de fleste tegn).
fn read_csv(path: &Path) -> Result<String, Message> {
    let bytes = setika_doc::read_up_to(path, MAX_CSV_BYTES).map_err(|e| {
        msg!("file.csvRead", path = path.display().to_string(), reason = e.to_string())
    })?;
    if bytes.len() as u64 > MAX_CSV_BYTES {
        return Err(msg!("sheet.csvTooLarge"));
    }
    if let Some(text) = utf16(&bytes) {
        return Ok(text);
    }
    Ok(String::from_utf8(bytes).unwrap_or_else(|e| windows_1252(e.into_bytes())))
}

pub(crate) fn import_file(
    host: &Mutex<Host>,
    _: &str,
    args: Value,
    chooser: &dyn FileChooser,
) -> Result<CsvImport, Message> {
    let a: Cell = arguments(args)?;
    let document = lock(host).document();
    let Some(path) = chooser.open_csv_path() else {
        return Ok(CsvImport { done: false, notice: None });
    };
    if path.extension().is_some_and(|ext| ext.eq_ignore_ascii_case("xlsx")) {
        let bytes = setika_doc::read_up_to(&path, setika_doc::MAX_FILE_BYTES)
            .map_err(|_| msg!("sheet.xlsxRead"))?;
        if bytes.len() as u64 > setika_doc::MAX_FILE_BYTES {
            return Err(msg!("sheet.xlsxTooLarge"));
        }
        let mut host = lock(host);
        host.require_reading()?;
        host.same_document(document)?;
        let notice = deep::run(&mut host.session, |s| {
            s.on_plane(|p| super::xlsx::import(p, bytes, &a.cell))
        })??;
        return Ok(CsvImport { done: true, notice });
    }
    let text = read_csv(&path)?;
    let notice = lock(host).import_csv(&a.cell, &text, document)?;
    Ok(CsvImport { done: true, notice })
}

/// Filen regnearket skal skrives til, med navnet på dokumentet og `extension`, og dokumentet
/// den gjelder. `None` når brukeren avbrøt filvelgeren.
fn export_path(
    host: &Mutex<Host>,
    extension: &str,
    chooser: &dyn FileChooser,
) -> Option<(PathBuf, u64)> {
    let (suggested, document) = {
        let host = lock(host);
        let name = host.document_state().name;
        let name = name.unwrap_or_else(|| host.untitled());
        (format!("{name}.{extension}"), host.document())
    };
    chooser.save_csv_path(&suggested).map(|path| (path, document))
}

pub(crate) fn export_xlsx(
    host: &Mutex<Host>,
    _: &str,
    _: Value,
    chooser: &dyn FileChooser,
) -> Result<CsvImport, Message> {
    let Some((path, document)) = export_path(host, "xlsx", chooser) else {
        return Ok(CsvImport { done: false, notice: None });
    };
    let (bytes, notice) = {
        let host = lock(host);
        host.same_document(document)?;
        // Tallene diagrammene regner ut (tetthet, prosent), skrives som på skjermen.
        let _format = host.session.format_scope();
        super::xlsx::export(host.session.construction_of(crate::SurfaceKind::Plane))
            .map_err(|_| msg!("sheet.xlsxWrite"))?
    };
    crate::storage::appdata::write(&path, &bytes)?;
    Ok(CsvImport { done: true, notice })
}

pub(crate) fn export_csv(
    host: &Mutex<Host>,
    _: &str,
    _: Value,
    chooser: &dyn FileChooser,
) -> Result<Done, Message> {
    let Some((path, document)) = export_path(host, "csv", chooser) else {
        return done(false);
    };
    // Merket først i filen gjør at regneark leser den som UTF-8.
    let text = {
        let mut host = lock(host);
        host.same_document(document)?;
        format!("\u{feff}{}", host.session.on_plane(|plane| plane.sheet_csv()))
    };
    crate::storage::appdata::write(&path, text.as_bytes())?;
    done(true)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// R7: knappen i meldingen om delte tall leser filen på nytt med komma som desimaltegn, i
    /// cellene den første innlesingen brukte, og tømmer kolonnen til høyre.
    #[test]
    fn the_split_notice_can_read_the_comma_as_a_decimal_separator() {
        let mut host = Host::new(None);
        let document = host.document();
        let notice = host.import_csv("B2", "5,5\r\n6,05\r\n", document).unwrap();
        assert_eq!(notice.map(|n| n.code), Some("sheet.csvCommaColumns".to_owned()));
        host.reread_csv_with_decimal_comma().unwrap();
        let cell = |h: &Host, c: &str| h.session.sheet_cell(c).unwrap();
        let inputs = |h: &Host, a: &str, b: &str| (cell(h, a).input, cell(h, b).input);
        assert_eq!(inputs(&host, "B2", "B3"), ("5.5".to_owned(), "6.05".to_owned()));
        assert_eq!(cell(&host, "B3").kind, crate::CellKind::Number);
        assert_eq!(inputs(&host, "C2", "C3"), (String::new(), String::new()));
        // Ett angresteg tilbake gir de to kolonnene igjen.
        host.session.undo();
        assert_eq!(inputs(&host, "B3", "C3"), ("6".to_owned(), "05".to_owned()));
        // Knappen gjelder bare den siste filen som ble delt.
        let again = host.reread_csv_with_decimal_comma().unwrap_err();
        assert_eq!(again.code, "sheet.csvGone");
        host.import_csv("E1", "x,y\n1,2\n", document).unwrap();
        assert!(host.reread_csv_with_decimal_comma().is_err());
    }

    // L5-C-6: «€», «–» og typografiske anførselstegn fra norsk Excel, og æøå som før.
    #[test]
    fn a_csv_that_is_not_utf8_is_read_as_windows_1252() {
        let path = std::env::temp_dir().join(format!("setika-csv-{}.csv", std::process::id()));
        std::fs::write(&path, b"pris;\x80 5 \x96 \x93x\x94;\xe6\xf8\xe5 \xc6\xd8\xc5\r\n").unwrap();
        let text = read_csv(&path).unwrap();
        std::fs::remove_file(path).unwrap();
        assert_eq!(text, "pris;€ 5 – “x”;æøå ÆØÅ\r\n");
    }

    // R2-WEB L5-C-5: Excel «Unicode-tekst» er UTF-16LE med merke og tabulator mellom feltene. Den
    // ble lest som Windows-1252, med et NUL-tegn etter hvert tegn.
    #[test]
    fn a_csv_in_utf16_with_a_byte_order_mark_is_read_as_utf16() {
        let text = "x\ty\r\næ\t2,5\r\n";
        let le: Vec<u8> = [0xFF, 0xFE]
            .into_iter()
            .chain(text.encode_utf16().flat_map(u16::to_le_bytes))
            .collect();
        let be: Vec<u8> = [0xFE, 0xFF]
            .into_iter()
            .chain(text.encode_utf16().flat_map(u16::to_be_bytes))
            .collect();
        for (name, bytes) in [("le", le), ("be", be)] {
            let path =
                std::env::temp_dir().join(format!("setika-csv16{name}-{}.csv", std::process::id()));
            std::fs::write(&path, bytes).unwrap();
            let read = read_csv(&path).unwrap();
            std::fs::remove_file(path).unwrap();
            assert_eq!(read, text, "{name}");
        }
    }

    #[test]
    fn the_five_undefined_bytes_stay_control_characters() {
        let text = windows_1252(vec![0x81, 0x8D, 0x8F, 0x90, 0x9D]);
        assert_eq!(text, "\u{81}\u{8D}\u{8F}\u{90}\u{9D}");
    }
}
