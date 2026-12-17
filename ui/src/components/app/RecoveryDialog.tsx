import { createSignal, onSettled, Show } from "solid-js";
import { api } from "../../backend/api";
import { showAppNotices } from "../../document/appdata";
import { releaseLaunched } from "../../document/files";
import { t } from "../../i18n";
import { loadView } from "../../state/prefs";
import { fail, followTasks } from "../../state";
import { forgetLaunchedFile } from "../../backend/transport";
import Dialog from "../common/Dialog";

/** Tilbyr sikkerhetskopien fra en økt som ikke ble avsluttet. */
export default function RecoveryDialog() {
  const [name, setName] = createSignal<string>();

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
    setName(undefined);
    try {
      await api.recover(accept);
      // Det gjenopprettede er ulagret og har ingen fil. Ba systemet appen åpne fila arbeidet kom
      // fra, glemmes den, så «Ikke lagre» før byttet ikke sletter arbeidet og kopien (R3 T1-C-6).
      // En annen fil venter og åpnes som ellers (E38 (22)).
      if (accept) await forgetLaunchedFile();
      // Etter «Forkast» har motoren sett etter en kopi til fra et annet krasj (E26 (1)).
      else {
        const next = await api.recoverable();
        if (next != null) return void setName(next);
      }
    } catch (reason) {
      fail(reason);
    }
    await followTasks();
    // Henter også innholdet.
    await loadView();
    await showAppNotices();
    releaseLaunched("recovery");
  }

  return (
    <Show when={name()}>
      {(found) => (
        // Spørsmålet må besvares: før det er gjort, tas det ingen ny sikkerhetskopi.
        <Dialog title={t("recovery.title")}>
          <p>{t("recovery.text", { name: found() })}</p>
          <div class="actions">
            <button type="button" class="leading" onClick={() => void answer(false)}>
              {t("recovery.discard")}
            </button>
            <button
              type="button"
              class="tekstknapp primar"
              autofocus
              onClick={() => void answer(true)}
            >
              {t("recovery.restore")}
            </button>
          </div>
        </Dialog>
      )}
    </Show>
  );
}
