// Desktop: webviewens egen høyreklikkmeny har «Reload» (på engelsk), som laster grensesnittet på
// nytt og kaster det eleven har skrevet uten å regne ut (#212). Den vises bare i felt eleven skriver i,
// der den gir klipp ut, kopier og lim inn. Ikke på markert tekst: macOS markerer ordet ved
// høyreklikk, og menyen har da «Search with Google». Webappen har nettleserens meny.
// I eksamensmodus vises den aldri: på macOS har den søk på nett og KI også i feltene (#217).
// Hurtigtastene og Rediger-menyen klipper, kopierer og limer inn der.
import { inApp } from "../backend/transport";

const TYPED =
  'textarea, math-field, [contenteditable]:not([contenteditable="false"]), ' +
  'input:not([type="button"], [type="checkbox"], [type="color"], [type="radio"], [type="range"])';

/** F5 og Ctrl+R (⌘R) laster siden på nytt i WebView2. */
const onKey = (event: KeyboardEvent) => {
  const reload = event.key === "F5" || ((event.ctrlKey || event.metaKey) && /^r$/i.test(event.key));
  if (reload && !event.altKey) event.preventDefault();
};

/** Gir funksjonen som slutter å lytte. */
export function hideNativeMenu(examActive: () => boolean): () => void {
  if (!inApp) return () => {};
  const onMenu = (event: Event) => {
    const typing = event.target instanceof Element && event.target.closest(TYPED);
    if (!event.defaultPrevented && (examActive() || !typing)) event.preventDefault();
  };
  // Et hardt trykk på styreflaten åpner «Look Up» i WebKit.
  const onForce = (event: Event) => {
    if (examActive()) event.preventDefault();
  };
  window.addEventListener("contextmenu", onMenu);
  window.addEventListener("webkitmouseforcewillbegin", onForce);
  window.addEventListener("keydown", onKey);
  return () => {
    window.removeEventListener("contextmenu", onMenu);
    window.removeEventListener("webkitmouseforcewillbegin", onForce);
    window.removeEventListener("keydown", onKey);
  };
}
