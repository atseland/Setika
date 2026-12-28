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
/** Inntastingen til alle radene som ble vist sist, også dem uten objekt. */
let shown = new Set<string>();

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
 * `dragged`: noe dras eller animeres. Da får rader som sto der, nye tall (`A = (1, 2)`) og nye
 * punkter uten at eleven har skrevet noe, og bare objektene til en ny rad følges.
 */
export function followRows(where: string, rows: CasRow[], objects: ObjectDto[], dragged = false) {
  const moved = where !== place;
  place = where;
  if (moved) inputs = new Map();
  const before = shown;
  shown = new Set(rows.map((row) => row.input));
  const kinds = new Map(objects.map((o) => [o.id, o.kind]));
  const next = new Set(moved ? [] : watching);
  for (const row of rows) {
    // Leses før løkka under, som gjør objektene kjente.
    const known = [row.object, ...(row.owns ?? [])].some(
      (id) => id !== undefined && inputs.has(id),
    );
    const old = known || before.has(row.input);
    for (const id of shownBy(row, kinds)) {
      if (!moved && !(dragged && old) && inputs.get(id) !== row.input) next.add(id);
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
