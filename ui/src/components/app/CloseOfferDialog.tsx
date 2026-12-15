import { Show } from "solid-js";
import { closeOffer, downloadDocument, setCloseOffer } from "../../document/files";
import { t } from "../../i18n";
import Dialog from "../common/Dialog";

/**
 * Webappen: eleven valgte å bli da nettleseren spurte før lukking. Nettleserens spørsmål har ikke
 * knapper, så her tilbys nedlasting. Lukkes fanen, slettes dokumentet i nettleseren.
 */
export default function CloseOfferDialog() {
  const stay = () => setCloseOffer(false);
  return (
    <Show when={closeOffer()}>
      <Dialog title={t("web.close.title")} onCancel={stay}>
        <p>{t("web.close.text")}</p>
        <div class="actions">
          <button type="button" class="leading" onClick={stay}>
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
