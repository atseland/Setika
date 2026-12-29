// Beskjeden når noe ikke lot seg laste, med «Prøv igjen». Hjelper ikke det, kan eleven laste siden
// på nytt i webappen. Brukes av `LoadGuard`, mattefeltet og Python-panelet.
import { createSignal, Show, untrack } from "solid-js";
import { inWeb, logError } from "../../backend/transport";
import { uncomputedRows } from "../../cas/drafts";
import { reloadAnyway, setCloseOffer } from "../../document/files";
import { t } from "../../i18n";
import { ariaBool } from "../../shared/aria";
import { inTao } from "../../web/tao";

/** Eleven får arbeidet tilbake (`reloadAnyway`), men ikke rader som ikke er regnet ut: da spør
 * dialogen først (D396). */
function reload() {
  if (uncomputedRows().length > 0) setCloseOffer({ rowsOnly: false });
  else void reloadAnyway();
}

export default function RetryMessage(props: {
  /** Hva som ikke ble lastet. */
  text: string;
  /** Nytt forsøk; avvises når det feilet igjen. Kalleren tar bort beskjeden når det lykkes. */
  retry: () => Promise<unknown>;
  /** Forsøk eleven alt har gjort, når beskjeden bygges på nytt. */
  attempts?: number;
  /** `true`: på én linje, der et felt skulle stått. */
  inline?: boolean;
}) {
  const [attempts, setAttempts] = createSignal(untrack(() => props.attempts ?? 0));
  const [busy, setBusy] = createSignal(false);

  async function retry() {
    if (busy()) return;
    setBusy(true);
    try {
      await props.retry();
    } catch (reason) {
      logError(reason);
      setAttempts((n) => n + 1);
    }
    setBusy(false);
  }

  // Et nytt forsøk hjelper ikke alltid: WebKit husker at en fil delen trenger, feilet, også når
  // nettet er tilbake, og etter en utrulling finnes ikke filene til en gammel fane. I TAO har prøven
  // tilstanden, så der laster ikke Setika siden på nytt.
  const offersReload = () => inWeb && !inTao && attempts() > 0;
  return (
    <div class={["lastefeil", props.inline ? "lastefeil-linje" : "tomtilstand"]}>
      {/* Teksten bytter mens det prøves, så skjermleseren leser den igjen når det feiler igjen. */}
      <p role="alert">
        {busy()
          ? t("part.retrying")
          : offersReload()
            ? `${props.text} ${t("part.reloadHelps")}`
            : props.text}
      </p>
      <div class="lastefeil-valg">
        <button
          type="button"
          class="tekstknapp kant"
          aria-disabled={ariaBool(busy())}
          onClick={() => void retry()}
        >
          {t("common.retry")}
        </button>
        <Show when={offersReload()}>
          <button type="button" class="tekstknapp kant" onClick={reload}>
            {t("web.close.reload")}
          </button>
        </Show>
      </div>
    </div>
  );
}
