// Eksport av grafikkvisningen som bilde, og av CAS-radene og objektene som tekstfiler.
import { createSignal, Show, untrack } from "solid-js";
import { copyImage, imageRequest, savePng } from "../../document/exporting";
import { t } from "../../i18n";
import { app, surfaceOf } from "../../state/layout";
import { prefsApi } from "../../backend/prefsApi";
import { copy3dImage, save3dPng } from "../../space/snapshot";
import Dialog from "../common/Dialog";
import { Check } from "./SettingsPreferences";
import { Segment } from "../view/ViewMenu";
import { reasonText } from "../../backend/transport";

export default function SettingsExport(props: { onClose: () => void }) {
  // Bildet tas fra visningen på flaten som er framme da dialogen ble åpnet: 3D-visningen i rommet,
  // grafikken i planet.
  const space = surfaceOf(untrack(app)) === "space";
  const [scale, setScale] = createSignal(2);
  const [transparent, setTransparent] = createSignal(false);
  const [status, setStatus] = createSignal<string>();
  const [problem, setProblem] = createSignal<string>();

  async function run(action: () => Promise<{ done: boolean } | void>, success: "saved" | "copied") {
    setStatus(undefined);
    setProblem(undefined);
    try {
      const result = await action();
      if (!result || result.done) setStatus(t(`export.${success}`));
    } catch (reason) {
      setProblem(t("export.failed", { reason: reasonText(reason) }));
    }
  }

  const request = () => imageRequest("graphics", scale(), transparent());
  const pdf = () =>
    space ? save3dPng(scale(), false, true) : savePng({ ...request(), transparent: false }, true);
  const png = () => (space ? save3dPng(scale(), transparent()) : savePng(request()));
  const copy = () => (space ? copy3dImage(scale(), transparent()) : copyImage(request()));

  return (
    <Dialog title={t("export.title")} onCancel={props.onClose} closable>
      <div class="wide-form">
        <fieldset class="export-group">
          <legend>{t("export.image")}</legend>
          <Segment<number>
            label="export.scale"
            value={scale()}
            options={[1, 2, 4].map((v) => [v, `${v}×`])}
            onChange={setScale}
          />
          <Check
            label={t("export.transparent")}
            checked={transparent()}
            onChange={setTransparent}
          />
          <div class="export-buttons">
            <button type="button" class="tekstknapp kant" onClick={() => void run(png, "saved")}>
              {t("export.png")}
            </button>
            <button type="button" class="tekstknapp kant" onClick={() => void run(pdf, "saved")}>
              {t("export.graphicPdf")}
            </button>
            <Show when={!space}>
              <button
                type="button"
                class="tekstknapp kant"
                onClick={() => void run(() => prefsApi.saveSvg(request()), "saved")}
              >
                {t("export.svg")}
              </button>
            </Show>
            <button type="button" class="tekstknapp kant" onClick={() => void run(copy, "copied")}>
              {t("export.copy")}
            </button>
          </div>
        </fieldset>
        <fieldset class="export-group">
          <legend>{t("export.data")}</legend>
          <div class="export-buttons">
            <button
              type="button"
              class="tekstknapp kant"
              onClick={() => void run(prefsApi.saveMarkdown, "saved")}
            >
              {t("export.markdown")}
            </button>
            <button
              type="button"
              class="tekstknapp kant"
              onClick={() => void run(prefsApi.saveCsv, "saved")}
            >
              {t("export.csv")}
            </button>
          </div>
        </fieldset>
        <Show when={status()}>
          <p class="hint" role="status">
            {status()}
          </p>
        </Show>
        <Show when={problem()}>
          <p class="error" role="alert">
            {problem()}
          </p>
        </Show>
        <div class="actions">
          <button type="button" class="tekstknapp primar" onClick={() => props.onClose()}>
            {t("common.close")}
          </button>
        </div>
      </div>
    </Dialog>
  );
}
