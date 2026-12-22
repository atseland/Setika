//! Python-delappen: programmene i oppgaven (ett uten deloppgave og høyst ett per deloppgave, hver
//! med utskriften fra siste kjøring) og filene eleven henter fra og skriver til maskinen.
//! Kjøringen selv skjer i grensesnittet (Pyodide); her ligger bare det som lagres.

use std::path::Path;
use std::sync::Mutex;

use serde::{Deserialize, Serialize};
use serde_json::Value;
use setika_doc::{
    MAX_PYTHON_ALT_CHARS, MAX_PYTHON_FILE_BYTES, MAX_PYTHON_IMAGE_BYTES, MAX_PYTHON_IMAGES,
    MAX_PYTHON_OUTPUT_BYTES, PYTHON_MAIN, PythonImage, PythonProgram, PythonRun, is_subtask_letter,
    python_fingerprint, valid_python_file_name,
};
use setika_expr::{Message, msg};

use crate::PythonSent;
use crate::errors::Reason;
use crate::panels::python_graphics::PythonSeries;
use crate::render::base64;
use crate::rpc::FileChooser;
use crate::storage::files::Done;
use crate::storage::files::done;
use crate::wire::{arguments, reply};
use crate::{Host, Session};

/// Største fil `python_save_bytes` skriver, f.eks. et bilde.
const MAX_SAVED_BYTES: usize = 32 << 20;
/// Lengste filnavn en eksport kan foreslå, i tegn.
const MAX_SAVED_NAME: usize = 100;

/// Programmet til en deloppgave, eller programmet uten deloppgave når `letter` mangler. Hører
/// både til `python_code` og `python_set_code`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PythonCode {
    #[serde(default)]
    pub text: String,
    #[serde(default)]
    pub letter: Option<String>,
}

/// Programmet slik det er lagret. Teksten er tom når oppgaven ikke har noe program.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PythonProgramDto {
    pub text: String,
    /// Programmet i økten, som en kjøring tar med seg (`PythonRunInput::program`); `None` uten
    /// program.
    pub id: Option<u32>,
    #[serde(flatten)]
    pub run: PythonRunState,
}

/// Kjøringen er lagret: tilstanden, og deloppgaven programmet står under nå (`None`: uten
/// deloppgave). Bokstaven er en annen enn den kjøringen startet på når deloppgaven har fått nytt
/// navn mens programmet kjørte (E60).
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PythonRunSaved {
    #[serde(flatten)]
    pub run: PythonRunState,
    pub letter: Option<String>,
}

/// Hva som er lagret fra siste kjøring, uten selve utskriften.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PythonRunState {
    /// Programmet er kjørt, og utskriften er lagret.
    pub ran: bool,
    /// Koden er endret etter siste kjøring: utskriften hører til en annen kode enn den som står.
    pub outdated: bool,
}

/// Et bilde fra en kjøring: PNG som base64, med beskrivelsen en skjermleser leser opp.
#[derive(Debug, Clone, Deserialize)]
pub struct PythonImageInput {
    pub base64: String,
    #[serde(default)]
    pub alt: String,
}

/// Et bilde fra siste kjøring, slik grensesnittet henter det.
#[derive(Debug, Clone, Serialize)]
pub struct PythonImageData {
    /// PNG-filen som base64.
    pub base64: String,
}

/// Utskriften og bildene fra siste kjøring og koden de ble laget av.
#[derive(Debug, Clone, Deserialize)]
pub struct PythonRunInput {
    #[serde(default)]
    pub letter: Option<String>,
    /// Koden som kjørte, slik editoren hadde den da kjøringen startet.
    pub code: String,
    /// Alt programmet skrev, eller feilmeldingen når kjøringen feilet.
    pub output: String,
    /// Figurene og turtle-tegningen kjøringen laget, i den rekkefølgen de ble laget.
    #[serde(default)]
    pub images: Vec<PythonImageInput>,
    /// Programmet kjøringen startet fra (`PythonProgramDto::id`). Har deloppgaven fått nytt navn
    /// mens programmet kjørte, finnes det her; uten id gjelder `letter`.
    #[serde(default)]
    pub program: Option<u32>,
}

