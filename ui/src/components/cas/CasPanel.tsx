// CAS-visningen: nummererte rader med hver sin inntasting og sitt svar. `$n` følger svaret på rad
// n, `#n` kopierer det. Alt regnes ut i Rust.
//
// Delene: CasController (tilstand og handlinger), CasLog og CasRow (loggen og én rad), CasComposer
// (inntastingen nederst), CasComposerHelpers (hjelpeknappene og «Flere» ved inntastingen), CasTools
// (verktøyenes virkning på loggen) og CasRowExtras (radfunksjonene og radmenyen). Her settes de
// sammen, med menyene og dialogen til slutt.
import { onSettled, Show } from "solid-js";
import { registerCasTarget } from "../../cas/answerPick";
import { t } from "../../i18n";
import "../../styles/cas.css";
import ContextMenu from "../common/ContextMenu";
import SubstituteDialog from "./CasSubstituteDialog";
import CasLog from "./CasLog";
import CasComposer from "./CasComposer";
import { createCasController } from "./CasController";
import { useCasTools } from "./CasTools";

export default function CasPanel() {
  const ctx = createCasController();
  useCasTools(ctx);
  let panel!: HTMLDivElement;
  onSettled(() => registerCasTarget(panel, ctx.insertAnswer));

  return (
    <div
      class="panel-body cas-panel"
      // Klikk på svar (D342): svarene her settes inn i CAS-feltet; Alt+↑ henter fra radene her.
      data-answer-scope
      data-answers-cas
      ref={panel}
    >
      <CasLog ctx={ctx} />
      <CasComposer ctx={ctx} />
      <Show when={ctx.more()}>
        {(at) => (
          <ContextMenu
            x={at().x}
            y={at().y}
            label={t("cas.more")}
            items={ctx.moreItems(at().row)}
            returnFocus={at().opener}
            onClose={() => ctx.setMore(undefined)}
          />
        )}
      </Show>
      <Show when={ctx.rowMenu()}>
        {(at) => (
          <ContextMenu
            x={at().x}
            y={at().y}
            label={t("cas.rowMenu", { row: at().row })}
            items={ctx.rowMenuItems(at().row)}
            onClose={() => {
              const row = at().row;
              ctx.setRowMenu(undefined);
              // Feltet som var åpent, kan være borte; da går fokus tilbake til raden.
              queueMicrotask(() => {
                const now = document.activeElement;
                if (!now || now === document.body) ctx.focusRow(row, true);
              });
            }}
          />
        )}
      </Show>
      <Show when={ctx.reading()}>
        {(at) => (
          <ContextMenu
            x={at().x}
            y={at().y}
            label={t("cas.tag.menu")}
            items={ctx.readingItems(at().row)}
            returnFocus={at().opener}
            onClose={() => ctx.setReading(undefined)}
          />
        )}
      </Show>
      <Show when={ctx.substituting()}>
        <SubstituteDialog
          onApply={ctx.substitute}
          onCancel={() => ctx.setSubstituting(undefined)}
        />
      </Show>
    </div>
  );
}
