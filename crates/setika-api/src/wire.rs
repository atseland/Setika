//! JSON inn og ut av kommandoene: argumentene leses og svaret pakkes på samme måte overalt.

use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::Value;
use setika_expr::{Message, msg};

use crate::errors::Reason;

/// Argumentene til en kommando.
pub(crate) fn arguments<T: DeserializeOwned>(args: Value) -> Result<T, Message> {
    serde_json::from_value(args).map_err(|e| msg!("rpc.arguments", reason = e.to_string()))
}

/// Svaret på en kommando. Grenen til hver kommando skriver typen (`reply::<CasResult>(…)`), så
/// kompilatoren sjekker at svaret har den, og kontrakttesten at det er typen
/// `tests/contract/signatures.rs` oppgir for grensesnittet.
pub(crate) fn reply<T: Serialize>(value: T) -> Result<Value, Message> {
    serde_json::to_value(value).map_err(Reason::reason)
}

/// Et tomt objekt, `{}`: svaret når kommandoen ikke har noe å si (`Record<string, never>` i
/// grensesnittet).
#[derive(Serialize)]
pub(crate) struct Empty {}
