// Desktop: webviewens egen høyreklikkmeny har «Reload» (på engelsk), som laster grensesnittet på
// nytt og kaster det eleven har skrevet uten å regne ut (#212). Den vises bare i felt eleven skriver i,
// der den gir klipp ut, kopier og lim inn. Ikke på markert tekst: macOS markerer ordet ved
// høyreklikk, og menyen har da «Search with Google». Webappen har nettleserens meny.
import { inApp } from "../backend/transport";

const TYPED =
  'textarea, math-field, [contenteditable]:not([contenteditable="false"]), ' +
  'input:not([type="button"], [type="checkbox"], [type="color"], [type="radio"], [type="range"])';

const onMenu = (event: Event) => {
  const typing = event.target instanceof Element && event.target.closest(TYPED);
  if (!event.defaultPrevented && !typing) event.preventDefault();
};

/** F5 og Ctrl+R (⌘R) laster siden på nytt i WebView2. */
const onKey = (event: KeyboardEvent) => {
  const reload = event.key === "F5" || ((event.ctrlKey || event.metaKey) && /^r$/i.test(event.key));
  if (reload && !event.altKey) event.preventDefault();
};

/** Gir funksjonen som slutter å lytte. */
export function hideNativeReload(): () => void {
  if (!inApp) return () => {};
  window.addEventListener("contextmenu", onMenu);
  window.addEventListener("keydown", onKey);
  return () => {
    window.removeEventListener("contextmenu", onMenu);
    window.removeEventListener("keydown", onKey);
  };
}
