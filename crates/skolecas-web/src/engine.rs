//! Det JavaScript ser av motoren (`wasm-bindgen`).

use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use js_sys::{Array, Int32Array, Object, Reflect, Uint8Array};
use serde_json::{Value, json};
use skolecas_api::rpc::{self, FileChooser, lock};
use skolecas_api::{ErrorDto, Host, msg};
use wasm_bindgen::prelude::*;

/// Filen brukeren valgte, ligger her mens filkommandoen kjører.
const CHOSEN: &str = "/valgt";
/// Det filkommandoene lagrer, skrives hit og lastes ned.
const SAVED: &str = "/lagret";

thread_local! {
    /// Én motor per worker, uten datamappe: ingenting skrives utenom det brukeren laster ned.
    static HOST: Mutex<Host> = Mutex::new(Host::new(None));
    /// Jobben siden har avbrutt (`Int32Array` over en SharedArrayBuffer).
    static CANCEL: RefCell<Option<Int32Array>> = const { RefCell::new(None) };
}

/// Filvelgeren i nettleseren: siden har alt vist velgeren før kallet. Lagring blir nedlasting med
/// det foreslåtte navnet; nettleseren spør selv hvor, eller legger filen i nedlastingsmappen.
struct Chooser(Option<PathBuf>);

impl FileChooser for Chooser {
    fn open_path(&self) -> Option<PathBuf> {
        self.0.clone()
    }

    fn save_path(&self, suggested: &str) -> Option<PathBuf> {
        Some(Path::new(SAVED).join(Path::new(suggested).file_name()?))
    }
}

fn raw(text: impl std::fmt::Display) -> ErrorDto {
    msg!("raw", text = text.to_string()).into()
}

fn reply(result: Result<Value, ErrorDto>) -> String {
    match result {
        Ok(value) => json!({ "ok": value }),
        Err(error) => json!({ "error": error }),
    }
    .to_string()
}

fn parse(args: &str) -> Result<Value, ErrorDto> {
    serde_json::from_str(args).map_err(raw)
}

fn js_error(error: impl std::fmt::Display) -> JsValue {
    JsValue::from_str(&error.to_string())
}

#[wasm_bindgen(start)]
fn start() {
    console_error_panic_hook::set_once();
}

/// Utfør en kommando. Svaret er `{"ok": …}` eller `{"error": …}`, som fra testserveren.
#[wasm_bindgen]
pub fn call(command: &str, args: &str) -> String {
    reply(parse(args).and_then(|args| {
        HOST.with(|host| match command {
            // Skallets kommandoer: nettleseren har ikke noe vindu å lukke (grensesnittet spør med
            // `beforeunload`).
            "check_before_closing" => Ok(Value::Null),
            "test_title" => Ok(json!(lock(host).title())),
            c => rpc::call_guarded(host, c, args),
        })
    }))
}

/// Utfør en filkommando. `name` og `bytes` er filen brukeren valgte (uten dem er velgeren
/// avbrutt). Svaret er `{ reply, files }`: `reply` som fra [`call`], og `files` det kommandoen
/// lagret, som `{ name, bytes }`.
#[wasm_bindgen]
pub fn call_file(
    command: &str,
    args: &str,
    name: Option<String>,
    bytes: Option<Vec<u8>>,
) -> Result<JsValue, JsValue> {
    let chosen = match (name, bytes) {
        (Some(name), Some(bytes)) => Path::new(&name).file_name().map(|file| {
            let path = Path::new(CHOSEN).join(file);
            skolecas_doc::web::put(path.clone(), bytes);
            path
        }),
        _ => None,
    };
    drop(skolecas_doc::web::take_written());
    let result = parse(args).and_then(|args| {
        HOST.with(|host| rpc::call_file(host, command, args, &Chooser(chosen.clone())))
    });
    if let Some(path) = &chosen {
        skolecas_doc::web::remove(path);
    }
    let files = Array::new();
    for (path, data) in skolecas_doc::web::take_written() {
        let file = Object::new();
        let name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
        Reflect::set(&file, &"name".into(), &name.into())?;
        Reflect::set(&file, &"bytes".into(), &Uint8Array::from(data.as_slice()).into())?;
        files.push(&file);
    }
    let out = Object::new();
    Reflect::set(&out, &"reply".into(), &reply(result).into())?;
    Reflect::set(&out, &"files".into(), &files.into())?;
    Ok(out.into())
}

/// Innholdsnummeret og om noe er ulagret, som tekst. Er den endret, gir [`snapshot`] noe nytt.
#[wasm_bindgen]
pub fn state() -> String {
    HOST.with(|host| {
        let host = lock(host);
        format!("{}:{}", host.document_revision(), host.dirty())
    })
}

/// Kopien [`restore`] bygger motoren opp igjen fra: `{ document, settings, dirty }`, med
/// dokumentet som innholdet i en `.skcas`-fil og innstillingene som JSON.
#[wasm_bindgen]
pub fn snapshot() -> Result<JsValue, JsValue> {
    HOST.with(|host| {
        let mut host = lock(host);
        let document = host.to_document().map_err(js_error)?;
        let bytes = skolecas_doc::to_bytes(&document).map_err(js_error)?;
        let settings = rpc::call(&mut host, "app_settings", json!({})).map_err(js_error)?;
        let out = Object::new();
        Reflect::set(&out, &"document".into(), &Uint8Array::from(bytes.as_slice()).into())?;
        Reflect::set(&out, &"settings".into(), &settings.to_string().into())?;
        Reflect::set(&out, &"dirty".into(), &host.dirty().into())?;
        Ok(out.into())
    })
}

/// Bygg motoren opp igjen fra en kopi fra [`snapshot`]. Svaret er som fra [`call`].
#[wasm_bindgen]
pub fn restore(document: &[u8], settings: &str) -> String {
    reply(HOST.with(|host| {
        let mut host = lock(host);
        let settings = parse(settings)?;
        rpc::call(&mut host, "set_app_settings", json!({ "settings": settings }))?;
        let document = skolecas_doc::from_bytes(document).map_err(raw)?;
        host.restore_copy(&document)?;
        Ok(Value::Null)
    }))
}

/// Les avbrudd fra `flag` (`Int32Array` over en SharedArrayBuffer, plass 0): siden skriver
/// nummeret på jobben som skal avbrytes, som `cancel_calculation` i appen.
#[wasm_bindgen]
pub fn set_cancel_flag(flag: Int32Array) {
    CANCEL.with(|c| *c.borrow_mut() = Some(flag));
    skolecas_api::set_cancel_probe(cancelled);
}

fn cancelled() -> u64 {
    CANCEL.with(|c| {
        let flag = c.borrow();
        let id = flag.as_ref().and_then(|f| js_sys::Atomics::load(f, 0).ok()).unwrap_or(0);
        u64::try_from(id).unwrap_or(0)
    })
}
