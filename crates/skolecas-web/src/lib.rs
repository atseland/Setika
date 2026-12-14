//! Motoren som WebAssembly, for webappen (W1, `docs/webapp.md`). Den kjører i en Web Worker
//! (`ui/src/web/engine.worker.ts`) og tar imot de samme kommandoene som appen og testserveren:
//! [`call`] og [`call_file`] går til `skolecas_api::rpc` med JSON inn og ut.
//!
//! Det nettleseren gjør annerledes:
//! - **Filer:** filen brukeren valgte, sendes med kallet og legges der filkommandoen leser
//!   (`skolecas_doc::web`). Det kommandoen skrev, kommer tilbake i svaret og lastes ned, eller
//!   siden skriver det til filen brukeren valgte (File System Access i Chromium, `save_name`).
//! - **Avbryt:** siden skriver jobben som skal avbrytes i en SharedArrayBuffer
//!   ([`set_cancel_flag`]), og motoren leser den mens den regner.
//! - **Panic** stopper hele motoren (WebAssembly kan ikke rydde opp etter en). Workeren bygges da
//!   opp igjen fra siste kopi ([`snapshot`], [`restore`]).
//!
//! På skrivebordet er cratet tomt.
#![warn(clippy::unwrap_used, clippy::expect_used)]

#[cfg(target_arch = "wasm32")]
mod engine;