/// Utskrift som ikke fyller mer enn dette, vises hel (docs/besvarelse.md, B22 A5).
pub const OUTPUT_SHOWN_WHOLE: usize = 20;
/// Er utskriften lengre, vises så mange linjer først og sist.
pub const OUTPUT_EDGE: usize = 5;

/// Utskriften slik besvarelsen og PDF-en viser den. Den lagrede utskriften er hel; dette er bare
/// visningen.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OutputClip {
    /// Linjene først; alle linjene når `omitted` er 0.
    pub head: Vec<String>,
    /// Antall linjer mellom `head` og `tail` som ikke vises.
    pub omitted: usize,
    /// Linjene sist; tom når `omitted` er 0.
    pub tail: Vec<String>,
}

/// Linjene i en utskrift. Linjeskiftet som avslutter siste linje (`print`) er ingen ny linje, men en
/// tom linje før det er det.
fn output_lines(text: &str) -> Vec<&str> {
    if text.is_empty() {
        return Vec::new();
    }
    let text = text.strip_suffix('\n').unwrap_or(text);
    text.split('\n').map(|line| line.strip_suffix('\r').unwrap_or(line)).collect()
}

/// Kutt en utskrift til det besvarelsen viser: opptil [`OUTPUT_SHOWN_WHOLE`] linjer vises hele, ellers
/// de [`OUTPUT_EDGE`] første, antallet som utelates, og de [`OUTPUT_EDGE`] siste.
pub fn clip_output(text: &str) -> OutputClip {
    let lines = output_lines(text);
    let own = |lines: &[&str]| lines.iter().map(|l| (*l).to_owned()).collect();
    if lines.len() <= OUTPUT_SHOWN_WHOLE {
        return OutputClip { head: own(&lines), omitted: 0, tail: Vec::new() };
    }
    OutputClip {
        head: own(&lines[..OUTPUT_EDGE]),
        omitted: lines.len() - 2 * OUTPUT_EDGE,
        tail: own(&lines[lines.len() - OUTPUT_EDGE..]),
    }
}

/// Nøkkelen programmet har i oppgaven: `""` uten deloppgave, ellers bokstaven.
fn program_key(letter: Option<&str>) -> Result<String, Message> {
    match letter {
        None => Ok(String::new()),
        Some(l) if is_subtask_letter(l) => Ok(l.to_owned()),
        Some(l) => Err(msg!("answer.badLetter", letter = l)),
    }
}

/// Utskriften og bildene i en kjøring, sjekket mot grensene. Bildene er PNG-er med bredde og høyde
/// lest ut av filen, ikke fra grensesnittet.
fn checked_run(input: &PythonRunInput) -> Result<Vec<PythonImage>, Message> {
    if input.output.len() > MAX_PYTHON_OUTPUT_BYTES {
        return Err(msg!("python.outputTooLarge", max = MAX_PYTHON_OUTPUT_BYTES >> 20));
    }
    if input.images.len() > MAX_PYTHON_IMAGES {
        return Err(msg!(
            "python.tooManyImages",
            max = MAX_PYTHON_IMAGES,
            count = input.images.len()
        ));
    }
    // Fire tegn base64 er tre byte; størrelsen sjekkes før noe pakkes ut.
    let encoded: usize = input.images.iter().map(|image| image.base64.len() / 4 * 3).sum();
    let too_large = || msg!("python.imagesTooLarge", max = MAX_PYTHON_IMAGE_BYTES >> 20);
    if encoded > MAX_PYTHON_IMAGE_BYTES + 3 * input.images.len() {
        return Err(too_large());
    }
    let mut total = 0;
    let mut images = Vec::with_capacity(input.images.len());
    for (n, image) in input.images.iter().enumerate() {
        let png = base64::decode(&image.base64).ok_or_else(|| msg!("export.badBase64"))?;
        total += png.len();
        if total > MAX_PYTHON_IMAGE_BYTES {
            return Err(too_large());
        }
        let alt = image.alt.chars().take(MAX_PYTHON_ALT_CHARS).collect();
        images.push(
            PythonImage::from_png(png, alt).ok_or_else(|| msg!("python.badImage", n = n + 1))?,
        );
    }
    Ok(images)
}

