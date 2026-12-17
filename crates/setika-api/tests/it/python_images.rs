//! Figurer og turtle-tegningen fra siste kjøring (docs/besvarelse.md, B26): de lagres sammen med
//! kjøringen, under bokstaven den startet på, og følger utdatert-merket. Det som sjekkes mest, er at
//! et bilde aldri havner under feil bokstav, aldri står igjen fra en eldre kjøring og aldri
//! forsvinner uten feilkode.

use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

use crate::common::{put, refused, rpc};
use serde_json::{Value, json};
use setika_api::{DeliveryImage, DeliveryPython, Host};
use setika_doc::FormatVersion;

struct TempDir(PathBuf);

impl TempDir {
    fn new() -> Self {
        static COUNTER: AtomicU64 = AtomicU64::new(0);
        let n = COUNTER.fetch_add(1, Ordering::Relaxed);
        let path = std::env::temp_dir().join(format!("setika-pyimg-{}-{n}", std::process::id()));
        let _ = fs::remove_dir_all(&path);
        fs::create_dir_all(&path).unwrap();
        TempDir(path)
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// Hodet av en PNG (signatur og IHDR); Rust leser bare størrelsen derfra.
fn png(width: u32, height: u32) -> Vec<u8> {
    let mut png = vec![0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a, 0, 0, 0, 13];
    png.extend(b"IHDR");
    png.extend(width.to_be_bytes());
    png.extend(height.to_be_bytes());
    png.extend([8, 6, 0, 0, 0]);
    png
}

fn base64(bytes: &[u8]) -> String {
    const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::new();
    for chunk in bytes.chunks(3) {
        let mut block = [0u8; 3];
        block[..chunk.len()].copy_from_slice(chunk);
        let n = u32::from_be_bytes([0, block[0], block[1], block[2]]);
        for i in 0..4 {
            out.push(if i <= chunk.len() {
                char::from(ALPHABET[(n >> (18 - 6 * i) & 63) as usize])
            } else {
                '='
            });
        }
    }
    out
}

/// Et bilde slik panelet sender det: `width` skiller bildene fra hverandre.
fn image(width: u32, alt: &str) -> Value {
    json!({ "base64": base64(&png(width, 5)), "alt": alt })
}

fn set_code(host: &mut Host, letter: Option<&str>, text: &str) {
    rpc(host, "python_set_code", json!({ "letter": letter, "text": text }));
}

fn run(host: &mut Host, letter: Option<&str>, code: &str, output: &str, images: &[Value]) -> Value {
    let args = json!({ "letter": letter, "code": code, "output": output, "images": images });
    rpc(host, "python_set_run", args)
}

fn delivered(host: &mut Host) -> Vec<DeliveryPython> {
    rpc(host, "answer_attachments", json!({ "python": true }));
    host.delivery_view().unwrap().tasks[0].python.clone().expect("Python er lagt ved")
}

fn program<'a>(all: &'a [DeliveryPython], letter: Option<&str>) -> &'a DeliveryPython {
    all.iter().find(|p| p.letter.as_deref() == letter).expect("programmet er med")
}

fn widths(images: &[DeliveryImage]) -> Vec<u32> {
    images.iter().map(|i| i.width).collect()
}

/// Bildet med avtrykket `id`, slik grensesnittet henter det.
fn fetch(host: &mut Host, letter: Option<&str>, id: &str) -> Vec<u8> {
    let source = host.task_list().active;
    let reply =
        rpc(host, "answer_python_image", json!({ "source": source, "letter": letter, "id": id }));
    // `png()` over: base64 av hodet; sammenlignes som tekst.
    let text = reply["base64"].as_str().expect("base64").to_owned();
    text.into_bytes()
}

fn reopen(host: &mut Host, dir: &TempDir, name: &str) -> Host {
    let path = dir.0.join(name);
    host.save_to(path.clone()).unwrap();
    let mut other = Host::new(None);
    other.open(path).unwrap();
    other
}

