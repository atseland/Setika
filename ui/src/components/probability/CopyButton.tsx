// Kopieringsknappen etter kommandoen i CAS, nederst i grafikkfeltet (D340).
import { t } from "../../i18n";
import { fail } from "../../state";
import { inform } from "../../state/toast";

export default function CopyButton(props: { text: string }) {
  return (
    <button
      type="button"
      class="ikonknapp probability-copy"
      aria-label={t("probability.copyCommand")}
      title={t("probability.copyCommand")}
      onClick={() =>
        void navigator.clipboard
          .writeText(props.text)
          .then(() => inform(() => t("probability.copied")))
          .catch(fail)
      }
    >
      <svg class="ik" viewBox="0 0 24 24" aria-hidden="true">
        <path d="M8 8h12v12H8zM16 8V6a2 2 0 0 0-2-2H6a2 2 0 0 0-2 2v8a2 2 0 0 0 2 2h2" />
      </svg>
    </button>
  );
}
