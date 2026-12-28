import { createSignal, onSettled, Show } from "solid-js";
import { api } from "../../backend/api";
import { rowsSettled, uncomputedNote, uncomputedRows } from "../../cas/drafts";
import { settleEdits } from "../../state/documentScope";
import { downloadQuestion, saveDocument, setWaiting, waiting } from "../../document/files";
import { t } from "../../i18n";
import { documentState, pauseAll, refresh } from "../../state";
import { logError, onHost, reasonText } from "../../backend/transport";
import Dialog from "../common/Dialog";

/** Spør om ulagrede endringer før vinduet lukkes eller dokumentet byttes ut. */
export default function CloseDialog() {
  /** Vinduet skal lukkes; `rowsOnly` som i `Waiting`. */
  const [closing, setClosing] = createSignal<{ rowsOnly: boolean }>();
  const [problem, setProblem] = createSignal<string>();

  onSettled(() =>
    onHost<{ verify?: boolean } | null>(
      "close-requested",
      (request) => void ask(request?.verify === true),
    ),
  );

  /** `verify`: dokumentet i motoren er lagret, men noe (f.eks. det eleven nettopp skrev i
   * Python-panelet) kan være på vei dit. Send det først; mangler ingenting da, lukkes vinduet. */
  async function ask(verify: boolean) {
    let rowsOnly = false;
    if (verify) {
      let settled = true;
      try {
        await settleEdits();
        await refresh();
        await rowsSettled();
      } catch (reason) {
        // Et avvist utkast: spør, og «Lagre» viser feilen.
        logError(reason);
        settled = false;
      }
      if (settled && !documentState().dirty) {
        if (uncomputedRows().length === 0) {
          await api.closeWindow(false).catch(logError);
          return;
        }
        rowsOnly = true;
      }
    }
    pauseAll();
    setProblem(undefined);
    setClosing({ rowsOnly });
  }

  const dismiss = () => {
    setClosing(undefined);
    setWaiting(undefined);
    setProblem(undefined);
  };

  /** `keep`: lagre først. Avbrytes lagringen, blir spørsmålet stående. */
  async function answer(keep: boolean) {
    if (closing()) {
      try {
        // Det eleven har skrevet (f.eks. i Python-panelet) skal med; er det avvist, lagres ingenting.
        if (keep) await settleEdits();
        if (await api.closeWindow(keep)) dismiss();
      } catch (reason) {
        setProblem(t("save.failed", { reason: reasonText(reason) }));
      }
      return;
    }
    const action = waiting();
    if (keep) {
      // Webappen: lagringen er en nedlasting, og `saveDocument` spør om den ble lagret. Nei beholder
      // dokumentet, og det regnes fortsatt som ulagret. Avbrytes eller feiler lagringen, blir
      // spørsmålet her stående.
      const outcome = await saveDocument(false, { replacing: true });
      // Eleven trykket Avbryt mens lagringen pågikk (og kan ha endret noe siden): da skal ikke
      // handlingen kjøres, og et nyere spørsmål skal ikke lukkes her.
      if (waiting() !== action) return;
      if (outcome === "unconfirmed") dismiss();
      if (outcome !== "saved") return;
    }
    dismiss();
    await action?.run();
  }

  return (
    <>
      <Show when={downloadQuestion()}>
        {(question) => (
          <Dialog title={t("replace.downloadTitle")} onCancel={() => question().answer(false)}>
            <p>
              {t("replace.downloadText", {
                name: question().name,
              })}
            </p>
            <div class="actions">
              <button type="button" onClick={() => question().answer(false)}>
                {t("replace.downloadNo")}
              </button>
              <button
                type="button"
                class="tekstknapp primar"
                autofocus
                onClick={() => question().answer(true)}
              >
                {t("replace.downloadYes")}
              </button>
            </div>
          </Dialog>
        )}
      </Show>
      <Show when={!downloadQuestion() && (closing() ?? waiting())}>
        {(asked) => (
          <Dialog
            title={t(asked().rowsOnly ? "close.rowsTitle" : "close.title")}
            onCancel={dismiss}
          >
            <Show when={!asked().rowsOnly}>
              <p>
                {t(closing() ? "close.text" : "replace.text", {
                  name: documentState().name ?? t("document.untitled"),
                })}
              </p>
            </Show>
            <UncomputedRows />
            <Show when={problem()}>
              <p class="error" role="alert">
                {problem()}
              </p>
            </Show>
            <div class="actions">
              <Show
                when={!asked().rowsOnly}
                fallback={
                  <>
                    <button type="button" class="leading" onClick={() => void answer(false)}>
                      {t("close.rowsGo")}
                    </button>
                    <button type="button" class="tekstknapp primar" autofocus onClick={dismiss}>
                      {t("close.rowsBack")}
                    </button>
                  </>
                }
              >
                <button type="button" class="leading" onClick={() => void answer(false)}>
                  {t("close.discard")}
                </button>
                <button type="button" onClick={dismiss}>
                  {t("close.cancel")}
                </button>
                <button
                  type="button"
                  class="tekstknapp primar"
                  autofocus
                  onClick={() => void answer(true)}
                >
                  {t(documentState().name === null ? "close.saveAs" : "close.save")}
                </button>
              </Show>
            </div>
          </Dialog>
        )}
      </Show>
    </>
  );
}

/**
 * Radene som ikke er regnet ut, slik de er når spørsmålet vises. Det skrevne kan ikke endres mens
 * dialogen står; en rad som var på vei til motoren, går ut av teksten når svaret er kommet.
 */
export function UncomputedRows() {
  const [rows, setRows] = createSignal(uncomputedRows());
  onSettled(() => void rowsSettled().then(() => setRows(uncomputedRows())));
  return (
    <Show when={rows().length > 0}>
      <p>{uncomputedNote(rows())}</p>
    </Show>
  );
}
