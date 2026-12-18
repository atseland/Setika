//! Filformatet `.setika`: en zip-fil med `document.json` og `README.txt`.
#![cfg_attr(
    target_arch = "wasm32",
    expect(unused_imports, reason = "i nettleseren skrives det ikke til disk (`web_files`)")
)]

use setika_expr::msg;
use std::borrow::Cow;
use std::fs::{self, File, OpenOptions};
use std::io::{self, Cursor, Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use serde::Deserialize;
use serde::de::IgnoredAny;
use serde_json::Value;
use zip::result::ZipError;
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipArchive, ZipWriter};

use crate::limits::{
    self, MAX_DOCUMENT_BYTES, MAX_FILE_BYTES, MAX_PYTHON_FILE_BYTES, MAX_PYTHON_IMAGE_BYTES,
    is_subtask_letter,
};
use crate::{DocError, Document, FormatVersion, PythonImage, PythonProgram, Task};

/// Filendelsen, uten punktum.
pub const FILE_EXTENSION: &str = "setika";

const DOCUMENT_ENTRY: &str = "document.json";
const README_ENTRY: &str = "README.txt";

/// Midlertidige filer eldre enn dette er etterlatt av en skriving som ble avbrutt.
const STALE_TEMP: Duration = Duration::from_secs(60 * 60);
/// Navnet på de midlertidige filene begynner og slutter slik.
const TEMP_PREFIX: &str = ".setika-";
const TEMP_SUFFIX: &str = ".tmp";
#[cfg(not(target_arch = "wasm32"))]
/// Lengste kjede av symbolske lenker som følges.
const MAX_LINKS: usize = 40;

fn archive_error(error: impl std::fmt::Display) -> DocError {
    DocError::Archive(error.to_string())
}

/// Pakk dokumentet som innholdet i en `.setika`-fil.
pub fn to_bytes(document: &Document) -> Result<Vec<u8>, DocError> {
    check_finite(document)?;
    limits::check_counts(document)?;
    // Filen merkes med formatet den faktisk skrives i, også om den kom fra en annen underversjon.
    let mut document = Cow::Borrowed(document);
    if document.format != FormatVersion::CURRENT {
        document.to_mut().format = FormatVersion::CURRENT;
    }
    let json = serde_json::to_vec(document.as_ref())?;
    limits::check_json(&json)?;

    let options = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);
    let mut zip = ZipWriter::new(Cursor::new(Vec::new()));
    let mut add = |name: &str, options: SimpleFileOptions, data: &[u8]| {
        zip.start_file(name, options).map_err(archive_error)?;
        zip.write_all(data).map_err(archive_error)
    };
    // Forklaringen skrives på språket dokumentet ble lagret med.
    let readme = msg!("file.readme").in_language(document.settings.language.code());
    add(README_ENTRY, options, readme.as_bytes())?;
    add(DOCUMENT_ENTRY, options, &json)?;
    for (index, task) in document.tasks.iter().enumerate() {
        let stored = options.compression_method(CompressionMethod::Stored);
        for (key, images) in &task.images {
            for (n, image) in images.iter().enumerate() {
                add(&Task::image_entry_name(index, key, n), stored, &image.png)?;
            }
        }
        for (key, program) in &task.python {
            add(&PythonProgram::entry_name(index, key), options, program.text.as_bytes())?;
            // PNG er allerede pakket; å pakke den en gang til koster tid og gir ingenting.
            let stored = options.compression_method(CompressionMethod::Stored);
            let images = program.run.iter().flat_map(|run| &run.images);
            for (n, image) in images.enumerate() {
                add(&PythonProgram::image_entry_name(index, key, n), stored, &image.png)?;
            }
        }
    }
    let bytes = zip.finish().map_err(archive_error)?.into_inner();
    check_file_size(bytes.len() as u64)?;
    Ok(bytes)
}

