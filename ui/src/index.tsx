import { onStopped, reportStartup } from "./shared/crash";
import { render } from "@solidjs/web";
import "./design/fonts";
import "./design/tokens.css";
import "./design/components.css";
import "./styles.css";
import App from "./App";
import { reloadStopped } from "./document/files";
import { t } from "./i18n";
import { reactivityStopped } from "./shared/alive";
import { holdChangeOnWindowSwitch } from "./shared/windowFocus";

// Før noe annet lytter på `change`, så vindusbytte ikke sender inn halvferdige felt.
holdChangeOnWindowSwitch();

onStopped({
  stopped: reactivityStopped,
  reload: reloadStopped,
  words: () => ({
    text: t("stopped.text"),
    reload: t("stopped.reload"),
    notCopied: t("stopped.notCopied"),
  }),
});

try {
  // oxlint-disable-next-line typescript/no-non-null-assertion -- index.html har alltid #root
  render(() => <App />, document.getElementById("root")!);
} catch (e) {
  reportStartup(e);
}

// Selvtestmodus (SETIKA_SELFTEST=1): bare da svarer skallet, og da lastes ui/src/selftest.
if ("__TAURI_INTERNALS__" in window)
  void import("@tauri-apps/api/core")
    .then(({ invoke }) => invoke("selftest_config"))
    .then(
      () => import("./selftest/run"),
      () => undefined,
    );

// Webappen henter Pyodide i bakgrunnen (web/pyodidePrefetch.ts). Modusen står først, så Vite fjerner
// importen fra appen og testbygget.
if (import.meta.env.MODE === "web" && !("__TAURI_INTERNALS__" in window))
  void import("./web/pyodidePrefetch").then(({ prefetchPyodide }) => prefetchPyodide());
