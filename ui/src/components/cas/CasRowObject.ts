// Objektet en CAS-rad eier: det raden viser i grafikken. Alle radfunksjonene (glider, egenskaper,
// nytt navn, dupliser, analyse, verditabell) finner objektet her, og bare her.
import {
  type Accessor,
  type Setter,
  createEffect,
  createMemo,
  createRoot,
  createSignal,
  onCleanup,
  runWithOwner,
  untrack,
} from "solid-js";
import type { CasRow as CasRowDto, ObjectDto } from "../../backend/api";
import { objects } from "../../state";

/** Objektene etter id, bygd én gang per liste (ikke ett søk per rad og steg, E10 del 2). */
let indexed: ObjectDto[] | undefined;
let byId = new Map<number, ObjectDto>();

function index(list: ObjectDto[]): Map<number, ObjectDto> {
  if (list !== indexed) {
    byId = new Map(list.map((o) => [o.id, o]));
    indexed = list;
  }
  return byId;
}

/**
 * Objektet rad `slot` eier, funnet med id-en motoren gir på raden (`object`), eller `undefined`.
 * Også en vist rad uten navn (`x^2 + y^2 = 9`) har objektet sitt.
 */
export function rowObject(slot: CasRowDto | undefined): ObjectDto | undefined {
  const id = slot?.object;
  // Motoren utelater feltet når raden ikke eier noe (`skip_serializing_if`), den sender aldri `null`.
  if (id === undefined) return undefined;
  return index(objects()).get(id);
}

/**
 * Objektene radene som vises, eier, ett signal per id. Signalet settes når lista byttes, men
 * varsler bare når objektet med den id-en er byttet ut: uendrede objekter beholder referansen
 * gjennom øyeblikksbildet (`state/listChanges.ts`), og et endret objekt er alltid et nytt. Slik
 * regnes bare radene med et endret objekt om i et steg av en draing, ikke alle (E10).
 */
interface Watched {
  value: Accessor<ObjectDto | undefined>;
  set: Setter<ObjectDto | undefined>;
  readers: number;
}
const watched = new Map<number, Watched>();

createRoot(() =>
  createEffect(
    () => index(objects()),
    (now) => {
      for (const [id, entry] of watched) entry.set(() => now.get(id));
    },
  ),
);

/** Objektet med `id`, som et signal som står til siste leser er borte. */
function watch(id: number): Accessor<ObjectDto | undefined> {
  let entry = watched.get(id);
  if (!entry) {
    const [value, set] = runWithOwner(null, () =>
      createSignal<ObjectDto | undefined>(untrack(() => index(objects()).get(id))),
    );
    entry = { value, set, readers: 0 };
    watched.set(id, entry);
  }
  const mine = entry;
  mine.readers++;
  onCleanup(() => {
    if (--mine.readers === 0 && watched.get(id) === mine) watched.delete(id);
  });
  return mine.value;
}

/**
 * [`rowObject`] for en rad som vises, som et memo: det som leser det, regnes bare ut på nytt når
 * radens objekt er byttet ut, og memoet selv bare når raden eller objektet er det (se `watched`).
 */
export function rowObjectMemo(
  slot: Accessor<CasRowDto | undefined>,
): Accessor<ObjectDto | undefined> {
  const id = createMemo(() => slot()?.object);
  return createMemo(() => {
    const own = id();
    return own === undefined ? undefined : watch(own)();
  });
}