fn check_file_size(bytes: u64) -> Result<(), DocError> {
    if bytes > MAX_FILE_BYTES {
        return Err(DocError::TooLarge(msg!("file.fileTooLarge", max = MAX_FILE_BYTES >> 20)));
    }
    Ok(())
}

/// JSON har ikke NaN eller uendelig; de ville blitt til `null` og gitt en fil som ikke kan åpnes.
fn check_finite(document: &Document) -> Result<(), DocError> {
    document.tasks.iter().try_for_each(check_task_finite)
}

fn check_task_finite(task: &Task) -> Result<(), DocError> {
    for object in task.plane.objects.iter().chain(&task.space.objects) {
        let style = &object.style;
        if ![style.thickness, style.point_size, style.fill_opacity].iter().all(|v| v.is_finite()) {
            return Err(DocError::Invalid(msg!("file.styleNotFinite", name = &object.name)));
        }
    }
    let views = &task.views;
    let camera = views.view3d.camera;
    let mut numbers = vec![camera.azimuth, camera.elevation, camera.distance];
    numbers.extend(camera.target);
    for view in [&views.graphics, &views.graphics2] {
        let v = view.viewport;
        numbers.extend([v.xmin, v.xmax, v.ymin, v.ymax, view.ratio]);
    }
    numbers.extend(task.layout.panels.iter().map(|p| p.size));
    if numbers.iter().all(|v| v.is_finite()) {
        Ok(())
    } else {
        Err(DocError::Invalid(msg!("file.viewNotFinite")))
    }
}

/// Les en oppføring i arkivet; `None` når den ikke finnes.
fn read_entry(bytes: &[u8], name: &str, max: u64) -> Result<Option<Vec<u8>>, DocError> {
    check_file_size(bytes.len() as u64)?;
    let mut archive = ZipArchive::new(Cursor::new(bytes)).map_err(archive_error)?;
    let entry = match archive.by_name(name) {
        Ok(entry) => entry,
        Err(ZipError::FileNotFound) => return Ok(None),
        Err(error) => return Err(archive_error(error)),
    };
    let mut data = Vec::new();
    // Størrelsen i arkivet kan være usann, så lesingen stoppes ved grensen.
    entry.take(max + 1).read_to_end(&mut data).map_err(archive_error)?;
    if data.len() as u64 > max {
        return Err(DocError::TooLarge(msg!("file.entryTooLarge", name = name, max = max >> 20)));
    }
    Ok(Some(data))
}

/// Tolk innholdet i en `.setika`-fil.
pub fn from_bytes(bytes: &[u8]) -> Result<Document, DocError> {
    let json =
        read_entry(bytes, DOCUMENT_ENTRY, MAX_DOCUMENT_BYTES)?.ok_or(DocError::MissingDocument)?;
    limits::check_json(&json)?;
    // Formatet leses for seg. Gjeldende format tolkes rett til et dokument, uten å bygge hele
    // verditreet først.
    let head = match json.iter().find(|b| !b.is_ascii_whitespace()) {
        // Alt annet enn et objekt mangler formatet; en liste ville ellers blitt lest felt for felt.
        Some(b'{') => serde_json::from_slice::<Head>(&json)?,
        _ => {
            serde_json::from_slice::<IgnoredAny>(&json)?;
            Head { format: None }
        }
    };
    // Gjeldende versjon og nyere underversjoner leses; eldre og nyere hovedversjoner avvises her.
    format_version(head.format.as_ref())?;
    let mut document: Document = serde_json::from_slice(&json)?;
    read_python(bytes, &mut document)?;
    // Det som ikke kunne lagres igjen, avvises nå, ikke ved neste lagring (f.eks. et for langt
    // svar, som ikke skal kuttes).
    limits::check_counts(&document)?;
    Ok(document)
}

