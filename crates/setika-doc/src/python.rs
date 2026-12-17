//! Python-programmet i en oppgave.
//!
//! Hver oppgave har ett program uten deloppgave (nøkkelen `""`) og høyst ett per deloppgave
//! (bokstaven, `"b"`). I `document.json` står programmet og utskriften fra siste kjøring; selve
//! teksten ligger i arkivet som en egen oppføring, `python/<nr>/main.py` for programmet uten
//! deloppgave og `python/<nr>/<bokstav>/main.py` for de andre (oppgavens plass, fra 1), så eleven
//! kan pakke ut filene og finne programmene som vanlige filer. Bildene fra siste kjøring (figurer
//! og turtle-tegningen) ligger på samme måte i arkivet, `python/<nr>[/<bokstav>]/figur-<i>.png`
//! (i fra 1, i den rekkefølgen de ble laget); `document.json` har bare størrelsen og alt-teksten.

use std::sync::Arc;

use serde::{Deserialize, Serialize};

use crate::model::UnknownFields;

/// Navnet programmet har i arkivet og i appen.
pub const MAIN_PROGRAM: &str = "main.py";
/// Filtypene en eksport fra Python-delappen kan ha.
pub const FILE_TYPES: [&str; 6] = ["py", "csv", "txt", "tsv", "json", "dat"];
/// Lengste filnavn før punktumet, i tegn.
pub const MAX_STEM_CHARS: usize = 40;
/// Mappen i arkivet.
const ENTRY_PREFIX: &str = "python/";
/// De åtte første bytene i en PNG-fil.
const PNG_SIGNATURE: [u8; 8] = [0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a];

/// Er dette et navn en Python-fil kan ha? Bokstaver, sifre, `_`, `-` og mellomrom, så en av
/// filtypene. Ingen `/`, `\` eller `..`, så navnet aldri kan peke ut av en mappe.
pub fn valid_file_name(name: &str) -> bool {
    let Some((stem, extension)) = name.rsplit_once('.') else { return false };
    let chars = stem.chars().count();
    (1..=MAX_STEM_CHARS).contains(&chars)
        && stem.chars().all(|c| c.is_alphanumeric() || matches!(c, '_' | '-' | ' '))
        && FILE_TYPES.contains(&extension)
}

/// Et bilde fra siste kjøring: en figur fra matplotlib eller sluttbildet av turtle-tegningen.
/// PNG-bytene hører til arkivet, ikke til `document.json`, som `PythonProgram::text`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct PythonImage {
    /// Bredde og høyde i piksler, lest ut av PNG-en.
    pub width: u32,
    pub height: u32,
    /// Beskrivelsen en skjermleser leser opp; skrevet av panelet da bildet ble laget.
    pub alt: String,
    /// Selve PNG-filen. Settes ved lesing fra arkivet og ved lagring av en kjøring.
    #[serde(skip)]
    pub png: Arc<Vec<u8>>,
    /// Avtrykk av `png` ([`fingerprint_bytes`]): grensesnittet henter bildet med det, så et bilde fra
    /// en nyere kjøring aldri vises i stedet for et annet. Settes sammen med `png`.
    #[serde(skip)]
    pub id: String,
    /// Felt fra en nyere filversjon; de følger med ved lagring.
    #[serde(flatten)]
    pub unknown: UnknownFields,
}

impl PythonImage {
    /// Et bilde av PNG-bytene. `None` når bytene ikke er en PNG (signaturen eller hodet mangler).
    pub fn from_png(png: Vec<u8>, alt: String) -> Option<Self> {
        let (width, height) = png_size(&png)?;
        let id = fingerprint_bytes(&png);
        Some(Self { width, height, alt, png: Arc::new(png), id, unknown: UnknownFields::default() })
    }

    /// Sett bytene fra arkivet. Størrelsen og avtrykket regnes ut av dem, så de aldri kan være
    /// ulike. `false` når bytene ikke er en PNG.
    pub(crate) fn load_png(&mut self, png: Vec<u8>) -> bool {
        let Some((width, height)) = png_size(&png) else { return false };
        (self.width, self.height) = (width, height);
        self.id = fingerprint_bytes(&png);
        self.png = Arc::new(png);
        true
    }
}

/// Bredde og høyde fra IHDR-delen, som må komme først i en PNG.
fn png_size(png: &[u8]) -> Option<(u32, u32)> {
    let head = png.get(..24)?;
    if head[..8] != PNG_SIGNATURE || &head[12..16] != b"IHDR" {
        return None;
    }
    let number =
        |at: usize| u32::from_be_bytes([head[at], head[at + 1], head[at + 2], head[at + 3]]);
    let (width, height) = (number(16), number(20));
    (width > 0 && height > 0).then_some((width, height))
}

/// Utskriften fra siste kjøring av et program, og avtrykket av koden som ga den. Koden og
/// utskriften lagres hver for seg, så avtrykket er det som viser om utskriften hører til koden som
/// står nå ([`PythonProgram::outdated`]).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct PythonRun {
    /// Alt programmet skrev, eller feilmeldingen når kjøringen feilet. Aldri kuttet.
    pub output: String,
    /// [`fingerprint`] av koden som kjørte.
    pub code: String,
    /// Figurene og turtle-tegningen kjøringen laget, i den rekkefølgen de ble laget.
    #[serde(skip_serializing_if = "Vec::is_empty", deserialize_with = "crate::limits::images")]
    pub images: Vec<PythonImage>,
    /// Felt fra en nyere filversjon; de følger med ved lagring.
    #[serde(flatten)]
    pub unknown: UnknownFields,
}

