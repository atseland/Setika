import { createSignal, onSettled, Show } from "solid-js";
import { api } from "../../backend/api";
import { showAppNotices } from "../../document/appdata";
import { releaseLaunched, save } from "../../document/files";
import { t } from "../../i18n";
import { loadView } from "../../state/prefs";
import { fail, followTasks } from "../../state";
import { forgetLaunchedFile } from "../../backend/transport";
import Dialog from "../common/Dialog";
import ConfirmDiscard from "./ConfirmDiscard";

/**
 * Tilbyr sikkerhetskopiene fra økter som ikke ble avsluttet, én om gangen (E26 (1)). Er det åpne
 * arbeidet ulagret (en kopi som nettopp er gjenopprettet), lagres det før neste kopi gjenopprettes,
 * så den ikke erstatter det.
 */
export default function RecoveryDialog() {
  const [name, setName] = createSignal<string>();
  /** Det åpne arbeidet er ulagret: «Gjenopprett» lagrer det først. */
  const [saveFirst, setSaveFirst] = createSignal(false);
  /** Forkastingen kan ikke angres, så den må bekreftes, som i webappen (`TabRecoveryDialog`). */
  const [discarding, setDiscarding] = createSignal(false);

  onSettled(() => {
    // En fil systemet ba appen åpne, venter til spørsmålet er besvart: å åpne den fjerner kopien.
    api
      .recoverable()
      .then((found) => {
        setName(found ?? undefined);
        if (found == null) releaseLaunched("recovery");
      })
      .catch((reason) => {
        fail(reason);
        releaseLaunched("recovery");
      });
  });

  async function answer(accept: boolean) {
    const offered = name();
    setName(undefined);
    setDiscarding(false);
    try {
      // Avbryter eleven lagringen, står spørsmålet igjen.
      if (accept && saveFirst() && !(await save())) return void setName(offered);
      await api.recover(accept);
      // Det gjenopprettede er ulagret og har ingen fil. Ba systemet appen åpne fila arbeidet kom
      // fra, glemmes den, så «Ikke lagre» før byttet ikke sletter arbeidet og kopien (R3 T1-C-6).
      // En annen fil venter og åpnes som ellers (E38 (22)).
      if (accept) await forgetLaunchedFile();
    } catch (reason) {
      fail(reason);
    }
    await followTasks();
    // Henter også innholdet.
    await loadView();
    try {
      // Motoren har sett etter en kopi til fra et annet krasj, også etter en gjenoppretting.
      const next = await api.recoverable();
      if (next != null) {
        setSaveFirst((await api.documentState()).dirty);
        return void setName(next);
      }
    } catch (reason) {
      fail(reason);
    }
    await showAppNotices();
    releaseLaunched("recovery");
  }

  return (
    <Show when={name()}>
      {(found) => (
        // Spørsmålet må besvares: før det er gjort, tas det ingen ny sikkerhetskopi.
        <Dialog title={t("recovery.title")}>
          <p>{t("recovery.text", { name: found() })}</p>
          <Show when={saveFirst()}>
            <p>{t("recovery.saveFirst")}</p>
          </Show>
          <div class="actions">
            <ConfirmDiscard
              label={t("recovery.discard")}
              asking={discarding()}
              onAsk={setDiscarding}
              onDiscard={() => void answer(false)}
            >
              <button
                type="button"
                class="tekstknapp primar"
                autofocus
                onClick={() => void answer(true)}
              >
                {saveFirst() ? t("recovery.saveAndRestore") : t("recovery.restore")}
              </button>
            </ConfirmDiscard>
          </div>
        </Dialog>
      )}
    </Show>
  );
}