/// Fyll inn teksten i Python-programmene, bildene i siste kjøring og bildene i besvarelsen fra arkivet. Et program uten
/// oppføring er tomt og merkes `missing`, så appen kan si fra; en oppføring på null byte er et
/// tomt program. Et bilde som står i `document.json` uten oppføring, eller som ikke er en PNG,
/// avviser fila: et bilde skal aldri forsvinne uten at eleven får vite det.
fn read_python(bytes: &[u8], document: &mut Document) -> Result<(), DocError> {
    if document.tasks.iter().all(|task| task.python.is_empty() && task.images.is_empty()) {
        return Ok(());
    }
    let mut archive = ZipArchive::new(Cursor::new(bytes)).map_err(archive_error)?;
    // Alle bildene i fila får ikke pakkes ut til mer enn fila selv kan være.
    let mut image_budget = MAX_FILE_BYTES;
    for (index, task) in document.tasks.iter_mut().enumerate() {
        for (key, images) in &mut task.images {
            if !key.is_empty() && !is_subtask_letter(key) {
                return Err(DocError::Invalid(msg!("file.answerKeyInvalid", key = key)));
            }
            for (n, image) in images.iter_mut().enumerate() {
                let name = Task::image_entry_name(index, key, n);
                read_image(&mut archive, &name, &mut image_budget, image)?;
            }
            // Like bilder får hver sin id, som da de ble satt inn.
            for n in 0..images.len() {
                images[n].id = Task::answer_image_id(&images[..n], &images[n].id);
            }
        }
        for (key, program) in &mut task.python {
            // Nøkkelen blir en del av navnet; en som ikke er en bokstav, avvises av `check_counts`
            // etterpå, men skal aldri slå opp noe i arkivet.
            if !key.is_empty() && !is_subtask_letter(key) {
                return Err(DocError::Invalid(msg!("file.answerKeyInvalid", key = key)));
            }
            let name = PythonProgram::entry_name(index, key);
            match archive.by_name(&name) {
                Ok(entry) => {
                    let mut data = Vec::new();
                    entry
                        .take(MAX_PYTHON_FILE_BYTES + 1)
                        .read_to_end(&mut data)
                        .map_err(archive_error)?;
                    if data.len() as u64 > MAX_PYTHON_FILE_BYTES {
                        return Err(limits::python_too_large(index, key));
                    }
                    program.text = String::from_utf8(data)
                        .map_err(|_| DocError::Invalid(msg!("file.pythonNotText", name = &name)))?;
                }
                Err(ZipError::FileNotFound) => program.missing = true,
                Err(error) => return Err(archive_error(error)),
            }
            let Some(run) = &mut program.run else { continue };
            for (n, image) in run.images.iter_mut().enumerate() {
                let name = PythonProgram::image_entry_name(index, key, n);
                read_image(&mut archive, &name, &mut image_budget, image)?;
            }
        }
    }
    Ok(())
}

/// Les PNG-en `name` fra arkivet inn i `image`, innenfor det som er igjen av `budget`. Et bilde
/// som står i `document.json` uten oppføring, eller som ikke er en PNG, avviser fila.
fn read_image(
    archive: &mut ZipArchive<Cursor<&[u8]>>,
    name: &str,
    budget: &mut u64,
    image: &mut PythonImage,
) -> Result<(), DocError> {
    let entry = match archive.by_name(name) {
        Ok(entry) => entry,
        Err(ZipError::FileNotFound) => {
            return Err(DocError::Invalid(msg!("file.pythonImageMissing", name = name)));
        }
        Err(error) => return Err(archive_error(error)),
    };
    let room = (*budget).min(MAX_PYTHON_IMAGE_BYTES as u64);
    let mut data = Vec::new();
    entry.take(room + 1).read_to_end(&mut data).map_err(archive_error)?;
    if data.len() as u64 > room {
        let max = MAX_PYTHON_IMAGE_BYTES >> 20;
        return Err(DocError::TooLarge(msg!("file.entryTooLarge", name = name, max = max)));
    }
    *budget -= data.len() as u64;
    if !image.load_png(data) {
        return Err(DocError::Invalid(msg!("file.pythonImageNotPng", name = name)));
    }
    Ok(())
}

