//! Eksport: grafikkvisningen som SVG og PNG, CAS-radene som Markdown og objektene som CSV.
//! Filer skrives bare dit brukeren velger i filvelgeren.

use crate::render::base64;
use setika_expr::Message;
use setika_expr::msg;
use std::sync::Mutex;

use serde::Deserialize;
use serde_json::Value;
use setika_doc::{export_cas_rows_markdown, export_objects_csv};

use crate::dto::ResultLine;
use crate::render::svg;
use crate::rpc::{FileChooser, lock};
use crate::storage::deep;
use crate::storage::files::Done;
use crate::storage::files::done;
use crate::wire::arguments;
use crate::{Host, Session, Viewport};

/// Største bilde som lages, i piksler per side.
const MAX_PIXELS: f64 = 16_384.0;
const PNG_MAGIC: &[u8] = b"\x89PNG\r\n\x1a\n";
/// Grensene for en PDF av sidebilder: antall sider og bildene til sammen, i MiB.
const MAX_PDF_PAGES: usize = 100;
const MAX_PDF_MIB: usize = 40;
/// A4 i punkt (1/72 tomme).
const A4: (f64, f64) = (595.276, 841.89);

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ImageRequest {
    pub view: String,
    pub viewport: Viewport,
    #[serde(default = "one")]
    pub scale: f64,
    #[serde(default)]
    pub transparent: bool,
}

fn one() -> f64 {
    1.0
}

#[derive(Deserialize)]
struct Written {
    format: crate::ProtocolFormat,
    #[serde(default)]
    language: crate::Language,
}

#[derive(Deserialize)]
struct Png {
    /// Bildet som base64.
    data: String,
    // 3D-bildet kommer direkte fra lerretet, uten en 2D-forespørsel.
    request: Option<ImageRequest>,
}

/// Ukomprimert UTF-8 i en iTXt-blokk rett etter PNG-overskriften (IHDR).
pub(crate) fn describe_png(mut png: Vec<u8>, description: &str) -> Vec<u8> {
    if png.get(8..16) != Some(b"\0\0\0\rIHDR") || png.len() < 45 {
        return png;
    }
    let mut chunk = b"iTXtDescription\0\0\0\0\0".to_vec();
    chunk.extend(description.bytes().filter(|b| *b != 0));
    let length = ((chunk.len() - 4) as u32).to_be_bytes();
    chunk.extend(crc32fast::hash(&chunk).to_be_bytes());
    png.splice(33..33, length.into_iter().chain(chunk));
    png
}

impl Session {
    /// Grafikkvisningen som SVG.
    pub fn export_svg(&self, request: &ImageRequest) -> Result<String, Message> {
        let vp = &request.viewport;
        let scale = request.scale;
        let size = |px: f64| px.is_finite() && px >= 1.0 && px * scale <= MAX_PIXELS;
        if !(scale.is_finite() && scale > 0.0 && size(vp.width_px) && size(vp.height_px)) {
            return Err(msg!("export.badSize"));
        }
        let list = self.draw_list(&request.view, vp);
        if list.items.is_empty() && !crate::render::grid::drawable(vp) {
            return Err(msg!("anim.badViewport"));
        }
        let mut image = svg::render(&list, vp, scale, request.transparent);
        let text = self.a11y_view(&request.view, vp, self.language).summary;
        if let Some(end) = image.find('>') {
            image.insert_str(end + 1, &format!("<desc>{}</desc>", svg::escape(&text)));
        }
        Ok(image)
    }

    /// CAS-radene på den valgte flaten som Markdown-tabeller, med deloppgavemerkene som
    /// overskrifter.
    pub fn export_markdown(&self) -> Result<String, Message> {
        let shown = self.cas_rows();
        let more: Vec<Vec<String>> =
            shown.iter().map(|r| r.result.iter().skip(1).map(marked_line).collect()).collect();
        let rounded: Vec<bool> =
            shown.iter().map(|r| r.result.first().is_some_and(lacks_mark)).collect();
        let (marks, subtasks): (Vec<Option<Message>>, Vec<Option<String>>) =
            shown.into_iter().map(|r| (r.from_figure.map(Message::from), r.subtask)).unzip();
        let document = self.to_task()?;
        let rows = &crate::storage::document::content(&document, self.selected_surface()).cas_rows;
        Ok(export_cas_rows_markdown(rows, &rounded, &more, &marks, &subtasks, self.language))
    }

