// Innholdet som vises: objektene, CAS-radene, dokumentet, oppgavene og verktøysamlingene. Innholdet
// eies av Rust; her ligger en kopi. Bare `snapshot.ts` (og `setTaskList`) skriver; resten leser.
import { createSignal, untrack } from "solid-js";
import type { CasRow, DocumentState, ObjectDto } from "../backend/api";
import { onSurfaceSource, onTaskSource } from "../backend/transport";
import type { Shelves } from "../backend/customToolsApi";
import type { Subtasks, TaskList } from "../generated/dto";

const [objects, setObjects] = createSignal<ObjectDto[]>([]);
const [casRows, setCasRows] = createSignal<CasRow[]>([]);
const [documentState, setDocumentState] = createSignal<DocumentState>({
  name: null,
  dirty: false,
  canUndo: false,
  canRedo: false,
  generation: 0,
  documentGeneration: 0,
  revision: 0,
  surface: "plane",
});
// Et kall uten annen beskjed gjelder flaten som vises (se `backend/transport.ts`).
onSurfaceSource(() => untrack(() => documentState().surface));
/** Øker hver gang innholdet kan ha endret seg. */
const [revision, setRevision] = createSignal(0);
/**
 * Som [`revision`], men til tegnelistene (`graphics/content.ts`). Når noe bare flyttes (draing,
 * animasjon), øker den før øyeblikksbildet er hentet, så tegnelisten bes om rett etter det og ikke
 * først når hele grensesnittet har tatt det imot (docs/ytelse.md, «Dra-steget i hovedtråden»).
 * Ellers øker den sammen med `revision`, etter at flaten og dokumentet i bildet er tatt i bruk.
 */
const [drawRevision, setDrawRevision] = createSignal(0);
/** Oppgavene i dokumentet, til fanene. Kommer med øyeblikksbildet og svarene på `task_*`. */
const [taskList, setTaskListSignal] = createSignal<TaskList>({
  tasks: [],
  active: 0,
  restorable: null,
});
/**
 * Den valgte oppgaven, satt sammen med `taskList`. Kall som sendes rett etter et bytte, i samme
 * synkrone løp, skal ha den nye; i Solid 2 viser signalet den først når oppdateringene er kjørt.
 */
let activeTask = 0;
function setTaskList(next: TaskList) {
  activeTask = next.active;
  setTaskListSignal(next);
}
// Et kall gjelder oppgaven som er valgt da det sendes; motoren avviser det etter et bytte.
onTaskSource(() => activeTask);
/** Deloppgavene i den valgte oppgaven og neste ledige merke (P3). Kommer med øyeblikksbildet. */
const [subtasks, setSubtasks] = createSignal<Subtasks>({
  groups: [],
  next: "a",
  cas: [],
  python: [],
});
// Verktøyene brukeren har laget kommer med øyeblikksbildet.
const [shelves, setShelves] = createSignal<Shelves>({
  document: [],
  library: [],
  libraryHidden: false,
});

export {
  objects,
  setObjects,
  casRows,
  setCasRows,
  documentState,
  setDocumentState,
  revision,
  setRevision,
  drawRevision,
  setDrawRevision,
  taskList,
  setTaskList,
  subtasks,
  setSubtasks,
  shelves,
  setShelves,
};
