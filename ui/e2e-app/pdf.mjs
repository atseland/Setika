// Leser en PDF i node (pdfjs-dist), så samme sjekk virker på macOS, på Linux og i Windows-VM-en.
import { readFileSync } from "node:fs";
import { getDocument, OPS } from "pdfjs-dist/legacy/build/pdf.mjs";

/** A4 i punkter (1/72 tomme). */
export const A4 = { width: 595.28, height: 841.89 };

/** Operasjoner som tegner et bilde (rasterbilde eller innebygd bilde). */
const IMAGE_OPS = new Set([
  OPS.paintImageXObject,
  OPS.paintInlineImageXObject,
  OPS.paintImageMaskXObject,
  OPS.paintImageXObjectRepeat,
]);

/**
 * `{ pages: [{ width, height, text, items, images }] }` for PDF-filen på `file`. `items` er
 * tekstbitene hver for seg (en aksetekst i en figur er sin egen bit).
 */
export async function readPdf(file) {
  const data = new Uint8Array(readFileSync(file));
  const task = getDocument({ data, useSystemFonts: false, isEvalSupported: false });
  const pdf = await task.promise;
  try {
    const pages = [];
    for (let n = 1; n <= pdf.numPages; n++) {
      const page = await pdf.getPage(n);
      const { width, height } = page.getViewport({ scale: 1 });
      const content = (await page.getTextContent()).items.filter((item) => "str" in item);
      const items = content.map((item) => item.str);
      const text = items.join(" ");
      // Teksten slik den står på siden: hvert skriftbytte gir en egen bit (sifrene i toppteksten
      // har CAS-radenes skrift, #66), så bitene settes sammen uten mellomrom, med linjeskift der
      // linja slutter.
      const lines = content.map((item) => item.str + (item.hasEOL ? "\n" : "")).join("");
      const ops = await page.getOperatorList();
      const images = ops.fnArray.filter((op) => IMAGE_OPS.has(op)).length;
      // Tell bare bilder med synlig kontrast i selve PDF-en. En blank 3D-flate
      // kan ellers bestå fordi webviewen har lagt inn et bildeobjekt.
      let hasDrawing = false;
      for (const [index, op] of ops.fnArray.entries()) {
        if (op !== OPS.paintImageXObject && op !== OPS.paintInlineImageXObject) continue;
        const ref = ops.argsArray[index][0];
        const image =
          typeof ref === "string"
            ? await new Promise((resolve) =>
                (ref.startsWith("g_") ? page.commonObjs : page.objs).get(ref, resolve),
              )
            : ref;
        if (!image?.data || image.width < 100 || image.height < 100) continue;
        const stride = image.data.length / (image.width * image.height);
        if (stride !== 3 && stride !== 4) continue;
        let contrast = 0;
        for (let i = stride; i < image.data.length; i += stride) {
          if (Math.abs(image.data[i] - image.data[0]) > 32 && ++contrast > 50) {
            hasDrawing = true;
            break;
          }
        }
      }
      pages.push({ width, height, text, lines, items, images, hasDrawing });
    }
    const { info } = await pdf.getMetadata();
    return { pages, created: pdfDate(info.CreationDate) };
  } finally {
    await task.destroy();
  }
}

/** Et tidspunkt i PDF-format (`D:ÅÅÅÅMMDDttmmss+HH'mm'`), eller `null`. */
function pdfDate(text) {
  const m = /^D:(\d{4})(\d\d)(\d\d)(\d\d)(\d\d)(\d\d)(?:([+-])(\d\d)'?(\d\d)|Z)?/.exec(text ?? "");
  if (!m) return null;
  const [, y, mo, d, h, mi, s, sign, oh, om] = m;
  const offset = sign ? (sign === "-" ? -1 : 1) * (Number(oh) * 60 + Number(om)) : 0;
  return new Date(Date.UTC(+y, +mo - 1, +d, +h, +mi - offset, +s));
}

/** Er siden A4 (stående), innenfor ett punkt? */
export const isA4 = (page) =>
  Math.abs(page.width - A4.width) < 1 && Math.abs(page.height - A4.height) < 1;
