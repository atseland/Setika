// Hjelpeknappene over inntastingen (D344 K3): Løs, Faktoriser, Integral og «Flere». De virker på
// det som er skrevet. «Flere» er en egen meny (`CasCtx.moreItems`, C2), ikke radmenyen.
import { For } from "solid-js";

import { t } from "../../i18n";
import { selectTool } from "../../toolbox/geometryTools";
import { operationId, operationTitle } from "../../toolbox/workTools";
import { operate } from "./CasTools";
import { PRIMARY, type CasCtx } from "./CasController";
import { ariaBool } from "../../shared/aria";

export default function CasComposerHelpers(props: { ctx: CasCtx; row: number }) {
  // oxlint-disable-next-line solid/reactivity -- `ctx` er samme objekt så lenge CAS-panelet lever
  const ctx = props.ctx;
  return (
    <div
      class="hjelpeknapper"
      role="group"
      aria-label={t("cas.helpers")}
      // Markøren blir stående i feltet når en knapp klikkes.
      onPointerDown={(e) => e.preventDefault()}
      onMouseDown={(e) => e.preventDefault()}
    >
      <For each={PRIMARY}>
        {(mode) => (
          <button
            type="button"
            class="tekstknapp kant"
            onClick={() => selectTool(operationId(mode), () => operate(ctx, mode, props.row))}
          >
            {operationTitle(mode)}
          </button>
        )}
      </For>
      <button
        type="button"
        class="tekstknapp"
        aria-haspopup="menu"
        aria-expanded={ariaBool(ctx.more() !== undefined)}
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
