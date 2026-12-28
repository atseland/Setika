// Henter innholdet fra motoren og viser det: øyeblikksbildet flettes inn i `content.ts`.
import { createEffect, createRoot, createSignal, untrack } from "solid-js";
import { api, type CasRow, type ObjectDto, type SurfaceKind } from "../backend/api";
import { call, logError } from "../backend/transport";
import { coalescing } from "../backend/queue";
import type { Shelves } from "../backend/customToolsApi";
import type { Snapshot, TaskList } from "../generated/dto";
import { enterDocument, enterSurface } from "./documentScope";
import { inMotion } from "./calm";
import { applyObjects, applyRows, OutOfStep } from "./listChanges";
import {
  drawRevision,
  revision,
  setCasRows,
  setDocumentState,
  setDrawRevision,
  setObjects,
  setRevision,
  setShelves,
  setSubtasks,
  setTaskList,
  subtasks,
  taskList,
} from "./content";
import { fail } from "./fail";
import { followRows } from "./outside";
import { isLoading, setDrawingHeld } from "./held";

/**
 * Merkene på listene som allerede vises. Motoren sender bare endringene i objektene og radene
 * siden merket, og deloppgavene og verktøyene bare når de er andre; tom tekst gir hele lista.
 */
const known = { objects: "", casRows: "", subtasks: "", tools: "" };
/**
 * Objektene og radene som vises, slik de ble satt. Endringene flettes inn i disse, ikke i
 * signalene: i Solid 2 kan et signal vise den gamle verdien rett etter at det er satt.
 */
let shownObjects: ObjectDto[] = [];
let shownRows: CasRow[] = [];

/** Oppgaven og flaten radene i et øyeblikksbilde hører til. */
export type RowsPlace = { task: number; surface: SurfaceKind };
const rowWatchers = new Set<(rows: CasRow[], place: RowsPlace) => void>();
/**
 * `watch` får radene rett før de vises, i samme oppdatering: det som er knyttet til et radnummer
 * (utkastene), må flytte seg sammen med radene, ellers viser feltene et øyeblikk en annen rads tekst.
 */
export const beforeRows = (watch: (rows: CasRow[], place: RowsPlace) => void) =>
  void rowWatchers.add(watch);

/** Vis en samling hentet utenom øyeblikksbildet; neste bilde sender den da på nytt. */
export function showShelves(next: Shelves) {
  known.tools = "";
  setShelves(next);
}

/** Samme innhold (verdier fra JSON: tall, tekst, lister og objekter). */
function equal(a: unknown, b: unknown): boolean {
  if (a === b) return true;
  if (typeof a !== "object" || typeof b !== "object" || a === null || b === null) return false;
  if (Array.isArray(a) !== Array.isArray(b)) return false;
  const x = a as Record<string, unknown>;
  const y = b as Record<string, unknown>;
  const keys = Object.keys(x);
  if (keys.length !== Object.keys(y).length) return false;
  return keys.every((key) => key in y && equal(x[key], y[key]));
}

/**
 * `next`, men med det fra `previous` som har samme innhold: hele verdien, eller elementene på samme
 * plass i en liste, også i listene i et objekt (`TaskList.tasks`, Codex 4b F3). Signalet varsler da
 * ikke om det som er uendret, så under draing regnes bare de radene og objektene som er endret, ut
 * på nytt (docs/ytelse.md, «Dra-steget i hovedtråden»).
 */
function kept<T>(previous: T, next: T, depth = 0): T {
  if (equal(previous, next)) return previous;
  if (Array.isArray(previous) && Array.isArray(next)) {
    return next.map((item, i) => (equal(previous[i], item) ? previous[i] : item)) as T;
  }
  const plain = (v: unknown): v is Record<string, unknown> =>
    typeof v === "object" && v !== null && !Array.isArray(v);
  if (depth > 0 || !plain(previous) || !plain(next)) return next;
  const out: Record<string, unknown> = {};
  for (const key of Object.keys(next)) out[key] = kept(previous[key], next[key], depth + 1);
  return out as T;
}

/**
 * Flett objektene og radene i `next` inn i det som vises (`listChanges.ts`). Med endringer
 * beholder det uendrede referansen uten sammenligning; en hel liste sammenlignes med den som vises
 * (`kept`). Passer endringene ikke, hentes hele listene på nytt.
 */
