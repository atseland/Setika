// Sidene i besvarelsen som bilder, til en PDF uten nettleserens utskrift (Safe Exam Browser,
// docs/webapp.md). Nettleseren tegner hver side selv: `modern-screenshot` kopierer siden med stiler,
// fonter og bilder inn i en SVG (`foreignObject`) og tegner den på et lerret. Lastes først når den
// trengs (`answers/delivery.ts`).
import { domToCanvas } from "modern-screenshot";
import { context2d, jpegData } from "../canvas/canvas";
import type { EngineError } from "../generated/dto";

/** To piksler per CSS-piksel er 192 dpi: skarpt nok på papir. */
const SCALE = 2;
const QUALITY = 0.9;
/** Grensene motoren har for PDF-en (`MAX_PDF_PAGES` og `MAX_PDF_MIB` i
 * `crates/setika-api/src/render/export.rs`; en test der sjekker at tallene er like). Her stopper de
 * eksporten før sidene tegnes, i stedet for etter (E87 (1)). */
const MAX_PDF_PAGES = 100;
const MAX_PDF_MIB = 40;
/** Bilder mindre enn dette (CSS-piksler) sjekkes ikke for om de kom med. */
const MIN_IMAGE = 4;
/** Kildebildet skaleres ned til dette for å se om det har innhold. */
const SAMPLE = 32;

const tooLarge = (): EngineError => ({
  code: "export.pdfTooLarge",
  message: "export.pdfTooLarge",
  params: { pages: String(MAX_PDF_PAGES), mib: String(MAX_PDF_MIB) },
});

/** Har pikslene noe annet enn hvitt eller helt gjennomsiktig? */
function hasInk(data: Uint8ClampedArray): boolean {
  return new Uint32Array(data.buffer, data.byteOffset, data.byteLength / 4).some(
    (pixel) => pixel !== 0xffffffff && pixel !== 0,
  );
}

/** Har bildet eller lerretet på siden synlig innhold? Et bilde som ikke kan leses (et lerret med
 * WebGL uten bevart buffer, eller fra en annen opprinnelse) regnes som tomt og sjekkes ikke. */
function sourceHasInk(source: HTMLImageElement | HTMLCanvasElement): boolean {
  try {
    const sample = document.createElement("canvas");
    sample.width = sample.height = SAMPLE;
    const paint = context2d(sample);
    paint.drawImage(source, 0, 0, SAMPLE, SAMPLE);
    return hasInk(paint.getImageData(0, 0, SAMPLE, SAMPLE).data);
  } catch {
    return false;
  }
}

/** Nummeret (fra 0) på et bilde med innhold på siden som mangler på lerretet, eller -1.
 * `modern-screenshot` sier ikke fra når et bilde i kopien ikke ble tegnet (i WebKit kan det tegnes
 * før bildet er dekodet), så stedet bildet står på, sjekkes på lerretet (E87 (3)). */
function missingImage(page: HTMLElement, paint: CanvasRenderingContext2D): number {
  const box = page.getBoundingClientRect();
  const images = page.querySelectorAll<HTMLImageElement | HTMLCanvasElement>("img, canvas");
  for (const [at, image] of [...images].entries()) {
    const rect = image.getBoundingClientRect();
    const left = Math.max(rect.left, box.left);
    const top = Math.max(rect.top, box.top);
    const right = Math.min(rect.right, box.right);
    const bottom = Math.min(rect.bottom, box.bottom);
    if (right - left < MIN_IMAGE || bottom - top < MIN_IMAGE || !sourceHasInk(image)) continue;
    const region = paint.getImageData(
      Math.round((left - box.left) * SCALE),
      Math.round((top - box.top) * SCALE),
      Math.round((right - left) * SCALE),
      Math.round((bottom - top) * SCALE),
    );
    if (!hasInk(region.data)) return at;
  }
  return -1;
}

/** Hver side som JPEG i base64, én om gangen. En side som ikke lot seg tegne helt (blank, eller et
 * bilde på den mangler), gis som "" og avslutter lista; motoren avviser da hele eksporten
 * (`export.blankPage`). Blir PDF-en for stor, kastes `export.pdfTooLarge` med en gang. */
export async function pageImages(pages: HTMLElement[]): Promise<string[]> {
  if (pages.length > MAX_PDF_PAGES) throw tooLarge();
  const images: string[] = [];
  let bytes = 0;
  for (const page of pages) {
    const canvas = await domToCanvas(page, {
      scale: SCALE,
      backgroundColor: "white",
      // Kopien sentreres med marg og har skygge på skjermen; arket har ingen av delene.
      style: { margin: "0", boxShadow: "none" },
    });
    // I WebKit tegnes siden én gang til per bilde på den (bibliotekets omvei for Safari), og den
    // halvgjennomsiktige raden øverst blir da en grå strek. Der er det bare marg.
    const paint = context2d(canvas);
    paint.fillStyle = "white";
    paint.fillRect(0, 0, canvas.width, SCALE);
    // Biblioteket fanger selv feil fra `drawImage` og gir da et lerret uten siden: helt hvitt, eller
    // gjennomsiktig etter WebKit-omveien. Alle sider har minst sidetallet.
    const drawn =
      hasInk(paint.getImageData(0, 0, canvas.width, canvas.height).data) &&
      missingImage(page, paint) < 0;
    const image = drawn ? jpegData(canvas, QUALITY) : "";
    // Frigi lerretet med en gang: iOS har et lavt tak for minnet lerretene bruker til sammen.
    canvas.width = canvas.height = 0;
    images.push(image);
    if (!drawn) break;
    bytes += Math.floor(image.length / 4) * 3;
    if (bytes > MAX_PDF_MIB * 2 ** 20) throw tooLarge();
  }
  return images;
}