#[derive(Deserialize)]
struct Head {
    format: Option<Value>,
}

fn format_version(format: Option<&Value>) -> Result<FormatVersion, DocError> {
    let format = format.ok_or_else(|| DocError::Invalid(msg!("file.formatMissing")))?;
    let found = FormatVersion::deserialize(format)
        .map_err(|_| DocError::Invalid(msg!("file.formatUnreadable")))?;
    if found.major > FormatVersion::CURRENT.major {
        return Err(DocError::NewerVersion { found });
    }
    // Eldre filer leses ikke, heller ikke en eldre underversjon: alle kom før utgivelsen, så det
    // finnes ingen å ta vare på (brukerens valg 2026-12-10, docs/besvarelse.md P2), og en eldre
    // underversjon kan bety noe annet (i 3.6 var Python-programmet ikke et kart; E60 F7).
    if (found.major, found.minor) < (FormatVersion::CURRENT.major, FormatVersion::CURRENT.minor) {
        return Err(DocError::Invalid(msg!("file.formatTooOld", found = found.to_string())));
    }
    Ok(found)
}

/// Lagre dokumentet. En eksisterende fil blir enten helt erstattet eller stående urørt.
pub fn save(document: &Document, path: impl AsRef<Path>) -> Result<(), DocError> {
    write_atomic(path.as_ref(), &to_bytes(document)?)
}

/// Åpne en `.setika`-fil.
pub fn load(path: impl AsRef<Path>) -> Result<Document, DocError> {
    from_bytes(&read_file(path.as_ref())?)
}

fn read_file(path: &Path) -> Result<Vec<u8>, DocError> {
    let io_error = |source| DocError::Io { path: path.to_owned(), source };
    #[cfg(target_arch = "wasm32")]
    {
        check_file_size(crate::web_files::web::len(path).map_err(io_error)?)?;
        crate::web_files::read_up_to(path, MAX_FILE_BYTES).map_err(io_error)
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let file = File::open(path).map_err(io_error)?;
        // Størrelsen sjekkes før noe leses, og lesingen stoppes uansett ved grensen.
        check_file_size(file.metadata().map_err(io_error)?.len())?;
        let mut bytes = Vec::new();
        file.take(MAX_FILE_BYTES + 1).read_to_end(&mut bytes).map_err(io_error)?;
        check_file_size(bytes.len() as u64)?;
        Ok(bytes)
    }
}

/// Skriv en fil slik at den enten blir helt erstattet eller stående urørt: til en midlertidig
/// fil i samme mappe, som deretter får det endelige navnet. En symbolsk lenke følges, så den
/// blir stående, og en skrivebeskyttet fil erstattes ikke. I nettleseren blir filen en
/// nedlasting (`web_files`).
pub fn write_atomic(path: &Path, data: &[u8]) -> Result<(), DocError> {
    #[cfg(target_arch = "wasm32")]
    {
        crate::web_files::web::write(path, data);
        Ok(())
    }
    #[cfg(not(target_arch = "wasm32"))]
    write_to_disk(path, data)
}

