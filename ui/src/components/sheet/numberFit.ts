import { onCleanup } from "solid-js";
import { fontSize } from "../../state/prefs";
import "../../styles/sheet.css";

/**
 * #67: velger skrivemåten et tall vises med i en celle, som Excels standardformat: den første av
 * `fits` (motorens skrivemåter, fra den lengste) som får plass i kolonnen. Ingen får plass: `###`.
 * Regnearket og besvarelsen (#132) bruker den samme målingen, så cellen er lik begge steder.
 *
 * Et usynlig mål med tallcellenes skrift og polstring, så hver skrivemåte kan måles uten å vises.
 * Bredden huskes per tekst, skrift, kantlinje og zoom, så en oppdatering ikke tvinger en ny layout
 * for hver tallcelle. Målet og plassen måles begge med getBoundingClientRect, så CSS-zoom i
 * webappen (setZoom) teller likt på begge sider.
 */
export function numberFitter() {
  const ruler = document.createElement("div");
  ruler.className = "sheet-cell number sheet-linjal";
  ruler.setAttribute("aria-hidden", "true");
  onCleanup(() => ruler.remove());
  const widths = new Map<string, number>();
  /** Bredden `text` tar i en tallcelle; målet henges på `host` (innholdet i et ark) første gang. */
  const widthOf = (host: Element | null, text: string, bold: boolean, border: boolean) => {
    const zoom = document.documentElement.style.zoom;
    const key = `${zoom}|${fontSize()}|${bold ? 1 : 0}|${border ? 1 : 0}|${text}`;
    const known = widths.get(key);
    if (known !== undefined) return known;
    if (!ruler.isConnected) host?.append(ruler);
    ruler.classList.toggle("bold", bold);
    // Cellens egen kantlinje (Kantlinjer) tar plass på begge sider, som i cellen.
    ruler.style.border = border ? "1px solid" : "";
    ruler.textContent = text;
    const width = ruler.getBoundingClientRect().width;
    if (widths.size > 4000) widths.clear();
    widths.set(key, width);
    return width;
  };
  /** Teksten cellen viser, og om ingen skrivemåte får plass (`###`) på `room` piksler. */
  const pick = (
    host: Element | null,
    text: string,
    fits: readonly string[] | undefined,
    room: number,
    bold: boolean,
    border: boolean,
  ) => {
    const texts = fits?.length ? fits : [text];
    const found = texts.find((t) => widthOf(host, t, bold, border) <= room);
    return { text: found ?? texts[0], tooWide: found === undefined };
  };
  return { pick };
}

/**
 * Et usynlig ark utenfor skjermen med arkets skrift, for å velge skrivemåten der arket ikke vises
 * (besvarelsen og PDF-en, #132). `room(width)` er plassen en kolonne på `width` piksler gir.
 */
export function detachedSheet() {
  const grid = document.createElement("div");
  grid.className = "sheet-grid sheet-maal";
  grid.setAttribute("aria-hidden", "true");
  const content = document.createElement("div");
  content.className = "sheet-content";
  const cell = document.createElement("div");
  cell.className = "sheet-cell number sheet-linjal";
  content.append(cell);
  grid.append(content);
  onCleanup(() => grid.remove());
  const host = () => {
    if (!grid.isConnected) document.body.append(grid);
    return content;
  };
  // Plassen huskes per bredde og zoom, så en stor tabell ikke tvinger en ny layout per celle.
  const rooms = new Map<string, number>();
  const room = (width: number) => {
    const key = `${document.documentElement.style.zoom}|${width}`;
    const known = rooms.get(key);
    if (known !== undefined) return known;
    host();
    cell.style.width = `${width}px`;
    const measured = cell.getBoundingClientRect().width;
    rooms.set(key, measured);
    return measured;
  };
  return { host, room };
}
