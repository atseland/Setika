// Vinkelenheten velges i Innstillinger → Regning. Merket vises bare når den ikke er standard
// (Grader), så panelhodet er rent i vanlig bruk. Et trykk bytter tilbake til radianer.
import { Show } from "solid-js";
import { t } from "../../i18n";
import { inDegrees, setDegrees } from "../../state/prefs";
import { fail } from "../../state";
import "../../styles/angle.css";

export default function AngleBadge() {
  return (
    <Show when={inDegrees()}>
      <button
        type="button"
        class="angle-badge"
        data-unit="degrees"
        aria-label={t("angle.badge.inDegrees")}
        title={t("angle.badge.inDegrees")}
        onClick={() => void setDegrees(false).catch(fail)}
      >
        {/* Kompakt verktøylinje viser bare «°» (D344: linja får plass ned til 800 px). */}
        <span class="angle-badge-lang">{t("angle.badge.degrees")}</span>
        <span class="angle-badge-kort" aria-hidden="true">
          °
        </span>
      </button>
    </Show>
  );
}
