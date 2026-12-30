import { createSignal, Show } from "solid-js";
import { rescueDiscard, rescueDownload } from "../../backend/transport";
import { t } from "../../i18n";
import { rescue, setRescue } from "../../state/recovery";
import Dialog from "../common/Dialog";
import ConfirmDiscard from "./ConfirmDiscard";

/**
 * Webappen: en ny motor kunne ikke bygge opp kopien av dokumentet (L5-C-6). Kopien beholdes til
 * eleven har forkastet den uttrykkelig, eller har svart ja på at nedlastingen ble lagret: siden får
 * ikke vite om nettleserens lagring ble avbrutt, så en nedlasting alene forkaster ingenting.
 */
export default function RescueDialog() {
  /** Navnet på filen siden har startet nedlastingen av; satt mens eleven skal bekrefte lagringen. */
  const [asked, setAsked] = createSignal<string>();
  const [discarding, setDiscarding] = createSignal(false);
  const close = () => {
    rescueDiscard();
    setDiscarding(false);
    setAsked(undefined);
    setRescue(undefined);
  };
  return (
    <Show when={rescue()}>
      {(reason) => (
        <Dialog title={t("engine.rescue.title")}>
          <p>
            {asked() === undefined
              ? t("engine.rescue.text", { reason: reason() })
              : t("engine.rescue.asked", { name: asked() ?? "" })}
          </p>
          <div class="actions">
            <Show
              when={asked() !== undefined}
              fallback={
                <ConfirmDiscard
                  label={t("engine.rescue.discard")}
                  asking={discarding()}
                  onAsk={setDiscarding}
                  onDiscard={close}
                >
                  <button
                    type="button"
                    class="tekstknapp primar"
                    autofocus
                    onClick={() => setAsked(rescueDownload())}
                  >
                    {t("engine.rescue.download")}
                  </button>
                </ConfirmDiscard>
              }
            >
              <button type="button" class="leading" onClick={() => setAsked(undefined)}>
                {t("engine.rescue.no")}
              </button>
              <button type="button" class="tekstknapp primar" autofocus onClick={close}>
                {t("engine.rescue.yes")}
              </button>
            </Show>
          </div>
        </Dialog>
      )}
    </Show>
  );
}