/// Svaret på `python_open_file`.
#[derive(Debug, Clone, Serialize)]
pub struct PythonOpened {
    /// `true` når brukeren avbrøt filvelgeren; da er `name` og `text` tomme.
    pub cancelled: bool,
    pub name: String,
    pub text: String,
}

/// Flytt programmet fra én nøkkel til en annen (D343): «Gjør til deloppgave», ny bokstav på fanen,
/// og «Ingen deloppgave». `None` er programmet uten deloppgave.
#[derive(Debug, Clone, Deserialize)]
pub struct PythonMove {
    #[serde(default)]
    pub from: Option<String>,
    #[serde(default)]
    pub to: Option<String>,
    /// Eleven har sagt ja til advarselen (T28): koden uten deloppgave flyttes selv om andre
    /// deloppgaver alt har Python-kode.
    #[serde(default)]
    pub confirmed: bool,
}

/// Svaret på `python_move`. Er `moved` usann, er ingenting flyttet, og `others` er deloppgavene
/// som alt har Python-kode: eleven må svare på advarselen og prøve igjen med `confirmed`.
#[derive(Debug, Clone, Serialize)]
pub struct PythonMoved {
    pub moved: bool,
    pub others: Vec<String>,
}

/// Programmet som slettes (`python_delete`) eller gis tilbake (`python_restore`).
#[derive(Debug, Clone, Deserialize)]
pub struct PythonLetter {
    #[serde(default)]
    pub letter: Option<String>,
}

/// Svaret på `python_delete`: om det fantes et program å slette. Et program som aldri ble
/// skrevet i (en ny fane), finnes ikke i dokumentet, og da er det ingenting å angre.
#[derive(Debug, Clone, Serialize)]
pub struct PythonDeleted {
    pub deleted: bool,
}

/// Svaret på `python_restore`: deloppgaven programmet står under igjen (`None`: uten deloppgave).
#[derive(Debug, Clone, Serialize)]
pub struct PythonRestored {
    pub letter: Option<String>,
}

/// Programmet eleven slettet sist, til «Angre» gir det tilbake. Hører til dokumentet det ble
/// slettet fra (`generation`), så et nytt eller åpnet dokument aldri får det.
#[derive(Debug, Clone)]
pub struct Deleted {
    key: String,
    program: PythonProgram,
    generation: u64,
    /// Programmene som sto ved siden av da det ble slettet: id-en og om programmet hadde bokstav.
    /// Angre gir tilbake en blanding (uten deloppgave ved siden av bokstaver, T28) bare når den
    /// fantes da, med de samme programmene på samme side (E125).
    beside: Vec<(u32, bool)>,
}

#[derive(Deserialize)]
struct Export {
    name: String,
    text: String,
}

#[derive(Deserialize)]
struct SaveBytes {
    name: String,
    base64: String,
}

fn run_state(program: Option<&PythonProgram>) -> PythonRunState {
    let outdated = program.and_then(PythonProgram::outdated);
    PythonRunState { ran: outdated.is_some(), outdated: outdated == Some(true) }
}

impl Session {
    /// Programmet til deloppgaven `letter` (`None`: uten deloppgave).
    pub fn python_code(&self, letter: Option<&str>) -> Result<PythonProgramDto, Message> {
        let program = self.frame.python.get(&program_key(letter)?);
        Ok(PythonProgramDto {
            text: program.map(|p| p.text.clone()).unwrap_or_default(),
            id: program.map(|p| p.id.0),
            run: run_state(program),
        })
    }

