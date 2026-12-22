//! Bilder satt inn i besvarelsen (D341): en bildepost per innsetting, under deloppgaven den hører
//! til, f.eks. grafikkfeltet fra sannsynlighetskalkulatoren. Bildene ligger i oppgaven
//! (`Task::images`, PNG i arkivet), utenfor angreloggen som tekstsvarene; besvarelsen viser dem
//! etter radene, og eleven kan slette dem der.
//!
//! Slik legger et panel inn et bilde: lag en PNG (f.eks. med `canvas.toBlob`), og kall
//! `answer_add_image` med `{ letter, base64, alt }` (`letter: null` uten deloppgave). Svaret er
//! bildets id. Rust-kode kaller [`Session::answer_add_image`] direkte.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use setika_doc::{
    MAX_ANSWER_IMAGES, MAX_FILE_BYTES, MAX_PYTHON_ALT_CHARS, MAX_PYTHON_IMAGE_BYTES, PythonImage,
    Task, is_subtask_letter,
};
use setika_expr::{Message, msg};

use super::delivery::DeliveryImage;
use crate::TaskList;
use crate::panels::python::PythonImageData;
use crate::render::base64;
use crate::wire::{arguments, reply};
use crate::{Host, Session};

/// Nøkkelen bildene til `letter` ligger under: bokstaven, eller `""` uten deloppgave.
fn image_key(letter: Option<&str>) -> Result<String, Message> {
    match letter {
        None => Ok(String::new()),
        Some(l) if is_subtask_letter(l) => Ok(l.to_owned()),
        Some(l) => Err(msg!("answer.badLetter", letter = l)),
    }
}

/// Et bilde som er lagt inn, slik svaret på `answer_add_image` gir det.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct AddedImage {
    pub id: String,
}

impl Session {
    /// Legg PNG-en `base64` inn sist i besvarelsen til `letter`, med beskrivelsen `alt` for
    /// skjermlesere. Gir bildets id. Avvises når det ikke er en PNG, når deloppgaven alt har
    /// [`MAX_ANSWER_IMAGES`] bilder, eller når bildene til sammen blir for store til å lagres.
    pub fn answer_add_image(
        &mut self,
        letter: Option<&str>,
        base64: &str,
        alt: &str,
    ) -> Result<String, Message> {
        let key = image_key(letter)?;
        let images = self.frame.images.get(&key).map_or(&[][..], Vec::as_slice);
        if images.len() >= MAX_ANSWER_IMAGES {
            return Err(msg!("answer.tooManyImages", max = MAX_ANSWER_IMAGES));
        }
        let used: usize = images.iter().map(|i| i.png.len()).sum();
        let too_large = || msg!("python.imagesTooLarge", max = MAX_PYTHON_IMAGE_BYTES >> 20);
        // Fire tegn base64 er tre byte; størrelsen sjekkes før noe pakkes ut.
        if used + base64.len() / 4 * 3 > MAX_PYTHON_IMAGE_BYTES + 3 {
            return Err(too_large());
        }
        let png = base64::decode(base64).ok_or_else(|| msg!("export.badBase64"))?;
        if used + png.len() > MAX_PYTHON_IMAGE_BYTES {
            return Err(too_large());
        }
        let alt = alt.chars().take(MAX_PYTHON_ALT_CHARS).collect();
        let mut image =
            PythonImage::from_png(png, alt).ok_or_else(|| msg!("answer.imageNotPng"))?;
        image.id = Task::answer_image_id(images, &image.id);
        let id = image.id.clone();
        self.frame.images.entry(key).or_default().push(image);
        self.frame_revision += 1;
        Ok(id)
    }

    /// Slett bildet `id` fra besvarelsen til `letter`. Et bilde som alt er borte, er ingen feil.
    pub fn answer_delete_image(&mut self, letter: Option<&str>, id: &str) -> Result<(), Message> {
        let key = image_key(letter)?;
        let Some(images) = self.frame.images.get_mut(&key) else { return Ok(()) };
        let Some(at) = images.iter().position(|i| i.id == id) else { return Ok(()) };
        images.remove(at);
        if images.is_empty() {
            self.frame.images.remove(&key);
        }
        self.frame_revision += 1;
        Ok(())
    }

    /// PNG-en til bildet `id` i besvarelsen til `letter`.
    pub fn answer_image(&self, letter: Option<&str>, id: &str) -> Result<PythonImageData, Message> {
        let key = image_key(letter)?;
        let image = self
            .frame
            .images
            .get(&key)
            .and_then(|images| images.iter().find(|i| i.id == id))
            .ok_or(msg!("python.imageGone"))?;
        Ok(PythonImageData { base64: base64::encode(&image.png) })
    }

    /// Byte oppgaven legger i fila utenom `document.json`: bildene i besvarelsen og Python-koden med
    /// figurene fra siste kjøring.
    fn archive_bytes(&self) -> usize {
        let answers = self.frame.images.values().flatten().map(|i| i.png.len());
        let python = self.frame.python.values().map(|p| {
            p.text.len() + p.run.iter().flat_map(|r| &r.images).map(|i| i.png.len()).sum::<usize>()
        });
        answers.chain(python).sum()
    }

    /// Bildene i besvarelsen til `letter` (`None`: uten deloppgave), i den rekkefølgen de kom.
    pub(crate) fn answer_images(&self, letter: Option<&str>) -> Vec<DeliveryImage> {
        self.frame
            .images
            .get(letter.unwrap_or(""))
            .into_iter()
            .flatten()
            .map(|image| DeliveryImage {
                id: image.id.clone(),
                width: image.width,
                height: image.height,
                alt: image.alt.clone(),
            })
            .collect()
    }
}

#[derive(Deserialize)]
struct AddImage {
    /// Oppgaven; `None` er den valgte.
    #[serde(default)]
    source: Option<u64>,
    letter: Option<String>,
    base64: String,
    #[serde(default)]
    alt: String,
}

#[derive(Deserialize)]
struct ImageRef {
    #[serde(default)]
    source: Option<u64>,
    letter: Option<String>,
    id: String,
}

pub(crate) fn rpc(host: &mut Host, command: &str, args: Value) -> Result<Value, Message> {
    match command {
        "answer_add_image" => {
            let a: AddImage = arguments(args)?;
            // Fila har en grense for hele dokumentet; et bilde som sprenger den, kunne ikke lagres.
            // Fire tegn base64 er tre byte.
            let stored: usize = host.sessions().map(|(_, s)| s.archive_bytes()).sum();
            if (stored + a.base64.len() / 4 * 3) as u64 > MAX_FILE_BYTES {
                return Err(msg!("answer.fileFull", max = MAX_FILE_BYTES >> 20));
            }
            let session = host.session_by_id_mut(a.source)?;
            let id = session.answer_add_image(a.letter.as_deref(), &a.base64, &a.alt)?;
            reply::<AddedImage>(AddedImage { id })
        }
        "answer_delete_image" => {
            let a: ImageRef = arguments(args)?;
            host.session_by_id_mut(a.source)?.answer_delete_image(a.letter.as_deref(), &a.id)?;
            reply::<TaskList>(host.task_list())
        }
        "answer_image" => {
            let a: ImageRef = arguments(args)?;
            reply::<PythonImageData>(
                host.session_by_id(a.source)?.answer_image(a.letter.as_deref(), &a.id)?,
            )
        }
        other => Err(msg!("rpc.unknownCommand", name = other)),
    }
}
