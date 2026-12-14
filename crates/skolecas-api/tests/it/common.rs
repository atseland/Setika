//! Hjelpere som flere testfiler delte i kopier. Bare de som var ordrett like (bortsett fra
//! teksten i en panikkmelding) bor her; en hjelper som oppfører seg annerledes i en fil, står
//! igjen i filen med eget navn eller en kommentar om forskjellen.
//!
//! Alt her brukes av minst én fil. Slå ikke på `allow(dead_code)`: en ubrukt hjelper skal bort.

use std::collections::BTreeMap;
use std::fs;
use std::io::{Cursor, Read, Write};
use std::path::Path;

use serde_json::{Value, json, to_value};
use skolecas_api::rpc::call;
use skolecas_api::{
    CasMode, CasResult, CasRowDto, Host, InputResult, Session, Sliders, SurfaceKind,
};
use zip::write::SimpleFileOptions;
use zip::{ZipArchive, ZipWriter};

/// Objektene i en økt som (navn, (slag, verdi)), for å sammenligne to økter.
pub type Objects = BTreeMap<String, (String, String)>;

// --- Kommandoer gjennom `rpc::call` ------------------------------------------------------

/// Kjør en kommando og forvent at den lykkes.
pub fn rpc(host: &mut Host, command: &str, args: Value) -> Value {
    call(host, command, args).unwrap_or_else(|e| panic!("{command}: {e:?}"))
}

/// Kjør en kommando og forvent at den nektes; gir feilkoden.
pub fn refused(host: &mut Host, command: &str, args: Value) -> String {
    call(host, command, args).expect_err(command).code
}

/// `cas_eval` som kommando i modus «exact»; gir `row` fra svaret.
pub fn cas_row_value(host: &mut Host, line: usize, text: &str) -> Value {
    call(host, "cas_eval", json!({ "row": line, "text": text, "mode": "exact" }))
        .unwrap_or_else(|e| panic!("{text}: {e}"))["row"]
        .clone()
}

/// Kjør en regneuttrykk-linje gjennom `calc_run`.
pub fn calculate(host: &mut Host, text: &str) -> Value {
    rpc(host, "calc_run", json!({ "text": text }))
}

/// Skriv en linje i inndatafeltet; gir id-en til objektet den laget.
pub fn input(host: &mut Host, text: &str) -> u64 {
    match host.session.eval_input(text) {
        InputResult::Ok { object } => object.id,
        other => panic!("{text}: {other:?}"),
    }
}

// --- CAS-rader i en `Session` ------------------------------------------------------------

/// Radene som tekstene gir, i rekkefølge fra rad 1 i modus «exact»; gir utdataene til den
/// siste raden, eller `ERR <kode>` når raden har en feil. Panikker om en rad ikke kan leses.
pub fn run_rows(rows: &[&str]) -> String {
    let mut session = Session::new();
    let mut last = String::new();
    for (i, text) in rows.iter().enumerate() {
        let CasResult::Ok { row } = session.cas_eval(i + 1, text, CasMode::Exact) else {
            panic!("{text}: kunne ikke leses")
        };
        let row = to_value(row).unwrap();
        last = match row["error"]["code"].as_str() {
            Some(code) => format!("ERR {code}"),
            None => row["output"]["text"].as_str().unwrap_or("").to_owned(),
        };
    }
    last
}

/// Én rad i en ny økt: utdataene, eller `FEIL <melding>`.
pub fn run_one(input: &str) -> String {
    let mut s = Session::new();
    match s.cas_eval(1, input, CasMode::Exact) {
        CasResult::Ok { row } => match (row.output, row.error) {
            (Some(o), _) => o.text,
            (None, error) => format!("FEIL {}", error.map(|e| e.message).unwrap_or_default()),
        },
        CasResult::Error { error, .. } => format!("FEIL {}", error.message),
    }
}

/// Raden i et vellykket svar; panikker ved feil.
pub fn row(result: CasResult) -> CasRowDto {
    match result {
        CasResult::Ok { row } => *row,
        CasResult::Error { error, .. } => panic!("{error:?}"),
    }
}

/// Rad nummer `row` i modus «exact»; panikker om den ikke kan leses.
pub fn put_at(s: &mut Session, row: usize, text: &str) -> CasRowDto {
    match s.cas_eval(row, text, CasMode::Exact) {
        CasResult::Ok { row } => *row,
        CasResult::Error { error, .. } => panic!("{text}: {error:?}"),
    }
}

/// Som `put_at`, på neste rad etter dem som finnes.
pub fn put(s: &mut Session, text: &str) -> CasRowDto {
    let n = s.cas_rows().len() + 1;
    put_at(s, n, text)
}

/// Raden etter at `before` er skrevet i en ny økt.
pub fn after(before: &[&str], text: &str) -> CasRowDto {
    let mut s = Session::new();
    for (i, line) in before.iter().enumerate() {
        put_at(&mut s, i + 1, line);
    }
    put_at(&mut s, before.len() + 1, text)
}

/// Utdatateksten til en rad; panikker om raden ikke har utdata.
pub fn answer(r: &CasRowDto) -> String {
    r.output.as_ref().map(|o| o.text.clone()).unwrap_or_else(|| panic!("{:?}", r.error))
}

/// Feilkoden til en rad.
pub fn code(row: &CasRowDto) -> Option<&str> {
    row.error.as_ref().map(|e| e.code.as_str())
}

/// Meldingen om at raden kom fra en figur.
pub fn mark(r: &CasRowDto) -> Option<String> {
    r.from_figure.as_ref().map(|m| m.message.clone())
}

/// Skriv en linje med glidere laget automatisk; panikker om den ikke går.
pub fn make(s: &mut Session, text: &str) {
    match s.eval_input_with(text, Sliders::Create) {
        InputResult::Ok { .. } => {}
        other => panic!("{text}: {other:?}"),
    }
}

// --- Innholdet i en `Session` ------------------------------------------------------------

pub fn session_on(kind: SurfaceKind) -> Session {
    let mut s = Session::new();
    s.set_surface(kind);
    s
}

pub fn objects(s: &Session) -> Objects {
    s.construction()
        .objects()
        .map(|o| (o.name.clone(), (format!("{:?}", o.kind), format!("{:?}", o.value))))
        .collect()
}

pub fn names(s: &Session) -> Vec<String> {
    s.construction().objects().map(|o| o.name.clone()).collect()
}

pub fn id(s: &Session, name: &str) -> u64 {
    s.construction().objects().find(|o| o.name == name).expect(name).id.0
}

pub fn inputs(s: &Session) -> Vec<String> {
    s.cas_rows().into_iter().map(|r| r.input).collect()
}

// --- Dokumentfiler -----------------------------------------------------------------------

/// `document.json` i en lagret fil.
pub fn read(path: &Path) -> Value {
    let mut archive = ZipArchive::new(Cursor::new(fs::read(path).unwrap())).unwrap();
    let mut text = String::new();
    archive.by_name("document.json").unwrap().read_to_string(&mut text).unwrap();
    serde_json::from_str(&text).unwrap()
}

/// Skriv en fil som bare har `document.json`.
pub fn write(path: &Path, document: &Value) {
    let mut zip = ZipWriter::new(Cursor::new(Vec::new()));
    zip.start_file("document.json", SimpleFileOptions::default()).unwrap();
    zip.write_all(document.to_string().as_bytes()).unwrap();
    fs::write(path, zip.finish().unwrap().into_inner()).unwrap();
}