    /// Utskriften fra siste kjøring av programmet, og om koden er endret etter den.
    pub fn python_output(&self, letter: Option<&str>) -> Option<(&str, bool)> {
        let program = self.frame.python.get(&program_key(letter).ok()?)?;
        program.run.as_ref().map(|run| (run.output.as_str(), program.outdated() == Some(true)))
    }

    /// Erstatt programmet til deloppgaven. Et tomt program er det samme som ingen Python, så å
    /// åpne delappen gjør ikke oppgaven ulagret; da går også utskriften. Utskriften står ellers:
    /// den er foreldet når koden ikke lenger er den som kjørte, og det avgjør
    /// [`PythonProgram::outdated`]. Ved feil endres ingenting.
    pub fn python_set_code(
        &mut self,
        letter: Option<&str>,
        text: String,
    ) -> Result<PythonRunState, Message> {
        let key = program_key(letter)?;
        if text.len() as u64 > MAX_PYTHON_FILE_BYTES {
            return Err(too_large(PYTHON_MAIN));
        }
        // Programmet endres på stedet: kjøringen (med bildene) skal hverken kopieres eller mistes, og
        // felt fra nyere versjoner står igjen.
        match self.frame.python.get_mut(&key) {
            Some(program) if program.text == text && !program.missing => {}
            Some(program) if text.is_empty() && program.unknown.is_empty() => {
                self.frame.python.remove(&key);
                self.frame_revision += 1;
            }
            Some(program) => {
                program.text = text;
                program.missing = false;
                self.frame_revision += 1;
            }
            None if text.is_empty() => {}
            None => {
                let program = PythonProgram { text, ..PythonProgram::default() };
                self.frame.python.insert(key.clone(), program);
                self.frame_revision += 1;
            }
        }
        Ok(run_state(self.frame.python.get(&key)))
    }

    /// Lagre utskriften og bildene fra en kjøring av `code`, alt sammen eller ingenting: de hører
    /// til samme kjøring. Utskriften hører til koden som kjørte, ikke til den som er lagret nå: er
    /// den en annen, er utskriften foreldet (`outdated`) til eleven kjører på nytt. Koden i
    /// oppgaven røres ikke, så en kjøring som er sent ferdig, aldri skriver over det eleven har
    /// skrevet siden. Finnes ikke programmet (tømt mens det kjørte), er det ingenting å knytte
    /// kjøringen til, og den kastes.
    ///
    /// Avvises kjøringen (for stor utskrift, for mange eller for store bilder, bilde som ikke er en
    /// PNG), lagres ingenting av den, og forrige lagrede kjøring gjøres utdatert: den hører ikke
    /// lenger til noen kode som kan kjøres på nytt, og ville ellers stått i besvarelsen som om den
    /// var fersk.
    pub fn python_set_run(&mut self, input: PythonRunInput) -> Result<PythonRunSaved, Message> {
        let mut key = program_key(input.letter.as_deref())?;
        // Programmet kjøringen startet fra, der det står nå (nytt navn på deloppgaven, E60). Er
        // det borte (tømt, eller deloppgaven slettet), kastes kjøringen som før.
        if let Some(id) = input.program {
            let found = self.frame.python.iter().find(|(_, p)| p.id.0 == id);
            match found {
                Some((at, _)) => key = at.clone(),
                None => return Err(msg!("python.programGone")),
            }
        }
        let (output, images) = match checked_run(&input) {
            Ok(images) => (input.output, images),
            Err(refusal) => {
                self.mark_run_outdated(&key);
                return Err(refusal);
            }
        };
        if let Some(program) = self.frame.python.get_mut(&key) {
            // Felt fra en nyere filversjon i den forrige kjøringen blir med, og for hvert bilde
            // som har samme innhold som et bilde der. Like bilder parres i rekkefølge, så hvert
            // gamle bilde gir feltene sine til ett nytt (E60 F8).
            let before = program.run.as_ref();
            let unknown = before.map(|run| run.unknown.clone()).unwrap_or_default();
            let old = before.map_or(&[][..], |run| &run.images[..]);
            let mut used = vec![false; old.len()];
            let mut images = images;
            for image in &mut images {
                let same = old.iter().enumerate().find(|(n, o)| !used[*n] && o.id == image.id);
                if let Some((n, o)) = same {
                    used[n] = true;
                    image.unknown = o.unknown.clone();
                }
            }
            let run =
                Some(PythonRun { output, code: python_fingerprint(&input.code), images, unknown });
            if program.run != run {
                program.run = run;
                self.frame_revision += 1;
            }
        }
        let letter = (!key.is_empty()).then(|| key.clone());
        Ok(PythonRunSaved { run: run_state(self.frame.python.get(&key)), letter })
    }

