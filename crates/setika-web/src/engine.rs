//! Det JavaScript ser av motoren (`wasm-bindgen`).

use std::cell::RefCell;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use js_sys::{Array, Int32Array, Object, Reflect, Uint8Array};
use serde_json::{Value, json};
use setika_api::rpc::{self, FileChooser, lock};
use setika_api::{ErrorDto, Host, msg};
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

/// Filvelgeren i nettleseren: siden har alt vist velgeren før kallet. `open` er filen brukeren
/// valgte. `save` er navnet på filen brukeren valgte å lagre til (File System Access i Chromium);
/// siden skriver til den. Uten det blir lagring en nedlasting med det foreslåtte navnet, og
/// nettleseren spør selv hvor, eller legger filen i nedlastingsmappen.
struct Chooser {
    open: Option<PathBuf>,
    save: Option<String>,
}

impl FileChooser for Chooser {
    fn open_path(&self) -> Option<PathBuf> {
        self.open.clone()
    }

    fn save_path(&self, suggested: &str) -> Option<PathBuf> {
        let name = self.save.as_deref().unwrap_or(suggested);
        Some(Path::new(SAVED).join(Path::new(name).file_name()?))
    }
}

/// Siden fikk ikke skrevet dokumentet til filen brukeren valgte. Motoren har lagret (navnet og
/// «lagret»), men grensesnittet regner dokumentet som ulagret til en skriving lykkes
/// (`documentDirty` i `ui/src/document/files.ts`).
fn write_failed(args: &Value) -> Result<Value, ErrorDto> {
    let name = args["name"].as_str().unwrap_or_default().to_owned();
    // Uten grunn fikk siden ikke lov til å skrive.
    Err(match args["reason"].as_str() {
        Some(reason) => msg!("file.webWriteFailed", name = name, reason = reason.to_owned()),
        None => msg!("file.webWriteDenied", name = name),
    }
    .into())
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
            // Webappens egne, utenom kontrakten (`ui/src/web/engine.ts`): navnet lagringsdialogen
            // foreslår, og feilen når siden ikke fikk skrevet til filen brukeren valgte.
            "web_save_name" => Ok(json!(lock(host).suggested_file_name())),
            "web_write_failed" => write_failed(&args),
            c => rpc::call_guarded(host, c, args),
        })
    }))
}