#[test]
fn images_follow_the_run_through_save_open_and_a_new_run() {
    let dir = TempDir::new();
    let mut host = Host::new(None);
    set_code(&mut host, Some("b"), "plt.show()");
    // Før første kjøring er det ingen bilder.
    assert!(program(&delivered(&mut host), Some("b")).images.is_empty());
    let state =
        run(&mut host, Some("b"), "plt.show()", "", &[image(11, "Figur 1"), image(12, "Figur 2")]);
    assert_eq!(state, json!({ "ran": true, "outdated": false, "letter": "b" }));
    let v = delivered(&mut host);
    let b = program(&v, Some("b"));
    // I den rekkefølgen de ble laget; størrelsen er lest ut av PNG-en.
    assert_eq!(widths(&b.images), [11, 12]);
    assert_eq!((b.images[0].height, b.images[0].alt.as_str()), (5, "Figur 1"));
    assert_ne!(b.images[0].id, b.images[1].id);

    // Lagre og åpne på nytt: samme bilder under samme bokstav, byte for byte.
    let mut other = reopen(&mut host, &dir, "a.setika");
    let again = delivered(&mut other);
    assert_eq!(program(&again, Some("b")).images, b.images);
    let id = b.images[1].id.clone();
    assert_eq!(fetch(&mut other, Some("b"), &id), base64(&png(12, 5)).into_bytes());

    // Ny kjøring med ett bilde erstatter begge de gamle; med null bilder fjernes de.
    run(&mut other, Some("b"), "plt.show()", "", &[image(30, "Ny")]);
    assert_eq!(widths(&program(&delivered(&mut other), Some("b")).images), [30]);
    let source = other.task_list().active;
    let gone = json!({ "source": source, "letter": "b", "id": id });
    assert_eq!(refused(&mut other, "answer_python_image", gone), "python.imageGone");
    run(&mut other, Some("b"), "plt.show()", "tekst\n", &[]);
    assert!(program(&delivered(&mut other), Some("b")).images.is_empty());
    let mut third = reopen(&mut other, &dir, "b.setika");
    assert!(program(&delivered(&mut third), Some("b")).images.is_empty());
}

#[test]
fn each_letter_keeps_its_own_images_and_the_program_without_a_subtask_too() {
    let dir = TempDir::new();
    let mut host = Host::new(None);
    for (letter, width) in [(None, 21), (Some("a"), 22), (Some("b"), 23)] {
        set_code(&mut host, letter, "plt.show()");
        run(&mut host, letter, "plt.show()", "", &[image(width, "x")]);
    }
    // En ny kjøring av a rører ikke de andre.
    run(&mut host, Some("a"), "plt.show()", "", &[image(40, "x"), image(41, "x")]);
    let check = |v: &[DeliveryPython]| {
        assert_eq!(widths(&program(v, None).images), [21]);
        assert_eq!(widths(&program(v, Some("a")).images), [40, 41]);
        assert_eq!(widths(&program(v, Some("b")).images), [23]);
    };
    check(&delivered(&mut host));
    let mut other = reopen(&mut host, &dir, "bokstaver.setika");
    check(&delivered(&mut other));
}

#[test]
fn images_are_outdated_with_the_output_and_a_new_run_makes_them_fresh() {
    let mut host = Host::new(None);
    set_code(&mut host, None, "plt.show()");
    run(&mut host, None, "plt.show()", "", &[image(11, "x")]);
    let state = rpc(&mut host, "python_set_code", json!({ "text": "plt.plot()" }));
    assert_eq!(state, json!({ "ran": true, "outdated": true }));
    let v = delivered(&mut host);
    assert_eq!((v[0].outdated, widths(&v[0].images)), (true, vec![11]));
    // Å skrive i koden mange ganger beholder bildene (programmet endres på stedet).
    for n in 0..5 {
        set_code(&mut host, None, &format!("plt.plot({n})"));
    }
    assert_eq!(widths(&delivered(&mut host)[0].images), [11]);
    run(&mut host, None, "plt.plot(4)", "", &[image(12, "x")]);
    let v = delivered(&mut host);
    assert_eq!((v[0].outdated, widths(&v[0].images)), (false, vec![12]));
}

