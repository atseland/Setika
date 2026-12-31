// Langt trykk på berøringsskjerm. WebKit på iPad sender ikke `contextmenu` ved langt trykk, så
// trykket måles her. Brukes av radmenyen i CAS og av menyen i regnearket.

const LONG_PRESS_MS = 500;
/** Så langt fingeren kan flytte seg før trykket er et drag eller en rulling (px). */
const SLACK = 10;

/** Kaller `open` med stedet der fingeren ble satt ned, når den har ligget stille på `el`.
 * `ignore`: barna som bruker trykket selv. Gir en funksjon som avbryter trykket: et drag som starter
 * før fingeren er utenfor `SLACK`, skal ikke også åpne menyen. */
export function longPress(
  el: HTMLElement,
  open: (at: { clientX: number; clientY: number }) => void,
  ignore?: string,
) {
  let press: { id: number; x: number; y: number; timer: number } | undefined;
  // Klikket som følger et fullført langt trykk, er bare slutten på trykket: det skal ikke også
  // utløse knappen under fingeren.
  let swallowClick = false;
  const end = () => {
    if (press) clearTimeout(press.timer);
    press = undefined;
  };
  el.addEventListener("pointerdown", (event) => {
    swallowClick = false;
    if (event.pointerType !== "touch") return;
    // En finger til er en zoom, ikke et langt trykk.
    const second = press !== undefined;
    end();
    if (second || (ignore && (event.target as Element).closest(ignore))) return;
    const { pointerId: id, clientX: x, clientY: y } = event;
    const timer = window.setTimeout(() => {
      press = undefined;
      if (!el.isConnected) return;
      swallowClick = true;
      open({ clientX: x, clientY: y });
    }, LONG_PRESS_MS);
    press = { id, x, y, timer };
  });
  el.addEventListener("pointermove", (event) => {
    if (
      press?.id === event.pointerId &&
      Math.hypot(event.clientX - press.x, event.clientY - press.y) > SLACK
    )
      end();
  });
  for (const type of ["pointerup", "pointercancel"]) el.addEventListener(type, end);
  el.addEventListener(
    "click",
    (event) => {
      if (!swallowClick) return;
      swallowClick = false;
      event.preventDefault();
      event.stopImmediatePropagation();
    },
    true,
  );
  return end;
}
