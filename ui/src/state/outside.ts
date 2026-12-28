// Objektene eleven nettopp har laget eller skrevet om i CAS, og som ikke har vært synlige i
// grafikken ennå (#53, D385). Motoren sier for hver tegneliste hvilke av dem som er i utsnittet
// (`GraphicsFrame.inside` og `outside`); her står bare hva det følges med på.
import { createSignal, untrack } from "solid-js";
import type { CasRow, ObjectDto } from "../backend/api";

const [watched, setWatched] = createSignal<number[]>([]);
export { watched };

/** Det `watched` er satt til; signalet viser det først etter neste oppdatering (Solid 2). */
let watching: number[] = [];
function watch(next: number[]) {
  if (next.length === watching.length && next.every((id, i) => id === watching[i])) return;
  setWatched((watching = next));
}

/** Dokumentet, flaten og oppgaven radene hører til. */
let place: string | undefined;
/**
 * Inntastingen bak hvert objekt som har vært vist, også slettede: et objekt som kommer igjen med
 * «Angre», er ikke nytt, og en lukket beskjed er fortsatt lukket.
 */
let inputs = new Map<number, string>();

/** Objektene raden viser: sitt eget, og de andre av samme slag når den gir flere (punkter). */
function shownBy(row: CasRow, kinds: ReadonlyMap<number, string>): number[] {
  const { object } = row;
  if (object === undefined) return [];
  const kind = kinds.get(object);
  return [object, ...(row.owns ?? []).filter((id) => id !== object && kinds.get(id) === kind)];
}

/**
 * Radene som vises nå. Et objekt med ny eller endret inntasting følges med på. Kommer radene fra et
 * annet sted (`where`: åpnet fil, 3D, en annen oppgave), er det ingenting eleven nettopp har laget.
 * `dragged`: radene er bare endret fordi noe dras eller animeres (`A = (1, 2)` får nye tall), og da
 * ser eleven selv hvor det går.
 */
export function followRows(where: string, rows: CasRow[], objects: ObjectDto[], dragged = false) {
  const moved = where !== place;
  place = where;
  if (moved) inputs = new Map();
  const kinds = new Map(objects.map((o) => [o.id, o.kind]));
  const next = new Set(moved ? [] : watching);
  for (const row of rows) {
    for (const id of shownBy(row, kinds)) {
      if (!moved && !dragged && inputs.get(id) !== row.input) next.add(id);
      inputs.set(id, row.input);
    }
  }
  watch([...next]);
}

/** Objektene er synlige: da har eleven sett dem, og de følges ikke lenger. */
export const sawInView = (ids: number[]) => dismiss(ids);

/** Slutt å følge med på objektene, til inntastingen deres endres. */
export function dismiss(ids: number[]) {
  if (ids.length) watch(untrack(() => watching.filter((id) => !ids.includes(id))));
}
