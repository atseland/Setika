import { createSignal, onSettled, Show } from "solid-js";
import { api } from "../../backend/api";
import { settleEdits } from "../../state/documentScope";
import {
  downloadQuestion,
  isChangedOnDisk,
  resolveChangedOnDisk,
  saveDocument,
  setWaiting,
  waiting,
} from "../../document/files";
import { t } from "../../i18n";
import { documentState, pauseAll, refresh } from "../../state";
import { logError, onHost, reasonText } from "../../backend/transport";
import Dialog from "../common/Dialog";

/** Spør om ulagrede endringer før vinduet lukkes eller dokumentet byttes ut. */
export default function CloseDialog() {
  const [closing, setClosing] = createSignal(false);
  const [problem, setProblem] = createSignal<string>();

  onSettled(() =>
    onHost<{ verify?: boolean } | null>(
      "close-requested",
      (request) => void ask(request?.verify === true),
    ),
  );

  /** `verify`: dokumentet i motoren er lagret, men noe (f.eks. det eleven nettopp skrev i
   * Python-panelet) kan være på vei dit. Send det først; mangler ingenting da, lukkes vinduet. */
  async function ask(verify: boolean) {
    if (verify) {
      let settled = true;
      try {
        await settleEdits();
        await refresh();
      } catch (reason) {
        // Et avvist utkast: spør, og «Lagre» viser feilen.
        logError(reason);
        settled = false;
      }
      if (settled && !documentState().dirty) {
        await api.closeWindow(false).catch(logError);
        return;
      }
    }
    pauseAll();
    setProblem(undefined);
    setClosing(true);
  }

  const dismiss = () => {
    setClosing(false);
    setWaiting(undefined);
    setProblem(undefined);
  };

  /** `keep`: lagre først. Avbrytes lagringen, blir spørsmålet stående. */
  async function answer(keep: boolean) {
    if (closing()) {
      try {
        // Det eleven har skrevet (f.eks. i Python-panelet) skal med; er det avvist, lagres ingenting.
        if (keep) await settleEdits();
        if (await api.closeWindow(keep)) dismiss();
      } catch (reason) {
        // Fila er endret på disk: ingenting er skrevet. Er den nå lagret (kopi eller overskriving),
        // er det bare å lukke.
        if (isChangedOnDisk(reason)) {
          if ((await resolveChangedOnDisk()) && (await api.closeWindow(false))) dismiss();
          return;
        }
        setProblem(t("save.failed", { reason: reasonText(reason) }));
      }
      return;
    }
    const action = waiting();
    if (keep) {
      // Webappen: lagringen er en nedlasting, og `saveDocument` spør om den ble lagret. Nei beholder
      // dokumentet, og det regnes fortsatt som ulagret. Avbrytes eller feiler lagringen, blir
      // spørsmålet her stående.
      const outcome = await saveDocument(false, false, { replacing: true });
      // Eleven trykket Avbryt mens lagringen pågikk (og kan ha endret noe siden): da skal ikke
      // handlingen kjøres, og et nyere spørsmål skal ikke lukkes her.
      if (waiting() !== action) return;
      if (outcome === "unconfirmed") dismiss();
      if (outcome !== "saved") return;
    }
    dismiss();
    await action?.();
  }

  return (
    <>
      <Show when={downloadQuestion()}>
        {(question) => (
          <Dialog title={t("replace.downloadTitle")} onCancel={() => question().answer(false)}>
            <p>
              {t(question().replacing ? "replace.downloadText" : "save.downloadText", {
                name: question().name,
              })}
            </p>
            <div class="actions">
              <button type="button" onClick={() => question().answer(false)}>
                {t(question().replacing ? "replace.downloadNo" : "save.downloadNo")}
              </button>
              <button
                type="button"
                class="tekstknapp primar"
                autofocus
                onClick={() => question().answer(true)}
              >
                {t("replace.downloadYes")}
              </button>
            </div>
          </Dialog>
        )}
      </Show>
      <Show when={!downloadQuestion() && (closing() || waiting())}>
        <Dialog title={t("close.title")} onCancel={dismiss}>
          <p>
            {t(closing() ? "close.text" : "replace.text", {
              name: documentState().name ?? t("document.untitled"),
            })}
          </p>
          <Show when={problem()}>
            <p class="error" role="alert">
              {problem()}
            </p>
          </Show>
          <div class="actions">
            <button type="button" class="leading" onClick={() => void answer(false)}>
              {t("close.discard")}
            </button>
            <button type="button" onClick={dismiss}>
              {t("close.cancel")}
            </button>
            <button
              type="button"
              class="tekstknapp primar"
              autofocus
              onClick={() => void answer(true)}
            >
              {t(documentState().name === null ? "close.saveAs" : "close.save")}
            </button>
          </div>
        </Dialog>
      </Show>
    </>
  );
}
