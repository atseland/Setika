//! Regnearkutklippet. Når det kopieres, tas det et øyeblikksbilde av cellene her, og innliming av
//! den samme teksten bruker bildet. Det som limes inn, er dermed det som ble kopiert, uansett hva
//! som har skjedd med kilden eller dokumentet siden.

use crate::wire::{arguments, reply};
use serde::Deserialize;
use serde_json::Value;
use setika_expr::{Message, msg};
use setika_geo::spreadsheet::{CellRange, Clip};

use super::{TOO_LARGE, block, failed, parse_range};
use crate::{ErrorDto, Session, SheetReply, SurfaceKind};

/// Det som sist ble kopiert eller klippet ut i regnearket. Hører ikke til dokumentet, så det
/// overlever «Nytt».
#[derive(Debug, Default)]
pub(crate) struct Clipboard {
    copied: Option<Copied>,
    /// Utklippene som er tatt, så hvert får sitt nummer.
    cuts: u64,
}

#[derive(Debug, Clone)]
struct Copied {
    /// Teksten som ble lagt på utklippstavlen.
    text: String,
    clip: Clip,
    /// Klippet ut, fra hvilket ark ([`Session::sheet_id`]) og med hvilket nummer: cellene flyttes.
    cut: Option<(SheetId, u64)>,
}

/// Dokumentet og flaten arket hører til.
type SheetId = (u64, SurfaceKind);

impl Clipboard {
    /// Glem det som er kopiert.
    pub(crate) fn clear(&mut self) {
        self.copied = None;
    }

    /// Utklippet, når `text` er teksten det la på utklippstavlen.
    fn matching(&self, text: &str) -> Option<Copied> {
        self.copied.clone().filter(|c| normalized(&c.text) == normalized(text))
    }
}

/// Utklippstavlen kan bytte linjeskift og legge til ett på slutten.
fn normalized(text: &str) -> String {
    let text = text.replace("\r\n", "\n").replace('\r', "\n");
    text.strip_suffix('\n').unwrap_or(&text).to_owned()
}

impl Session {
    fn sheet_id(&self) -> SheetId {
        (self.document_generation, self.selected_surface())
    }

    /// Kopier (eller klipp ut, med `cut`) `range`. Svaret er teksten som hører på utklippstavlen:
    /// verdiene ved kopiering, råteksten ved utklipp. Cellene tømmes ikke her.
    pub fn sheet_clip(&mut self, range: &str, cut: bool) -> Result<String, ErrorDto> {
        let text = self.sheet_copy(range, cut)?;
        let source = block(parse_range(range)?)?;
        let clip = self.construction().sheet().clip(source);
        self.clipboard.cuts += u64::from(cut);
        let cut = cut.then(|| (self.sheet_id(), self.clipboard.cuts));
        self.clipboard.copied = Some(Copied { text: text.clone(), clip, cut });
        Ok(text)
    }

    /// Lim inn utklippstavlens `text` i `destination`. Er det vårt eget utklipp, limes cellene
    /// inn slik de var. I kopierte formler flyttes de relative referansene. Utklipte celler flyttes:
    /// alt som viser til dem, følger med ([`setika_geo::Construction::move_cells`]). Annen tekst
    /// limes inn som tabulatorskilte felt fra øverste venstre celle.
    pub fn sheet_paste_clip(&mut self, destination: &str, text: &str) -> Result<(), ErrorDto> {
        let destination: CellRange = block(parse_range(destination)?)?;
        let Some(own) = self.clipboard.matching(text) else {
            return self.sheet_paste(&destination.start().to_string(), text);
        };
        if let Some((sheet, number)) = own.cut {
            let here = (sheet == self.sheet_id()).then_some(number);
            return self
                .with_moved_cells(|c| c.move_cells(&own.clip, destination.start(), here))
                .map_err(|e| failed(&e));
        }
        self.change_sheet(|sheet, env| {
            sheet.paste_clip(&own.clip, destination, env).map(drop).map_err(|_| TOO_LARGE)
        })
    }
}

#[derive(Deserialize)]
struct Copy {
    range: String,
    cut: bool,
}

#[derive(Deserialize)]
struct Paste {
    destination: String,
    text: String,
}

pub(crate) fn rpc(s: &mut Session, command: &str, args: Value) -> Result<Value, Message> {
    match command {
        "sheet_clip" => {
            let a: Copy = arguments(args)?;
            reply::<String>(s.sheet_clip(&a.range, a.cut)?)
        }
        "sheet_paste_clip" => {
            let a: Paste = arguments(args)?;
            reply::<SheetReply>(SheetReply {
                error: s.sheet_paste_clip(&a.destination, &a.text).err(),
            })
        }
        other => Err(msg!("rpc.unknownCommand", name = other)),
    }
}
