// Radfunksjonene i CAS-loggen (bølge 1R): det eleven gjør med et objekt, gjøres fra
// raden som eier objektet (`rowObject`). Under svaret: merknader om søket og glideren. I høyre
// kolonne: Egenskaper. Radmenyen (D344 K2, F3): «Definisjonsmengde …» på funksjonsrader, «Gi nytt
// navn» og «Innstillinger» når raden har et objekt. Tasten F2 på raden gir nytt navn (`casRowKeys`).
import { type Accessor, Show } from "solid-js";
import { type CasRow as CasRowDto, type ObjectDto } from "../../backend/api";
import { t } from "../../i18n";
import { ANALYSIS_ICONS } from "../../toolbox/objectActions";
import { announce } from "../../shared/a11y";
import { openProperties, setRenaming, toggleMark } from "../../state/selection";
import { casRows, documentState } from "../../state";
import { type CasCtx } from "./CasController";
import { type MenuItem } from "../common/ContextMenu";
import CasRowSlider from "./CasRowSlider";
import { rowObject, rowObjectMemo } from "./CasRowObject";
import SearchNotes, { ExtremumNote } from "./SearchNotes";
import { openDomain } from "../../cas/functionDomain";
import { fillDomain } from "./CasTools";

export type CasRowSlotProps = {
  ctx: CasCtx;
  /** Radnummeret (1, 2, …). */
  row: number;
  /** Den lagrede raden fra motoren. */
  slot: Accessor<CasRowDto>;
};

/** Funksjonen med navn i planet som raden eier, ellers `undefined` (definisjonsmengde). */
const functionOf = (slot: CasRowDto | undefined) => {
  if (documentState().surface !== "plane") return undefined;
  const object = rowObject(slot);
  return object?.kind === "function" && !!object.name ? object : undefined;
};

/**
 * Under svaret i en lagret rad: hvordan et punkt er funnet, og glideren. Vises bare når raden
 * ikke er redigert.
 */
export function CasRowBelow(props: CasRowSlotProps) {
  // `slot` er en accessor som står så lenge raden lever (CasRow); memoet leser den.
  // oxlint-disable-next-line solid/reactivity
  const object = rowObjectMemo(props.slot);
  return (
    <>
      <Show when={object()}>
        {(found) => (
          <>
            <ExtremumNote object={found()} />
            <SearchNotes object={found()} />
            {/* En funksjon uten verdier eller som er for tung, har ingen graf. Den generelle
                løsningen av en differensiallikning sier i merknaden hvorfor (startverdi). */}
            <Show when={found().noValues && !props.slot().generalSolution}>
              <p class="hint">{t("flow.noGraph")}</p>
            </Show>
            <Show when={found().tooHeavy}>
              <p class="hint">{t("flow.tooHeavy")}</p>
            </Show>
          </>
        )}
      </Show>
      <CasRowSlider {...props} />
    </>
  );
}

/** Knapper i høyre kolonne på en lagret rad, før Slett: Egenskaper for objektet raden eier. */
export function CasRowSide(props: CasRowSlotProps) {
  // `slot` er en accessor som står så lenge raden lever (CasRow); memoet leser den.
  // oxlint-disable-next-line solid/reactivity
  const object = rowObjectMemo(props.slot);
  return (
    <Show when={object()}>
      {(found) => (
        <button
          type="button"
          class="ikonknapp cas-props"
          aria-label={t("cas.properties", { row: props.row })}
          title={t("cas.properties", { row: props.row })}
          onPointerDown={(e) => e.preventDefault()}
          onMouseDown={(e) => e.preventDefault()}
          onClick={() => openProperties(found().id)}
        >
          <svg class="ik" viewBox="0 0 24 24" aria-hidden="true">
            <path d={ANALYSIS_ICONS.properties} />
          </svg>
        </button>
      )}
    </Show>
  );
}

/**
 * Derivert: en ny rad `f'(x) := Derivert(f)` som tegner den deriverte. `Derivert(f)`
 * alene svarer bare med uttrykket. Står den deriverte alt i en rad, går markøren dit.
 */
export function derive(ctx: CasCtx, fn: ObjectDto) {
  const name = `${fn.name}'`;
  const there = casRows().findIndex((r) => r.defines === name);
  if (there >= 0) return ctx.focusRow(there + 1);
  // Variabelen står i definisjonen: `s(t) = t^3`.
  const variable = /^[^(]*\(([^)]*)\)/.exec(fn.text)?.[1]?.trim() || "x";
  ctx.append(`${name}(${variable}) := Derivert(${fn.name})`, "exact");
}

/**
 * Radmenyen for rad `row` (D344 K2, F3). Tom når raden ikke er lagret, er redigert eller ikke har
 * noe objekt; da åpnes ingen meny (PLs valg 2026-12-18).
 */
export function casRowMenuItems(ctx: CasCtx, row: number): MenuItem[] {
  const slot = casRows()[row - 1];
  const object = rowObject(slot);
  if (!object || ctx.changed(row)) return [];
  const fn = functionOf(slot);
  const variable = fn && (openDomain(slot.input) ?? "");
  return [
    // Har raden alt en definisjonsmengde, står markøren etter den, så eleven kan endre den
    // (agentens forslag).
    ...(variable !== undefined
      ? [
          {
            label: t("cas.domain"),
            run: () => (variable ? fillDomain(ctx, row, variable) : ctx.focusRow(row)),
          },
        ]
      : []),
    ...(object.name ? [{ label: t("row.rename"), run: () => setRenaming(object.id) }] : []),
    { label: t("row.settings"), run: () => openProperties(object.id) },
  ];
}

/**
 * Tastene på en lagret rad som eier et objekt: Shift+F10 og menytasten åpner radmenyen, og F2 gir
 * nytt navn. `true` når tasten er brukt.
 */
export function casRowKeys(ctx: CasCtx, event: KeyboardEvent, row: number): boolean {
  if (event.key === "ContextMenu" || (event.key === "F10" && event.shiftKey)) {
    const box = (event.target as Element).getBoundingClientRect();
    ctx.openRowMenu(row, box.left, box.bottom + 4);
    return true;
  }
  const object = rowObject(casRows()[row - 1]);
  // Feltet viser en annen tekst enn den lagrede: objektet er ikke det eleven ser på (U5).
  if (!object || ctx.changed(row)) return false;
  // Ctrl/Cmd+Skift+mellomrom merker eller avmerker raden, som Ctrl/Cmd-klikk. (Ctrl/Cmd+mellomrom
  // er forslagslista i feltet.)
  if (
    (event.ctrlKey || event.metaKey) &&
    event.shiftKey &&
    !event.altKey &&
    event.code === "Space"
  ) {
    announce(t(toggleMark(object.id) ? "cas.marked" : "cas.unmarked", { row }));
    return true;
  }
  if (event.key === "F2" && object.name) setRenaming(object.id);
  else return false;
  return true;
}