#[cfg(not(target_arch = "wasm32"))]
fn write_to_disk(path: &Path, data: &[u8]) -> Result<(), DocError> {
    let io_error = |source| DocError::Io { path: path.to_owned(), source };
    let target = follow_links(path).map_err(io_error)?;
    if fs::metadata(&target).is_ok_and(|m| m.is_file() && m.permissions().readonly()) {
        let message = msg!("file.readOnly");
        return Err(io_error(io::Error::new(io::ErrorKind::PermissionDenied, message)));
    }
    let (temp, file) = create_temp(&target).map_err(io_error)?;
    let result = fill(file, &target, data).and_then(|()| fs::rename(&temp, &target));
    match result {
        Ok(()) => {
            sync_folder(&target);
            Ok(())
        }
        Err(error) => {
            // Den opprinnelige feilen er den som er verdt å melde.
            let _ = fs::remove_file(&temp);
            Err(io_error(error))
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
/// Stien en kjede av symbolske lenker ender i, også når fila ikke finnes ennå.
fn follow_links(path: &Path) -> io::Result<PathBuf> {
    let mut at = path.to_owned();
    for _ in 0..MAX_LINKS {
        if !fs::symlink_metadata(&at).is_ok_and(|m| m.file_type().is_symlink()) {
            return Ok(at);
        }
        let to = fs::read_link(&at)?;
        // En relativ lenke gjelder fra mappen den ligger i; `join` beholder en absolutt sti.
        at = at.parent().map_or_else(|| to.clone(), |folder| folder.join(&to));
    }
    Err(io::Error::other(msg!("file.linkLoop")))
}

#[cfg(not(target_arch = "wasm32"))]
/// Sørg for at navnebyttet er skrevet til disken. Ikke alle filsystemer støtter det, og fila er
/// uansett på plass.
fn sync_folder(target: &Path) {
    #[cfg(unix)]
    {
        let folder = target.parent().filter(|p| !p.as_os_str().is_empty());
        if let Ok(folder) = File::open(folder.unwrap_or(Path::new("."))) {
            let _ = folder.sync_all();
        }
    }
    #[cfg(not(unix))]
    let _ = target;
}

#[cfg(not(target_arch = "wasm32"))]
fn create_temp(path: &Path) -> io::Result<(PathBuf, File)> {
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    if path.file_name().is_none() {
        return Err(io::Error::new(io::ErrorKind::InvalidInput, msg!("file.noName")));
    }
    loop {
        let n = COUNTER.fetch_add(1, Ordering::Relaxed);
        // Kort navn, så lange filnavn ikke sprenger grensen i filsystemet.
        let temp =
            path.with_file_name(format!("{TEMP_PREFIX}{}-{n}{TEMP_SUFFIX}", std::process::id()));
        match OpenOptions::new().write(true).create_new(true).open(&temp) {
            Ok(file) => return Ok((temp, file)),
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {}
            Err(error) => return Err(error),
        }
    }
}

/// Er `name` slik `create_temp` lager dem: `.setika-<prosess>-<nummer>.tmp`? Strengt, så en fil
/// brukeren selv har laget, aldri regnes med.
fn is_temp_name(name: &str) -> bool {
    let digits = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit());
    name.strip_prefix(TEMP_PREFIX)
        .and_then(|rest| rest.strip_suffix(TEMP_SUFFIX))
        .and_then(|ids| ids.split_once('-'))
        .is_some_and(|(process, n)| digits(process) && digits(n))
}

/// Fjern midlertidige filer etter skrivinger som ble avbrutt (krasj eller strømbrudd mellom
/// opprettelsen og navnebyttet). Kalles for appens datamappe og for mappen et dokument lagres til
/// eller åpnes fra, så en etterlatt fil ikke blir liggende synlig i OneDrive. Bare vanlige filer
/// med nøyaktig navnet `create_temp` lager og som er over en time gamle, fjernes: en nyere fil kan
/// være en skriving som pågår i en annen kjøring.
pub fn remove_stale_temp_files(folder: &Path) {
    let Ok(entries) = fs::read_dir(folder) else { return };
    for entry in entries.flatten() {
        let name = entry.file_name();
        if !name.to_str().is_some_and(is_temp_name) {
            continue;
        }
        let Ok(meta) = entry.metadata() else { continue };
        // `DirEntry::metadata` følger ikke lenker, så en lenke er ikke en vanlig fil her.
        let old = meta.modified().is_ok_and(|t| t.elapsed().is_ok_and(|age| age > STALE_TEMP));
        if meta.is_file() && old {
            let _ = fs::remove_file(entry.path());
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn fill(mut file: File, target: &Path, data: &[u8]) -> io::Result<()> {
    // Behold rettighetene til filen som erstattes.
    if let Ok(existing) = fs::metadata(target) {
        file.set_permissions(existing.permissions())?;
    }
    file.write_all(data)?;
    file.sync_all()
}
