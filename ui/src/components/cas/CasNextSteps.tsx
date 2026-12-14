// «Neste steg»-knappene. Under en rad fører de svaret videre; under inntastingen virker de på det
// som er skrevet. «Flere» åpner radens meny (`CasCtx.moreItems`), som CasPanel tegner.
import { For, Show } from "solid-js";

import { t } from "../../i18n";
import { isDataset, openRegression } from "../../sheet/regression";
import { casRows, documentState } from "../../state";
import { selectTool } from "../../toolbox/geometryTools";
import { operationId, operationTitle, type Operation } from "../../toolbox/workTools";
import { operate } from "./CasTools";
import { rowObject } from "./CasRowObject";
import { PRIMARY, type CasCtx } from "./CasController";
import { ariaBool } from "../../shared/aria";

export default function CasNextSteps(props: {
  ctx: CasCtx;
  row: number;
  saved: boolean;
  figure?: boolean;
  /** Objektet raden eier; er det et datasett, tilbys «Regresjon …» (inngang B). */
  object?: number;
}) {
  // oxlint-disable-next-line solid/reactivity -- `ctx` er samme objekt så lenge CAS-panelet lever
  const ctx = props.ctx;
  const shortcuts = (): Operation[] => {
    if (props.figure) return [];
    const slot = props.saved ? casRows()[props.row - 1] : undefined;
    if (slot && documentState().surface === "plane" && rowObject(slot)?.kind === "function")
      return ["roots", "extrema", "derivative", "intersections"];
    if (slot && !slot.defines && slot.input.includes("=")) return ["solve", "nSolve", "factor"];
    return PRIMARY;
  };
  const label = (op: Operation) =>
    props.saved && op === "solve" && !ctx.text(props.row).includes("=")
      ? t("cas.next.solve")
      : operationTitle(op);
  return (
    <div
      class="nestesteg"
      role="group"
      aria-label={t("cas.next", { row: props.row })}
      // Markøren blir stående i raden når en knapp klikkes.
      onPointerDown={(e) => e.preventDefault()}
      onMouseDown={(e) => e.preventDefault()}
    >
      {/* En figurrad regnes ikke videre på: bare «Flere», med objektvalgene. */}
      <For keyed={false} each={shortcuts()}>
        {(mode) => (
          <button
            type="button"
            class="tekstknapp kant"
            onClick={() => selectTool(operationId(mode()), () => operate(ctx, mode(), props.row))}
          >
            {label(mode())}
          </button>
        )}
      </For>
      <Show when={props.saved && documentState().surface === "plane" && isDataset(props.object)}>
        <button type="button" class="tekstknapp kant" onClick={() => openRegression(props.object)}>
          {t("cas.next.regression")}
        </button>
      </Show>
      <button
        type="button"
        class="tekstknapp"
        aria-haspopup="menu"
        aria-expanded={ariaBool(ctx.more()?.row === props.row)}
        onClick={(e) => {
          const box = e.currentTarget.getBoundingClientRect();
          ctx.setMore({ x: box.left, y: box.bottom + 4, row: props.row, opener: e.currentTarget });
        }}
      >
        {t("cas.more")}
        <svg class="ik ik-s" viewBox="0 0 24 24" aria-hidden="true">
          <path d="m6 9 6 6 6-6" />
        </svg>
      </button>
    </div>
  );
}
