//! Python-programmet i en oppgave.
//!
//! Hver oppgave har ett program uten deloppgave (nøkkelen `""`) og høyst ett per deloppgave
//! (bokstaven, `"b"`). I `document.json` står programmet og utskriften fra siste kjøring; selve
//! teksten ligger i arkivet som en egen oppføring, `python/<nr>/main.py` for programmet uten
//! deloppgave og `python/<nr>/<bokstav>/main.py` for de andre (oppgavens plass, fra 1), så eleven
//! kan pakke ut filene og finne programmene som vanlige filer.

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

/// Er dette et navn en Python-fil kan ha? Bokstaver, sifre, `_`, `-` og mellomrom, så en av
/// filtypene. Ingen `/`, `\` eller `..`, så navnet aldri kan peke ut av en mappe.
pub fn valid_file_name(name: &str) -> bool {
    let Some((stem, extension)) = name.rsplit_once('.') else { return false };
    let chars = stem.chars().count();
    (1..=MAX_STEM_CHARS).contains(&chars)
        && stem.chars().all(|c| c.is_alphanumeric() || matches!(c, '_' | '-' | ' '))
        && FILE_TYPES.contains(&extension)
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
    /// Felt fra en nyere filversjon; de følger med ved lagring.
    #[serde(flatten)]
    pub unknown: UnknownFields,
}

/// Programmet i en oppgave eller deloppgave. Teksten hører til arkivet, ikke til `document.json`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct PythonProgram {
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
    let hash = code.bytes().fold(0xcbf2_9ce4_8422_2325_u64, |hash, byte| {
        (hash ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3)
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
    }
}
