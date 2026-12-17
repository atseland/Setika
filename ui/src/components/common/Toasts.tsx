// Meldingene: feil som blir stående til de lukkes, og beskjeder som forsvinner av seg selv.
import { createEffect, createSignal, For, Show } from "solid-js";
import { deliveryMode } from "../../answers/delivery";
import { t } from "../../i18n";
import { app } from "../../state/layout";
import { dismissNotice, duration, notices, setToast, toast } from "../../state/toast";
import Icon from "./Icon";

function Close(props: { onClose: () => void }) {
  return (
    <button
      type="button"
      class="ikonknapp"
      aria-label={t("common.close")}
      onClick={() => props.onClose()}
    >
      <Icon name="close" />
    </button>
  );
}

export default function Toasts() {
  // Beskjeden blir stående så lenge pekeren eller fokus er på den.
  const [held, setHeld] = createSignal(false, { ownedWrite: true });
  createEffect(
    () => {
      const shown = toast();
      // Varigheten regnes av teksten (lesetid), så den leses her og følger språket. En ny beskjed
      // gir et nytt objekt, så tidtakeren starter på nytt også når varigheten er den samme.
      return { ms: shown && !held() ? duration(shown) : undefined };
    },
    ({ ms }) => {
      if (ms === undefined) return;
      // Tidtakeren meldes ikke til `track`: grensesnittet er ledig mens beskjeden står.
      const timer = setTimeout(() => setToast(undefined), ms);
      return () => clearTimeout(timer);
    },
  );
  // En kvittering hører til der den ble gitt: byttes arbeidsområde, eller forlates forhåndsvisningen,
  // trekkes den (feil og beskjeder med knapp har egne regler).
  let place: string | undefined;
  createEffect(
    () => ({ now: `${app()}/${deliveryMode()}`, shown: toast() }),
    ({ now, shown }) => {
      if (place !== undefined && place !== now && shown && !shown.action && shown.kind !== "error")
        setToast(undefined);
      place = now;
    },
  );
  const close = () => {
    setHeld(false);
    setToast(undefined);
  };
  // Et tilbud som ikke lenger gjelder, trekkes.
  createEffect(
    () => toast()?.valid?.() === false,
    (gone) => {
      if (gone) close();
    },
  );

  return (
    <div class="toasts">
      <For each={notices()}>
        {(text) => (
          <div class="toast error-toast" role="alert">
            <span>{text()}</span>
            <Close onClose={() => dismissNotice(text)} />
          </div>
        )}
      </For>
      {/* Området finnes hele tiden, så skjermleseren får med seg det nye innholdet. */}
      <div role="status">
        <Show when={toast()}>
          {(shown) => (
            <div
              class={["toast", { "error-toast": shown().kind === "error" }]}
              onPointerEnter={() => setHeld(true)}
              onPointerLeave={() => setHeld(false)}
              onFocusIn={() => setHeld(true)}
              onFocusOut={() => setHeld(false)}
            >
              <span>{shown().text()}</span>
              <For each={[shown().action, shown().second].filter((o) => o !== undefined)}>
                {(offer) => (
                  <button
                    type="button"
                    class="tekstknapp kant toast-action"
                    onClick={() => {
                      close();
                      offer.run();
                    }}
                  >
                    {offer.label()}
                  </button>
                )}
              </For>
              <Close onClose={close} />
            </div>
          )}
        </Show>
      </div>
    </div>
  );
}
