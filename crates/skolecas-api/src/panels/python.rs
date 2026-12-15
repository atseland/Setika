//! Python-delappen: programmene i oppgaven (ett uten deloppgave og høyst ett per deloppgave, hver
//! med utskriften fra siste kjøring) og filene eleven henter fra og skriver til maskinen.
//! Kjøringen selv skjer i grensesnittet (Pyodide); her ligger bare det som lagres.

use std::path::Path;
use std::sync::Mutex;

use serde::{Deserialize, Serialize};
use serde_json::Value;
use skolecas_doc::{
    MAX_PYTHON_FILE_BYTES, MAX_PYTHON_OUTPUT_BYTES, PYTHON_MAIN, PythonProgram, PythonRun,
    is_subtask_letter, python_fingerprint, valid_python_file_name,
};
use skolecas_expr::{Message, msg};

use crate::errors::Reason;
use crate::panels::python_graphics::PythonSeries;
use crate::render::base64;
use crate::rpc::FileChooser;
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
    #[serde(flatten)]
    pub run: PythonRunState,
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

/// Utskriften fra siste kjøring og koden den ble laget av.
#[derive(Debug, Clone, Deserialize)]
pub struct PythonRunInput {
    #[serde(default)]
    pub letter: Option<String>,
    /// Koden som kjørte, slik editoren hadde den da kjøringen startet.
    pub code: String,
    /// Alt programmet skrev, eller feilmeldingen når kjøringen feilet.
    pub output: String,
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

/// Svaret på `python_open_file`.
#[derive(Debug, Clone, Serialize)]
pub struct PythonOpened {
    /// `true` når brukeren avbrøt filvelgeren; da er `name` og `text` tomme.
    pub cancelled: bool,
    pub name: String,
    pub text: String,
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
        // Felt fra nyere versjoner står igjen.
        let old = self.frame.python.get(&key);
        let unknown = old.map(|p| p.unknown.clone()).unwrap_or_default();
        let run = old.and_then(|p| p.run.clone());
        let next = (!text.is_empty() || !unknown.is_empty()).then_some(PythonProgram {
            text,
            unknown,
            run,
            missing: false,
        });
        if next.as_ref() != self.frame.python.get(&key) {
            match next {
                Some(program) => self.frame.python.insert(key.clone(), program),
                None => self.frame.python.remove(&key),
            };
            self.frame_revision += 1;
        }
        Ok(run_state(self.frame.python.get(&key)))
    }

    /// Lagre utskriften fra en kjøring av `code`. Utskriften hører til koden som kjørte, ikke til
    /// den som er lagret nå: er den en annen, er utskriften foreldet (`outdated`) til eleven kjører
    /// på nytt. Koden i oppgaven røres ikke, så en kjøring som er sent ferdig, aldri skriver over
    /// det eleven har skrevet siden. Finnes ikke programmet (tømt mens det kjørte), er det ingenting
    /// å knytte utskriften til, og den kastes. Er utskriften for stor, lagres ingenting.
    pub fn python_set_run(&mut self, input: PythonRunInput) -> Result<PythonRunState, Message> {
        let key = program_key(input.letter.as_deref())?;
        if input.output.len() > MAX_PYTHON_OUTPUT_BYTES {
            return Err(msg!("python.outputTooLarge", max = MAX_PYTHON_OUTPUT_BYTES >> 20));
        }
        if let Some(program) = self.frame.python.get_mut(&key) {
            // Felt fra en nyere filversjon i den forrige kjøringen blir med.
            let unknown = program.run.as_ref().map(|run| run.unknown.clone()).unwrap_or_default();
            let run = Some(PythonRun {
                output: input.output,
                code: python_fingerprint(&input.code),
                unknown,
            });
            if program.run != run {
                program.run = run;
                self.frame_revision += 1;
            }
        }
        Ok(run_state(self.frame.python.get(&key)))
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
        "python_code" => {
            reply(host.session.python_code(arguments::<PythonCode>(args)?.letter.as_deref())?)
        }
        "python_set_code" => {
            let a: PythonCode = arguments(args)?;
            reply(host.session.python_set_code(a.letter.as_deref(), a.text)?)
        }
        "python_set_run" => reply(host.session.python_set_run(arguments::<PythonRunInput>(args)?)?),
        "python_to_graphics" => {
            reply(host.session.python_to_graphics(arguments::<PythonSeries>(args)?)?)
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
    let bytes = skolecas_doc::read_up_to(path, MAX_PYTHON_FILE_BYTES).map_err(Reason::reason)?;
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
) -> Result<Value, Message> {
    let Some(path) = chooser.open_python_path() else {
        return reply(PythonOpened { cancelled: true, name: String::new(), text: String::new() });
    };
    let name = file_name(&path);
    let text = read_text(&path, &name)?;
    reply(PythonOpened { cancelled: false, name, text })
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
) -> Result<Value, Message> {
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
) -> Result<Value, Message> {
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
