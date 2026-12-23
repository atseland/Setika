// Regnearket i besvarelsen deles i bånd av kolonner (#80, docs/besvarelse.md).
import type { DeliveryCell } from "../generated/dto";

/** Flest kolonner i ett bånd: ti får plass i sidebredden med åtte sifre i hver. */
const BAND = 10;

/**
 * Cellene i bånd på høyst `BAND` kolonner, så en bred tabell ikke blir for trang. Kolonnene deles
 * jevnt, så sju kolonner står samlet og tolv blir to bånd på seks, ikke ti og to (#80).
 */
export function bands(cells: DeliveryCell[]) {
  const cols = [...new Set(cells.map((cell) => cell.col))].sort((a, b) => a - b);
  const size = Math.ceil(cols.length / Math.max(1, Math.ceil(cols.length / BAND)));
  const bandOf = new Map(cols.map((col, i) => [col, Math.floor(i / size)]));
  const byBand = new Map<number, Map<number, Map<number, DeliveryCell>>>();
  for (const cell of cells) {
    const band = bandOf.get(cell.col) ?? 0;
    let rows = byBand.get(band);
    if (!rows) {
      rows = new Map();
      byBand.set(band, rows);
    }
    let row = rows.get(cell.row);
    if (!row) {
      row = new Map();
      rows.set(cell.row, row);
    }
    row.set(cell.col, cell);
  }
  return [...byBand]
    .sort(([a], [b]) => a - b)
    .map(([band, rows]) => ({
      cols: cols.filter((col) => bandOf.get(col) === band),
      rows: [...rows].sort(([a], [b]) => a - b),
    }));
}
