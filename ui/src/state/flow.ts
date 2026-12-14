// Flyten i grensesnittet: beskjeder med «Angre», og de motorkommandoene den trenger
// (crates/skolecas-api/src/flow.rs og sheet/clipboard.rs).
import { t } from "../i18n";
import { change, documentState, pauseAll } from "../state";
import "../styles/flow.css";
import { inform } from "./toast";
import type { Wording } from "../shared/wording";
import { call } from "../backend/transport";
import type { DeleteReport } from "../generated/dto";
export type { DeleteReport };

export const flowApi = {
  /** Ta et øyeblikksbilde av området; gir teksten til utklippstavlen. */
  sheetClip: (range: string, cut: boolean) => call("sheet_clip", { range, cut }),
  /** Lim inn: fra øyeblikksbildet når teksten er den som ble kopiert her. */
  sheetPasteClip: (destination: string, text: string) =>
    call("sheet_paste_clip", { destination, text }),
  deleteReporting: (id: number) => call("delete_reporting", { id }),
  /** Angre, men bare hvis innholdet fortsatt har nummeret `revision`. */
  undoAt: (revision: number) => call("undo_at", { revision }),
  nudgePoint: (id: number, delta: [number, number, number], unitsPerPx: number) =>
    call("nudge_point", { id, delta, unitsPerPx }),
  statsColumns: (range: string) => call("stats_columns", { range }),
};

/**
 * Si fra om et steg i dokumentet, med «Angre». `revision` er innholdsnummeret etter steget; har
 * noe annet skjedd siden, ville knappen tatt feil steg, så beskjeden trekkes.
 */
export function informStep(text: Wording, revision = documentState().revision) {
  inform(text, "info", {
    action: {
      label: () => t("flow.undo"),
      run: () => {
        pauseAll();
        void change(flowApi.undoAt(revision));
      },
    },
    valid: () => documentState().revision === revision,
  });
}
