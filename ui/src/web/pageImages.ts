// Sidene i besvarelsen som bilder, til en PDF uten nettleserens utskrift (Safe Exam Browser,
// docs/webapp.md). Nettleseren tegner hver side selv: `modern-screenshot` kopierer siden med stiler,
// fonter og bilder inn i en SVG (`foreignObject`) og tegner den på et lerret. Lastes først når den
// trengs (`answers/delivery.ts`).
import { domToCanvas } from "modern-screenshot";
import { context2d, jpegData } from "../canvas/canvas";

/** To piksler per CSS-piksel er 192 dpi: skarpt nok på papir. */
const SCALE = 2;
const QUALITY = 0.9;

/** Hver side som JPEG i base64, én om gangen. */
export async function pageImages(pages: HTMLElement[]): Promise<string[]> {
  const images: string[] = [];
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
    images.push(jpegData(canvas, QUALITY));
    // Frigi lerretet med en gang: iOS har et lavt tak for minnet lerretene bruker til sammen.
    canvas.width = canvas.height = 0;
  }
  return images;
}
