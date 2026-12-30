// Bredderegelen i besvarelsen, lik på flaten og i PDF-en (D341, #64, #80): ingenting klippes eller
// brytes inni et tall. Er en rad eller en celle for bred ved siden av figuren eller diagrammene,
// står de under; det som ennå er for bredt, krympes.

import { fitGroups } from "../../cas/mathBreak";

const tooWide = (node: HTMLElement) => node.scrollWidth > node.clientWidth + 1;

/** Radene og cellene i en `.d-work` som må ha plass i bredden. */
const measured = (work: HTMLElement) => [
  ...work.querySelectorAll<HTMLElement>(".d-row, .d-cells > *"),
];

/** Er en rad eller celle for bred ved siden av figuren, står figuren under (`.d-stacked`). */
export function stackIfTooWide(work: HTMLElement) {
  if (work.querySelector(".d-aside") && measured(work).some(tooWide))
    work.classList.add("d-stacked");
}

/** Krymp raden til den får plass i bredden den har. */
export function shrinkRow(row: HTMLElement) {
  if (!tooWide(row) || row.clientWidth === 0) return;
  // WebKit har en minste skriftstørrelse for MathML ved CSS-zoom. Mål ved full størrelse og
  // skaler hele raden, også indeksene. Bredden måles med `max-content`, så barna (flex og
  // MathML) ikke krymper mot en smal rad.
  const available = row.clientWidth;
  row.style.width = "max-content";
  const width = row.scrollWidth + 2;
  const scale = Math.min(1, available / width);
  row.style.width = width + "px";
  row.style.transformOrigin = "top left";
  row.style.transform = `scale(${scale})`;
  // Høyden måles etter at bredden er satt: den er raden slik den står.
  row.style.marginBottom = -(1 - scale) * row.offsetHeight + "px";
}

/** Skriftstørrelsene (pt) regnearket prøver før et ord som ennå ikke får plass, brytes. */
const CELL_SIZES = [9, 8, 7];

/**
 * Et regneark der en celle ikke får plass, får mindre skrift; får den ikke plass med den minste
 * heller, brytes ordet i cellen (`.d-wrap`), så ingenting klippes.
 */
function shrinkCells(work: HTMLElement) {
  const tables = [...work.querySelectorAll<HTMLElement>(".d-cells")];
  const cells = () => [...work.querySelectorAll<HTMLElement>(".d-cells > *")];
  for (const size of CELL_SIZES) {
    if (!cells().some(tooWide)) return;
    for (const table of tables) table.style.fontSize = size + "pt";
  }
  if (cells().some(tooWide)) work.classList.add("d-wrap");
}

/** Gi `work` bredderegelen. Kan kjøres på nytt når innholdet endres. */
export function fitWork(work: HTMLElement) {
  work.classList.remove("d-stacked", "d-wrap");
  const rows = [...work.querySelectorAll<HTMLElement>(".d-row")];
  for (const row of rows) {
    row.style.width = "";
    row.style.transform = "";
    row.style.transformOrigin = "";
    row.style.marginBottom = "";
  }
  for (const table of work.querySelectorAll<HTMLElement>(".d-cells")) table.style.fontSize = "";
  fitGroups(work);
  stackIfTooWide(work);
  // Står figuren under, er linjene bredere.
  if (work.classList.contains("d-stacked")) fitGroups(work);
  for (const row of rows) shrinkRow(row);
  shrinkCells(work);
}