    /// Gjør kjøringen som er lagret under `key` utdatert (det er ikke koden som står nå som ga
    /// den). Tomt avtrykk er aldri likt avtrykket av en kode.
    fn mark_run_outdated(&mut self, key: &str) {
        if let Some(run) = self.frame.python.get_mut(key).and_then(|p| p.run.as_mut())
            && !run.code.is_empty()
        {
            run.code.clear();
            self.frame_revision += 1;
        }
    }

    /// Bildet med avtrykket `id` fra siste kjøring av programmet til deloppgaven (`None`: uten
    /// deloppgave). Avtrykket, ikke plassen, peker ut bildet: en kjøring som er gjort siden
    /// grensesnittet leste lista, gir `python.imageGone`, aldri et annet bilde.
    pub fn python_image(&self, letter: Option<&str>, id: &str) -> Result<PythonImageData, Message> {
        let key = program_key(letter)?;
        let image = self
            .frame
            .python
            .get(&key)
            .and_then(|p| p.run.as_ref())
            .and_then(|run| run.images.iter().find(|image| image.id == id))
            .ok_or(msg!("python.imageGone"))?;
        Ok(PythonImageData { base64: base64::encode(&image.png) })
    }

    /// Bokstavene som har et Python-program, alfabetisk (ikke programmet uten deloppgave): «i
    /// bruk» i bokstavlistene i Python (C1), og fanene i baren.
    pub(crate) fn python_program_letters(&self) -> Vec<String> {
        self.frame.python.keys().filter(|k| !k.is_empty()).cloned().collect()
    }

    /// Flytt programmet fra `from` til `to` med kjøringen, bildene og id-en (E60), og bare Python:
    /// CAS-merker og svar står (å lage a) i CAS flytter heller ikke Python-koden). Målet må være
    /// ledig, og uten deloppgave kan programmet bare stå når det er det eneste (D343, Q50). Flyttes
    /// koden uten deloppgave mens andre deloppgaver alt har Python-kode, flyttes ingenting før
    /// eleven har svart på advarselen (T28, `confirmed`). Finnes ikke programmet (en ny fane som
    /// ikke er skrevet i), er det ingenting å flytte.
    pub fn python_move(
        &mut self,
        from: Option<&str>,
        to: Option<&str>,
        confirmed: bool,
    ) -> Result<PythonMoved, Message> {
        let (from, to) = (program_key(from)?, program_key(to)?);
        let moved = PythonMoved { moved: true, others: Vec::new() };
        if from == to {
            return Ok(moved);
        }
        if self.frame.python.contains_key(&to) {
            return Err(msg!("python.letterInUse", letter = to));
        }
        if to.is_empty() && self.frame.python.keys().any(|k| *k != from) {
            return Err(msg!("python.notOnlyProgram"));
        }
        let Some(program) = self.frame.python.get(&from) else { return Ok(moved) };
        let others: Vec<String> = self
            .frame
            .python
            .iter()
            .filter(|(k, p)| !k.is_empty() && **k != from && !p.text.is_empty())
            .map(|(k, _)| k.clone())
            .collect();
        if from.is_empty() && !program.text.is_empty() && !others.is_empty() && !confirmed {
            return Ok(PythonMoved { moved: false, others });
        }
        if let Some(program) = self.frame.python.remove(&from) {
            self.frame.python.insert(to, program);
        }
        self.frame_revision += 1;
        Ok(moved)
    }

