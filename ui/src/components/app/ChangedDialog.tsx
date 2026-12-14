import { Show } from "solid-js";
import { changedAnswer } from "../../document/files";
import { t } from "../../i18n";
import { documentState } from "../../state";
import Dialog from "../common/Dialog";

/** Spør hva som skal skje når fila er endret på disk siden den ble åpnet eller lagret
 * (en annen maskin via en synkronisert mappe, eller et annet vindu). Ingenting er skrevet ennå. */
export default function ChangedDialog() {
  return (
    <Show when={changedAnswer()}>
      {(answer) => (
        <Dialog title={t("changed.title")} onCancel={() => answer()("cancel")}>
          <p>{t("changed.text", { name: documentState().name ?? t("document.untitled") })}</p>
          <div class="actions">
            <button type="button" class="leading" onClick={() => answer()("overwrite")}>
              {t("changed.overwrite")}
            </button>
            <button type="button" onClick={() => answer()("cancel")}>
              {t("changed.cancel")}
            </button>
            <button
              type="button"
              class="tekstknapp primar"
              autofocus
              onClick={() => answer()("copy")}
            >
              {t("changed.copy")}
            </button>
          </div>
        </Dialog>
      )}
    </Show>
  );
}
