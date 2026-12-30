// Dialogene for innstillinger, egenskaper, eksport, utskrift, eksamensmodus og «Om Setika».
import { lazy, Match, Show, Switch } from "solid-js";
import { dialog, setDialog } from "../../state/commands";
import { closeProperties, propertiesFor, renaming, setRenaming } from "../../state/selection";
import RenameDialog from "../app/RenameDialog";
import { ExamEndDialog, ExamStartDialog, ExamSummaryDialog } from "../app/ExamDialogs";
import SettingsExport from "./SettingsExport";
import SettingsPreferences from "./SettingsPreferences";
import SettingsPrint from "./SettingsPrint";
import { t } from "../../i18n";
import Dialog from "../common/Dialog";
import LoadGuard from "../common/LoadGuard";
import { placeOverCas } from "./overCas";
import SettingsProperties, { propertiesTitle } from "./SettingsProperties";

// Lisenstekstene er over 100 kB; de lastes først når visningen åpnes.
const AboutDialog = lazy(() => import("../app/AboutDialog"));

export default function SettingsDialogs() {
  const close = () => setDialog(undefined);
  return (
    <>
      <Switch>
        <Match when={dialog() === "settings"}>
          <SettingsPreferences onClose={close} />
        </Match>
        <Match when={dialog() === "export"}>
          <SettingsExport onClose={close} />
        </Match>
        <Match when={dialog() === "print"}>
          <SettingsPrint onClose={close} />
        </Match>
        <Match when={dialog() === "examStart"}>
          <ExamStartDialog onClose={close} />
        </Match>
        <Match when={dialog() === "examEnd"}>
          <ExamEndDialog onClose={close} />
        </Match>
        <Match when={dialog() === "about"}>
          <LoadGuard
            load={AboutDialog.preload}
            frame={(message) => (
              <Dialog title={t("about.title")} onCancel={close} closable>
                {message}
              </Dialog>
            )}
          >
            <AboutDialog onClose={close} />
          </LoadGuard>
        </Match>
      </Switch>
      <Show when={propertiesFor()} keyed>
        {(ids) => (
          <Dialog
            title={propertiesTitle(ids)}
            onCancel={closeProperties}
            closable
            class="dialog-egenskaper"
            place={placeOverCas}
          >
            <SettingsProperties ids={ids} onClose={closeProperties} />
          </Dialog>
        )}
      </Show>
      <Show when={renaming()} keyed>
        {(id) => <RenameDialog id={id} onClose={() => setRenaming(undefined)} />}
      </Show>
      <ExamSummaryDialog />
    </>
  );
}