/// Et program i økten, unikt i prosessen. Den skiller to programmer med lik kode, så den hører ikke
/// til innholdet: to programmer er like uansett id (`PartialEq` gir alltid `true`), og et program
/// som er lest fra fil, får en ny.
#[derive(Debug, Clone, Copy)]
pub struct ProgramId(pub u32);

impl Default for ProgramId {
    fn default() -> Self {
        static NEXT: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(1);
        Self(NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed))
    }
}

impl PartialEq for ProgramId {
    fn eq(&self, _: &Self) -> bool {
        true
    }
}

impl Eq for ProgramId {}

/// Programmet i en oppgave eller deloppgave. Teksten hører til arkivet, ikke til `document.json`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct PythonProgram {
    /// Programmet i økten. Den følger programmet når deloppgaven får nytt navn, så en kjøring som
    /// venter på `input()`, lagres der programmet er når den er ferdig (E60). Lagres aldri.
    #[serde(skip)]
    pub id: ProgramId,
    #[serde(skip)]
    pub text: String,
    /// Arkivet hadde ikke oppføringen med programmet, selv om `document.json` sier at oppgaven har
    /// et (en fil som er skadet eller redigert for hånd; appen skriver alltid oppføringen). Teksten
    /// er da tom, og appen sier fra ved åpning. Settes bare ved lesing og lagres aldri.
    #[serde(skip)]
    pub missing: bool,
    /// Siste kjøring som er lagret; `None` før programmet er kjørt.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub run: Option<PythonRun>,
    #[serde(flatten)]
    pub unknown: UnknownFields,
}

/// Et stabilt avtrykk av en kode (FNV-1a, 64 bit, som 16 hex-tegn). Det skrives i filen, så det må
/// gi samme svar i alle bygg; `DefaultHasher` gjør ikke det.
pub fn fingerprint(code: &str) -> String {
    fingerprint_bytes(code.as_bytes())
}

/// Samme avtrykk av vilkårlige bytes (et bilde).
pub fn fingerprint_bytes(bytes: &[u8]) -> String {
    let hash = bytes.iter().fold(0xcbf2_9ce4_8422_2325_u64, |hash, byte| {
        (hash ^ u64::from(*byte)).wrapping_mul(0x0100_0000_01b3)
    });
    format!("{hash:016x}")
}

impl PythonProgram {
    /// Navnet arkivoppføringen til programmet med nøkkelen `key` i oppgave nummer `index` (fra 0)
    /// har. `key` er `""` eller en deloppgavebokstav, så navnet kan aldri peke ut av mappen.
    pub(crate) fn entry_name(index: usize, key: &str) -> String {
        let nr = index + 1;
        if key.is_empty() {
            format!("{ENTRY_PREFIX}{nr}/{MAIN_PROGRAM}")
        } else {
            format!("{ENTRY_PREFIX}{nr}/{key}/{MAIN_PROGRAM}")
        }
    }

    /// Navnet arkivoppføringen til bilde nummer `image` (fra 0) i kjøringen til programmet `key` har.
    pub(crate) fn image_entry_name(index: usize, key: &str, image: usize) -> String {
        let folder = Self::entry_name(index, key);
        let folder = folder.strip_suffix(MAIN_PROGRAM).unwrap_or(&folder);
        format!("{folder}figur-{}.png", image + 1)
    }

    /// Hører utskriften til en annen kode enn den som står nå? `None` når programmet ikke er
    /// kjørt.
    pub fn outdated(&self) -> Option<bool> {
        self.run.as_ref().map(|run| run.code != fingerprint(&self.text))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_fingerprint_is_stable_and_follows_the_text() {
        // Verdiene er fra FNV-1a-definisjonen; de skal aldri endres, for de står i filene.
        assert_eq!(fingerprint(""), "cbf29ce484222325");
        assert_eq!(fingerprint("a"), "af63dc4c8601ec8c");
        assert_ne!(fingerprint("print(1)"), fingerprint("print(2)"));
    }

    #[test]
    fn entry_names_follow_the_key() {
        assert_eq!(PythonProgram::entry_name(0, ""), "python/1/main.py");
        assert_eq!(PythonProgram::entry_name(2, "b"), "python/3/b/main.py");
        assert_eq!(PythonProgram::image_entry_name(0, "", 0), "python/1/figur-1.png");
        assert_eq!(PythonProgram::image_entry_name(2, "b", 3), "python/3/b/figur-4.png");
    }

    /// En PNG på 3 × 2 piksler, bare hodet; det er alt `png_size` leser.
    pub(crate) fn tiny_png(width: u32, height: u32) -> Vec<u8> {
        let mut png = PNG_SIGNATURE.to_vec();
        png.extend([0, 0, 0, 13]);
        png.extend(b"IHDR");
        png.extend(width.to_be_bytes());
        png.extend(height.to_be_bytes());
        png.extend([8, 6, 0, 0, 0]);
        png
    }

    #[test]
    fn a_png_gives_its_size_and_anything_else_is_refused() {
        let image = PythonImage::from_png(tiny_png(3, 2), "alt".into()).unwrap();
        assert_eq!((image.width, image.height), (3, 2));
        assert_eq!(image.id, fingerprint_bytes(&tiny_png(3, 2)));
        assert!(
            PythonImage::from_png(b"GIF89a not a png at all".to_vec(), String::new()).is_none()
        );
        assert!(PythonImage::from_png(tiny_png(0, 5), String::new()).is_none());
        assert!(PythonImage::from_png(PNG_SIGNATURE.to_vec(), String::new()).is_none());
    }
}