    /// «Slett programmet»: programmet og utskriften går ut av oppgaven, men kan gis tilbake med
    /// [`Session::python_restore`] til et annet program slettes eller dokumentet byttes ut.
    pub fn python_delete(&mut self, letter: Option<&str>) -> Result<PythonDeleted, Message> {
        let key = program_key(letter)?;
        let Some(program) = self.frame.python.remove(&key) else {
            return Ok(PythonDeleted { deleted: false });
        };
        self.frame_revision += 1;
        let generation = self.document_generation;
        let beside = self.frame.python.iter().map(|(k, p)| (p.id.0, k.is_empty())).collect();
        self.python_deleted = Some(Deleted { key, program, generation, beside });
        Ok(PythonDeleted { deleted: true })
    }

    /// «Angre» etter «Slett programmet»: programmet står under bokstaven igjen, med utskriften.
    /// Avvises når bokstaven har fått et nytt program, og når programmet ville stått uten
    /// deloppgave sammen med andre (eller med bokstav ved siden av et uten) som ikke sto der da
    /// det ble slettet: da står det som er skrevet etter slettingen, og ingenting overskrives.
    /// En blanding som fantes ved slettingen (T28), kommer tilbake.
    pub fn python_restore(&mut self) -> Result<PythonRestored, Message> {
        let generation = self.document_generation;
        let deleted = self.python_deleted.take_if(|d| d.generation == generation);
        let Some(deleted) = deleted else { return Err(msg!("python.nothingToRestore")) };
        let python = &self.frame.python;
        let refusal = if python.contains_key(&deleted.key) && !deleted.key.is_empty() {
            Some(msg!("python.letterInUse", letter = deleted.key.as_str()))
        } else if python.contains_key(&deleted.key)
            || python.iter().any(|(key, program)| {
                key.is_empty() != deleted.key.is_empty()
                    && !deleted.beside.contains(&(program.id.0, key.is_empty()))
            })
        {
            Some(msg!("python.restoreBlocked"))
        } else {
            None
        };
        if let Some(refusal) = refusal {
            self.python_deleted = Some(deleted);
            return Err(refusal);
        }
        let letter = (!deleted.key.is_empty()).then(|| deleted.key.clone());
        self.frame.python.insert(deleted.key, deleted.program);
        self.frame_revision += 1;
        Ok(PythonRestored { letter })
    }

    /// Bokstavene til deloppgavene som har Python-kode (ikke programmet uten deloppgave).
    pub(crate) fn python_letters(&self) -> impl Iterator<Item = &str> {
        self.frame
            .python
            .iter()
            .filter(|(k, p)| !k.is_empty() && !p.text.is_empty())
            .map(|(k, _)| k.as_str())
    }
}

pub(crate) fn rpc(host: &mut Host, command: &str, args: Value) -> Result<Value, Message> {
    match command {
        "python_code" => reply::<PythonProgramDto>(
            host.session.python_code(arguments::<PythonCode>(args)?.letter.as_deref())?,
        ),
        "python_set_code" => {
            let a: PythonCode = arguments(args)?;
            reply::<PythonRunState>(host.session.python_set_code(a.letter.as_deref(), a.text)?)
        }
        "python_set_run" => {
            reply::<PythonRunSaved>(
                host.session.python_set_run(arguments::<PythonRunInput>(args)?)?,
            )
        }
        "python_move" => {
            let a: PythonMove = arguments(args)?;
            reply::<PythonMoved>(host.session.python_move(
                a.from.as_deref(),
                a.to.as_deref(),
                a.confirmed,
            )?)
        }
        "python_delete" => reply::<PythonDeleted>(
            host.session.python_delete(arguments::<PythonLetter>(args)?.letter.as_deref())?,
        ),
        "python_restore" => reply::<PythonRestored>(host.session.python_restore()?),
        "python_to_graphics" => {
            reply::<PythonSent>(host.session.python_to_graphics(arguments::<PythonSeries>(args)?)?)
        }
        other => Err(msg!("rpc.unknownCommand", name = other)),
    }
}