    /// Objektene på den valgte flaten som CSV.
    pub fn export_csv(&self) -> Result<String, Message> {
        let document = self.to_task()?;
        Ok(export_objects_csv(
            &crate::storage::document::content(&document, self.selected_surface()).objects,
        ))
    }
}

/// Er svarlinja avrundet uten at `≈` står i selve teksten (`x ≈ 1.414`)?
fn lacks_mark(line: &ResultLine) -> bool {
    line.shown_approximate() && !line.value.text.contains(" ≈ ")
}

/// Svarlinja med `≈` når den er avrundet, som i raden: `0.693` alene ville sett eksakt ut (D374).
fn marked_line(line: &ResultLine) -> String {
    let text = &line.value.text;
    if lacks_mark(line) { format!("≈ {text}") } else { text.clone() }
}

fn graphic_pdf(bytes: &[u8], summary: &str) -> Option<Vec<u8>> {
    use lopdf::{Document, Object, Stream, dictionary};
    let w = u32::from_be_bytes(bytes.get(16..20)?.try_into().ok()?);
    let h = u32::from_be_bytes(bytes.get(20..24)?.try_into().ok()?);
    if w.checked_mul(h)? > 64_000_000 || f64::from(w.max(h)) > MAX_PIXELS {
        return None;
    }
    let pix = tiny_skia::Pixmap::decode_png(bytes).ok()?;
    let rgb = pix
        .pixels()
        .iter()
        .flat_map(|p| {
            let bg = 255 - p.alpha();
            [p.red() + bg, p.green() + bg, p.blue() + bg]
        })
        .collect();
    let mut doc = Document::with_version("1.5");
    let pages = doc.new_object_id();
    let image = doc.add_object(Stream::new(
        dictionary! {
        "Type"=>"XObject","Subtype"=>"Image","Width"=>i64::from(w),"Height"=>i64::from(h),
        "ColorSpace"=>"DeviceRGB","BitsPerComponent"=>8,"Alt"=>lopdf::text_string(summary)
        },
        rgb,
    ));
    let scale = 842.0 / f64::from(w.max(h));
    let (x, y) = (f64::from(w) * scale, f64::from(h) * scale);
    let content = doc.add_object(Stream::new(
        dictionary! {},
        format!("q {x:.5} 0 0 {y:.5} 0 0 cm /Graph Do Q").into_bytes(),
    ));
    let page = doc.add_object(dictionary! {"Type"=>"Page","Parent"=>pages,"Contents"=>content,
    "MediaBox"=>vec![0.into(),0.into(),Object::from(x),Object::from(y)],
    "Resources"=>dictionary!{"XObject"=>dictionary!{"Graph"=>image}}});
    doc.objects
        .insert(pages, dictionary! {"Type"=>"Pages","Kids"=>vec![page.into()],"Count"=>1}.into());
    let root = doc.add_object(dictionary! {"Type"=>"Catalog","Pages"=>pages});
    doc.trailer.set("Root", root);
    doc.compress();
    let mut output = Vec::new();
    doc.save_to(&mut output).ok()?;
    Some(output)
}

