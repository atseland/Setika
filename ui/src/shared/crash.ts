// Feil som ellers ville gitt et tomt vindu, eller et som ikke svarer: vis dem, og send dem til skallet
// (stderr).
// Importeres FØRST i index.tsx.
import { invoke } from "@tauri-apps/api/core";

// Står her og ikke i ordlistene: det er kanskje nettopp de som ikke lot seg laste.
const FAILED: Record<string, string> = {
  nb: "Setika kunne ikke starte grensesnittet.",
  nn: "Setika kunne ikkje starte grensesnittet.",
  en: "Setika could not start the user interface.",
};

function startupFailed() {
  try {
    return FAILED[localStorage.getItem("setika.language") ?? "nb"] ?? FAILED.nb;
  } catch {
    return FAILED.nb;
  }
}

const BOX =
  "padding:1rem;color:#152936;background:#fcf0da;border:2px solid #9a5a00;border-radius:8px;";

interface Recovery {
  /** Har grensesnittet stoppet? */
  stopped: () => Promise<boolean>;
  /** Last det på nytt uten å miste dokumentet. `false`: kopien ble ikke tatt, og siden står. */
  reload: () => Promise<boolean>;
  /** Tekstene i boksen, på elevens språk. */
  words: () => { text: string; reload: string; notCopied: string };
}
let recovery: Recovery | undefined;
/** Hva som skjer når grensesnittet står der, men ikke svarer. */
export const onStopped = (how: Recovery) => void (recovery = how);

let shown = false;
/** Rått DOM: Solid tegner ikke lenger. */
function showStopped(how: Recovery) {
  if (shown) return;
  shown = true;
  const words = how.words();
  const box = document.createElement("div");
  box.setAttribute("role", "alert");
  box.dataset.stopped = "";
  box.style.cssText = `${BOX}position:fixed;z-index:2147483647;top:1rem;left:50%;transform:translateX(-50%);width:min(36rem,calc(100vw - 2rem));box-sizing:border-box;font:16px system-ui,sans-serif`;
  const text = document.createElement("p");
  text.style.margin = "0 0 .75rem";
  text.textContent = words.text;
  const button = document.createElement("button");
  button.type = "button";
  button.style.cssText = "font:inherit;padding:.4rem .9rem";
  button.textContent = words.reload;
  let copied = true;
  button.addEventListener("click", () => {
    // Dokumentet er lastet ned; nettleseren spør selv om siden skal forlates.
    if (!copied) return location.reload();
    button.disabled = true;
    void how
      .reload()
      .catch(() => false)
      .then((reloading) => {
        if (reloading) return;
        copied = false;
        text.textContent = words.notCopied;
        button.disabled = false;
        button.focus();
      });
  });
  box.append(text, button);
  // En åpen dialog ligger øverst og gjør resten av siden utilgjengelig; boksen må inn i den.
  (document.querySelector("dialog[open]:modal") ?? document.body).append(box);
  button.focus();
}

function report(kind: string, detail: unknown) {
  const text = `${kind}: ${detail instanceof Error ? `${detail.message}\n${detail.stack ?? ""}` : String(detail)}`;
  if ("__TAURI_INTERNALS__" in window)
    void invoke("log_frontend_error", { text }).catch(() => undefined);
  console.error(text);
  const root = document.getElementById("root");
  if (root && root.childElementCount === 0) {
    const box = document.createElement("pre");
    box.setAttribute("role", "alert");
    box.style.cssText = `${BOX}margin:2rem;white-space:pre-wrap;font:13px ui-monospace,monospace`;
    box.textContent = `${startupFailed()}\n\n${text}`;
    root.append(box);
  } else if (recovery && !shown) {
    // De fleste feil stopper ikke noe, og da er det ingenting å si.
    const how = recovery;
    void how.stopped().then((dead) => dead && showStopped(how));
  }
}

window.addEventListener("error", (e) => report("error", e.error ?? e.message));
window.addEventListener("unhandledrejection", (e) => report("unhandledrejection", e.reason));

export function reportStartup(error: unknown) {
  report("startup", error);
}
