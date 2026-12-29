// Merkingen og redigeringen av den aktive cellen.
import { createEffect, createSignal, onSettled, untrack } from "solid-js";
import { onNewDocument, onPendingEdits, onUnsentEdits } from "../../state/documentScope";
import { checkBeforeClosing } from "../../python/store";
import {
  cellName,
  edit,
  rangeName,
  selection,
  setSelection,
  settled,
  sheetApi,
  type Pos,
  type Selection,
} from "../../sheet/sheet";
import { moved, type SheetDom, type SheetViewport } from "./sheetViewport";

/** `enter`: rett inntasting, `edit`: redigering i cellen, `bar`: i formellinjen. */
export type Mode = "enter" | "edit" | "bar";
export interface Editing {
  at: Pos;
  mode: Mode;
  text: string;
  /** Det cellen inneholdt da redigeringen startet. */
  original: string;
}

/** Er teksten i cellen som redigeres, endret og ikke sendt? Bare fokus i en celle teller ikke. */
export const changedCell = (editing: Editing | undefined) =>
  editing !== undefined && editing.text !== editing.original;

export type SheetEditing = ReturnType<typeof sheetEditing>;

export function sheetEditing(view: SheetViewport, dom: SheetDom) {
  // `ownedWrite`: en dialog som lukkes, gir fokus tilbake til formellinja i sin opprydding.
  const [editing, setEditing] = createSignal<Editing | undefined>(undefined, { ownedWrite: true });
  // Det halvskrevne hører til dokumentet; byttes det ut, skal det ikke skrives dit.
  onSettled(() => onNewDocument(() => setEditing(undefined)));
  // Webappen spør før siden lukkes når en endret celle ikke er sendt (uten Enter, R2-WEB L5-G-2).
  onSettled(() => onUnsentEdits(() => changedCell(editing())));
  // Lagring, lukking og bytte sender en endret celle (også i formellinjen) og venter til den er
  // utført, så det som står der, er med i fila (R3 T1-G-1). Står markøren i formellinjen, redigeres
  // cellen videre der, så det som skrives etter Ctrl+S, ikke går tapt.
  onSettled(() =>
    onPendingEdits(() => {
      const current = untrack(editing);
      if (current && changedCell(current)) {
        commit();
        // Det sendte er nå cellens innhold (lesingen av rutenettet ser det først etter neste flush).
        if (document.activeElement === dom.bar)
          setEditing({ ...current, mode: "bar", original: current.text });
      }
      return settled();
    }),
  );
  // Et lagret dokument lukkes ellers uten at skallet spør grensesnittet om en celle som ikke er sendt.
  onSettled(() => checkBeforeClosing());

  function select(active: Pos, end: Pos = active) {
    setSelection({ active, end });
    view.reveal(end);
  }

  function step(dc: number, dr: number, extend: boolean) {
    const s = selection();
    if (extend) select(s.active, moved(s.end, dc, dr));
    else select(moved(s.active, dc, dr));
  }

  /**
   * Rekka eleven fyller med Tab: kolonnen den startet i, og merkingen den siste Tab ga. Enter går til
   * startkolonnen på neste rad, som i Excel (#62). Enhver annen merking (klikk, piltaster, «Gå til»,
   * nytt dokument) er et nytt objekt og avslutter rekka. Settes rader eller kolonner inn eller slettes,
   * viser den ikke lenger til de samme cellene (`endRun`).
   */
  let run: { start: number; at: Selection } | undefined;
  const running = () => (run?.at === selection() ? run : undefined);

  const endRun = () => void (run = undefined);

  function tab(dc: number) {
    const { active } = selection();
    const start = running()?.start ?? active.col;
    const to = moved(active, dc, 0);
    const at = { active: to, end: to };
    run = { start, at };
    setSelection(at);
    view.reveal(to);
  }

  /** Enter: ned (eller opp) en rad, etter en Tab-rekke til kolonnen den startet i. */
  function enter(dr: number) {
    const { active } = selection();
    const col = running()?.start ?? active.col;
    select(moved({ ...active, col }, 0, dr));
  }

  const focus = () => dom.sink.focus({ preventScroll: true });

  /** Rediger cellen `at`; den som nettopp har flyttet merkingen, sender cellen med. */
  function begin(mode: Mode, text?: string, at = selection().active) {
    view.reveal(at);
    const value = text ?? view.inputOf(at);
    const next = { active: at, end: at };
    // Å skrive i cellen Tab gikk til, er fortsatt samme rekke.
    const same = running();
    const { active } = selection();
    if (same && at.col === active.col && at.row === active.row) same.at = next;
    setSelection(next);
    setEditing({ at, mode, text: value, original: view.inputOf(at) });
  }

  const setText = (text: string) => setEditing((e) => e && { ...e, text });

  function commit() {
    const current = editing();
    if (!current) return;
    setEditing(undefined);
    if (!changedCell(current)) return;
    const name = cellName(current.at);
    view.setKnown({ name, input: current.text });
    void edit(() => sheetApi.set(name, current.text), name);
  }

  function cancel() {
    setEditing(undefined);
  }

  function clearSelection() {
    const range = rangeName(selection());
    void edit(() => sheetApi.clear(range));
  }

  // Feltet er tomt når det ikke redigeres, så neste tegn starter fra blankt.
  createEffect(
    () => {
      const e = editing();
      return e && e.mode !== "bar" ? e.text : "";
    },
    (value) => {
      if (dom.sink.value !== value) dom.sink.value = value;
    },
  );

  return {
    editing,
    setEditing,
    select,
    step,
    tab,
    enter,
    endRun,
    focus,
    begin,
    setText,
    commit,
    cancel,
    clearSelection,
  };
}
