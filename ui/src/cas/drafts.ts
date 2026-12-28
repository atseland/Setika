// Det eleven har skrevet i CAS-radene uten å regne det ut med Enter. Det finnes bare i grensesnittet
// og er ikke med når dokumentet lagres, så lagring, lukking og bytte av dokument sier fra (D396).
//
// Utkastene overlever bytte av delapp og av oppgave, og står per oppgave og flate: 2D og 3D har hver
// sin logg, og hver oppgave sin, så utkastet til rad 3 i 2D skal ikke dukke opp som rad 3 i 3D eller i
// en annen oppgave. Oppgave-id-ene brukes aldri på nytt (`tasks.rs`), så et utkast fra et dokument som
// er byttet ut, kan ikke havne i det nye.
import { createSignal, flush, untrack } from "solid-js";
import type { SurfaceKind } from "../backend/api";
import { language, t } from "../i18n";
import { checkBeforeClosing } from "../python/store";
import { beforeRows, documentState, taskList } from "../state";
import { onUnsentEdits } from "../state/documentScope";

export type Drafts = Partial<Record<number, string>>;
export const [allDrafts, setAllDrafts] = createSignal<Partial<Record<string, Drafts>>>({});
export const draftKey = (task: number, on: SurfaceKind) => `${task}:${on}`;
export const draftsOf = (task: number, on: SurfaceKind): Drafts =>
  allDrafts()[draftKey(task, on)] ?? {};
export function updateDrafts(
  task: number,
  on: SurfaceKind,
  update: Drafts | ((all: Drafts) => Drafts),
): Drafts {
  const key = draftKey(task, on);
  let next: Drafts = {};
  // Endringen bygger på forrige setters verdi, også når to kommer i samme løp (i Solid 2 gir
  // `allDrafts()` den gamle til oppdateringene er kjørt; funksjonen får den nye).
  setAllDrafts((all) => {
    next = typeof update === "function" ? update(all[key] ?? {}) : update;
    return { ...all, [key]: next };
  });
  // Motoren kjenner ikke utkastene, så skallet må spørre grensesnittet før vinduet lukkes.
  if (Object.keys(next).length > 0) checkBeforeClosing();
  return next;
}

/** De lagrede radene sist de ble vist, også på flatene og i oppgavene som ikke vises nå. */
const saved = new Map<string, string[]>();
beforeRows((rows, { task, surface }) => {
  saved.set(
    draftKey(task, surface),
    rows.map((row) => row.input),
  );
});

/** Feltene i et CAS-panel, med det som ikke er blitt et utkast ennå. */
export interface CasFields {
  task: () => number;
  surface: SurfaceKind;
  /** Rader der feltet har noe motoren ikke kan lese (`2/`), eller som ikke er gjort om til tekst ennå. */
  unread: () => number[];
  /** Ferdig når det skrevne er gjort om til tekst, og utregningene som venter, er ferdige. */
  settled: () => Promise<unknown>;
}
const panels = new Set<CasFields>();
/** Returverdien melder feltene av. */
export function registerCasFields(fields: CasFields) {
  panels.add(fields);
  return () => void panels.delete(fields);
}

/** En rad med noe eleven ikke har regnet ut. */
export interface UncomputedRow {
  task: number;
  surface: SurfaceKind;
  row: number;
}

/** Radene med noe eleven ikke har regnet ut, i rekkefølgen oppgavene står, 2D før 3D. */
export function uncomputedRows(): UncomputedRow[] {
  const all = untrack(allDrafts);
  const tasks = untrack(taskList).tasks.map((task) => task.id);
  const found: UncomputedRow[] = [];
  // Før motoren har svart, hører det skrevne til oppgave 0.
  for (const task of [0, ...tasks])
    for (const surface of ["plane", "space"] as const) {
      const key = draftKey(task, surface);
      const inputs: (string | undefined)[] = saved.get(key) ?? [];
      const rows = new Set<number>();
      for (const [at, text] of Object.entries(all[key] ?? {})) {
        const input = inputs[Number(at) - 1];
        // En tom inntasting nederst er ingenting; en lagret rad som er tømt, er en endring.
        if (input === undefined ? text?.trim() : text !== input) rows.add(Number(at));
      }
      for (const panel of panels)
        if (panel.surface === surface && panel.task() === task)
          for (const row of panel.unread()) rows.add(row);
      for (const row of [...rows].sort((a, b) => a - b)) found.push({ task, surface, row });
    }
  return found;
}

/** Vent til det skrevne er gjort om til tekst, og det eleven har sendt med Enter, er regnet ut. */
export async function rowsSettled() {
  await Promise.all([...panels].map((panel) => panel.settled()));
  flush();
}

/** «Det som ikke er regnet ut, blir ikke lagret: rad 2 og rad 1 i Oppgave 2. …» */
export function uncomputedNote(rows: UncomputedRow[]): string {
  const { tasks, active } = untrack(taskList);
  const shown = untrack(documentState).surface;
  const names = rows.map(({ task, surface, row }) => {
    const other = task !== 0 && task !== active;
    let text = t("cas.uncomputed.row", { row });
    const place = (name: string) => (text = t("cas.uncomputed.in", { row: text, place: name }));
    if (other ? surface === "space" : surface !== shown)
      place(t(surface === "space" ? "app.threeD" : "app.cas"));
    if (other) place(tasks.find(({ id }) => id === task)?.name ?? "");
    return text;
  });
  const list = new Intl.ListFormat(language(), { type: "conjunction" });
  return t("cas.uncomputed.note", { rows: list.format(names) });
}

// Webappen spør før fanen lukkes.
onUnsentEdits(() => uncomputedRows().length > 0);
