// Plassen til Egenskaper: over CAS-panelet og uten slør, så grafen synes mens eleven endrer.
// Plassen måles der panelet faktisk står (til venstre, eller under grafikken på smal skjerm (D405)).

import { pageZoom } from "../../shared/zoom";

/** Avstanden fra dialogen til kanten av panelet. */
const GAP = 8;
const WIDTH = 520;
/** Er panelet mindre enn dette, får ikke fanene og «Ferdig» plass, og dialogen midtstilles. */
const MIN_WIDTH = 360;
const MIN_HEIGHT = 320;
/** Lavere enn dette får dialogen tettere form, så rulleområdet beholder plassen. */
const LOW = 480;

/** Den synlige delen av elementet i vinduet, i sidens egne piksler, eller `undefined` når det ikke vises. */
function shown(selector: string) {
  const box = document.querySelector(selector)?.getBoundingClientRect();
  if (!box) return undefined;
  const zoom = pageZoom();
  const left = Math.max(0, box.left / zoom);
  const top = Math.max(0, box.top / zoom);
  const width = Math.min(window.innerWidth, box.right) / zoom - left;
  const height = Math.min(window.innerHeight, box.bottom) / zoom - top;
  return width > 0 && height > 0 ? { left, top, width, height } : undefined;
}

/** Legg dialogen over CAS-panelet når grafikken vises, og følg med når vinduet endres. */
export function placeOverCas(dialog: HTMLDialogElement): () => void {
  const place = () => {
    const graphics = shown("#panel-graphics, #panel-graphics3d");
    const cas = graphics && shown("#panel-cas");
    dialog.toggleAttribute("data-uten-slor", graphics !== undefined);
    const width = Math.min(WIDTH, (cas?.width ?? 0) - 2 * GAP);
    const height = (cas?.height ?? 0) - 2 * GAP;
    const fits = cas !== undefined && width >= MIN_WIDTH && height >= MIN_HEIGHT;
    dialog.toggleAttribute("data-over-cas", fits);
    const room = fits ? height : window.innerHeight / pageZoom();
    dialog.toggleAttribute("data-lav", room < LOW);
    if (!fits) return;
    dialog.style.setProperty("--over-left", `${cas.left + (cas.width - width) / 2}px`);
    dialog.style.setProperty("--over-top", `${cas.top + GAP}px`);
    dialog.style.setProperty("--over-bredde", `${width}px`);
    dialog.style.setProperty("--over-hoyde", `${height}px`);
  };
  place();
  const watch = new ResizeObserver(place);
  for (const el of document.querySelectorAll(".workspace, .workspace > .panel")) watch.observe(el);
  window.addEventListener("resize", place);
  return () => {
    watch.disconnect();
    window.removeEventListener("resize", place);
  };
}