/// Besvarelsen som PDF uten utskrift: én A4-side per JPEG (base64), i hel størrelse. JPEG-en legges
/// inn som den er (`DCTDecode`). Et tomt bilde er en side grensesnittet ikke fikk tegnet.
pub(crate) fn pages_pdf(images: &[String]) -> Result<Vec<u8>, Message> {
    use lopdf::{Document, Object, Stream, dictionary};
    let size: usize = images.iter().map(|i| i.len() / 4 * 3).sum();
    if images.len() > MAX_PDF_PAGES || size > MAX_PDF_MIB << 20 {
        return Err(msg!("export.pdfTooLarge", pages = MAX_PDF_PAGES, mib = MAX_PDF_MIB));
    }
    if images.is_empty() {
        return Err(msg!("export.badPageImage"));
    }
    let mut doc = Document::with_version("1.5");
    let pages = doc.new_object_id();
    let mut kids: Vec<Object> = Vec::with_capacity(images.len());
    for (at, data) in images.iter().enumerate() {
        if data.is_empty() {
            return Err(msg!("export.blankPage", page = at + 1));
        }
        let bytes = image_bytes(data)?;
        let (width, height, color) =
            jpeg_info(&bytes).ok_or_else(|| msg!("export.badPageImage"))?;
        let image = doc.add_object(Stream::new(
            dictionary! {
                "Type" => "XObject", "Subtype" => "Image", "Width" => i64::from(width),
                "Height" => i64::from(height), "ColorSpace" => color, "BitsPerComponent" => 8,
                "Filter" => "DCTDecode"
            },
            bytes,
        ));
        let content = doc.add_object(Stream::new(
            dictionary! {},
            format!("q {} 0 0 {} 0 0 cm /Page Do Q", A4.0, A4.1).into_bytes(),
        ));
        let page = doc.add_object(dictionary! {
            "Type" => "Page", "Parent" => pages, "Contents" => content,
            "MediaBox" => vec![0.into(), 0.into(), Object::Real(A4.0), Object::Real(A4.1)],
            "Resources" => dictionary! { "XObject" => dictionary! { "Page" => image } }
        });
        kids.push(page.into());
    }
    let count = kids.len() as i64;
    doc.objects
        .insert(pages, dictionary! {"Type" => "Pages", "Kids" => kids, "Count" => count}.into());
    let root = doc.add_object(dictionary! {"Type" => "Catalog", "Pages" => pages});
    doc.trailer.set("Root", root);
    doc.compress();
    let mut output = Vec::new();
    doc.save_to(&mut output).map_err(|e| msg!("export.pdfFailed", text = e.to_string()))?;
    Ok(output)
}

/// Bredde, høyde og fargerom lest fra JPEG-ens rammehode (SOF0–SOF2), eller `None` for alt annet
/// enn en hel 8-bits grå- eller fargejpeg: rammehodet, så bildedata (SOS) og slutten (EOI). Bildet
/// dekodes ikke, så en JPEG kuttet etter rammehodet ville ellers gitt en tom side (E87 (2)).
fn jpeg_info(bytes: &[u8]) -> Option<(u16, u16, &'static str)> {
    if !bytes.ends_with(&[0xff, 0xd9]) {
        return None;
    }
    let mut rest = bytes.strip_prefix(&[0xff, 0xd8])?;
    let mut frame = None;
    loop {
        let &[0xff, marker, high, low, ..] = rest else {
            return None;
        };
        let length = usize::from(u16::from_be_bytes([high, low]));
        if (0xc0..=0xc2).contains(&marker) {
            let &[8, h1, h2, w1, w2, components, ..] = rest.get(4..)? else {
                return None;
            };
            let (width, height) = (u16::from_be_bytes([w1, w2]), u16::from_be_bytes([h1, h2]));
            let color = match components {
                1 => "DeviceGray",
                3 => "DeviceRGB",
                _ => return None,
            };
            if width == 0 || height == 0 {
                return None;
            }
            frame = Some((width, height, color));
        }
        // Bildedataene kommer etter rammehodet, og må være der før slutten.
        if marker == 0xda {
            let data = rest.get(2 + length..)?;
            return frame.filter(|_| data.len() > 2);
        }
        rest = rest.get(2 + length..)?;
    }
}

#[test]
fn single_graph_page() {
    let png = tiny_skia::Pixmap::new(40, 20).unwrap().encode_png().unwrap();
    let pdf = graphic_pdf(&png, "Øvelse").unwrap();
    let doc = lopdf::Document::load_mem(&pdf).unwrap();
    assert_eq!(doc.get_pages().len(), 1);
}

