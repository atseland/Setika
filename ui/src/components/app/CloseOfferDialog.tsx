import { Show } from "solid-js";
import { closeOffer, downloadDocument, reloadAnyway, setCloseOffer } from "../../document/files";
import { t } from "../../i18n";
import Dialog from "../common/Dialog";

/**
 * Webappen: eleven valgte å bli da nettleseren spurte før lukking (eller nettleseren avbrøt
 * omlastingen uten å spørre). Nettleserens spørsmål har ikke knapper, så her tilbys nedlasting, og
 * omlasting likevel: den henter arbeidet fram igjen fra kopien i nettleseren (T31). Lukkes fanen,
 * slettes dokumentet i nettleseren. Dialogen krever et svar, så den har ikke lukkekryss (D334);
 * Esc er «Fortsett å arbeide».
 */
export default function CloseOfferDialog() {
  const stay = () => setCloseOffer(false);
  return (
    <Show when={closeOffer()}>
      <Dialog title={t("web.close.title")} onCancel={stay}>
        <p>{t("web.close.text")}</p>
        <div class="actions">
          <button
            type="button"
            class="leading tekstknapp"
            onClick={() => {
              stay();
              void reloadAnyway();
            }}
          >
            {t("web.close.reload")}
          </button>
          <button type="button" onClick={stay}>
            {t("web.close.stay")}
          </button>
          <button
            type="button"
            class="tekstknapp primar"
            autofocus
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
  );
}
