import { createSignal, onSettled, Show } from "solid-js";
import { api } from "../api";
import { settleEdits } from "../documentScope";
import {
  isChangedOnDisk,
  isDownloadUnconfirmed,
  resolveChangedOnDisk,
  save,
  setDownloadUnconfirmed,
  setWaiting,
  waiting,
} from "../files";
import { t } from "../i18n";
import { documentState, pauseAll, refresh } from "../state";
import { inWeb, logError, onHost, reasonText } from "../transport";
import Dialog from "./Dialog";

/** Spør om ulagrede endringer før vinduet lukkes eller dokumentet byttes ut. */
export default function CloseDialog() {
  const [closing, setClosing] = createSignal(false);
  const [problem, setProblem] = createSignal<string>();
  /** Webappen: navnet på filen som lastes ned før dokumentet byttes; spørsmålet om den ble lagret. */
  const [downloaded, setDownloaded] = createSignal<string>();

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
    // I webappen er lagring en nedlasting som kan avbrytes uten at siden får vite det: fra den
    // starter, til brukeren svarer ja på at filen ble lagret, regnes dokumentet som ulagret (også om
    // fanen lukkes mens spørsmålet står åpent).
    const unconfirmed = isDownloadUnconfirmed();
    if (keep && inWeb) setDownloadUnconfirmed(true);
    if (keep && !(await save())) {
      setDownloadUnconfirmed(unconfirmed);
      return;
    }
    // Spør før dokumentet forkastes.
    if (keep && inWeb) {
      setDownloaded(documentState().name ?? t("document.untitled"));
      return;
    }
    dismiss();
    await action?.();
  }

  /** Svaret på om nedlastingen ble lagret. Nei: dokumentet blir stående og regnes som ulagret. */
  async function confirmDownload(saved: boolean) {
    const action = waiting();
    setDownloaded(undefined);
    dismiss();
    if (!saved) return;
    setDownloadUnconfirmed(false);
    await action?.();
  }

  return (
    <>
      <Show when={downloaded()}>
        {(name) => (
          <Dialog title={t("replace.downloadTitle")} onCancel={() => void confirmDownload(false)}>
            <p>{t("replace.downloadText", { name: name() })}</p>
            <div class="actions">
              <button type="button" onClick={() => void confirmDownload(false)}>
                {t("replace.downloadNo")}
              </button>
              <button
                type="button"
                class="tekstknapp primar"
                autofocus
                onClick={() => void confirmDownload(true)}
              >
                {t("replace.downloadYes")}
              </button>
            </div>
          </Dialog>
        )}
      </Show>
      <Show when={!downloaded() && (closing() || waiting())}>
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