function showLists(next: Snapshot) {
  let objectsNext: ObjectDto[];
  let rowsNext: CasRow[];
  try {
    objectsNext = applyObjects(shownObjects, next.objects);
    rowsNext = applyRows(shownRows, next.casRows);
  } catch (reason) {
    if (!(reason instanceof OutOfStep)) throw reason;
    logError(reason);
    known.objects = "";
    known.casRows = "";
    void refresh();
    return;
  }
  if (next.objects.kind === "all") objectsNext = kept(shownObjects, objectsNext);
  if (next.casRows.kind === "all") rowsNext = kept(shownRows, rowsNext);
  if (objectsNext !== shownObjects) setObjects((shownObjects = objectsNext));
  const place = { task: next.tasks.active, surface: next.document.surface };
  rowWatchers.forEach((watch) => watch(rowsNext, place));
  if (rowsNext !== shownRows) setCasRows((shownRows = rowsNext));
  known.objects = next.objectsStamp;
  known.casRows = next.casStamp;
}

/** Er det bedt om en henting som skyldes mer enn at noe flytter på seg? */
let more = false;
/** Se [`calmRevision`]. */
const [calm, setCalm] = createSignal(0);

export const reload = coalescing(async () => {
  const onlyMoved = !more;
  more = false;
  const nextDraw = () => setDrawRevision(untrack(drawRevision) + 1);
  // Motoren svarer i rekkefølge, så tegnelisten som bes om nå, gjelder samme innhold som bildet, og
  // svaret på den kommer etter bildet. En flytting bytter verken flate eller dokument.
  if (onlyMoved) nextDraw();
  try {
    const next = await api.snapshot({ ...known });
    // Skrivingene samles til én oppdatering av Solid selv (Solid 2 har ikke `batch`).
    // Før innholdet vises, så ingenting fra forrige dokument treffer det.
    enterDocument(next.document.documentGeneration);
    // Likedan for flaten: det som viser til den forrige flatens objekter og rader, nullstilles.
    enterSurface(next.document.surface);
    showLists(next);
    if (next.tools) setShelves(next.tools);
    known.tools = next.toolsStamp;
    setDocumentState(next.document);
    const { documentGeneration, surface } = next.document;
    const where = [documentGeneration, surface, next.tasks.active].join();
    followRows(where, shownRows, shownObjects, onlyMoved || inMotion());
    setTaskList(kept(untrack(taskList), next.tasks));
    if (next.subtasks) setSubtasks(kept(untrack(subtasks), next.subtasks));
    known.subtasks = next.subtasksStamp;
    // Den nye verdien brukes direkte: i Solid 2 gir `revision()` her fortsatt den gamle.
    const nextRevision = untrack(revision) + 1;
    setRevision(nextRevision);
    if (!onlyMoved) nextDraw();
    if (!onlyMoved || !inMotion()) setCalm(nextRevision);
  } catch (reason) {
    // Svaret kan ha kommet fram til motoren uten å bli vist; neste henting tar hele listene.
    known.objects = "";
    known.casRows = "";
    known.subtasks = "";
    fail(reason);
  }
  // Ved oppstart slipper første henting grafikken, også når den feilet: ellers ble grafikken
  // stående. Under en lasting slipper lastingen den selv, så en henting fra en glider som
  // animeres, ikke slipper den før utsnittet er satt.
  if (!isLoading()) setDrawingHeld(false);
});

/** Hent innholdet på nytt. Kall som kommer mens en henting pågår, slås sammen til én ny. */
export function refresh(): Promise<void> {
  more = true;
  return reload();
}

/**
 * Etter at dokumentet er byttet ut (nytt, åpne, gjenopprett, eksamen): hent hvilken oppgave som er
 * valgt, før noe annet sendes. Motoren avviser kall med en id fra forrige dokument
 * (`rpc::check_task`).
 */
export async function followTasks(): Promise<TaskList | undefined> {
  try {
    const list = await call("task_list", {});
    setTaskList(list);
    // `taskList()` gir den nye listen først etter neste oppdatering (Solid 2), så den gis her.
    return list;
  } catch (reason) {
    fail(reason);
    return undefined;
  }
}

/**
 * Som [`revision`], men står stille mens hentingene bare skyldes at noe dras eller animeres. Alt
 * annet som endres underveis, og slutten på bevegelsen, tar den igjen.
 */
export { calm as calmRevision };
createRoot(() =>
  createEffect(
    inMotion,
    (moves) => {
      // Utenom bevegelse setter `refresh` roen selv; her bare revisjonen da bevegelsen stoppet.
      if (!moves) setCalm(untrack(revision));
    },
    { defer: true },
  ),
);
