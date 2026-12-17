// Objektet en CAS-rad eier: det raden viser i grafikken. Alle radfunksjonene (glider, egenskaper,
// nytt navn, dupliser, analyse, verditabell) finner objektet her, og bare her.
import { type Accessor, createMemo } from "solid-js";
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
 * [`rowObject`] for en rad som vises, som et memo: det som leser det, regnes bare ut på nytt når
 * radens objekt er byttet ut. Uendrede objekter beholder referansen gjennom øyeblikksbildet
 * (`state/listChanges.ts`), og et endret objekt er alltid et nytt, så likhet på referanse holder.
 * Uten det ble alle radene regnet ut på nytt for hvert steg i en draing (docs/ytelse.md).
 */
export function rowObjectMemo(
  slot: Accessor<CasRowDto | undefined>,
): Accessor<ObjectDto | undefined> {
  return createMemo(() => rowObject(slot()));
}
