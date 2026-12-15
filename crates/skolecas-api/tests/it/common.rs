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

/// En ny økt som viser ti gjeldende siffer (motorens egen visning), for tester der presisjonen er
/// poenget. Appens standard er tre desimaler (2026-12-15).
pub fn ten_digits() -> Session {
    let mut s = Session::new();
    let mut settings = s.settings();
    settings.rounding =
        skolecas_doc::Rounding { mode: skolecas_doc::RoundingMode::SignificantFigures, digits: 10 };
    s.set_settings(settings);
    s
}

/// Som [`ten_digits`], på flaten `kind`.
pub fn ten_digits_on(kind: SurfaceKind) -> Session {
    let mut s = ten_digits();
    s.set_surface(kind);
    s
}

/// Som [`ten_digits`], for en vert.
pub fn ten_digits_host() -> Host {
    let mut host = Host::new(None);
    let mut settings = rpc(&mut host, "view_state", json!({}))["settings"].clone();
    settings["rounding"] = json!({ "mode": "significantFigures", "digits": 10 });
    rpc(&mut host, "set_settings", json!({ "settings": settings }));
    host
}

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

/// Skriv en linje som ny rad nederst i CAS-loggen; gir objektet raden laget (raden navngir det,
/// ellers det nyeste), eller feilen på raden.
pub fn eval(s: &mut Session, text: &str) -> InputResult {
    eval_with(s, text, Sliders::Reject)
}

/// Som `eval`; med `Sliders::Create` får navn som ikke er definert, felles glidere (`a := 1`
/// i rader før raden), slik eleven kan lage dem selv.
pub fn eval_with(s: &mut Session, text: &str, sliders: Sliders) -> InputResult {
    let len = s.cas_rows().len();
    let first = eval_once(s, text, sliders == Sliders::Create);
    // Glidere som eleven lager selv (`a := 1`, rader før raden): de er felles for alle rader.
    // «Lag glidere» på raden gir derimot glidere bare raden eier (G1, `row_sliders`).
    if sliders == Sliders::Create
        && let InputResult::Error { error, .. } = &first
        && let Some(names) = undefined_in(error)
    {
        if s.cas_rows().len() > len {
            s.cas_delete(len + 1);
        }
        global_sliders(s, names);
        return eval_once(s, text, sliders == Sliders::Create);
    }
    first
}

/// Skriv raden `text` på plass `at` og vis den; navn som ikke er definert, blir felles glidere
/// (rader før raden). Raden flyttes ned når den må skrives på nytt.
pub fn show_globals(s: &mut Session, at: usize, text: &str) -> CasResult {
    let shown = s.cas_show_with(at, true, Sliders::Reject);
    if let CasResult::Error { error, .. } = &shown
        && let Some(names) = undefined_in(error)
    {
        s.cas_delete(at);
        global_sliders(s, names);
        let at = s.cas_rows().len() + 1;
        s.cas_eval(at, text, CasMode::Exact);
        return s.cas_show_with(at, true, Sliders::Reject);
    }
    shown
}

fn undefined_in(error: &skolecas_api::ErrorDto) -> Option<Vec<String>> {
    if !error.code.starts_with("geo.undefinedName") {
        return None;
    }
    let Some(skolecas_expr::Param::List(names)) = error.params.get("names") else { return None };
    Some(
        names
            .iter()
            .filter_map(|n| match n {
                skolecas_expr::Param::Text(t) => Some(t.clone()),
                _ => None,
            })
            .collect(),
    )
}

fn global_sliders(s: &mut Session, names: Vec<String>) {
    for name in names {
        let next = s.cas_rows().len() + 1;
        s.cas_eval(next, &format!("{name} := 1"), CasMode::Exact);
        s.cas_show_with(next, true, Sliders::Reject);
    }
}

fn eval_once(s: &mut Session, text: &str, reshow: bool) -> InputResult {
    let before: Vec<u64> = s.objects().iter().map(|o| o.id).collect();
    let at = s.cas_rows().len() + 1;
    let row = match s.cas_eval(at, text, CasMode::Exact) {
        CasResult::Ok { row } => *row,
        CasResult::Error { error, start, end } => return InputResult::Error { error, start, end },
    };
    if let Some(error) = row.error {
        return InputResult::Error { error, start: 0, end: text.encode_utf16().count() };
    }
    // En rad som bare gir et tall eller en verdi, har ikke tegnet noe ennå: øyet viser den.
    let mut row = row;
    // En rad som alt er vist, vises på nytt med `Create` når `eval_with` fikk det valget; navn som
    // ikke er definert, er da alt gjort til felles glidere.
    if row.object.is_none() || reshow {
        let how = if row.object.is_some() { Sliders::Create } else { Sliders::Reject };
        row = match s.cas_show_with(at, true, how) {
            CasResult::Ok { row } => *row,
            CasResult::Error { error, start, end } => {
                return InputResult::Error { error, start, end };
            }
        };
    }
    let now = s.objects();
    let made = now
        .iter()
        .find(|o| row.object == Some(o.id))
        .or_else(|| now.iter().rev().find(|o| !before.contains(&o.id)));
    match made {
        Some(object) => InputResult::Ok { object: Box::new(object.clone()) },
        None => panic!("{text}: raden laget ikke noe objekt: {row:?}"),
    }
}

/// Slett objektet ved å slette raden som viser det, med alt som bygger på det. `false` når
/// ingen rad viser objektet.
pub fn delete_object(s: &mut Session, id: u64) -> bool {
    let row = s.cas_rows().iter().find(|r| r.object == Some(id)).map(|r| r.row);
    row.is_some_and(|row| s.cas_delete(row))
}

/// Raden som viser objektet `id`.
pub fn row_of(s: &Session, id: u64) -> usize {
    s.cas_rows().iter().find(|r| r.object == Some(id)).map(|r| r.row).expect("raden til objektet")
}

/// Som `eval` for en `Host`; gir id-en til objektet raden laget.
pub fn input(host: &mut Host, text: &str) -> u64 {
    match eval(&mut host.session, text) {
        InputResult::Ok { object } => object.id,
        other => panic!("{text}: {other:?}"),
    }
}

/// `eval` som svaret kommandoen ga før: InputResult som JSON.
pub fn eval_json(host: &mut Host, text: &str) -> Value {
    to_value(eval(&mut host.session, text)).unwrap()
}

// --- CAS-rader i en `Session` ------------------------------------------------------------

/// Radene som tekstene gir, i rekkefølge fra rad 1 i modus «exact»; gir utdataene til den
/// siste raden, eller `ERR <kode>` når raden har en feil. Panikker om en rad ikke kan leses.
pub fn run_rows(rows: &[&str]) -> String {
    let mut session = ten_digits();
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
    let mut s = ten_digits();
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
    let mut s = ten_digits();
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
    match eval_with(s, text, Sliders::Create) {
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
