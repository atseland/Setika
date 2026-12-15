import { createSignal, Show } from "solid-js";
import { rescueDiscard, rescueDownload } from "../../backend/transport";
import { t } from "../../i18n";
import { rescue, setRescue } from "../../state/recovery";
import Dialog from "../common/Dialog";

/**
 * Webappen: en ny motor kunne ikke bygge opp kopien av dokumentet (L5-C-6). Kopien beholdes til
 * eleven har lastet den ned og sagt seg ferdig, eller forkastet den; ingen annen vei lukker dialogen.
 */
export default function RescueDialog() {
  const [saved, setSaved] = createSignal<string>();
  const close = () => {
    rescueDiscard();
    setSaved(undefined);
    setRescue(undefined);
  };
  return (
    <Show when={rescue()}>
      {(reason) => (
        <Dialog title={t("engine.rescue.title")}>
          <p>
            {saved() === undefined
              ? t("engine.rescue.text", { reason: reason() })
              : t("engine.rescue.downloaded", { name: saved() ?? "" })}
          </p>
          <div class="actions">
            <button type="button" class="leading" onClick={close}>
              {saved() === undefined ? t("engine.rescue.discard") : t("engine.rescue.done")}
            </button>
            <button
              type="button"
              class="tekstknapp primar"
              autofocus
              onClick={() => setSaved(rescueDownload())}
            >
              {t("engine.rescue.download")}
            </button>
          </div>
        </Dialog>
      )}
    </Show>
  );
}