/// Utfør en filkommando. `name` og `bytes` er filen brukeren valgte (uten dem er velgeren
/// avbrutt). `save_name` er navnet på filen brukeren valgte å lagre til, når siden skriver selv
/// (File System Access). Svaret er `{ reply, files }`: `reply` som fra [`call`], og `files` det
/// kommandoen lagret, som `{ name, bytes }`.
#[wasm_bindgen]
pub fn call_file(
    command: &str,
    args: &str,
    name: Option<String>,
    bytes: Option<Vec<u8>>,
    save_name: Option<String>,
) -> Result<JsValue, JsValue> {
    let chosen = match (name, bytes) {
        (Some(name), Some(bytes)) => Path::new(&name).file_name().map(|file| {
            let path = Path::new(CHOSEN).join(file);
            setika_doc::web::put(path.clone(), bytes);
            path
        }),
        _ => None,
    };
    drop(setika_doc::web::take_written());
    let result = parse(args).and_then(|args| {
        HOST.with(|host| {
            let chooser = Chooser { open: chosen.clone(), save: save_name };
            rpc::call_file(host, command, args, &chooser)
        })
    });
    if let Some(path) = &chosen {
        setika_doc::web::remove(path);
    }
    let files = Array::new();
    for (path, data) in setika_doc::web::take_written() {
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

/// Innholdsnummeret, om noe er ulagret, oppgaven som er valgt, appvalgene og
/// verktøybiblioteket, som tekst. Er den endret, gir [`snapshot`] noe nytt.
#[wasm_bindgen]
pub fn state() -> String {
    HOST.with(|host| {
        let host = lock(host);
        let mut settings = DefaultHasher::new();
        serde_json::to_string(&host.app_settings()).unwrap_or_default().hash(&mut settings);
        serde_json::to_string(&host.app_data_copy().ok()).unwrap_or_default().hash(&mut settings);
        // Utsnitt, kamera og paneler lagres i dokumentet uten å øke revisjonen.
        serde_json::to_string(&host.session.view_state()).unwrap_or_default().hash(&mut settings);
        format!(
            "{}:{}:{}:{}",
            host.document_revision(),
            host.dirty(),
            host.active_task_id(),
            settings.finish()
        )
    })
}

/// Er noe i dokumentet endret siden det ble lagret eller åpnet?
#[wasm_bindgen]
pub fn dirty() -> bool {
    HOST.with(|host| lock(host).dirty())
}

/// Id-en neste oppgave får, som tall i JavaScript. Siden følger den etter hvert kall, så en ny motor
/// også hopper over id-er som er gitt ut etter siste kopi.
#[wasm_bindgen]
pub fn task_mark() -> f64 {
    #[expect(clippy::cast_precision_loss, reason = "id-ene er små")]
    let mark = setika_api::task_id_mark() as f64;
    mark
}

/// Kopien [`restore`] bygger motoren opp igjen fra: `{ document, settings, extras, title, dirty,
/// active }`, med dokumentet som innholdet i en `.setika`-fil, innstillingene og appens
/// verktøybibliotek (`extras`) som JSON, dokumentets tittel (uten merke og appnavn) og plassen til
/// oppgaven som er valgt (id-grensen følger siden med hvert svar, [`task_mark`]). Lar dokumentet seg ikke lagre
/// (f.eks. over filgrensen), er svaret `{ error }` med motorens melding, og motoren er like hel. Et unntak
/// herfra er derfor en panic.
#[wasm_bindgen]
pub fn snapshot() -> Result<JsValue, JsValue> {
    HOST.with(|host| {
        let mut host = lock(host);
        let copy = host
            .to_document()
            .and_then(|document| {
                let bytes = setika_doc::to_bytes(&document).map_err(|e| e.message())?;
                Ok((bytes, document.metadata.title.clone()))
            })
            .map_err(ErrorDto::from)
            .and_then(|(bytes, title)| {
                let settings = rpc::call(&mut host, "app_settings", json!({}))?;
                let extras = host.app_data_copy().map_err(ErrorDto::from)?;
                Ok((bytes, title, settings, extras))
            });
        let out = Object::new();
        match copy {
            Ok((bytes, title, settings, extras)) => {
                Reflect::set(&out, &"document".into(), &Uint8Array::from(bytes.as_slice()).into())?;
                Reflect::set(&out, &"settings".into(), &settings.to_string().into())?;
                Reflect::set(&out, &"extras".into(), &extras.to_string().into())?;
                Reflect::set(&out, &"title".into(), &title.into())?;
                Reflect::set(&out, &"dirty".into(), &host.dirty().into())?;
                Reflect::set(&out, &"active".into(), &host.active_task_index().into())?;
                // Merket en kopi fra en eksamensprofil får (KR11): bare samme profil og samme
                // kandidatnummer får den tilbudt (`ui/src/web/persist.ts`).
                if let Some(profile) = host.exam_profile() {
                    let exam = Object::new();
                    Reflect::set(&exam, &"profile".into(), &profile.name().into())?;
                    Reflect::set(&exam, &"candidate".into(), &host.candidate().into())?;
                    Reflect::set(&out, &"exam".into(), &exam.into())?;
                }
            }
            Err(error) => {
                let error = serde_json::to_string(&error).map_err(js_error)?;
                Reflect::set(&out, &"error".into(), &error.into())?;
            }
        }
        Ok(out.into())
    })
}

/// Gi oppgavene id-er fra `next` og oppover, så ingen fra en tidligere motor brukes om igjen. Kalles
/// i en ny motor før noe annet, også når det ikke finnes noen kopi: den første oppgaven lages ved
/// første kall.
#[wasm_bindgen]
pub fn continue_task_ids(next: f64) {
    #[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "id-ene er små")]
    setika_api::continue_task_ids(next as u64);
}

/// Bygg motoren opp igjen fra en kopi fra [`snapshot`]: oppgave `active` velges. Svaret er som fra
/// [`call`].
#[wasm_bindgen]
pub fn restore(document: &[u8], settings: &str, extras: &str, active: usize) -> String {
    reply(HOST.with(|host| {
        let mut host = lock(host);
        let settings = parse(settings)?;
        let extras = parse(extras)?;
        rpc::call(&mut host, "set_app_settings", json!({ "settings": settings }))?;
        host.restore_app_data(&extras);
        let document = setika_doc::from_bytes(document).map_err(raw)?;
        host.restore_copy(&document)?;
        host.forget_changes_if_blank();
        // Finnes ikke plassen (skal ikke skje), står den første.
        let _ = host.select_task_index(active);
        Ok(Value::Null)
    }))
}

/// Lås motoren til eksamensprofilen `name` (`?profil=`, KR1). Kalles i hver ny motor før
/// [`restore`], så profilen følger fanen gjennom omstart og gjenoppretting. Svaret er som fra
/// [`call`]: eksamensstatusen, eller feilen når profilen ikke finnes.
#[wasm_bindgen]
pub fn set_profile(name: &str) -> String {
    reply(HOST.with(|host| {
        let status = lock(host).set_exam_profile(name)?;
        serde_json::to_value(status).map_err(raw)
    }))
}

/// Les avbrudd fra `flag` (`Int32Array` over en SharedArrayBuffer, plass 0): siden skriver
/// nummeret på jobben som skal avbrytes, som `cancel_calculation` i appen.
#[wasm_bindgen]
pub fn set_cancel_flag(flag: Int32Array) {
    CANCEL.with(|c| *c.borrow_mut() = Some(flag));
    setika_api::set_cancel_probe(cancelled);
}

fn cancelled() -> u64 {
    CANCEL.with(|c| {
        let flag = c.borrow();
        let id = flag.as_ref().and_then(|f| js_sys::Atomics::load(f, 0).ok()).unwrap_or(0);
        u64::try_from(id).unwrap_or(0)
    })
}