fn image_bytes(data: &str) -> Result<Vec<u8>, Message> {
    base64::decode(data).ok_or_else(|| msg!("export.badBase64"))
}

/// Eksporten til `command`. Innholdet lages før filvelgeren vises.
pub(crate) fn call_file(
    host: &Mutex<Host>,
    command: &str,
    args: Value,
    chooser: &dyn FileChooser,
) -> Result<Done, Message> {
    let extension = match command {
        "export_svg" => "svg",
        "export_graphic_pdf" => "pdf",
        "export_png" => "png",
        "export_markdown" => "md",
        "export_csv" => "csv",
        "exam_save_log" => "txt",
        "export_protocol" => arguments::<Written>(args.clone())?.format.extension(),
        other => return Err(msg!("rpc.unknownFileCommand", name = other)),
    };
    save(host, command, args, extension, chooser)
}

fn save(
    host: &Mutex<Host>,
    command: &str,
    args: Value,
    extension: &str,
    chooser: &dyn FileChooser,
) -> Result<Done, Message> {
    // Innholdet lages før filvelgeren vises, og låsen holdes ikke mens den er framme.
    let (content, name) = deep::run(&mut *lock(host), |host| {
        let name = host.document_state().name.unwrap_or_else(|| host.untitled());
        let content = match command {
            "export_svg" => {
                host.session.export_svg(&arguments::<ImageRequest>(args)?)?.into_bytes()
            }
            "export_png" | "export_graphic_pdf" => {
                let input = arguments::<Png>(args)?;
                let bytes = image_bytes(&input.data)?;
                if !bytes.starts_with(PNG_MAGIC) {
                    return Err(msg!("export.notPng"));
                }
                let session = &host.session;
                let view = match input.request {
                    Some(r) => session.a11y_view(&r.view, &r.viewport, session.language),
                    None => session.a11y_view(
                        "graphics3d",
                        &Viewport {
                            xmin: 0.,
                            xmax: 0.,
                            ymin: 0.,
                            ymax: 0.,
                            width_px: 0.,
                            height_px: 0.,
                        },
                        session.language,
                    ),
                };
                if command == "export_graphic_pdf" {
                    graphic_pdf(&bytes, &view.summary).ok_or_else(|| msg!("export.notPng"))?
                } else {
                    describe_png(bytes, &view.summary)
                }
            }
            "export_markdown" => host.session.export_markdown()?.into_bytes(),
            "export_csv" => host.session.export_csv()?.into_bytes(),
            "export_protocol" => {
                let a: Written = arguments(args)?;
                host.session.protocol_text(a.format, a.language).into_bytes()
            }
            _ => host.exam_log().ok_or_else(|| msg!("export.noExamLog"))?.into_bytes(),
        };
        let name = match command {
            "exam_save_log" => {
                msg!("exam.log.fileName", name = name).in_language(host.language().code())
            }
            _ => name,
        };
        Ok::<_, Message>((content, name))
    })??;
    let Some(path) = chooser.save_path(&format!("{name}.{extension}")) else {
        return done(false);
    };
    crate::storage::appdata::write(&path, &content)?;
    if command == "exam_save_log" {
        lock(host).exam_log_seen();
    }
    done(true)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Webappen stopper eksporten før sidene tegnes med de samme grensene (`ui/src/web/pageImages.ts`).
    #[test]
    fn the_web_app_checks_the_same_pdf_limits() {
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../ui/src/web/pageImages.ts");
        let source = std::fs::read_to_string(path).unwrap();
        assert!(source.contains(&format!("const MAX_PDF_PAGES = {MAX_PDF_PAGES};")));
        assert!(source.contains(&format!("const MAX_PDF_MIB = {MAX_PDF_MIB};")));
    }

    #[test]
    fn decoding() {
        assert_eq!(image_bytes("iVBORw0KGgo=").unwrap(), PNG_MAGIC);
        assert!(image_bytes("a!").is_err());
    }
}