#[test]
fn a_run_over_the_limits_is_refused_whole_and_the_old_run_is_marked_outdated() {
    let mut host = Host::new(None);
    set_code(&mut host, None, "plt.show()");
    run(&mut host, None, "plt.show()", "gammel\n", &[image(11, "x")]);
    // For mange bilder.
    let many: Vec<Value> = (0..11).map(|n| image(20 + n, "x")).collect();
    let args = json!({ "code": "plt.show()", "output": "ny\n", "images": many });
    assert_eq!(refused(&mut host, "python_set_run", args), "python.tooManyImages");
    let v = delivered(&mut host);
    // Ingenting av den nye kjøringen er lagret, ikke engang utskriften; den gamle er utdatert.
    assert_eq!(v[0].output.as_ref().unwrap().head, ["gammel"]);
    assert_eq!(widths(&v[0].images), [11]);
    assert!(v[0].outdated);
    // For store bilder til sammen (to på 5 MiB).
    run(&mut host, None, "plt.show()", "", &[image(11, "x")]);
    let mut big = png(9, 9);
    big.resize(5 << 20, 0);
    let big = json!({ "base64": base64(&big), "alt": "" });
    let args = json!({ "code": "plt.show()", "output": "", "images": [big.clone(), big] });
    assert_eq!(refused(&mut host, "python_set_run", args), "python.imagesTooLarge");
    assert!(delivered(&mut host)[0].outdated);
    // Ikke en PNG, og ikke base64.
    run(&mut host, None, "plt.show()", "", &[image(11, "x")]);
    let junk =
        json!({ "base64": base64(b"GIF89a, men ikke en PNG, lang nok til hodet"), "alt": "" });
    let args = json!({ "code": "plt.show()", "output": "", "images": [junk] });
    assert_eq!(refused(&mut host, "python_set_run", args), "python.badImage");
    let args =
        json!({ "code": "plt.show()", "output": "", "images": [{ "base64": "%%%%", "alt": "" }] });
    assert_eq!(refused(&mut host, "python_set_run", args), "export.badBase64");
}

#[test]
fn the_images_move_with_the_program_when_the_subtask_is_renamed_and_back_on_undo() {
    let mut host = Host::new(None);
    put(&mut host.session, "c)");
    set_code(&mut host, Some("c"), "plt.show()");
    run(&mut host, Some("c"), "plt.show()", "", &[image(11, "x")]);
    let rename = |h: &mut Host, from: &str, to: &str| {
        rpc(h, "sheet_style", json!({ "range": from, "property": "rename", "value": to }))
    };
    assert!(rename(&mut host, "c", "b")["error"].is_null());
    let v = delivered(&mut host);
    assert_eq!(widths(&program(&v, Some("b")).images), [11]);
    assert!(host.session.undo());
    let v = delivered(&mut host);
    assert_eq!(widths(&program(&v, Some("c")).images), [11]);
}

#[test]
fn clearing_the_code_removes_the_images_and_other_tasks_keep_theirs() {
    let dir = TempDir::new();
    let mut host = Host::new(None);
    set_code(&mut host, Some("a"), "plt.show()");
    run(&mut host, Some("a"), "plt.show()", "", &[image(11, "x")]);
    rpc(&mut host, "task_add", json!({}));
    set_code(&mut host, Some("a"), "plt.show()");
    run(&mut host, Some("a"), "plt.show()", "", &[image(77, "andre")]);
    // Begge oppgavene bevarer bildene gjennom lagring og åpning, også den som er parkert.
    let mut other = reopen(&mut host, &dir, "to.setika");
    let doc = other.to_document().unwrap();
    let widths_in = |task: usize| -> Vec<u32> {
        doc.tasks[task].python["a"].run.as_ref().unwrap().images.iter().map(|i| i.width).collect()
    };
    assert_eq!((widths_in(0), widths_in(1)), (vec![11], vec![77]));
    // Tømmes koden, forsvinner programmet og bildene med det.
    set_code(&mut other, Some("a"), "");
    let doc = other.to_document().unwrap();
    assert_eq!(doc.tasks.iter().filter(|t| t.python.is_empty()).count(), 1);
}

