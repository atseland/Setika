import { createSignal, Show } from "solid-js";
import { closeOffer, downloadDocument, reloadAnyway, setCloseOffer } from "../../document/files";
import { t } from "../../i18n";
import Dialog from "../common/Dialog";
import { UncomputedRows } from "./CloseDialog";

/**
 * Webappen: eleven valgte å bli da nettleseren spurte før lukking (eller nettleseren avbrøt
 * omlastingen uten å spørre). Nettleserens spørsmål har ikke knapper, så her tilbys nedlasting, og
 * omlasting likevel: den henter arbeidet fram igjen fra kopien i nettleseren (T31). Lukkes fanen,
 * slettes dokumentet i nettleseren. Dialogen krever et svar, så den har ikke lukkekryss (D334);
 * Esc er «Fortsett å arbeide». Mens kopien tas før omlastingen, står dialogen åpen og sperrer
 * arbeidsflaten, så ingenting skrives etter kopien; går det galt, står den der fortsatt.
 */
export default function CloseOfferDialog() {
  const [busy, setBusy] = createSignal(false);
  const stay = () => setCloseOffer(undefined);
  // Uten `onCancel` mens den er opptatt, lukker ikke Esc, og dialogen åpnes igjen om nettleseren
  // lukker den likevel (`Dialog`).
  return (
    <Show
      when={!closeOffer()?.rowsOnly}
      fallback={
        // Dokumentet er lagret; bare radene som ikke er regnet ut, ville gått tapt (D396).
        <Dialog title={t("close.rowsTitle")} onCancel={stay}>
          <UncomputedRows />
          <div class="actions">
            <button type="button" class="tekstknapp primar" autofocus onClick={stay}>
              {t("close.rowsBack")}
            </button>
          </div>
        </Dialog>
      }
    >
      <Show when={closeOffer()}>
        <Dialog title={t("web.close.title")} onCancel={busy() ? undefined : stay}>
          <p>{t("web.close.text")}</p>
          <UncomputedRows />
          <div class="actions">
            <button
              type="button"
              class="leading tekstknapp"
              disabled={busy()}
              onClick={() => {
                setBusy(true);
                // Lykkes det, lastes siden på nytt; ellers kommer et varsel, og eleven velger igjen.
                void reloadAnyway().finally(() => setBusy(false));
              }}
            >
              {busy() ? t("web.close.reloading") : t("web.close.reload")}
            </button>
            <button type="button" disabled={busy()} onClick={stay}>
              {t("web.close.stay")}
            </button>
            <button
              type="button"
              class="tekstknapp primar"
              autofocus
              disabled={busy()}
              onClick={() => {
                stay();
                void downloadDocument();
              }}
            >
              {t("web.close.download")}
            </button>
          </div>
        </Dialog>
      </Show>
    </Show>
  );
}