fn file_name(path: &Path) -> String {
    path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default()
}

fn too_large(name: &str) -> Message {
    msg!("file.entryTooLarge", name = name, max = MAX_PYTHON_FILE_BYTES >> 20)
}

/// Teksten i en fil, som UTF-8 uten byte-order-merke.
fn read_text(path: &Path, name: &str) -> Result<String, Message> {
    let bytes = setika_doc::read_up_to(path, MAX_PYTHON_FILE_BYTES).map_err(Reason::reason)?;
    if bytes.len() as u64 > MAX_PYTHON_FILE_BYTES {
        return Err(too_large(name));
    }
    let text = String::from_utf8(bytes).map_err(|_| msg!("file.pythonNotText", name = name))?;
    Ok(text.trim_start_matches('\u{feff}').to_owned())
}

pub(crate) fn open_file(
    _: &Mutex<Host>,
    _: &str,
    _: Value,
    chooser: &dyn FileChooser,
) -> Result<PythonOpened, Message> {
    let Some(path) = chooser.open_python_path() else {
        return Ok(PythonOpened { cancelled: true, name: String::new(), text: String::new() });
    };
    let name = file_name(&path);
    let text = read_text(&path, &name)?;
    Ok(PythonOpened { cancelled: false, name, text })
}

/// Et filnavn som er trygt å foreslå i en lagredialog: ett navn, ingen mappe.
fn safe_name(name: &str) -> bool {
    let plain = !name.is_empty()
        && name.chars().count() <= MAX_SAVED_NAME
        && !name.starts_with('.')
        && !name.chars().any(|c| c.is_control() || matches!(c, '/' | '\\' | ':'));
    plain && Path::new(name).file_name().is_some_and(|n| n == name)
}

pub(crate) fn export_file(
    _: &Mutex<Host>,
    _: &str,
    args: Value,
    chooser: &dyn FileChooser,
) -> Result<Done, Message> {
    let a: Export = arguments(args)?;
    if !valid_python_file_name(&a.name) {
        return Err(msg!("file.pythonBadName", name = a.name));
    }
    if a.text.len() as u64 > MAX_PYTHON_FILE_BYTES {
        return Err(too_large(&a.name));
    }
    let Some(path) = chooser.save_python_path(&a.name) else { return done(false) };
    crate::storage::appdata::write(&path, a.text.as_bytes())?;
    done(true)
}

pub(crate) fn save_bytes(
    _: &Mutex<Host>,
    _: &str,
    args: Value,
    chooser: &dyn FileChooser,
) -> Result<Done, Message> {
    let a: SaveBytes = arguments(args)?;
    if !safe_name(&a.name) {
        return Err(msg!("file.pythonBadName", name = a.name));
    }
    // Fire tegn base64 er tre byte; størrelsen sjekkes før noe pakkes ut.
    if a.base64.len() / 4 * 3 > MAX_SAVED_BYTES {
        return Err(msg!("file.contentTooLarge", max = MAX_SAVED_BYTES >> 20));
    }
    let bytes = base64::decode(&a.base64).ok_or_else(|| msg!("export.badBase64"))?;
    let Some(path) = chooser.save_python_path(&a.name) else { return done(false) };
    crate::storage::appdata::write(&path, &bytes)?;
    done(true)
}