/// En fil der bildet i kjøringen har et felt fra en nyere versjon (`senere`).
fn file_with_unknown_image_field(dir: &TempDir) -> PathBuf {
    use std::io::Write;
    use zip::write::SimpleFileOptions;
    let document = json!({
        "format": FormatVersion::CURRENT,
        "tasks": [{ "python": { "a": { "run": {
            "output": "1\n",
            "code": "x",
            "images": [{ "width": 7, "height": 5, "alt": "Figur 1", "senere": { "x": 1 } }],
        } } } }],
    });
    let mut zip = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    zip.start_file("document.json", SimpleFileOptions::default()).unwrap();
    zip.write_all(document.to_string().as_bytes()).unwrap();
    zip.start_file("python/1/a/main.py", SimpleFileOptions::default()).unwrap();
    zip.write_all(b"print(2)").unwrap();
    zip.start_file("python/1/a/figur-1.png", SimpleFileOptions::default()).unwrap();
    zip.write_all(&png(7, 5)).unwrap();
    let path = dir.0.join("ny.setika");
    fs::write(&path, zip.finish().unwrap().into_inner()).unwrap();
    path
}

/// Som [`file_with_unknown_image_field`], men med to like bilder som har hvert sitt felt.
fn file_with_two_equal_images(dir: &TempDir) -> PathBuf {
    use std::io::Write;
    use zip::write::SimpleFileOptions;
    let image = |n: u32| json!({ "width": 7, "height": 5, "alt": "Figur", "senere": { "nr": n } });
    let document = json!({
        "format": FormatVersion::CURRENT,
        "tasks": [{ "python": { "a": { "run": {
            "output": "1\n",
            "code": "x",
            "images": [image(1), image(2)],
        } } } }],
    });
    let mut zip = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    zip.start_file("document.json", SimpleFileOptions::default()).unwrap();
    zip.write_all(document.to_string().as_bytes()).unwrap();
    zip.start_file("python/1/a/main.py", SimpleFileOptions::default()).unwrap();
    zip.write_all(b"print(2)").unwrap();
    for n in 1..=2 {
        zip.start_file(format!("python/1/a/figur-{n}.png"), SimpleFileOptions::default()).unwrap();
        zip.write_all(&png(7, 5)).unwrap();
    }
    let path = dir.0.join("like.setika");
    fs::write(&path, zip.finish().unwrap().into_inner()).unwrap();
    path
}

// E60 F8: to like bilder i samme kjøring beholder hvert sitt felt fra en nyere versjon.
#[test]
fn two_equal_images_keep_their_own_unknown_fields() {
    let dir = TempDir::new();
    let mut host = Host::new(None);
    host.open(file_with_two_equal_images(&dir)).unwrap();
    run(&mut host, Some("a"), "print(2)", "2\n", &[image(7, "En"), image(7, "To")]);
    let images = saved_images(&mut host, &dir, "like-igjen.setika");
    assert_eq!(images[0]["senere"], json!({ "nr": 1 }), "{images}");
    assert_eq!(images[1]["senere"], json!({ "nr": 2 }), "{images}");
}

fn saved_images(host: &mut Host, dir: &TempDir, name: &str) -> Value {
    use std::io::Read;
    let saved = dir.0.join(name);
    host.save_to(saved.clone()).unwrap();
    let mut archive = zip::ZipArchive::new(fs::File::open(saved).unwrap()).unwrap();
    let mut json = String::new();
    archive.by_name("document.json").unwrap().read_to_string(&mut json).unwrap();
    let value: Value = serde_json::from_str(&json).unwrap();
    value["tasks"][0]["python"]["a"]["run"]["images"].clone()
}

#[test]
fn unknown_fields_on_an_image_survive_a_new_run_with_the_same_picture() {
    let dir = TempDir::new();
    let mut host = Host::new(None);
    host.open(file_with_unknown_image_field(&dir)).unwrap();
    // Samme program kjøres på nytt og gir de samme bytene (og en annen beskrivelse).
    run(&mut host, Some("a"), "print(2)", "2\n", &[image(7, "Figur 1 på nytt")]);
    let images = saved_images(&mut host, &dir, "samme.setika");
    assert_eq!(images[0]["alt"], "Figur 1 på nytt");
    assert_eq!(images[0]["senere"], json!({ "x": 1 }));

    // Et annet bilde er et annet innhold: feltet hører ikke til det.
    let mut other = Host::new(None);
    other.open(file_with_unknown_image_field(&dir)).unwrap();
    run(&mut other, Some("a"), "print(2)", "2\n", &[image(9, "Annet")]);
    let images = saved_images(&mut other, &dir, "annet.setika");
    assert_eq!(images[0]["width"], 9);
    assert!(images[0].get("senere").is_none(), "{images}");
}
